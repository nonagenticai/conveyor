//! T20 U1: the position graph, the chain of command and its refusals (SPEC_V2 §4.7;
//! `docs/plans/T20-org-charts-and-chain-of-command.md` §4, §8 U1; issue #1130).
//!
//! A `position` is a seat, not a person: one command edge (`parent_position_id`), one scope, an
//! optional holder, an optional job and binding. This module owns the rules the rows alone
//! cannot express:
//!
//! - **the scope shape** — a tenant seat names no scope row; every other seat names exactly the
//!   one row its `scope_kind` names, and that row must resolve **in this tenant** (an FK
//!   bypasses RLS, so a foreign id would otherwise insert cleanly);
//! - **the breadth rule** — a child's parent is in the same `chain` and at the same or a broader
//!   scope. Change chain: `tenant < programme < project < work_package`. Line chain:
//!   `tenant < department`, where broader means the parent department is an ancestor in the
//!   `department.parent_id` tree. A capability seat is a root under the tenant seat and is never
//!   a parent itself. A wider child under a narrower parent is [`PositionStoreError::ScopeViolation`];
//! - **no loops** — a re-parent takes a per-`(tenant, chain)` advisory lock and then refuses a
//!   new parent that is the seat itself or one of its descendants
//!   ([`PositionStoreError::Cycle`]). Re-parents are the only edge changes, so the lock is the
//!   whole serialization: a create only attaches a new node and cannot close a loop;
//! - **the vacancy rule** — [`position_decision_tx`] is the one decision read: a vacant seat
//!   refuses ([`PositionStoreError::Vacant`]) even when its authority row allows, a live
//!   delegation grants, and a lapsed delegation does not (it is ignored, never swept). U2 wires
//!   this primitive into `precheck`; U1 ships and proves it.
//!
//! `chain_of_command` is the only ancestry read (the migration's recursive view).
//! `positions.chart` assembles its nodes and edges from the same rows, and overlays the scope's
//! RACI letters in the same read, so a chart is a projection, never a second store.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a position read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum PositionStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The scope the caller named is shaped wrongly (missing/extra scope id, unknown kind).
    #[error("position_invalid_scope: {0}")]
    InvalidScope(&'static str),
    /// A delegation's window is empty or inverted.
    #[error("position_invalid_window: ends_at must be after starts_at")]
    InvalidWindow,
    /// The parent edge would widen the scope (SPEC_V2 §4.7: `422 position_scope_violation`).
    #[error("position_scope_violation: {0}")]
    ScopeViolation(&'static str),
    /// The parent edge would close a loop (SPEC_V2 §4.7: `422 position_cycle`).
    #[error("position_cycle: the parent edge would close a loop")]
    Cycle,
    /// The seat has no holder (SPEC_V2 §4.7: `409 position_vacant`).
    #[error("position_vacant: the seat has no holder")]
    Vacant,
    /// The row moved underneath the caller.
    #[error("the position moved; the caller's version is stale")]
    VersionMismatch,
}

/// One seat.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PositionRow {
    /// Row id.
    pub id: Uuid,
    /// `line | change` (SPEC_V2 §4.7).
    pub chain: String,
    /// The scope the seat serves.
    pub scope_kind: String,
    /// The department row when `scope_kind = 'department'`.
    pub department_id: Option<Uuid>,
    /// The portfolio row when `scope_kind = 'portfolio'`.
    pub portfolio_id: Option<Uuid>,
    /// The value-stream row when `scope_kind = 'value_stream'`.
    pub value_stream_id: Option<Uuid>,
    /// The programme row when `scope_kind = 'programme'`.
    pub programme_id: Option<Uuid>,
    /// The tranche row when `scope_kind = 'tranche'` (the ART).
    pub tranche_id: Option<Uuid>,
    /// The project row when `scope_kind = 'project'`.
    pub project_id: Option<Uuid>,
    /// The team row when `scope_kind = 'team'`.
    pub team_id: Option<Uuid>,
    /// The `wbs_node` row of kind `work_package` when `scope_kind = 'work_package'`.
    pub work_package_id: Option<Uuid>,
    /// The capability row when `scope_kind = 'capability'`.
    pub capability_id: Option<Uuid>,
    /// The job the seat is, when it is one (§4.2).
    pub job_id: Option<Uuid>,
    /// Exactly one command edge, or NULL at a chain's root.
    pub parent_position_id: Option<Uuid>,
    /// NULL = vacant.
    pub holder_user_id: Option<Uuid>,
    /// The binding that executes the seat, when it is executed.
    pub binding_id: Option<Uuid>,
    /// The seat's display title.
    pub title: String,
    /// `open | active | closed`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

impl PositionRow {
    /// The one scope id, whichever kind the seat names (`None` for the tenant seat).
    pub fn scope_id(&self) -> Option<Uuid> {
        match self.scope_kind.as_str() {
            "department" => self.department_id,
            "portfolio" => self.portfolio_id,
            "value_stream" => self.value_stream_id,
            "programme" => self.programme_id,
            "tranche" => self.tranche_id,
            "project" => self.project_id,
            "team" => self.team_id,
            "work_package" => self.work_package_id,
            "capability" => self.capability_id,
            _ => None,
        }
    }
}

/// One authority row: what a seat may decide, or is withheld from deciding.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct AuthorityRow {
    /// The seat.
    pub position_id: Uuid,
    /// The action the row is about.
    pub action: String,
    /// The decision class within the action.
    pub decision_class: String,
    /// `true` grants; `false` withholds.
    pub allowed: bool,
    /// The largest effect a grant carries, when one is set.
    pub max_effect: Option<String>,
    /// Who last changed the row.
    pub updated_by: Uuid,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// One delegation: an authority moved to a user, with its own end.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct DelegationRow {
    /// Row id.
    pub id: Uuid,
    /// The seat whose authority moves.
    pub position_id: Uuid,
    /// The user the seat's authority belongs to.
    pub from_user_id: Uuid,
    /// The user it is lent to.
    pub to_user_id: Uuid,
    /// The authority class the delegation moves.
    pub authority_class: String,
    /// When it starts.
    pub starts_at: DateTime<Utc>,
    /// When it lapses — mandatory (T20 §10).
    pub ends_at: DateTime<Utc>,
    /// Set when revoked explicitly; a revoked row never resolves.
    pub revoked_at: Option<DateTime<Utc>>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// The outcome of the one decision read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PositionDecision {
    /// A live grant resolves; `via` is `position` or `delegation`.
    Granted {
        /// Which row granted it.
        via: &'static str,
    },
    /// The seat's own authority row withholds the action.
    Withheld,
    /// No live grant resolves (a caller falls through to the meta-role default in U2).
    NoGrant,
}

