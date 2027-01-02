#![forbid(unsafe_code)]
//! The provider-slot sync outbox and last-pushed state (conveyor#3209 P2; operator replay
//! conveyor#3772).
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
//! A failed row is terminal for the drainer: `next_pending_tx` selects only `status='pending'`.
//! Recovery is the explicit operator transition [`replay_failed_tx`]: it serialises with the
//! enqueue trigger and [`enqueue_tx`] through a transaction advisory lock on `(tenant, service)`,
//! locks the row `FOR UPDATE`, moves `failed -> pending` (or folds the failure into an existing
//! pending row for the same service and marks the source `folded` with `folded_into`), records
//! `replayed_at` / `replayed_by` and appends to the append-only `slot_sync_outbox_history`.
//!
//! Every function takes the caller's already-scoped connection plus the tenant it binds. Both
//! tables carry FORCE RLS (migration 0235); the history table does too (migration 0336).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

/// The six canonical service keys whose registrations mirror into a strata provider slot.
pub const SLOT_SERVICES: [&str; 6] = ["embedding", "reranker", "llm_medium", "ocr", "vlm", "asr"];

/// The configured maximum number of outbox rows one list page returns.
pub const SLOT_SYNC_LIST_LIMIT: i64 = 200;

/// The shared column projection of `slot_sync_outbox`.
const ROW_COLUMNS: &str = "id, tenant_id, service, status, attempts, last_error, skip_reason, \
     replayed_at, replayed_by, folded_into, created_at, updated_at";

/// One outbox row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SlotSyncOutboxRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The source canonical service key (`embedding`, ...).
    pub service: String,
    /// `pending | succeeded | failed | folded`.
    pub status: String,
    /// How many pushes have been attempted (preserved across a replay).
    pub attempts: i32,
    /// The last push failure, never a secret.
    pub last_error: Option<String>,
    /// The reason a skipped push completed without calling strata (never a failure).
    pub skip_reason: Option<String>,
    /// When the row was last explicitly replayed, if ever.
    pub replayed_at: Option<DateTime<Utc>>,
    /// The actor who last replayed the row, if ever.
    pub replayed_by: Option<Uuid>,
    /// For a `folded` source row: the pending row the replay folded it into.
    pub folded_into: Option<Uuid>,
    /// When the row was enqueued.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// One append-only attempt/replay history row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SlotSyncOutboxHistoryRow {
    /// History row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The outbox row this event belongs to.
    pub outbox_id: Uuid,
    /// `attempt | replay | fold`.
    pub kind: String,
    /// Attempt ordinal for `attempt`; replay ordinal for `replay` / `fold`.
    pub epoch: i32,
    /// The outbox row's attempt count at the event.
    pub attempts: i32,
    /// The actor for a replay/fold; `None` for a drainer attempt.
    pub actor_id: Option<Uuid>,
    /// Sanitized error / skip reason, or the fold counterpart id.
    pub detail: Option<String>,
    /// When the history row was written.
    pub created_at: DateTime<Utc>,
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

/// Per-status counts over the full (service-filtered) tenant set, ignoring page bounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlotSyncCounts {
    /// Rows waiting for the drainer.
    pub pending: i64,
    /// Rows that completed successfully.
    pub succeeded: i64,
    /// Rows whose last push failed.
    pub failed: i64,
    /// Failed rows that folded into an existing pending row.
    pub folded: i64,
    /// The sum of all statuses.
    pub total: i64,
}

/// One keyset page of the tenant's outbox rows, newest first.
#[derive(Clone, Debug)]
pub struct SlotSyncListPage {
    /// The page rows.
    pub rows: Vec<SlotSyncOutboxRow>,
    /// The cursor to pass for the next page, when truncated.
    pub next_cursor: Option<(DateTime<Utc>, Uuid)>,
    /// Whether more matching rows exist beyond this page.
    pub truncated: bool,
    /// Per-status counts over the full service-filtered set.
    pub counts: SlotSyncCounts,
}

