//! The durable job queue: claim, fenced finish, and the lease-expiry reclaim.
//!
//! Data-architecture §4 and CONTRACT §7 fix three properties, and this module is where all
//! three live:
//!
//! 1. **Claim is `FOR UPDATE SKIP LOCKED`** with a fenced `lease_token` and a lease window.
//! 2. **Expired-lease reclaim.** A worker killed with `SIGKILL` leaves its row `running`;
//!    no cleanup path runs. The claim query therefore also selects
//!    `status='running' AND lease_until < now()`, so the row is reclaimed on the next poll
//!    — `attempts` increments and a NEW token is issued.
//! 3. **A stale token writes nothing.** Every finish/retry statement is guarded by
//!    `status='running' AND lease_token = $token`; the killed worker's token no longer
//!    matches, so its late write affects zero rows.
//!
//! `max_attempts` exhaustion is decided in the database, not in the handler: a running row
//! whose lease expired at or past `max_attempts` is marked `dead` before the next claim, and
//! a retry requested at the last attempt also lands `dead`.
//!
//! Every public database function takes a [`TenantId`] and opens its own [`begin_scoped`]
//! transaction, except [`claim_batch_tx`], which runs on a caller-scoped connection and shares
//! the caller's transaction; a `max = 0` claim returns before opening anything. The internal
//! `reap_exhausted` runs on the caller's
//! already-scoped connection, and `truncate` touches no database. The worker iterates tenants
//! (the `tenant` table has no RLS) instead of using a `BYPASSRLS` role that S2-D3 deliberately
//! does not create.

use std::time::Duration;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::scope::begin_scoped;

/// `JOB_LEASE_SECS`'s default; the process sets it from the environment.
pub const DEFAULT_LEASE_SECS: i64 = 60;

/// `last_error` is cut to this many characters before storage.
pub const MAX_ERROR_CHARS: usize = 2000;

/// The default retry delay after a retryable handler failure.
pub const RETRY_AFTER: Duration = Duration::from_secs(30);

/// One `job` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Job {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub kind: String,
    pub dedupe_key: String,
    pub status: String,
    pub payload: Value,
    pub run_after: DateTime<Utc>,
    pub attempts: i32,
    pub max_attempts: i32,
    pub lease_until: Option<DateTime<Utc>>,
    pub lease_token: Option<Uuid>,
    /// True when the last claim was a CONTINUATION of an attempt already counted (`defer`).
    ///
    /// A dispatched pod outlives the worker's claim: the poll defers between cycles, which leaves
    /// the row `pending` with no lease. This flag is what distinguishes "between two polls of the
    /// same attempt" from "a fresh job nobody is working", and the job byte routes depend on that
    /// distinction — see `conveyor_api::job_routes::fence`.
    pub continuation: bool,
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Job {
    /// The tenant as a typed id. A nil `tenant_id` cannot come from the schema (the column
    /// is `NOT NULL DEFAULT app_current_tenant()` and the scope refuses nil), so this is a
    /// programmer-error path, not a data path.
    pub fn tenant(&self) -> Result<TenantId, conveyor_domain::IdError> {
        TenantId::from_uuid(self.tenant_id)
    }

    /// The token a finish must present.
    pub fn lease_token(&self) -> Option<Uuid> {
        self.lease_token
    }
}

/// What a fenced finish produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finish {
    /// False when the lease was lost: nothing was written.
    pub changed: bool,
    /// The status the row now holds (`succeeded`, `pending` or `dead`), when changed.
    pub status: Option<String>,
}

const COLUMNS: &str = "id, tenant_id, kind, dedupe_key, status, payload, run_after, attempts, \
                       max_attempts, lease_until, lease_token, continuation, last_error, \
                       created_at, updated_at";

/// Mark every expired-lease row that has no attempt left as `dead`.
///
/// Runs in the caller's scoped transaction before the claim, so the claim never hands out
/// a row that must die. Returns the number of rows dead-lettered.
async fn reap_exhausted(conn: &mut sqlx::PgConnection) -> Result<u64, sqlx::Error> {
    let rows = sqlx::query(
        "UPDATE job
            SET status = 'dead',
                last_error = coalesce(last_error, 'lease expired after the maximum attempts'),
                lease_until = NULL,
                lease_token = NULL,
                updated_at = now()
          WHERE status = 'running'
            AND lease_until < now()
            AND attempts >= max_attempts",
    )
    .execute(conn)
    .await?
    .rows_affected();
    Ok(rows)
}