/// The decision read with the row's effect ceiling (T20 U2, #1136; SPEC_V2 §4.7).
///
/// U1 proved [`PositionDecision`] alone; the gate also needs the largest effect a grant carries,
/// so the ceiling travels with the decision rather than in a second read.
#[derive(Clone, Debug)]
pub struct PositionGrant {
    /// The decision the seat resolves.
    pub decision: PositionDecision,
    /// The largest effect a granted row carries; `None` when the row sets no ceiling (and for a
    /// delegation, whose authority class *is* the grant).
    pub max_effect: Option<String>,
}

/// A new seat.
#[derive(Clone, Debug)]
pub struct NewPosition {
    /// `line | change`.
    pub chain: String,
    /// The scope kind.
    pub scope_kind: String,
    /// The department row when the kind is `department`.
    pub department_id: Option<Uuid>,
    /// The portfolio row when the kind is `portfolio`.
    pub portfolio_id: Option<Uuid>,
    /// The value-stream row when the kind is `value_stream`.
    pub value_stream_id: Option<Uuid>,
    /// The programme row when the kind is `programme`.
    pub programme_id: Option<Uuid>,
    /// The tranche row when the kind is `tranche` (the ART).
    pub tranche_id: Option<Uuid>,
    /// The project row when the kind is `project`.
    pub project_id: Option<Uuid>,
    /// The team row when the kind is `team`.
    pub team_id: Option<Uuid>,
    /// The work-package row when the kind is `work_package`.
    pub work_package_id: Option<Uuid>,
    /// The capability row when the kind is `capability`.
    pub capability_id: Option<Uuid>,
    /// The job the seat is, when it is one.
    pub job_id: Option<Uuid>,
    /// The command edge, when the seat is not a root.
    pub parent_position_id: Option<Uuid>,
    /// The holder; NULL = vacant.
    pub holder_user_id: Option<Uuid>,
    /// The executor binding, when there is one.
    pub binding_id: Option<Uuid>,
    /// Display title.
    pub title: String,
    /// Free metadata.
    pub meta: Value,
}

/// The mutable half of a seat: an absent field is left alone.
#[derive(Clone, Debug, Default)]
pub struct PositionPatch {
    /// New title.
    pub title: Option<String>,
    /// New status (`open | active | closed`).
    pub status: Option<String>,
    /// New metadata.
    pub meta: Option<Value>,
    /// A new holder (set only; vacancy is the seat's creation state or a deleted user).
    pub holder_user_id: Option<Uuid>,
    /// A new parent edge (set only; detaching a seat to a root is not a U1 operation).
    pub parent_position_id: Option<Uuid>,
}

/// The chart read's scope.
#[derive(Clone, Debug)]
pub struct ChartScope {
    /// `tenant | department | portfolio | programme | project | work_package | capability`.
    pub scope_kind: String,
    /// The scope row; absent for the tenant chart.
    pub scope_id: Option<Uuid>,
}

/// One chart edge: the parent seat and the child it commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChartEdge {
    /// The commanding seat.
    pub parent_id: Uuid,
    /// The commanded seat.
    pub child_id: Uuid,
}

/// One RACI letter over a chart's scope: the seat, the letter and the subject it covers.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ChartOverlay {
    /// The seat that carries the letter.
    pub position_id: Uuid,
    /// `R | A | C | I`.
    pub letter: String,
    /// The subject kind (the chart's scope kind).
    pub subject_kind: String,
    /// The subject row (the chart's scope row).
    pub subject_id: Uuid,
}

/// The graph at one scope: the nodes, their command edges, and the RACI letters over that scope,
/// all read on the same connection.
#[derive(Clone, Debug)]
pub struct PositionChart {
    /// The seats in the scope.
    pub nodes: Vec<PositionRow>,
    /// The parent→child edges among the returned seats.
    pub edges: Vec<ChartEdge>,
    /// The RACI letters over the chart's own scope; empty for the tenant and portfolio charts,
    /// which have no RACI subject.
    pub overlay: Vec<ChartOverlay>,
}

/// A new authority row.
#[derive(Clone, Debug)]
pub struct NewAuthority {
    /// The seat.
    pub position_id: Uuid,
    /// The action the row is about.
    pub action: String,
    /// The decision class within the action.
    pub decision_class: String,
    /// `true` grants; `false` withholds.
    pub allowed: bool,
    /// The largest effect a grant carries.
    pub max_effect: Option<String>,
}

/// A new delegation.
#[derive(Clone, Debug)]
pub struct NewDelegation {
    /// The seat whose authority moves.
    pub position_id: Uuid,
    /// The user the authority belongs to.
    pub from_user_id: Uuid,
    /// The user it is lent to.
    pub to_user_id: Uuid,
    /// The authority class moved.
    pub authority_class: String,
    /// When it starts.
    pub starts_at: DateTime<Utc>,
    /// When it lapses.
    pub ends_at: DateTime<Utc>,
}

