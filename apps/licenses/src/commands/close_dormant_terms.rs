//! `close-dormant-terms`: end dormant tenants' commercial terms and un-shadow one pricing row.
//!
//! Port of the gitops `close-dormant-terms` ConfigMap script (`close_dormant_terms.py`; the
//! archived Python licences service never carried it). Three writes, all through billing's own
//! HTTP API, all audit-logged by billing:
//!
//! (a) For each tenant in the tenant list, close every OPEN row of its rate card — the
//!     tenant-wide monthly access charge (platform fee), the `__seat__` per-seat access charge
//!     (seat fee), and the two tenant-baseline markup rules (byo-agnostic and byo=True).
//! (c) Close `provider_pricing` id 32 (video-analyzer / local / `w2v-video-analyzer`, `per_token`,
//!     OPEN) so ids 117/118 (`per_second`) become reachable at resolver rung 2.
//!
//! ⚠️ THERE IS NO CLOSE ENDPOINT. Each upsert closes the currently-open row for its exact match
//! tuple by setting `effective_until`, then inserts a new row. A close is therefore expressed as
//! an upsert whose new row is BORN CLOSED: `effective_from == effective_until == close_at`.
//!
//! ⭐ IDEMPOTENT BY SKIP: each write is guarded by a read of the OPEN set first; nothing open for
//! a tuple means the close already happened and the tuple is reported `already closed` with no
//! POST. The reads are `require_pricing_admin`={license-admin, billing-internal} and the writes
//! are `require_pricing_writer`={license-admin, pricing-writer}; both role sets are asserted
//! BEFORE any write, so a credential regression fails loudly here instead of producing 403s.
//!
//! The precondition read is NOT the verification: persistence is asserted from each POST's own
//! response body (billing commits before serialising it), checking that the returned row is a
//! zero-width closed interval.
//!
//! Exit codes: 0 every listed close is persisted (done now or already closed), 1 at least one
//! close was refused or returned without persistence (or the tenant list is empty / nothing was
//! examined), 2 the token could not be obtained or lacks a role a write needs.

use std::fmt::Write as _;

use chrono::{DateTime, FixedOffset, SecondsFormat, Utc};
use serde_json::{Map, Value, json};

use super::terms_common::{
    Outcome, Settings, decode_claims, describe_error, display_value, held_roles, read_tenants,
};
use conveyor_auth::service::ServiceHttp;

/// The event name shown in the command's own error lines (not a JSON-line command).
pub const EVENT: &str = "close_dormant_terms";

/// billing's two gates, named separately because they are NOT the same set.
pub const WRITER_ROLES: [&str; 2] = ["license-admin", "pricing-writer"];
pub const PRICING_ADMIN_ROLES: [&str; 2] = ["license-admin", "billing-internal"];

/// The reserved service_key the per-seat access charge occupies.
pub const SEAT_SERVICE_KEY: &str = "__seat__";

/// The shadowed `provider_pricing` row to close, and the tuple that identifies it. Posting
/// against a guessed tuple would close SOME OTHER open row, so the expectation is asserted
/// against what the API returns and a mismatch REFUSES.
pub const SHADOW_PRICING_ID: i64 = 32;
pub const SHADOW_EXPECTED: [(&str, &str); 5] = [
    ("provider", "video-analyzer"),
    ("model", "local"),
    ("service_key", "w2v-video-analyzer"),
    ("rate_class", "cost"),
    ("cost_model", "per_token"),
];

const ACCESS_CHARGES_PATH: &str = "/api/config/access-charges";
const MARKUP_RULES_PATH: &str = "/api/config/markup-rules";
const PROVIDER_PRICING_PATH: &str = "/api/config/provider-pricing";

/// Fields mirrored onto a tombstone row, per table.
const ACCESS_MIRROR: [&str; 4] = ["service_key", "amount_usd", "cadence", "included_cost_usd"];
const MARKUP_MIRROR: [&str; 12] = [
    "tenant_id",
    "license_id",
    "service_key",
    "provider",
    "model",
    "byo",
    "markup_pct",
    "surcharge_input_per_1m_usd",
    "surcharge_output_per_1m_usd",
    "surcharge_cache_creation_per_1m_usd",
    "surcharge_cache_read_per_1m_usd",
    "surcharge_per_request_usd",
];
const PRICING_MIRROR: [&str; 12] = [
    "provider",
    "model",
    "service_key",
    "rate_class",
    "cost_model",
    "cost_basis",
    "input_per_1m_usd",
    "output_per_1m_usd",
    "cache_creation_per_1m_usd",
    "cache_read_per_1m_usd",
    "per_request_usd",
    "monthly_fixed_cost_usd",
];