/// Why a replay could not be performed.
#[derive(Debug, thiserror::Error)]
pub enum ReplayError {
    /// The database read/write failed.
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    /// No outbox row matches the selector in this tenant.
    #[error("no slot_sync_outbox row matches the selector")]
    NotFound,
    /// The row's status is not replayable.
    #[error("slot_sync_outbox row is {status} and cannot be replayed")]
    NotReplayable {
        /// The current status.
        status: String,
    },
    /// A service-only selector matched more than one failed row.
    #[error("service {service} has {count} failed rows; pass the row id")]
    Ambiguous {
        /// The requested service.
        service: String,
        /// How many failed rows matched.
        count: i64,
    },
}

/// What one replay call did.
#[derive(Clone, Debug)]
pub struct ReplayResult {
    /// The row returned to the caller: the replayed (now pending) row; the unchanged pending row
    /// for an idempotent call; or the `folded` source row when it folded into a pending target.
    pub row: SlotSyncOutboxRow,
    /// The failed source row id (for a fold this differs from `row.id` only when an idempotent
    /// call returns the pending target after an earlier fold).
    pub source_id: Uuid,
    /// The pending target row id on a fold (or on the idempotent replay of a folded source).
    pub target_id: Option<Uuid>,
    /// True when this call folded the failed source into an existing pending row.
    pub folded: bool,
    /// True when the selector resolved to an already-pending row and nothing changed.
    pub already_pending: bool,
    /// The replay epoch recorded for a state transition; `None` when nothing changed.
    pub replay_epoch: Option<i32>,
    /// The source row's attempts before the transition (for the audit payload).
    pub attempts: i32,
    /// The source row's last_error before the transition (for the audit payload).
    pub last_error: Option<String>,
}

/// Serialise enqueue and replay for one `(tenant, service)` for the rest of the transaction.
///
/// The same key (`conveyor_slot_sync_row:<tenant>:<service>`) is taken by the enqueue triggers
/// installed by migration 0336, by [`enqueue_tx`] and by [`replay_failed_tx`].
async fn lock_service_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
) -> Result<(), sqlx::Error> {
    let name = format!("conveyor_slot_sync_row:{}:{}", tenant.as_uuid(), service);
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(name)
        .execute(conn)
        .await?;
    Ok(())
}

/// Enqueue one pending update for `service` in the caller's transaction.
///
/// One pending row per `(tenant, service)` is kept: a second save before the drainer runs folds
/// into the same pending row. A failed/succeeded/folded row is left as history and a new pending
/// row is inserted.
pub async fn enqueue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
) -> Result<Uuid, sqlx::Error> {
    lock_service_tx(&mut *conn, tenant, service).await?;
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

/// Enqueue every service whose latest outbox row was skipped with the reason code `code`
/// (`<code>: ...`), and return those services.
///
/// Rows skipped before migration 0336 kept the reason in `last_error`. The skipped rows stay as
/// history; [`enqueue_tx`] adds the pending row, which then is the latest, so a second call
/// enqueues nothing.
pub async fn requeue_skipped_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    code: &str,
) -> Result<Vec<String>, sqlx::Error> {
    let services: Vec<String> = sqlx::query_scalar(
        "SELECT service
           FROM (SELECT DISTINCT ON (service)
                        service, status, COALESCE(skip_reason, last_error) AS reason
                   FROM slot_sync_outbox
                  WHERE tenant_id = $1
                  ORDER BY service, created_at DESC, id DESC) latest
          WHERE status = 'succeeded' AND starts_with(reason, $2 || ':')
          ORDER BY service",
    )
    .bind(tenant.as_uuid())
    .bind(code)
    .fetch_all(&mut *conn)
    .await?;
    for service in &services {
        enqueue_tx(&mut *conn, tenant, service).await?;
    }
    Ok(services)
}

/// The oldest pending outbox row for the tenant, if any.
///
/// Claims the row with `FOR UPDATE SKIP LOCKED` for the rest of the caller's transaction, so two
/// concurrent drainers can never push the same pending row: the loser skips the locked row and
/// sees no work (or a later row) instead of duplicating the provider push. A `failed` row is
/// never selected — only an explicit replay re-queues it.
pub async fn next_pending_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<SlotSyncOutboxRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {ROW_COLUMNS}
           FROM slot_sync_outbox
          WHERE tenant_id = $1 AND status = 'pending'
          ORDER BY created_at, id
          LIMIT 1
          FOR UPDATE SKIP LOCKED"
    );
    sqlx::query_as::<_, SlotSyncOutboxRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_optional(conn)
        .await
}