/// Claim one due job for `tenant`, or `None`.
///
/// The claim covers both `pending AND run_after <= now()` and the reclaim arm
/// `running AND lease_until < now()` (data-architecture §4, S02 §6 step 12). With no kind
/// filter it is the general drain, exactly as before [`claim_with`] existed.
pub async fn claim(
    pool: &PgPool,
    tenant: TenantId,
    lease_secs: i64,
) -> Result<Option<Job>, sqlx::Error> {
    claim_with(pool, tenant, lease_secs, None).await
}

/// Claim one due job, optionally restricted to `kinds`.
///
/// A worker that drains one family (`delivery.send`, `run.execute`) must not pick up an
/// unrelated kind and starve its own queue behind it; the filter is part of the same
/// `FOR UPDATE SKIP LOCKED` statement, never a post-claim check that would have to release
/// the row. `None` is the unfiltered claim and is what [`claim`] delegates with.
pub async fn claim_with(
    pool: &PgPool,
    tenant: TenantId,
    lease_secs: i64,
    kinds: Option<&[&str]>,
) -> Result<Option<Job>, sqlx::Error> {
    Ok(claim_batch(pool, tenant, lease_secs, kinds, 1).await?.pop())
}

/// Claim up to `max` due jobs for `tenant` in one scoped transaction.
///
/// The worker's tick claims its batch here rather than one job at a time: the transaction, the
/// tenant GUC and [`reap_exhausted`] are paid once per batch instead of once per job. The claim
/// is the statement the single claim always ran, with `LIMIT $3`; `max = 0` claims nothing and
/// opens no transaction.
pub async fn claim_batch(
    pool: &PgPool,
    tenant: TenantId,
    lease_secs: i64,
    kinds: Option<&[&str]>,
    max: usize,
) -> Result<Vec<Job>, sqlx::Error> {
    if max == 0 {
        return Ok(Vec::new());
    }
    let mut tx = begin_scoped(pool, tenant).await?;
    let jobs = claim_batch_tx(&mut tx, lease_secs, kinds, max).await?;
    tx.commit().await?;
    Ok(jobs)
}

