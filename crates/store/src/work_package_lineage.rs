#![forbid(unsafe_code)]
//! Work-package lineage record helpers (ADR 0043, conveyor#3835).
//!
//! Three record-side gaps the A4 dossier measured as engine-surface absences:
//!
//! - typed WBS-to-WBS dependency edges (`wbs_dependency`, kind `needs` for the work-package
//!   graph): the set replaces one node's outgoing edges atomically and refuses a self-edge, a
//!   duplicate, an unresolved node and a cycle in the writing transaction (the same D-T1-6 rule
//!   `project_dependency` follows);
//! - the tenant's synced GitHub pull-request facts, read by `wbs.update status=accepted` to bind
//!   a work package's acceptance to its merged PR, merge SHA and `@verify` scenarios;
//! - the programme-definition governance jobs (`seed/programme-definition.json` `jobs`) as active
//!   `job_catalogue` rows in the `programme_governance` industry.
//!
//! Every function is `_tx`: the caller has already opened a tenant-scoped transaction.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::spine::PlanError;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::spine::{PlanStoreError, get_wbs_tx};

// ── WBS dependency edges ──────────────────────────────────────────────────────────────────

/// A typed WBS-to-WBS dependency edge.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct WbsDependencyRecord {
    /// The row id.
    pub id: Uuid,
    /// The dependent node.
    pub from_node: Uuid,
    /// The prerequisite node.
    pub to_node: Uuid,
    /// `blocks | needs | supersedes | informs`.
    pub kind: String,
    /// Free-form metadata.
    pub meta: Value,
    /// Creation time.
    pub created_at: DateTime<Utc>,
}

/// Replace one WBS node's outgoing dependency edges atomically, refusing a cycle.
pub async fn set_wbs_dependencies_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    from_node: Uuid,
    edges: &[(Uuid, String)],
) -> Result<Vec<WbsDependencyRecord>, PlanStoreError> {
    if get_wbs_tx(&mut *conn, tenant, from_node).await?.is_none() {
        return Err(PlanStoreError::NotFound { what: "WBS node" });
    }
    // Every target must resolve in THIS tenant: the FK bypasses RLS (CONTRACT §2). Validate the
    // whole set before any delete so a refused set never touches the node's existing edges.
    for (index, (to_node, kind)) in edges.iter().enumerate() {
        if *to_node == from_node {
            return Err(PlanStoreError::Illegal(PlanError::WbsSelfDependency));
        }
        let present: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM wbs_node WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(to_node)
        .fetch_one(&mut *conn)
        .await?;
        if !present {
            return Err(PlanStoreError::Illegal(
                PlanError::WbsDependencyUnresolved { node: *to_node },
            ));
        }
        if edges[..index]
            .iter()
            .any(|(other, other_kind)| other == to_node && other_kind == kind)
        {
            return Err(PlanStoreError::Illegal(PlanError::WbsDependencyDuplicate {
                to: *to_node,
                kind: kind.clone(),
            }));
        }
    }
    // Serialise edge replacement per tenant: without it two concurrent writers can each see an
    // acyclic graph and commit a cycle. The lock is transaction-scoped.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))")
        .bind(tenant.as_uuid())
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM wbs_dependency WHERE tenant_id = $1 AND from_node = $2")
        .bind(tenant.as_uuid())
        .bind(from_node)
        .execute(&mut *conn)
        .await?;
    let mut out = Vec::with_capacity(edges.len());
    for (to_node, kind) in edges {
        // A cycle exists when `to_node` can already reach `from_node` through the current edges.
        let reaches: bool = sqlx::query_scalar(
            "WITH RECURSIVE reach(id) AS (
                 SELECT to_node FROM wbs_dependency WHERE tenant_id = $1 AND from_node = $2
                 UNION
                 SELECT d.to_node FROM wbs_dependency d
                   JOIN reach r ON d.from_node = r.id
                  WHERE d.tenant_id = $1
             )
             SELECT EXISTS (SELECT 1 FROM reach WHERE id = $3)",
        )
        .bind(tenant.as_uuid())
        .bind(to_node)
        .bind(from_node)
        .fetch_one(&mut *conn)
        .await?;
        if reaches {
            return Err(PlanStoreError::Illegal(PlanError::WbsDependencyCycle {
                from: from_node,
                to: *to_node,
            }));
        }
        let row: WbsDependencyRecord = sqlx::query_as(
            "INSERT INTO wbs_dependency (tenant_id, from_node, to_node, kind)
             VALUES ($1, $2, $3, $4)
             RETURNING id, from_node, to_node, kind, meta, created_at",
        )
        .bind(tenant.as_uuid())
        .bind(from_node)
        .bind(to_node)
        .bind(kind)
        .fetch_one(&mut *conn)
        .await?;
        out.push(row);
    }
    out.sort_by(|left, right| {
        left.to_node
            .cmp(&right.to_node)
            .then_with(|| left.kind.cmp(&right.kind))
    });
    Ok(out)
}