/// Every pending outbox row for the tenant, oldest first.
pub async fn pending_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<SlotSyncOutboxRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {ROW_COLUMNS}
           FROM slot_sync_outbox
          WHERE tenant_id = $1 AND status = 'pending'
          ORDER BY created_at, id"
    );
    sqlx::query_as::<_, SlotSyncOutboxRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(conn)
        .await
}

/// Read one outbox row of this tenant, without locking it.
pub async fn read_row_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<SlotSyncOutboxRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {ROW_COLUMNS}
           FROM slot_sync_outbox
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as::<_, SlotSyncOutboxRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(conn)
        .await
}

async fn read_row_for_update_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<SlotSyncOutboxRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {ROW_COLUMNS}
           FROM slot_sync_outbox
          WHERE tenant_id = $1 AND id = $2
          FOR UPDATE"
    );
    sqlx::query_as::<_, SlotSyncOutboxRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(conn)
        .await
}

/// One keyset page of the tenant's outbox rows, newest first.
///
/// `status` and `service` are optional equality filters; `cursor` is the decoded
/// `(created_at, id)` of the previous page's last row (encode/decode with
/// [`crate::actions::encode_time_cursor`] / [`crate::actions::decode_time_cursor`]). `counts`
/// covers the full service-filtered set (ignoring status and cursor) so failures beyond the page
/// stay discoverable and counted.
pub async fn list_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    service: Option<&str>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<SlotSyncListPage, sqlx::Error> {
    let limit = limit.clamp(1, SLOT_SYNC_LIST_LIMIT);
    let fetch = limit.saturating_add(1);
    let sql = format!(
        "SELECT {ROW_COLUMNS}
           FROM slot_sync_outbox
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
            AND ($3::text IS NULL OR service = $3)
            AND ($4::timestamptz IS NULL OR (created_at, id) < ($4, $5))
          ORDER BY created_at DESC, id DESC
          LIMIT $6"
    );
    let mut rows: Vec<SlotSyncOutboxRow> =
        sqlx::query_as::<_, SlotSyncOutboxRow>(sqlx::AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .bind(status)
            .bind(service)
            .bind(cursor.map(|value| value.0))
            .bind(cursor.map(|value| value.1))
            .bind(fetch)
            .fetch_all(&mut *conn)
            .await?;
    let truncated = rows.len() as i64 > limit;
    if truncated {
        rows.pop();
    }
    let next_cursor = if truncated {
        rows.last().map(|row| (row.created_at, row.id))
    } else {
        None
    };
    let (pending, succeeded, failed, folded, total): (i64, i64, i64, i64, i64) =
        sqlx::query_as::<_, (i64, i64, i64, i64, i64)>(
            "SELECT count(*) FILTER (WHERE status = 'pending')::bigint,
                    count(*) FILTER (WHERE status = 'succeeded')::bigint,
                    count(*) FILTER (WHERE status = 'failed')::bigint,
                    count(*) FILTER (WHERE status = 'folded')::bigint,
                    count(*)::bigint
               FROM slot_sync_outbox
              WHERE tenant_id = $1 AND ($2::text IS NULL OR service = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(service)
        .fetch_one(&mut *conn)
        .await?;
    Ok(SlotSyncListPage {
        rows,
        next_cursor,
        truncated,
        counts: SlotSyncCounts {
            pending,
            succeeded,
            failed,
            folded,
            total,
        },
    })
}

/// Every append-only history row for one outbox row of this tenant, oldest first.
pub async fn history_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    outbox_id: Uuid,
) -> Result<Vec<SlotSyncOutboxHistoryRow>, sqlx::Error> {
    sqlx::query_as::<_, SlotSyncOutboxHistoryRow>(
        "SELECT id, tenant_id, outbox_id, kind, epoch, attempts, actor_id, detail, created_at
           FROM slot_sync_outbox_history
          WHERE tenant_id = $1 AND outbox_id = $2
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(outbox_id)
    .fetch_all(conn)
    .await
}

#[allow(clippy::too_many_arguments)]
async fn append_history_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    outbox_id: Uuid,
    kind: &str,
    epoch: i32,
    attempts: i32,
    actor_id: Option<Uuid>,
    detail: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO slot_sync_outbox_history
            (tenant_id, outbox_id, kind, epoch, attempts, actor_id, detail)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(tenant.as_uuid())
    .bind(outbox_id)
    .bind(kind)
    .bind(epoch)
    .bind(attempts)
    .bind(actor_id)
    .bind(detail)
    .execute(conn)
    .await?;
    Ok(())
}

async fn next_replay_epoch_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    outbox_id: Uuid,
) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE(MAX(epoch), 0) + 1
           FROM slot_sync_outbox_history
          WHERE tenant_id = $1 AND outbox_id = $2 AND kind IN ('replay', 'fold')",
    )
    .bind(tenant.as_uuid())
    .bind(outbox_id)
    .fetch_one(conn)
    .await
}

