//! T10 (#82) P3 — the retro opens one coach card and closes only on its lessons.
//!
//! Inspect & adapt is a cadence event, not a meeting note: one retro card owned by the coach,
//! and a close is refused while any finding it recorded has no `lesson` proposal carrying the
//! evidence refs and the cadence.
//!
//! `cargo test -p conveyor-store --test retro`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_domain::spine::PlanError;
use conveyor_store::begin_scoped;
use conveyor_store::lesson::statement_fingerprint;
use conveyor_store::spine::{self, PlanStoreError};
use serde_json::json;
use uuid::Uuid;

struct Fixture {
    tenant: TenantId,
    programme: Uuid,
    cadence: Uuid,
}

async fn fixture(db: &support::TestDb) -> Fixture {
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, 'Retro') RETURNING id")
            .bind(format!("retro-{}", Uuid::now_v7().simple()))
            .fetch_one(&db.super_pool)
            .await
            .expect("insert the tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("tenant id");
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, 'P') RETURNING id")
            .bind(tenant_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("insert the programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Delivery') RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("PRJ-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Board', 0) RETURNING id",
    )
    .bind(tenant_id)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the board");
    sqlx::query(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Intake', 0, 'intake')",
    )
    .bind(tenant_id)
    .bind(board)
    .execute(&db.super_pool)
    .await
    .expect("insert the intake lane");
    sqlx::query("INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'retro', 'Retro')")
        .bind(tenant_id)
        .execute(&db.super_pool)
        .await
        .expect("insert the card type");
    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'retro', 'PI 1 retro', $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(programme)
    .bind(json!({ "board_id": board, "card_type_code": "retro" }))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the retro cadence");
    Fixture {
        tenant,
        programme,
        cadence,
    }
}

async fn open(db: &support::TestDb, f: &Fixture) -> Uuid {
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let card = spine::open_retro_tx(&mut tx, f.tenant, f.cadence)
        .await
        .expect("open the retro");
    tx.commit().await.expect("commit");
    card
}

async fn findings(db: &support::TestDb, f: &Fixture, rows: serde_json::Value) {
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    spine::record_retro_findings_tx(&mut tx, f.tenant, f.cadence, &rows)
        .await
        .expect("record findings");
    tx.commit().await.expect("commit");
}

async fn lesson(db: &support::TestDb, f: &Fixture, key: &str) -> Uuid {
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let id = spine::propose_lesson_tx(
        &mut tx,
        f.tenant,
        f.programme,
        Some(f.cadence),
        key,
        &format!("lesson for {key}"),
        // T8's rule applies to a retro proposal too: one referenced object is not evidence.
        &json!([{ "run_id": "r-1" }, { "run_id": "r-2" }]),
        &json!({}),
    )
    .await
    .expect("propose a lesson");
    tx.commit().await.expect("commit");
    id
}

async fn close(db: &support::TestDb, f: &Fixture) -> Result<(), PlanStoreError> {
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let outcome = spine::close_retro_tx(&mut tx, f.tenant, f.cadence).await;
    match &outcome {
        Ok(()) => tx.commit().await.expect("commit"),
        Err(_) => tx.rollback().await.expect("rollback"),
    }
    outcome
}

/// Close in a transaction that commits even when `close_retro_tx` returns a Rust-level validation
/// error. Such an error leaves the transaction usable; committing makes any write-before-error
/// regression visible to the assertions instead of hidden by a rollback.
async fn close_committing_error(db: &support::TestDb, f: &Fixture) -> Result<(), PlanStoreError> {
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let outcome = spine::close_retro_tx(&mut tx, f.tenant, f.cadence).await;
    tx.commit().await.expect("commit");
    outcome
}

/// Seed one active job binding for a systemic finding's kata candidate.
async fn active_binding(db: &support::TestDb, tenant: TenantId) -> Uuid {
    let tenant_id = tenant.as_uuid();
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name)
         VALUES ($1, 'retro_delivery', 'Delivery') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed industry");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, family, title, status)
         VALUES ($1, 'retro_kata_job', $2, 'delivery', 'Retro kata job', 'active')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(industry)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed job");
    let release_hash = "d".repeat(64);
    let release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
    )
    .bind(tenant_id)
    .bind(job)
    .bind(&release_hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed release");
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title)
         VALUES ($1, 'retro_kata_process', 'Retro kata process') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed process");
    sqlx::query_scalar(
        "INSERT INTO job_binding
             (tenant_id, job_id, release_id, release_hash, release_snapshot,
              process_id, executor_kind, status)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, 'procedure', 'active') RETURNING id",
    )
    .bind(tenant_id)
    .bind(job)
    .bind(release)
    .bind(&release_hash)
    .bind(process)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed active binding")
}

