//! R13-B of the research capability (`docs/plans/research-capability/README.md` §4.4; PLAN.md
//! § R13-B; tracking issue #3423): the search execution record.
//!
//! `research.search_strategy` records a PRISMA identification strategy (databases, queries,
//! dates); executing it against the federated discovery service records one append-only
//! `research_search_run` row over the strategy: the per-query result summaries (hit counts,
//! queried and failed adapters, the registered/candidate identifiers), the totals and the hash
//! of the canonical request that produced it.
//!
//! The table is append-only at the database too (the runtime grants revoke UPDATE/DELETE and
//! the 0259 trigger refuses them).

use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// The closed run status vocabulary — the migration's CHECK.
pub const SEARCH_RUN_STATUSES: [&str; 1] = ["completed"];

/// One `research_search_run` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchSearchRunRow {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the run executed under.
    pub protocol_version_id: Uuid,
    /// The executed search strategy.
    pub strategy_id: Uuid,
    /// Run status (`completed`).
    pub status: String,
    /// Per-query result summaries (a JSON array).
    pub results: Value,
    /// Total hits reported by the discovery service across the queries.
    pub hit_count: i32,
    /// Distinct research sources resolved or registered by this run.
    pub source_count: i32,
    /// SHA-256 of the canonical execution request.
    pub input_hash: String,
    /// The executing actor.
    pub created_by: Option<Uuid>,
    /// Execution instant.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// One search-strategy execution to record.
#[derive(Clone, Debug)]
pub struct NewSearchRun {
    /// The owning project (the strategy's project).
    pub project_id: Uuid,
    /// The protocol version (the strategy's protocol version).
    pub protocol_version_id: Uuid,
    /// The executed strategy.
    pub strategy_id: Uuid,
    /// Per-query result summaries.
    pub results: Value,
    /// Total hits across the queries.
    pub hit_count: i32,
    /// Distinct research sources resolved or registered.
    pub source_count: i32,
    /// SHA-256 of the canonical execution request.
    pub input_hash: String,
    /// The executing actor.
    pub created_by: Option<Uuid>,
}

/// Why a search-run read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchSearchStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the search-run model refuses (`search_run_invalid`).
    #[error("search_run_invalid: {0}")]
    Invalid(&'static str),
}

const SEARCH_RUN_COLUMNS: &str = "id, project_id, protocol_version_id, strategy_id, status, \
                                   results, hit_count, source_count, input_hash, created_by, \
                                   created_at";

/// Lowercase hex SHA-256 (64 characters).
fn valid_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Record one executed search-strategy run. Append-only.
pub async fn search_run_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewSearchRun,
) -> Result<ResearchSearchRunRow, ResearchSearchStoreError> {
    if !input.results.is_array() {
        return Err(ResearchSearchStoreError::Invalid(
            "results must be a JSON array",
        ));
    }
    if input.hit_count < 0 || input.source_count < 0 {
        return Err(ResearchSearchStoreError::Invalid(
            "hit_count and source_count must not be negative",
        ));
    }
    if !valid_hash(&input.input_hash) {
        return Err(ResearchSearchStoreError::Invalid(
            "input_hash must be a lowercase 64-hex sha256",
        ));
    }
    let sql = format!(
        "INSERT INTO research_search_run
             (tenant_id, project_id, protocol_version_id, strategy_id, status, results,
              hit_count, source_count, input_hash, created_by)
         VALUES ($1, $2, $3, $4, 'completed', $5, $6, $7, $8, $9)
         RETURNING {SEARCH_RUN_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(input.protocol_version_id)
        .bind(input.strategy_id)
        .bind(&input.results)
        .bind(input.hit_count)
        .bind(input.source_count)
        .bind(&input.input_hash)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one executed search run of this tenant.
pub async fn search_run_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<ResearchSearchRunRow, ResearchSearchStoreError> {
    let sql = format!(
        "SELECT {SEARCH_RUN_COLUMNS} FROM research_search_run
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchSearchStoreError::NotFound("research search run"))
}

/// List the tenant's executed search runs, newest first; optionally narrowed to one strategy.
pub async fn search_run_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<ResearchSearchRunRow>, ResearchSearchStoreError> {
    if !(1..=200).contains(&limit) {
        return Err(ResearchSearchStoreError::Invalid(
            "limit is between 1 and 200",
        ));
    }
    let sql = format!(
        "SELECT {SEARCH_RUN_COLUMNS} FROM research_search_run
          WHERE tenant_id = $1 AND ($2::uuid IS NULL OR strategy_id = $2)
          ORDER BY created_at DESC, id DESC
          LIMIT $3"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(strategy_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}