const POSITION_COLUMNS: &str = "id, chain, scope_kind, department_id, portfolio_id, \
                                value_stream_id, programme_id, tranche_id, project_id, team_id, \
                                work_package_id, capability_id, job_id, parent_position_id, \
                                holder_user_id, binding_id, title, status, meta, version, \
                                created_at, updated_at";
/// The same list qualified to `c`, for the chart's recursive term (which also sees `down`).
const POSITION_COLUMNS_C: &str = "c.id, c.chain, c.scope_kind, c.department_id, c.portfolio_id, \
                                  c.value_stream_id, c.programme_id, c.tranche_id, c.project_id, \
                                  c.team_id, c.work_package_id, c.capability_id, c.job_id, \
                                  c.parent_position_id, c.holder_user_id, c.binding_id, \
                                  c.title, c.status, c.meta, c.version, c.created_at, \
                                  c.updated_at";
const DELEGATION_COLUMNS: &str = "id, position_id, from_user_id, to_user_id, authority_class, \
                                  starts_at, ends_at, revoked_at, created_at";

/// Create one seat.
pub async fn position_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewPosition,
) -> Result<PositionRow, PositionStoreError> {
    validate_shape(input)?;
    ensure_scope_rows_tx(conn, tenant, input).await?;
    if let Some(job_id) = input.job_id {
        ensure_in_tenant_tx(conn, tenant, "job_catalogue", job_id, "job").await?;
    }
    if let Some(binding_id) = input.binding_id {
        ensure_in_tenant_tx(conn, tenant, "job_binding", binding_id, "binding").await?;
    }
    if let Some(holder) = input.holder_user_id {
        ensure_member_tx(conn, tenant, holder).await?;
    }
    if let Some(parent_id) = input.parent_position_id {
        let parent = position_get_tx(conn, tenant, parent_id).await?;
        ensure_parent_tx(
            conn,
            tenant,
            &parent,
            &input.chain,
            &input.scope_kind,
            input.department_id,
        )
        .await?;
    }

    let sql = format!(
        "INSERT INTO position
            (tenant_id, chain, scope_kind, department_id, portfolio_id, value_stream_id,
             programme_id, tranche_id, project_id, team_id, work_package_id, capability_id,
             job_id, parent_position_id, holder_user_id, binding_id, title, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17,
                 $18)
         RETURNING {POSITION_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.chain)
        .bind(&input.scope_kind)
        .bind(input.department_id)
        .bind(input.portfolio_id)
        .bind(input.value_stream_id)
        .bind(input.programme_id)
        .bind(input.tranche_id)
        .bind(input.project_id)
        .bind(input.team_id)
        .bind(input.work_package_id)
        .bind(input.capability_id)
        .bind(input.job_id)
        .bind(input.parent_position_id)
        .bind(input.holder_user_id)
        .bind(input.binding_id)
        .bind(&input.title)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one seat.
pub async fn position_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<PositionRow, PositionStoreError> {
    let sql = format!("SELECT {POSITION_COLUMNS} FROM position WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(PositionStoreError::NotFound("position"))
}

/// Every seat of the tenant, optionally filtered by chain, scope kind, scope row and status.
#[allow(clippy::too_many_arguments)]
pub async fn positions_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    chain: Option<&str>,
    scope_kind: Option<&str>,
    scope_id: Option<Uuid>,
    status: Option<&str>,
) -> Result<Vec<PositionRow>, PositionStoreError> {
    if scope_id.is_some() && scope_kind.is_none() {
        return Err(PositionStoreError::InvalidScope(
            "scope_id requires scope_kind",
        ));
    }
    if let Some(kind) = scope_kind {
        scope_column(kind).ok_or(PositionStoreError::InvalidScope(
            "scope_kind must be one of tenant, department, portfolio, value_stream, programme, \
             tranche, project, team, work_package, capability",
        ))?;
    }
    let sql = format!(
        "SELECT {POSITION_COLUMNS} FROM position
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR chain = $2)
            AND ($3::text IS NULL OR scope_kind = $3)
            AND ($4::uuid IS NULL
                 OR ($5 = 'department' AND department_id = $4)
                 OR ($5 = 'portfolio' AND portfolio_id = $4)
                 OR ($5 = 'value_stream' AND value_stream_id = $4)
                 OR ($5 = 'programme' AND programme_id = $4)
                 OR ($5 = 'tranche' AND tranche_id = $4)
                 OR ($5 = 'project' AND project_id = $4)
                 OR ($5 = 'team' AND team_id = $4)
                 OR ($5 = 'work_package' AND work_package_id = $4)
                 OR ($5 = 'capability' AND capability_id = $4))
            AND ($6::text IS NULL OR status = $6)
          ORDER BY created_at, id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(chain.map(str::to_owned))
        .bind(scope_kind.map(str::to_owned))
        .bind(scope_id)
        .bind(scope_kind.map(str::to_owned))
        .bind(status.map(str::to_owned))
        .fetch_all(&mut *conn)
        .await?)
}

/// Update the mutable half of a seat, refusing a re-parent that widens the scope or closes a
/// loop.
pub async fn position_update_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    patch: &PositionPatch,
) -> Result<PositionRow, PositionStoreError> {
    let current = position_get_tx(conn, tenant, id).await?;
    if current.version != expected_version {
        return Err(PositionStoreError::VersionMismatch);
    }
    if let Some(holder) = patch.holder_user_id {
        ensure_member_tx(conn, tenant, holder).await?;
    }
    if let Some(parent_id) = patch.parent_position_id {
        // Serialize every re-parent in this (tenant, chain): the ancestry read below must not
        // race another edge change. A create only attaches a new node, so it cannot close a
        // loop and does not take the lock.
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
            .bind(tenant.as_uuid().to_string())
            .bind(&current.chain)
            .execute(&mut *conn)
            .await?;
        if parent_id == id {
            return Err(PositionStoreError::Cycle);
        }
        let parent = position_get_tx(conn, tenant, parent_id).await?;
        // The loop is the blocking defect: a descendant necessarily sits at the same or a
        // narrower scope, so the breadth rule would refuse the same edge under a different
        // code. Report the cycle the caller actually caused (issue #1130 P1.3).
        if position_is_ancestor_tx(conn, tenant, parent_id, id).await? {
            return Err(PositionStoreError::Cycle);
        }
        ensure_parent_tx(
            conn,
            tenant,
            &parent,
            &current.chain,
            &current.scope_kind,
            current.department_id,
        )
        .await?;
    }
    let sql = format!(
        "UPDATE position
            SET title = COALESCE($3, title),
                status = COALESCE($4, status),
                meta = COALESCE($5, meta),
                holder_user_id = COALESCE($6, holder_user_id),
                parent_position_id = COALESCE($7, parent_position_id),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $8
          RETURNING {POSITION_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.title.as_deref())
        .bind(patch.status.as_deref())
        .bind(patch.meta.as_ref())
        .bind(patch.holder_user_id)
        .bind(patch.parent_position_id)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(PositionStoreError::VersionMismatch)
}

/// Close a seat. A replayed close returns the closed row unchanged.
pub async fn position_close_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
) -> Result<PositionRow, PositionStoreError> {
    let current = position_get_tx(conn, tenant, id).await?;
    if current.version != expected_version {
        return Err(PositionStoreError::VersionMismatch);
    }
    if current.status == "closed" {
        return Ok(current);
    }
    let sql = format!(
        "UPDATE position
            SET status = 'closed', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {POSITION_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(PositionStoreError::VersionMismatch)
}

/// The ancestors of one seat, nearest first: `(ancestor_id, depth)` with depth ≥ 1.
pub async fn position_ancestors_tx(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Vec<(Uuid, i32)>, PositionStoreError> {
    Ok(sqlx::query_as::<_, (Uuid, i32)>(
        "SELECT ancestor_id, depth FROM chain_of_command
          WHERE position_id = $1 AND ancestor_id <> $1
          ORDER BY depth",
    )
    .bind(id)
    .fetch_all(&mut *conn)
    .await?)
}

/// The graph at one scope: the seats at that scope and every seat beneath them, with their
/// command edges.
pub async fn position_chart_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &ChartScope,
) -> Result<PositionChart, PositionStoreError> {
    let tenant_chart = scope.scope_kind == "tenant";
    let column = if tenant_chart {
        "id"
    } else {
        scope_column(&scope.scope_kind).ok_or(PositionStoreError::InvalidScope(
            "scope_kind must be one of tenant, department, portfolio, value_stream, programme, \
             tranche, project, team, work_package, capability",
        ))?
    };
    if !tenant_chart && scope.scope_id.is_none() {
        return Err(PositionStoreError::InvalidScope(
            "a non-tenant chart requires its scope row",
        ));
    }
    let sql = format!(
        "WITH RECURSIVE down AS (
            SELECT {POSITION_COLUMNS} FROM position
             WHERE tenant_id = $1
               AND ($2 = 'tenant' OR (scope_kind = $2 AND {column} = $3))
            UNION
            SELECT {POSITION_COLUMNS_C} FROM position c
              JOIN down d ON c.parent_position_id = d.id
             WHERE c.tenant_id = $1
         )
         SELECT {POSITION_COLUMNS} FROM down ORDER BY created_at, id"
    );
    let nodes: Vec<PositionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&scope.scope_kind)
        .bind(scope.scope_id)
        .fetch_all(&mut *conn)
        .await?;
    let ids: std::collections::HashSet<Uuid> = nodes.iter().map(|node| node.id).collect();
    let edges = nodes
        .iter()
        .filter_map(|node| {
            node.parent_position_id
                .filter(|parent| ids.contains(parent))
                .map(|parent_id| ChartEdge {
                    parent_id,
                    child_id: node.id,
                })
        })
        .collect();
    // The overlay is the RACI letters over the chart's own scope, read on the same connection.
    // The tenant chart has no RACI subject, and portfolio is not one of §4.7's RACI subject
    // kinds, so those charts carry none rather than inventing a letter.
    let overlay: Vec<ChartOverlay> =
        if tenant_chart || !crate::raci::SUBJECT_KINDS.contains(&scope.scope_kind.as_str()) {
            Vec::new()
        } else {
            sqlx::query_as(
                "SELECT position_id, letter, subject_kind, subject_id
                   FROM raci_assignment
                  WHERE tenant_id = $1 AND subject_kind = $2 AND subject_id = $3
                  ORDER BY letter, position_id",
            )
            .bind(tenant.as_uuid())
            .bind(&scope.scope_kind)
            .bind(scope.scope_id)
            .fetch_all(&mut *conn)
            .await?
        };
    Ok(PositionChart {
        nodes,
        edges,
        overlay,
    })
}

