#![forbid(unsafe_code)]
//! Enquiry limits and the held enquiries a person reviews (#4595).
//!
//! `lead.capture` holds an enquiry over a soft limit instead of refusing it. A held enquiry is a
//! `lead_held_enquiry` row, never a card: everything downstream starts from a card or its event,
//! so nothing can run for it. `lead.held_list` shows the undecided ones and `lead.held_decide`
//! releases them (they become leads) or dismisses them (address and content are erased).
//! The `lead.held.sweep` job (#4618) tells the people who may decide that enquiries wait and, from
//! day 60, that they will be deleted. It erases an undecided enquiry after 90 days, and never
//! sooner than 7 days after that second notice — but only when `CONVEYOR_LEAD_RETENTION_APPLY` is
//! deliberately set truthy. While the switch is off (the default) nothing is deleted: the sweep
//! counts and logs what it would delete, and the day-60 notice and the Sales screen say that
//! nothing is deleted automatically, with no date. A notice sent while off never authorises a
//! deletion later: the first run with the switch on sends a new dated notice, and the enquiry is
//! kept at least 7 days from that one.
//!
//! A held message is a stranger's text. Machine channels and unattended runs can neither read nor
//! decide held enquiries, and a copilot can only propose a decision for a person to approve, so
//! an instruction inside a message cannot release or erase anything.
//!
//! The soft limits are tenant settings (`tenant.settings -> lead_intake`). The held ceilings are
//! constants: they protect the database, not a tenant's workload.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::lead::{
    Enquiry, EnquiryContent, RESERVED_META_KEYS, lock_intake, lock_intake_shared, public_reference,
    record_enquiry,
};
use crate::spec::HandlerOutput;

/// The `tenant.settings` key that holds the soft limits.
pub const LEAD_INTAKE_SETTINGS_KEY: &str = "lead_intake";
/// Default enquiries per address that go straight through in a rolling 24 hours.
pub const DEFAULT_PER_ADDRESS_DAILY: i64 = 5;
/// Default enquiries per source that go straight through in a rolling 24 hours.
pub const DEFAULT_PER_SOURCE_DAILY: i64 = 100;
/// Default enquiries per tenant that go straight through in a rolling 24 hours.
pub const DEFAULT_PER_TENANT_DAILY: i64 = 200;
/// The highest value a tenant may set for any soft limit.
pub const MAX_DAILY_LIMIT: i64 = 1_000;
/// Undecided held enquiries one source may have, so one flooded form cannot block the others.
pub const HELD_CEILING_PER_SOURCE: i64 = 1_000;
/// Undecided held enquiries one tenant may have.
pub const HELD_CEILING_PER_TENANT: i64 = 2_500;
/// Hours after which an undecided enquiry is erased: 90 days of 24 hours (owner, 2026-12-30).
pub const HELD_EXPIRY_HOURS: i32 = 90 * 24;
/// Hours after which the review list announces that: 60 days of 24 hours (owner, 2026-12-30).
pub const HELD_NOTICE_HOURS: i32 = 60 * 24;
/// Hours an enquiry is kept after people were told that it will be deleted: 7 days of 24 hours.
pub const HELD_NOTICE_LEAD_HOURS: i32 = 7 * 24;
/// The `message.kind` of the notice that enquiries wait.
pub const HELD_NOTICE_KIND: &str = "lead-held";
/// The `message.kind` of the notice that enquiries will be deleted.
pub const HELD_EXPIRY_NOTICE_KIND: &str = "lead-held-expiring";
/// The `message.kind` of the advisory notice sent while automatic deletion is switched off. It
/// carries the newest enquiry id it covers, like [`HELD_NOTICE_KIND`], and never sets
/// `expiry_notice_at`, which is what authorises a deletion.
pub const HELD_EXPIRY_PAUSED_NOTICE_KIND: &str = "lead-held-expiring-paused";
/// The environment variable that switches automatic deletion on. Absent, empty, `0`, `false`,
/// `no`, `off` or anything unrecognised means off.
pub const RETENTION_APPLY_ENV: &str = "CONVEYOR_LEAD_RETENTION_APPLY";
/// The most enquiries one decision may name.
pub const MAX_DECISION_IDS: usize = 50;