/// `body_from(row, fields, close_at)` — the mirrored row fields plus BOTH interval ends from ONE
/// value, so the interval cannot skew against itself.
fn body_from(row: &Value, fields: &[&str], close_at: &str) -> Value {
    let mut body = Map::new();
    for name in fields {
        body.insert(
            (*name).to_owned(),
            row.get(*name).cloned().unwrap_or(Value::Null),
        );
    }
    body.insert("effective_from".to_owned(), json!(close_at));
    body.insert("effective_until".to_owned(), json!(close_at));
    Value::Object(body)
}

fn is_null_or_absent(row: &Value, field: &str) -> bool {
    row.get(field).is_none_or(Value::is_null)
}

fn parse_instant(value: Option<&Value>) -> Option<DateTime<FixedOffset>> {
    value
        .and_then(Value::as_str)
        .and_then(|text| DateTime::parse_from_rfc3339(text).ok())
}

fn instant_text(value: Option<DateTime<FixedOffset>>) -> String {
    value
        .map(|instant| instant.to_rfc3339())
        .unwrap_or_else(|| "None".to_owned())
}

struct Closer {
    http: ServiceHttp,
    out: String,
    failures: Vec<String>,
    closed: usize,
    skipped: usize,
}

impl Closer {
    async fn get(&mut self, path: &str) -> Option<Vec<Value>> {
        match self.http.get(path, None).await {
            Ok(value) => match value.get("data").and_then(Value::as_array) {
                Some(rows) => Some(rows.clone()),
                None => {
                    let _ = writeln!(
                        self.out,
                        "REFUSED read {path}: response carries no data array"
                    );
                    self.failures.push(format!("GET {path}"));
                    None
                }
            },
            Err(error) => {
                let _ = writeln!(self.out, "REFUSED read {path}: {}", describe_error(&error));
                self.failures.push(format!("GET {path}"));
                None
            }
        }
    }

    async fn close(&mut self, path: &str, body: &Value, label: &str) {
        match self.http.post(path, body).await {
            Ok((status, response)) if matches!(status.as_u16(), 200 | 201) => {
                let row = response.get("data").cloned().unwrap_or(Value::Null);
                let effective_from = parse_instant(row.get("effective_from"));
                let effective_until = parse_instant(row.get("effective_until"));
                let id = row.get("id").cloned().unwrap_or(Value::Null);
                let _ = writeln!(
                    self.out,
                    "OK {label}: id={} effective_from={} effective_until={}",
                    display_value(&id),
                    instant_text(effective_from),
                    instant_text(effective_until)
                );
                if effective_until.is_none()
                    || effective_from.is_none()
                    || effective_until != effective_from
                {
                    let _ = writeln!(
                        self.out,
                        "  FAIL {label}: a 2xx whose row is not a closed zero-width interval \
                         (effective_from={} effective_until={}); the prior row's close travels in \
                         the SAME commit, so this is not a no-op -- inspect the lineage in \
                         /history before re-running",
                        instant_text(effective_from),
                        instant_text(effective_until)
                    );
                    self.failures.push(label.to_owned());
                    return;
                }
                self.closed += 1;
            }
            Ok((status, _)) => {
                let _ = writeln!(self.out, "REFUSED {label}: HTTP {}", status.as_u16());
                self.failures.push(label.to_owned());
            }
            Err(error) => {
                let _ = writeln!(self.out, "REFUSED {label}: {}", describe_error(&error));
                self.failures.push(label.to_owned());
            }
        }
    }

    fn skip(&mut self, label: &str) {
        let _ = writeln!(
            self.out,
            "SKIP {label}: no OPEN row for this tuple -- already closed"
        );
        self.skipped += 1;
    }
}