#[tokio::test]
async fn retro_card_is_the_coachs() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let card = open(&db, &f).await;
    let again = open(&db, &f).await;
    assert_eq!(card, again, "a second open returns the same card");
    let meta: serde_json::Value = sqlx::query_scalar("SELECT meta FROM card WHERE id = $1")
        .bind(card)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the card meta");
    assert_eq!(meta["owner_kind"], "coach", "the card is the coach's");
    let cards: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM card WHERE tenant_id = $1 AND meta->>'cadence_id' = $2",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence.to_string())
    .fetch_one(&db.super_pool)
    .await
    .expect("count retro cards");
    assert_eq!(cards, 1, "exactly one retro card per cadence");
}

#[tokio::test]
async fn every_finding_becomes_a_lesson() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    open(&db, &f).await;
    findings(
        &db,
        &f,
        json!([{ "key": "F1", "text": "the demo slipped" }, { "key": "F2", "text": "review was late" }]),
    )
    .await;
    lesson(&db, &f, "F1").await;
    lesson(&db, &f, "F2").await;

    close(&db, &f).await.expect("every finding has its lesson");
    let rows: Vec<(String, String, serde_json::Value)> = sqlx::query_as(
        "SELECT state, finding_key, evidence FROM lesson WHERE tenant_id = $1 AND cadence_id = $2
          ORDER BY finding_key",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the lessons");
    assert_eq!(rows.len(), 2);
    for (state, _key, evidence) in &rows {
        assert_eq!(state, "proposed", "a lesson starts proposed");
        assert!(
            !evidence.as_array().unwrap_or(&vec![]).is_empty(),
            "the lesson carries its evidence refs"
        );
    }
}

#[tokio::test]
async fn retro_cannot_close_without_lessons() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    open(&db, &f).await;
    findings(
        &db,
        &f,
        json!([{ "key": "F1", "text": "one" }, { "key": "F2", "text": "two" }]),
    )
    .await;
    lesson(&db, &f, "F1").await;

    match close_committing_error(&db, &f).await {
        Err(PlanStoreError::Illegal(PlanError::RetroFindingWithoutLesson(key))) => {
            assert_eq!(key, "F2", "the refusal names the finding without a lesson")
        }
        other => panic!("expected the F2 refusal, got {other:?}"),
    }
    let closed: bool = sqlx::query_scalar(
        "SELECT coalesce((meta->>'retro_closed')::boolean, false) FROM card
          WHERE tenant_id = $1 AND meta->>'cadence_id' = $2 LIMIT 1",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence.to_string())
    .fetch_one(&db.super_pool)
    .await
    .expect("read the card");
    assert!(!closed, "the refused close wrote nothing");
}

/// v1-p82-6 — a lesson is evidence first: an empty (or absent) evidence array is refused.
#[tokio::test]
async fn a_lesson_needs_evidence() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    for empty in [json!([]), json!(null)] {
        let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
        let refused = spine::propose_lesson_tx(
            &mut tx,
            f.tenant,
            f.programme,
            Some(f.cadence),
            "F1",
            "a lesson",
            &empty,
            &json!({}),
        )
        .await;
        tx.rollback().await.expect("rollback");
        assert!(
            matches!(
                refused,
                Err(PlanStoreError::Illegal(PlanError::LessonEvidenceMissing))
            ),
            "{empty} is not evidence: {refused:?}"
        );
    }
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1")
        .bind(f.tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count the lessons");
    assert_eq!(rows, 0, "the refusal wrote nothing");
}