/// Whether `CONVEYOR_LEAD_RETENTION_APPLY` switches automatic deletion on.
///
/// Only a deliberately set truthy value (`1`, `true`, `yes`, `on`, any case, trimmed) turns it on.
/// Every other value — unset, empty, `0`, `false`, a typo — is off: nothing is deleted.
pub fn parse_retention_apply(raw: Option<&str>) -> bool {
    raw.map(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
    .unwrap_or(false)
}

/// The soft limits in force for a tenant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IntakeLimits {
    /// Enquiries per address in a rolling 24 hours before the next is held.
    pub per_address_daily: i64,
    /// Enquiries per source in a rolling 24 hours before the next is held.
    pub per_source_daily: i64,
    /// Enquiries per tenant in a rolling 24 hours before the next is held.
    pub per_tenant_daily: i64,
}

/// Read the soft limits from `tenant.settings -> lead_intake`.
///
/// A missing, non-integer or out-of-range (1–1000) value falls back to that limit's default, so a
/// mistake in the settings can neither switch protection off nor hold every enquiry.
pub fn parse_intake_limits(tenant_settings: &Value) -> IntakeLimits {
    let config = tenant_settings.get(LEAD_INTAKE_SETTINGS_KEY);
    let read = |key: &str, default: i64| {
        let Some(value) = config.and_then(|config| config.get(key)) else {
            return default;
        };
        match value.as_i64() {
            Some(limit) if (1..=MAX_DAILY_LIMIT).contains(&limit) => limit,
            _ => {
                tracing::warn!(
                    key,
                    "lead_intake: invalid limit in tenant settings; default used"
                );
                default
            }
        }
    };
    IntakeLimits {
        per_address_daily: read("per_address_daily", DEFAULT_PER_ADDRESS_DAILY),
        per_source_daily: read("per_source_daily", DEFAULT_PER_SOURCE_DAILY),
        per_tenant_daily: read("per_tenant_daily", DEFAULT_PER_TENANT_DAILY),
    }
}

/// Check `lead_intake` before `tenants.update_settings` stores it, so a mistake is reported to the
/// person who made it. Reading still falls back to the defaults for rows stored earlier.
pub fn validate_intake_settings(tenant_settings: &Value) -> Result<(), ActionError> {
    let Some(config) = tenant_settings.get(LEAD_INTAKE_SETTINGS_KEY) else {
        return Ok(());
    };
    let Some(config) = config.as_object() else {
        return Err(invalid(
            "settings.lead_intake",
            "invalid_type",
            "must be a JSON object",
        ));
    };
    for (key, value) in config {
        let field = format!("settings.lead_intake.{key}");
        if !["per_address_daily", "per_source_daily", "per_tenant_daily"].contains(&key.as_str()) {
            return Err(invalid(&field, "unknown_field", "is not an intake limit"));
        }
        if !value
            .as_i64()
            .is_some_and(|limit| (1..=MAX_DAILY_LIMIT).contains(&limit))
        {
            return Err(invalid(
                &field,
                "invalid_value",
                format!("must be a whole number from 1 to {MAX_DAILY_LIMIT}"),
            ));
        }
    }
    Ok(())
}

fn require_person(ctx: &HandlerCtx) -> Result<(), ActionError> {
    if ctx.actor_kind == "user" {
        return Ok(());
    }
    Err(ActionError::new(
        403,
        "person_required",
        "held enquiries are read and decided by a person",
    ))
}

pub(crate) async fn intake_limits_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<IntakeLimits, ActionError> {
    let settings = store::actions::tenant_get(&mut *tx, tenant)
        .await
        .map_err(|error| store_error(error, action))?
        .map(|row| row.settings)
        .unwrap_or(Value::Null);
    Ok(parse_intake_limits(&settings))
}

/// Which soft limit the next enquiry would pass, if any. The caller holds the intake lock.
///
/// Captures that came from a release are not counted: a person clearing the review list must not
/// cause the next real enquiry to be held.
pub(crate) async fn limit_reached_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    enquiry: &Enquiry,
    action: &str,
) -> Result<Option<&'static str>, ActionError> {
    let limits = intake_limits_tx(&mut *tx, tenant, action).await?;
    let (address, source, total): (i64, i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE address = $2),
                count(*) FILTER (WHERE source = $3),
                count(*)
           FROM lead_capture
          WHERE tenant_id = $1
            AND held_enquiry_id IS NULL
            AND created_at > now() - interval '24 hours'",
    )
    .bind(tenant.as_uuid())
    .bind(&enquiry.address)
    .bind(&enquiry.source)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(if address >= limits.per_address_daily {
        Some("address_limit")
    } else if source >= limits.per_source_daily {
        Some("source_limit")
    } else if total >= limits.per_tenant_daily {
        Some("tenant_limit")
    } else {
        None
    })
}