/// Mark one outbox row successfully pushed.
pub async fn mark_succeeded_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    let attempts: Option<i32> = sqlx::query_scalar(
        "UPDATE slot_sync_outbox
            SET status = 'succeeded', attempts = attempts + 1, last_error = NULL,
                skip_reason = NULL, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING attempts",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(attempts) = attempts {
        append_history_tx(
            &mut *conn, tenant, id, "attempt", attempts, attempts, None, None,
        )
        .await?;
    }
    Ok(())
}

/// Mark one outbox row skipped successfully (no strata call was made), recording `reason`.
///
/// The row completes as `succeeded` with the skip reason in its own `skip_reason` column (never
/// `last_error`) and its `attempts` incremented, so the skip is observable without fabricating a
/// push or failing the outbox (conveyor#3533 P1; conveyor#3772 P3).
pub async fn mark_skipped_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    reason: &str,
) -> Result<(), sqlx::Error> {
    let attempts: Option<i32> = sqlx::query_scalar(
        "UPDATE slot_sync_outbox
            SET status = 'succeeded', attempts = attempts + 1, last_error = NULL,
                skip_reason = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING attempts",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(reason)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(attempts) = attempts {
        append_history_tx(
            &mut *conn,
            tenant,
            id,
            "attempt",
            attempts,
            attempts,
            None,
            Some(reason),
        )
        .await?;
    }
    Ok(())
}

/// Mark one outbox row failed with `error` (already sanitised by the caller, never a secret).
pub async fn mark_failed_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    error: &str,
) -> Result<(), sqlx::Error> {
    let attempts: Option<i32> = sqlx::query_scalar(
        "UPDATE slot_sync_outbox
            SET status = 'failed', attempts = attempts + 1, last_error = $3,
                skip_reason = NULL, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING attempts",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(error)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(attempts) = attempts {
        append_history_tx(
            &mut *conn,
            tenant,
            id,
            "attempt",
            attempts,
            attempts,
            None,
            Some(error),
        )
        .await?;
    }
    Ok(())
}

fn already_pending_result(
    row: SlotSyncOutboxRow,
    source_id: Uuid,
    target_id: Option<Uuid>,
    attempts: i32,
    last_error: Option<String>,
) -> ReplayResult {
    ReplayResult {
        row,
        source_id,
        target_id,
        folded: false,
        already_pending: true,
        replay_epoch: None,
        attempts,
        last_error,
    }
}