/// MEM-8 — retro evidence counts distinct anchors: two refs to one card are one reference, not
/// two; distinct anchors store the count the close measured.
#[tokio::test]
async fn close_retro_counts_distinct_evidence_anchors() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    open(&db, &f).await;

    let same = Uuid::now_v7();
    findings(
        &db,
        &f,
        json!([{
            "key": "F1",
            "statement": "the same card is cited twice",
            "evidence": [{"card_id": same}, {"card_id": same}],
        }]),
    )
    .await;
    let refused = close_committing_error(&db, &f).await;
    assert!(
        matches!(refused, Err(PlanStoreError::Conflict { .. })),
        "one distinct anchor is not a lesson: {refused:?}"
    );
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1")
        .bind(f.tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count the lessons");
    assert_eq!(rows, 0, "a refused close stores no lesson");

    // The same rule holds for string refs: a duplicate note is one referenced object.
    findings(
        &db,
        &f,
        json!([{
            "key": "F1",
            "statement": "the same note is cited twice",
            "evidence": ["retro:note-1", "retro:note-1"],
        }]),
    )
    .await;
    let refused = close_committing_error(&db, &f).await;
    assert!(
        matches!(refused, Err(PlanStoreError::Conflict { .. })),
        "a duplicate string ref is one anchor: {refused:?}"
    );

    // Two distinct anchors store the measured count of two.
    findings(
        &db,
        &f,
        json!([{
            "key": "F1",
            "statement": "two distinct anchors are evidence",
            "evidence": ["retro:note-1", "retro:note-2"],
        }]),
    )
    .await;
    close(&db, &f).await.expect("two distinct anchors close");
    let independent_count: i32 = sqlx::query_scalar(
        "SELECT independent_count FROM lesson
          WHERE tenant_id = $1 AND cadence_id = $2 AND finding_key = 'F1'",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence)
    .fetch_one(&db.super_pool)
    .await
    .expect("the closed lesson's independent count");
    assert_eq!(independent_count, 2);
}

/// An incomplete finding is refused even when an unrelated lesson elsewhere in the tenant
/// carries the same statement (and therefore the same fingerprint): completeness is validated
/// before the tenant-wide fingerprint lookup.
#[tokio::test]
async fn an_incomplete_finding_is_not_skipped_by_an_unrelated_tenant_lesson() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    open(&db, &f).await;

    let statement = "the same statement exists in another cadence";
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    sqlx::query(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, source, \
                             fingerprint) \
         VALUES ($1, $2, $3, 2, 'propose', $4)",
    )
    .bind(f.tenant.as_uuid())
    .bind(statement)
    .bind(json!(["retro:a", "retro:b"]))
    .bind(statement_fingerprint(statement))
    .execute(&mut *tx)
    .await
    .expect("seed an unrelated tenant lesson");
    tx.commit().await.expect("commit");

    findings(&db, &f, json!([{"key": "F1", "statement": statement}])).await;
    match close_committing_error(&db, &f).await {
        Err(PlanStoreError::Illegal(PlanError::RetroFindingIncomplete(key))) => {
            assert_eq!(key, "F1", "the refusal names the incomplete finding");
        }
        other => panic!("expected the incomplete-finding refusal, got {other:?}"),
    }
    let closed: bool = sqlx::query_scalar(
        "SELECT coalesce((meta->>'retro_closed')::boolean, false) FROM card
          WHERE tenant_id = $1 AND meta->>'cadence_id' = $2 LIMIT 1",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence.to_string())
    .fetch_one(&db.super_pool)
    .await
    .expect("read the card");
    assert!(!closed, "the refused close wrote nothing");
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
            .bind(f.tenant.as_uuid())
            .bind(f.cadence)
            .fetch_one(&db.super_pool)
            .await
            .expect("count the cadence lessons");
    assert_eq!(rows, 0, "the refused close wrote no lesson in the cadence");
}

/// MEM-8 — a pre-upgrade blank-key lesson (finding_key = '', whether or not it carries a
/// fingerprint) is matched by its statement, so re-closing a retro inserts no duplicate lesson.
#[tokio::test]
async fn a_blank_key_lesson_prevents_a_duplicate_on_retro_close() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    open(&db, &f).await;

    let pre_upgrade_statement = "pre-upgrade keyless statement";
    let propose_statement = "propose-style keyless statement";
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    sqlx::query(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement,
                             evidence, independent_count, source)
         VALUES ($1, $2, $3, '', $4, $5, 0, 'retro')",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.programme)
    .bind(f.cadence)
    .bind(pre_upgrade_statement)
    .bind(json!([{"run_id": "r-1"}, {"run_id": "r-2"}]))
    .execute(&mut *tx)
    .await
    .expect("seed a pre-upgrade blank-key lesson");
    sqlx::query(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement,
                             evidence, independent_count, source, fingerprint)
         VALUES ($1, $2, $3, '', $4, $5, 0, 'propose', $6)",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.programme)
    .bind(f.cadence)
    .bind(propose_statement)
    .bind(json!([]))
    .bind(statement_fingerprint(propose_statement))
    .execute(&mut *tx)
    .await
    .expect("seed a lessons.propose blank-key lesson");
    tx.commit().await.expect("commit");

    findings(
        &db,
        &f,
        json!([
            {
                "key": "",
                "statement": pre_upgrade_statement,
                "evidence": ["retro:a", "retro:b"],
            },
            {
                "key": "   ",
                "statement": propose_statement,
                "evidence": ["retro:c", "retro:d"],
            },
        ]),
    )
    .await;
    close(&db, &f)
        .await
        .expect("every finding already has a lesson");

    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
            .bind(f.tenant.as_uuid())
            .bind(f.cadence)
            .fetch_one(&db.super_pool)
            .await
            .expect("count lessons");
    assert_eq!(rows, 2, "re-closing the retro inserted no duplicate lesson");
}