/// Set (or replace) one authority row.
pub async fn position_authority_set_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewAuthority,
    updated_by: Uuid,
) -> Result<AuthorityRow, PositionStoreError> {
    position_get_tx(conn, tenant, input.position_id).await?;
    ensure_member_tx(conn, tenant, updated_by).await?;
    let row = sqlx::query_as::<_, AuthorityRow>(
        "INSERT INTO position_authority
            (tenant_id, position_id, action, decision_class, allowed, max_effect, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (position_id, action, decision_class) DO UPDATE
            SET allowed = EXCLUDED.allowed,
                max_effect = EXCLUDED.max_effect,
                updated_by = EXCLUDED.updated_by,
                updated_at = now()
         RETURNING position_id, action, decision_class, allowed, max_effect, updated_by,
                   updated_at",
    )
    .bind(tenant.as_uuid())
    .bind(input.position_id)
    .bind(&input.action)
    .bind(&input.decision_class)
    .bind(input.allowed)
    .bind(&input.max_effect)
    .bind(updated_by)
    .fetch_one(&mut *conn)
    .await?;
    Ok(row)
}

/// Create one delegation. Its window is mandatory and non-empty.
pub async fn position_delegation_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewDelegation,
) -> Result<DelegationRow, PositionStoreError> {
    if input.ends_at <= input.starts_at {
        return Err(PositionStoreError::InvalidWindow);
    }
    position_get_tx(conn, tenant, input.position_id).await?;
    ensure_member_tx(conn, tenant, input.from_user_id).await?;
    ensure_member_tx(conn, tenant, input.to_user_id).await?;
    let sql = format!(
        "INSERT INTO position_delegation
            (tenant_id, position_id, from_user_id, to_user_id, authority_class, starts_at,
             ends_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {DELEGATION_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.position_id)
        .bind(input.from_user_id)
        .bind(input.to_user_id)
        .bind(&input.authority_class)
        .bind(input.starts_at)
        .bind(input.ends_at)
        .fetch_one(&mut *conn)
        .await?)
}

/// Every delegation of one seat, newest first. A lapsed or revoked row is still returned, with
/// its window, so the seat page can show the expiry; the resolver ignores it.
pub async fn position_delegations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
) -> Result<Vec<DelegationRow>, PositionStoreError> {
    let sql = format!(
        "SELECT {DELEGATION_COLUMNS} FROM position_delegation
          WHERE tenant_id = $1 AND position_id = $2
          ORDER BY created_at DESC, id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(position_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// The live delegation for one seat and class, if any. Live means not revoked, started, and not
/// lapsed — a lapsed row is simply not returned.
pub async fn live_delegation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
    authority_class: &str,
) -> Result<Option<DelegationRow>, PositionStoreError> {
    let sql = format!(
        "SELECT {DELEGATION_COLUMNS} FROM position_delegation
          WHERE tenant_id = $1 AND position_id = $2 AND authority_class = $3
            AND revoked_at IS NULL
            AND starts_at <= now()
            AND ends_at > now()
          ORDER BY starts_at DESC, id
          LIMIT 1"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(position_id)
        .bind(authority_class)
        .fetch_optional(&mut *conn)
        .await?)
}

/// The one decision read: can this seat decide this action's class?
///
/// A vacant seat refuses even when its authority row allows; a closed seat holds no authority;
/// a live grant resolves (`position` before `delegation`); a lapsed delegation resolves nothing.
/// U2's `precheck` calls this before the meta-role default; U1 proves it directly.
pub async fn position_decision_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
    action: &str,
    decision_class: &str,
) -> Result<PositionDecision, PositionStoreError> {
    Ok(
        position_decision_grant_tx(conn, tenant, position_id, action, decision_class)
            .await?
            .decision,
    )
}

/// [`position_decision_tx`] plus the grant's `max_effect` ceiling.
///
/// The ceiling is part of the grant (SPEC_V2 §4.7: a position may lower an authority, never
/// raise it): the resolver refuses an action whose effect sits above it. A delegation carries no
/// ceiling — its `authority_class` is the whole grant.
pub async fn position_decision_grant_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
    action: &str,
    decision_class: &str,
) -> Result<PositionGrant, PositionStoreError> {
    let seat = position_get_tx(conn, tenant, position_id).await?;
    if seat.holder_user_id.is_none() {
        return Err(PositionStoreError::Vacant);
    }
    if seat.status == "closed" {
        return Ok(PositionGrant {
            decision: PositionDecision::NoGrant,
            max_effect: None,
        });
    }
    let row: Option<(bool, Option<String>)> = sqlx::query_as(
        "SELECT allowed, max_effect FROM position_authority
          WHERE tenant_id = $1 AND position_id = $2 AND action = $3 AND decision_class = $4",
    )
    .bind(tenant.as_uuid())
    .bind(position_id)
    .bind(action)
    .bind(decision_class)
    .fetch_optional(&mut *conn)
    .await?;
    match row {
        Some((true, max_effect)) => Ok(PositionGrant {
            decision: PositionDecision::Granted { via: "position" },
            max_effect,
        }),
        Some((false, max_effect)) => Ok(PositionGrant {
            decision: PositionDecision::Withheld,
            max_effect,
        }),
        None => {
            if live_delegation_tx(conn, tenant, position_id, decision_class)
                .await?
                .is_some()
            {
                Ok(PositionGrant {
                    decision: PositionDecision::Granted { via: "delegation" },
                    max_effect: None,
                })
            } else {
                Ok(PositionGrant {
                    decision: PositionDecision::NoGrant,
                    max_effect: None,
                })
            }
        }
    }
}

