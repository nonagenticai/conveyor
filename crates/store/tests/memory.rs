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

use chrono::{Duration, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::memory::{
    MAX_BODY_CHARS, MAX_DIGEST_BYTES, MemoryKind, MemorySource, TRUNCATION_MARKER, digest,
    digest_source_id, rows_content_hash,
};
use conveyor_domain::prompt::MemorySelector;
use conveyor_store::begin_scoped;
use conveyor_store::memory::{
    MemoryStoreError, NewMemory, active_for_consolidation_tx, context_for_card_tx, hot_for_card_tx,
    ingested_digest_source_run, insert_memory_tx, insert_memory_with_outcome_tx,
    latest_digest_content_hash_tx, latest_digest_id_tx, latest_digest_meta_tx,
    retire_active_digest_tx, select_for_prompt_tx, select_for_prompt_with_manifest_tx,
    set_tenant_memory_store_tx, tenant_memory_store_tx, write_digest_tx,
    write_digest_with_provenance_tx,
};
use conveyor_store::memory_records::{
    MemoryRecordError, MemoryRecordFilter, exclude_record_tx, expire_record_tx,
    get_record_as_of_tx, get_record_tx, list_records_tx, successors_of_tx,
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
            client_key: None,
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

/// Pin a row's `created_at` so ordering assertions do not depend on two separate transactions
/// receiving distinct wall-clock timestamps.
async fn set_created_at(
    db: &support::TestDb,
    seed: &support::Seeded,
    id: Uuid,
    when: chrono::DateTime<Utc>,
) {
    sqlx::query("UPDATE work_package_memory SET created_at = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(seed.tenant)
        .bind(id)
        .bind(when)
        .execute(&db.super_pool)
        .await
        .expect("set created_at");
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
            client_key: None,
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
    let base = Utc::now();
    set_created_at(&db, &a, first, base - Duration::minutes(2)).await;
    set_created_at(&db, &a, second, base - Duration::minutes(1)).await;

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
            client_key: None,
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
    let base = Utc::now();
    set_created_at(&db, &seed, first, base - Duration::minutes(3)).await;
    set_created_at(&db, &seed, second, base - Duration::minutes(2)).await;
    set_created_at(&db, &seed, third, base - Duration::minutes(1)).await;

    // A digest is injectable only when its meta content_hash matches the live active rows.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let active = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let active_hash = rows_content_hash(&active);
    let digest: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, meta)
         VALUES ($1, $2, $3, 'digest', 'system', 'the digest', $4) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .bind(seed.card)
    .bind(json!({"content_hash": active_hash}))
    .fetch_one(&mut *tx)
    .await
    .expect("insert matching digest row");
    tx.commit().await.expect("commit");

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

    // A consolidated row is no longer hot while the valid digest is enabled; with the digest
    // disabled it remains selectable active memory, so the newest two active rows are selected.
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
    assert_eq!(ids, vec![second, third], "{ids:?}");

    // The legacy digest has only `content_hash` (no readable `row_ids`), so the fallback
    // suppresses the consolidated row when there is room for the digest.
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
    .expect("selection with the legacy digest");
    let ids: Vec<Uuid> = selected.iter().map(|line| line.id).collect();
    assert_eq!(
        ids,
        vec![first, third, digest],
        "the consolidated row is suppressed via the legacy fallback: {ids:?}"
    );
    tx.rollback().await.expect("rollback");
}

/// A kind-filtered prompt selection explains the kind-mismatched row as an excluded
/// `kind_filter` manifest entry rather than silently dropping it.
#[tokio::test]
async fn prompt_selection_manifest_reports_a_kind_filter_exclusion() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-kind-filter-manifest").await;
    let fact = remember_as(&db, &seed, seed.card, MemoryKind::Fact, "a fact").await;
    let decision = remember_as(&db, &seed, seed.card, MemoryKind::Decision, "a decision").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            kinds: vec![MemoryKind::Fact],
            limit: 8,
            include_digest: false,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("prompt selection");
    tx.rollback().await.expect("rollback");

    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![fact]
    );
    let entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(decision))
        .expect("the filtered row has a manifest entry");
    assert_eq!(entry["decision"], "excluded");
    assert_eq!(entry["code"], "kind_filter");
}

/// A digest whose `meta.row_ids` is malformed (not readable as UUIDs) falls back to suppressing
/// every consolidated row: the stamped row stays out of the prompt, and the remaining active
/// rows are selected alongside the digest.
#[tokio::test]
async fn legacy_digest_with_malformed_row_ids_suppresses_only_consolidated_rows() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-digest-malformed-row-ids").await;
    let stamped = remember_as(
        &db,
        &seed,
        seed.card,
        MemoryKind::Fact,
        "stamped legacy fact",
    )
    .await;
    let other_one = remember_as(
        &db,
        &seed,
        seed.card,
        MemoryKind::Fact,
        "other active fact one",
    )
    .await;
    let other_two = remember_as(
        &db,
        &seed,
        seed.card,
        MemoryKind::Fact,
        "other active fact two",
    )
    .await;
    let base = Utc::now();
    set_created_at(&db, &seed, stamped, base - Duration::minutes(3)).await;
    set_created_at(&db, &seed, other_one, base - Duration::minutes(2)).await;
    set_created_at(&db, &seed, other_two, base - Duration::minutes(1)).await;
    sqlx::query(
        "UPDATE work_package_memory
            SET consolidated_at = $3
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(stamped)
    .bind(base - Duration::minutes(3))
    .execute(&db.super_pool)
    .await
    .expect("stamp the legacy row directly");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let active = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let active_hash = rows_content_hash(&active);
    let digest: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, meta)
         VALUES ($1, $2, $3, 'digest', 'system', 'the legacy digest', $4) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .bind(seed.card)
    .bind(json!({
        "content_hash": active_hash,
        "row_ids": ["not-a-uuid"],
    }))
    .fetch_one(&mut *tx)
    .await
    .expect("insert malformed-row_ids digest");
    let selection = select_for_prompt_with_manifest_tx(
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
    .expect("prompt selection");
    let ids: Vec<Uuid> = selection.lines.iter().map(|line| line.id).collect();
    assert_eq!(
        ids,
        vec![other_one, other_two, digest],
        "the stamped row is suppressed via the consolidated fallback: {ids:?}"
    );
    assert!(
        !selection.lines.iter().any(|line| line.id == stamped),
        "the stamped row is not selected alongside the digest"
    );
    tx.rollback().await.expect("rollback");
}

#[tokio::test]
async fn remembering_a_row_that_supersedes_a_digest_is_refused() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-supersede-digest").await;
    let original = remember(&db, &seed, seed.card, "the live fact", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let built = digest(seed.card, &rows).expect("digest");
    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let refused = insert_memory_with_outcome_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: seed.card,
            run_id: None,
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Human,
            body: "supersedes the digest",
            supersedes_id: Some(digest_id),
            supersedes_reason: Some("wrong"),
            meta: json!({}),
            client_key: None,
        },
    )
    .await;
    assert!(
        matches!(refused, Err(MemoryStoreError::SupersedesDigest)),
        "a remembered row cannot supersede a derived digest: {refused:?}"
    );
    tx.commit().await.expect("commit");

    let remembered: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind <> 'digest'",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .fetch_all(&db.super_pool)
    .await
    .expect("non-digest rows");
    assert_eq!(
        remembered,
        vec![original],
        "the refused write inserted no row"
    );
    let successors: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory WHERE tenant_id = $1 AND supersedes_id = $2",
    )
    .bind(seed.tenant)
    .bind(digest_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count successors");
    assert_eq!(successors, 0, "the digest row remains a leaf");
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
            client_key: None,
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
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    assert_eq!(rows.len(), 2);
    let digest = digest(seed.card, &rows).expect("digest");
    let context = context_for_card_tx(&mut tx, tenant(&seed), seed.card)
        .await
        .expect("context");
    assert_eq!(context.project_id, seed.project);

    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &digest)
        .await
        .expect("write digest");
    let unconsolidated: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind <> 'digest'
            AND consolidated_at IS NULL",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .fetch_one(&mut *tx)
    .await
    .expect("count unconsolidated after digest");
    assert_eq!(
        unconsolidated, 0,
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
            client_key: None,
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

/// MEM-1: a superseded row leaves hot recall, prompt selection and consolidation while the read
/// model keeps it as history naming its successor.
// @verify=memdef.1
#[tokio::test]
async fn superseded_rows_leave_hot_prompt_and_consolidation_while_history_keeps_them() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-1-supersede").await;
    let original = remember(&db, &seed, seed.card, "the original fact", None).await;
    let successor = {
        let mut tx = begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        let record = insert_memory_tx(
            &mut tx,
            tenant(&seed),
            &NewMemory {
                card_id: seed.card,
                run_id: None,
                capability_id: None,
                kind: MemoryKind::Fact,
                source: MemorySource::Human,
                body: "the corrected fact",
                supersedes_id: Some(original),
                supersedes_reason: Some("new evidence"),
                meta: json!({}),
                client_key: None,
            },
        )
        .await
        .expect("superseding row");
        tx.commit().await.expect("commit");
        record.id
    };

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let hot = hot_for_card_tx(&mut tx, tenant(&seed), seed.card, 50)
        .await
        .expect("hot rows");
    assert_eq!(
        hot.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![successor],
        "the superseded original is not hot"
    );
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            include_digest: false,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("prompt selection");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![successor]
    );
    let superseded_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(original))
        .unwrap_or_else(|| {
            panic!(
                "no manifest entry for the superseded row: {:?}",
                selection.entries
            )
        });
    assert_eq!(superseded_entry["code"], "superseded");

    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("canonical selector");
    assert_eq!(
        rows.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![successor],
        "a superseded row never enters a new digest"
    );

    let history = get_record_tx(&mut tx, tenant(&seed), original)
        .await
        .expect("read original")
        .expect("original retained");
    assert_eq!(history.status, "superseded");
    assert_eq!(history.superseded_by, Some(successor));
    assert_eq!(history.body, "the original fact");
    let listed = list_records_tx(
        &mut tx,
        tenant(&seed),
        &MemoryRecordFilter {
            card_id: Some(seed.card),
            ..MemoryRecordFilter::default()
        },
        None,
        50,
    )
    .await
    .expect("list records");
    assert_eq!(listed.len(), 2, "history keeps both rows");
    tx.rollback().await.expect("rollback");
}

/// MEM-1: validity windows are written on insert and hide expired / not-yet-valid rows with
/// their decision codes; the read model reports the same derived status.
#[tokio::test]
async fn expired_and_not_yet_valid_rows_are_hidden_with_their_codes() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-1-validity").await;
    let expired = remember(&db, &seed, seed.card, "expired fact", None).await;
    let future = remember(&db, &seed, seed.card, "future fact", None).await;
    let active = remember(&db, &seed, seed.card, "active fact", None).await;

    // The insert path writes valid_from (no longer a valueless column).
    let stored_valid_from: Option<chrono::DateTime<Utc>> = sqlx::query_scalar(
        "SELECT valid_from FROM work_package_memory WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(active)
    .fetch_one(&db.super_pool)
    .await
    .expect("valid_from");
    assert!(
        stored_valid_from.is_some(),
        "insert_memory_tx writes valid_from"
    );

    let now = Utc::now();
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let expired_row = expire_record_tx(
        &mut tx,
        tenant(&seed),
        expired,
        now - Duration::hours(1),
        None,
        "no longer true",
    )
    .await
    .expect("expire row");
    assert_eq!(expired_row.status, "expired");
    let future_row = expire_record_tx(
        &mut tx,
        tenant(&seed),
        future,
        now + Duration::hours(2),
        Some(now + Duration::hours(1)),
        "scheduled later",
    )
    .await
    .expect("future validity");
    assert_eq!(future_row.status, "not_yet_valid");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let hot = hot_for_card_tx(&mut tx, tenant(&seed), seed.card, 50)
        .await
        .expect("hot rows");
    assert_eq!(
        hot.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![active],
        "expired and not-yet-valid rows are not hot"
    );
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("canonical selector");
    assert_eq!(
        rows.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![active]
    );

    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            include_digest: false,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("prompt selection");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![active]
    );
    let expired_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(expired))
        .expect("expired entry");
    assert_eq!(expired_entry["code"], "expired");
    let future_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(future))
        .expect("not_yet_valid entry");
    assert_eq!(future_entry["code"], "not_yet_valid");

    let expired_read = get_record_tx(&mut tx, tenant(&seed), expired)
        .await
        .expect("get expired")
        .expect("expired row");
    assert_eq!(expired_read.status, "expired");
    let read_until = expired_read.valid_until.expect("valid_until recorded");
    assert!(
        read_until < now,
        "valid_until is in the past: {read_until:?}"
    );
    let future_read = get_record_tx(&mut tx, tenant(&seed), future)
        .await
        .expect("get future")
        .expect("future row");
    assert_eq!(future_read.status, "not_yet_valid");
    tx.rollback().await.expect("rollback");
}