/// Round 7 — a blank retro finding key is stored blank (the same shape `lessons.propose`
/// stores) while the statement fingerprint lives in `fingerprint`; two keyless proposals in
/// one cadence coexist and a non-blank duplicate key under that cadence is a conflict rather
/// than a database error.
#[tokio::test]
async fn retro_proposals_store_blank_finding_keys_with_the_statement_fingerprint() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let evidence = json!([
        {"card_id": Uuid::now_v7()},
        {"run_id": Uuid::now_v7()},
    ]);

    for statement in ["first keyless statement", "second keyless statement"] {
        let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
        spine::propose_lesson_tx(
            &mut tx,
            f.tenant,
            f.programme,
            Some(f.cadence),
            "",
            statement,
            &evidence,
            &json!({}),
        )
        .await
        .expect("a keyless retro proposal");
        tx.commit().await.expect("commit");
    }
    let rows: Vec<(String, Option<String>, String)> = sqlx::query_as(
        "SELECT finding_key, fingerprint, statement FROM lesson
          WHERE tenant_id = $1 AND cadence_id = $2
          ORDER BY statement",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence)
    .fetch_all(&db.super_pool)
    .await
    .expect("the keyless lessons");
    assert_eq!(
        rows,
        vec![
            (
                String::new(),
                Some(statement_fingerprint("first keyless statement")),
                "first keyless statement".to_owned(),
            ),
            (
                String::new(),
                Some(statement_fingerprint("second keyless statement")),
                "second keyless statement".to_owned(),
            ),
        ],
        "blank finding keys are stored blank; the statement fingerprint is the identity"
    );

    // Repeating the same keyless statement collides on its derived key and is a conflict.
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let repeated = spine::propose_lesson_tx(
        &mut tx,
        f.tenant,
        f.programme,
        Some(f.cadence),
        "   ",
        "first keyless statement",
        &evidence,
        &json!({}),
    )
    .await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(repeated, Err(PlanStoreError::Conflict { .. })),
        "the same statement under one cadence is one lesson: {repeated:?}"
    );

    // A non-blank finding key remains unique per cadence.
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    spine::propose_lesson_tx(
        &mut tx,
        f.tenant,
        f.programme,
        Some(f.cadence),
        "F-1",
        "the first lesson for F-1",
        &evidence,
        &json!({}),
    )
    .await
    .expect("the first F-1 lesson");
    tx.commit().await.expect("commit");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let duplicate = spine::propose_lesson_tx(
        &mut tx,
        f.tenant,
        f.programme,
        Some(f.cadence),
        "F-1",
        "a second lesson for F-1",
        &evidence,
        &json!({}),
    )
    .await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(duplicate, Err(PlanStoreError::Conflict { .. })),
        "a duplicate non-blank finding key is a conflict: {duplicate:?}"
    );
}

/// MEM-8 follow-up: retro lessons store the statement fingerprint both when proposed directly
/// (`propose_lesson_tx`) and when written by `close_retro_tx`, so `lessons.propose` finds them
/// across sources for exclusion and rejection handling.
#[tokio::test]
async fn retro_lesson_inserts_store_the_statement_fingerprint() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let _card = open(&db, &f).await;
    let evidence = json!(["retro:note-1", "retro:note-2"]);

    let proposed_statement = "the proposed retro lesson carries its fingerprint";
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let proposed = spine::propose_lesson_tx(
        &mut tx,
        f.tenant,
        f.programme,
        Some(f.cadence),
        "F-FP",
        proposed_statement,
        &evidence,
        &json!({}),
    )
    .await
    .expect("propose a retro lesson");
    tx.commit().await.expect("commit");
    let stored: Option<String> =
        sqlx::query_scalar("SELECT fingerprint FROM lesson WHERE tenant_id = $1 AND id = $2")
            .bind(f.tenant.as_uuid())
            .bind(proposed)
            .fetch_one(&db.super_pool)
            .await
            .expect("the proposed retro lesson's fingerprint");
    assert_eq!(
        stored.as_deref(),
        Some(statement_fingerprint(proposed_statement).as_str())
    );

    let closed_statement = "the closed retro lesson carries its fingerprint";
    findings(
        &db,
        &f,
        json!([{
            "key": "F-CLOSED",
            "statement": closed_statement,
            "evidence": ["retro:c", "retro:d"],
        }]),
    )
    .await;
    close(&db, &f).await.expect("close the retro");
    let closed: Option<String> = sqlx::query_scalar(
        "SELECT fingerprint FROM lesson
          WHERE tenant_id = $1 AND cadence_id = $2 AND finding_key = 'F-CLOSED'",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence)
    .fetch_one(&db.super_pool)
    .await
    .expect("the closed retro lesson's fingerprint");
    assert_eq!(
        closed.as_deref(),
        Some(statement_fingerprint(closed_statement).as_str())
    );
}