/// The caller's active seat for one authority class (T20 U2, #1136).
///
/// Eligible seats are the tenant's `active` seats where the caller is the holder, or where a
/// live delegation for `decision_class` names the caller. When the action names a target scope,
/// exactly one exact-scope match selects; otherwise the caller's sole active seat selects;
/// otherwise no seat resolves and the existing path applies. Ambiguity never resolves on its own.
pub async fn active_seat_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor_id: Uuid,
    decision_class: &str,
    scope: Option<&ChartScope>,
) -> Result<Option<Uuid>, PositionStoreError> {
    if let Some(scope) = scope
        && scope.scope_kind != "tenant"
    {
        scope_column(&scope.scope_kind).ok_or(PositionStoreError::InvalidScope(
            "scope_kind must be one of tenant, department, portfolio, value_stream, programme, \
             tranche, project, team, work_package, capability",
        ))?;
        if scope.scope_id.is_none() {
            return Err(PositionStoreError::InvalidScope(
                "a non-tenant seat scope requires its row",
            ));
        }
    }
    let sql = format!(
        "SELECT {POSITION_COLUMNS} FROM position p
          WHERE p.tenant_id = $1 AND p.status = 'active'
            AND (p.holder_user_id = $2
                 OR EXISTS (SELECT 1 FROM position_delegation d
                             WHERE d.tenant_id = p.tenant_id AND d.position_id = p.id
                               AND d.to_user_id = $2 AND d.authority_class = $3
                               AND d.revoked_at IS NULL
                               AND d.starts_at <= now() AND d.ends_at > now()))
          ORDER BY p.created_at, p.id"
    );
    let rows: Vec<PositionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(actor_id)
        .bind(decision_class)
        .fetch_all(&mut *conn)
        .await?;
    let matches = |row: &PositionRow| match scope {
        None => true,
        Some(scope) if scope.scope_kind == "tenant" => {
            row.scope_kind == "tenant" && row.scope_id().is_none()
        }
        Some(scope) => row.scope_kind == scope.scope_kind && row.scope_id() == scope.scope_id,
    };
    let exact: Vec<&PositionRow> = rows.iter().filter(|row| matches(row)).collect();
    if exact.len() == 1 {
        return Ok(Some(exact[0].id));
    }
    if rows.len() == 1 {
        return Ok(Some(rows[0].id));
    }
    Ok(None)
}