async fn close_access_charges(closer: &mut Closer, tenant: &str, close_at: &str) {
    let Some(rows) = closer.get(ACCESS_CHARGES_PATH).await else {
        return;
    };
    for (service_key, what) in [(None, "platform_fee"), (Some(SEAT_SERVICE_KEY), "seat_fee")] {
        let label = format!("access_charge {what} tenant={tenant}");
        let open_rows: Vec<&Value> = rows
            .iter()
            .filter(|row| {
                row.get("tenant_id").and_then(Value::as_str) == Some(tenant)
                    && match service_key {
                        None => is_null_or_absent(row, "service_key"),
                        Some(key) => row.get("service_key").and_then(Value::as_str) == Some(key),
                    }
            })
            .collect();
        if open_rows.is_empty() {
            closer.skip(&label);
            continue;
        }
        for row in open_rows {
            // ⛔ REFUSE a one_time row rather than close it: upsert_access_charge pins
            // `effective_from` to the lineage's EARLIEST one_time grant instant, which would
            // produce an inverted interval that no range predicate reads as closed.
            if row.get("cadence").and_then(Value::as_str) == Some("one_time") {
                let _ = writeln!(
                    closer.out,
                    "REFUSED {label}: cadence='one_time' cannot be closed through this endpoint \
                     (effective_from would be re-pinned to the original grant instant, inverting \
                     the interval)"
                );
                closer.failures.push(label.clone());
                continue;
            }
            let _ = writeln!(
                closer.out,
                "  closing id={} amount_usd={} cadence={} opened={}",
                display_value(&row.get("id").cloned().unwrap_or(Value::Null)),
                display_value(&row.get("amount_usd").cloned().unwrap_or(Value::Null)),
                display_value(&row.get("cadence").cloned().unwrap_or(Value::Null)),
                display_value(&row.get("effective_from").cloned().unwrap_or(Value::Null))
            );
            let mut body = body_from(row, &ACCESS_MIRROR, close_at);
            body["tenant_id"] = json!(tenant);
            closer.close(ACCESS_CHARGES_PATH, &body, &label).await;
        }
    }
}

async fn close_markup_rules(closer: &mut Closer, tenant: &str, close_at: &str) {
    let Some(rows) = closer.get(MARKUP_RULES_PATH).await else {
        return;
    };
    for (byo, what) in [(None, "markup"), (Some(true), "byo_markup")] {
        let label = format!("markup_rule {what} tenant={tenant}");
        let open_rows: Vec<&Value> = rows
            .iter()
            .filter(|row| {
                row.get("tenant_id").and_then(Value::as_str) == Some(tenant)
                    && is_null_or_absent(row, "license_id")
                    && is_null_or_absent(row, "service_key")
                    && is_null_or_absent(row, "provider")
                    && is_null_or_absent(row, "model")
                    && match byo {
                        None => is_null_or_absent(row, "byo"),
                        Some(true) => row.get("byo").and_then(Value::as_bool) == Some(true),
                        Some(false) => row.get("byo").and_then(Value::as_bool) == Some(false),
                    }
            })
            .collect();
        if open_rows.is_empty() {
            closer.skip(&label);
            continue;
        }
        for row in open_rows {
            let _ = writeln!(
                closer.out,
                "  closing id={} markup_pct={} byo={} opened={}",
                display_value(&row.get("id").cloned().unwrap_or(Value::Null)),
                display_value(&row.get("markup_pct").cloned().unwrap_or(Value::Null)),
                display_value(&row.get("byo").cloned().unwrap_or(Value::Null)),
                display_value(&row.get("effective_from").cloned().unwrap_or(Value::Null))
            );
            let body = body_from(row, &MARKUP_MIRROR, close_at);
            closer.close(MARKUP_RULES_PATH, &body, &label).await;
        }
    }
}

async fn close_shadow_pricing_row(closer: &mut Closer, close_at: &str) {
    let label = format!("provider_pricing id={SHADOW_PRICING_ID}");
    let Some(rows) = closer.get(PROVIDER_PRICING_PATH).await else {
        return;
    };
    let Some(row) = rows
        .iter()
        .find(|row| row.get("id").and_then(Value::as_i64) == Some(SHADOW_PRICING_ID))
    else {
        // Absence from the OPEN set is reported, not failed: it means either already closed or
        // an id that never existed; failing would red every re-run after the first.
        closer.skip(&format!("{label} (not in the OPEN set)"));
        return;
    };
    let mut mismatch: Vec<String> = Vec::new();
    for (name, want) in SHADOW_EXPECTED {
        let got = row.get(name).cloned().unwrap_or(Value::Null);
        if got.as_str() != Some(want) {
            mismatch.push(format!("{name}: ({}, {want:?})", display_value(&got)));
        }
    }
    if !mismatch.is_empty() {
        let _ = writeln!(
            closer.out,
            "REFUSED {label}: the live row is not the shadow row this Job was written against; \
             field(s) (got, expected) = [{}]. Closing it on a guessed tuple would end some OTHER \
             open rate -- re-read \
             tests/test_pricing.py::TestServiceKeyRungsDoNotCollapse and fix SHADOW_EXPECTED \
             before re-running.",
            mismatch.join(", ")
        );
        closer.failures.push(label);
        return;
    }
    let _ = writeln!(
        closer.out,
        "  closing id={} {}/{}/{} cost_model={} input_per_1m_usd={} opened={}",
        display_value(&row.get("id").cloned().unwrap_or(Value::Null)),
        display_value(&row.get("provider").cloned().unwrap_or(Value::Null)),
        display_value(&row.get("model").cloned().unwrap_or(Value::Null)),
        display_value(&row.get("service_key").cloned().unwrap_or(Value::Null)),
        display_value(&row.get("cost_model").cloned().unwrap_or(Value::Null)),
        display_value(&row.get("input_per_1m_usd").cloned().unwrap_or(Value::Null)),
        display_value(&row.get("effective_from").cloned().unwrap_or(Value::Null))
    );
    let body = body_from(row, &PRICING_MIRROR, close_at);
    closer.close(PROVIDER_PRICING_PATH, &body, &label).await;
}

