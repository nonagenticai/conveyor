#![forbid(unsafe_code)]
//! The knowledge-retrieval leaf ledger (WP-S1, gap `fetched_not_persisted_leaf_ids`).
//!
//! `knowledge.query` resolves each contributing pack's `leaf_ids` from strata and sends them
//! to `POST /api/query`; this module persists them beside the one `knowledge_retrieval` row
//! in the same transaction (0251). One `knowledge_retrieval_leaf` row is written per
//! (retrieval, pack_key, pack_version, leaf_id) so the lineage read model can expose
//! `knowledge_retrieval -> knowledge_leaf -> strata_pack` evidence edges.
//!
//! Declared from `crates/store/src/lineage.rs` with `#[path = "knowledge.rs"]` because
//! `crates/store/src/lib.rs` is outside this work package's edit allowlist; the ledger lives
//! in its own module rather than inside the read model, which writes nothing (AP-28).

use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

/// The leaf ids one contributing pack contributed to a retrieval.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RetrievedLeaves {
    /// The strata pack key (`capability_knowledge.pack_key`).
    pub pack_key: String,
    /// The pinned pack version.
    pub pack_version: i32,
    /// The leaf ids fetched from strata for that pack and sent to the query.
    pub leaf_ids: Vec<Uuid>,
}

/// Write the one `knowledge_retrieval` row and one `knowledge_retrieval_leaf` row per fetched
/// leaf, inside the caller's tenant-scoped transaction.
///
/// The retrieval row is inserted with `RETURNING id` so the leaf rows can point at it
/// without a second lookup; a failed leaf insert rolls the whole retrieval back with the
/// caller's transaction. Duplicate `(pack_key, pack_version, leaf_id)` entries in one call
/// are ignored by the slot key rather than failing the retrieval.
#[allow(clippy::too_many_arguments)]
pub async fn record_knowledge_retrieval_with_leaves_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
    packs: i64,
    hits: i64,
    degraded: bool,
    run_id: Option<Uuid>,
    leaves: &[RetrievedLeaves],
) -> Result<Uuid, sqlx::Error> {
    let retrieval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO knowledge_retrieval (tenant_id, capability_id, packs, hits, degraded, run_id)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(capability_id)
    .bind(packs)
    .bind(hits)
    .bind(degraded)
    .bind(run_id)
    .fetch_one(&mut *conn)
    .await?;

    for pack in leaves {
        if pack.leaf_ids.is_empty() {
            continue;
        }
        sqlx::query(
            "INSERT INTO knowledge_retrieval_leaf
                 (tenant_id, retrieval_id, pack_key, pack_version, leaf_id)
             SELECT $1, $2, $3, $4, leaf
               FROM unnest($5::uuid[]) AS leaf
             ON CONFLICT ON CONSTRAINT knowledge_retrieval_leaf_slot_key DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(retrieval_id)
        .bind(&pack.pack_key)
        .bind(pack.pack_version)
        .bind(&pack.leaf_ids)
        .execute(&mut *conn)
        .await?;
    }

    Ok(retrieval_id)
}
