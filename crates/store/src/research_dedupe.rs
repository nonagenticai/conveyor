//! R4 of the research capability (PLAN.md § R4; tracking issue #3423): the duplicate-cluster
//! port of the archived evidence-review service.
//!
//! A duplicate cluster is a proposed set of two or more `research_source` records of one
//! `research_protocol_version` that an engine (or a person) believes are the same work. A
//! resolution is a person's append-only judgement on a cluster — `merge` (the survivor is the
//! one kept record), `split` or `no_match` — and a correction is a superseding row. The
//! proposed clusters and their members are immutable; the resolution stream is append-only;
//! both are frozen once the protocol version's screening is complete.
//!
//! The PRISMA flow derivation ([`crate::research_screening::flow_tx`]) reads the clusters: a
//! merged cluster removes its non-survivor members from the active screening population.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a dedupe read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchDedupeStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the dedupe model refuses (`dedupe_invalid`).
    #[error("dedupe_invalid: {0}")]
    Invalid(&'static str),
    /// A research source already belongs to a cluster of this protocol version.
    #[error("dedupe_source_clustered: research source {0} is already in a cluster")]
    SourceAlreadyClustered(Uuid),
    /// The protocol version's screening is complete and frozen.
    #[error("screening_frozen: the protocol version's screening is complete")]
    ScreeningFrozen,
}

/// One `research_dedupe_cluster` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchDedupeClusterRow {
    /// Row id.
    pub id: Uuid,
    /// The protocol version the cluster belongs to.
    pub protocol_version_id: Uuid,
    /// The cluster key, unique within the protocol version.
    pub cluster_key: String,
    /// The proposing actor.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const CLUSTER_COLUMNS: &str = "id, protocol_version_id, cluster_key, created_by, created_at";

/// One `research_dedupe_member` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchDedupeMemberRow {
    /// The cluster.
    pub cluster_id: Uuid,
    /// The research source member.
    pub research_source_id: Uuid,
    /// The similarity score, 0..=1, when the proposer recorded one.
    pub score: Option<f64>,
    /// What the pair matched on.
    pub matched_on: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const MEMBER_COLUMNS: &str =
    "cluster_id, research_source_id, score::float8 AS score, matched_on, created_at";

/// One `research_dedupe_resolution` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchDedupeResolutionRow {
    /// Row id.
    pub id: Uuid,
    /// The cluster resolved.
    pub cluster_id: Uuid,
    /// `merge | split | no_match`.
    pub resolution: String,
    /// The survivor source of a merge.
    pub survivor_source_id: Option<Uuid>,
    /// The required rationale.
    pub rationale: String,
    /// The deciding member.
    pub decided_by: Option<Uuid>,
    /// The resolution this row supersedes, when it is a correction.
    pub supersedes_resolution_id: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const RESOLUTION_COLUMNS: &str = "id, cluster_id, resolution, survivor_source_id, rationale, \
                                  decided_by, supersedes_resolution_id, created_at";

/// One cluster with its members and its current resolution.
#[derive(Clone, Debug)]
pub struct DedupeClusterView {
    /// The cluster identity.
    pub cluster: ResearchDedupeClusterRow,
    /// Its members, oldest first.
    pub members: Vec<ResearchDedupeMemberRow>,
    /// The current (leaf) resolution, when resolved.
    pub current_resolution: Option<ResearchDedupeResolutionRow>,
}

/// One member of a proposed cluster.
#[derive(Clone, Debug)]
pub struct NewDedupeMember {
    /// The research source.
    pub source_id: Uuid,
    /// The similarity score, 0..=1, when known.
    pub score: Option<f64>,
    /// What the pair matched on.
    pub matched_on: String,
}

/// One proposed cluster.
#[derive(Clone, Debug)]
pub struct NewDedupeCluster {
    /// The cluster key, unique within the protocol version.
    pub cluster_key: String,
    /// The cluster's members (at least two).
    pub members: Vec<NewDedupeMember>,
}

/// A batch of proposed clusters for one protocol version.
#[derive(Clone, Debug)]
pub struct NewDedupeClusters {
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// The clusters to propose.
    pub clusters: Vec<NewDedupeCluster>,
    /// The proposing actor.
    pub created_by: Option<Uuid>,
}

/// One resolution to append to a cluster.
#[derive(Clone, Debug)]
pub struct NewDedupeResolution {
    /// The cluster being resolved.
    pub cluster_id: Uuid,
    /// `merge | split | no_match`.
    pub resolution: String,
    /// The survivor source (required for `merge`, forbidden otherwise).
    pub survivor_source_id: Option<Uuid>,
    /// The required rationale.
    pub rationale: String,
    /// The deciding member.
    pub decided_by: Option<Uuid>,
}