/// MEM-4: two consecutive consolidations build a cumulative digest over ALL active memory, and
/// the new digest supersedes the old one so only the newest is current.
// @verify=memdef.5
#[tokio::test]
async fn two_consecutive_consolidations_produce_one_cumulative_digest() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-4-cumulative").await;
    let alpha = remember(&db, &seed, seed.card, "alpha fact", None).await;
    let beta = remember(&db, &seed, seed.card, "beta fact", None).await;
    let base = Utc::now();
    set_created_at(&db, &seed, alpha, base - Duration::minutes(4)).await;
    set_created_at(&db, &seed, beta, base - Duration::minutes(3)).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let first_rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("first rows");
    assert_eq!(first_rows.len(), 2);
    let first_digest = digest(seed.card, &first_rows).expect("first digest");
    let first_digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &first_digest)
        .await
        .expect("write first digest");
    tx.commit().await.expect("commit");

    let gamma = remember(&db, &seed, seed.card, "gamma decision", None).await;
    set_created_at(&db, &seed, gamma, base - Duration::minutes(2)).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let second_rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("second rows");
    assert_eq!(
        second_rows.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![alpha, beta, gamma],
        "the second consolidation reads previously stamped rows too"
    );
    let second_digest = digest(seed.card, &second_rows).expect("second digest");
    assert_eq!(second_digest.rows_kept, 3);
    assert_eq!(second_digest.rows_offered, 3);
    assert!(second_digest.body.contains("alpha fact"));
    assert!(second_digest.body.contains("beta fact"));
    assert!(second_digest.body.contains("gamma decision"));
    let second_digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &second_digest)
        .await
        .expect("write second digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let old = get_record_tx(&mut tx, tenant(&seed), first_digest_id)
        .await
        .expect("old digest")
        .expect("old digest row");
    assert_eq!(old.status, "superseded");
    assert_eq!(old.superseded_by, Some(second_digest_id));
    let new = get_record_tx(&mut tx, tenant(&seed), second_digest_id)
        .await
        .expect("new digest")
        .expect("new digest row");
    assert_eq!(new.status, "active");
    let meta = new.meta.clone();
    assert_eq!(meta["rows_offered"], 3);
    assert_eq!(meta["rows_kept"], 3);
    assert_eq!(meta["truncated"], false);
    assert_eq!(meta["dropped_row_ids"], json!([]));

    // Prompt selection sees only the newest digest (the old one is superseded) and no hot rows
    // because every active row is consolidated.
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection");
    let ids: Vec<Uuid> = selection.lines.iter().map(|line| line.id).collect();
    assert_eq!(ids, vec![second_digest_id]);
    let digest_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(second_digest_id))
        .expect("digest entry");
    assert_eq!(digest_entry["code"], "digest");
    assert_eq!(digest_entry["truncated"], false);
    assert_eq!(digest_entry["metadata"]["rows_kept"], 3);
    assert!(
        selection
            .entries
            .iter()
            .all(|entry| entry["id"] != json!(first_digest_id)),
        "the superseded digest is not offered"
    );
    tx.rollback().await.expect("rollback");

    // The newest digest's supersedes_id names the old digest, and its content hash is current.
    let recorded_supersedes: Option<Uuid> = sqlx::query_scalar(
        "SELECT supersedes_id FROM work_package_memory WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(second_digest_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("supersedes link");
    assert_eq!(recorded_supersedes, Some(first_digest_id));

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let latest_hash = latest_digest_content_hash_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("latest hash");
    assert_eq!(
        latest_hash.as_deref(),
        Some(second_digest.content_hash.as_str())
    );
    tx.rollback().await.expect("rollback");
}

/// MEM-4: 4-byte UTF-8 bodies truncate on character boundaries, every row is kept, and the
/// truncation marker/meta are recorded instead of failing permanently.
#[tokio::test]
async fn multibyte_bodies_truncate_into_a_marked_digest_with_metadata() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-4-truncate").await;
    let big = "😀".repeat(MAX_BODY_CHARS);
    remember(&db, &seed, seed.card, &big, None).await;
    remember(&db, &seed, seed.card, &big, None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("rows");
    assert_eq!(rows.len(), 2);
    let digest = digest(seed.card, &rows).expect("a 4-byte body must not fail the digest");
    assert!(digest.truncated);
    assert_eq!(digest.rows_offered, 2);
    assert_eq!(digest.rows_kept, 2);
    assert!(digest.dropped_row_ids.is_empty());
    assert!(digest.body.len() <= MAX_DIGEST_BYTES);
    assert!(digest.body.contains(TRUNCATION_MARKER));
    assert_eq!(digest.body.matches(TRUNCATION_MARKER).count(), 2);
    assert_eq!(digest.row_ids.len(), 2);

    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &digest)
        .await
        .expect("write digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let meta = latest_digest_meta_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("digest meta")
        .expect("a digest exists");
    assert_eq!(meta["truncated"], true);
    assert_eq!(meta["rows_offered"], 2);
    assert_eq!(meta["rows_kept"], 2);
    assert_eq!(meta["dropped_row_ids"], json!([]));
    assert_eq!(meta["content_hash"], json!(digest.content_hash));

    // The prompt manifest digest entry surfaces truncated: true together with its metadata, so a
    // shortened digest is never silent in the prompt.
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection");
    let digest_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(digest_id))
        .expect("digest manifest entry");
    assert_eq!(digest_entry["decision"], "included");
    assert_eq!(digest_entry["code"], "digest");
    assert_eq!(digest_entry["truncated"], true);
    assert_eq!(digest_entry["metadata"]["truncated"], true);
    assert_eq!(digest_entry["metadata"]["rows_kept"], 2);
    assert!(
        selection.lines.iter().any(|line| line.id == digest_id),
        "the truncated digest is selected: {:?}",
        selection.lines
    );

    let stored: (String, Option<Uuid>) = sqlx::query_as(
        "SELECT body, supersedes_id FROM work_package_memory WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(digest_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("stored digest");
    assert!(stored.0.len() <= MAX_DIGEST_BYTES);
    assert!(stored.0.contains(TRUNCATION_MARKER));
    assert_eq!(stored.1, None);
    tx.rollback().await.expect("rollback");
}

/// MEM-4: an unchanged active set hashes identically, so a rebuild is a no-op; a new row changes
/// the hash.
#[tokio::test]
async fn unchanged_active_memory_hashes_identically_for_no_op_rebuild() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-4-hash").await;
    remember(&db, &seed, seed.card, "one fact", None).await;
    remember(&db, &seed, seed.card, "two facts", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    assert_eq!(
        latest_digest_content_hash_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
            .await
            .expect("hash before any digest"),
        None
    );
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("rows");
    let first = digest(seed.card, &rows).expect("first");
    let again = digest(seed.card, &rows).expect("again");
    assert_eq!(first.content_hash, again.content_hash);
    write_digest_tx(&mut tx, tenant(&seed), seed.card, &first)
        .await
        .expect("write");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let stored = latest_digest_content_hash_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("stored hash");
    assert_eq!(stored.as_deref(), Some(first.content_hash.as_str()));
    tx.rollback().await.expect("rollback");

    remember(&db, &seed, seed.card, "three facts", None).await;
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("rows after new fact");
    let changed = digest(seed.card, &rows).expect("changed");
    assert_ne!(first.content_hash, changed.content_hash);
    tx.rollback().await.expect("rollback");
}

/// Defect 2: when the last active row is excluded, the stale digest is retired so prompt
/// selection no longer offers it (or the excluded fact), and the empty state is idempotent.
#[tokio::test]
async fn an_empty_active_set_retires_the_stale_digest() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-empty-retire").await;
    let fact = remember(&db, &seed, seed.card, "secret fact F", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("rows");
    let built = digest(seed.card, &rows).expect("digest");
    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    sqlx::query(
        "INSERT INTO memory_record_exclusion (tenant_id, record_kind, record_id, reason)
         VALUES ($1, 'work_package_memory', $2, 'no longer true')",
    )
    .bind(seed.tenant)
    .bind(fact)
    .execute(&mut *tx)
    .await
    .expect("exclude the only active row");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let now = Utc::now();
    assert!(
        active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, now)
            .await
            .expect("rows")
            .is_empty(),
        "the excluded fact is no longer active"
    );
    let marker = retire_active_digest_tx(&mut tx, tenant(&seed), seed.card, now)
        .await
        .expect("retire")
        .expect("an active digest was retired");
    assert_ne!(marker, digest_id);
    let supersedes: Option<Uuid> = sqlx::query_scalar(
        "SELECT supersedes_id FROM work_package_memory WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(marker)
    .fetch_one(&mut *tx)
    .await
    .expect("marker row");
    assert_eq!(
        supersedes,
        Some(digest_id),
        "the empty-state marker supersedes the stale digest"
    );

    let later = Utc::now();
    assert!(
        latest_digest_id_tx(&mut tx, tenant(&seed), seed.card, later)
            .await
            .expect("digest id")
            .is_none(),
        "no active digest remains"
    );
    assert!(
        latest_digest_meta_tx(&mut tx, tenant(&seed), seed.card, later)
            .await
            .expect("digest meta")
            .is_none()
    );
    assert!(
        latest_digest_content_hash_tx(&mut tx, tenant(&seed), seed.card, later)
            .await
            .expect("digest hash")
            .is_none()
    );

    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection");
    assert!(
        selection.lines.is_empty(),
        "neither the excluded fact nor the stale digest is selected: {:?}",
        selection.lines
    );
    assert!(
        selection
            .entries
            .iter()
            .all(|entry| entry["id"] != json!(digest_id)),
        "the old digest is not offered to the manifest"
    );
    assert!(
        retire_active_digest_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
            .await
            .expect("second retire")
            .is_none(),
        "retiring an already empty state is a no-op"
    );
    tx.commit().await.expect("commit");
}

/// Defect 3: digest lookups used for recall/consolidation/rebuild honour exclusions (and the
/// rest of the active-memory predicate), not merely `kind = 'digest'`.
#[tokio::test]
async fn excluding_the_active_digest_hides_it_from_digest_lookups() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-exclude-digest").await;
    remember(&db, &seed, seed.card, "the live fact", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("rows");
    let built = digest(seed.card, &rows).expect("digest");
    let source_id = conveyor_domain::memory::digest_source_id(seed.card);
    let digest_id = write_digest_with_provenance_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &built,
        Some(&source_id),
        Some("run-1"),
    )
    .await
    .expect("write digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let meta = latest_digest_meta_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("meta")
        .expect("the active digest is visible");
    assert_eq!(meta["source_run"], json!("run-1"));
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    sqlx::query(
        "INSERT INTO memory_record_exclusion (tenant_id, record_kind, record_id, reason)
         VALUES ($1, 'work_package_memory', $2, 'digest is stale')",
    )
    .bind(seed.tenant)
    .bind(digest_id)
    .execute(&mut *tx)
    .await
    .expect("exclude the digest row");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let now = Utc::now();
    assert!(
        latest_digest_meta_tx(&mut tx, tenant(&seed), seed.card, now)
            .await
            .expect("meta")
            .is_none(),
        "an excluded digest is not the active digest"
    );
    assert!(
        latest_digest_content_hash_tx(&mut tx, tenant(&seed), seed.card, now)
            .await
            .expect("hash")
            .is_none()
    );
    assert!(
        latest_digest_id_tx(&mut tx, tenant(&seed), seed.card, now)
            .await
            .expect("id")
            .is_none()
    );
    tx.rollback().await.expect("rollback");
}