/// Find an undecided held enquiry with identical content from the last 24 hours, the same window as
/// for a recorded one.
pub(crate) async fn find_identical_held_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    enquiry: &Enquiry,
    content_sha256: &str,
    action: &str,
) -> Result<Option<Uuid>, ActionError> {
    sqlx::query_scalar(
        "SELECT id
           FROM lead_held_enquiry
          WHERE tenant_id = $1 AND source = $2 AND status = 'held' AND content_sha256 = $3
            AND created_at > now() - interval '24 hours'
          ORDER BY id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(&enquiry.source)
    .bind(content_sha256)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))
}

/// Hold one enquiry for review, or refuse it at the ceiling. The caller holds the intake lock.
///
/// The refusal says plainly that nothing was recorded and names no limit, count or window: a
/// website may show it to the sender as it is.
pub(crate) async fn hold_enquiry_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    enquiry: &Enquiry,
    content_sha256: &str,
    reason: &str,
    action: &str,
) -> Result<Uuid, ActionError> {
    let (source, total): (i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE source = $2), count(*)
           FROM lead_held_enquiry
          WHERE tenant_id = $1 AND status = 'held'",
    )
    .bind(tenant.as_uuid())
    .bind(&enquiry.source)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    if source >= HELD_CEILING_PER_SOURCE || total >= HELD_CEILING_PER_TENANT {
        tracing::warn!(
            tenant = %tenant.as_uuid(),
            held_for_source = source,
            held_for_tenant = total,
            "lead.capture: the held-enquiry ceiling is reached; the enquiry was not recorded"
        );
        return Err(ActionError::new(
            429,
            "enquiry_not_recorded",
            "this enquiry was not recorded; please try again later or contact us another way",
        ));
    }
    let content = serde_json::to_value(&enquiry.content).map_err(|_| ActionError::internal())?;
    sqlx::query_scalar(
        "INSERT INTO lead_held_enquiry
             (tenant_id, source, reason, address, content, content_sha256)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(&enquiry.source)
    .bind(reason)
    .bind(&enquiry.address)
    .bind(content)
    .bind(content_sha256)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))
}

/// The order of the held list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HeldOrder {
    /// The longest waiting first.
    #[default]
    Oldest,
    /// The latest first, to reach real enquiries behind a flood.
    Newest,
}

/// `lead.held_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HeldListIn {
    /// The cursor from the previous page of the same order; absent for the first page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Page size, default 50, max 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// `oldest` or `newest` first; default `oldest`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<HeldOrder>,
}

/// One undecided held enquiry.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HeldEnquiryOut {
    /// The held enquiry id.
    pub id: Uuid,
    /// The reference the sender's website received.
    pub reference: Uuid,
    /// The sender's address. It is not verified.
    pub address: String,
    /// The source the enquiry came from.
    pub source: String,
    /// The sender's name, or the address when none was given.
    pub name: String,
    /// The message.
    pub message: String,
    /// The extra fields the website sent, such as a company, phone number or conversation id.
    pub details: BTreeMap<String, String>,
    /// Why it was held: `address_limit`, `source_limit` or `tenant_limit`.
    pub reason: String,
    /// When it was received.
    pub created_at: DateTime<Utc>,
}

/// `lead.held_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HeldEnquiriesOut {
    /// The undecided enquiries, in the order asked for.
    pub items: Vec<HeldEnquiryOut>,
    /// The cursor for the next page, if there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// How many enquiries wait for a decision.
    pub held_total: i64,
    /// How many may wait before new ones over a limit are refused.
    pub held_ceiling: i64,
    /// The soft limits in force for this tenant.
    pub limits: IntakeLimits,
    /// How many enquiries have waited 60 days or longer and will be erased automatically.
    pub expiring_total: i64,
    /// When the first of those is due to be erased.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_from: Option<DateTime<Utc>>,
}