/// Apply the replay transition to one row already locked `FOR UPDATE` under the service lock.
async fn replay_locked_row_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: Uuid,
    row: SlotSyncOutboxRow,
) -> Result<ReplayResult, ReplayError> {
    match row.status.as_str() {
        "pending" => {
            let attempts = row.attempts;
            let last_error = row.last_error.clone();
            Ok(already_pending_result(
                row.clone(),
                row.id,
                None,
                attempts,
                last_error,
            ))
        }
        "failed" => {
            let source_attempts = row.attempts;
            let source_last_error = row.last_error.clone();
            // An existing pending row for the same (tenant, service) is the fold target. The
            // advisory lock keeps enqueue from racing this check; the unique partial index
            // remains the backstop.
            let sql = format!(
                "SELECT {ROW_COLUMNS}
                   FROM slot_sync_outbox
                  WHERE tenant_id = $1 AND service = $2 AND status = 'pending'
                  LIMIT 1
                  FOR UPDATE"
            );
            let target: Option<SlotSyncOutboxRow> =
                sqlx::query_as::<_, SlotSyncOutboxRow>(sqlx::AssertSqlSafe(sql))
                    .bind(tenant.as_uuid())
                    .bind(&row.service)
                    .fetch_optional(&mut *conn)
                    .await?;
            if let Some(target) = target {
                let sql = format!(
                    "UPDATE slot_sync_outbox
                        SET attempts = GREATEST(attempts, $3),
                            last_error = COALESCE($4, last_error),
                            updated_at = now()
                      WHERE tenant_id = $1 AND id = $2
                      RETURNING {ROW_COLUMNS}"
                );
                let target: SlotSyncOutboxRow =
                    sqlx::query_as::<_, SlotSyncOutboxRow>(sqlx::AssertSqlSafe(sql))
                        .bind(tenant.as_uuid())
                        .bind(target.id)
                        .bind(source_attempts)
                        .bind(source_last_error.as_deref())
                        .fetch_one(&mut *conn)
                        .await?;
                let target_epoch = next_replay_epoch_tx(&mut *conn, tenant, target.id).await?;
                append_history_tx(
                    &mut *conn,
                    tenant,
                    target.id,
                    "replay",
                    target_epoch,
                    target.attempts,
                    Some(actor),
                    Some(&format!("folded_from:{}", row.id)),
                )
                .await?;
                let source_epoch = next_replay_epoch_tx(&mut *conn, tenant, row.id).await?;
                append_history_tx(
                    &mut *conn,
                    tenant,
                    row.id,
                    "fold",
                    source_epoch,
                    source_attempts,
                    Some(actor),
                    Some(&target.id.to_string()),
                )
                .await?;
                let sql = format!(
                    "UPDATE slot_sync_outbox
                        SET status = 'folded', folded_into = $3, replayed_at = now(),
                            replayed_by = $4, updated_at = now()
                      WHERE tenant_id = $1 AND id = $2
                      RETURNING {ROW_COLUMNS}"
                );
                let source: SlotSyncOutboxRow =
                    sqlx::query_as::<_, SlotSyncOutboxRow>(sqlx::AssertSqlSafe(sql))
                        .bind(tenant.as_uuid())
                        .bind(row.id)
                        .bind(target.id)
                        .bind(actor)
                        .fetch_one(&mut *conn)
                        .await?;
                return Ok(ReplayResult {
                    row: source,
                    source_id: row.id,
                    target_id: Some(target.id),
                    folded: true,
                    already_pending: false,
                    replay_epoch: Some(target_epoch),
                    attempts: source_attempts,
                    last_error: source_last_error,
                });
            }
            let epoch = next_replay_epoch_tx(&mut *conn, tenant, row.id).await?;
            let sql = format!(
                "UPDATE slot_sync_outbox
                    SET status = 'pending', replayed_at = now(), replayed_by = $3,
                        updated_at = now()
                  WHERE tenant_id = $1 AND id = $2
                  RETURNING {ROW_COLUMNS}"
            );
            let updated: SlotSyncOutboxRow =
                sqlx::query_as::<_, SlotSyncOutboxRow>(sqlx::AssertSqlSafe(sql))
                    .bind(tenant.as_uuid())
                    .bind(row.id)
                    .bind(actor)
                    .fetch_one(&mut *conn)
                    .await?;
            append_history_tx(
                &mut *conn,
                tenant,
                row.id,
                "replay",
                epoch,
                updated.attempts,
                Some(actor),
                None,
            )
            .await?;
            Ok(ReplayResult {
                row: updated,
                source_id: row.id,
                target_id: None,
                folded: false,
                already_pending: false,
                replay_epoch: Some(epoch),
                attempts: source_attempts,
                last_error: source_last_error,
            })
        }
        "folded" => {
            // Replaying the same folded source id again is idempotent while its target is still
            // pending: return that pending row unchanged.
            if let Some(target_id) = row.folded_into
                && let Some(target) = read_row_for_update_tx(&mut *conn, tenant, target_id).await?
                && target.status == "pending"
            {
                let attempts = row.attempts;
                let last_error = row.last_error.clone();
                return Ok(already_pending_result(
                    target,
                    row.id,
                    Some(target_id),
                    attempts,
                    last_error,
                ));
            }
            Err(ReplayError::NotReplayable {
                status: "folded".to_owned(),
            })
        }
        other => Err(ReplayError::NotReplayable {
            status: other.to_owned(),
        }),
    }
}