/// The canonical content hash of the card's current active non-digest rows.
async fn active_content_hash(db: &support::TestDb, seed: &support::Seeded, card: Uuid) -> String {
    let mut tx = begin_scoped(&db.runtime, tenant(seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(seed), card, Utc::now())
        .await
        .expect("active rows");
    let hash = rows_content_hash(&rows);
    tx.rollback().await.expect("rollback");
    hash
}

/// Insert one pre-MEM-4 style digest row: `supersedes_id NULL` and `valid_from`/`valid_until`
/// NULL, so it satisfies the active-memory predicate on its own.
async fn insert_legacy_digest(
    db: &support::TestDb,
    seed: &support::Seeded,
    card: Uuid,
    content_hash: &str,
    hours_ago: i64,
) -> Uuid {
    let created_at = Utc::now() - Duration::hours(hours_ago);
    let body = format!("work-package: {card}\nlegacy digest {content_hash}");
    sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, supersedes_id, valid_from,
              valid_until, meta, created_at)
         VALUES ($1, $2, $3, 'digest', 'system', $4, NULL, NULL, NULL, $5, $6)
         RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .bind(card)
    .bind(body)
    .bind(json!({"content_hash": content_hash}))
    .bind(created_at)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert legacy digest")
}

/// Legacy (pre-MEM-4) digest rows all satisfy the active predicate, so an active-filtered
/// `ORDER BY ... LIMIT 1` would revive the older legacy digest once the newest is excluded. The
/// newest digest row OVERALL must be selected first and then tested for activity: no older
/// digest may resurface.
#[tokio::test]
async fn legacy_digest_rows_do_not_revive_when_the_newest_is_excluded() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-legacy-digest-exclude").await;
    remember(&db, &seed, seed.card, "the live fact", None).await;
    let live_hash = active_content_hash(&db, &seed, seed.card).await;
    let older = insert_legacy_digest(&db, &seed, seed.card, "legacy-older-hash", 2).await;
    let newer = insert_legacy_digest(&db, &seed, seed.card, &live_hash, 1).await;

    // Normal behavior: with the newest digest active, the lookups and the prompt return it.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let now = Utc::now();
    assert_eq!(
        latest_digest_id_tx(&mut tx, tenant(&seed), seed.card, now)
            .await
            .expect("digest id"),
        Some(newer)
    );
    let meta = latest_digest_meta_tx(&mut tx, tenant(&seed), seed.card, now)
        .await
        .expect("digest meta")
        .expect("the newest digest is active");
    assert_eq!(meta["content_hash"].as_str(), Some(live_hash.as_str()));
    assert_eq!(
        latest_digest_content_hash_tx(&mut tx, tenant(&seed), seed.card, now)
            .await
            .expect("digest hash"),
        Some(live_hash.clone())
    );
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection");
    assert!(
        selection.lines.iter().any(|line| line.id == newer),
        "the active newest digest is selected: {:?}",
        selection.lines
    );
    assert!(
        selection.lines.iter().all(|line| line.id != older),
        "the older legacy digest is never selected"
    );
    tx.commit().await.expect("commit");

    // Excluding the newest digest leaves the older legacy digest unsuperseded and active by the
    // predicate, but it must not become the active digest.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    sqlx::query(
        "INSERT INTO memory_record_exclusion (tenant_id, record_kind, record_id, reason)
         VALUES ($1, 'work_package_memory', $2, 'newest digest withdrawn')",
    )
    .bind(seed.tenant)
    .bind(newer)
    .execute(&mut *tx)
    .await
    .expect("exclude the newest digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let now = Utc::now();
    assert!(
        latest_digest_id_tx(&mut tx, tenant(&seed), seed.card, now)
            .await
            .expect("digest id")
            .is_none(),
        "an inactive newest digest yields no active digest"
    );
    assert!(
        latest_digest_meta_tx(&mut tx, tenant(&seed), seed.card, now)
            .await
            .expect("digest meta")
            .is_none()
    );
    assert!(
        latest_digest_content_hash_tx(&mut tx, tenant(&seed), seed.card, now)
            .await
            .expect("digest hash")
            .is_none()
    );
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>(),
        vec!["the live fact"],
        "only the live fact is selected; no digest revives: {:?}",
        selection.lines
    );
    assert!(
        selection
            .entries
            .iter()
            .all(|entry| entry["id"] != json!(older)),
        "the older legacy digest is not offered to the manifest"
    );
    tx.rollback().await.expect("rollback");
}

/// Retiring the newest legacy digest must not expose the older legacy digest: once the newest
/// digest overall is the ended empty-state marker, the lookups return none and prompt selection
/// picks no digest, and a second retirement is a no-op.
#[tokio::test]
async fn legacy_digest_rows_do_not_revive_when_the_newest_is_retired() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-legacy-digest-retire").await;
    remember(&db, &seed, seed.card, "the live fact", None).await;
    let live_hash = active_content_hash(&db, &seed, seed.card).await;
    let older = insert_legacy_digest(&db, &seed, seed.card, "legacy-older-hash", 2).await;
    let newer = insert_legacy_digest(&db, &seed, seed.card, &live_hash, 1).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let now = Utc::now();
    let marker = retire_active_digest_tx(&mut tx, tenant(&seed), seed.card, now)
        .await
        .expect("retire")
        .expect("the newest active digest is retired");
    assert_ne!(marker, newer);
    let supersedes: Option<Uuid> = sqlx::query_scalar(
        "SELECT supersedes_id FROM work_package_memory WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(marker)
    .fetch_one(&mut *tx)
    .await
    .expect("marker row");
    assert_eq!(
        supersedes,
        Some(newer),
        "the empty-state marker supersedes the newest digest, not the older legacy row"
    );

    let later = Utc::now();
    assert!(
        latest_digest_id_tx(&mut tx, tenant(&seed), seed.card, later)
            .await
            .expect("digest id")
            .is_none(),
        "the ended marker is the newest digest overall and is inactive"
    );
    assert!(
        latest_digest_meta_tx(&mut tx, tenant(&seed), seed.card, later)
            .await
            .expect("digest meta")
            .is_none()
    );
    assert!(
        latest_digest_content_hash_tx(&mut tx, tenant(&seed), seed.card, later)
            .await
            .expect("digest hash")
            .is_none()
    );
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>(),
        vec!["the live fact"],
        "only the live fact is selected; no digest revives: {:?}",
        selection.lines
    );
    assert!(
        selection
            .entries
            .iter()
            .all(|entry| entry["id"] != json!(older)),
        "the older legacy digest is not offered to the manifest"
    );
    assert!(
        retire_active_digest_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
            .await
            .expect("second retire")
            .is_none(),
        "retiring again is a no-op"
    );
    tx.commit().await.expect("commit");
}

/// MEM-3: prompt selection bounds the selected rows in Rust and collapses history into one
/// `history_cap` entry instead of one manifest entry per historical row.
#[tokio::test]
async fn prompt_selection_is_bounded_and_emits_one_history_cap() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-3-history-cap").await;
    sqlx::query(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, meta, created_at)
         SELECT $1, $2, $3, 'fact', 'agent', 'historical fact ' || g, '{}'::jsonb,
                now() - (g || ' seconds')::interval
           FROM generate_series(1, 80) AS g",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .bind(seed.card)
    .execute(&db.super_pool)
    .await
    .expect("seed 80 rows");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            kinds: Vec::new(),
            limit: 4,
            include_digest: false,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("bounded selection");
    tx.rollback().await.expect("rollback");

    assert_eq!(
        selection.lines.len(),
        4,
        "the selector limit bounds the selection"
    );
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>(),
        vec![
            "historical fact 4",
            "historical fact 3",
            "historical fact 2",
            "historical fact 1",
        ],
        "the newest four rows are selected, rendered oldest first"
    );
    let codes: Vec<&str> = selection
        .entries
        .iter()
        .map(|entry| entry["code"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(
        codes,
        vec![
            "selected",
            "selected",
            "selected",
            "selected",
            "memory_limit",
            "history_cap",
        ],
        "the manifest records four selected rows, one memory_limit truncation and one history_cap: {:?}",
        selection.entries
    );
    assert!(
        selection.entries.iter().all(|entry| matches!(
            entry["code"].as_str(),
            Some("selected" | "memory_limit" | "history_cap")
        )),
        "no other entry code is emitted for an unfiltered, active fixture: {:?}",
        selection.entries
    );
    let caps: Vec<&serde_json::Value> = selection
        .entries
        .iter()
        .filter(|entry| entry["code"] == "history_cap")
        .collect();
    assert_eq!(
        caps.len(),
        1,
        "exactly one history_cap entry: {:?}",
        selection.entries
    );
    assert_eq!(caps[0]["omitted"], 75);
    assert_eq!(caps[0]["kind"], "memory");
    assert_eq!(caps[0]["decision"], "truncated");
    assert_eq!(caps[0]["reason"], "history_cap");
    assert_eq!(
        caps[0]["budget"],
        json!({"unit": "rows", "limit": 16, "used": 5}),
        "the history cap names the 16-row window and the five emitted rows"
    );
}

/// MEM-7: a caller-supplied `client_key` makes `memory.remember` idempotent — a retry returns
/// the existing row of the same card instead of inserting a duplicate, across cards it is
/// refused, and a blank key is refused.
#[tokio::test]
async fn a_client_key_makes_the_memory_write_idempotent() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-7-client-key").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let first = insert_memory_with_outcome_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: seed.card,
            run_id: None,
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "the idempotent fact",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({}),
            client_key: Some("remember-once-1"),
        },
    )
    .await
    .expect("first write");
    assert!(first.created, "the first call creates the row");
    let second = insert_memory_with_outcome_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: seed.card,
            run_id: None,
            capability_id: None,
            kind: MemoryKind::Decision,
            source: MemorySource::Human,
            body: "the idempotent fact (retry)",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({}),
            client_key: Some("remember-once-1"),
        },
    )
    .await
    .expect("retry");
    tx.commit().await.expect("commit");
    assert!(!second.created, "a repeated client_key is not a new row");
    assert_eq!(second.record.id, first.record.id);
    assert_eq!(
        second.record.body, "the idempotent fact",
        "the retry returns the original row's body, not the retry text"
    );
    assert_eq!(
        second.record.kind,
        MemoryKind::Fact,
        "the retry returns the original row's kind, not the retry payload's"
    );
    assert_eq!(
        second.record.source,
        MemorySource::Agent,
        "the retry returns the original row's source, not the retry payload's"
    );
    assert_eq!(
        second.record.created_at, first.record.created_at,
        "the retry returns the original row's timestamp"
    );
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .fetch_one(&db.super_pool)
    .await
    .expect("row count");
    assert_eq!(count, 1, "the retry inserted no duplicate");

    // The same key on another card is refused rather than returning the first card's row.
    let other_card = second_card(&db, &seed).await;
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let refused = insert_memory_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: other_card,
            run_id: None,
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "stolen key",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({}),
            client_key: Some("remember-once-1"),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(MemoryStoreError::ClientKeyTaken(_))),
        "a cross-card client_key collision is refused: {refused:?}"
    );
    tx.rollback().await.expect("rollback");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let blank = insert_memory_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: seed.card,
            run_id: None,
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "blank key",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({}),
            client_key: Some("   "),
        },
    )
    .await;
    assert!(
        matches!(blank, Err(MemoryStoreError::ClientKeyBlank)),
        "a blank client_key is refused: {blank:?}"
    );
    tx.rollback().await.expect("rollback");
}