/// The claim body, on an already-scoped connection.
///
/// Split from [`claim_batch`] so a caller that shares its transaction — a handler's `_tx`
/// write, or a test holding two claims open to prove `SKIP LOCKED` — runs the same statement
/// without the commit. `conn` must already carry the tenant scope. The reap runs first, in
/// this transaction, for the reason on [`reap_exhausted`]. `max = 0` claims nothing and does
/// not reap, exactly as [`claim_batch`] does.
pub async fn claim_batch_tx(
    conn: &mut PgConnection,
    lease_secs: i64,
    kinds: Option<&[&str]>,
    max: usize,
) -> Result<Vec<Job>, sqlx::Error> {
    if max == 0 {
        return Ok(Vec::new());
    }
    let lease_secs = lease_secs.max(1);
    // `LIMIT` is an i64. An absurd `usize` must not wrap negative and turn the claim into a
    // database error; the batch is bounded by the caller's permits, and this only guards the
    // public API.
    let max = i64::try_from(max).unwrap_or(i64::MAX);
    let kinds: Option<Vec<String>> = kinds.map(|kinds| {
        kinds
            .iter()
            .map(|kind| (*kind).to_owned())
            .collect::<Vec<String>>()
    });
    reap_exhausted(&mut *conn).await?;

    let sql = format!(
        // The CTE renames `id` to `job_id`: an unqualified `RETURNING id` with `due` in the
        // FROM list is ambiguous, and PostgreSQL refuses the statement.
        //
        // **A local andon cord filters the claim (SPEC_V2 D78, issue #1258 P3).** A job whose
        // payload names a run, card or project resolves to that row's project, its project's
        // programme and (for a card) its work package; a job whose row matches an engaged local
        // cord stays `pending` and is never leased. The tenant cord is not repeated here: the
        // worker narrows the claim to `ANDON_ALLOWED_KINDS` through `$2` for it, and a job with
        // no resolvable row (a sweep, a prune) belongs to the tenant, not to a local scope.
        // The predicate reads `andon_state` in the claim's own transaction, never a cache,
        // exactly like the action paths stop on the same rows.
        "WITH due AS (
             SELECT job.id AS job_id
               FROM job
               LEFT JOIN LATERAL (
                    SELECT CASE WHEN pg_input_is_valid(job.payload->>'run_id', 'uuid')
                                THEN (job.payload->>'run_id')::uuid END AS run_id,
                           CASE WHEN pg_input_is_valid(job.payload->>'card_id', 'uuid')
                                THEN (job.payload->>'card_id')::uuid END AS card_id,
                           CASE WHEN pg_input_is_valid(job.payload->>'project_id', 'uuid')
                                THEN (job.payload->>'project_id')::uuid END AS project_id
               ) ref ON true
               LEFT JOIN run r
                      ON r.tenant_id = job.tenant_id AND r.id = ref.run_id
               LEFT JOIN card c
                      ON c.tenant_id = job.tenant_id AND c.id = ref.card_id
               LEFT JOIN board b
                      ON b.tenant_id = job.tenant_id AND b.id = c.board_id
               LEFT JOIN project p
                      ON p.tenant_id = job.tenant_id
                     AND p.id = COALESCE(r.project_id, b.project_id, ref.project_id)
              WHERE ((job.status = 'pending' AND job.run_after <= now())
                  OR (job.status = 'running' AND job.lease_until < now()))
                AND ($2::text[] IS NULL OR job.kind = ANY($2))
                AND NOT EXISTS (
                      SELECT 1
                        FROM andon_state a
                       WHERE a.tenant_id = job.tenant_id
                         AND a.engaged
                         AND a.scope_kind <> 'tenant'
                         AND ((a.scope_kind = 'project'
                               AND a.scope_id = COALESCE(r.project_id, b.project_id,
                                                         ref.project_id))
                           OR (a.scope_kind = 'programme'
                               AND a.scope_id = p.programme_id)
                           OR (a.scope_kind = 'work_package'
                               AND a.scope_id = COALESCE(r.card_id, c.id)))
                    )
              ORDER BY job.run_after, job.id
              FOR UPDATE OF job SKIP LOCKED
              LIMIT $3
         )
         UPDATE job j
            SET status = 'running',
                lease_token = uuidv7(),
                lease_until = now() + make_interval(secs => $1),
                -- A continuation of an attempt already counted (see `defer`) does not count
                -- again: `runner_run.attempt` is the pod's idempotency key and must not move.
                attempts = CASE WHEN j.continuation THEN j.attempts ELSE j.attempts + 1 END,
                continuation = false,
                updated_at = now()
           FROM due
          WHERE j.id = due.job_id
         RETURNING {COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(lease_secs as f64)
        .bind(&kinds)
        .bind(max)
        .fetch_all(&mut *conn)
        .await
}

/// One job by id, in the caller's tenant scope. `None` is "no such job here" — a job belonging to
/// another tenant is indistinguishable from a missing one, which is what the byte routes need.
pub async fn get(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
) -> Result<Option<Job>, sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    let sql = format!("SELECT {COLUMNS} FROM job WHERE id = $1");
    let job: Option<Job> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(job_id)
        .fetch_optional(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(job)
}

/// One job by id, on the caller's connection, in the caller's tenant scope.
///
/// The same read as [`get`] with an explicit tenant predicate, like [`by_dedupe`]: a handler that
/// already holds the transaction reads through it instead of opening a second, unscoped one. `None`
/// is "no such job here" — another tenant's job is indistinguishable from a missing one.
pub async fn get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    job_id: Uuid,
) -> Result<Option<Job>, sqlx::Error> {
    let sql = format!("SELECT {COLUMNS} FROM job WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(job_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Every job of one `(kind, dedupe_key)`, newest first.
///
/// The dedupe key is unique only among **live** rows (`pending`/`running`), so a key with a
/// history has one row per attempt. The newest row is the one that decides whether the work
/// is still alive; `run.reap` uses exactly this ordering to find a dead `run.execute` job
/// whose run must be failed. Reads on the caller's scoped connection — it writes nothing.
pub async fn by_dedupe(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    dedupe_key: &str,
) -> Result<Vec<Job>, sqlx::Error> {
    let sql = format!(
        "SELECT {COLUMNS} FROM job
          WHERE tenant_id = $1 AND kind = $2 AND dedupe_key = $3
          ORDER BY created_at DESC, id DESC"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kind)
        .bind(dedupe_key)
        .fetch_all(&mut *conn)
        .await
}

/// Extend a running job's lease, if this worker still owns it.
///
/// A handler may legitimately outlive `JOB_LEASE_SECS` (an `agent.run` step can hold a model call
/// for minutes), and a job whose lease expires is reclaimable by another worker — which would run
/// the same step twice and pay for the model call twice (audit V1, 2026-11-10). The holder renews
/// while it works; `false` means the lease was lost, so its eventual finish is fenced and writes
/// nothing.
pub async fn renew(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
    lease_token: Uuid,
    lease_secs: i64,
) -> Result<bool, sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    let rows = sqlx::query(
        "UPDATE job
            SET lease_until = now() + make_interval(secs => $4), updated_at = now()
          WHERE id = $1 AND tenant_id = $3 AND status = 'running' AND lease_token = $2
            AND lease_until IS NOT NULL",
    )
    .bind(job_id)
    .bind(lease_token)
    .bind(tenant.as_uuid())
    .bind(lease_secs as f64)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    Ok(rows == 1)
}

/// Finish a job successfully. False (and no write) when `lease_token` is not the live one.
pub async fn finish_succeeded(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
    lease_token: Uuid,
) -> Result<bool, sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    let rows = sqlx::query(
        "UPDATE job
            SET status = 'succeeded',
                last_error = NULL,
                lease_until = NULL,
                lease_token = NULL,
                updated_at = now()
          WHERE id = $1 AND status = 'running' AND lease_token = $2",
    )
    .bind(job_id)
    .bind(lease_token)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    Ok(rows == 1)
}

/// Finish a job as permanently failed (a bug, an unknown kind, an unrecoverable input).
///
/// Fenced like every other finish: a worker that lost its lease writes nothing.
pub async fn finish_dead(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
    lease_token: Uuid,
    error: &str,
) -> Result<bool, sqlx::Error> {
    let error = truncate(error);
    let mut tx = begin_scoped(pool, tenant).await?;
    let rows = sqlx::query(
        "UPDATE job
            SET status = 'dead',
                last_error = $3,
                lease_until = NULL,
                lease_token = NULL,
                updated_at = now()
          WHERE id = $1 AND status = 'running' AND lease_token = $2",
    )
    .bind(job_id)
    .bind(lease_token)
    .bind(error)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    Ok(rows == 1)
}

/// Finish a failed attempt: `pending` with a delay, or `dead` when the attempts are spent.
///
/// The decision reads the row's own `attempts`/`max_attempts` inside the statement, so two
/// racing finishers cannot both decide "one more try".
pub async fn fail(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
    lease_token: Uuid,
    error: &str,
    retry_after: Duration,
) -> Result<Finish, sqlx::Error> {
    let error = truncate(error);
    let mut tx = begin_scoped(pool, tenant).await?;
    let row: Option<(String,)> = sqlx::query_as(
        "UPDATE job
            SET status = CASE WHEN attempts >= max_attempts THEN 'dead' ELSE 'pending' END,
                run_after = CASE WHEN attempts >= max_attempts
                                 THEN run_after
                                 ELSE now() + make_interval(secs => $4) END,
                last_error = $3,
                lease_until = NULL,
                lease_token = NULL,
                updated_at = now()
          WHERE id = $1 AND status = 'running' AND lease_token = $2
          RETURNING status",
    )
    .bind(job_id)
    .bind(lease_token)
    .bind(error)
    .bind(retry_after.as_secs_f64())
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(match row {
        Some((status,)) => Finish {
            changed: true,
            status: Some(status),
        },
        None => Finish {
            changed: false,
            status: None,
        },
    })
}

/// Return a running job to `pending` because the handler has more to do on the same attempt.
///
/// This is **not** [`fail`]: a dispatch that created a Kubernetes Job and must come back to poll
/// it has not failed and has not spent a retry. `continuation` records that, and the claim
/// statement reads it to skip the `attempts` increment — otherwise the attempt number would grow
/// on every poll tick and the pod's idempotency key (`(job_id, attempt)`, ADR 0007 §Decision 4)
/// would change under it.
///
/// A stopping worker uses the same write, with no delay, for a job it could not finish: the next
/// worker claims it at once, on the same attempt, also when that was the last one.
///
/// The exhaustion rule stays the database's: a continuation that never returns is bounded by the
/// job's own deadline and by the reaper, not by `max_attempts`.
pub async fn defer(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
    lease_token: Uuid,
    retry_after: Duration,
) -> Result<bool, sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    let rows = sqlx::query(
        "UPDATE job
            SET status = 'pending',
                run_after = now() + make_interval(secs => $3),
                continuation = true,
                lease_until = NULL,
                lease_token = NULL,
                updated_at = now()
          WHERE id = $1 AND status = 'running' AND lease_token = $2",
    )
    .bind(job_id)
    .bind(lease_token)
    .bind(retry_after.as_secs_f64())
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    Ok(rows == 1)
}