const RESOLUTIONS: [&str; 3] = ["merge", "split", "no_match"];

async fn screening_frozen_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM research_screening_result
              WHERE tenant_id = $1 AND protocol_version_id = $2
         )",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_one(&mut *conn)
    .await
}

async fn cluster_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
) -> Result<Vec<ResearchDedupeClusterRow>, ResearchDedupeStoreError> {
    let sql = format!(
        "SELECT {CLUSTER_COLUMNS} FROM research_dedupe_cluster
          WHERE tenant_id = $1 AND protocol_version_id = $2
          ORDER BY created_at, id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .fetch_all(&mut *conn)
        .await?)
}

async fn cluster_view_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cluster: ResearchDedupeClusterRow,
) -> Result<DedupeClusterView, ResearchDedupeStoreError> {
    let member_sql = format!(
        "SELECT {MEMBER_COLUMNS} FROM research_dedupe_member
          WHERE tenant_id = $1 AND cluster_id = $2
          ORDER BY created_at, research_source_id"
    );
    let members = sqlx::query_as(sqlx::AssertSqlSafe(member_sql))
        .bind(tenant.as_uuid())
        .bind(cluster.id)
        .fetch_all(&mut *conn)
        .await?;
    let resolution_sql = format!(
        "SELECT {RESOLUTION_COLUMNS} FROM research_dedupe_resolution r
          WHERE r.tenant_id = $1 AND r.cluster_id = $2
            AND NOT EXISTS (
                SELECT 1 FROM research_dedupe_resolution s
                 WHERE s.tenant_id = r.tenant_id AND s.supersedes_resolution_id = r.id
            )
          ORDER BY r.created_at DESC, r.id DESC
          LIMIT 1"
    );
    let current_resolution = sqlx::query_as(sqlx::AssertSqlSafe(resolution_sql))
        .bind(tenant.as_uuid())
        .bind(cluster.id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(DedupeClusterView {
        cluster,
        members,
        current_resolution,
    })
}

/// Propose duplicate clusters over the research sources of one protocol version.
///
/// Every cluster names at least two distinct member sources; a key and a source may appear
/// only once across the protocol version's clusters (`SourceAlreadyClustered`). The proposal
/// is immutable and frozen once the protocol version's screening is complete.
pub async fn cluster_propose_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewDedupeClusters,
) -> Result<Vec<DedupeClusterView>, ResearchDedupeStoreError> {
    if input.clusters.is_empty() {
        return Err(ResearchDedupeStoreError::Invalid(
            "at least one cluster is required",
        ));
    }
    let version_exists: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM research_protocol_version WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(input.protocol_version_id)
    .fetch_optional(&mut *conn)
    .await?;
    if version_exists.is_none() {
        return Err(ResearchDedupeStoreError::NotFound(
            "research protocol version",
        ));
    }
    crate::research_screening::lock_protocol_version_tx(
        &mut *conn,
        tenant,
        input.protocol_version_id,
    )
    .await?;
    if screening_frozen_tx(&mut *conn, tenant, input.protocol_version_id).await? {
        return Err(ResearchDedupeStoreError::ScreeningFrozen);
    }
    let mut seen_keys: Vec<String> = Vec::with_capacity(input.clusters.len());
    let mut seen_sources: Vec<Uuid> = Vec::new();
    for cluster in &input.clusters {
        let key = cluster.cluster_key.trim();
        if key.is_empty() {
            return Err(ResearchDedupeStoreError::Invalid(
                "cluster_key must not be empty",
            ));
        }
        if seen_keys.iter().any(|existing| existing == key) {
            return Err(ResearchDedupeStoreError::Invalid(
                "cluster_key repeats within the request",
            ));
        }
        seen_keys.push(key.to_owned());
        if cluster.members.len() < 2 {
            return Err(ResearchDedupeStoreError::Invalid(
                "a cluster has at least two members",
            ));
        }
        let mut cluster_sources: Vec<Uuid> = Vec::with_capacity(cluster.members.len());
        for member in &cluster.members {
            if cluster_sources.contains(&member.source_id) {
                return Err(ResearchDedupeStoreError::Invalid(
                    "a source appears twice in one cluster",
                ));
            }
            cluster_sources.push(member.source_id);
            if member
                .score
                .is_some_and(|score| !score.is_finite() || !(0.0..=1.0).contains(&score))
            {
                return Err(ResearchDedupeStoreError::Invalid(
                    "score is between 0 and 1 when present",
                ));
            }
        }
        for source_id in &cluster_sources {
            if seen_sources.contains(source_id) {
                return Err(ResearchDedupeStoreError::SourceAlreadyClustered(*source_id));
            }
            let source_exists: Option<i32> = sqlx::query_scalar(
                "SELECT 1 FROM research_source WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(*source_id)
            .fetch_optional(&mut *conn)
            .await?;
            if source_exists.is_none() {
                return Err(ResearchDedupeStoreError::NotFound("research source"));
            }
            let clustered: bool = sqlx::query_scalar(
                "SELECT EXISTS (
                     SELECT 1 FROM research_dedupe_member m
                       JOIN research_dedupe_cluster c
                         ON c.tenant_id = m.tenant_id AND c.id = m.cluster_id
                      WHERE m.tenant_id = $1 AND c.protocol_version_id = $2
                        AND m.research_source_id = $3
                 )",
            )
            .bind(tenant.as_uuid())
            .bind(input.protocol_version_id)
            .bind(*source_id)
            .fetch_one(&mut *conn)
            .await?;
            if clustered {
                return Err(ResearchDedupeStoreError::SourceAlreadyClustered(*source_id));
            }
            seen_sources.push(*source_id);
        }
        let key_exists: Option<i32> = sqlx::query_scalar(
            "SELECT 1 FROM research_dedupe_cluster
              WHERE tenant_id = $1 AND protocol_version_id = $2 AND cluster_key = $3",
        )
        .bind(tenant.as_uuid())
        .bind(input.protocol_version_id)
        .bind(key)
        .fetch_optional(&mut *conn)
        .await?;
        if key_exists.is_some() {
            return Err(ResearchDedupeStoreError::Invalid(
                "cluster_key already exists in this protocol version",
            ));
        }
    }
    let mut views = Vec::with_capacity(input.clusters.len());
    for cluster in &input.clusters {
        let key = cluster.cluster_key.trim();
        let sql = format!(
            "INSERT INTO research_dedupe_cluster
                 (tenant_id, protocol_version_id, cluster_key, created_by)
             VALUES ($1, $2, $3, $4)
             RETURNING {CLUSTER_COLUMNS}"
        );
        let row: ResearchDedupeClusterRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .bind(input.protocol_version_id)
            .bind(key)
            .bind(input.created_by)
            .fetch_one(&mut *conn)
            .await?;
        for member in &cluster.members {
            sqlx::query(
                "INSERT INTO research_dedupe_member
                     (tenant_id, cluster_id, research_source_id, score, matched_on)
                 VALUES ($1, $2, $3, $4::float8::numeric, $5)",
            )
            .bind(tenant.as_uuid())
            .bind(row.id)
            .bind(member.source_id)
            .bind(member.score)
            .bind(member.matched_on.trim())
            .execute(&mut *conn)
            .await?;
        }
        views.push(cluster_view_tx(&mut *conn, tenant, row).await?);
    }
    Ok(views)
}