/// MEM-7: `run_id` provenance is validated against the tenant and the memory row's card and
/// project — another card's run, a run from another project, and a foreign run are refused.
#[tokio::test]
async fn run_id_provenance_must_match_the_card_and_project() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-7-run-provenance").await;
    let other_card = second_card(&db, &seed).await;
    let other_run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(other_card)
    .bind(seed.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("run on the other card");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let wrong_card = insert_memory_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: seed.card,
            run_id: Some(other_run),
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "another card's run",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({}),
            client_key: None,
        },
    )
    .await;
    assert!(
        matches!(
            wrong_card,
            Err(MemoryStoreError::RunOtherCard { run_id, .. }) if run_id == other_run
        ),
        "a run from another card is refused: {wrong_card:?}"
    );
    tx.rollback().await.expect("rollback");

    // A run row that names the right card but another project is refused too.
    let other_project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, project_type_code, owner_user_id)
         VALUES ($1, 'p2', 'Other project', $2, 'delivery', $3) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.programme)
    .bind(seed.user)
    .fetch_one(&db.super_pool)
    .await
    .expect("second project");
    let wrong_project_run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status)
         VALUES ($1, $2, $3, 'succeeded') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .bind(other_project)
    .fetch_one(&db.super_pool)
    .await
    .expect("run naming another project");
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let wrong_project = insert_memory_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: seed.card,
            run_id: Some(wrong_project_run),
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "another project's run",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({}),
            client_key: None,
        },
    )
    .await;
    assert!(
        matches!(
            wrong_project,
            Err(MemoryStoreError::RunOtherProject { run_id }) if run_id == wrong_project_run
        ),
        "a run from another project is refused: {wrong_project:?}"
    );
    tx.rollback().await.expect("rollback");

    // A run of another tenant is invisible (RLS + the tenant predicate).
    let foreign = support::seed_tenant(&db.super_pool, "mem-7-run-foreign").await;
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let cross_tenant = insert_memory_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: seed.card,
            run_id: Some(foreign.run),
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "another tenant's run",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({}),
            client_key: None,
        },
    )
    .await;
    assert!(
        matches!(
            cross_tenant,
            Err(MemoryStoreError::RunNotFound(run_id)) if run_id == foreign.run
        ),
        "a foreign run is not accepted: {cross_tenant:?}"
    );
    tx.rollback().await.expect("rollback");

    // The same card's own run is accepted and recorded.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let accepted = insert_memory_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: seed.card,
            run_id: Some(seed.run),
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "the card's own run",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({}),
            client_key: None,
        },
    )
    .await
    .expect("the card's own run is valid provenance");
    tx.commit().await.expect("commit");
    assert_eq!(accepted.run_id, Some(seed.run));
}

/// HIGH: prompt selection must not inject a digest whose meta content_hash is missing or differs
/// from the live active rows — doing so would re-inject an excluded/superseded/expired row (or a
/// stale fact) through the digest. A stale digest is omitted and the active rows are shown.
#[tokio::test]
async fn prompt_selection_omits_a_stale_digest_with_missing_or_differing_hash() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-prompt-stale-digest").await;
    let alpha = remember(&db, &seed, seed.card, "alpha fact", None).await;
    let beta = remember(&db, &seed, seed.card, "beta fact", None).await;
    let base = Utc::now();
    set_created_at(&db, &seed, alpha, base - Duration::minutes(2)).await;
    set_created_at(&db, &seed, beta, base - Duration::minutes(1)).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let built = digest(seed.card, &rows).expect("digest");
    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    tx.commit().await.expect("commit");

    // Control: the fresh digest has a matching hash and is the only selected line.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![digest_id],
        "a matching digest is selected"
    );
    tx.commit().await.expect("commit");

    // Missing content_hash = stale: omit the digest and include the active rows.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    sqlx::query(
        "UPDATE work_package_memory
            SET meta = meta - 'content_hash'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(digest_id)
    .execute(&mut *tx)
    .await
    .expect("drop content_hash");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection with missing hash");
    assert!(
        selection.lines.iter().all(|line| line.id != digest_id),
        "a digest with no content_hash is stale: {:?}",
        selection.lines
    );
    let stale_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(digest_id))
        .unwrap_or_else(|| {
            panic!(
                "the stale digest must be reported as digest_stale: {:?}",
                selection.entries
            )
        });
    assert_eq!(stale_entry["decision"], "excluded");
    assert_eq!(stale_entry["code"], "digest_stale");
    assert_eq!(stale_entry["reason"], "digest_stale");
    assert_eq!(stale_entry["memory_kind"], "digest");
    assert_eq!(stale_entry["budget"]["unit"], "rows");
    assert_eq!(stale_entry["budget"]["limit"], 8);
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>(),
        vec!["alpha fact", "beta fact"],
        "the active rows are selected instead of the stale digest"
    );
    tx.rollback().await.expect("rollback");

    // Restore the hash: the digest is valid again.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    sqlx::query(
        "UPDATE work_package_memory
            SET meta = meta || jsonb_build_object('content_hash', $3::text)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(digest_id)
    .bind(&built.content_hash)
    .execute(&mut *tx)
    .await
    .expect("restore content_hash");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection after restore");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![digest_id]
    );
    tx.rollback().await.expect("rollback");

    // Excluding a row changes the active set's hash: the old digest is stale and the excluded
    // row is never injected; the remaining active row is selected.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    sqlx::query(
        "INSERT INTO memory_record_exclusion (tenant_id, record_kind, record_id, reason)
         VALUES ($1, 'work_package_memory', $2, 'no longer true')",
    )
    .bind(seed.tenant)
    .bind(alpha)
    .execute(&mut *tx)
    .await
    .expect("exclude alpha");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection after exclusion");
    assert!(
        selection.lines.iter().all(|line| line.id != digest_id),
        "the digest no longer matches the active rows and is omitted"
    );
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>(),
        vec!["beta fact"],
        "the excluded fact is not injected through the stale digest"
    );
    let stale_after_exclusion = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(digest_id))
        .unwrap_or_else(|| {
            panic!(
                "the stale digest after exclusion must be reported: {:?}",
                selection.entries
            )
        });
    assert_eq!(stale_after_exclusion["code"], "digest_stale");
    tx.rollback().await.expect("rollback");
}

/// HIGH: a digest written by a transaction that started earlier can carry an earlier created_at
/// than the digest it supersedes. Leaf selection still finds the active leaf, and new digest rows
/// stamp created_at at actual write time rather than transaction start.
#[tokio::test]
async fn a_leaf_digest_with_an_earlier_timestamp_is_selected_and_digests_stamp_write_time() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-digest-leaf").await;
    remember(&db, &seed, seed.card, "leaf fact", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let built = digest(seed.card, &rows).expect("digest");
    // `DEFAULT now()` is transaction start, which is constant for the whole transaction. A
    // write-time stamp from the same Rust clock advances between two writes in one transaction,
    // so the stored values prove write-time (not transaction-start) stamping without comparing
    // Postgres's clock with the test's `Utc::now()`.
    let before_writes = Utc::now();
    sqlx::query("SELECT pg_sleep(0.05)")
        .execute(&mut *tx)
        .await
        .expect("wait before the first write");
    let first = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("first digest");
    let first_stamped: chrono::DateTime<Utc> = sqlx::query_scalar(
        "SELECT created_at FROM work_package_memory WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(first)
    .fetch_one(&mut *tx)
    .await
    .expect("read the first created_at");
    sqlx::query("SELECT pg_sleep(0.05)")
        .execute(&mut *tx)
        .await
        .expect("wait inside the transaction");
    let second = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("second digest");
    let second_stamped: chrono::DateTime<Utc> = sqlx::query_scalar(
        "SELECT created_at FROM work_package_memory WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(second)
    .fetch_one(&mut *tx)
    .await
    .expect("read the second created_at");
    assert!(
        first_stamped > before_writes && second_stamped > first_stamped,
        "a digest's created_at is stamped at write time, not at transaction start: \
         before={before_writes:?} first={first_stamped:?} second={second_stamped:?}"
    );

    // Simulate the lock-wait race: the leaf digest has an EARLIER created_at than the digest it
    // supersedes (the superseded row therefore has the newer timestamp).
    sqlx::query(
        "UPDATE work_package_memory
            SET created_at = (SELECT created_at - interval '1 hour'
                                FROM work_package_memory
                               WHERE tenant_id = $1 AND id = $3)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(second)
    .bind(first)
    .execute(&mut *tx)
    .await
    .expect("backdate the leaf digest");
    let (first_at, second_at): (chrono::DateTime<Utc>, chrono::DateTime<Utc>) = sqlx::query_as(
        "SELECT (SELECT created_at FROM work_package_memory WHERE tenant_id = $1 AND id = $2),
                (SELECT created_at FROM work_package_memory WHERE tenant_id = $1 AND id = $3)",
    )
    .bind(seed.tenant)
    .bind(first)
    .bind(second)
    .fetch_one(&mut *tx)
    .await
    .expect("digest timestamps");
    assert!(
        second_at < first_at,
        "the leaf digest carries the older timestamp"
    );

    let now = Utc::now();
    assert_eq!(
        latest_digest_id_tx(&mut tx, tenant(&seed), seed.card, now)
            .await
            .expect("digest id"),
        Some(second),
        "the active leaf is selected, not the newer-timestamp superseded digest"
    );
    let meta = latest_digest_meta_tx(&mut tx, tenant(&seed), seed.card, now)
        .await
        .expect("digest meta")
        .expect("the leaf digest is active");
    assert_eq!(
        meta["content_hash"].as_str(),
        Some(built.content_hash.as_str())
    );
    assert_eq!(
        latest_digest_content_hash_tx(&mut tx, tenant(&seed), seed.card, now)
            .await
            .expect("digest hash")
            .as_deref(),
        Some(built.content_hash.as_str())
    );
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection");
    let ids: Vec<Uuid> = selection.lines.iter().map(|line| line.id).collect();
    assert_eq!(
        ids,
        vec![second],
        "the active leaf is selected, not the superseded digest: {ids:?}"
    );
    tx.rollback().await.expect("rollback");
}

/// MED: when the active digest is excluded or expired while active memory rows exist, prompt
/// selection must still include the consolidated active rows instead of omitting all memory.
#[tokio::test]
async fn prompt_selection_falls_back_to_consolidated_active_rows_without_a_valid_digest() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-prompt-fallback").await;
    let other_card = second_card(&db, &seed).await;

    // Card 1 — excluding the active digest.
    let first = remember(&db, &seed, seed.card, "first active fact", None).await;
    let second = remember(&db, &seed, seed.card, "second active fact", None).await;
    let base = Utc::now();
    set_created_at(&db, &seed, first, base - Duration::minutes(2)).await;
    set_created_at(&db, &seed, second, base - Duration::minutes(1)).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let built = digest(seed.card, &rows).expect("digest");
    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection with valid digest");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![digest_id],
        "while the digest is valid it replaces the consolidated rows"
    );
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    sqlx::query(
        "INSERT INTO memory_record_exclusion (tenant_id, record_kind, record_id, reason)
         VALUES ($1, 'work_package_memory', $2, 'digest withdrawn')",
    )
    .bind(seed.tenant)
    .bind(digest_id)
    .execute(&mut *tx)
    .await
    .expect("exclude the digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection with excluded digest");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![first, second],
        "consolidated active rows are included when the active digest is excluded"
    );
    tx.commit().await.expect("commit");

    // Card 2 — expiring the active digest.
    let other = remember(&db, &seed, other_card, "other active fact", None).await;
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), other_card, Utc::now())
        .await
        .expect("other active rows");
    let built = digest(other_card, &rows).expect("other digest");
    let other_digest = write_digest_tx(&mut tx, tenant(&seed), other_card, &built)
        .await
        .expect("write other digest");
    // A digest row cannot be expired through `expire_record_tx` (derived digests are refused);
    // the legacy expired-digest selection behaviour below is set up with a direct validity
    // update to simulate such a row already existing.
    sqlx::query("UPDATE work_package_memory SET valid_until = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(seed.tenant)
        .bind(other_digest)
        .bind(Utc::now() - Duration::hours(1))
        .execute(&mut *tx)
        .await
        .expect("expire the digest row directly");
    let expired = get_record_tx(&mut tx, tenant(&seed), other_digest)
        .await
        .expect("read the expired digest")
        .expect("digest row exists");
    assert_eq!(expired.status, "expired");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        other_card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection with expired digest");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![other],
        "consolidated active rows are included when the active digest is expired"
    );
    tx.rollback().await.expect("rollback");
}

