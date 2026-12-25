#![forbid(unsafe_code)]
//! Read-only tenant state behind the `coverage.*` family: project rows, their tranche and
//! programme placement, architecture-artefact counts and the latest tranche review evidence.
//!
//! Every query binds `tenant_id` explicitly on top of FORCE RLS and excludes hidden
//! (`project.hidden`) test-residue rows, matching `list_projects_tx`. No table is written and
//! no new table is created: the `coverage.*` actions project this state beside the embedded
//! committed snapshots.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// One project row with its tranche and programme placement.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CoverageProjectRow {
    /// Project id.
    pub id: Uuid,
    /// Tenant-unique project key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// `draft | active | paused | closed | archived`.
    pub status: String,
    /// Delivery phase, when set.
    pub phase_code: Option<String>,
    /// Programme placement.
    pub programme_id: Option<Uuid>,
    /// Tranche placement.
    pub tranche_id: Option<Uuid>,
    /// Project metadata (declared `measured_status`, `plan`, …).
    pub meta: Value,
    /// Tranche number, when placed.
    pub tranche_number: Option<i32>,
    /// Tranche state, when placed.
    pub tranche_state: Option<String>,
    /// Tranche name, when placed.
    pub tranche_name: Option<String>,
    /// Tranche entry criteria, when placed.
    pub tranche_entry_criteria: Option<Value>,
    /// Tranche exit criteria, when placed.
    pub tranche_exit_criteria: Option<Value>,
    /// Tranche review date, when placed.
    pub tranche_review_at: Option<DateTime<Utc>>,
    /// Programme display name, when placed.
    pub programme_name: Option<String>,
    /// Programme autonomy ceiling, when placed.
    pub programme_autonomy_ceiling: Option<String>,
}

/// One programme row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CoverageProgrammeRow {
    /// Programme id.
    pub id: Uuid,
    /// Display name.
    pub name: String,
    /// Free-text status.
    pub status: String,
    /// Programme autonomy ceiling, when set.
    pub autonomy_ceiling: Option<String>,
}

/// One tranche row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CoverageTrancheRow {
    /// Tranche id.
    pub id: Uuid,
    /// Programme id.
    pub programme_id: Uuid,
    /// Tranche number.
    pub number: i32,
    /// Tranche name.
    pub name: String,
    /// `planned | authorised | in_review | closed | paused | stopped | retired`.
    pub state: String,
    /// Declared entry criteria.
    pub entry_criteria: Value,
    /// Declared exit criteria.
    pub exit_criteria: Value,
    /// Review date, when set.
    pub review_at: Option<DateTime<Utc>>,
}

/// One label/count bucket.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct LabelCountRow {
    /// The label (`project.status` or `programme_tranche.state`).
    pub label: String,
    /// Rows with that label.
    pub count: i64,
}

/// Measured-status coverage counts over the tenant's projects.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct MeasuredStatusCountsRow {
    /// Non-hidden projects.
    pub total: i64,
    /// Projects whose `meta` carries `measured_status`.
    pub with_measured_status: i64,
    /// Projects whose `meta` carries no `measured_status`.
    pub without_measured_status: i64,
}

/// Architecture-artefact status counts for one project.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ProjectArchitectureCounts {
    /// Project id.
    pub project_id: Uuid,
    /// All artefact rows of the project.
    pub total: i64,
    /// `approved` rows.
    pub approved: i64,
    /// `draft` rows.
    pub draft: i64,
    /// `in_review` rows.
    pub in_review: i64,
    /// Any other status (`superseded`, `archived`).
    pub other: i64,
}

/// The latest recorded review of one tranche.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct TrancheReviewRow {
    /// Tranche id.
    pub tranche_id: Uuid,
    /// Review row id.
    pub id: Uuid,
    /// `continue | pause | stop | close`.
    pub decision: String,
    /// When reviewed.
    pub reviewed_at: DateTime<Utc>,
    /// Published review document, when recorded.
    pub document_id: Option<Uuid>,
    /// Review evidence document.
    pub evidence: Value,
}

const PROJECT_COLUMNS: &str = "p.id, p.key, p.name, p.status, p.phase_code, p.programme_id, \
    p.tranche_id, p.meta, t.number AS tranche_number, t.state AS tranche_state, \
    t.name AS tranche_name, t.entry_criteria AS tranche_entry_criteria, \
    t.exit_criteria AS tranche_exit_criteria, t.review_at AS tranche_review_at, \
    pr.name AS programme_name, pr.autonomy_ceiling AS programme_autonomy_ceiling";

/// List non-hidden projects of the tenant, optionally narrowed by project, programme or tranche.
pub async fn list_coverage_projects_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
    tranche_id: Option<Uuid>,
) -> Result<Vec<CoverageProjectRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {PROJECT_COLUMNS}
           FROM project p
           LEFT JOIN programme_tranche t
             ON t.tenant_id = p.tenant_id AND t.id = p.tranche_id
           LEFT JOIN programme pr
             ON pr.tenant_id = p.tenant_id AND pr.id = p.programme_id
          WHERE p.tenant_id = $1
            AND NOT p.hidden
            AND ($2::uuid IS NULL OR p.id = $2)
            AND ($3::uuid IS NULL OR p.programme_id = $3)
            AND ($4::uuid IS NULL OR p.tranche_id = $4)
          ORDER BY p.key, p.id"
    );
    sqlx::query_as::<_, CoverageProjectRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(programme_id)
        .bind(tranche_id)
        .fetch_all(&mut *conn)
        .await
}