/// List the enquiries held for review. Only a person may read them.
#[crate::action(
    name = "lead.held_list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lead_held_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: HeldListIn,
) -> Result<HandlerOutput<HeldEnquiriesOut>, ActionError> {
    let action = "lead.held_list";
    require_person(&ctx)?;
    lock_intake_shared(&mut *tx, ctx.tenant, action).await?;
    let limit = store::actions::clamp_limit(input.limit);
    let after = match input.cursor.as_deref() {
        None => None,
        Some(raw) => Some(Uuid::parse_str(raw).map_err(|_| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows: Vec<(Uuid, String, String, Value, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, address, source, content, reason, created_at
           FROM lead_held_enquiry
          WHERE tenant_id = $1 AND status = 'held'
            AND ($2::uuid IS NULL OR CASE WHEN $4 THEN id < $2 ELSE id > $2 END)
          ORDER BY CASE WHEN $4 THEN id END DESC, id
          LIMIT $3",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(after)
    .bind(limit + 1)
    .bind(input.order.unwrap_or_default() == HeldOrder::Newest)
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last().map(|row| row.0.to_string())
    } else {
        None
    };
    let held_total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lead_held_enquiry WHERE tenant_id = $1 AND status = 'held'",
    )
    .bind(ctx.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let mut items = Vec::with_capacity(rows.len());
    for (id, address, source, content, reason, created_at) in rows {
        let content: EnquiryContent =
            serde_json::from_value(content).map_err(|_| ActionError::internal())?;
        items.push(HeldEnquiryOut {
            id,
            reference: public_reference(id),
            address,
            source,
            name: content.name,
            message: content.message,
            details: details(content.meta),
            reason,
            created_at,
        });
    }
    let (expiring_total, expires_from) =
        expiring_tx(&mut *tx, ctx.tenant, ctx.sources.lead_retention_apply).await?;
    Ok(HandlerOutput::ok(HeldEnquiriesOut {
        items,
        next_cursor,
        held_total,
        held_ceiling: HELD_CEILING_PER_TENANT,
        limits: intake_limits_tx(&mut *tx, ctx.tenant, action).await?,
        expiring_total,
        expires_from,
    }))
}

/// The caller's own fields as plain text: a string as it is, any other value as JSON.
fn details(meta: serde_json::Map<String, Value>) -> BTreeMap<String, String> {
    meta.into_iter()
        .filter(|(key, _)| !RESERVED_META_KEYS.contains(&key.as_str()))
        .map(|(key, value)| match value {
            Value::String(text) => (key, text),
            other => (key, other.to_string()),
        })
        .collect()
}

/// Tell the people who may decide that enquiries wait, and return how many were told.
///
/// At most one notice per tenant in 24 hours, and only when an enquiry was held after the last
/// one, so a list nobody clears does not repeat it. With `apply` off the notice does not promise
/// a deletion or name a date: enquiries older than the retention period are not deleted
/// automatically.
pub async fn notify_held_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    apply: bool,
) -> Result<usize, ActionError> {
    let job = "lead.held.sweep";
    lock_intake(&mut *tx, tenant).await?;
    // Ids are assigned under the intake lock and increase, so the newest id tells what is new.
    let newest: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM lead_held_enquiry
          WHERE tenant_id = $1 AND status = 'held'
          ORDER BY id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, job))?;
    let Some(newest) = newest else {
        return Ok(0);
    };
    if let Some((recent, meta)) = last_notice_tx(&mut *tx, tenant, HELD_NOTICE_KIND, job).await? {
        let told = meta["newest_held_id"]
            .as_str()
            .and_then(|id| Uuid::parse_str(id).ok());
        if recent || told.is_some_and(|told| newest <= told) {
            return Ok(0);
        }
    }
    let (waiting, first) = waiting_tx(&mut *tx, tenant, 0, job).await?;
    let body = if apply {
        format!(
            "Website enquiries waiting for your review: {waiting}. The senders were told \
             \"received\", but an enquiry becomes a lead only when somebody releases it on the \
             Sales screen. Without a decision it is deleted after 90 days, the first from {} \
             (UTC).",
            day(first)
        )
    } else {
        format!(
            "Website enquiries waiting for your review: {waiting}. The senders were told \
             \"received\", but an enquiry becomes a lead only when somebody releases it on the \
             Sales screen. Without a decision, enquiries older than the retention period are \
             not deleted automatically."
        )
    };
    let meta = serde_json::json!({ "newest_held_id": newest });
    send_notice_tx(&mut *tx, tenant, HELD_NOTICE_KIND, body, meta, waiting, job).await
}