/// HIGH: a consolidated card (every active row stamped, hash-matching ingested digest) with
/// `include_digest: false` must still return the consolidated active rows and record the valid
/// digest as `digest_disabled`; with `include_digest: true` the digest still replaces them.
#[tokio::test]
async fn prompt_selection_with_digest_disabled_returns_consolidated_active_rows() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-prompt-digest-disabled").await;
    let first = remember(&db, &seed, seed.card, "first consolidated fact", None).await;
    let second = remember(&db, &seed, seed.card, "second consolidated fact", None).await;
    let base = Utc::now();
    set_created_at(&db, &seed, first, base - Duration::minutes(2)).await;
    set_created_at(&db, &seed, second, base - Duration::minutes(1)).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let built = digest(seed.card, &rows).expect("digest");
    let source_id = digest_source_id(seed.card);
    let digest_id = write_digest_with_provenance_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &built,
        Some(&source_id),
        Some("run-ingest"),
    )
    .await
    .expect("write ingested digest");
    let meta = latest_digest_meta_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("digest meta")
        .expect("the digest is active");
    assert_eq!(
        ingested_digest_source_run(&meta, seed.card, &built.content_hash).as_deref(),
        Some("run-ingest"),
        "the digest is a hash-matching ingested digest"
    );
    tx.commit().await.expect("commit");

    let unconsolidated: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind <> 'digest'
            AND consolidated_at IS NULL",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .fetch_one(&db.super_pool)
    .await
    .expect("count unconsolidated rows");
    assert_eq!(
        unconsolidated, 0,
        "every active row is stamped consolidated by the digest write"
    );

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            include_digest: false,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("prompt selection with the digest disabled");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![first, second],
        "consolidated active rows are returned when the digest is disabled"
    );
    let disabled = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(digest_id))
        .unwrap_or_else(|| {
            panic!(
                "the valid digest must be recorded as digest_disabled: {:?}",
                selection.entries
            )
        });
    assert_eq!(disabled["decision"], "excluded");
    assert_eq!(disabled["code"], "digest_disabled");
    assert_eq!(disabled["reason"], "digest_disabled");

    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection with the digest enabled");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![digest_id],
        "with include_digest: true the matching digest replaces the consolidated rows"
    );
    tx.rollback().await.expect("rollback");
}

/// MEM-5: `tenant_memory_store` is force-RLS and tenant-scoped: the runtime role sees only its
/// own tenant's mapping and a cross-tenant write is denied by the policy.
#[tokio::test]
async fn tenant_memory_store_is_forced_rls_and_tenant_scoped() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "mem5-store-a").await;
    let b = support::seed_tenant(&db.super_pool, "mem5-store-b").await;

    let (enabled, forced): (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity
           FROM pg_class
          WHERE relname = 'tenant_memory_store'",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("pg_class row for tenant_memory_store");
    assert!(enabled, "ENABLE ROW LEVEL SECURITY must be set");
    assert!(forced, "FORCE ROW LEVEL SECURITY must be set");

    let policy_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_policies
          WHERE schemaname = 'public'
            AND tablename = 'tenant_memory_store'
            AND policyname = 'tenant_isolation'",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("count tenant_isolation policies");
    assert_eq!(
        policy_count, 1,
        "tenant_memory_store needs its tenant_isolation policy"
    );
    let (qual, with_check): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT qual, with_check FROM pg_policies
          WHERE schemaname = 'public'
            AND tablename = 'tenant_memory_store'
            AND policyname = 'tenant_isolation'",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("policy expressions");
    let qual = qual.unwrap_or_default();
    let with_check = with_check.unwrap_or_default();
    assert!(
        qual.contains("app_current_tenant") && with_check.contains("app_current_tenant"),
        "the policy must gate reads and writes on app_current_tenant(): \
         qual={qual:?} with_check={with_check:?}"
    );

    let store_a = Uuid::now_v7();
    let store_b = Uuid::now_v7();
    sqlx::query("INSERT INTO tenant_memory_store (tenant_id, store_id) VALUES ($1, $2), ($3, $4)")
        .bind(a.tenant)
        .bind(store_a)
        .bind(b.tenant)
        .bind(store_b)
        .execute(&db.super_pool)
        .await
        .expect("seed both tenants' store mappings as superuser");

    let mut tx = begin_scoped(&db.runtime, tenant(&a))
        .await
        .expect("scope tenant A");
    assert_eq!(
        tenant_memory_store_tx(&mut tx, tenant(&a))
            .await
            .expect("resolve tenant A's store"),
        Some(store_a)
    );
    assert_eq!(
        tenant_memory_store_tx(&mut tx, tenant(&b))
            .await
            .expect("resolve tenant B's store from A's scope"),
        None,
        "tenant B's mapping is invisible from tenant A's scope"
    );
    let visible: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant_memory_store")
        .fetch_one(&mut *tx)
        .await
        .expect("count visible mappings");
    assert_eq!(visible, 1, "only tenant A's mapping is visible");
    let _ = tx.rollback().await;

    // An unmapped third tenant gives the cross-tenant writes no primary-key conflict, so the
    // refusal can only come from RLS WITH CHECK.
    let c = support::seed_tenant(&db.super_pool, "mem5-store-c").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&a))
        .await
        .expect("scope tenant A");
    let refused = set_tenant_memory_store_tx(&mut tx, tenant(&c), Uuid::now_v7()).await;
    let refused = refused.expect_err("the store-resolve helper cannot write another tenant");
    assert!(
        refused.to_string().contains("row-level security"),
        "the helper's cross-tenant write is denied by RLS: {refused}"
    );
    let _ = tx.rollback().await;

    let mut tx = begin_scoped(&db.runtime, tenant(&a))
        .await
        .expect("scope tenant A");
    let forged =
        sqlx::query("INSERT INTO tenant_memory_store (tenant_id, store_id) VALUES ($1, $2)")
            .bind(c.tenant)
            .bind(Uuid::now_v7())
            .execute(&mut *tx)
            .await;
    let forged = forged.expect_err("a cross-tenant insert must be denied by RLS WITH CHECK");
    assert!(
        forged.to_string().contains("row-level security"),
        "the cross-tenant insert is denied by RLS WITH CHECK: {forged}"
    );
    let _ = tx.rollback().await;
}

/// ENHANCEMENT: the empty-state retirement marker is a derived control row; the read model does
/// not surface it as an ordinary record while the row remains in history.
#[tokio::test]
async fn empty_state_retirement_marker_is_not_surfaced_in_the_read_model() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-marker-read-model").await;
    let fact = remember(&db, &seed, seed.card, "the only fact", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let built = digest(seed.card, &rows).expect("digest");
    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    sqlx::query(
        "INSERT INTO memory_record_exclusion (tenant_id, record_kind, record_id, reason)
         VALUES ($1, 'work_package_memory', $2, 'no longer true')",
    )
    .bind(seed.tenant)
    .bind(fact)
    .execute(&mut *tx)
    .await
    .expect("exclude the fact");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let marker = retire_active_digest_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("retire")
        .expect("an active digest was retired");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let listed = list_records_tx(
        &mut tx,
        tenant(&seed),
        &MemoryRecordFilter {
            card_id: Some(seed.card),
            include_excluded: true,
            ..MemoryRecordFilter::default()
        },
        None,
        50,
    )
    .await
    .expect("list records");
    let ids: Vec<Uuid> = listed.iter().map(|row| row.id).collect();
    assert!(
        !ids.contains(&marker),
        "the empty-state marker is not listed as a record: {ids:?}"
    );
    assert!(ids.contains(&fact), "the excluded fact remains as history");
    assert!(
        ids.contains(&digest_id),
        "the retired digest remains as history"
    );
    let retired_digest = listed
        .iter()
        .find(|row| row.id == digest_id)
        .expect("the retired digest row");
    assert_eq!(
        retired_digest.status, "superseded",
        "the retired digest is superseded by the marker, not active"
    );
    assert_eq!(
        retired_digest.superseded_by, None,
        "superseded_by never points at the hidden marker (record_get on it returns None)"
    );
    assert!(
        get_record_tx(&mut tx, tenant(&seed), marker)
            .await
            .expect("get marker")
            .is_none(),
        "the empty-state marker cannot be read as a record"
    );
    let successors = successors_of_tx(&mut tx, tenant(&seed), digest_id)
        .await
        .expect("successors of the retired digest");
    assert!(
        successors.is_empty(),
        "the empty-state retirement marker is not surfaced as a successor: {successors:?}"
    );
    tx.rollback().await.expect("rollback");

    let stored: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(marker)
    .fetch_one(&db.super_pool)
    .await
    .expect("marker row count");
    assert_eq!(
        stored, 1,
        "the underlying marker row is retained in history"
    );
}

/// MEM: the extreme fallback drops the oldest rows when even their empty digest lines cannot fit
/// the byte cap; the digest records them, stamps only the kept rows, and the prompt still reports
/// the digest as truncated.
#[tokio::test]
async fn digest_extreme_fallback_drops_oldest_rows_and_records_dropped_ids() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-extreme-fallback").await;
    sqlx::query(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, meta, created_at)
         SELECT $1, $2, $3, 'fact', 'agent', 'x', '{}'::jsonb,
                now() - (g || ' seconds')::interval
           FROM generate_series(1, 2400) AS g",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .bind(seed.card)
    .execute(&db.super_pool)
    .await
    .expect("seed 2400 tiny rows");
    let ordered: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind <> 'digest'
          ORDER BY created_at ASC, id ASC",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .fetch_all(&db.super_pool)
    .await
    .expect("ordered row ids");
    assert_eq!(ordered.len(), 2400);

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    assert_eq!(rows.len(), 2400);
    let built = digest(seed.card, &rows).expect("extreme fallback still renders kept rows");
    assert_eq!(built.rows_offered, 2400);
    assert!(built.truncated);
    assert!(built.rows_kept < 2400);
    assert!(!built.dropped_row_ids.is_empty());
    assert_eq!(built.row_ids.len(), built.rows_kept);
    assert_eq!(built.rows_kept + built.dropped_row_ids.len(), 2400);
    let dropped = built.dropped_row_ids.len();
    assert_eq!(
        &built.dropped_row_ids[..],
        &ordered[..dropped],
        "the dropped rows are the oldest, in order"
    );
    assert_eq!(
        &built.row_ids[..],
        &ordered[dropped..],
        "the kept rows are the rest, in order"
    );
    assert!(built.body.len() <= MAX_DIGEST_BYTES);
    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let meta = latest_digest_meta_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("digest meta")
        .expect("the digest is active");
    assert_eq!(meta["truncated"], json!(true));
    assert_eq!(meta["rows_offered"], json!(2400));
    assert_eq!(meta["rows_kept"], json!(built.rows_kept));
    assert_eq!(meta["dropped_row_ids"], json!(built.dropped_row_ids));
    assert_eq!(meta["content_hash"], json!(built.content_hash));

    let unconsolidated: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind <> 'digest'
            AND consolidated_at IS NULL
          ORDER BY created_at ASC, id ASC",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .fetch_all(&db.super_pool)
    .await
    .expect("unconsolidated ids");
    assert_eq!(
        unconsolidated, built.dropped_row_ids,
        "the dropped rows stay unstamped"
    );
    let stamped: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind <> 'digest'
            AND consolidated_at IS NOT NULL",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .fetch_one(&db.super_pool)
    .await
    .expect("stamped count");
    assert_eq!(stamped, built.rows_kept as i64);

    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            kinds: Vec::new(),
            limit: 100,
            include_digest: true,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("prompt selection");
    let digest_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(digest_id))
        .unwrap_or_else(|| panic!("digest entry present: {:?}", selection.entries));
    assert_eq!(digest_entry["decision"], "included");
    assert_eq!(digest_entry["code"], "digest");
    assert_eq!(digest_entry["truncated"], json!(true));
    assert_eq!(digest_entry["metadata"]["truncated"], json!(true));
    tx.rollback().await.expect("rollback");
}

