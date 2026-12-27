//! `seed-tenant-terms`: put each listed tenant on the standard rate card via billing's own API.
//!
//! Port of the gitops `seed-tenant-terms` ConfigMap script (`seed_tenant_terms.py`; the archived
//! Python licences service never carried it).
//!
//! ⭐ IDEMPOTENCY IS THE ENDPOINT'S, NOT THIS COMMAND'S: `POST /api/config/tenants/{id}/terms`
//! checks for an open access charge and markup rule per row before writing and returns the
//! resulting terms either way. A re-run creates nothing and reports the same terms.
//!
//! ⚠️ POSTS AN EMPTY BODY ON PURPOSE. Every field of `CommercialTermsRequest` is optional and
//! unset means "use the configured default", so the amounts come from billing's own settings.
//!
//! Token resolution, the local role precondition (`license-admin` or `pricing-writer` before any
//! write) and the exit codes are the script's: 0 every listed tenant ends with terms present
//! (empty list is a successful no-op), 1 at least one tenant was refused or ended without
//! persisted terms, 2 the token could not be obtained or carries neither accepted role.

use std::fmt::Write as _;

use serde_json::{Value, json};

use super::terms_common::{
    Outcome, Settings, decode_claims, describe_error, display_value, held_roles, read_tenants,
};

/// The event name shown in the command's own error lines (not a JSON-line command).
pub const EVENT: &str = "seed_tenant_terms";
/// The two roles billing's `require_pricing_writer` accepts.
pub const ACCEPTED: [&str; 2] = ["license-admin", "pricing-writer"];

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
    let usable = held_roles(&claims.roles, &ACCEPTED);
    let _ = writeln!(
        out,
        "roles held that require_pricing_writer accepts: {usable:?}"
    );
    if usable.is_empty() {
        let _ = writeln!(
            out,
            "FATAL token holds none of {ACCEPTED:?}; refusing to attempt writes"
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
        let _ = writeln!(out, "no tenants listed -- nothing to seed");
        return Outcome::ok(out);
    }
    let tenant_count = tenants.len();
    let _ = writeln!(
        out,
        "{tenant_count} tenant(s) to seed against {}",
        settings.metering_url
    );

    let http = match settings.billing(creds) {
        Ok(http) => http,
        Err(error) => {
            let _ = writeln!(out, "FATAL {error}");
            return Outcome::fail(2, out, String::new());
        }
    };

    let mut failed: Vec<String> = Vec::new();
    for tenant in tenants {
        let path = format!("/api/config/tenants/{tenant}/terms");
        match http.post(&path, &json!({})).await {
            Ok((status, body)) if matches!(status.as_u16(), 200 | 201) => {
                let _ = writeln!(out, "OK {tenant}: HTTP {}", status.as_u16());
                let terms = body.get("data").cloned().unwrap_or(Value::Null);
                for name in ["platform_fee", "seat_fee", "markup", "byo_markup"] {
                    let term = terms.get(name);
                    let value = term
                        .and_then(|term| term.get("value"))
                        .cloned()
                        .unwrap_or(Value::Null);
                    let source = term
                        .and_then(|term| term.get("source"))
                        .cloned()
                        .unwrap_or(Value::Null);
                    let _ = writeln!(
                        out,
                        "  {name}: value={} source={}",
                        display_value(&value),
                        display_value(&source)
                    );
                }
                let seat_count = terms.get("seat_count").cloned().unwrap_or(Value::Null);
                let seat_basis = terms.get("seat_basis").cloned().unwrap_or(Value::Null);
                let fully_configured = terms
                    .get("fully_configured")
                    .cloned()
                    .unwrap_or(Value::Null);
                let _ = writeln!(
                    out,
                    "  seat_count={} basis={} fully_configured={}",
                    display_value(&seat_count),
                    display_value(&seat_basis),
                    display_value(&fully_configured)
                );
                if terms.get("fully_configured").and_then(Value::as_bool) != Some(true) {
                    let _ = writeln!(out, "  FAIL fully_configured=false after a 2xx POST");
                    failed.push(tenant);
                }
            }
            Ok((status, _)) => {
                let _ = writeln!(out, "REFUSED {tenant}: HTTP {}", status.as_u16());
                failed.push(tenant);
            }
            Err(error) => {
                let _ = writeln!(out, "REFUSED {tenant}: {}", describe_error(&error));
                failed.push(tenant);
            }
        }
    }

    if !failed.is_empty() {
        let _ = writeln!(out, "FAILED for {} tenant(s): {failed:?}", failed.len());
        return Outcome::fail(1, out, String::new());
    }
    let _ = writeln!(
        out,
        "all {tenant_count} tenant(s) have persisted commercial terms"
    );
    Outcome::ok(out)
}