/// List the dependency edges touching one WBS node (both directions).
pub async fn list_wbs_dependencies_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    node_id: Uuid,
) -> Result<Vec<WbsDependencyRecord>, PlanStoreError> {
    Ok(sqlx::query_as(
        "SELECT id, from_node, to_node, kind, meta, created_at
           FROM wbs_dependency
          WHERE tenant_id = $1 AND (from_node = $2 OR to_node = $2)
          ORDER BY from_node, to_node, kind, id",
    )
    .bind(tenant.as_uuid())
    .bind(node_id)
    .fetch_all(&mut *conn)
    .await?)
}

// ── synced GitHub pull-request facts ──────────────────────────────────────────────────────

/// The synced pull-request fact fields the work-package acceptance check reads.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PullRequestFact {
    /// The pull request number within its repository.
    pub number: i64,
    /// The pull request body (carries the `@verify` scenarios and work-package identity).
    pub body: String,
    /// `open` or `closed`.
    pub state: String,
    /// The head branch name.
    pub head_ref: String,
    /// Whether the pull request has been merged.
    pub merged: bool,
    /// GitHub's merge commit SHA, when merged.
    pub merge_commit_sha: Option<String>,
    /// The last commit of the head branch. GitHub keeps it as it was at the merge.
    pub head_sha: String,
    /// The branch it merges into.
    pub base_ref: String,
}

/// Every synced pull-request fact for one PR number in the tenant (across repositories).
pub async fn pull_request_facts_by_number_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    number: i64,
) -> Result<Vec<PullRequestFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT number, body, state, head_ref, merged, merge_commit_sha, head_sha, base_ref
           FROM github_pull_request_fact
          WHERE tenant_id = $1 AND number = $2
          ORDER BY repository_id, id",
    )
    .bind(tenant.as_uuid())
    .bind(number)
    .fetch_all(&mut *conn)
    .await
}

/// The merged pull requests of one repository whose text holds the work package's full id.
///
/// The first eight characters are not enough: two ids made close together share them.
pub async fn merged_pull_requests_naming_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    work_package_id: Uuid,
) -> Result<Vec<PullRequestFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT number, body, state, head_ref, merged, merge_commit_sha, head_sha, base_ref
           FROM github_pull_request_fact
          WHERE tenant_id = $1 AND repository_id = $2 AND merged
            AND position($3 IN lower(body)) > 0
          ORDER BY number",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(work_package_id.to_string())
    .fetch_all(&mut *conn)
    .await
}

/// The merged pull requests of one repository whose head is one of `branches`.
pub async fn merged_pull_requests_from_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    branches: &[String],
) -> Result<Vec<PullRequestFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT number, body, state, head_ref, merged, merge_commit_sha, head_sha, base_ref
           FROM github_pull_request_fact
          WHERE tenant_id = $1 AND repository_id = $2 AND merged AND head_ref = ANY($3)
          ORDER BY number",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(branches)
    .fetch_all(&mut *conn)
    .await
}