/// Tell the people who may decide that enquiries of 60 days and older will be deleted, and return
/// how many were told. With `apply` off the notice is advisory instead: it says the enquiries are
/// older than the retention period and that nothing is deleted automatically, names no date and
/// does not set `expiry_notice_at` (which is what authorises a deletion).
///
/// At most one notice per tenant in 24 hours. With `apply` on it marks the enquiries it covers,
/// and [`expire_held_tx`] erases only marked ones. When nobody can be told, nothing is marked, so
/// nothing is erased, and the log warns.
pub async fn notify_expiring_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    apply: bool,
) -> Result<usize, ActionError> {
    let job = "lead.held.sweep";
    lock_intake(&mut *tx, tenant).await?;
    if !apply {
        return notify_expiring_paused_tx(&mut *tx, tenant, job).await;
    }
    let unannounced: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM lead_held_enquiry
              WHERE tenant_id = $1 AND status = 'held' AND expiry_notice_at IS NULL
                AND created_at <= now() - make_interval(hours => $2))",
    )
    .bind(tenant.as_uuid())
    .bind(HELD_NOTICE_HOURS)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, job))?;
    let last = last_notice_tx(&mut *tx, tenant, HELD_EXPIRY_NOTICE_KIND, job).await?;
    if !unannounced || last.is_some_and(|(recent, _)| recent) {
        return Ok(0);
    }
    let (expiring, first) = waiting_tx(&mut *tx, tenant, HELD_NOTICE_HOURS, job).await?;
    let body = format!(
        "Website enquiries that will be deleted: {expiring}. They have waited 60 days or longer. \
         Release the ones you want to keep on the Sales screen; the others are deleted \
         automatically, the first from {} (UTC).",
        day(first)
    );
    let told = send_notice_tx(
        &mut *tx,
        tenant,
        HELD_EXPIRY_NOTICE_KIND,
        body,
        serde_json::json!({}),
        expiring,
        job,
    )
    .await?;
    if told > 0 {
        sqlx::query(
            "UPDATE lead_held_enquiry
                SET expiry_notice_at = now()
              WHERE tenant_id = $1 AND status = 'held' AND expiry_notice_at IS NULL
                AND created_at <= now() - make_interval(hours => $2)",
        )
        .bind(tenant.as_uuid())
        .bind(HELD_NOTICE_HOURS)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, job))?;
    }
    Ok(told)
}

/// The advisory day-60 notice, sent while automatic deletion is switched off.
///
/// At most one notice per tenant in 24 hours, and only when an enquiry reached day 60 after the
/// last one: the notice's `meta` carries the newest enquiry id it covers, like
/// [`notify_held_tx`]. It never sets `expiry_notice_at`, so a notice sent here can never
/// authorise a deletion when the switch is turned on; the dated notice comes first.
async fn notify_expiring_paused_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    job: &str,
) -> Result<usize, ActionError> {
    let newest: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM lead_held_enquiry
          WHERE tenant_id = $1 AND status = 'held'
            AND created_at <= now() - make_interval(hours => $2)
          ORDER BY id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(HELD_NOTICE_HOURS)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, job))?;
    let Some(newest) = newest else {
        return Ok(0);
    };
    if let Some((recent, meta)) =
        last_notice_tx(&mut *tx, tenant, HELD_EXPIRY_PAUSED_NOTICE_KIND, job).await?
    {
        let told = meta["newest_held_id"]
            .as_str()
            .and_then(|id| Uuid::parse_str(id).ok());
        if recent || told.is_some_and(|told| newest <= told) {
            return Ok(0);
        }
    }
    let (expiring, _) = waiting_tx(&mut *tx, tenant, HELD_NOTICE_HOURS, job).await?;
    let body = format!(
        "Website enquiries older than the retention period: {expiring}. They have waited 60 days \
         or longer. Release the ones you want to keep on the Sales screen. Nothing is deleted \
         automatically."
    );
    let meta = serde_json::json!({ "newest_held_id": newest });
    send_notice_tx(
        &mut *tx,
        tenant,
        HELD_EXPIRY_PAUSED_NOTICE_KIND,
        body,
        meta,
        expiring,
        job,
    )
    .await
}

