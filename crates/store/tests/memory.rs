//! S15 steps 8–10: work-package memory store.
//!
//! The properties, each a way this could go wrong silently:
//!
//! 1. **Tenant isolation is two-sided** — tenant B sees zero of A's rows, and a write that names
//!    A's card from B's scope is a typed parent miss, not an FK-accepted cross-tenant row.
//! 2. **The project is derived** — a caller cannot name a project; it comes from the card's board.
//! 3. **A supersede is same-card only** — the table has no unique pair for this, so the store
//!    checks it.
//! 4. **A digest covers a row exactly once** — after `write_digest_tx` the un-consolidated set is
//!    empty, and the digest row is itself stamped so it is never consolidated.
//!
//! `rbuild -- test -p conveyor-store --test memory -- --nocapture`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_domain::memory::{MemoryKind, MemorySource, digest};
use conveyor_domain::prompt::MemorySelector;
use conveyor_store::begin_scoped;
use conveyor_store::memory::{
    MemoryStoreError, NewMemory, context_for_card_tx, hot_for_card_tx, insert_memory_tx,
    select_for_prompt_tx, unconsolidated_for_card_tx, write_digest_tx,
};
use serde_json::json;
use uuid::Uuid;

fn tenant(seed: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seed.tenant).expect("non-nil")
}

async fn remember(
    db: &support::TestDb,
    seed: &support::Seeded,
    card: Uuid,
    body: &str,
    supersedes: Option<Uuid>,
) -> Uuid {
    let mut tx = begin_scoped(&db.runtime, tenant(seed))
        .await
        .expect("scope");
    let record = insert_memory_tx(
        &mut tx,
        tenant(seed),
        &NewMemory {
            card_id: card,
            run_id: None,
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body,
            supersedes_id: supersedes,
            supersedes_reason: None,
            meta: json!({}),
        },
    )
    .await
    .expect("insert memory");
    tx.commit().await.expect("commit");
    record.id
}

async fn second_card(db: &support::TestDb, seed: &support::Seeded) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
         VALUES ($1, $2, $3, $4, 'second', 2048) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.board)
    .bind(seed.list)
    .bind(seed.card_type)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed second card")
}

/// P2.1: the structured metadata a caller writes is the metadata a reader gets back — both on the
/// insert's own return and on a later hot-row read, with no reconstruction in between.
#[tokio::test]
async fn a_memory_round_trips_its_structured_metadata() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "s15-mem-meta").await;
    let meta = json!({
        "run": "r-1",
        "strata": { "pack": "capability@3", "layer": "l1" },
        "tags": ["provenance", "strata"],
    });

    let mut tx = begin_scoped(&db.runtime, tenant(&a)).await.expect("scope");
    let inserted = insert_memory_tx(
        &mut tx,
        tenant(&a),
        &NewMemory {
            card_id: a.card,
            run_id: None,
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "written with provenance",
            supersedes_id: None,
            supersedes_reason: None,
            meta: meta.clone(),
        },
    )
    .await
    .expect("insert memory");
    tx.commit().await.expect("commit");
    assert_eq!(
        inserted.meta, meta,
        "the insert returns the metadata it wrote"
    );

    let mut tx = begin_scoped(&db.runtime, tenant(&a)).await.expect("scope");
    let hot = hot_for_card_tx(&mut tx, tenant(&a), a.card, 50)
        .await
        .expect("hot rows");
    tx.commit().await.expect("commit");
    assert_eq!(hot.len(), 1);
    assert_eq!(
        hot[0].meta, meta,
        "the read returns the structured metadata"
    );
}

