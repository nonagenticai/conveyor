//! The paid-only add-on storage: one `license_addon` row per licence add-on.
//!
//! Migration 0009 grants `paid-addon` at 1,000,000,000 tokens/month to every licence on a
//! `claude-code` plan and appends `inference-router:paid-addon` to that plan's entitlements. The
//! plan entitlement is the gate: an add-on row is only exposed on introspection and billed
//! (provision / reconcile / plan-change pushes) when the licence's plan carries the entitlement.

use sqlx::PgPool;
use uuid::Uuid;

/// The add-on code stored in `license_addon.code` and named on introspection.
pub const PAID_ADDON_CODE: &str = "paid-addon";
/// The introspection scope of the paid-only add-on (`addons[].scope`).
pub const PAID_ADDON_SCOPE: &str = "paid";
/// The plan entitlement that carries the paid add-on.
pub const PAID_ADDON_ENTITLEMENT: &str = "inference-router:paid-addon";
/// The billing-side scope marking the separate paid-only budget row.
pub const PAID_ONLY_BUDGET_SCOPE: &str = "paid_only";
/// The monthly paid-only cap in tokens.
pub const PAID_ADDON_CAP_TOKENS: i64 = 1_000_000_000;

/// One `license_addon` row as introspection and metering read it.
#[derive(Debug, Clone, sqlx::FromRow, PartialEq, Eq)]
pub struct LicenceAddon {
    pub code: String,
    pub scope: String,
    pub cap_tokens: i64,
    pub remaining_tokens: i64,
    pub active: bool,
}

/// Every stored add-on on a licence whose plan carries the paid-addon entitlement, ordered by
/// code. A licence without the entitlement (or without rows) returns an empty vector.
pub async fn for_license(
    pool: &PgPool,
    license_id: Uuid,
) -> Result<Vec<LicenceAddon>, sqlx::Error> {
    sqlx::query_as(
        "SELECT la.code, la.scope, la.cap_tokens, la.remaining_tokens, la.active
           FROM license_addon la
           JOIN license l ON l.id = la.license_id
           JOIN plan p ON p.id = l.plan_id
          WHERE la.license_id = $1
            AND $2 = ANY(p.entitlements)
          ORDER BY la.code",
    )
    .bind(license_id)
    .bind(PAID_ADDON_ENTITLEMENT)
    .fetch_all(pool)
    .await
}

/// The monthly cap of a licence's ACTIVE paid-only add-on, or `None` when the licence carries
/// none. This is the single probe every billing push uses.
pub async fn active_paid_addon_cap(
    pool: &PgPool,
    license_id: Uuid,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT la.cap_tokens
           FROM license_addon la
           JOIN license l ON l.id = la.license_id
           JOIN plan p ON p.id = l.plan_id
          WHERE la.license_id = $1
            AND la.code = $2
            AND la.scope = $3
            AND la.active = true
            AND $4 = ANY(p.entitlements)
          ORDER BY la.code
          LIMIT 1",
    )
    .bind(license_id)
    .bind(PAID_ADDON_CODE)
    .bind(PAID_ADDON_SCOPE)
    .bind(PAID_ADDON_ENTITLEMENT)
    .fetch_optional(pool)
    .await
}