fn day(time: Option<DateTime<Utc>>) -> String {
    time.map_or_else(
        || "—".to_owned(),
        |time| time.format("%Y-%m-%d").to_string(),
    )
}

/// The newest notice of one kind: whether it is under 24 hours old, and its `meta`.
async fn last_notice_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    job: &str,
) -> Result<Option<(bool, Value)>, ActionError> {
    sqlx::query_as(
        "SELECT created_at > now() - interval '24 hours', meta
           FROM message
          WHERE tenant_id = $1 AND kind = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(kind)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, job))
}

/// Put one notice in the web inbox of everybody who may decide, and return how many people that
/// is. `body` carries a count and a date, never an enquiry's text or address.
async fn send_notice_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    body: String,
    meta: Value,
    enquiries: i64,
    job: &str,
) -> Result<usize, ActionError> {
    let recipients = deciders_tx(&mut *tx, tenant, job).await?;
    if recipients.is_empty() {
        tracing::warn!(
            tenant = %tenant.as_uuid(),
            kind,
            enquiries,
            "lead.held.sweep: held enquiries wait, but nobody who may decide has an open web inbox"
        );
        return Ok(0);
    }
    let message = store::delivery::insert_message_tx(
        &mut *tx,
        tenant,
        &store::delivery::NewMessage {
            channel_kind: "web".to_owned(),
            sender_id: None,
            kind: kind.to_owned(),
            body,
            meta,
            correlation_id: None,
        },
    )
    .await
    .map_err(|error| notice_error(&error))?;
    for user in &recipients {
        let inserted = store::delivery::insert_delivery_tx(
            &mut *tx,
            tenant,
            &store::delivery::NewDelivery::new(message.id, "web", &user.to_string()),
        )
        .await
        .map_err(|error| notice_error(&error))?;
        store::delivery::enqueue_delivery_send_tx(&mut *tx, tenant, inserted.delivery.id, None)
            .await
            .map_err(|error| store_error(error, job))?;
    }
    Ok(recipients.len())
}

fn notice_error(error: &store::DeliveryStoreError) -> ActionError {
    tracing::error!(%error, "lead.held.sweep: the notice could not be written");
    ActionError::internal()
}

/// The people with an open web inbox whose role may run `lead.held_decide` in this tenant.
async fn deciders_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    job: &str,
) -> Result<Vec<Uuid>, ActionError> {
    let decide = crate::registry()
        .get("lead.held_decide")
        .ok_or_else(ActionError::internal)?;
    let mut overrides: BTreeMap<String, BTreeMap<String, bool>> = BTreeMap::new();
    for (role, scope, allowed) in store::interaction::role_policy_tx(&mut *tx, tenant)
        .await
        .map_err(|error| store_error(error, job))?
    {
        overrides.entry(role).or_default().insert(scope, allowed);
    }
    let members = store::interaction::web_recipients_tx(&mut *tx, tenant)
        .await
        .map_err(|error| store_error(error, job))?;
    Ok(members
        .into_iter()
        .filter(|member| {
            let policy = conveyor_auth::ScopePolicy::new(
                overrides.get(&member.role).cloned().unwrap_or_default(),
            );
            conveyor_auth::Role::parse(&member.role)
                .is_some_and(|role| decide.permits_with(role, &policy))
        })
        .map(|member| member.user_id)
        .collect())
}

/// How many undecided enquiries have reached the notice period, and when the first is erased.
///
/// With `apply` off the count is still reported but the date is `None`: nothing is deleted
/// automatically, so a date would be a promise the server does not keep.
///
/// `now()` is the transaction's own time, so a test can place a row exactly on the boundary.
pub async fn expiring_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    apply: bool,
) -> Result<(i64, Option<DateTime<Utc>>), ActionError> {
    let (count, first) = waiting_tx(&mut *tx, tenant, HELD_NOTICE_HOURS, "lead.held_list").await?;
    Ok((count, if apply { first } else { None }))
}