#[tokio::test]
async fn memory_is_tenant_scoped_and_newest_first() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "s15-mem-a").await;
    let first = remember(&db, &a, a.card, "first", None).await;
    let second = remember(&db, &a, a.card, "second", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&a)).await.expect("scope");
    let hot = hot_for_card_tx(&mut tx, tenant(&a), a.card, 50)
        .await
        .expect("hot rows");
    tx.commit().await.expect("commit");
    assert_eq!(hot.len(), 2);
    assert_eq!(hot[0].id, second);
    assert_eq!(hot[1].id, first);
    assert_eq!(
        hot[0].project_id, a.project,
        "the project is derived from the card"
    );

    // Tenant B cannot see A's card or rows.
    let b = support::seed_tenant(&db.super_pool, "s15-mem-b").await;
    let mut tx = begin_scoped(&db.runtime, tenant(&b)).await.expect("scope");
    let seen = hot_for_card_tx(&mut tx, tenant(&b), a.card, 50)
        .await
        .expect("scoped read");
    assert!(seen.is_empty(), "tenant B sees tenant A's memory");
    tx.rollback().await.expect("rollback");

    // A write from B's scope that names A's card is refused before the FK.
    let mut tx = begin_scoped(&db.runtime, tenant(&b)).await.expect("scope");
    let refused = insert_memory_tx(
        &mut tx,
        tenant(&b),
        &NewMemory {
            card_id: a.card,
            run_id: None,
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "forged",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({}),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(MemoryStoreError::Parent(_))),
        "a cross-tenant card must be a parent miss: {refused:?}"
    );
    tx.rollback().await.expect("rollback");
}

/// Insert one row of any kind; the prompt selection reads facts, decisions and the digest.
async fn remember_as(
    db: &support::TestDb,
    seed: &support::Seeded,
    card: Uuid,
    kind: MemoryKind,
    body: &str,
) -> Uuid {
    let mut tx = begin_scoped(&db.runtime, tenant(seed))
        .await
        .expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, meta)
         VALUES ($1, $2, $3, $4, 'human', $5, '{}') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .bind(card)
    .bind(kind.as_str())
    .bind(body)
    .fetch_one(&mut *tx)
    .await
    .expect("insert memory row");
    tx.commit().await.expect("commit");
    id
}

#[tokio::test]
async fn the_prompt_selection_is_hot_first_bounded_and_digest_aware() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "s21-prompt-memory").await;
    let first = remember_as(&db, &seed, seed.card, MemoryKind::Fact, "first fact").await;
    let second = remember_as(&db, &seed, seed.card, MemoryKind::Decision, "a decision").await;
    let third = remember_as(&db, &seed, seed.card, MemoryKind::Fact, "third fact").await;
    let digest = remember_as(&db, &seed, seed.card, MemoryKind::Digest, "the digest").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    // Two hot rows, then the digest because the limit leaves room.
    let selected = select_for_prompt_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            kinds: Vec::new(),
            limit: 4,
            include_digest: true,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("selection");
    let ids: Vec<Uuid> = selected.iter().map(|line| line.id).collect();
    assert_eq!(
        ids,
        vec![first, second, third, digest],
        "hot rows oldest-first, then one digest: {ids:?}"
    );

    // The kinds filter excludes the decision; the digest still follows when there is room.
    let selected = select_for_prompt_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            kinds: vec![MemoryKind::Fact],
            limit: 4,
            include_digest: true,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("selection");
    let ids: Vec<Uuid> = selected.iter().map(|line| line.id).collect();
    assert_eq!(ids, vec![first, third, digest], "{ids:?}");

    // Hot never yields its slot to the digest.
    let selected = select_for_prompt_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            kinds: Vec::new(),
            limit: 2,
            include_digest: true,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("selection");
    let ids: Vec<Uuid> = selected.iter().map(|line| line.id).collect();
    assert_eq!(
        ids,
        vec![second, third],
        "the digest does not displace hot: {ids:?}"
    );

    // A consolidated hot row is no longer hot.
    sqlx::query("UPDATE work_package_memory SET consolidated_at = now() WHERE id = $1")
        .bind(second)
        .execute(&mut *tx)
        .await
        .expect("consolidate");
    let selected = select_for_prompt_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            kinds: Vec::new(),
            limit: 2,
            include_digest: false,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("selection");
    let ids: Vec<Uuid> = selected.iter().map(|line| line.id).collect();
    assert_eq!(ids, vec![first, third], "{ids:?}");
    tx.rollback().await.expect("rollback");
}