/// Does this seat hold a decision class itself? An allowed `position_authority` row for the
/// class grants it; a live delegation for the class grants it only when the seat has no row for
/// the class at all — an explicit withhold always wins. The escalation walk applies the same
/// predicate to every ancestor, and the benefit accountable-seat read (T20 U7, #1194) applies it
/// to the governing subject's seat before escalating.
pub async fn position_holds_class_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
    decision_class: &str,
) -> Result<bool, PositionStoreError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM position_authority
                         WHERE tenant_id = $1 AND position_id = $2
                           AND decision_class = $3 AND allowed)
             OR (NOT EXISTS (SELECT 1 FROM position_authority
                              WHERE tenant_id = $1 AND position_id = $2
                                AND decision_class = $3)
                 AND EXISTS (SELECT 1 FROM position_delegation
                              WHERE tenant_id = $1 AND position_id = $2
                                AND authority_class = $3 AND revoked_at IS NULL
                                AND starts_at <= now() AND ends_at > now()))",
    )
    .bind(tenant.as_uuid())
    .bind(position_id)
    .bind(decision_class)
    .fetch_one(&mut *conn)
    .await?)
}

/// The lowest ancestor holding a decision class (T20 U2, #1136; SPEC_V2 §4.7).
///
/// Walks `chain_of_command` nearest first. A closed seat is skipped; the first `active` ancestor
/// with an allowed authority row for the class, or a live delegation for it, resolves. A resolved
/// seat with no holder refuses [`PositionStoreError::Vacant`] — a vacancy loses its vote, it never
/// moves it up the chain. `None` when no active ancestor holds the class.
pub async fn position_escalate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
    decision_class: &str,
) -> Result<Option<(Uuid, i32)>, PositionStoreError> {
    position_get_tx(&mut *conn, tenant, position_id).await?;
    for (ancestor_id, depth) in position_ancestors_tx(&mut *conn, position_id).await? {
        let seat = position_get_tx(&mut *conn, tenant, ancestor_id).await?;
        if seat.status != "active" {
            continue;
        }
        if !position_holds_class_tx(&mut *conn, tenant, ancestor_id, decision_class).await? {
            continue;
        }
        if seat.holder_user_id.is_none() {
            return Err(PositionStoreError::Vacant);
        }
        return Ok(Some((ancestor_id, depth)));
    }
    Ok(None)
}

/// The root of the seat's chain: the ancestor with no parent (the seat itself at a root).
///
/// The escalation refusal names the root as well as the class (SPEC_V2 §4.7), so the caller
/// learns where the chain actually ends. The walk is nearest-first over `parent_position_id`,
/// under the tenant's RLS.
pub async fn position_root_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
) -> Result<Uuid, PositionStoreError> {
    let sql = format!(
        "WITH RECURSIVE up AS (
            SELECT {POSITION_COLUMNS} FROM position
             WHERE tenant_id = $1 AND id = $2
            UNION ALL
            SELECT {POSITION_COLUMNS_C} FROM position c
              JOIN up u ON c.id = u.parent_position_id
             WHERE c.tenant_id = $1
         )
         SELECT id FROM up WHERE parent_position_id IS NULL LIMIT 1"
    );
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(position_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(PositionStoreError::NotFound("position"))
}

/// The authority rows of the tenant, filtered by seat, action and class.
pub async fn position_authority_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Option<Uuid>,
    action: Option<&str>,
    decision_class: Option<&str>,
) -> Result<Vec<AuthorityRow>, PositionStoreError> {
    Ok(sqlx::query_as(
        "SELECT position_id, action, decision_class, allowed, max_effect, updated_by, updated_at
           FROM position_authority
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR position_id = $2)
            AND ($3::text IS NULL OR action = $3)
            AND ($4::text IS NULL OR decision_class = $4)
          ORDER BY position_id, action, decision_class",
    )
    .bind(tenant.as_uuid())
    .bind(position_id)
    .bind(action.map(str::to_owned))
    .bind(decision_class.map(str::to_owned))
    .fetch_all(&mut *conn)
    .await?)
}