/// Hand a re-claimed job back to an earlier attempt that is still working or holds a result.
///
/// A claim after an expired lease counts a new attempt, which also fences the running pod out of
/// its byte routes. A caller that must not start a second pod undoes that count and defers.
/// Fenced on the lease like every other finish.
///
/// This needs a claim to happen: a job whose lease expires on its LAST allowed attempt is
/// dead-lettered by [`reap_exhausted`] before any claim, and never reaches this.
pub async fn resume_attempt(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
    lease_token: Uuid,
    attempt: i32,
) -> Result<bool, sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    let rows = sqlx::query(
        "UPDATE job
            SET attempts = $3, updated_at = now()
          WHERE id = $1 AND status = 'running' AND lease_token = $2 AND attempts > $3",
    )
    .bind(job_id)
    .bind(lease_token)
    .bind(attempt)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    Ok(rows == 1)
}

/// Cancel a live job: `dead`, with the caller's reason recorded.
///
/// Cancellation is deliberately NOT a fifth status. The `job` CHECK has no `cancelled` value, and
/// every finish path, the expiry reaper and the job-token routes fence on `status = 'running'` —
/// a cancelled row that read as anything still running would keep a pod's token valid. `dead` is
/// what "this will not run again" already means in this ledger.
pub async fn cancel(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
    reason: &str,
) -> Result<bool, sqlx::Error> {
    let error = truncate(reason);
    let mut tx = begin_scoped(pool, tenant).await?;
    let rows = sqlx::query(
        "UPDATE job
            SET status = 'dead',
                last_error = $2,
                continuation = false,
                lease_until = NULL,
                lease_token = NULL,
                updated_at = now()
          WHERE id = $1 AND status IN ('pending', 'running')",
    )
    .bind(job_id)
    .bind(error)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    Ok(rows == 1)
}