#[tokio::test]
async fn a_supersede_must_be_on_the_same_card() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "s15-mem-super").await;
    let other_card = second_card(&db, &seed).await;
    let other_row = remember(&db, &seed, other_card, "other card", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let refused = insert_memory_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: seed.card,
            run_id: None,
            capability_id: None,
            kind: MemoryKind::Decision,
            source: MemorySource::Human,
            body: "supersedes the wrong card",
            supersedes_id: Some(other_row),
            supersedes_reason: None,
            meta: json!({}),
        },
    )
    .await;
    assert!(matches!(
        refused,
        Err(MemoryStoreError::SupersedesOtherCard)
    ));
    tx.rollback().await.expect("rollback");
}

#[tokio::test]
async fn a_digest_covers_the_unconsolidated_rows_once() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "s15-mem-digest").await;
    remember(&db, &seed, seed.card, "found the cause", None).await;
    remember(&db, &seed, seed.card, "tried a fix", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = unconsolidated_for_card_tx(&mut tx, tenant(&seed), seed.card)
        .await
        .expect("unconsolidated");
    assert_eq!(rows.len(), 2);
    let digest = digest(seed.card, &rows).expect("digest");
    let context = context_for_card_tx(&mut tx, tenant(&seed), seed.card)
        .await
        .expect("context");
    assert_eq!(context.project_id, seed.project);

    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &digest)
        .await
        .expect("write digest");
    let after = unconsolidated_for_card_tx(&mut tx, tenant(&seed), seed.card)
        .await
        .expect("unconsolidated after");
    assert!(
        after.is_empty(),
        "a covered row must not be consolidated again"
    );

    let hot = hot_for_card_tx(&mut tx, tenant(&seed), seed.card, 50)
        .await
        .expect("hot rows");
    // The prompt selector still appends the derived digest when room remains; it is not a hot row.
    let selected = select_for_prompt_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("selection");
    tx.commit().await.expect("commit");

    // Two hot rows; the digest is derived and never served as hot (S21 step 7, rework v1-p76-2).
    assert_eq!(hot.len(), 2);
    assert!(
        hot.iter().all(|row| row.kind != MemoryKind::Digest),
        "no digest in hot: {hot:?}"
    );
    assert!(hot.iter().all(|row| row.consolidated_at.is_some()));
    let last = selected
        .last()
        .expect("the digest is the last selected line");
    assert_eq!(last.id, digest_id);
    assert_eq!(last.kind, MemoryKind::Digest);
    assert_eq!(last.source, MemorySource::System);
    assert!(
        last.body
            .starts_with(&format!("work-package: {}", seed.card))
    );
}

/// v1-s15-1 property (d), the half no shipped test carried: the write shares its caller's
/// transaction. Inside one transaction the row is visible to the hot recall, and a rollback
/// removes it with the run — that is what "a run records its memory in the run's transaction"
/// means at this seam. Nothing here opens a second connection.
#[tokio::test]
async fn a_memory_write_shares_the_run_transaction() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "s15-mem-tx").await;
    // `uq_run_live` allows one live run per card, and the fixture already seeds one: use it
    // rather than inventing a second, so the memory row names the run the card actually has.
    let run: Uuid = sqlx::query_scalar(
        "SELECT id FROM run WHERE tenant_id = $1 AND card_id = $2 AND status = 'queued'",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .fetch_one(&db.super_pool)
    .await
    .expect("the fixture's live run");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    insert_memory_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: seed.card,
            run_id: Some(run),
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "the run wrote this inside its transaction",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({"run": run}),
        },
    )
    .await
    .expect("insert memory in the run's transaction");
    let hot = hot_for_card_tx(&mut tx, tenant(&seed), seed.card, 10)
        .await
        .expect("hot rows");
    assert_eq!(
        hot.len(),
        1,
        "the run's memory is visible inside the transaction"
    );
    assert_eq!(hot[0].run_id, Some(run));
    tx.rollback().await.expect("rollback");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let hot = hot_for_card_tx(&mut tx, tenant(&seed), seed.card, 10)
        .await
        .expect("hot rows");
    tx.commit().await.expect("commit");
    assert!(
        hot.is_empty(),
        "the rollback removed the memory with its run"
    );
    let runs: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1")
        .bind(seed.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count runs");
    assert_eq!(
        runs, 1,
        "the run row itself was seeded outside the transaction"
    );
}