/// Round 7 — a complete finding whose evidence cites one object twice is refused as a
/// conflict even when an unrelated tenant lesson already carries the same statement: the
/// independent-evidence check runs before the tenant-wide presence skip.
#[tokio::test]
async fn a_duplicate_anchor_finding_is_refused_even_when_its_statement_exists_elsewhere() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    open(&db, &f).await;

    let statement = "the same statement already exists elsewhere in the tenant";
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    sqlx::query(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, source, \
                             fingerprint) \
         VALUES ($1, $2, $3, 2, 'propose', $4)",
    )
    .bind(f.tenant.as_uuid())
    .bind(statement)
    .bind(json!(["retro:a", "retro:b"]))
    .bind(statement_fingerprint(statement))
    .execute(&mut *tx)
    .await
    .expect("seed an unrelated tenant lesson");
    tx.commit().await.expect("commit");

    let same = Uuid::now_v7();
    findings(
        &db,
        &f,
        json!([{
            "key": "F1",
            "statement": statement,
            "evidence": [{"card_id": same}, {"card_id": same}],
        }]),
    )
    .await;
    let refused = close_committing_error(&db, &f).await;
    assert!(
        matches!(refused, Err(PlanStoreError::Conflict { .. })),
        "one cited card twice is one independent reference: {refused:?}"
    );
    let closed: bool = sqlx::query_scalar(
        "SELECT coalesce((meta->>'retro_closed')::boolean, false) FROM card
          WHERE tenant_id = $1 AND meta->>'cadence_id' = $2 LIMIT 1",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence.to_string())
    .fetch_one(&db.super_pool)
    .await
    .expect("read the card");
    assert!(!closed, "the refused close wrote nothing");
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
            .bind(f.tenant.as_uuid())
            .bind(f.cadence)
            .fetch_one(&db.super_pool)
            .await
            .expect("count the cadence lessons");
    assert_eq!(
        rows, 0,
        "the refused close inserted no lesson in the cadence"
    );
}

/// Round 7 — a blank-key lesson in the same cadence sharing a finding's statement does not
/// satisfy a finding that carries a statement without evidence: completeness is validated
/// before the cadence dedupe lookup, and only key-only findings take the legacy key path.
#[tokio::test]
async fn an_incomplete_finding_is_not_skipped_by_a_blank_key_lesson_in_the_cadence() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    open(&db, &f).await;

    let statement = "a blank-key lesson already carries this statement in this cadence";
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    sqlx::query(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement, \
                             evidence, independent_count, source, fingerprint) \
         VALUES ($1, $2, $3, '', $4, $5, 2, 'propose', $6)",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.programme)
    .bind(f.cadence)
    .bind(statement)
    .bind(json!(["retro:a", "retro:b"]))
    .bind(statement_fingerprint(statement))
    .execute(&mut *tx)
    .await
    .expect("seed a blank-key lesson in the cadence");
    tx.commit().await.expect("commit");

    findings(&db, &f, json!([{"key": "F1", "statement": statement}])).await;
    match close_committing_error(&db, &f).await {
        Err(PlanStoreError::Illegal(PlanError::RetroFindingIncomplete(key))) => {
            assert_eq!(key, "F1", "the refusal names the incomplete finding");
        }
        other => panic!("expected the incomplete-finding refusal, got {other:?}"),
    }
    let closed: bool = sqlx::query_scalar(
        "SELECT coalesce((meta->>'retro_closed')::boolean, false) FROM card
          WHERE tenant_id = $1 AND meta->>'cadence_id' = $2 LIMIT 1",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence.to_string())
    .fetch_one(&db.super_pool)
    .await
    .expect("read the card");
    assert!(!closed, "the refused close wrote nothing");
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
            .bind(f.tenant.as_uuid())
            .bind(f.cadence)
            .fetch_one(&db.super_pool)
            .await
            .expect("count the cadence lessons");
    assert_eq!(rows, 1, "the refused close inserted no new lesson");
}

/// Round 7 — a finding citing one card twice is refused as a conflict even when a blank-key
/// lesson in the same cadence carries the same statement: the independent-evidence check runs
/// before the cadence dedupe lookup.
#[tokio::test]
async fn a_duplicate_anchor_finding_is_not_skipped_by_a_blank_key_lesson_in_the_cadence() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    open(&db, &f).await;

    let statement = "a blank-key lesson already carries this statement in this cadence";
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    sqlx::query(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement, \
                             evidence, independent_count, source, fingerprint) \
         VALUES ($1, $2, $3, '', $4, $5, 2, 'propose', $6)",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.programme)
    .bind(f.cadence)
    .bind(statement)
    .bind(json!(["retro:a", "retro:b"]))
    .bind(statement_fingerprint(statement))
    .execute(&mut *tx)
    .await
    .expect("seed a blank-key lesson in the cadence");
    tx.commit().await.expect("commit");

    let same = Uuid::now_v7();
    findings(
        &db,
        &f,
        json!([{
            "key": "F1",
            "statement": statement,
            "evidence": [{"card_id": same}, {"card_id": same}],
        }]),
    )
    .await;
    let refused = close_committing_error(&db, &f).await;
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Conflict { what: "lesson", .. })
        ),
        "one cited card twice is one independent reference: {refused:?}"
    );
    let closed: bool = sqlx::query_scalar(
        "SELECT coalesce((meta->>'retro_closed')::boolean, false) FROM card
          WHERE tenant_id = $1 AND meta->>'cadence_id' = $2 LIMIT 1",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence.to_string())
    .fetch_one(&db.super_pool)
    .await
    .expect("read the card");
    assert!(!closed, "the refused close wrote nothing");
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
            .bind(f.tenant.as_uuid())
            .bind(f.cadence)
            .fetch_one(&db.super_pool)
            .await
            .expect("count the cadence lessons");
    assert_eq!(rows, 1, "the refused close inserted no new lesson");
}