/// The command as an operator (or the Job) runs it.
pub async fn run(settings: &Settings) -> Outcome {
    let mut out = String::new();
    let _ = writeln!(out, "token endpoint: {}", settings.token_url);

    let creds = match settings.credentials() {
        Ok(creds) => creds,
        Err(error) => {
            let _ = writeln!(out, "FATAL {error}");
            return Outcome::fail(2, out, String::new());
        }
    };
    let token = match creds.token().await {
        Ok(token) => token,
        Err(error) => {
            let _ = writeln!(out, "FATAL token request failed: {error}");
            return Outcome::fail(2, out, String::new());
        }
    };
    let claims = match decode_claims(&token) {
        Ok(claims) => claims,
        Err(error) => {
            let _ = writeln!(out, "FATAL token claims unreadable: {error}");
            return Outcome::fail(2, out, String::new());
        }
    };
    let _ = writeln!(
        out,
        "principal azp={} iss={}",
        claims.azp.as_deref().unwrap_or("None"),
        claims.iss.as_deref().unwrap_or("None")
    );
    let writer = held_roles(&claims.roles, &WRITER_ROLES);
    let admin = held_roles(&claims.roles, &PRICING_ADMIN_ROLES);
    let _ = writeln!(out, "require_pricing_writer accepts: {writer:?}");
    let _ = writeln!(out, "require_pricing_admin accepts:  {admin:?}");
    if writer.is_empty() {
        let _ = writeln!(
            out,
            "FATAL token holds none of {WRITER_ROLES:?}; terms cannot be closed"
        );
        return Outcome::fail(2, out, String::new());
    }
    if admin.is_empty() {
        let _ = writeln!(
            out,
            "FATAL token holds none of {PRICING_ADMIN_ROLES:?}; the OPEN-set reads and the \
             provider-pricing close are both unreachable"
        );
        return Outcome::fail(2, out, String::new());
    }

    let tenants = match read_tenants(&settings.tenants_file) {
        Ok(tenants) => tenants,
        Err(error) => {
            let _ = writeln!(out, "FATAL {error}");
            return Outcome::fail(1, out, String::new());
        }
    };
    if tenants.is_empty() {
        let _ = writeln!(out, "FATAL tenant list is empty");
        return Outcome::fail(1, out, String::new());
    }

    // ONE instant for the whole run: every tombstone abuts its predecessor at the same value.
    let close_at = Utc::now().to_rfc3339_opts(SecondsFormat::Micros, false);
    let _ = writeln!(
        out,
        "{} tenant(s) to close against {} at {close_at}",
        tenants.len(),
        settings.metering_url
    );

    let http = match settings.billing(creds) {
        Ok(http) => http,
        Err(error) => {
            let _ = writeln!(out, "FATAL {error}");
            return Outcome::fail(2, out, String::new());
        }
    };
    let mut closer = Closer {
        http,
        out,
        failures: Vec::new(),
        closed: 0,
        skipped: 0,
    };
    for tenant in &tenants {
        let _ = writeln!(closer.out, "-- tenant {tenant}");
        close_access_charges(&mut closer, tenant, &close_at).await;
        close_markup_rules(&mut closer, tenant, &close_at).await;
    }
    let _ = writeln!(closer.out, "-- provider_pricing shadow row");
    close_shadow_pricing_row(&mut closer, &close_at).await;

    let _ = writeln!(
        closer.out,
        "closed={} already-closed={} failed={}",
        closer.closed,
        closer.skipped,
        closer.failures.len()
    );
    if !closer.failures.is_empty() {
        let _ = writeln!(closer.out, "FAILED: {:?}", closer.failures);
        return Outcome::fail(1, closer.out, String::new());
    }
    if closer.closed == 0 && closer.skipped == 0 {
        // Non-vacuity: a run that neither closed nor skipped anything has not measured the thing
        // it claims to.
        let _ = writeln!(
            closer.out,
            "FAIL nothing was examined; the run proves nothing"
        );
        return Outcome::fail(1, closer.out, String::new());
    }
    let _ = writeln!(closer.out, "all listed rows are closed");
    Outcome::ok(closer.out)
}