/// How many undecided enquiries are at least `min_age_hours` old, and the earliest time one of them
/// can be erased: 90 days after receipt, and 7 days after its notice, which is yet to come (now at
/// the earliest) when there was none.
async fn waiting_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    min_age_hours: i32,
    action: &str,
) -> Result<(i64, Option<DateTime<Utc>>), ActionError> {
    sqlx::query_as(
        "SELECT count(*),
                min(greatest(created_at + make_interval(hours => $3),
                             coalesce(expiry_notice_at, now()) + make_interval(hours => $4)))
           FROM lead_held_enquiry
          WHERE tenant_id = $1 AND status = 'held'
            AND created_at <= now() - make_interval(hours => $2)",
    )
    .bind(tenant.as_uuid())
    .bind(min_age_hours)
    .bind(HELD_EXPIRY_HOURS)
    .bind(HELD_NOTICE_LEAD_HOURS)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))
}

/// How many undecided enquiries [`expire_held_tx`] would erase right now: 90 days old and
/// announced with a date at least 7 days ago. Counted for the log while the switch is off; this
/// deletes nothing.
pub async fn would_expire_tx(tx: &mut PgConnection, tenant: TenantId) -> Result<i64, ActionError> {
    sqlx::query_scalar(
        "SELECT count(*)
           FROM lead_held_enquiry
          WHERE tenant_id = $1 AND status = 'held'
            AND created_at <= now() - make_interval(hours => $2)
            AND expiry_notice_at <= now() - make_interval(hours => $3)",
    )
    .bind(tenant.as_uuid())
    .bind(HELD_EXPIRY_HOURS)
    .bind(HELD_NOTICE_LEAD_HOURS)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, "lead.held.sweep"))
}

/// Erase the undecided enquiries that have waited 90 days and were announced at least 7 days ago,
/// and return how many.
///
/// The row keeps its source, reason and times with the status `expired`. The intake lock makes
/// this and a person's decision take turns, so an enquiry gets one outcome.
pub async fn expire_held_tx(tx: &mut PgConnection, tenant: TenantId) -> Result<u64, ActionError> {
    let job = "lead.held.sweep";
    lock_intake(&mut *tx, tenant).await?;
    let expired = sqlx::query(
        "UPDATE lead_held_enquiry
            SET status = 'expired', decided_at = now(),
                address = NULL, content = NULL, content_sha256 = NULL
          WHERE tenant_id = $1 AND status = 'held'
            AND created_at <= now() - make_interval(hours => $2)
            AND expiry_notice_at <= now() - make_interval(hours => $3)",
    )
    .bind(tenant.as_uuid())
    .bind(HELD_EXPIRY_HOURS)
    .bind(HELD_NOTICE_LEAD_HOURS)
    .execute(&mut *tx)
    .await
    .map_err(|error| store_error(error, job))?
    .rows_affected();
    if expired > 0 {
        delete_stored_lists_tx(&mut *tx, tenant, job).await?;
    }
    Ok(expired)
}

/// Dismiss the named enquiries as part of an approved erasure (#4773). The caller holds the intake
/// lock.
pub(crate) async fn dismiss_for_erasure_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    decided_by: Uuid,
    ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE lead_held_enquiry
            SET status = 'dismissed', decided_by = $3, decided_at = now(),
                address = NULL, content = NULL, content_sha256 = NULL
          WHERE tenant_id = $1 AND id = ANY($2) AND status = 'held'",
    )
    .bind(tenant.as_uuid())
    .bind(ids)
    .bind(decided_by)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM idempotency_key WHERE tenant_id = $1 AND scope = 'lead.held_list'")
        .bind(tenant.as_uuid())
        .execute(&mut *tx)
        .await?;
    Ok(())
}

/// Delete the stored replies of `lead.held_list`: a list read with an idempotency key (the copilot
/// always sends one) is kept for replay with the addresses and messages in it. The caller holds
/// the intake lock, which makes every such copy visible here.
async fn delete_stored_lists_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<(), ActionError> {
    sqlx::query("DELETE FROM idempotency_key WHERE tenant_id = $1 AND scope = 'lead.held_list'")
        .bind(tenant.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(())
}

/// What a person decides about held enquiries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HeldDecision {
    /// Record the enquiry as a lead.
    Release,
    /// Erase the enquiry's address and content.
    Dismiss,
}

/// `lead.held_decide` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HeldDecideIn {
    /// The held enquiries to decide, 1 to 50.
    pub ids: Vec<Uuid>,
    /// `release` makes each one a lead; `dismiss` erases its address and content for good.
    pub decision: HeldDecision,
}