/// Legacy key-only satisfaction: a finding carrying only a non-blank key closes when a lesson
/// already keyed to it exists in the cadence; no new lesson is inserted.
#[tokio::test]
async fn a_key_only_finding_closes_on_the_existing_keyed_lesson() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    open(&db, &f).await;
    let existing = lesson(&db, &f, "F-ONLY").await;
    findings(&db, &f, json!([{"key": "F-ONLY"}])).await;
    close(&db, &f)
        .await
        .expect("a key-only finding closes on its keyed lesson");
    let rows: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
            .bind(f.tenant.as_uuid())
            .bind(f.cadence)
            .fetch_all(&db.super_pool)
            .await
            .expect("read the cadence lessons");
    assert_eq!(rows, vec![existing], "no new lesson was inserted");
    let closed: bool = sqlx::query_scalar(
        "SELECT coalesce((meta->>'retro_closed')::boolean, false) FROM card
          WHERE tenant_id = $1 AND meta->>'cadence_id' = $2 LIMIT 1",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence.to_string())
    .fetch_one(&db.super_pool)
    .await
    .expect("read the card");
    assert!(closed, "the key-only finding lets the retro close");

    // The legacy key match uses the trimmed key consistently.
    let padded = fixture(&db).await;
    open(&db, &padded).await;
    let padded_existing = lesson(&db, &padded, "F-ONLY").await;
    findings(&db, &padded, json!([{"key": "  F-ONLY  "}])).await;
    close(&db, &padded)
        .await
        .expect("a padded key-only finding matches the trimmed key");
    let rows: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
            .bind(padded.tenant.as_uuid())
            .bind(padded.cadence)
            .fetch_all(&db.super_pool)
            .await
            .expect("read the cadence lessons");
    assert_eq!(rows, vec![padded_existing], "no new lesson was inserted");
}

/// Round 7 — a legacy pre-fingerprint retro lesson (`fingerprint IS NULL`) blocks a duplicate
/// close for the same statement in another cadence: the tenant-wide presence lookup matches
/// such rows by their trimmed statement, not only by fingerprint.
#[tokio::test]
async fn a_legacy_fingerprint_null_lesson_blocks_a_duplicate_retro_close_elsewhere() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let other_cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         SELECT tenant_id, programme_id, kind, 'PI 2 retro', meta
           FROM programme_cadence WHERE id = $1
         RETURNING id",
    )
    .bind(f.cadence)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a second retro cadence");
    let other = Fixture {
        tenant: f.tenant,
        programme: f.programme,
        cadence: other_cadence,
    };

    let statement = "a legacy pre-fingerprint retro lesson";
    let legacy_statement = format!("  {statement}  ");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let legacy: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement, \
                             evidence, independent_count, source) \
         VALUES ($1, $2, $3, 'F-OLD', $4, $5, 2, 'retro') RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.programme)
    .bind(f.cadence)
    .bind(&legacy_statement)
    .bind(json!(["retro:a", "retro:b"]))
    .fetch_one(&mut *tx)
    .await
    .expect("seed a legacy pre-fingerprint lesson");
    tx.commit().await.expect("commit");

    open(&db, &other).await;
    findings(
        &db,
        &other,
        json!([{
            "key": "F-NEW",
            "statement": statement,
            "evidence": ["retro:c", "retro:d"],
        }]),
    )
    .await;
    close(&db, &other)
        .await
        .expect("the legacy lesson already carries the statement");

    let rows: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM lesson WHERE tenant_id = $1 AND btrim(statement) = $2")
            .bind(f.tenant.as_uuid())
            .bind(statement)
            .fetch_all(&db.super_pool)
            .await
            .expect("read the lessons carrying the statement");
    assert_eq!(
        rows,
        vec![legacy],
        "no duplicate lesson was inserted anywhere"
    );
    let other_rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
            .bind(f.tenant.as_uuid())
            .bind(other_cadence)
            .fetch_one(&db.super_pool)
            .await
            .expect("count the other cadence's lessons");
    assert_eq!(other_rows, 0, "the other cadence inserted no lesson");
}