/// MEM: an active digest whose content_hash no longer matches the (now empty) active set is
/// rejected as digest_stale, even when include_digest is false, and no stale active lines leak.
#[tokio::test]
async fn prompt_selection_rejects_an_active_digest_when_no_active_rows_remain() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-digest-no-active").await;
    let fact = remember(&db, &seed, seed.card, "the only fact", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let built = digest(seed.card, &rows).expect("digest");
    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    tx.commit().await.expect("commit");

    // Control: while the fact is active the digest is selected.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![digest_id],
        "control: the matching digest is selected"
    );
    tx.commit().await.expect("commit");

    // Exclude the fact without retiring or excluding the digest.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    exclude_record_tx(&mut tx, tenant(&seed), fact, "no longer true", None)
        .await
        .expect("exclude the fact");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection with no active rows");
    assert!(
        selection.lines.is_empty(),
        "no active rows and a rejected digest yield no lines: {:?}",
        selection.lines
    );
    let stale = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(digest_id))
        .unwrap_or_else(|| panic!("stale digest entry present: {:?}", selection.entries));
    assert_eq!(stale["decision"], "excluded");
    assert_eq!(stale["code"], "digest_stale");
    assert_eq!(stale["reason"], "digest_stale");

    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            include_digest: false,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("prompt selection with the digest disabled");
    assert!(selection.lines.is_empty());
    let stale = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(digest_id))
        .unwrap_or_else(|| panic!("stale digest entry present: {:?}", selection.entries));
    assert_eq!(stale["decision"], "excluded");
    assert_eq!(
        stale["code"], "digest_stale",
        "a rejected digest is digest_stale, never digest_disabled"
    );
    assert_eq!(stale["reason"], "digest_stale");
    tx.rollback().await.expect("rollback");
}

/// MEM: once a new row makes the digest stale, re-enabling include_digest still reports
/// digest_stale (never digest_disabled) and returns every active row instead.
#[tokio::test]
async fn prompt_selection_re_enabling_the_digest_after_a_new_row_reports_digest_stale() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-digest-reenable-stale").await;
    let alpha = remember(&db, &seed, seed.card, "alpha fact", None).await;
    let beta = remember(&db, &seed, seed.card, "beta fact", None).await;
    let base = Utc::now();
    set_created_at(&db, &seed, alpha, base - Duration::minutes(2)).await;
    set_created_at(&db, &seed, beta, base - Duration::minutes(1)).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let built = digest(seed.card, &rows).expect("digest");
    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    tx.commit().await.expect("commit");

    // The valid digest disabled: consolidated active rows are returned and the digest is
    // recorded as digest_disabled.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            include_digest: false,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("prompt selection with the digest disabled");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![alpha, beta],
        "the consolidated active rows are returned when the valid digest is disabled"
    );
    let disabled = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(digest_id))
        .unwrap_or_else(|| panic!("digest entry present: {:?}", selection.entries));
    assert_eq!(disabled["decision"], "excluded");
    assert_eq!(disabled["code"], "digest_disabled");
    assert_eq!(disabled["reason"], "digest_disabled");
    tx.commit().await.expect("commit");

    // A new un-consolidated row changes the active hash so the digest is stale.
    let gamma = remember(&db, &seed, seed.card, "gamma fact", None).await;
    set_created_at(&db, &seed, gamma, base - Duration::seconds(30)).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection after a new row");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>(),
        vec!["alpha fact", "beta fact", "gamma fact"],
        "all active rows oldest first; the stale digest is omitted"
    );
    assert!(
        selection.lines.iter().all(|line| line.id != digest_id),
        "the stale digest is not selected: {:?}",
        selection.lines
    );
    let stale = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(digest_id))
        .unwrap_or_else(|| panic!("stale digest entry present: {:?}", selection.entries));
    assert_eq!(stale["decision"], "excluded");
    assert_eq!(stale["code"], "digest_stale");
    assert_eq!(stale["reason"], "digest_stale");

    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            include_digest: false,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("prompt selection with the digest disabled after a new row");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>(),
        vec!["alpha fact", "beta fact", "gamma fact"]
    );
    let stale = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(digest_id))
        .unwrap_or_else(|| panic!("stale digest entry present: {:?}", selection.entries));
    assert_eq!(stale["decision"], "excluded");
    assert_eq!(stale["code"], "digest_stale");
    assert_eq!(stale["reason"], "digest_stale");
    assert!(
        selection
            .entries
            .iter()
            .all(|entry| entry["code"] != "digest_disabled"),
        "a stale digest is never reported as digest_disabled: {:?}",
        selection.entries
    );
    tx.rollback().await.expect("rollback");
}

/// MEM: a successor makes the previous digest's content_hash stale; the selection reports
/// digest_stale and serves the successor until a rebuild supersedes the old digest.
#[tokio::test]
async fn a_successor_makes_the_previous_digest_hash_stale_until_a_rebuild() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-successor-stale-digest").await;
    let alpha = remember(&db, &seed, seed.card, "alpha fact", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let built = digest(seed.card, &rows).expect("digest");
    let old_digest = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    tx.commit().await.expect("commit");

    // Control: alpha plus a matching digest selects the digest.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![old_digest],
        "control: alpha plus the matching digest selects the digest"
    );
    tx.commit().await.expect("commit");

    let successor = remember(&db, &seed, seed.card, "alpha corrected", Some(alpha)).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection after supersession");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![successor],
        "the live successor replaces the stale digest"
    );
    let stale = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(old_digest))
        .unwrap_or_else(|| panic!("stale digest entry present: {:?}", selection.entries));
    assert_eq!(stale["decision"], "excluded");
    assert_eq!(stale["code"], "digest_stale");
    assert_eq!(stale["reason"], "digest_stale");
    tx.commit().await.expect("commit");

    // Rebuild from the canonical active selector: only the successor is active.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    assert_eq!(
        rows.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![successor],
        "only the successor is active for the rebuild"
    );
    let rebuilt = digest(seed.card, &rows).expect("rebuilt digest");
    let new_digest = write_digest_tx(&mut tx, tenant(&seed), seed.card, &rebuilt)
        .await
        .expect("write rebuilt digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection after rebuild");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![new_digest],
        "the rebuilt digest replaces the consolidated successor"
    );
    let supersedes: Option<Uuid> = sqlx::query_scalar(
        "SELECT supersedes_id FROM work_package_memory WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(new_digest)
    .fetch_one(&db.super_pool)
    .await
    .expect("read supersedes_id");
    assert_eq!(
        supersedes,
        Some(old_digest),
        "the rebuilt digest supersedes the previous leaf"
    );
    let old_row = get_record_tx(&mut tx, tenant(&seed), old_digest)
        .await
        .expect("old digest")
        .expect("old digest exists");
    assert_eq!(old_row.status, "superseded");
    assert_eq!(old_row.superseded_by, Some(new_digest));
    tx.rollback().await.expect("rollback");
}

/// MEM: the shared active predicate's validity window is inclusive at valid_from and exclusive
/// at valid_until; a legacy row with NULL validity columns stays active.
#[tokio::test]
async fn validity_window_boundaries_are_inclusive_start_exclusive_end() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-validity-boundary").await;
    let base = chrono::DateTime::from_timestamp(Utc::now().timestamp(), 0)
        .expect("a whole-second timestamp");
    let valid_from = base - Duration::minutes(10);
    let valid_until = base + Duration::minutes(10);
    let windowed = remember(&db, &seed, seed.card, "windowed fact", None).await;
    let legacy: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, valid_from, valid_until)
         VALUES ($1, $2, $3, 'fact', 'agent', 'legacy fact', NULL, NULL)
         RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .bind(seed.card)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a legacy row with NULL validity");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let updated = expire_record_tx(
        &mut tx,
        tenant(&seed),
        windowed,
        valid_until,
        Some(valid_from),
        "boundary window",
    )
    .await
    .expect("set the validity window");
    assert_eq!(updated.valid_from, valid_from);
    assert_eq!(updated.valid_until, Some(valid_until));
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let at_start = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, valid_from)
        .await
        .expect("active rows at valid_from");
    let mut at_start_ids: Vec<Uuid> = at_start.iter().map(|row| row.id).collect();
    at_start_ids.sort();
    let mut expected_at_start = vec![windowed, legacy];
    expected_at_start.sort();
    assert_eq!(
        at_start_ids, expected_at_start,
        "as_of == valid_from is active (inclusive start), and the NULL-window row is active"
    );
    let at_end = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, valid_until)
        .await
        .expect("active rows at valid_until");
    assert_eq!(
        at_end.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![legacy],
        "as_of == valid_until is inactive (exclusive end); the NULL-window row stays active"
    );
    let start_status = get_record_as_of_tx(&mut tx, tenant(&seed), windowed, valid_from)
        .await
        .expect("read windowed at valid_from")
        .expect("windowed row exists");
    assert_eq!(start_status.status, "active");
    let end_status = get_record_as_of_tx(&mut tx, tenant(&seed), windowed, valid_until)
        .await
        .expect("read windowed at valid_until")
        .expect("windowed row exists");
    assert_eq!(end_status.status, "expired");
    let legacy_status = get_record_as_of_tx(&mut tx, tenant(&seed), legacy, valid_until)
        .await
        .expect("read legacy at valid_until")
        .expect("legacy row exists");
    assert_eq!(
        legacy_status.status, "active",
        "NULL valid_from/valid_until stays active at every as_of"
    );
    assert_eq!(legacy_status.valid_until, None);
    tx.rollback().await.expect("rollback");
}

/// MEM: supersession is independent of the successor's validity — an expired successor still
/// keeps the original row out of hot recall and consolidation.
#[tokio::test]
async fn superseded_row_with_an_expired_successor_still_leaves_hot_and_consolidation() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-expired-successor").await;
    let original = remember(&db, &seed, seed.card, "original fact", None).await;
    let successor = remember(&db, &seed, seed.card, "successor fact", Some(original)).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let expired = expire_record_tx(
        &mut tx,
        tenant(&seed),
        successor,
        Utc::now() - Duration::hours(1),
        None,
        "successor expired",
    )
    .await
    .expect("expire the successor");
    assert_eq!(expired.status, "expired");

    let hot = hot_for_card_tx(&mut tx, tenant(&seed), seed.card, 50)
        .await
        .expect("hot rows");
    assert!(
        hot.is_empty(),
        "the original stays out of hot even though its successor expired: {hot:?}"
    );
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    assert!(
        rows.is_empty(),
        "supersession is independent of successor validity: {rows:?}"
    );
    let original_row = get_record_tx(&mut tx, tenant(&seed), original)
        .await
        .expect("read original")
        .expect("original exists");
    assert_eq!(original_row.status, "superseded");
    tx.rollback().await.expect("rollback");
}

/// MEM: a second consolidation over the cumulative active set drops a row excluded after the
/// first digest was written.
#[tokio::test]
async fn second_consolidation_drops_an_excluded_row_from_the_cumulative_digest() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-second-digest-excluded").await;
    let alpha = remember(&db, &seed, seed.card, "alpha fact", None).await;
    let beta = remember(&db, &seed, seed.card, "beta fact", None).await;
    let base = Utc::now();
    set_created_at(&db, &seed, alpha, base - Duration::minutes(2)).await;
    set_created_at(&db, &seed, beta, base - Duration::minutes(1)).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let first_rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("first rows");
    assert_eq!(first_rows.len(), 2);
    let first_digest = digest(seed.card, &first_rows).expect("first digest");
    let first_digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &first_digest)
        .await
        .expect("write first digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    exclude_record_tx(&mut tx, tenant(&seed), alpha, "withdrawn", None)
        .await
        .expect("exclude alpha");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let second_rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("second rows");
    assert_eq!(
        second_rows.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![beta],
        "the excluded row is not active for the second digest"
    );
    let second_digest = digest(seed.card, &second_rows).expect("second digest");
    assert_eq!(second_digest.rows_offered, 1);
    assert_eq!(second_digest.rows_kept, 1);
    assert_eq!(second_digest.row_ids, vec![beta]);
    assert!(second_digest.body.contains("beta fact"));
    assert!(
        !second_digest.body.contains("alpha fact"),
        "the excluded row is dropped from the cumulative digest"
    );
    let second_digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &second_digest)
        .await
        .expect("write second digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let first_row = get_record_tx(&mut tx, tenant(&seed), first_digest_id)
        .await
        .expect("read first digest")
        .expect("first digest exists");
    assert_eq!(first_row.status, "superseded");
    assert_eq!(first_row.superseded_by, Some(second_digest_id));
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector::default(),
    )
    .await
    .expect("prompt selection");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![second_digest_id]
    );
    tx.rollback().await.expect("rollback");
}