/// List the duplicate clusters of one protocol version with their members and current
/// resolutions.
pub async fn cluster_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
) -> Result<Vec<DedupeClusterView>, ResearchDedupeStoreError> {
    let clusters = cluster_rows_tx(&mut *conn, tenant, protocol_version_id).await?;
    let mut views = Vec::with_capacity(clusters.len());
    for cluster in clusters {
        views.push(cluster_view_tx(&mut *conn, tenant, cluster).await?);
    }
    Ok(views)
}

/// Read one cluster with its members and current resolution.
pub async fn cluster_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cluster_id: Uuid,
) -> Result<DedupeClusterView, ResearchDedupeStoreError> {
    let sql = format!(
        "SELECT {CLUSTER_COLUMNS} FROM research_dedupe_cluster
          WHERE tenant_id = $1 AND id = $2"
    );
    let cluster = sqlx::query_as::<_, ResearchDedupeClusterRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(cluster_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchDedupeStoreError::NotFound(
            "research dedupe cluster",
        ))?;
    cluster_view_tx(&mut *conn, tenant, cluster).await
}

/// Append one human resolution to a duplicate cluster: `merge` names a member survivor,
/// `split` and `no_match` name none. A correction supersedes the current resolution.
pub async fn resolution_resolve_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewDedupeResolution,
) -> Result<DedupeClusterView, ResearchDedupeStoreError> {
    if !RESOLUTIONS.contains(&input.resolution.as_str()) {
        return Err(ResearchDedupeStoreError::Invalid(
            "resolution is merge, split or no_match",
        ));
    }
    let rationale = input.rationale.trim();
    if rationale.is_empty() {
        return Err(ResearchDedupeStoreError::Invalid(
            "a resolution requires a rationale",
        ));
    }
    match (input.resolution.as_str(), input.survivor_source_id) {
        ("merge", Some(_)) => {}
        ("merge", None) => {
            return Err(ResearchDedupeStoreError::Invalid(
                "a merge names its survivor_source_id",
            ));
        }
        (_, Some(_)) => {
            return Err(ResearchDedupeStoreError::Invalid(
                "only a merge names a survivor_source_id",
            ));
        }
        (_, None) => {}
    }
    // The cluster row is append-only: the 0264 trigger refuses every rewrite and DELETE is
    // revoked, while UPDATE stays granted so this `FOR UPDATE` lock (PostgreSQL requires the
    // UPDATE privilege for row-locking reads) serialises concurrent resolutions and the freeze
    // check without allowing a write.
    // Lock the protocol version row first, then the cluster row: the same lock the completion
    // freeze and the decision path take, so a resolution cannot race a screening completion
    // (R20 adversarial audit fix).
    let cluster_read_sql = format!(
        "SELECT {CLUSTER_COLUMNS} FROM research_dedupe_cluster
          WHERE tenant_id = $1 AND id = $2"
    );
    let cluster_read =
        sqlx::query_as::<_, ResearchDedupeClusterRow>(sqlx::AssertSqlSafe(cluster_read_sql))
            .bind(tenant.as_uuid())
            .bind(input.cluster_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(ResearchDedupeStoreError::NotFound(
                "research dedupe cluster",
            ))?;
    crate::research_screening::lock_protocol_version_tx(
        &mut *conn,
        tenant,
        cluster_read.protocol_version_id,
    )
    .await?;
    let cluster_sql = format!(
        "SELECT {CLUSTER_COLUMNS} FROM research_dedupe_cluster
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let cluster = sqlx::query_as::<_, ResearchDedupeClusterRow>(sqlx::AssertSqlSafe(cluster_sql))
        .bind(tenant.as_uuid())
        .bind(input.cluster_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchDedupeStoreError::NotFound(
            "research dedupe cluster",
        ))?;
    if screening_frozen_tx(&mut *conn, tenant, cluster.protocol_version_id).await? {
        return Err(ResearchDedupeStoreError::ScreeningFrozen);
    }
    if let Some(survivor) = input.survivor_source_id {
        let is_member: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                 SELECT 1 FROM research_dedupe_member
                  WHERE tenant_id = $1 AND cluster_id = $2 AND research_source_id = $3
             )",
        )
        .bind(tenant.as_uuid())
        .bind(cluster.id)
        .bind(survivor)
        .fetch_one(&mut *conn)
        .await?;
        if !is_member {
            return Err(ResearchDedupeStoreError::Invalid(
                "survivor_source_id must be a member of the cluster",
            ));
        }
    }
    let current_sql = format!(
        "SELECT {RESOLUTION_COLUMNS} FROM research_dedupe_resolution r
          WHERE r.tenant_id = $1 AND r.cluster_id = $2
            AND NOT EXISTS (
                SELECT 1 FROM research_dedupe_resolution s
                 WHERE s.tenant_id = r.tenant_id AND s.supersedes_resolution_id = r.id
            )
          ORDER BY r.created_at DESC, r.id DESC
          LIMIT 1"
    );
    let current =
        sqlx::query_as::<_, ResearchDedupeResolutionRow>(sqlx::AssertSqlSafe(current_sql))
            .bind(tenant.as_uuid())
            .bind(cluster.id)
            .fetch_optional(&mut *conn)
            .await?;
    let supersedes = current.map(|row| row.id);
    let sql = format!(
        "INSERT INTO research_dedupe_resolution
             (tenant_id, cluster_id, resolution, survivor_source_id, rationale, decided_by,
              supersedes_resolution_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {RESOLUTION_COLUMNS}"
    );
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(cluster.id)
        .bind(&input.resolution)
        .bind(input.survivor_source_id)
        .bind(rationale)
        .bind(input.decided_by)
        .bind(supersedes)
        .fetch_one(&mut *conn)
        .await?;
    cluster_view_tx(&mut *conn, tenant, cluster).await
}