/// Read one non-hidden project in the caller's tenant.
pub async fn get_coverage_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<CoverageProjectRow>, sqlx::Error> {
    Ok(
        list_coverage_projects_tx(&mut *conn, tenant, Some(project_id), None, None)
            .await?
            .into_iter()
            .next(),
    )
}

/// Read one programme in the caller's tenant.
pub async fn get_coverage_programme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Option<CoverageProgrammeRow>, sqlx::Error> {
    sqlx::query_as::<_, CoverageProgrammeRow>(
        "SELECT id, name, status, autonomy_ceiling
           FROM programme
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_optional(&mut *conn)
    .await
}

/// List the tranches of one programme, optionally one tranche.
pub async fn list_coverage_tranches_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
    tranche_id: Option<Uuid>,
) -> Result<Vec<CoverageTrancheRow>, sqlx::Error> {
    sqlx::query_as::<_, CoverageTrancheRow>(
        "SELECT id, programme_id, number, name, state, entry_criteria, exit_criteria, review_at
           FROM programme_tranche
          WHERE tenant_id = $1 AND programme_id = $2
            AND ($3::uuid IS NULL OR id = $3)
          ORDER BY number, id",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .bind(tranche_id)
    .fetch_all(&mut *conn)
    .await
}

/// Project counts grouped by `project.status`.
pub async fn project_status_counts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Option<Uuid>,
) -> Result<Vec<LabelCountRow>, sqlx::Error> {
    sqlx::query_as::<_, LabelCountRow>(
        "SELECT status AS label, count(*)::bigint AS count
           FROM project
          WHERE tenant_id = $1 AND NOT hidden
            AND ($2::uuid IS NULL OR programme_id = $2)
          GROUP BY status
          ORDER BY status",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_all(&mut *conn)
    .await
}

/// Tranche counts grouped by `programme_tranche.state`.
pub async fn tranche_state_counts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Option<Uuid>,
) -> Result<Vec<LabelCountRow>, sqlx::Error> {
    sqlx::query_as::<_, LabelCountRow>(
        "SELECT state AS label, count(*)::bigint AS count
           FROM programme_tranche
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR programme_id = $2)
          GROUP BY state
          ORDER BY state",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_all(&mut *conn)
    .await
}

/// Measured-status coverage counts over non-hidden projects.
pub async fn measured_status_counts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Option<Uuid>,
) -> Result<MeasuredStatusCountsRow, sqlx::Error> {
    sqlx::query_as::<_, MeasuredStatusCountsRow>(
        "SELECT count(*)::bigint AS total,
                count(*) FILTER (WHERE meta ? 'measured_status')::bigint AS with_measured_status,
                count(*) FILTER (WHERE NOT (meta ? 'measured_status'))::bigint
                    AS without_measured_status
           FROM project
          WHERE tenant_id = $1 AND NOT hidden
            AND ($2::uuid IS NULL OR programme_id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_one(&mut *conn)
    .await
}

/// Architecture-artefact status counts for the given projects.
pub async fn project_architecture_counts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_ids: &[Uuid],
) -> Result<Vec<ProjectArchitectureCounts>, sqlx::Error> {
    if project_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as::<_, ProjectArchitectureCounts>(
        "SELECT project_id,
                count(*)::bigint AS total,
                count(*) FILTER (WHERE status = 'approved')::bigint AS approved,
                count(*) FILTER (WHERE status = 'draft')::bigint AS draft,
                count(*) FILTER (WHERE status = 'in_review')::bigint AS in_review,
                count(*) FILTER (WHERE status NOT IN ('approved', 'draft', 'in_review'))::bigint
                    AS other
           FROM architecture_artifact
          WHERE tenant_id = $1 AND project_id = ANY($2::uuid[])
          GROUP BY project_id
          ORDER BY project_id",
    )
    .bind(tenant.as_uuid())
    .bind(project_ids)
    .fetch_all(&mut *conn)
    .await
}

/// The latest recorded review per tranche.
pub async fn latest_tranche_reviews_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche_ids: &[Uuid],
) -> Result<Vec<TrancheReviewRow>, sqlx::Error> {
    if tranche_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as::<_, TrancheReviewRow>(
        "SELECT DISTINCT ON (tranche_id)
                tranche_id, id, decision, reviewed_at, document_id, evidence
           FROM programme_tranche_review
          WHERE tenant_id = $1 AND tranche_id = ANY($2::uuid[])
          ORDER BY tranche_id, reviewed_at DESC, id DESC",
    )
    .bind(tenant.as_uuid())
    .bind(tranche_ids)
    .fetch_all(&mut *conn)
    .await
}
