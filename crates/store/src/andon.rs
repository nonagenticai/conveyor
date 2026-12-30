//! The estate-wide stop, scoped: one lazily created row per (tenant, scope kind, scope row).
//!
//! Today's enabled cord is the tenant-global one (`scope_kind = 'tenant'`, `scope_id = NULL`);
//! the migration 0125 adds the scope columns and makes a local cord a second row on the same
//! tenant (SPEC_V2 D78). `get_tx`/`engage_tx`/`release_tx` are the tenant-scope wrappers the
//! control plane calls until P2 threads a scope through the actions; the scoped entry points
//! are [`get_state_tx`], [`engage_scoped_tx`] and [`release_scoped_tx`].
//!
//! `andon_state` has no surrogate id and no read action to learn a version from, which is
//! why `andon.engage`/`.release` are status-guarded rather than `If-Match` (CONTRACT §3).
//! The row is created on the first engage, so a scope that has never pulled the cord has no
//! row and the read returns `None`.
//!
//! `engaged_by` is resolved against `app_user` before the upsert: `app_user` is global, so
//! the FK alone would accept an id that never existed (CONTRACT §2).
//!
//! History is **already readable**: `andon.engage`/`.release` append their
//! `andon.engaged`/`.released` row to the `event` outbox in the same transaction
//! (`crates/actions/src/control/andon.rs`), and [`history_tx`] reads those transitions filtered
//! by the same `(kind, id)` pair. Since P2 the payload carries the scope; a row written before
//! the scope existed had only the tenant cord, so it reads as the tenant scope. No andon
//! history table is invented.

use std::time::Duration;

use chrono::{DateTime, Utc};
use conveyor_domain::{TenantId, Version};
use sqlx::pool::PoolConnection;
use sqlx::{Connection, PgConnection, PgPool, Postgres};
use uuid::Uuid;

use crate::outbox::max_seq_tx;
use crate::parent::{Parent, ParentError, ensure_optional_parent_tx};
use crate::scope::set_tenant;
use crate::version_of;

/// D78's scope kinds, in the same list as the migration's `andon_state_scope_kind_ck`.
pub const ANDON_SCOPE_KINDS: [&str; 8] = [
    "tenant",
    "floor",
    "group",
    "agent",
    "portfolio",
    "programme",
    "project",
    "work_package",
];

/// Which cord to read or pull: the tenant-global cord, or one named scope row.
///
/// The tenant scope carries no id and every local scope carries exactly one; the constructors
/// make that invariant the only reachable shape, and the migration's CHECK repeats it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AndonScope {
    kind: String,
    id: Option<Uuid>,
}

impl AndonScope {
    /// Today's enabled cord: the whole tenant.
    pub fn tenant() -> Self {
        Self {
            kind: "tenant".to_owned(),
            id: None,
        }
    }

    /// A local cord: `kind` is one of [`ANDON_SCOPE_KINDS`]' local kinds, `id` names its row.
    pub fn scoped(kind: impl Into<String>, id: Uuid) -> Self {
        Self {
            kind: kind.into(),
            id: Some(id),
        }
    }

    /// The scope kind (`tenant`, `programme`, …).
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The scoped row; `None` exactly for the tenant cord.
    pub fn id(&self) -> Option<Uuid> {
        self.id
    }

    /// Whether this engaged cord stops a row of `scope`: the tenant cord stops every row, a
    /// local cord stops exactly the row it names (`scope_kind` + `scope_id`).
    pub fn covers(&self, scope: &AndonScope) -> bool {
        self.kind == "tenant" || (self.kind == scope.kind && self.id == scope.id)
    }

