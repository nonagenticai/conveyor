#![forbid(unsafe_code)]
//! The provider-slot sync outbox and last-pushed state (conveyor#3209 P2).
//!
//! Saving, clearing or deleting one of the six slot-synced `tenant_service_endpoint` rows
//! (`embedding`, `reranker`, `llm_medium`, `ocr`, `vlm`, `asr`) enqueues one pending outbox row
//! through the `tenant_service_endpoint_slot_sync` trigger installed by migration 0235. The
//! drainer reads the pending row, reads the current row and sealed token, and pushes the whole
//! provider set to `strata_rag`/`strata_ingest` (`integrations::slot_sync`).
//!
//! `slot_sync_state` remembers the token fingerprint and base URL last pushed per source service
//! so a later save that leaves the tenant token unchanged omits `api_key` and strata keeps its
//! stored secret. A cleared or deleted row sends `null` for the slot and clears this state.
//!
//! Every function takes the caller's already-scoped connection plus the tenant it binds. Both
//! tables carry FORCE RLS (migration 0235).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

/// The six canonical service keys whose registrations mirror into a strata provider slot.
pub const SLOT_SERVICES: [&str; 6] = ["embedding", "reranker", "llm_medium", "ocr", "vlm", "asr"];

/// One outbox row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SlotSyncOutboxRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The source canonical service key (`embedding`, ...).
    pub service: String,
    /// `pending | succeeded | failed`.
    pub status: String,
    /// How many pushes have been attempted.
    pub attempts: i32,
    /// The last push failure, never a secret.
    pub last_error: Option<String>,
    /// When the row was enqueued.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// The last successfully pushed registration state for one source service.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SlotSyncState {
    /// The source canonical service key.
    pub service: String,
    /// Fingerprint of the token last pushed (or kept at strata).
    pub pushed_token_fpr: Option<String>,
    /// Base URL last pushed.
    pub pushed_base_url: Option<String>,
    /// Strata dialect last pushed.
    pub pushed_dialect: Option<String>,
    /// Model last pushed.
    pub pushed_model: Option<String>,
    /// When the state was last written.
    pub pushed_at: Option<DateTime<Utc>>,
}

/// Enqueue one pending update for `service` in the caller's transaction.
///
/// One pending row per `(tenant, service)` is kept: a second save before the drainer runs folds
/// into the same pending row. A failed/succeeded row is left as history and a new pending row is
/// inserted.
pub async fn enqueue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO slot_sync_outbox (tenant_id, service)
         VALUES ($1, $2)
         ON CONFLICT (tenant_id, service) WHERE status = 'pending'
         DO UPDATE SET updated_at = now()
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .fetch_one(conn)
    .await
}

/// The oldest pending outbox row for the tenant, if any.
///
/// Claims the row with `FOR UPDATE SKIP LOCKED` for the rest of the caller's transaction, so two
/// concurrent drainers can never push the same pending row: the loser skips the locked row and
/// sees no work (or a later row) instead of duplicating the provider push.
pub async fn next_pending_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<SlotSyncOutboxRow>, sqlx::Error> {
    sqlx::query_as::<_, SlotSyncOutboxRow>(
        "SELECT id, tenant_id, service, status, attempts, last_error, created_at, updated_at
           FROM slot_sync_outbox
          WHERE tenant_id = $1 AND status = 'pending'
          ORDER BY created_at, id
          LIMIT 1
          FOR UPDATE SKIP LOCKED",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(conn)
    .await
}

/// Every pending outbox row for the tenant, oldest first.
pub async fn pending_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<SlotSyncOutboxRow>, sqlx::Error> {
    sqlx::query_as::<_, SlotSyncOutboxRow>(
        "SELECT id, tenant_id, service, status, attempts, last_error, created_at, updated_at
           FROM slot_sync_outbox
          WHERE tenant_id = $1 AND status = 'pending'
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(conn)
    .await
}

/// Mark one outbox row successfully pushed.
pub async fn mark_succeeded_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE slot_sync_outbox
            SET status = 'succeeded', attempts = attempts + 1, last_error = NULL,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Mark one outbox row skipped successfully (no strata call was made), recording `reason`.
///
/// The row completes as `succeeded` with the skip reason in `last_error` and its `attempts`
/// incremented, so the skip is observable without fabricating a push or failing the outbox
/// (conveyor#3533 P1).
pub async fn mark_skipped_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    reason: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE slot_sync_outbox
            SET status = 'succeeded', attempts = attempts + 1, last_error = $3,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(reason)
    .execute(conn)
    .await?;
    Ok(())
}

/// Mark one outbox row failed with `error` (never a secret).
pub async fn mark_failed_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    error: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE slot_sync_outbox
            SET status = 'failed', attempts = attempts + 1, last_error = $3,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(error)
    .execute(conn)
    .await?;
    Ok(())
}

/// Serialise concurrent syncs against one tenant's strata service for the rest of the transaction.
///
/// The lock is keyed by the strata owner (`strata_rag` / `strata_ingest`), not the source service:
/// the provider-set PUT replaces the whole owner document, so two different source services on
/// the same owner must not read-modify-write it concurrently.
pub async fn lock_owner_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    owner: &str,
) -> Result<(), sqlx::Error> {
    let name = format!("conveyor_slot_sync:{}:{}", tenant.as_uuid(), owner);
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(name)
        .execute(conn)
        .await?;
    Ok(())
}

/// Read the last pushed state for one source service.
pub async fn read_state_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
) -> Result<Option<SlotSyncState>, sqlx::Error> {
    sqlx::query_as::<_, SlotSyncState>(
        "SELECT service, pushed_token_fpr, pushed_base_url, pushed_dialect, pushed_model,
                pushed_at
           FROM slot_sync_state
          WHERE tenant_id = $1 AND service = $2",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .fetch_optional(conn)
    .await
}

/// Record what was last pushed for one source service.
pub async fn write_state_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
    pushed_token_fpr: Option<&str>,
    pushed_base_url: Option<&str>,
    pushed_dialect: Option<&str>,
    pushed_model: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO slot_sync_state
            (tenant_id, service, pushed_token_fpr, pushed_base_url, pushed_dialect, pushed_model,
             pushed_at)
         VALUES ($1, $2, $3, $4, $5, $6, now())
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET pushed_token_fpr = excluded.pushed_token_fpr,
                pushed_base_url = excluded.pushed_base_url,
                pushed_dialect = excluded.pushed_dialect,
                pushed_model = excluded.pushed_model,
                pushed_at = now()",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .bind(pushed_token_fpr)
    .bind(pushed_base_url)
    .bind(pushed_dialect)
    .bind(pushed_model)
    .execute(conn)
    .await?;
    Ok(())
}

/// Forget the last pushed state for one source service (a cleared registration).
pub async fn clear_state_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM slot_sync_state WHERE tenant_id = $1 AND service = $2")
        .bind(tenant.as_uuid())
        .bind(service)
        .execute(conn)
        .await?;
    Ok(())
}