/// MEM: under the byte cap a short row is rendered verbatim while only the long row is shortened
/// and carries the truncation marker.
#[tokio::test]
async fn truncation_keeps_a_short_row_intact_and_marks_only_the_long_row() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-truncate-selective").await;
    let base = Utc::now();
    let short = remember(&db, &seed, seed.card, "short fact", None).await;
    let big = "😀".repeat(MAX_BODY_CHARS);
    let long = remember(&db, &seed, seed.card, &big, None).await;
    set_created_at(&db, &seed, short, base - Duration::minutes(2)).await;
    set_created_at(&db, &seed, long, base - Duration::minutes(1)).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    assert_eq!(
        rows.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![short, long]
    );
    let built = digest(seed.card, &rows).expect("digest");
    tx.rollback().await.expect("rollback");

    assert!(built.truncated);
    assert_eq!(built.rows_offered, 2);
    assert_eq!(built.rows_kept, 2);
    assert!(built.dropped_row_ids.is_empty());
    assert_eq!(built.row_ids, vec![short, long]);
    assert!(built.body.len() <= MAX_DIGEST_BYTES);
    assert_eq!(built.body.matches(TRUNCATION_MARKER).count(), 1);
    let lines: Vec<&str> = built.body.lines().collect();
    assert_eq!(lines.len(), 3, "header plus two rows");
    assert_eq!(
        lines[1], "- [fact/agent] short fact",
        "the short body is kept verbatim"
    );
    assert!(!lines[1].contains(TRUNCATION_MARKER));
    assert!(lines[2].starts_with("- [fact/agent] "));
    assert!(
        lines[2].ends_with(TRUNCATION_MARKER),
        "only the long row is marked: {}...",
        lines[2].chars().take(40).collect::<String>()
    );
}

/// MEM-7: `client_key` is scoped per tenant — reusing a key in another tenant creates that
/// tenant's own row — and a replay with surrounding whitespace normalises to the existing row.
#[tokio::test]
async fn a_client_key_is_tenant_scoped_and_trimmed_on_replay() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-7-client-key-tenant-a").await;
    let other = support::seed_tenant(&db.super_pool, "mem-7-client-key-tenant-b").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope a");
    let first = insert_memory_with_outcome_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: seed.card,
            run_id: None,
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "tenant a facts",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({}),
            client_key: Some("remember-once-1"),
        },
    )
    .await
    .expect("insert in tenant a");
    assert!(first.created);
    tx.commit().await.expect("commit a");

    let mut tx = begin_scoped(&db.runtime, tenant(&other))
        .await
        .expect("scope b");
    let second = insert_memory_with_outcome_tx(
        &mut tx,
        tenant(&other),
        &NewMemory {
            card_id: other.card,
            run_id: None,
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "tenant b facts",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({}),
            client_key: Some("remember-once-1"),
        },
    )
    .await
    .expect("same client_key in another tenant creates a new row");
    assert!(second.created, "another tenant's key is a fresh row");
    assert_ne!(second.record.id, first.record.id);
    assert_eq!(second.record.card_id, other.card);
    assert_eq!(second.record.project_id, other.project);
    tx.commit().await.expect("commit b");

    let counts: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT tenant_id, count(*) FROM work_package_memory
          WHERE client_key = 'remember-once-1' GROUP BY tenant_id ORDER BY tenant_id",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("count client_key rows per tenant");
    assert_eq!(counts.len(), 2, "each tenant owns one row: {counts:?}");
    assert!(counts.iter().all(|(_, count)| *count == 1));

    // A replay with surrounding whitespace normalises to the stored key and returns the row.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope a replay");
    let replay = insert_memory_with_outcome_tx(
        &mut tx,
        tenant(&seed),
        &NewMemory {
            card_id: seed.card,
            run_id: None,
            capability_id: None,
            kind: MemoryKind::Fact,
            source: MemorySource::Agent,
            body: "tenant a retry",
            supersedes_id: None,
            supersedes_reason: None,
            meta: json!({}),
            client_key: Some("  remember-once-1  "),
        },
    )
    .await
    .expect("whitespace-normalised replay");
    assert!(
        !replay.created,
        "a normalised replay is an idempotent repeat"
    );
    assert_eq!(replay.record.id, first.record.id);
    tx.commit().await.expect("commit replay");

    let stored_key: String = sqlx::query_scalar(
        "SELECT client_key FROM work_package_memory WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(first.record.id)
    .fetch_one(&db.super_pool)
    .await
    .expect("stored client_key");
    assert_eq!(stored_key, "remember-once-1");
}

/// An extreme-fallback digest drops the oldest rows from its rendered body while its
/// `content_hash` still covers every active row. A dropped row that an earlier digest had
/// already stamped must still surface as a hot prompt row (and be decided in the manifest),
/// while the kept rows stay suppressed so they are not duplicated next to the digest.
#[tokio::test]
async fn extreme_fallback_digest_surfaces_previously_stamped_dropped_rows() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-extreme-fallback-stamped").await;

    // First generation: 100 old rows, consolidated once so every row carries a stamp.
    sqlx::query(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, meta, created_at)
         SELECT $1, $2, $3, 'fact', 'agent', 'old fact ' || g, '{}'::jsonb,
                now() - interval '10 days' + (g || ' milliseconds')::interval
           FROM generate_series(1, 100) AS g",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .bind(seed.card)
    .execute(&db.super_pool)
    .await
    .expect("seed old rows");
    let old_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind <> 'digest'
          ORDER BY created_at ASC, id ASC",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .fetch_all(&db.super_pool)
    .await
    .expect("old row ids");
    assert_eq!(old_ids.len(), 100);

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let first_rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("first active rows");
    assert_eq!(first_rows.len(), 100);
    let first_digest = digest(seed.card, &first_rows).expect("first digest");
    write_digest_tx(&mut tx, tenant(&seed), seed.card, &first_digest)
        .await
        .expect("write first digest");
    tx.commit().await.expect("commit");
    let first_stamped: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind <> 'digest'
            AND consolidated_at IS NOT NULL",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .fetch_one(&db.super_pool)
    .await
    .expect("count first-generation stamps");
    assert_eq!(first_stamped, 100, "the first digest stamps its rows");

    // Second generation: enough newer rows that the old stamped rows fall into the extreme
    // fallback's dropped oldest prefix while the digest hash still covers them.
    sqlx::query(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, meta, created_at)
         SELECT $1, $2, $3, 'fact', 'agent', 'new fact ' || g, '{}'::jsonb,
                now() - (g || ' seconds')::interval
           FROM generate_series(1, 2400) AS g",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .bind(seed.card)
    .execute(&db.super_pool)
    .await
    .expect("seed newer rows");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("second active rows");
    assert_eq!(rows.len(), 2500);
    let built = digest(seed.card, &rows).expect("second digest");
    assert!(built.truncated);
    assert!(built.dropped_row_ids.len() > old_ids.len());
    assert_eq!(
        &built.dropped_row_ids[..old_ids.len()],
        &old_ids[..],
        "the oldest previously stamped rows are dropped from the body"
    );
    assert!(
        old_ids.iter().all(|id| !built.row_ids.contains(id)),
        "dropped rows are not in row_ids"
    );
    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write second digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let meta = latest_digest_meta_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("digest meta")
        .expect("the second digest is active");
    assert_eq!(meta["row_ids"], json!(built.row_ids));
    assert_eq!(meta["dropped_row_ids"], json!(built.dropped_row_ids));
    let still_stamped: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2
            AND id = ANY($3) AND consolidated_at IS NOT NULL
          ORDER BY created_at ASC, id ASC",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .bind(&old_ids)
    .fetch_all(&mut *tx)
    .await
    .expect("old rows keep their earlier stamps");
    assert_eq!(still_stamped, old_ids);

    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            kinds: Vec::new(),
            limit: 300,
            include_digest: true,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("prompt selection");
    let mut expected_ids = built.dropped_row_ids.clone();
    expected_ids.push(digest_id);
    let selected_ids: Vec<Uuid> = selection.lines.iter().map(|line| line.id).collect();
    assert_eq!(
        selected_ids, expected_ids,
        "dropped active rows surface as hot rows and the kept rows stay in the digest body only"
    );
    assert!(
        selection
            .lines
            .iter()
            .all(|line| !built.row_ids.contains(&line.id)),
        "no kept digest row is duplicated as a hot line"
    );
    let included_hot = selection
        .entries
        .iter()
        .filter(|entry| entry["decision"] == "included" && entry["code"] == "selected")
        .count();
    assert_eq!(
        included_hot,
        built.dropped_row_ids.len(),
        "every dropped row has one included manifest entry: {:?}",
        selection.entries
    );
    for id in &old_ids {
        let entry = selection
            .entries
            .iter()
            .find(|entry| entry["id"] == json!(id))
            .unwrap_or_else(|| {
                panic!(
                    "dropped row {id} has a manifest entry: {:?}",
                    selection.entries
                )
            });
        assert_eq!(entry["decision"], "included");
        assert_eq!(entry["code"], "selected");
        assert_eq!(entry["reason"], "selected");
    }
    let digest_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(digest_id))
        .unwrap_or_else(|| panic!("digest entry present: {:?}", selection.entries));
    assert_eq!(digest_entry["decision"], "included");
    assert_eq!(digest_entry["code"], "digest");
    assert_eq!(digest_entry["truncated"], json!(true));

    // With a limit smaller than the dropped-row count, the non-covered dropped rows could fill
    // the limit and displace the digest and the newer kept rows; the selection instead chooses
    // the newest active rows directly and reports the digest truncated.
    let small_limit: i64 = 50;
    assert!(
        built.dropped_row_ids.len() > small_limit as usize,
        "the fixture drops more rows than the small limit: {}",
        built.dropped_row_ids.len()
    );
    let selection = select_for_prompt_with_manifest_tx(
        &mut tx,
        tenant(&seed),
        seed.card,
        &MemorySelector {
            kinds: Vec::new(),
            limit: u32::try_from(small_limit).expect("small limit fits u32"),
            include_digest: true,
            ..MemorySelector::default()
        },
    )
    .await
    .expect("prompt selection with a small limit");
    assert_eq!(
        selection.lines.len(),
        small_limit as usize,
        "the selection is bounded by the limit: {:?}",
        selection.lines
    );
    let selected_ids: Vec<Uuid> = selection.lines.iter().map(|line| line.id).collect();
    assert!(
        selected_ids
            .iter()
            .all(|id| !built.dropped_row_ids.contains(id)),
        "the newest active (kept) rows are selected, never the older dropped rows: {selected_ids:?}"
    );
    assert!(
        !selected_ids.contains(&digest_id),
        "the digest is truncated, not selected among the lines"
    );
    let small_digest_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(digest_id))
        .unwrap_or_else(|| {
            panic!(
                "the truncated digest has a manifest entry: {:?}",
                selection.entries
            )
        });
    assert_eq!(small_digest_entry["decision"], "truncated");
    assert_eq!(small_digest_entry["code"], "memory_limit");
    tx.rollback().await.expect("rollback");
}

/// A derived digest row cannot be expired through the record lifecycle: the store refuses it
/// with the typed `DerivedDigest` error and leaves the digest active.
#[tokio::test]
async fn expiring_a_derived_digest_is_refused() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-expire-digest-refused").await;
    remember(&db, &seed, seed.card, "fact to digest", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let built = digest(seed.card, &rows).expect("digest");
    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    let refused = expire_record_tx(
        &mut tx,
        tenant(&seed),
        digest_id,
        Utc::now() - Duration::hours(1),
        None,
        "cannot expire a derived digest",
    )
    .await;
    match refused {
        Err(MemoryRecordError::DerivedDigest(id)) => assert_eq!(id, digest_id),
        other => panic!("a derived digest must be refused with DerivedDigest, got {other:?}"),
    }
    let row = get_record_tx(&mut tx, tenant(&seed), digest_id)
        .await
        .expect("read digest")
        .expect("digest exists");
    assert_eq!(row.status, "active");
    assert_eq!(row.valid_until, None);
    tx.rollback().await.expect("rollback");
}

