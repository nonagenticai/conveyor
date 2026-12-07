//! The discovery graph store: one database this service owns, three tables, FORCE RLS.
//!
//! Edges and works are kept forever; snowball job rows expire. Every query runs in a transaction
//! that first sets `app.tenant_id` with `set_config(..., true)` — the transaction-local form, which
//! is what survives PgBouncer's transaction pooling. The policies read it through
//! `discovery_current_tenant()`, so a query with no tenant set reads nothing rather than everything.
//!
//! Nothing here scores anything: conveyor owns the rubric, computed from these rows.

use std::collections::BTreeMap;

use sqlx::migrate::Migrator;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::discovery::models::Work;

/// The graph migrations, compiled into the binary. They live in their own directory: the media
/// service owns `./migrations`, and one service = one database = one role.
pub const MIGRATOR: Migrator = sqlx::migrate!("./discovery-migrations");

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("the graph database is unavailable: {0}")]
    Database(#[from] sqlx::Error),
    #[error("the graph migrations failed: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
}

/// Which way a traversal walks the edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Backward,
    Forward,
    Both,
}

impl Direction {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "backward" => Some(Self::Backward),
            "forward" => Some(Self::Forward),
            "both" => Some(Self::Both),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Backward => "backward",
            Self::Forward => "forward",
            Self::Both => "both",
        }
    }
}

/// One stored citation edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub citing: String,
    pub cited: String,
    pub source: String,
}

/// One node reached by a traversal, with its depth from the seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reached {
    pub id: String,
    pub depth: i32,
}

/// The caps the contract states.
pub const MAX_DEPTH: usize = 3;
pub const MAX_WORKS: usize = 500;
/// Snowball job rows expire thirty days after they start.
pub const JOB_TTL_DAYS: i32 = 30;

pub struct Store {
    pool: PgPool,
}

impl Store {
    /// A pool over an already-migrated database. The service role in a deployment has no CREATE
    /// on `public`; only the owner migrates. Idempotent, so callers that do own the schema may
    /// simply use [`Store::connect_and_migrate`].
    pub async fn connect(database_url: &str, max_connections: u32) -> Result<Self, StoreError> {
        let pool = PgPoolOptions::new()
            .max_connections(max_connections.max(1))
            .connect(database_url)
            .await?;
        Ok(Self { pool })
    }

    /// Connect and apply the embedded migrations. Idempotent on an already-migrated database.
    pub async fn connect_and_migrate(
        database_url: &str,
        max_connections: u32,
    ) -> Result<Self, StoreError> {
        let store = Self::connect(database_url, max_connections).await?;
        MIGRATOR.run(&store.pool).await?;
        Ok(store)
    }