/// Every synced open pull-request fact of the tenant (across repositories).
pub async fn open_pull_request_facts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<PullRequestFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT number, body, state, head_ref, merged, merge_commit_sha, head_sha, base_ref
           FROM github_pull_request_fact
          WHERE tenant_id = $1 AND merged = false AND lower(state) = 'open'
          ORDER BY number, repository_id, id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await
}

/// Whether any of `ids` is a work package of the tenant.
pub async fn any_work_package_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    ids: &[Uuid],
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM wbs_node
              WHERE tenant_id = $1 AND kind = 'work_package' AND id = ANY($2))",
    )
    .bind(tenant.as_uuid())
    .bind(ids)
    .fetch_one(&mut *conn)
    .await
}

// ── programme-definition governance jobs ──────────────────────────────────────────────────

/// One programme-definition governance job (`seed/programme-definition.json` `jobs`).
#[derive(Clone, Debug)]
pub struct ProgrammeDefinitionJob {
    /// Stable job key.
    pub key: String,
    /// Display title.
    pub title: String,
    /// The job family.
    pub family: String,
}

/// One stored programme-definition governance job as the action reads it.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ProgrammeDefinitionJobRow {
    /// Row id.
    pub id: Uuid,
    /// Stable job key.
    pub job_key: String,
    /// The `programme_governance` industry.
    pub industry_id: Uuid,
    /// The job family.
    pub family: String,
    /// Display title.
    pub title: String,
    /// `active`.
    pub status: String,
    /// The row version.
    pub version: i64,
}

/// Upsert the programme-definition jobs in the `programme_governance` industry.
///
/// Idempotent: a job whose title, family, industry and status already match is not updated, so
/// the row's version and `updated_at` stay put; a changed job updates in place.
pub async fn programme_definition_jobs_set_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    jobs: &[ProgrammeDefinitionJob],
) -> Result<Vec<ProgrammeDefinitionJobRow>, sqlx::Error> {
    let industry_id: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name)
         VALUES ($1, 'programme_governance', 'Programme governance')
         ON CONFLICT (tenant_id, key) DO UPDATE SET key = EXCLUDED.key
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *conn)
    .await?;
    for job in jobs {
        sqlx::query(
            "INSERT INTO job_catalogue
                    (tenant_id, job_key, industry_id, family, title, status, definition, meta)
             VALUES ($1, $2, $3, $4, $5, 'active', '{}'::jsonb,
                     '{\"source\":\"programme_definition\"}'::jsonb)
             ON CONFLICT (tenant_id, industry_id, job_key) DO UPDATE
                SET family = EXCLUDED.family,
                    title = EXCLUDED.title,
                    status = 'active',
                    updated_at = now(),
                    version = job_catalogue.version + 1
              WHERE job_catalogue.family IS DISTINCT FROM EXCLUDED.family
                 OR job_catalogue.title IS DISTINCT FROM EXCLUDED.title
                 OR job_catalogue.status IS DISTINCT FROM 'active'",
        )
        .bind(tenant.as_uuid())
        .bind(&job.key)
        .bind(industry_id)
        .bind(&job.family)
        .bind(&job.title)
        .execute(&mut *conn)
        .await?;
    }
    let mut rows = Vec::with_capacity(jobs.len());
    for job in jobs {
        let row: ProgrammeDefinitionJobRow = sqlx::query_as(
            "SELECT id, job_key, industry_id, family, title, status, version
               FROM job_catalogue
              WHERE tenant_id = $1 AND industry_id = $2 AND job_key = $3",
        )
        .bind(tenant.as_uuid())
        .bind(industry_id)
        .bind(&job.key)
        .fetch_one(&mut *conn)
        .await?;
        rows.push(row);
    }
    rows.sort_by(|left, right| left.job_key.cmp(&right.job_key));
    Ok(rows)
}