/// A derived digest row cannot be excluded through the record lifecycle either: the store
/// refuses it with the typed `DerivedDigest` error and writes no exclusion row.
#[tokio::test]
async fn excluding_a_derived_digest_is_refused() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-exclude-digest-refused").await;
    remember(&db, &seed, seed.card, "fact to digest", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let built = digest(seed.card, &rows).expect("digest");
    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    let refused = exclude_record_tx(
        &mut tx,
        tenant(&seed),
        digest_id,
        "cannot exclude a derived digest",
        None,
    )
    .await;
    match refused {
        Err(MemoryRecordError::DerivedDigest(id)) => assert_eq!(id, digest_id),
        other => panic!("a derived digest must be refused with DerivedDigest, got {other:?}"),
    }
    let exclusions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM memory_record_exclusion
          WHERE tenant_id = $1 AND record_kind = 'work_package_memory' AND record_id = $2",
    )
    .bind(tenant(&seed).as_uuid())
    .bind(digest_id)
    .fetch_one(&mut *tx)
    .await
    .expect("count exclusions");
    assert_eq!(exclusions, 0, "no exclusion row is written for a digest");
    tx.rollback().await.expect("rollback");
}

/// A fresh row's first retroactive expiry clamps `valid_from` to `valid_until` (the empty
/// `[T, T)` window, reported `expired`) instead of storing an inverted window; a second expiry
/// that omits `valid_from` with an earlier `valid_until` is refused.
#[tokio::test]
async fn first_retroactive_expire_clamps_the_start_and_a_second_earlier_expire_is_refused() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-retroactive-expire").await;
    let fact = remember(&db, &seed, seed.card, "expired in the past", None).await;
    let base = chrono::DateTime::from_timestamp(Utc::now().timestamp(), 0)
        .expect("a whole-second timestamp");
    let first_until = base - Duration::hours(1);

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let updated = expire_record_tx(
        &mut tx,
        tenant(&seed),
        fact,
        first_until,
        None,
        "retroactive expiry",
    )
    .await
    .expect("first retroactive expiry");
    assert_eq!(updated.valid_until, Some(first_until));
    assert_eq!(
        updated.valid_from, first_until,
        "the fresh row's start is clamped to the new end"
    );
    assert!(updated.valid_from <= first_until);
    assert_eq!(updated.status, "expired");

    let earlier_until = first_until - Duration::minutes(1);
    let refused = expire_record_tx(
        &mut tx,
        tenant(&seed),
        fact,
        earlier_until,
        None,
        "earlier expiry without a start",
    )
    .await;
    match refused {
        Err(MemoryRecordError::InvalidValidityWindow(id)) => assert_eq!(id, fact),
        other => panic!("an earlier second expiry must be refused, got {other:?}"),
    }
    tx.rollback().await.expect("rollback");
}

/// The digest write uses one `written_at` instant: the digest row's `created_at`,
/// `valid_from` and `consolidated_at` agree, and every newly stamped row's `consolidated_at`
/// matches it rather than SQL `now()` at transaction start.
#[tokio::test]
async fn digest_write_timestamps_share_the_written_at_instant() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-digest-written-at").await;
    remember(&db, &seed, seed.card, "first fact", None).await;
    remember(&db, &seed, seed.card, "second fact", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let before = Utc::now();
    // `before` is taken after the transaction starts, so SQL `now()` (transaction start) is
    // `<= before`. Delay inside the transaction so the write-time stamps are strictly newer
    // than `before`; only a write-time timestamp is `> before`.
    sqlx::query("SELECT pg_sleep(0.05)")
        .execute(&mut *tx)
        .await
        .expect("delay inside the transaction");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    assert_eq!(rows.len(), 2);
    let built = digest(seed.card, &rows).expect("digest");
    let digest_id = write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    tx.commit().await.expect("commit");

    let (created_at, consolidated_at, valid_from): (
        chrono::DateTime<Utc>,
        Option<chrono::DateTime<Utc>>,
        Option<chrono::DateTime<Utc>>,
    ) = sqlx::query_as(
        "SELECT created_at, consolidated_at, valid_from
           FROM work_package_memory
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(digest_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("digest timestamps");
    assert!(
        created_at > before,
        "the digest created_at is the write instant, not the transaction start: {created_at} <= {before}"
    );
    assert_eq!(valid_from, Some(created_at));
    assert_eq!(
        consolidated_at,
        Some(created_at),
        "the digest row's consolidated_at equals its created_at"
    );
    assert!(
        valid_from.expect("valid_from is set") > before,
        "the digest valid_from is the write instant"
    );
    assert!(
        consolidated_at.expect("consolidated_at is set") > before,
        "the digest consolidated_at is the write instant"
    );

    let (min_stamped, max_stamped): (Option<chrono::DateTime<Utc>>, Option<chrono::DateTime<Utc>>) =
        sqlx::query_as(
            "SELECT min(consolidated_at), max(consolidated_at)
           FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2
            AND kind <> 'digest' AND id = ANY($3)",
        )
        .bind(seed.tenant)
        .bind(seed.card)
        .bind(&built.row_ids)
        .fetch_one(&db.super_pool)
        .await
        .expect("stamped row timestamps");
    assert!(
        min_stamped.expect("rows are stamped") > before,
        "every stamped row is stamped at the write instant, after `before`"
    );
    assert_eq!(
        min_stamped,
        Some(created_at),
        "no newly stamped row is earlier than the digest created_at"
    );
    assert_eq!(
        max_stamped,
        Some(created_at),
        "every newly stamped row shares the digest written_at instant"
    );
}

/// The empty-state retirement marker's four timestamps (`created_at`, `consolidated_at`,
/// `valid_from` and `valid_until`) share one write instant, not SQL transaction start (`now()`).
#[tokio::test]
async fn retire_active_digest_timestamps_share_the_written_at_instant() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-retire-written-at").await;
    remember(&db, &seed, seed.card, "the only fact", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let rows = active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("active rows");
    let built = digest(seed.card, &rows).expect("digest");
    write_digest_tx(&mut tx, tenant(&seed), seed.card, &built)
        .await
        .expect("write digest");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let before = Utc::now();
    // `before` is taken after the transaction starts, so SQL `now()` (transaction start) is
    // `<= before`. Delay inside the transaction so the write-time stamp is strictly newer than
    // `before`; only a write-time timestamp is `> before`.
    sqlx::query("SELECT pg_sleep(0.05)")
        .execute(&mut *tx)
        .await
        .expect("delay inside the transaction");
    let marker = retire_active_digest_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
        .await
        .expect("retire")
        .expect("an active digest was retired");
    tx.commit().await.expect("commit");

    let (created_at, consolidated_at, valid_from, valid_until): (
        chrono::DateTime<Utc>,
        Option<chrono::DateTime<Utc>>,
        Option<chrono::DateTime<Utc>>,
        Option<chrono::DateTime<Utc>>,
    ) = sqlx::query_as(
        "SELECT created_at, consolidated_at, valid_from, valid_until
           FROM work_package_memory
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(marker)
    .fetch_one(&db.super_pool)
    .await
    .expect("marker timestamps");
    assert!(
        created_at > before,
        "the marker created_at is the write instant, not the transaction start: {created_at} <= {before}"
    );
    assert_eq!(valid_from, Some(created_at));
    assert_eq!(valid_until, Some(created_at));
    assert_eq!(
        consolidated_at,
        Some(created_at),
        "the marker consolidated_at shares the write instant with the other stamps"
    );
}

/// `context_for_card_tx` names only active non-digest rows: superseded, excluded and expired
/// rows are ignored, duplicate runs collapse, and the distinct ids follow the active rows'
/// deterministic `created_at, id` order.
#[tokio::test]
async fn context_for_card_tx_lists_only_active_runs_and_capabilities_in_row_order() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-context-active").await;

    let mut capabilities = Vec::new();
    for index in 1..=6 {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO capability (tenant_id, code, label)
             VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(seed.tenant)
        .bind(format!("context-cap-{index}"))
        .bind(format!("Context capability {index}"))
        .fetch_one(&db.super_pool)
        .await
        .expect("insert capability");
        capabilities.push(id);
    }
    let mut runs = Vec::new();
    for _ in 1..=6 {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, card_id, project_id, status)
             VALUES ($1, $2, $3, 'succeeded') RETURNING id",
        )
        .bind(seed.tenant)
        .bind(seed.card)
        .bind(seed.project)
        .fetch_one(&db.super_pool)
        .await
        .expect("insert run");
        runs.push(id);
    }

    async fn insert_row(
        db: &support::TestDb,
        seed: &support::Seeded,
        body: &str,
        run_id: Uuid,
        capability_id: Uuid,
        supersedes: Option<Uuid>,
        valid_until: Option<chrono::DateTime<Utc>>,
    ) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO work_package_memory
                 (tenant_id, project_id, card_id, run_id, capability_id, kind, source, body,
                  supersedes_id, valid_until)
             VALUES ($1, $2, $3, $4, $5, 'fact', 'agent', $6, $7, $8)
             RETURNING id",
        )
        .bind(seed.tenant)
        .bind(seed.project)
        .bind(seed.card)
        .bind(run_id)
        .bind(capability_id)
        .bind(body)
        .bind(supersedes)
        .bind(valid_until)
        .fetch_one(&db.super_pool)
        .await
        .expect("insert memory row")
    }

    let base = Utc::now();
    let superseded = insert_row(
        &db,
        &seed,
        "superseded context row",
        runs[3],
        capabilities[3],
        None,
        None,
    )
    .await;
    let excluded = insert_row(
        &db,
        &seed,
        "excluded context row",
        runs[4],
        capabilities[4],
        None,
        None,
    )
    .await;
    let active_one = insert_row(
        &db,
        &seed,
        "active context row one",
        runs[0],
        capabilities[0],
        None,
        None,
    )
    .await;
    let active_two = insert_row(
        &db,
        &seed,
        "active context row two",
        runs[1],
        capabilities[1],
        Some(superseded),
        None,
    )
    .await;
    let expired = insert_row(
        &db,
        &seed,
        "expired context row",
        runs[5],
        capabilities[5],
        None,
        Some(base - Duration::minutes(1)),
    )
    .await;
    let active_three = insert_row(
        &db,
        &seed,
        "active context row three with a duplicate run",
        runs[0],
        capabilities[2],
        None,
        None,
    )
    .await;
    set_created_at(&db, &seed, superseded, base - Duration::minutes(60)).await;
    set_created_at(&db, &seed, excluded, base - Duration::minutes(50)).await;
    set_created_at(&db, &seed, active_one, base - Duration::minutes(30)).await;
    set_created_at(&db, &seed, active_two, base - Duration::minutes(20)).await;
    set_created_at(&db, &seed, expired, base - Duration::minutes(15)).await;
    set_created_at(&db, &seed, active_three, base - Duration::minutes(40)).await;
    sqlx::query(
        "INSERT INTO memory_record_exclusion (tenant_id, record_kind, record_id, reason)
         VALUES ($1, 'work_package_memory', $2, 'context test exclusion')",
    )
    .bind(seed.tenant)
    .bind(excluded)
    .execute(&db.super_pool)
    .await
    .expect("exclude the context row");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let context = context_for_card_tx(&mut tx, tenant(&seed), seed.card)
        .await
        .expect("context");
    tx.rollback().await.expect("rollback");

    assert_eq!(context.project_id, seed.project);
    assert_eq!(
        context.run_ids,
        vec![runs[0], runs[1]],
        "only active distinct runs, in active-row created_at, id order"
    );
    assert_eq!(
        context.capability_ids,
        vec![capabilities[2], capabilities[0], capabilities[1]],
        "only active distinct capabilities, in active-row created_at, id order (active_three is earliest)"
    );
}