/// One decided enquiry.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HeldDecidedOut {
    /// The held enquiry id.
    pub id: Uuid,
    /// What the enquiry is now: `released`, `dismissed`, or `expired` when it was erased after 90 days.
    pub status: String,
    /// `true` when it was decided before this call; this call then changed nothing for it.
    pub already_decided: bool,
    /// The lead card a released enquiry is on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
}

/// `lead.held_decide` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HeldDecideOut {
    /// One result per enquiry. An enquiry that was already decided keeps its first decision.
    pub items: Vec<HeldDecidedOut>,
}

/// Release held enquiries as leads, or dismiss them. Only a person may decide.
///
/// `proposal_required`: in a copilot chat the actor is the person who is chatting, while the
/// decision may come from a held message the model just read. The person must see it first.
#[crate::action(
    name = "lead.held_decide",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    proposal_required = true
)]
async fn lead_held_decide(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: HeldDecideIn,
) -> Result<HandlerOutput<HeldDecideOut>, ActionError> {
    let action = "lead.held_decide";
    require_person(&ctx)?;
    // Ordered and unique, so an enquiry named twice is decided once and older ones come first.
    let ids: BTreeSet<Uuid> = input.ids.iter().copied().collect();
    if ids.is_empty() || ids.len() > MAX_DECISION_IDS {
        return Err(invalid(
            "ids",
            "invalid_value",
            format!("name 1–{MAX_DECISION_IDS} held enquiries"),
        ));
    }
    lock_intake(&mut *tx, ctx.tenant).await?;

    let wanted = match input.decision {
        HeldDecision::Release => "released",
        HeldDecision::Dismiss => "dismissed",
    };
    let mut items = Vec::with_capacity(ids.len());
    for id in ids {
        #[derive(sqlx::FromRow)]
        struct Row {
            status: String,
            address: Option<String>,
            source: String,
            content: Option<Value>,
            content_sha256: Option<String>,
            card_id: Option<Uuid>,
            created_at: DateTime<Utc>,
        }
        let row: Row = sqlx::query_as(
            "SELECT status, address, source, content, content_sha256, card_id, created_at
               FROM lead_held_enquiry
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such held enquiry"))?;
        if row.status != "held" {
            items.push(HeldDecidedOut {
                id,
                status: row.status,
                already_decided: true,
                card_id: row.card_id,
            });
            continue;
        }
        let card_id = match input.decision {
            HeldDecision::Dismiss => None,
            HeldDecision::Release => {
                let (Some(address), Some(content), Some(content_sha256)) =
                    (row.address, row.content, row.content_sha256)
                else {
                    return Err(ActionError::internal());
                };
                let content: EnquiryContent =
                    serde_json::from_value(content).map_err(|_| ActionError::internal())?;
                let enquiry = Enquiry {
                    address,
                    source: row.source,
                    content,
                };
                let released = Some((id, row.created_at));
                let recorded =
                    record_enquiry(&mut *tx, &ctx, &enquiry, &content_sha256, released).await?;
                Some(recorded.card_id)
            }
        };
        sqlx::query(
            "UPDATE lead_held_enquiry
                SET status = $3, card_id = $4, decided_by = $5, decided_at = now(),
                    address = NULL, content = NULL, content_sha256 = NULL
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(id)
        .bind(wanted)
        .bind(card_id)
        .bind(ctx.actor_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        items.push(HeldDecidedOut {
            id,
            status: wanted.to_owned(),
            already_decided: false,
            card_id,
        });
    }
    delete_stored_lists_tx(&mut *tx, ctx.tenant, action).await?;
    Ok(HandlerOutput::ok(HeldDecideOut { items }))
}

#[cfg(test)]
mod tests {
    use super::parse_retention_apply;

    #[test]
    fn the_retention_switch_is_off_unless_deliberately_truthy() {
        for on in ["1", "true", "TRUE", "yes", " on "] {
            assert!(
                parse_retention_apply(Some(on)),
                "{on:?} should switch it on"
            );
        }
        for off in [
            None,
            Some(""),
            Some("  "),
            Some("0"),
            Some("false"),
            Some("no"),
            Some("off"),
            Some("enabled"),
            Some("ture"),
            Some("aply"),
            Some("yes1"),
            Some("2"),
        ] {
            assert!(!parse_retention_apply(off), "{off:?} should leave it off");
        }
    }
}