/// Explicitly replay a failed outbox row back to `pending` (or fold it into an existing pending
/// row for the same service).
///
/// `id` selects one row; `service` alone selects the single failed row for that service, refuses
/// an ambiguous multi-failed service with [`ReplayError::Ambiguous`], returns the pending row
/// unchanged when no failure exists but a pending row does, and refuses a succeeded/folded row.
/// Serialises with enqueue through the `(tenant, service)` advisory lock and re-reads the row
/// `FOR UPDATE`, so concurrent replays transition once and the later caller returns the pending
/// row unchanged.
pub async fn replay_failed_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: Uuid,
    id: Option<Uuid>,
    service: Option<&str>,
) -> Result<ReplayResult, ReplayError> {
    if let Some(id) = id {
        let Some(existing) = read_row_tx(&mut *conn, tenant, id).await? else {
            return Err(ReplayError::NotFound);
        };
        if let Some(service) = service
            && existing.service != service
        {
            return Err(ReplayError::NotFound);
        }
        lock_service_tx(&mut *conn, tenant, &existing.service)
            .await
            .map_err(ReplayError::Database)?;
        let Some(row) = read_row_for_update_tx(&mut *conn, tenant, id).await? else {
            return Err(ReplayError::NotFound);
        };
        return replay_locked_row_tx(&mut *conn, tenant, actor, row).await;
    }
    let Some(service) = service else {
        return Err(ReplayError::NotFound);
    };
    lock_service_tx(&mut *conn, tenant, service)
        .await
        .map_err(ReplayError::Database)?;
    let sql = format!(
        "SELECT {ROW_COLUMNS}
           FROM slot_sync_outbox
          WHERE tenant_id = $1 AND service = $2 AND status = 'failed' AND folded_into IS NULL
          ORDER BY updated_at DESC, id DESC
          FOR UPDATE"
    );
    let failed: Vec<SlotSyncOutboxRow> =
        sqlx::query_as::<_, SlotSyncOutboxRow>(sqlx::AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .bind(service)
            .fetch_all(&mut *conn)
            .await?;
    if failed.len() > 1 {
        return Err(ReplayError::Ambiguous {
            service: service.to_owned(),
            count: failed.len() as i64,
        });
    }
    if let Some(row) = failed.into_iter().next() {
        return replay_locked_row_tx(&mut *conn, tenant, actor, row).await;
    }
    let sql = format!(
        "SELECT {ROW_COLUMNS}
           FROM slot_sync_outbox
          WHERE tenant_id = $1 AND service = $2 AND status = 'pending'
          LIMIT 1
          FOR UPDATE"
    );
    if let Some(row) = sqlx::query_as::<_, SlotSyncOutboxRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(service)
        .fetch_optional(&mut *conn)
        .await?
    {
        let attempts = row.attempts;
        let last_error = row.last_error.clone();
        let id = row.id;
        return Ok(already_pending_result(row, id, None, attempts, last_error));
    }
    let sql = format!(
        "SELECT {ROW_COLUMNS}
           FROM slot_sync_outbox
          WHERE tenant_id = $1 AND service = $2
          ORDER BY updated_at DESC, id DESC
          LIMIT 1
          FOR UPDATE"
    );
    if let Some(row) = sqlx::query_as::<_, SlotSyncOutboxRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(service)
        .fetch_optional(&mut *conn)
        .await?
    {
        return Err(ReplayError::NotReplayable { status: row.status });
    }
    Err(ReplayError::NotFound)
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
