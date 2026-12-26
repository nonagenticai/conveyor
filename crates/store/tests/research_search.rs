//! R13-B of the research capability (conveyor#3423): the search execution record.
//!
//! `cargo test -p conveyor-store --test integration research_search`.
//!
//! @verify=R13.2 an executed search run records its per-query summaries, hit and source counts
//! and input hash over a strategy, reads back and lists newest first; validation refuses a
//! bad hash or negative counts; the row is tenant-RLS-scoped and append-only.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use conveyor_store::begin_scoped;
use conveyor_store::research_search::{
    NewSearchRun, ResearchSearchStoreError, search_run_create_tx, search_run_get_tx,
    search_run_list_tx,
};
use serde_json::json;
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

/// One recorded search strategy over a protocol version anchored to the seeded project.
async fn seed_strategy(db: &support::TestDb, tenant: Uuid, project: Uuid) -> Uuid {
    let protocol_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol (tenant_id, key, title, project_id)
         VALUES ($1, 'r132-protocol', 'Research protocol', $2)
         RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol");
    let definition = json!({"question": "Does the intervention work?", "outcomes": ["primary"]});
    let hash = content_hash(&definition);
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol_version
             (tenant_id, protocol_id, version_no, definition, content_hash, status)
         VALUES ($1, $2, 1, $3, $4, 'draft')
         RETURNING id",
    )
    .bind(tenant)
    .bind(protocol_id)
    .bind(&definition)
    .bind(&hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol version");
    sqlx::query_scalar(
        "INSERT INTO research_search_strategy
             (tenant_id, project_id, protocol_version_id, name, databases, queries)
         VALUES ($1, $2, $3, 'Primary search', '[\"pubmed\"]'::jsonb,
                 '[{\"query\": \"intervention AND outcome\"}]'::jsonb)
         RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .bind(version_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed strategy")
}

fn new_run(project: Uuid, version_id: Uuid, strategy_id: Uuid, user: Uuid) -> NewSearchRun {
    NewSearchRun {
        project_id: project,
        protocol_version_id: version_id,
        strategy_id,
        results: json!([
            {"query": "intervention AND outcome", "hit_count": 2, "total": 2,
             "sources_queried": ["openalex"], "sources_failed": [],
             "candidates": [], "source_ids": []}
        ]),
        hit_count: 2,
        source_count: 1,
        input_hash: "a".repeat(64),
        created_by: Some(user),
    }
}

/// R13.2 — a run records, reads back and lists newest first; validation refuses bad input.
#[tokio::test]
async fn search_runs_record_read_back_and_list() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-search-r132").await;
    let tenant = tenant_of(&seeded);
    let strategy_id = seed_strategy(&db, seeded.tenant, seeded.project).await;
    let version_id: Uuid = sqlx::query_scalar(
        "SELECT protocol_version_id FROM research_search_strategy
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(strategy_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("strategy version");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let run = search_run_create_tx(
        &mut tx,
        tenant,
        &new_run(seeded.project, version_id, strategy_id, seeded.user),
    )
    .await
    .expect("create run");
    assert_eq!(run.status, "completed");
    assert_eq!(run.hit_count, 2);
    assert_eq!(run.source_count, 1);
    assert!(!run.results.as_array().expect("results array").is_empty());
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope read");
    let read = search_run_get_tx(&mut tx, tenant, run.id)
        .await
        .expect("read run");
    assert_eq!(read.id, run.id);
    assert_eq!(read.input_hash, "a".repeat(64));
    let listed = search_run_list_tx(&mut tx, tenant, Some(strategy_id), 50)
        .await
        .expect("list runs");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, run.id);

    // Validation: a bad hash and a negative count are typed refusals.
    let mut bad = new_run(seeded.project, version_id, strategy_id, seeded.user);
    bad.input_hash = "not-a-hash".to_owned();
    assert!(
        matches!(
            search_run_create_tx(&mut tx, tenant, &bad).await,
            Err(ResearchSearchStoreError::Invalid(_))
        ),
        "a bad input hash is invalid"
    );
    let mut negative = new_run(seeded.project, version_id, strategy_id, seeded.user);
    negative.hit_count = -1;
    assert!(matches!(
        search_run_create_tx(&mut tx, tenant, &negative).await,
        Err(ResearchSearchStoreError::Invalid(_))
    ));
    tx.rollback().await.expect("rollback");
}

/// R13.2 — search runs are tenant-RLS-scoped and append-only.
#[tokio::test]
async fn search_runs_are_rls_scoped_and_append_only() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-search-rls").await;
    let tenant = tenant_of(&seeded);
    let other_seeded = support::seed_tenant(&db.super_pool, "research-search-other").await;
    let other_tenant = tenant_of(&other_seeded);
    let strategy_id = seed_strategy(&db, seeded.tenant, seeded.project).await;
    let version_id: Uuid = sqlx::query_scalar(
        "SELECT protocol_version_id FROM research_search_strategy
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(strategy_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("strategy version");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let run = search_run_create_tx(
        &mut tx,
        tenant,
        &new_run(seeded.project, version_id, strategy_id, seeded.user),
    )
    .await
    .expect("create run");
    tx.commit().await.expect("commit");

    // Another tenant lists zero runs and cannot read ours by id.
    let mut other = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("other scope");
    assert!(
        search_run_list_tx(&mut other, other_tenant, None, 50)
            .await
            .expect("list other")
            .is_empty()
    );
    assert!(matches!(
        search_run_get_tx(&mut other, other_tenant, run.id).await,
        Err(ResearchSearchStoreError::NotFound(_))
    ));
    other.rollback().await.expect("rollback other");

    // Append-only: UPDATE and DELETE are refused in their own transactions.
    let mut probe = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope update");
    let updated = sqlx::query("UPDATE research_search_run SET hit_count = 99 WHERE tenant_id = $1")
        .bind(seeded.tenant)
        .execute(&mut *probe)
        .await;
    assert!(updated.is_err(), "a run cannot be rewritten: {updated:?}");
    probe.rollback().await.expect("rollback update");

    let mut probe = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope delete");
    let deleted = sqlx::query("DELETE FROM research_search_run WHERE tenant_id = $1")
        .bind(seeded.tenant)
        .execute(&mut *probe)
        .await;
    assert!(deleted.is_err(), "a run cannot be deleted: {deleted:?}");
    probe.rollback().await.expect("rollback delete");

    let hits: i32 = sqlx::query_scalar("SELECT hit_count FROM research_search_run WHERE id = $1")
        .bind(run.id)
        .fetch_one(&db.super_pool)
        .await
        .expect("row intact");
    assert_eq!(hits, 2);
}