/// Remove one authority row; the seat falls back to the meta-role default. Replays as a no-op.
pub async fn position_authority_revoke_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
    action: &str,
    decision_class: &str,
) -> Result<(), PositionStoreError> {
    sqlx::query(
        "DELETE FROM position_authority
          WHERE tenant_id = $1 AND position_id = $2 AND action = $3 AND decision_class = $4",
    )
    .bind(tenant.as_uuid())
    .bind(position_id)
    .bind(action)
    .bind(decision_class)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Read one delegation by id, revoked or not. The wire's revoke check needs the row's
/// `from_user_id` before it may end it; a delegation is the holder's act, never an admin's.
pub async fn position_delegation_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<DelegationRow, PositionStoreError> {
    let sql = format!(
        "SELECT {DELEGATION_COLUMNS} FROM position_delegation WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(PositionStoreError::NotFound("delegation"))
}

/// Revoke one delegation. `revoked_at` is set once; a replay returns the same row.
pub async fn position_delegation_revoke_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<DelegationRow, PositionStoreError> {
    let sql = format!(
        "UPDATE position_delegation SET revoked_at = COALESCE(revoked_at, now())
          WHERE tenant_id = $1 AND id = $2
          RETURNING {DELEGATION_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(PositionStoreError::NotFound("delegation"))
}

/// The meta-role family of the seat's job, when the seat has one (`job_catalogue.family`).
///
/// This is the §4.7 "job's meta-role default": the resolver reads it after the position's own
/// grant and before the compiled scope, and `authority.grant` refuses a grant above it.
pub async fn position_job_family_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
) -> Result<Option<String>, PositionStoreError> {
    let row: Option<(Option<Uuid>, Option<String>)> = sqlx::query_as(
        "SELECT p.job_id, j.family
           FROM position p
           LEFT JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
          WHERE p.tenant_id = $1 AND p.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(position_id)
    .fetch_optional(&mut *conn)
    .await?;
    let (job_id, family) = row.ok_or(PositionStoreError::NotFound("position"))?;
    if job_id.is_none() {
        return Ok(None);
    }
    Ok(family.filter(|value| !value.trim().is_empty()))
}

// ── the rules ───────────────────────────────────────────────────────────────────────────────

/// The scope column a kind names, or `None` for an unknown kind.
fn scope_column(scope_kind: &str) -> Option<&'static str> {
    match scope_kind {
        "department" => Some("department_id"),
        "portfolio" => Some("portfolio_id"),
        "value_stream" => Some("value_stream_id"),
        "programme" => Some("programme_id"),
        "tranche" => Some("tranche_id"),
        "project" => Some("project_id"),
        "team" => Some("team_id"),
        "work_package" => Some("work_package_id"),
        "capability" => Some("capability_id"),
        _ => None,
    }
}

/// The scope shape: a tenant seat names no scope row; every other seat names exactly the one row
/// its kind names, and a chain only holds the kinds §4.7 puts in it.
fn validate_shape(input: &NewPosition) -> Result<(), PositionStoreError> {
    let named = [
        input.department_id,
        input.portfolio_id,
        input.value_stream_id,
        input.programme_id,
        input.tranche_id,
        input.project_id,
        input.team_id,
        input.work_package_id,
        input.capability_id,
    ]
    .into_iter()
    .flatten()
    .count();
    match (input.chain.as_str(), input.scope_kind.as_str()) {
        ("line" | "change", "tenant") if named == 0 => Ok(()),
        ("line", "department") if named == 1 && input.department_id.is_some() => Ok(()),
        ("line", "capability") if named == 1 && input.capability_id.is_some() => Ok(()),
        ("change", "portfolio") if named == 1 && input.portfolio_id.is_some() => Ok(()),
        ("change", "value_stream") if named == 1 && input.value_stream_id.is_some() => Ok(()),
        ("change", "programme") if named == 1 && input.programme_id.is_some() => Ok(()),
        ("change", "tranche") if named == 1 && input.tranche_id.is_some() => Ok(()),
        ("change", "project") if named == 1 && input.project_id.is_some() => Ok(()),
        ("change", "team") if named == 1 && input.team_id.is_some() => Ok(()),
        ("change", "work_package") if named == 1 && input.work_package_id.is_some() => Ok(()),
        ("change", "capability") if named == 1 && input.capability_id.is_some() => Ok(()),
        ("line" | "change", "tenant") => Err(PositionStoreError::InvalidScope(
            "a tenant seat names no scope row",
        )),
        (
            "line",
            "value_stream" | "programme" | "tranche" | "project" | "team" | "work_package",
        ) => Err(PositionStoreError::InvalidScope(
            "the change chain's scopes do not belong to the line chain",
        )),
        ("change", "department") => Err(PositionStoreError::InvalidScope(
            "a department seat belongs to the line chain",
        )),
        (
            "line" | "change",
            "department" | "portfolio" | "value_stream" | "programme" | "tranche" | "project"
            | "team" | "work_package" | "capability",
        ) => Err(PositionStoreError::InvalidScope(
            "the seat must name exactly the one scope row its kind names",
        )),
        ("line" | "change", _) => Err(PositionStoreError::InvalidScope(
            "scope_kind must be tenant, department, portfolio, value_stream, programme, tranche, \
             project, team, work_package or capability",
        )),
        (_, _) => Err(PositionStoreError::InvalidScope(
            "chain must be line or change",
        )),
    }
}

/// Every named scope row must exist in THIS tenant (an FK bypasses RLS).
async fn ensure_scope_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewPosition,
) -> Result<(), PositionStoreError> {
    if let Some(id) = input.department_id {
        ensure_in_tenant_tx(conn, tenant, "department", id, "department").await?;
    }
    if let Some(id) = input.portfolio_id {
        ensure_in_tenant_tx(conn, tenant, "portfolio", id, "portfolio").await?;
    }
    if let Some(id) = input.value_stream_id {
        ensure_in_tenant_tx(conn, tenant, "value_stream", id, "value stream").await?;
    }
    if let Some(id) = input.programme_id {
        ensure_in_tenant_tx(conn, tenant, "programme", id, "programme").await?;
    }
    if let Some(id) = input.tranche_id {
        ensure_in_tenant_tx(conn, tenant, "programme_tranche", id, "tranche").await?;
    }
    if let Some(id) = input.project_id {
        ensure_in_tenant_tx(conn, tenant, "project", id, "project").await?;
    }
    if let Some(id) = input.team_id {
        ensure_in_tenant_tx(conn, tenant, "team", id, "team").await?;
    }
    if let Some(id) = input.work_package_id {
        let kind: Option<String> =
            sqlx::query_scalar("SELECT kind FROM wbs_node WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(id)
                .fetch_optional(&mut *conn)
                .await?;
        match kind.as_deref() {
            Some("work_package") => {}
            Some(_) => {
                return Err(PositionStoreError::InvalidScope(
                    "the named wbs_node is not a work package",
                ));
            }
            None => return Err(PositionStoreError::NotFound("work package")),
        }
    }
    if let Some(id) = input.capability_id {
        ensure_in_tenant_tx(conn, tenant, "capability", id, "capability").await?;
    }
    Ok(())
}

/// One row of a static table must resolve in this tenant.
async fn ensure_in_tenant_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    table: &'static str,
    id: Uuid,
    what: &'static str,
) -> Result<(), PositionStoreError> {
    debug_assert!(
        [
            "department",
            "portfolio",
            "value_stream",
            "programme",
            "programme_tranche",
            "project",
            "team",
            "capability",
            "job_catalogue",
            "job_binding"
        ]
        .contains(&table),
        "ensure_in_tenant_tx only takes the static scope tables"
    );
    let sql = format!("SELECT 1 FROM {table} WHERE tenant_id = $1 AND id = $2");
    let found: Option<i32> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    found.map(|_| ()).ok_or(PositionStoreError::NotFound(what))
}

/// A user holds a seat only through a membership of this tenant.
async fn ensure_member_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: Uuid,
) -> Result<(), PositionStoreError> {
    let found: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM membership WHERE tenant_id = $1 AND user_id = $2")
            .bind(tenant.as_uuid())
            .bind(user_id)
            .fetch_optional(&mut *conn)
            .await?;
    found
        .map(|_| ())
        .ok_or(PositionStoreError::NotFound("member"))
}

/// The breadth rule: same chain, and the parent at the same or a broader scope (SPEC_V2 §4.7).
async fn ensure_parent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    parent: &PositionRow,
    child_chain: &str,
    child_scope_kind: &str,
    child_department_id: Option<Uuid>,
) -> Result<(), PositionStoreError> {
    if parent.chain != child_chain {
        return Err(PositionStoreError::ScopeViolation(
            "the parent seat is in another chain",
        ));
    }
    if parent.scope_kind == "capability" {
        return Err(PositionStoreError::ScopeViolation(
            "a capability seat is a root; it never commands another seat",
        ));
    }
    if child_scope_kind == "capability" {
        return if parent.scope_kind == "tenant" {
            Ok(())
        } else {
            Err(PositionStoreError::ScopeViolation(
                "a capability seat is parented to the tenant seat",
            ))
        };
    }
    if child_scope_kind == "department" {
        return match parent.scope_kind.as_str() {
            "tenant" => Ok(()),
            "department" => {
                let (Some(child), Some(parent_department)) =
                    (child_department_id, parent.department_id)
                else {
                    return Err(PositionStoreError::ScopeViolation(
                        "a department seat needs its department row",
                    ));
                };
                if department_is_ancestor_tx(conn, tenant, child, parent_department).await? {
                    Ok(())
                } else {
                    Err(PositionStoreError::ScopeViolation(
                        "the parent seat is a sibling department, not an ancestor",
                    ))
                }
            }
            _ => Err(PositionStoreError::ScopeViolation(
                "a department seat is parented to the tenant or a parent department seat",
            )),
        };
    }
    let child_rank = change_rank(child_scope_kind).ok_or(PositionStoreError::InvalidScope(
        "the change chain's scopes are portfolio, value_stream, programme, tranche, project, team \
         and work_package",
    ))?;
    let parent_rank = change_rank(&parent.scope_kind).ok_or(PositionStoreError::ScopeViolation(
        "the parent seat is not in the change chain's scope order",
    ))?;
    if parent_rank <= child_rank {
        Ok(())
    } else {
        Err(PositionStoreError::ScopeViolation(
            "the child's scope is wider than its parent's",
        ))
    }
}