/// Enqueue a job, deduped on `(tenant, kind, dedupe_key)` while one is pending or running.
///
/// Returns the new id, or `None` when a live job with the same key already exists — the
/// second caller does not get a second worker racing the first.
pub async fn enqueue(
    pool: &PgPool,
    tenant: TenantId,
    kind: &str,
    dedupe_key: &str,
    payload: Value,
    run_after: Option<DateTime<Utc>>,
    max_attempts: i32,
) -> Result<Option<Uuid>, sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    let id = enqueue_tx(
        &mut tx,
        tenant,
        kind,
        dedupe_key,
        payload,
        run_after,
        max_attempts,
    )
    .await?;
    tx.commit().await?;
    Ok(id)
}

/// Enqueue a job in the CALLER's scoped transaction.
///
/// S16's cadence trigger needs the ledger row and the audit job to commit together (or not at
/// all): the count is the ledger, so a job enqueued outside that transaction would name a row
/// that may roll back. Same dedupe rule as [`enqueue`].
pub async fn enqueue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    dedupe_key: &str,
    payload: Value,
    run_after: Option<DateTime<Utc>>,
    max_attempts: i32,
) -> Result<Option<Uuid>, sqlx::Error> {
    let id: Option<(Uuid,)> = sqlx::query_as(
        "INSERT INTO job (tenant_id, kind, dedupe_key, payload, run_after, max_attempts)
         VALUES ($1, $2, $3, $4, coalesce($5, now()), $6)
         ON CONFLICT (tenant_id, kind, dedupe_key) WHERE status IN ('pending', 'running')
         DO NOTHING
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(kind)
    .bind(dedupe_key)
    .bind(payload)
    .bind(run_after)
    .bind(max_attempts)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(id.map(|(id,)| id))
}

/// Record a handler's result on the job row (`payload.result`), for a reader that must learn what
/// the work produced without a second event table.
///
/// Used by `publish.design`: the PR URL is the result the console polls for. It is written before
/// the worker's fenced `finish_succeeded`, so a reader sees either the result or the finish order
/// the queue's own state; neither is a claim that the other happened.
pub async fn record_result(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
    result: Value,
) -> Result<(), sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    sqlx::query(
        "UPDATE job
            SET payload = payload || jsonb_build_object('result', $3::jsonb), updated_at = now()
          WHERE id = $1 AND tenant_id = $2",
    )
    .bind(job_id)
    .bind(tenant.as_uuid())
    .bind(result)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

/// One `(kind, status)` bucket of this tenant's durable queue.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct JobCount {
    /// The job kind (`licence.sync`, `document.ingest`, …).
    pub kind: String,
    /// `pending | running | succeeded | failed | dead`.
    pub status: String,
    /// How many rows are in the bucket.
    pub count: i64,
}