/// Round 7 — `propose_lesson_tx` matches a legacy pre-fingerprint lesson by its trimmed
/// statement, so proposing the same statement is a conflict instead of a second row.
#[tokio::test]
async fn a_legacy_fingerprint_null_lesson_blocks_a_duplicate_retro_proposal() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let statement = "a legacy pre-fingerprint statement";
    let legacy_statement = format!("  {statement}  ");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let legacy: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement, \
                             evidence, independent_count, source) \
         VALUES ($1, $2, $3, '', $4, $5, 2, 'retro') RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.programme)
    .bind(f.cadence)
    .bind(&legacy_statement)
    .bind(json!(["retro:a", "retro:b"]))
    .fetch_one(&mut *tx)
    .await
    .expect("seed a legacy pre-fingerprint lesson");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused = spine::propose_lesson_tx(
        &mut tx,
        f.tenant,
        f.programme,
        Some(f.cadence),
        "",
        statement,
        &json!([{"run_id": "r-1"}, {"run_id": "r-2"}]),
        &json!({}),
    )
    .await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(refused, Err(PlanStoreError::Conflict { .. })),
        "a legacy fingerprint-NULL row matches by its trimmed statement: {refused:?}"
    );
    let rows: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM lesson WHERE tenant_id = $1 AND btrim(statement) = $2")
            .bind(f.tenant.as_uuid())
            .bind(statement)
            .fetch_all(&db.super_pool)
            .await
            .expect("read the lessons carrying the statement");
    assert_eq!(rows, vec![legacy], "no duplicate lesson is stored");
}

/// Round 7 — a blank-key retro proposal and a blank-key retro close in the same cadence
/// coexist: both store `finding_key = ''` (the partial unique index exempts blank keys), and
/// their distinct statements keep their own fingerprint.
#[tokio::test]
async fn blank_key_retro_propose_and_retro_close_coexist() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    open(&db, &f).await;

    let proposed_statement = "the proposed keyless statement";
    let inserted = {
        let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
        let id = spine::propose_lesson_tx(
            &mut tx,
            f.tenant,
            f.programme,
            Some(f.cadence),
            "   ",
            proposed_statement,
            &json!([{"run_id": "r-1"}, {"run_id": "r-2"}]),
            &json!({}),
        )
        .await
        .expect("a blank-key retro proposal");
        tx.commit().await.expect("commit");
        id
    };

    let closed_statement = "the closed keyless statement";
    findings(
        &db,
        &f,
        json!([{
            "key": "",
            "statement": closed_statement,
            "evidence": ["retro:c", "retro:d"],
        }]),
    )
    .await;
    close(&db, &f)
        .await
        .expect("the keyless finding closes beside the keyless proposal");

    let closed_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM lesson
          WHERE tenant_id = $1 AND cadence_id = $2 AND statement = $3",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence)
    .bind(closed_statement)
    .fetch_one(&db.super_pool)
    .await
    .expect("the closed keyless lesson id");
    let rows: Vec<(Uuid, String, Option<String>, String)> = sqlx::query_as(
        "SELECT id, finding_key, fingerprint, statement FROM lesson
          WHERE tenant_id = $1 AND cadence_id = $2
          ORDER BY statement",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence)
    .fetch_all(&db.super_pool)
    .await
    .expect("the cadence lessons");
    assert_eq!(
        rows,
        vec![
            (
                closed_id,
                String::new(),
                Some(statement_fingerprint(closed_statement)),
                closed_statement.to_owned(),
            ),
            (
                inserted,
                String::new(),
                Some(statement_fingerprint(proposed_statement)),
                proposed_statement.to_owned(),
            ),
        ],
        "both keyless lessons coexist with blank finding keys and their own fingerprints"
    );
}

/// Round 7: the programme lesson read path omits a lesson excluded through
/// `memory_record_exclusion`, just as `lessons.list`/`lessons.get` do.
#[tokio::test]
async fn program_lesson_list_omits_an_excluded_lesson() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    let kept = {
        let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
        let id = spine::propose_lesson_tx(
            &mut tx,
            f.tenant,
            f.programme,
            Some(f.cadence),
            "",
            "the kept programme lesson",
            &json!([{"run_id": "r-1"}, {"run_id": "r-2"}]),
            &json!({}),
        )
        .await
        .expect("propose the kept lesson");
        tx.commit().await.expect("commit");
        id
    };
    let excluded = {
        let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
        let id = spine::propose_lesson_tx(
            &mut tx,
            f.tenant,
            f.programme,
            Some(f.cadence),
            "",
            "the excluded programme lesson",
            &json!([{"run_id": "r-3"}, {"run_id": "r-4"}]),
            &json!({}),
        )
        .await
        .expect("propose the excluded lesson");
        tx.commit().await.expect("commit");
        id
    };

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    conveyor_store::memory_records::exclude_record_tx(
        &mut tx,
        f.tenant,
        excluded,
        "withdrawn from recall",
        None,
    )
    .await
    .expect("exclude the programme lesson");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let lessons = spine::list_lessons_tx(&mut tx, f.tenant, f.programme)
        .await
        .expect("list the programme's lessons");
    tx.commit().await.expect("commit");
    let ids: Vec<Uuid> = lessons.iter().map(|lesson| lesson.id).collect();
    assert_eq!(
        ids,
        vec![kept],
        "an excluded lesson is omitted from the programme read path"
    );
}