    /// A transaction with the tenant set for this transaction only.
    async fn tenant_tx(&self, tenant: Uuid) -> Result<Transaction<'static, Postgres>, StoreError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SELECT set_config('app.tenant_id', $1, true)")
            .bind(tenant.to_string())
            .execute(&mut *tx)
            .await?;
        Ok(tx)
    }

    /// Remember one work. `last_seen` moves; `first_seen` never does.
    pub async fn remember_work(&self, tenant: Uuid, work: &Work) -> Result<(), StoreError> {
        let mut tx = self.tenant_tx(tenant).await?;
        upsert_work(&mut tx, tenant, work).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Remember the edges from `citing` to each of `cited`, and the cited works themselves.
    pub async fn remember_edges(
        &self,
        tenant: Uuid,
        citing: &str,
        cited: &[Work],
        source: &str,
    ) -> Result<usize, StoreError> {
        if cited.is_empty() {
            return Ok(0);
        }
        let mut tx = self.tenant_tx(tenant).await?;
        for work in cited {
            upsert_work(&mut tx, tenant, work).await?;
            sqlx::query(
                "INSERT INTO discovery_edge (tenant_id, citing, cited, source)
                 VALUES ($1, $2, $3, $4)
                 ON CONFLICT (tenant_id, citing, cited, source)
                 DO UPDATE SET observed_at = now()",
            )
            .bind(tenant)
            .bind(citing)
            .bind(&work.id)
            .bind(source)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(cited.len())
    }

    /// The edges a node has in the asked direction.
    pub async fn edges_from(
        &self,
        tenant: Uuid,
        node: &str,
        direction: Direction,
    ) -> Result<Vec<Edge>, StoreError> {
        let mut tx = self.tenant_tx(tenant).await?;
        let rows = sqlx::query_as::<_, (String, String, String)>(
            "SELECT citing, cited, source FROM discovery_edge
              WHERE ($2 = 'backward' AND citing = $1)
                 OR ($2 = 'forward'  AND cited  = $1)
                 OR ($2 = 'both'     AND (citing = $1 OR cited = $1))",
        )
        .bind(node)
        .bind(direction.as_str())
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(rows
            .into_iter()
            .map(|(citing, cited, source)| Edge {
                citing,
                cited,
                source,
            })
            .collect())
    }

    /// The stored work, if any.
    pub async fn work(&self, tenant: Uuid, id: &str) -> Result<Option<Work>, StoreError> {
        let mut tx = self.tenant_tx(tenant).await?;
        let payload: Option<serde_json::Value> =
            sqlx::query_scalar("SELECT payload FROM discovery_work WHERE id_norm = $1")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;
        tx.commit().await?;
        Ok(payload.and_then(|payload| serde_json::from_value(payload).ok()))
    }

    /// A recursive CTE over the stored edges: every node reachable within `depth`, with its
    /// shortest depth, capped at `limit` nodes. This is the reuse path — no upstream call.
    pub async fn reachable(
        &self,
        tenant: Uuid,
        seed: &str,
        direction: Direction,
        depth: usize,
        limit: usize,
    ) -> Result<Vec<Reached>, StoreError> {
        let mut tx = self.tenant_tx(tenant).await?;
        let rows = sqlx::query_as::<_, (String, i32)>(
            "WITH RECURSIVE reach(node, depth) AS (
                 SELECT $1::text, 0
                 UNION ALL
                 SELECT CASE WHEN e.citing = r.node THEN e.cited ELSE e.citing END,
                        r.depth + 1
                   FROM discovery_edge e
                   JOIN reach r
                     ON ($3 = 'backward' AND e.citing = r.node)
                     OR ($3 = 'forward'  AND e.cited  = r.node)
                     OR ($3 = 'both' AND (e.citing = r.node OR e.cited = r.node))
                  WHERE r.depth < $2
             )
             SELECT node, MIN(depth)::int AS depth
               FROM reach
              GROUP BY node
              ORDER BY depth, node
              LIMIT $4",
        )
        .bind(seed)
        .bind(depth as i32)
        .bind(direction.as_str())
        .bind(limit as i64)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(rows
            .into_iter()
            .map(|(id, depth)| Reached { id, depth })
            .collect())
    }

    /// Open a snowball job row. The caller owns its status transition.
    pub async fn job_start(
        &self,
        tenant: Uuid,
        request: &serde_json::Value,
    ) -> Result<Uuid, StoreError> {
        let id = Uuid::now_v7();
        let mut tx = self.tenant_tx(tenant).await?;
        sqlx::query(
            "INSERT INTO discovery_snowball_job (tenant_id, id, request, status, expires_at)
             VALUES ($1, $2, $3, 'running', now() + make_interval(days => $4))",
        )
        .bind(tenant)
        .bind(id)
        .bind(request)
        .bind(JOB_TTL_DAYS)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Close a snowball job row.
    pub async fn job_finish(&self, tenant: Uuid, id: Uuid, status: &str) -> Result<(), StoreError> {
        let mut tx = self.tenant_tx(tenant).await?;
        sqlx::query("UPDATE discovery_snowball_job SET status = $2 WHERE id = $1")
            .bind(id)
            .bind(status)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }
}

/// Upsert one work inside the caller's transaction.
async fn upsert_work(
    tx: &mut Transaction<'static, Postgres>,
    tenant: Uuid,
    work: &Work,
) -> Result<(), StoreError> {
    let payload = serde_json::to_value(work).unwrap_or(serde_json::Value::Null);
    sqlx::query(
        "INSERT INTO discovery_work
             (tenant_id, id_norm, doi, arxiv_id, pmid, s2_id, openalex_id, title, year, payload)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         ON CONFLICT (tenant_id, id_norm) DO UPDATE
            SET doi = COALESCE(discovery_work.doi, EXCLUDED.doi),
                arxiv_id = COALESCE(discovery_work.arxiv_id, EXCLUDED.arxiv_id),
                pmid = COALESCE(discovery_work.pmid, EXCLUDED.pmid),
                s2_id = COALESCE(discovery_work.s2_id, EXCLUDED.s2_id),
                openalex_id = COALESCE(discovery_work.openalex_id, EXCLUDED.openalex_id),
                title = CASE WHEN discovery_work.title = '' THEN EXCLUDED.title
                             ELSE discovery_work.title END,
                year = COALESCE(discovery_work.year, EXCLUDED.year),
                payload = EXCLUDED.payload,
                last_seen = now()",
    )
    .bind(tenant)
    .bind(&work.id)
    .bind(&work.external_ids.doi)
    .bind(&work.external_ids.arxiv)
    .bind(&work.external_ids.pmid)
    .bind(&work.external_ids.s2)
    .bind(&work.external_ids.openalex)
    .bind(&work.title)
    .bind(work.year)
    .bind(sqlx::types::Json(&payload))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// The source ids as a map, for callers that need the extra spellings.
pub fn source_ids(work: &Work) -> &BTreeMap<String, String> {
    &work.external_ids.source_ids
}