/// The change chain's order: tenant < portfolio < value_stream < programme < tranche < project =
/// team < work_package.
fn change_rank(scope_kind: &str) -> Option<u8> {
    match scope_kind {
        "tenant" => Some(0),
        "portfolio" => Some(1),
        "value_stream" => Some(2),
        "programme" => Some(3),
        "tranche" => Some(4),
        "project" | "team" => Some(5),
        "work_package" => Some(6),
        _ => None,
    }
}

/// Whether `ancestor` is `department` itself or one of its ancestors in the department tree.
async fn department_is_ancestor_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    department: Uuid,
    ancestor: Uuid,
) -> Result<bool, PositionStoreError> {
    let found: Option<bool> = sqlx::query_scalar(
        "WITH RECURSIVE up AS (
            SELECT id, parent_id FROM department WHERE tenant_id = $1 AND id = $2
            UNION ALL
            SELECT d.id, d.parent_id FROM department d
              JOIN up ON d.id = up.parent_id
             WHERE d.tenant_id = $1
         )
         SELECT EXISTS (SELECT 1 FROM up WHERE id = $3)",
    )
    .bind(tenant.as_uuid())
    .bind(department)
    .bind(ancestor)
    .fetch_one(&mut *conn)
    .await?;
    Ok(found.unwrap_or(false))
}

/// Whether `ancestor` is `seat` itself or one of its ancestors in the seat graph.
async fn position_is_ancestor_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    seat: Uuid,
    ancestor: Uuid,
) -> Result<bool, PositionStoreError> {
    let found: Option<bool> = sqlx::query_scalar(
        "WITH RECURSIVE up AS (
            SELECT id, parent_position_id FROM position WHERE tenant_id = $1 AND id = $2
            UNION ALL
            SELECT p.id, p.parent_position_id FROM position p
              JOIN up ON p.id = up.parent_position_id
             WHERE p.tenant_id = $1
         )
         SELECT EXISTS (SELECT 1 FROM up WHERE id = $3)",
    )
    .bind(tenant.as_uuid())
    .bind(seat)
    .bind(ancestor)
    .fetch_one(&mut *conn)
    .await?;
    Ok(found.unwrap_or(false))
}
