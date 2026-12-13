//! `tool_credential_health`: refusal counting and quarantine for a sealed credential alias
//! (SPEC_V2 §11.3; conveyor#2359 P8).
//!
//! The external-call engine records a classified `401`/`403` refusal here, keyed by
//! `(tenant, credential_alias)`. Two refusals inside [`REFUSAL_WINDOW_SECS`] quarantine the
//! alias; [`quarantined_until`] is the pre-dispatch guard the engine answers `409
//! credential_rotation_required` from. Each further quarantine doubles the window up to one hour
//! ([`MAX_QUARANTINE_SECS`]), and any successful call after the window resets the counters.
//!
//! `credential_source` carries the sealed envelope's provenance. Only a `licences`-minted
//! envelope is re-mint eligible; the engine records the request and its upstream-token refresh
//! routine is the only minter. A raw BYO credential is quarantined and notified, never minted.

use chrono::{DateTime, Duration, Utc};
use conveyor_domain::TenantId;
use sqlx::PgPool;

use crate::scope::begin_scoped;

/// The counted refusal window: two refusals inside this many seconds quarantine the alias.
pub const REFUSAL_WINDOW_SECS: i64 = 600;
/// The first quarantine window; each further quarantine doubles it.
pub const BASE_QUARANTINE_SECS: i64 = 60;
/// The backoff cap: one hour.
pub const MAX_QUARANTINE_SECS: i64 = 3600;
/// How many refusals inside the window trigger a quarantine.
pub const REFUSAL_THRESHOLD: i32 = 2;

/// The state after one recorded refusal.
#[derive(Clone, Debug)]
pub struct RefusalState {
    /// The refusals counted in the current window.
    pub refusal_count: i32,
    /// When the quarantine ends, when this refusal opened (or extended) one.
    pub quarantined_until: Option<DateTime<Utc>>,
    /// Whether a licences-sourced envelope was quarantined and may be re-minted.
    pub re_mint: bool,
}

/// The active quarantine for `alias`, or `None` when it is absent or has expired.
///
/// A failed read is the caller's to log: the engine fails open on a health read (a quarantine
/// table outage must not brick every credential), but a recorded quarantine is enforced.
pub async fn quarantined_until(
    pool: &PgPool,
    tenant: TenantId,
    alias: &str,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    let row: Option<Option<DateTime<Utc>>> = sqlx::query_scalar(
        "SELECT quarantined_until
           FROM tool_credential_health
          WHERE tenant_id = $1 AND credential_alias = $2",
    )
    .bind(tenant.as_uuid())
    .bind(alias)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row.flatten().filter(|until| *until > Utc::now()))
}

/// Count one refusal and open (or extend) the quarantine when the threshold is reached.
///
/// `source` is the sealed envelope's `source` member, when it carries one. A `licences` source
/// makes a newly opened quarantine re-mint eligible; every other source is only quarantined.
pub async fn record_refusal(
    pool: &PgPool,
    tenant: TenantId,
    alias: &str,
    source: Option<&str>,
) -> Result<RefusalState, sqlx::Error> {
    let now = Utc::now();
    let mut tx = begin_scoped(pool, tenant).await?;
    // Lock the row so two concurrent refusals cannot both read the old count and write one.
    let row: Option<(i32, Option<DateTime<Utc>>, i32)> = sqlx::query_as(
        "SELECT refusal_count, first_refused_at, quarantine_count
           FROM tool_credential_health
          WHERE tenant_id = $1 AND credential_alias = $2
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(alias)
    .fetch_optional(&mut *tx)
    .await?;

    let (mut count, mut first, mut quarantines) = row.unwrap_or((0, None, 0));
    // A refusal outside the window starts a fresh count: two refusals must be CLOSE together.
    if let Some(at) = first
        && now - at > Duration::seconds(REFUSAL_WINDOW_SECS)
    {
        count = 0;
        first = None;
    }
    count += 1;
    let first = first.unwrap_or(now);

    let mut quarantined_until = None;
    let mut re_mint = false;
    if count >= REFUSAL_THRESHOLD {
        let shift = u32::try_from(quarantines.clamp(0, 8)).unwrap_or(8);
        let window = BASE_QUARANTINE_SECS
            .saturating_mul(1_i64 << shift)
            .min(MAX_QUARANTINE_SECS);
        quarantined_until = Some(now + Duration::seconds(window));
        quarantines += 1;
        re_mint = source == Some("licences");
    }
    let re_mint_at = re_mint.then_some(now);

    sqlx::query(
        "INSERT INTO tool_credential_health
             (tenant_id, credential_alias, refusal_count, first_refused_at, last_refused_at,
              quarantined_until, quarantine_count, credential_source, re_mint_requested_at,
              version, updated_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 1, $5)
         ON CONFLICT (tenant_id, credential_alias) DO UPDATE
            SET refusal_count = EXCLUDED.refusal_count,
                first_refused_at = EXCLUDED.first_refused_at,
                last_refused_at = EXCLUDED.last_refused_at,
                quarantined_until = EXCLUDED.quarantined_until,
                quarantine_count = EXCLUDED.quarantine_count,
                credential_source = COALESCE(EXCLUDED.credential_source,
                                             tool_credential_health.credential_source),
                re_mint_requested_at = COALESCE(EXCLUDED.re_mint_requested_at,
                                                tool_credential_health.re_mint_requested_at),
                version = tool_credential_health.version + 1,
                updated_at = EXCLUDED.updated_at",
    )
    .bind(tenant.as_uuid())
    .bind(alias)
    .bind(count)
    .bind(first)
    .bind(now)
    .bind(quarantined_until)
    .bind(quarantines)
    .bind(source)
    .bind(re_mint_at)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(RefusalState {
        refusal_count: count,
        quarantined_until,
        re_mint,
    })
}

/// A successful call after the window resets the alias: count, first refusal and quarantine.
pub async fn record_success(
    pool: &PgPool,
    tenant: TenantId,
    alias: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    sqlx::query(
        "UPDATE tool_credential_health
            SET refusal_count = 0,
                first_refused_at = NULL,
                quarantined_until = NULL,
                quarantine_count = 0,
                re_mint_requested_at = NULL,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND credential_alias = $2",
    )
    .bind(tenant.as_uuid())
    .bind(alias)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}