/// A concurrent duplicate close hits the lesson insert's conflict and returns `Conflict` without
/// opening a second (orphan) kata candidate; the settled sequential close is an idempotent no-op.
#[tokio::test]
async fn a_duplicate_retro_close_returns_conflict_and_leaves_one_kata_candidate() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let binding = active_binding(&db, f.tenant).await;
    open(&db, &f).await;
    findings(
        &db,
        &f,
        json!([{
            "key": "F-SYS",
            "statement": "the lease proof was missing again",
            "evidence": ["retro:note-1", "retro:note-2"],
            "systemic": true,
            "kata": {
                "signature": "lease-proof-close-race",
                "title": "Pin the lease proof",
                "rationale": "the same gap recurred",
                "target_ref": {"kind": "procedure", "id": "lease"},
                "prediction": {"threshold": 0.5},
                "job_binding_id": binding.to_string(),
            }
        }]),
    )
    .await;

    // First close writes the lesson, kata and candidate, but holds its transaction open.
    let mut tx1 = begin_scoped(&db.owner, f.tenant).await.expect("scope 1");
    spine::close_retro_tx(&mut tx1, f.tenant, f.cadence)
        .await
        .expect("first close");

    // Second close: its pre-checks cannot see tx1's uncommitted lesson, so it reaches the lesson
    // INSERT and waits on the first transaction's unique-index entry.
    let mut tx2 = begin_scoped(&db.owner, f.tenant).await.expect("scope 2");
    let second = {
        let close_second = spine::close_retro_tx(&mut tx2, f.tenant, f.cadence);
        let release_first = async {
            for _ in 0..500 {
                let waiting: i64 = sqlx::query_scalar(
                    "SELECT count(*) FROM pg_stat_activity
                      WHERE datname = current_database()
                        AND wait_event_type = 'Lock'",
                )
                .fetch_one(&db.super_pool)
                .await
                .expect("read pg_stat_activity");
                if waiting > 0 {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
            tx1.commit().await.expect("commit the first close");
        };
        let (second, ()) = tokio::join!(close_second, release_first);
        second
    };
    tx2.rollback().await.expect("rollback the second close");
    assert!(
        matches!(second, Err(PlanStoreError::Conflict { what: "lesson", .. })),
        "the concurrent duplicate close is a lesson conflict: {second:?}"
    );

    // One lesson, one kata, one candidate — no orphan from the refused close.
    let lessons: i64 =
        sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
            .bind(f.tenant.as_uuid())
            .bind(f.cadence)
            .fetch_one(&db.super_pool)
            .await
            .expect("count lessons");
    assert_eq!(
        lessons, 1,
        "the refused duplicate close inserted no second lesson"
    );
    let katas: i64 = sqlx::query_scalar("SELECT count(*) FROM kata WHERE tenant_id = $1")
        .bind(f.tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count katas");
    assert_eq!(katas, 1, "one kata");
    let candidates: i64 =
        sqlx::query_scalar("SELECT count(*) FROM kata_candidate WHERE tenant_id = $1")
            .bind(f.tenant.as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .expect("count kata candidates");
    assert_eq!(candidates, 1, "no orphan candidate from the refused close");

    // A settled sequential duplicate close is a no-op and adds nothing.
    close(&db, &f)
        .await
        .expect("a settled duplicate close is idempotent");
    let lessons: i64 =
        sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
            .bind(f.tenant.as_uuid())
            .bind(f.cadence)
            .fetch_one(&db.super_pool)
            .await
            .expect("count lessons after the settled close");
    assert_eq!(lessons, 1, "the settled close inserted no lesson");
    let candidates: i64 =
        sqlx::query_scalar("SELECT count(*) FROM kata_candidate WHERE tenant_id = $1")
            .bind(f.tenant.as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .expect("count candidates after the settled close");
    assert_eq!(
        candidates, 1,
        "the settled close opened no orphan candidate"
    );
}

/// A finding that carries a statement but no inline evidence is satisfied by the lesson already
/// keyed to it in the cadence (its lesson was proposed separately with its evidence): the retro
/// closes and no duplicate lesson is inserted.
#[tokio::test]
async fn a_statement_only_finding_closes_on_its_keyed_lesson() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    open(&db, &f).await;
    let existing = lesson(&db, &f, "F-1").await;
    findings(
        &db,
        &f,
        json!([{"key": "F-1", "statement": "the deploy took four tries"}]),
    )
    .await;
    close(&db, &f)
        .await
        .expect("a keyed lesson satisfies the statement-only finding");
    let rows: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
            .bind(f.tenant.as_uuid())
            .bind(f.cadence)
            .fetch_all(&db.super_pool)
            .await
            .expect("read the cadence lessons");
    assert_eq!(rows, vec![existing], "no new lesson was inserted");
    let closed: bool = sqlx::query_scalar(
        "SELECT coalesce((meta->>'retro_closed')::boolean, false) FROM card
          WHERE tenant_id = $1 AND meta->>'cadence_id' = $2 LIMIT 1",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.cadence.to_string())
    .fetch_one(&db.super_pool)
    .await
    .expect("read the card");
    assert!(closed, "the retro closed");
}