/// The queue's depth per kind and status for one tenant (SPEC_V2 §11.2 — the durable queue IS
/// the worker inventory the legacy `worker-management` service described).
pub async fn counts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<JobCount>, sqlx::Error> {
    sqlx::query_as(
        "SELECT kind, status, count(*)::bigint AS count
           FROM job
          WHERE tenant_id = $1
          GROUP BY kind, status
          ORDER BY kind, status",
    )
    .bind(tenant.as_uuid())
    .fetch_all(conn)
    .await
}

/// One job holding a live lease, with the latest runner attempt dispatched for it.
///
/// The runner columns are `None` when the job was claimed but never dispatched to a pod (the
/// in-process kinds do not write `runner_run`). They carry the LATEST attempt — the one the
/// job's current `attempts` counts. The fencing token is deliberately not part of this row:
/// a lease is read-only intelligence, and the token never leaves the store.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct LiveLease {
    pub id: Uuid,
    pub kind: String,
    pub dedupe_key: String,
    pub status: String,
    pub attempts: i32,
    pub max_attempts: i32,
    pub lease_until: DateTime<Utc>,
    pub runner_attempt: Option<i32>,
    pub runner_image: Option<String>,
    pub runner_job_name: Option<String>,
    pub runner_status: Option<String>,
}

/// One page of the tenant's live leases — `status='running'` with a lease that has not expired.
///
/// "Live" is exactly that predicate; it is the one the claim's reclaim arm tests from the other
/// side (`lease_until < now()`), so a row here is a job a worker is holding right now. A
/// deferred dispatch between two polls has no lease and is therefore absent: nobody holds it.
/// Nearest deadline first; the cursor is `(lease_until, id)`, the same shape `jobs.list` uses.
pub async fn live_leases_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<LiveLease>, sqlx::Error> {
    sqlx::query_as(
        "SELECT j.id, j.kind, j.dedupe_key, j.status, j.attempts, j.max_attempts, j.lease_until,
                r.attempt AS runner_attempt, r.image AS runner_image,
                r.job_name AS runner_job_name, r.status AS runner_status
           FROM job j
           LEFT JOIN LATERAL (
                SELECT rr.attempt, rr.image, rr.job_name, rr.status
                  FROM runner_run rr
                 WHERE rr.job_id = j.id
                 ORDER BY rr.attempt DESC
                 LIMIT 1
           ) r ON true
          WHERE j.tenant_id = $1
            AND j.status = 'running'
            AND j.lease_until > now()
            AND ($2::timestamptz IS NULL OR (j.lease_until, j.id) > ($2, $3))
          ORDER BY j.lease_until ASC, j.id ASC
          LIMIT $4",
    )
    .bind(tenant.as_uuid())
    .bind(cursor.map(|at| at.0))
    .bind(cursor.map(|at| at.1))
    .bind(limit)
    .fetch_all(conn)
    .await
}

fn truncate(error: &str) -> String {
    error.chars().take(MAX_ERROR_CHARS).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_are_truncated_by_characters_not_bytes() {
        let long = "é".repeat(MAX_ERROR_CHARS + 50);
        let cut = truncate(&long);
        assert_eq!(cut.chars().count(), MAX_ERROR_CHARS);
        assert!(cut.is_char_boundary(cut.len()));
    }
}
