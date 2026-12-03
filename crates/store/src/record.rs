//! `record_snapshot` — the served standards record's event-driven snapshot (#1212).
//!
//! The record is no longer a GitHub ref behind a cache: a record-changing mutation calls
//! [`bump_tx`] in its own transaction, which advances `record_state.version` and writes one
//! `record_refresh` row (the durable event). The worker writes a [`RecordSnapshotRow`] for a
//! version; the route reads the newest row. The `record-live` ref remains the static/offline
//! export.
//!
//! The mutation and its outbox row share the caller's transaction, so a rolled-back write leaves
//! no refresh. Reads open their own read-only, tenant-scoped transaction.

use std::time::Duration;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::TenantId;
use crate::scope::{begin_scoped, begin_scoped_read_only};
use crate::tenants;

/// The one row per tenant that names the current record version and its served snapshot.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RecordStateRow {
    pub tenant_id: Uuid,
    pub version: i64,
    pub current_snapshot_id: Option<Uuid>,
    pub updated_at: DateTime<Utc>,
}

/// One published snapshot of the record at a version.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RecordSnapshotRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub version: i64,
    pub source_sha: Option<String>,
    pub generated_at: DateTime<Utc>,
    pub json: String,
}

/// One pending refresh in the outbox.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RecordRefreshRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub version: i64,
}

/// What the worker's generator produces for one tenant: the record body and the provenance the
/// snapshot row carries. The generator is a closure, not a wired pipeline, so the worker is
/// testable without the shell; the Deployment supplies the real one.
#[derive(Debug, Clone)]
pub struct Generated {
    pub json: String,
    pub source_sha: String,
    pub generated_at: DateTime<Utc>,
}

/// What one [`run_once`] pass did. `None` from `run_once` means the tenant had no pending
/// refresh; `snapshot_id: None` with an `error` means the generator failed and nothing was
/// written to `record_snapshot`.
#[derive(Debug, Clone)]
pub struct RefreshOutcome {
    pub refresh_id: Uuid,
    pub version: i64,
    pub snapshot_id: Option<Uuid>,
    pub error: Option<String>,
}