    /// The model's invariant, checked before the write so a bad scope is a typed refusal
    /// rather than a bare CHECK violation.
    fn validate(&self) -> Result<(), AndonStoreError> {
        if !ANDON_SCOPE_KINDS.contains(&self.kind.as_str()) {
            return Err(AndonStoreError::Scope(format!(
                "unknown andon scope kind {:?}; expected one of {ANDON_SCOPE_KINDS:?}",
                self.kind
            )));
        }
        if (self.kind == "tenant") != self.id.is_none() {
            return Err(AndonStoreError::Scope(
                "the tenant cord has no scope row and every local cord names one".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Why an andon write failed.
#[derive(Debug, thiserror::Error)]
pub enum AndonStoreError {
    /// `engaged_by` names an `app_user` that does not exist.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// The scope is not a valid `(kind, id)` pair.
    #[error("invalid andon scope: {0}")]
    Scope(String),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// The andon row's state.
#[derive(Clone, Debug, PartialEq)]
pub struct AndonState {
    /// The tenant; the first column of the row's scope key.
    pub tenant_id: Uuid,
    /// The scope kind the row stops (`tenant` for today's cord).
    pub scope_kind: String,
    /// The scoped row; `None` exactly for the tenant cord.
    pub scope_id: Option<Uuid>,
    /// Whether the cord is currently pulled.
    pub engaged: bool,
    /// Who pulled it.
    pub engaged_by: Option<Uuid>,
    /// When it was last pulled.
    pub engaged_at: Option<DateTime<Utc>>,
    /// When it was last released.
    pub released_at: Option<DateTime<Utc>>,
    /// Why it was pulled.
    pub reason: String,
    /// The optimistic-concurrency version.
    pub version: Version,
}

#[derive(Debug, sqlx::FromRow)]
struct AndonRow {
    tenant_id: Uuid,
    scope_kind: String,
    scope_id: Option<Uuid>,
    engaged: bool,
    engaged_by: Option<Uuid>,
    engaged_at: Option<DateTime<Utc>>,
    released_at: Option<DateTime<Utc>>,
    reason: String,
    version: i64,
}

impl From<AndonRow> for AndonState {
    fn from(row: AndonRow) -> Self {
        Self {
            tenant_id: row.tenant_id,
            scope_kind: row.scope_kind,
            scope_id: row.scope_id,
            engaged: row.engaged,
            engaged_by: row.engaged_by,
            engaged_at: row.engaged_at,
            released_at: row.released_at,
            reason: row.reason,
            version: version_of(row.version),
        }
    }
}

const COLUMNS: &str = "tenant_id, scope_kind, scope_id, engaged, engaged_by, engaged_at, \
                       released_at, reason, version";

/// Read one scope's andon row, if it exists.
///
/// `IS NOT DISTINCT FROM` is what makes the tenant cord's NULL `scope_id` a match instead of
/// an empty result: `= NULL` is never true.
pub async fn get_state_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &AndonScope,
) -> Result<Option<AndonState>, sqlx::Error> {
    let sql = format!(
        "SELECT {COLUMNS} FROM andon_state
          WHERE tenant_id = $1 AND scope_kind = $2 AND scope_id IS NOT DISTINCT FROM $3"
    );
    let row: Option<AndonRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(scope.kind())
        .bind(scope.id())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Read the tenant-global cord (today's enabled scope). The scoped read is [`get_state_tx`].
pub async fn get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<AndonState>, sqlx::Error> {
    get_state_tx(conn, tenant, &AndonScope::tenant()).await
}

/// Every cord currently engaged in `tenant` — the tenant-global one and any local one.
///
/// The enforcement paths (`runs.create`, `workflow_runs.start`, `process_runs.start`,
/// `cards.assign` and the worker's claim) read this on every decision. It is a row read, never
/// a cache: a release takes effect on the next check without restarting a process (S06 §8
/// trap 3). [`AndonScope::covers`] answers whether an engaged cord stops a row's scope.
pub async fn engaged_scopes_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<AndonScope>, sqlx::Error> {
    let rows: Vec<(String, Option<Uuid>)> = sqlx::query_as(
        "SELECT scope_kind, scope_id FROM andon_state
          WHERE tenant_id = $1 AND engaged
          ORDER BY scope_kind, scope_id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(kind, id)| AndonScope { kind, id })
        .collect())
}

/// The cord scopes one row belongs to, most specific first: its work package (the card), its
/// project and its project's programme. A row with no card names no work package; a standalone
/// project names no programme.
///
/// `portfolio` is deliberately absent: D78's portfolio membership is `programme.portfolio_id` /
/// `project.portfolio_id`, and those columns are #1257's work — a scope the row cannot resolve
/// is not invented here.
pub async fn row_scopes_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    card_id: Option<Uuid>,
) -> Result<Vec<AndonScope>, sqlx::Error> {
    let programme_id: Option<Option<Uuid>> =
        sqlx::query_scalar("SELECT programme_id FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(project_id)
            .fetch_optional(&mut *conn)
            .await?;
    let mut scopes = Vec::with_capacity(3);
    if let Some(card_id) = card_id {
        scopes.push(AndonScope::scoped("work_package", card_id));
    }
    scopes.push(AndonScope::scoped("project", project_id));
    if let Some(Some(programme_id)) = programme_id {
        scopes.push(AndonScope::scoped("programme", programme_id));
    }
    Ok(scopes)
}

/// Pull one scope's cord, creating its row on first use.
pub async fn engage_scoped_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &AndonScope,
    engaged_by: Option<Uuid>,
    reason: &str,
) -> Result<AndonState, AndonStoreError> {
    scope.validate()?;
    ensure_optional_parent_tx(conn, tenant, Parent::AppUser, engaged_by).await?;
    // The arbiter is the scope index, with NULLS NOT DISTINCT so the tenant cord's NULL
    // `scope_id` still collides with itself rather than inserting a second tenant row.
    let sql = format!(
        "INSERT INTO andon_state
             (tenant_id, scope_kind, scope_id, engaged, engaged_by, engaged_at, reason)
         VALUES ($1, $2, $3, true, $4, now(), $5)
         ON CONFLICT (tenant_id, scope_kind, scope_id) DO UPDATE
            SET engaged = true, engaged_by = excluded.engaged_by,
                engaged_at = now(), released_at = NULL, reason = excluded.reason,
                version = andon_state.version + 1, updated_at = now()
         RETURNING {COLUMNS}"
    );
    let row: AndonRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(scope.kind())
        .bind(scope.id())
        .bind(engaged_by)
        .bind(reason)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Pull the tenant-global cord (today's enabled scope). The scoped write is
/// [`engage_scoped_tx`].
pub async fn engage_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    engaged_by: Option<Uuid>,
    reason: &str,
) -> Result<AndonState, AndonStoreError> {
    engage_scoped_tx(conn, tenant, &AndonScope::tenant(), engaged_by, reason).await
}

/// One tenant's **tenant-global** cord as a gauge pass read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CordSample {
    /// The tenant the cord belongs to.
    pub tenant: TenantId,
    /// Whether the cord is pulled; a tenant with no row has never pulled it.
    pub engaged: bool,
    /// The last engage instant; only meaningful while `engaged` is true.
    pub engaged_at: Option<DateTime<Utc>>,
}

/// What a gauge pass has read so far. The caller owns it, so a pass that is cancelled at its
/// deadline still hands over the tenants it did read.
#[derive(Clone, Debug, Default)]
pub struct GaugeReads {
    /// The cords that were read, one per tenant.
    pub cords: Vec<CordSample>,
    /// The highest `event.seq` among the tenants that were read (0 when none).
    pub outbox_seq: i64,
}

/// Read the andon state and the highest outbox `seq` of every active tenant into `reads`, for
/// the background gauge refresh. A local cord does not change the andon gauge: S06 decision 5
/// measures the tenant stop. Returns `true` only when **everything** was read.
///
/// One scoped transaction per tenant, because `andon_state` and `event` are RLS'd and `tenant`
/// is the only unscoped table (data-arch §2.1). A `BYPASSRLS` reader would break the tenancy
/// model, and an unscoped read returns zero rows for the runtime role, which would look exactly
/// like "no tenant has ever pulled the cord".
///
/// A tenant with no row is **not** an error: the cord is lazily created, so absence means
/// `engaged = false`, and the sample must still exist. A tenant whose read **failed** or took
/// longer than `tenant_limit` is left out rather than reported as `false`, and the pass goes on
/// to the other tenants.
pub async fn gauge_snapshot(pool: &PgPool, tenant_limit: Duration, reads: &mut GaugeReads) -> bool {
    let tenants = match active_tenants(pool).await {
        Ok(tenants) => tenants,
        Err(error) => {
            tracing::warn!(%error, "gauge refresh: tenant enumeration failed");
            return false;
        }
    };
    let mut complete = true;
    for tenant in tenants {
        match tokio::time::timeout(tenant_limit, read_tenant(pool, tenant, reads)).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => {
                complete = false;
                tracing::warn!(%error, tenant = %tenant, "gauge refresh: read failed");
            }
            Err(_) => {
                complete = false;
                tracing::warn!(tenant = %tenant, "gauge refresh: read exceeded its limit");
            }
        }
    }
    complete
}

async fn active_tenants(pool: &PgPool) -> Result<Vec<TenantId>, sqlx::Error> {
    let mut conn = GaugeConnection::acquire(pool).await?;
    let tenants = crate::tenants::active_ids_on(&mut conn.inner).await?;
    conn.release().await;
    Ok(tenants)
}

/// Read one tenant's cord and highest `seq` inside its own scoped transaction. The cord is
/// handed over as soon as it is read: a failure on the outbox does not discard it.
async fn read_tenant(
    pool: &PgPool,
    tenant: TenantId,
    reads: &mut GaugeReads,
) -> Result<(), sqlx::Error> {
    let mut conn = GaugeConnection::acquire(pool).await?;
    let mut tx = conn.inner.begin().await?;
    set_tenant(&mut tx, tenant).await?;
    let state = get_tx(&mut tx, tenant).await?;
    reads.cords.push(CordSample {
        tenant,
        engaged: state.as_ref().is_some_and(|state| state.engaged),
        engaged_at: state.and_then(|state| state.engaged_at),
    });
    let seq = max_seq_tx(&mut tx).await?;
    reads.outbox_seq = reads.outbox_seq.max(seq.unwrap_or(0));
    tx.commit().await?;
    conn.release().await;
    Ok(())
}

/// A pooled connection that returns to the pool only through [`GaugeConnection::release`].
///
/// A read is cancelled at its limit. The pool tests a dropped connection with a round trip that
/// has no time limit, so a connection whose statement never answers would keep its pool slot.
/// Closing it instead is bounded and gives the slot back to the request handlers.
struct GaugeConnection {
    inner: PoolConnection<Postgres>,
    released: bool,
}

impl GaugeConnection {
    async fn acquire(pool: &PgPool) -> Result<Self, sqlx::Error> {
        Ok(Self {
            inner: pool.acquire().await?,
            released: false,
        })
    }

    /// Hand the connection back and wait for the pool's test of it, so that the caller's limit
    /// bounds this round trip too: cancelling it frees the slot.
    async fn release(mut self) {
        self.released = true;
        self.inner.return_to_pool().await;
    }
}

impl Drop for GaugeConnection {
    fn drop(&mut self) {
        if !self.released {
            self.inner.close_on_drop();
        }
    }
}

/// Release one scope's cord. `None` means it was not engaged (or the scope never used it).
pub async fn release_scoped_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &AndonScope,
) -> Result<Option<AndonState>, sqlx::Error> {
    let sql = format!(
        "UPDATE andon_state
            SET engaged = false, released_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND scope_kind = $2
            AND scope_id IS NOT DISTINCT FROM $3 AND engaged
         RETURNING {COLUMNS}"
    );
    let row: Option<AndonRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(scope.kind())
        .bind(scope.id())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Release the tenant-global cord (today's enabled scope). The scoped write is
/// [`release_scoped_tx`].
pub async fn release_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<AndonState>, sqlx::Error> {
    release_scoped_tx(conn, tenant, &AndonScope::tenant()).await
}

/// One historical cord transition, read from the transactional outbox.
#[derive(Clone, Debug, PartialEq)]
pub struct AndonTransition {
    /// `andon.engaged` or `andon.released`.
    pub event_type: String,
    /// The actor that appended the transition (a person for a release; engage may be a machine).
    pub actor_id: Option<Uuid>,
    /// The engage reason; `None` on a release.
    pub reason: Option<String>,
    /// When the transition committed.
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow)]
struct TransitionRow {
    event_type: String,
    actor_id: Option<Uuid>,
    reason: Option<String>,
    occurred_at: DateTime<Utc>,
}

/// One cord's transitions, oldest first, from the `event` outbox.
///
/// `andon.engage`/`.release` append `andon.engaged`/`andon.released` rows with
/// `aggregate_type = 'andon_state'` in the mutation's transaction, so the history a fresh
/// client hydrates from is the outbox itself — there is no andon history table.
///
/// The filter is the payload's `scope_kind`/`scope_id` (P2 writes them). A row written before
/// the payload carried a scope belonged to the only cord that existed, the tenant-global one,
/// so a missing `scope_kind` reads as `tenant` and a missing `scope_id` as `NULL`. That keeps
/// the tenant cord's pre-P2 history visible instead of silently dropping it.
pub async fn history_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &AndonScope,
) -> Result<Vec<AndonTransition>, sqlx::Error> {
    let rows: Vec<TransitionRow> = sqlx::query_as(
        "SELECT type AS event_type,
                (payload->>'actor_id')::uuid AS actor_id,
                payload->>'reason' AS reason,
                created_at AS occurred_at
           FROM event
          WHERE tenant_id = $1
            AND aggregate_type = 'andon_state'
            AND type IN ('andon.engaged', 'andon.released')
            AND COALESCE(payload->>'scope_kind', 'tenant') = $2
            AND (payload->>'scope_id')::uuid IS NOT DISTINCT FROM $3
          ORDER BY seq",
    )
    .bind(tenant.as_uuid())
    .bind(scope.kind())
    .bind(scope.id())
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| AndonTransition {
            event_type: row.event_type,
            actor_id: row.actor_id,
            reason: row.reason,
            occurred_at: row.occurred_at,
        })
        .collect())
}