/// Advance the record version and append the outbox row, in the caller's transaction.
///
/// Returns the new version. The first bump creates the state row at version 1.
pub async fn bump_tx(tx: &mut PgConnection, tenant: TenantId) -> Result<i64, sqlx::Error> {
    let version: i64 = sqlx::query_scalar(
        "INSERT INTO record_state (tenant_id, version) VALUES ($1, 1) \
         ON CONFLICT (tenant_id) DO UPDATE \
         SET version = record_state.version + 1, updated_at = now() \
         RETURNING version",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO record_refresh (tenant_id, version) VALUES ($1, $2)")
        .bind(tenant.as_uuid())
        .bind(version)
        .execute(&mut *tx)
        .await?;
    Ok(version)
}

/// The tenant's current record state, if it has ever been bumped.
pub async fn state(pool: &PgPool, tenant: TenantId) -> Result<Option<RecordStateRow>, sqlx::Error> {
    let mut tx = begin_scoped_read_only(pool, tenant).await?;
    let row = sqlx::query_as::<_, RecordStateRow>(
        "SELECT tenant_id, version, current_snapshot_id, updated_at \
         FROM record_state WHERE tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}

/// The newest snapshot for the tenant; the route serves this.
pub async fn latest_snapshot(
    pool: &PgPool,
    tenant: TenantId,
) -> Result<Option<RecordSnapshotRow>, sqlx::Error> {
    let mut tx = begin_scoped_read_only(pool, tenant).await?;
    let row = sqlx::query_as::<_, RecordSnapshotRow>(
        "SELECT id, tenant_id, version, source_sha, generated_at, json \
         FROM record_snapshot WHERE tenant_id = $1 \
         ORDER BY version DESC, id DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}

/// Write a snapshot at `version` and make it the current one, in the caller's transaction.
///
/// The table retains the newest two versions (#1212): the route serves the newest, the previous
/// one stays as the rollback and comparison witness, and a mutation per event cannot grow one
/// full record body per bump forever.
pub async fn insert_snapshot_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    version: i64,
    source_sha: Option<&str>,
    generated_at: DateTime<Utc>,
    json: &str,
) -> Result<Uuid, sqlx::Error> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO record_snapshot (tenant_id, version, source_sha, generated_at, json) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(version)
    .bind(source_sha)
    .bind(generated_at)
    .bind(json)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE record_state SET current_snapshot_id = $2, updated_at = now() \
         WHERE tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "DELETE FROM record_snapshot WHERE tenant_id = $1 AND id NOT IN ( \
             SELECT id FROM record_snapshot WHERE tenant_id = $1 \
             ORDER BY version DESC, id DESC LIMIT 2)",
    )
    .bind(tenant.as_uuid())
    .execute(&mut *tx)
    .await?;
    Ok(id)
}

/// The oldest uncompleted refresh, claimed for five minutes. The worker calls this next.
pub async fn claim_refresh(
    pool: &PgPool,
    tenant: TenantId,
) -> Result<Option<RecordRefreshRow>, sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    let row = sqlx::query_as::<_, RecordRefreshRow>(
        "SELECT id, tenant_id, version FROM record_refresh \
         WHERE tenant_id = $1 AND completed_at IS NULL \
           AND (claimed_at IS NULL OR claimed_at < now() - interval '5 minutes') \
         ORDER BY requested_at, id LIMIT 1 FOR UPDATE SKIP LOCKED",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(refresh) = row.as_ref() {
        sqlx::query("UPDATE record_refresh SET claimed_at = now() WHERE id = $1")
            .bind(refresh.id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(row)
}

/// Mark the refresh complete (or failed with `error`) in the caller's transaction.
pub async fn complete_refresh_tx(
    tx: &mut PgConnection,
    id: Uuid,
    error: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE record_refresh SET completed_at = now(), error = $2, claimed_at = NULL \
         WHERE id = $1",
    )
    .bind(id)
    .bind(error)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

// -- The worker -------------------------------------------------------------------------------
//
// One pass claims the tenant's oldest completed-null refresh (the claim commits, so the row is
// fenced for five minutes), runs the generator, and settles the row. Success writes the
// snapshot and the completion in ONE transaction: a crash between them would otherwise leave a
// snapshot at a version whose refresh is still pending, and the next pass would collide with
// the snapshot's `(tenant_id, version)` uniqueness. A generator error writes no snapshot and
// completes the row carrying the error — a deterministic failure must not spin the outbox.
//
// The loop waits a bounded interval between empty passes. It is driven by `tokio::select!`
// against the Deployment's shutdown signal (as the bus relay is), so cancelling the future
// ends it at an await point; there is no cron. The generator is synchronous by design: the
// real pipeline is two subprocesses, so the Deployment calls the loop on a dedicated thread
// rather than on a request-serving worker.

/// How long an idle worker waits before reading the outbox again.
pub const IDLE: Duration = Duration::from_secs(2);

/// Process at most one pending refresh for `tenant`; `None` when the outbox is empty.
///
/// The generator receives the tenant it is generating for. Its body is the record JSON; on
/// `Err` the outbox row is completed with the error and `record_snapshot` is untouched.
pub async fn run_once<F>(
    pool: &PgPool,
    tenant: TenantId,
    generate: &F,
) -> Result<Option<RefreshOutcome>, sqlx::Error>
where
    F: Fn(TenantId) -> Result<Generated, String> + ?Sized,
{
    let Some(refresh) = claim_refresh(pool, tenant).await? else {
        return Ok(None);
    };
    match generate(tenant) {
        Ok(generated) => {
            let mut tx = begin_scoped(pool, tenant).await?;
            let snapshot_id = insert_snapshot_tx(
                &mut tx,
                tenant,
                refresh.version,
                Some(generated.source_sha.as_str()),
                generated.generated_at,
                &generated.json,
            )
            .await?;
            complete_refresh_tx(&mut tx, refresh.id, None).await?;
            tx.commit().await?;
            Ok(Some(RefreshOutcome {
                refresh_id: refresh.id,
                version: refresh.version,
                snapshot_id: Some(snapshot_id),
                error: None,
            }))
        }
        Err(error) => {
            let mut tx = begin_scoped(pool, tenant).await?;
            complete_refresh_tx(&mut tx, refresh.id, Some(error.as_str())).await?;
            tx.commit().await?;
            Ok(Some(RefreshOutcome {
                refresh_id: refresh.id,
                version: refresh.version,
                snapshot_id: None,
                error: Some(error),
            }))
        }
    }
}

/// Sweep every active tenant's outbox forever, sleeping [`IDLE`] between empty passes.
///
/// The generator receives the tenant and its slug: the live pipeline shells out to
/// `conveyor snapshot --tenant <slug>`, and the outbox alone carries only the id. A pass that
/// processed anything repeats immediately, so a backlog drains without waiting a poll interval
/// per row. The caller interrupts by cancelling this future at its shutdown signal; every wait
/// is an await point.
pub async fn run_forever<F>(pool: &PgPool, generate: F)
where
    F: Fn(TenantId, &str) -> Result<Generated, String>,
{
    tracing::info!("record worker polling");
    loop {
        if sweep(pool, &generate).await {
            continue;
        }
        tokio::time::sleep(IDLE).await;
    }
}

/// One pass over every active tenant. Returns `true` when at least one refresh was settled.
async fn sweep<F>(pool: &PgPool, generate: &F) -> bool
where
    F: Fn(TenantId, &str) -> Result<Generated, String> + ?Sized,
{
    let tenants = match tenants::active_ids(pool).await {
        Ok(tenants) => tenants,
        Err(error) => {
            tracing::warn!(%error, "the record worker cannot list tenants; retrying");
            return false;
        }
    };
    let mut worked = false;
    for tenant in tenants {
        let slug = match tenants::slug_by_id(pool, tenant.as_uuid()).await {
            Ok(Some(slug)) => slug,
            Ok(None) => {
                tracing::warn!(%tenant, "an active tenant has no slug; skipped");
                continue;
            }
            Err(error) => {
                tracing::warn!(%tenant, %error, "the record worker cannot read the tenant slug");
                continue;
            }
        };
        match run_once(pool, tenant, &|t: TenantId| generate(t, &slug)).await {
            Ok(Some(outcome)) => {
                worked = true;
                match outcome.error.as_deref() {
                    Some(error) => tracing::warn!(
                        %tenant,
                        version = outcome.version,
                        %error,
                        "the record refresh failed; the outbox row completed with the error"
                    ),
                    None => tracing::info!(
                        %tenant,
                        version = outcome.version,
                        "record snapshot written"
                    ),
                }
            }
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(%tenant, %error, "the record refresh pass failed; retrying");
            }
        }
    }
    worked
}
