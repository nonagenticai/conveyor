//! T8 (#79) P1.3 — the database itself refuses a lesson with one independent reference.
//!
//! The action is not the only writer: a migration, a retro or a repair script can reach the
//! table directly. `0069_lesson_lifecycle.sql` carries `CHECK (independent_count <> 1)`, so the
//! same rule holds without the action layer. Zero (an execution/retro record awaiting its second
//! reference) and two or more (a reviewable proposal) are both accepted.
//!
//! `cargo test -p conveyor-store --test lesson`.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::lesson::{
    LessonStoreError, NewExecutionLesson, NewLesson, ResolvedEvidence, adopt_execution_lesson_tx,
    get_tx, independent_anchors, independent_count, insert_tx, promote_tx, record_execution_tx,
    reopen_rejected_tx, review_tx, statement_fingerprint,
};
use conveyor_store::source::{LessonSourceDraft, upsert_lesson_source_tx};
use serde_json::json;
use uuid::Uuid;

fn proposal(
    programme_id: Option<Uuid>,
    cadence_id: Option<Uuid>,
    finding_key: &str,
    statement: &str,
    fingerprint: Option<String>,
) -> NewLesson {
    NewLesson {
        programme_id,
        cadence_id,
        finding_key: finding_key.to_owned(),
        statement: statement.to_owned(),
        evidence: vec![
            ResolvedEvidence {
                kind: "run".to_owned(),
                id: Uuid::now_v7(),
                anchor: "run:1".to_owned(),
            },
            ResolvedEvidence {
                kind: "run".to_owned(),
                id: Uuid::now_v7(),
                anchor: "run:2".to_owned(),
            },
        ],
        independent_count: 2,
        source: "propose".to_owned(),
        fingerprint,
        proposer_id: None,
        proposer_kind: None,
        meta: serde_json::json!({}),
    }
}

async fn tenant(db: &support::TestDb) -> TenantId {
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ($1, 'Organisational memory') RETURNING id",
    )
    .bind(format!("lesson-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the tenant");
    TenantId::from_uuid(tenant_id).expect("tenant id")
}

async fn reviewer(db: &support::TestDb) -> Uuid {
    sqlx::query_scalar("INSERT INTO app_user (display_name) VALUES ($1) RETURNING id")
        .bind(format!("lesson-reviewer-{}", Uuid::now_v7().simple()))
        .fetch_one(&db.super_pool)
        .await
        .expect("insert the reviewer app_user")
}

#[test]
fn anchors_canonicalise_uuid_spellings_and_cross_shape_refs() {
    let id = Uuid::parse_str("550E8400-E29B-41D4-A716-446655440000").expect("a UUID");
    let upper = "550E8400-E29B-41D4-A716-446655440000";
    let lower = "550e8400-e29b-41d4-a716-446655440000";
    let simple = "550e8400e29b41d4a716446655440000";
    let canonical = format!("card:{id}");
    let evidence = json!([
        {"kind": "card", "id": upper},
        {"kind": "CARD", "id": lower},
        {"kind": "card", "id": simple},
        {"card_id": format!("  {id}  ")},
        {"kind": "card", "id": format!("  {upper}  ")},
    ]);
    assert_eq!(
        independent_anchors(&evidence),
        vec![canonical],
        "one card spelled with different UUID case, hyphenation and padding is one anchor"
    );
    assert_eq!(independent_count(&evidence), 1);

    let cross_shape = json!([
        {"card_id": format!("{id}")},
        {"kind": "card", "id": simple},
    ]);
    assert_eq!(
        independent_count(&cross_shape),
        1,
        "card_id and kind=card shapes name the same card"
    );

    let trimmed_strings = json!([{"card_id": " X "}, {"card_id": "X"}]);
    assert_eq!(
        independent_anchors(&trimmed_strings),
        vec!["card:X".to_owned()],
        "non-UUID ids are trimmed before anchoring"
    );
    assert_eq!(independent_count(&trimmed_strings), 1);

    let run_shapes = json!([
        {"run_id": upper},
        {"kind": "run", "id": lower},
    ]);
    assert_eq!(
        independent_count(&run_shapes),
        1,
        "run_id and kind=run shapes name the same run"
    );
}

/// @verify=t8inc.6
///
/// A T7 incident is a card of the catalogue type `incident` (§9.2, §10.3), so an `incident`
/// reference anchors to its card identity (`card:<id>`): the same card cited as `card` and as
/// `incident` is one independent reference, and two distinct incident ids are two anchors.
#[test]
fn an_incident_anchor_is_its_card_identity() {
    let id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").expect("a UUID");
    let same = json!([
        {"kind": "card", "id": id.to_string()},
        {"kind": "incident", "id": id.to_string()},
    ]);
    assert_eq!(
        independent_anchors(&same),
        vec![format!("card:{id}")],
        "an incident reference anchors to its card identity and card+incident are one object"
    );
    assert_eq!(independent_count(&same), 1);

    let incident_only = json!([{"kind": "incident", "id": id.to_string()}]);
    assert_eq!(
        independent_anchors(&incident_only),
        vec![format!("card:{id}")],
        "an incident-only reference anchors as the card"
    );

    let retro_shape = json!([
        {"incident_id": id.to_string()},
        {"kind": "card", "id": id.to_string()},
    ]);
    assert_eq!(
        independent_anchors(&retro_shape),
        vec![format!("card:{id}")],
        "the incident_id retro shape names the same card"
    );

    let first = Uuid::now_v7();
    let second = Uuid::now_v7();
    let two = json!([
        {"kind": "incident", "id": first.to_string()},
        {"kind": "incident", "id": second.to_string()},
    ]);
    assert_eq!(
        independent_anchors(&two).len(),
        2,
        "two distinct incident ids yield two anchors"
    );
    assert_eq!(independent_count(&two), 2);
}

#[tokio::test]
async fn the_database_refuses_a_lesson_with_one_independent_ref() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;

    // P1.3: a single independent reference is refused by the table, with no action involved.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let refused = sqlx::query(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, source, state)
         VALUES ($1, 'one bad run is not doctrine', $2, 1, 'propose', 'proposed')",
    )
    .bind(tenant.as_uuid())
    .bind(serde_json::json!([{"kind": "run", "id": Uuid::now_v7()}]))
    .execute(&mut *tx)
    .await;
    let error = refused.expect_err("a lesson with one independent reference must be refused");
    let database = error
        .as_database_error()
        .unwrap_or_else(|| panic!("expected a database refusal, got {error}"));
    assert_eq!(
        database.constraint(),
        Some("lesson_independent_count_not_one"),
        "the refusal is the independence CHECK, not something incidental: {database}"
    );
    tx.rollback().await.expect("roll back the refused insert");

    // No row was stored.
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count lessons");
    assert_eq!(count, 0, "the refused row is not stored");

    // Zero refs (execution/retro provenance) and two refs (a reviewable proposal) are accepted.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    sqlx::query(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, source, state)
         VALUES ($1, 'execution provenance', '[]'::jsonb, 0, 'execution', 'proposed')",
    )
    .bind(tenant.as_uuid())
    .execute(&mut *tx)
    .await
    .expect("zero independent refs are allowed");
    sqlx::query(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, source, state)
         VALUES ($1, 'two independent refs', $2, 2, 'propose', 'proposed')",
    )
    .bind(tenant.as_uuid())
    .bind(serde_json::json!([
        {"kind": "card", "id": Uuid::now_v7()},
        {"kind": "run", "id": Uuid::now_v7()},
    ]))
    .execute(&mut *tx)
    .await
    .expect("two independent refs are allowed");
    tx.commit().await.expect("commit");

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count lessons");
    assert_eq!(count, 2, "only the two legal rows exist");
}

/// MEM-8 — the finding-key uniqueness is partial: only a non-null cadence with a non-blank key
/// is unique. Blank keys in one cadence coexist; a duplicate non-blank key is refused by the
/// partial index `uq_lesson_cadence_finding_key`.
// @verify=memdef.9
#[tokio::test]
async fn blank_finding_keys_do_not_collide_and_non_blank_keys_are_unique() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Retro lessons') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the programme");
    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'retro', 'PI 1 retro', '{}'::jsonb) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the cadence");

    let old_constraint: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_constraint
          WHERE conname = 'lesson_cadence_finding_key'
            AND conrelid = 'lesson'::regclass",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("inspect the old constraint");
    assert_eq!(
        old_constraint, 0,
        "the unconditional 0056 constraint is gone"
    );
    let partial_index: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_indexes
          WHERE tablename = 'lesson' AND indexname = 'uq_lesson_cadence_finding_key'",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("inspect the partial index");
    assert_eq!(partial_index, 1, "the partial unique index exists");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    for finding_key in ["", "   "] {
        sqlx::query(
            "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement,
                                 evidence, independent_count, source)
             VALUES ($1, $2, $3, $4, $5, '[]'::jsonb, 0, 'retro')",
        )
        .bind(tenant.as_uuid())
        .bind(programme)
        .bind(cadence)
        .bind(finding_key)
        .bind(format!("blank key {finding_key:?}"))
        .execute(&mut *tx)
        .await
        .expect("a blank finding key does not collide");
    }
    sqlx::query(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement,
                             evidence, independent_count, source)
         VALUES ($1, $2, $3, 'F-1', 'a keyed lesson', '[]'::jsonb, 0, 'retro')",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(cadence)
    .execute(&mut *tx)
    .await
    .expect("the first keyed lesson");
    let duplicate = sqlx::query(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement,
                             evidence, independent_count, source)
         VALUES ($1, $2, $3, 'F-1', 'a duplicate keyed lesson', '[]'::jsonb, 0, 'retro')",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(cadence)
    .execute(&mut *tx)
    .await
    .expect_err("a duplicate non-blank finding key is refused");
    let database = duplicate
        .as_database_error()
        .unwrap_or_else(|| panic!("expected a unique violation, got {duplicate}"));
    assert_eq!(
        database.constraint(),
        Some("uq_lesson_cadence_finding_key"),
        "the refusal comes from the partial unique index: {database}"
    );
    tx.rollback().await.expect("roll back");
}

/// MEM-8 — a duplicate statement fingerprint in `insert_tx` is a typed `FingerprintTaken`, not a
/// `Database` error caused by running the lookup inside an aborted transaction.
#[tokio::test]
async fn duplicate_fingerprint_returns_the_existing_lesson() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let fingerprint = statement_fingerprint("the same statement");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let first = insert_tx(
        &mut tx,
        tenant,
        proposal(
            None,
            None,
            "",
            "the same statement",
            Some(fingerprint.clone()),
        ),
    )
    .await
    .expect("the first proposal");
    tx.commit().await.expect("commit the first proposal");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let duplicate = insert_tx(
        &mut tx,
        tenant,
        proposal(None, None, "", "the same statement", Some(fingerprint)),
    )
    .await;
    match duplicate {
        Err(LessonStoreError::FingerprintTaken { id, state }) => {
            assert_eq!(id, first.id, "the existing row is named");
            assert_eq!(state, "proposed", "and its state is reported");
        }
        Ok(_) => panic!("a duplicate fingerprint must not insert a second lesson"),
        Err(other) => panic!("expected FingerprintTaken, not a database error: {other:?}"),
    }
    // The savepoint rollback must leave the caller's transaction usable (not 25P02).
    tx.commit()
        .await
        .expect("the transaction is not in an aborted state after the conflict");

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count lessons");
    assert_eq!(count, 1, "only the first lesson exists");
}

/// MEM-8 — a duplicate non-blank finding key in one cadence is the typed `FindingKeyTaken`
/// conflict from the partial unique index, and the transaction stays usable.
#[tokio::test]
async fn duplicate_cadence_finding_key_returns_the_typed_conflict() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Retro') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the programme");
    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'retro', 'PI 1 retro', '{}'::jsonb) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the cadence");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    insert_tx(
        &mut tx,
        tenant,
        proposal(
            Some(programme),
            Some(cadence),
            "F-1",
            "the first lesson",
            Some(statement_fingerprint("the first lesson")),
        ),
    )
    .await
    .expect("the first F-1 lesson");
    tx.commit().await.expect("commit the first lesson");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let duplicate = insert_tx(
        &mut tx,
        tenant,
        proposal(
            Some(programme),
            Some(cadence),
            "F-1",
            "a different statement",
            Some(statement_fingerprint("a different statement")),
        ),
    )
    .await;
    match duplicate {
        Err(LessonStoreError::FindingKeyTaken {
            cadence_id,
            finding_key,
        }) => {
            assert_eq!(cadence_id, Some(cadence));
            assert_eq!(finding_key, "F-1");
        }
        Ok(_) => panic!("a duplicate finding key must be refused"),
        Err(other) => panic!("expected FindingKeyTaken, not a database error: {other:?}"),
    }
    tx.commit()
        .await
        .expect("the transaction is not in an aborted state after the conflict");

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count lessons");
    assert_eq!(count, 1, "only the first lesson exists");
}

/// MEM-9 backfill enabler: promotion upserts a pre-existing `source`/`source_passage` row in
/// place (`ON CONFLICT`), and a repeated promote is a true no-op (no version bumps).
#[tokio::test]
async fn promotion_upserts_a_pre_existing_source_row_and_is_idempotent() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let reviewer = reviewer(&db).await;
    let statement = "the retro's lesson statement";

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let inserted = insert_tx(
        &mut tx,
        tenant,
        proposal(
            None,
            None,
            "",
            statement,
            Some(statement_fingerprint(statement)),
        ),
    )
    .await
    .expect("insert the proposal");
    let reviewed = review_tx(
        &mut tx,
        tenant,
        inserted.id,
        "approved",
        reviewer,
        Some("ok"),
    )
    .await
    .expect("review the proposal");
    assert_eq!(reviewed.state, "reviewed");

    // Pre-existing source row and passage for the same key, as a backfill or earlier projection
    // left them: promoting must take the ON CONFLICT DO UPDATE branch and refresh both.
    let key = format!("lesson/{}", inserted.id);
    let (pre_source, _pre_passage) = upsert_lesson_source_tx(
        &mut tx,
        tenant,
        &LessonSourceDraft {
            key: key.clone(),
            title: "stale title".to_owned(),
            statement: "stale statement".to_owned(),
            origin: json!({"seed": "pre-existing"}),
            meta: json!({"seed": "pre-existing"}),
            reviewer: Some(reviewer),
        },
    )
    .await
    .expect("seed the pre-existing source projection");

    let promoted = promote_tx(&mut tx, tenant, inserted.id, Some(reviewer))
        .await
        .expect("promote");
    tx.commit().await.expect("commit");

    assert_eq!(promoted.state, "promoted");
    assert_eq!(
        promoted.version,
        reviewed.version + 1,
        "the reviewed -> promoted transition bumps the lesson version once"
    );
    let asset_id = promoted.promoted_asset_id.expect("the governed asset id");
    assert!(promoted.promoted_at.is_some());
    assert_eq!(promoted.reviewed_by, Some(reviewer));

    let (source_id, source_title, source_kind, source_version, source_origin, source_meta): (
        Uuid,
        String,
        String,
        i64,
        serde_json::Value,
        serde_json::Value,
    ) = sqlx::query_as(
        "SELECT id, title, kind, version, origin, meta
           FROM source
          WHERE tenant_id = $1 AND key = $2",
    )
    .bind(tenant.as_uuid())
    .bind(&key)
    .fetch_one(&db.super_pool)
    .await
    .expect("the source row");
    assert_eq!(
        source_id, pre_source,
        "the pre-existing source row is updated in place"
    );
    assert_eq!(
        source_title, statement,
        "the title is refreshed from the statement"
    );
    assert_eq!(source_kind, "lesson");
    assert_eq!(
        source_version, 2,
        "ON CONFLICT DO UPDATE bumped the source version"
    );
    assert_eq!(source_origin["governed_asset_id"], json!(asset_id));
    assert_eq!(source_origin["lesson_id"], json!(inserted.id));
    assert_eq!(source_meta["governed_asset_id"], json!(asset_id));
    assert_eq!(source_meta["independent_count"], json!(2));

    let sources: i64 = sqlx::query_scalar("SELECT count(*) FROM source WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count sources");
    assert_eq!(sources, 1, "no duplicate source row is created");
    let passages: Vec<(i32, String, bool, String)> = sqlx::query_as(
        "SELECT ordinal, content, enabled, review_state
           FROM source_passage
          WHERE tenant_id = $1 AND source_id = $2
          ORDER BY ordinal",
    )
    .bind(tenant.as_uuid())
    .bind(source_id)
    .fetch_all(&db.super_pool)
    .await
    .expect("the source passages");
    assert_eq!(
        passages,
        vec![(0, statement.to_owned(), true, "reviewed".to_owned())],
        "one ordinal-0 enabled reviewed passage carries the lesson statement"
    );
    let assets: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM governed_asset
          WHERE tenant_id = $1 AND kind = 'lesson_source' AND key = $2",
    )
    .bind(tenant.as_uuid())
    .bind(&key)
    .fetch_one(&db.super_pool)
    .await
    .expect("count lesson assets");
    assert_eq!(assets, 1, "one governed asset draft is created");

    // A second promote is a true no-op: same asset, same lesson version, no source update.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let again = promote_tx(&mut tx, tenant, inserted.id, Some(reviewer))
        .await
        .expect("promote again");
    tx.commit().await.expect("commit");
    assert_eq!(again.state, "promoted");
    assert_eq!(
        again.version, promoted.version,
        "a repeat promote does not bump the lesson version"
    );
    assert_eq!(
        again.promoted_asset_id,
        Some(asset_id),
        "the promoted asset id is unchanged"
    );
    let (source_version_after, passage_content_after): (i64, String) = sqlx::query_as(
        "SELECT s.version, p.content
           FROM source s
           JOIN source_passage p
             ON p.tenant_id = s.tenant_id AND p.source_id = s.id AND p.ordinal = 0
          WHERE s.tenant_id = $1 AND s.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(source_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("source after the repeat promote");
    assert_eq!(
        source_version_after, 2,
        "the repeat promote does not touch the source row"
    );
    assert_eq!(passage_content_after, statement);
    let assets_after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM governed_asset WHERE tenant_id = $1 AND kind = 'lesson_source'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count lesson assets after repeat");
    assert_eq!(assets_after, 1, "no second governed asset is created");
}

/// MEM-9 candidate 4: a promoted lesson whose derived source projection was deleted is
/// re-projected in place by `promote_tx`, keeping its lesson state and version unchanged.
// @verify=memdef.10
#[tokio::test]
async fn promoting_an_already_promoted_lesson_reprojects_a_deleted_source() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let reviewer = reviewer(&db).await;
    let statement = "a lesson whose projection was lost";

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let inserted = insert_tx(
        &mut tx,
        tenant,
        proposal(
            None,
            None,
            "",
            statement,
            Some(statement_fingerprint(statement)),
        ),
    )
    .await
    .expect("insert the proposal");
    review_tx(&mut tx, tenant, inserted.id, "approved", reviewer, None)
        .await
        .expect("review");
    let promoted = promote_tx(&mut tx, tenant, inserted.id, Some(reviewer))
        .await
        .expect("promote");
    tx.commit().await.expect("commit");
    let version = promoted.version;
    let asset_id = promoted.promoted_asset_id.expect("asset id");
    let key = format!("lesson/{}", inserted.id);

    // Lose the derived projection, leaving the promoted lesson and its governed asset.
    sqlx::query("DELETE FROM source WHERE tenant_id = $1 AND key = $2")
        .bind(tenant.as_uuid())
        .bind(&key)
        .execute(&db.super_pool)
        .await
        .expect("delete the source row");
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM source_passage WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count leftover passages");
    assert_eq!(left, 0, "the passage cascade-deleted with its source");

    // `reviewer: None` exercises the fallback to the lesson's recorded reviewer.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let repaired = promote_tx(&mut tx, tenant, inserted.id, None)
        .await
        .expect("re-promote the lesson");
    tx.commit().await.expect("commit");
    assert_eq!(repaired.state, "promoted");
    assert_eq!(
        repaired.version, version,
        "re-projecting keeps the lesson version unchanged"
    );
    assert_eq!(
        repaired.promoted_asset_id,
        Some(asset_id),
        "re-projecting reuses the recorded governed asset"
    );

    let (source_id, title, reviewed_by): (Uuid, String, Option<Uuid>) = sqlx::query_as(
        "SELECT id, title, reviewed_by FROM source WHERE tenant_id = $1 AND key = $2",
    )
    .bind(tenant.as_uuid())
    .bind(&key)
    .fetch_one(&db.super_pool)
    .await
    .expect("the re-projected source row");
    assert_eq!(title, statement);
    assert_eq!(
        reviewed_by,
        Some(reviewer),
        "the lesson's recorded reviewer is the fallback"
    );
    let passages: Vec<(i32, String, bool, String)> = sqlx::query_as(
        "SELECT ordinal, content, enabled, review_state
           FROM source_passage
          WHERE tenant_id = $1 AND source_id = $2
          ORDER BY ordinal",
    )
    .bind(tenant.as_uuid())
    .bind(source_id)
    .fetch_all(&db.super_pool)
    .await
    .expect("the re-projected passage");
    assert_eq!(
        passages,
        vec![(0, statement.to_owned(), true, "reviewed".to_owned())]
    );
    let assets: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM governed_asset WHERE tenant_id = $1 AND kind = 'lesson_source'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count lesson assets");
    assert_eq!(
        assets, 1,
        "no new governed asset is created by re-projection"
    );
}

/// Re-projecting an already-promoted lesson keeps the lesson's recorded reviewer even when
/// `promote_tx` is called by a different actor; the caller is only a fallback.
#[tokio::test]
async fn reprojecting_a_promoted_lesson_keeps_the_recorded_reviewer() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let recorded = reviewer(&db).await;
    let caller = reviewer(&db).await;
    assert_ne!(recorded, caller, "the two people are distinct");
    let statement = "a promoted lesson re-projected by another actor";

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let inserted = insert_tx(
        &mut tx,
        tenant,
        proposal(
            None,
            None,
            "",
            statement,
            Some(statement_fingerprint(statement)),
        ),
    )
    .await
    .expect("insert the proposal");
    review_tx(&mut tx, tenant, inserted.id, "approved", recorded, None)
        .await
        .expect("review");
    let promoted = promote_tx(&mut tx, tenant, inserted.id, Some(recorded))
        .await
        .expect("promote");
    tx.commit().await.expect("commit");
    let version = promoted.version;
    let key = format!("lesson/{}", inserted.id);

    // Lose the derived projection, leaving the promoted lesson and its governed asset.
    sqlx::query("DELETE FROM source WHERE tenant_id = $1 AND key = $2")
        .bind(tenant.as_uuid())
        .bind(&key)
        .execute(&db.super_pool)
        .await
        .expect("delete the source row");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let repaired = promote_tx(&mut tx, tenant, inserted.id, Some(caller))
        .await
        .expect("re-promote the lesson");
    tx.commit().await.expect("commit");
    assert_eq!(repaired.state, "promoted");
    assert_eq!(
        repaired.version, version,
        "re-projecting keeps the lesson version unchanged"
    );
    assert_eq!(
        repaired.reviewed_by,
        Some(recorded),
        "the lesson keeps its recorded reviewer"
    );

    let (source_id, reviewed_by): (Uuid, Option<Uuid>) =
        sqlx::query_as("SELECT id, reviewed_by FROM source WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&db.super_pool)
            .await
            .expect("the re-projected source row");
    assert_eq!(
        reviewed_by,
        Some(recorded),
        "the re-projected source keeps the lesson's recorded reviewer, not the caller"
    );
    let passage_reviewed_by: Option<Uuid> = sqlx::query_scalar(
        "SELECT reviewed_by FROM source_passage WHERE tenant_id = $1 AND source_id = $2 AND ordinal = 0",
    )
    .bind(tenant.as_uuid())
    .bind(source_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("the re-projected passage");
    assert_eq!(
        passage_reviewed_by,
        Some(recorded),
        "the re-projected passage keeps the lesson's recorded reviewer, not the caller"
    );
}

/// Round 7: re-projecting an already-promoted lesson refuses evidence whose anchors collapse
/// to one as `EvidenceInsufficient` before any source row is written.
#[tokio::test]
async fn reprojecting_a_promoted_lesson_refuses_duplicate_anchors() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let reviewer = reviewer(&db).await;
    let statement = "a promoted lesson whose anchors collapse to one";
    let card = Uuid::now_v7();

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let inserted = insert_tx(
        &mut tx,
        tenant,
        proposal(
            None,
            None,
            "",
            statement,
            Some(statement_fingerprint(statement)),
        ),
    )
    .await
    .expect("insert the proposal");
    review_tx(&mut tx, tenant, inserted.id, "approved", reviewer, None)
        .await
        .expect("review");
    let promoted = promote_tx(&mut tx, tenant, inserted.id, Some(reviewer))
        .await
        .expect("promote");
    tx.commit().await.expect("commit");
    assert_eq!(promoted.state, "promoted");

    let key = format!("lesson/{}", inserted.id);
    sqlx::query("UPDATE lesson SET evidence = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(inserted.id)
        .bind(json!([
            {"kind": "card", "id": card},
            {"card_id": card},
        ]))
        .execute(&db.super_pool)
        .await
        .expect("replace the stored evidence with duplicate anchors");
    sqlx::query("DELETE FROM source WHERE tenant_id = $1 AND key = $2")
        .bind(tenant.as_uuid())
        .bind(&key)
        .execute(&db.super_pool)
        .await
        .expect("delete the source row");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let refused = promote_tx(&mut tx, tenant, inserted.id, None).await;
    // A Rust-level validation error leaves the transaction usable; commit so a write-then-error
    // regression would stay visible instead of being hidden by a rollback.
    tx.commit().await.expect("commit");
    assert!(
        matches!(refused, Err(LessonStoreError::EvidenceInsufficient(1))),
        "the recomputed count over duplicate anchors is one: {refused:?}"
    );
    let sources: i64 =
        sqlx::query_scalar("SELECT count(*) FROM source WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&db.super_pool)
            .await
            .expect("count sources");
    assert_eq!(sources, 0, "a refused re-projection creates no source row");
}

/// Round 7: re-projecting an already-promoted lesson persists the recomputed independent count
/// on the lesson row and the derived source metadata, keeping state and version unchanged.
#[tokio::test]
async fn reprojecting_a_promoted_lesson_persists_the_recomputed_count() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let reviewer = reviewer(&db).await;
    let statement = "a legacy promoted row missing its independent count";

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let inserted = insert_tx(
        &mut tx,
        tenant,
        proposal(
            None,
            None,
            "",
            statement,
            Some(statement_fingerprint(statement)),
        ),
    )
    .await
    .expect("insert the proposal");
    review_tx(&mut tx, tenant, inserted.id, "approved", reviewer, None)
        .await
        .expect("review");
    let promoted = promote_tx(&mut tx, tenant, inserted.id, Some(reviewer))
        .await
        .expect("promote");
    tx.commit().await.expect("commit");
    let version = promoted.version;
    let promoted_updated_at = promoted.updated_at;
    let asset_id = promoted.promoted_asset_id.expect("asset id");
    let key = format!("lesson/{}", inserted.id);

    // Simulate a legacy promoted row whose stored count is zero: the promoted CHECK requires
    // >= 2, so drop it on this ephemeral database before lowering the stored count.
    sqlx::query("ALTER TABLE lesson DROP CONSTRAINT lesson_promoted_is_sourced")
        .execute(&db.super_pool)
        .await
        .expect("drop the promoted-asset CHECK on this ephemeral database");
    sqlx::query("UPDATE lesson SET independent_count = 0 WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(inserted.id)
        .execute(&db.super_pool)
        .await
        .expect("lower the stored independent count to zero");
    sqlx::query("DELETE FROM source WHERE tenant_id = $1 AND key = $2")
        .bind(tenant.as_uuid())
        .bind(&key)
        .execute(&db.super_pool)
        .await
        .expect("delete the source row");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let before_reprojection = chrono::Utc::now();
    // `before_reprojection` is captured after the transaction starts, so SQL `now()` (the
    // transaction start) is `<= before_reprojection`. Delay inside the transaction so the bound
    // write instant is strictly newer than `before_reprojection`; only a write-time stamp is
    // `> before_reprojection`.
    sqlx::query("SELECT pg_sleep(0.05)")
        .execute(&mut *tx)
        .await
        .expect("delay inside the transaction");
    let repaired = promote_tx(&mut tx, tenant, inserted.id, None)
        .await
        .expect("re-project the promoted lesson");
    tx.commit().await.expect("commit");
    assert_eq!(repaired.state, "promoted");
    assert_eq!(
        repaired.version, version,
        "re-projecting keeps the lesson version unchanged"
    );
    assert!(
        repaired.updated_at > before_reprojection,
        "re-projection advances updated_at to the write instant: {} <= {}",
        repaired.updated_at,
        before_reprojection
    );
    assert!(
        repaired.updated_at > promoted_updated_at,
        "re-projection advances updated_at past the earlier promotion"
    );
    assert_eq!(repaired.promoted_asset_id, Some(asset_id));
    assert_eq!(
        repaired.independent_count, 2,
        "the returned row carries the recomputed count"
    );
    let stored: (i32, i64, chrono::DateTime<chrono::Utc>) = sqlx::query_as(
        "SELECT independent_count, version, updated_at FROM lesson
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(inserted.id)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the lesson row");
    assert_eq!(
        (stored.0, stored.1),
        (2, version),
        "the recomputed count is persisted with state and version unchanged"
    );
    assert_eq!(
        stored.2, repaired.updated_at,
        "the stored updated_at is the value the re-projection returned"
    );
    let source_meta: serde_json::Value =
        sqlx::query_scalar("SELECT meta FROM source WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the source meta");
    assert_eq!(
        source_meta["independent_count"],
        json!(2),
        "the derived source records the recomputed count"
    );
    let asset_meta: serde_json::Value =
        sqlx::query_scalar("SELECT meta FROM governed_asset WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(asset_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the governed asset meta");
    assert_eq!(
        asset_meta["independent_count"],
        json!(2),
        "the governed asset records the recomputed count"
    );
}

/// MEDIUM (round 4): a zero-ref execution lesson recorded for a failed run is adopted when a
/// human proposal names the same statement with two independent refs. The row becomes a
/// `propose` proposal with the evidence and proposer, and is then reviewable and promotable;
/// adopting a non-execution or already-evidenced row is refused.
#[tokio::test]
async fn adopting_a_zero_ref_execution_lesson_attaches_evidence_and_is_reviewable() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "lesson-adopt").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant id");
    sqlx::query("UPDATE run SET status = 'failed', error_class = 'tool_error' WHERE id = $1")
        .bind(seeded.run)
        .execute(&db.super_pool)
        .await
        .expect("mark the seeded run failed");

    let statement = "The failed run taught that the retry budget is too small";
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let recorded = record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: seeded.run,
            card_id: Some(seeded.card),
            programme_id: Some(seeded.programme),
            statement: statement.to_owned(),
            recorded_by: Some(seeded.user),
            proposer_kind: Some("service".to_owned()),
            meta: json!({"trigger": "failed_run"}),
        },
    )
    .await
    .expect("record the failed run's execution lesson");
    tx.commit().await.expect("commit");
    assert_eq!(recorded.source, "execution");
    assert_eq!(recorded.state, "proposed");
    assert_eq!(recorded.independent_count, 0);
    assert_eq!(recorded.evidence, json!([]));
    let fingerprint = recorded.fingerprint.clone();
    assert_eq!(
        fingerprint.as_deref(),
        Some(statement_fingerprint(statement).as_str())
    );

    let evidence = vec![
        ResolvedEvidence {
            kind: "card".to_owned(),
            id: seeded.card,
            anchor: format!("card:{}", seeded.card),
        },
        ResolvedEvidence {
            kind: "run".to_owned(),
            id: seeded.run,
            anchor: format!("run:{}", seeded.run),
        },
    ];

    // One ref cannot adopt the row: adoption still requires two independent references.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let insufficient = adopt_execution_lesson_tx(
        &mut tx,
        tenant,
        recorded.id,
        &evidence[..1],
        Some((seeded.other_user, "user".to_owned())),
        json!({}),
    )
    .await;
    match insufficient {
        Err(LessonStoreError::EvidenceInsufficient(1)) => {}
        other => panic!("expected EvidenceInsufficient(1), got {other:?}"),
    }
    tx.rollback().await.expect("roll back the refused adoption");

    let meta = json!({"adopted_by": "human-proposal"});
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let adopted = adopt_execution_lesson_tx(
        &mut tx,
        tenant,
        recorded.id,
        &evidence,
        Some((seeded.other_user, "user".to_owned())),
        meta.clone(),
    )
    .await
    .expect("adopt the zero-ref execution lesson");
    tx.commit().await.expect("commit");

    assert_eq!(adopted.id, recorded.id, "the same lesson row is adopted");
    assert_eq!(adopted.source, "propose");
    assert_eq!(adopted.state, "proposed");
    assert_eq!(adopted.independent_count, 2);
    assert_eq!(adopted.version, recorded.version + 1);
    assert_eq!(adopted.proposer_id, Some(seeded.other_user));
    assert_eq!(adopted.proposer_kind.as_deref(), Some("user"));
    assert_eq!(adopted.meta, meta);
    assert_eq!(adopted.fingerprint, fingerprint, "fingerprint is unchanged");
    assert_eq!(adopted.programme_id, Some(seeded.programme));
    assert_eq!(adopted.cadence_id, None);
    let anchors = independent_anchors(&adopted.evidence);
    assert_eq!(anchors.len(), 2, "two distinct anchors: {anchors:?}");
    assert!(anchors.contains(&format!("card:{}", seeded.card)));
    assert!(anchors.contains(&format!("run:{}", seeded.run)));

    // The adopted proposal is reviewable and promotable.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let reviewed = review_tx(
        &mut tx,
        tenant,
        adopted.id,
        "approved",
        seeded.user,
        Some("two independent refs"),
    )
    .await
    .expect("review the adopted lesson");
    assert_eq!(reviewed.state, "reviewed");
    let promoted = promote_tx(&mut tx, tenant, adopted.id, Some(seeded.user))
        .await
        .expect("promote the adopted lesson");
    tx.commit().await.expect("commit");
    assert_eq!(promoted.state, "promoted");
    assert!(promoted.promoted_asset_id.is_some());

    // Adopting again refuses the already-adopted (non-execution) row.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let refused_again = adopt_execution_lesson_tx(
        &mut tx,
        tenant,
        adopted.id,
        &evidence,
        Some((seeded.other_user, "user".to_owned())),
        json!({}),
    )
    .await;
    tx.rollback().await.expect("rollback");
    match refused_again {
        Err(LessonStoreError::IllegalState { id, expected, .. }) => {
            assert_eq!(id, adopted.id);
            assert_eq!(expected, "a zero-ref execution proposal");
        }
        other => panic!("expected IllegalState, got {other:?}"),
    }

    // A normal proposal is not an execution row and cannot be adopted.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let normal = insert_tx(
        &mut tx,
        tenant,
        proposal(
            None,
            None,
            "",
            "a normal proposal",
            Some(statement_fingerprint("a normal proposal")),
        ),
    )
    .await
    .expect("insert a normal proposal");
    let refused_normal = adopt_execution_lesson_tx(
        &mut tx,
        tenant,
        normal.id,
        &evidence,
        Some((seeded.other_user, "user".to_owned())),
        json!({}),
    )
    .await;
    tx.rollback().await.expect("rollback");
    match refused_normal {
        Err(LessonStoreError::IllegalState { id, expected, .. }) => {
            assert_eq!(id, normal.id);
            assert_eq!(expected, "a zero-ref execution proposal");
        }
        other => panic!("expected IllegalState, got {other:?}"),
    }

    // An execution row that already carries refs is not a zero-ref proposal either.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let evidenced_id: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, source)
         VALUES ($1, 'an already-evidenced execution row', $2, 2, 'proposed', 'execution')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(json!([
        {"kind": "card", "id": seeded.card},
        {"kind": "run", "id": seeded.run},
    ]))
    .fetch_one(&mut *tx)
    .await
    .expect("insert an evidenced execution row");
    let refused_evidenced = adopt_execution_lesson_tx(
        &mut tx,
        tenant,
        evidenced_id,
        &evidence,
        Some((seeded.other_user, "user".to_owned())),
        json!({}),
    )
    .await;
    tx.rollback().await.expect("rollback");
    match refused_evidenced {
        Err(LessonStoreError::IllegalState { id, expected, .. }) => {
            assert_eq!(id, evidenced_id);
            assert_eq!(expected, "a zero-ref execution proposal");
        }
        other => panic!("expected IllegalState, got {other:?}"),
    }
}

/// A stale passage in an already-promoted lesson's source projection is repaired in place by
/// `promote_tx` (stale content, disabled, unreviewed): the lesson row keeps its state, version
/// and governed asset, the source version bumps once per repair, and a final promote is a no-op.
#[tokio::test]
async fn promoting_an_already_promoted_lesson_reprojects_a_stale_passage() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let reviewer = reviewer(&db).await;
    let statement = "a lesson whose passage went stale";

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let inserted = insert_tx(
        &mut tx,
        tenant,
        proposal(
            None,
            None,
            "",
            statement,
            Some(statement_fingerprint(statement)),
        ),
    )
    .await
    .expect("insert the proposal");
    review_tx(&mut tx, tenant, inserted.id, "approved", reviewer, None)
        .await
        .expect("review");
    let promoted = promote_tx(&mut tx, tenant, inserted.id, Some(reviewer))
        .await
        .expect("promote");
    tx.commit().await.expect("commit");
    let version = promoted.version;
    let asset_id = promoted.promoted_asset_id.expect("asset id");
    let key = format!("lesson/{}", inserted.id);

    let (source_id, initial_source_version): (Uuid, i64) =
        sqlx::query_as("SELECT id, version FROM source WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&db.super_pool)
            .await
            .expect("the projected source row");
    assert_eq!(initial_source_version, 1, "initial projection starts at 1");

    let mutations = [
        (
            "UPDATE source_passage SET content = 'stale content'
              WHERE tenant_id = $1 AND source_id = $2 AND ordinal = 0",
            2_i64,
        ),
        (
            "UPDATE source_passage SET enabled = false
              WHERE tenant_id = $1 AND source_id = $2 AND ordinal = 0",
            3_i64,
        ),
        (
            "UPDATE source_passage SET review_state = 'unreviewed'
              WHERE tenant_id = $1 AND source_id = $2 AND ordinal = 0",
            4_i64,
        ),
    ];
    for (mutation, expected_source_version) in mutations {
        sqlx::query(mutation)
            .bind(tenant.as_uuid())
            .bind(source_id)
            .execute(&db.super_pool)
            .await
            .expect("make the projection stale");

        let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
        let repaired = promote_tx(&mut tx, tenant, inserted.id, None)
            .await
            .expect("re-project the stale passage");
        tx.commit().await.expect("commit");

        assert_eq!(repaired.state, "promoted");
        assert_eq!(
            repaired.version, version,
            "re-projecting keeps the lesson version unchanged"
        );
        assert_eq!(
            repaired.promoted_asset_id,
            Some(asset_id),
            "re-projecting reuses the recorded governed asset"
        );
        let passages: Vec<(i32, String, bool, String)> = sqlx::query_as(
            "SELECT ordinal, content, enabled, review_state
               FROM source_passage
              WHERE tenant_id = $1 AND source_id = $2
              ORDER BY ordinal",
        )
        .bind(tenant.as_uuid())
        .bind(source_id)
        .fetch_all(&db.super_pool)
        .await
        .expect("the repaired passages");
        assert_eq!(
            passages,
            vec![(0, statement.to_owned(), true, "reviewed".to_owned())],
            "the ordinal-0 passage is restored to the current statement"
        );
        let passage_count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM source_passage WHERE tenant_id = $1 AND source_id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(source_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("count passages");
        assert_eq!(passage_count, 1, "exactly one passage remains");
        let assets: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM governed_asset
              WHERE tenant_id = $1 AND kind = 'lesson_source'",
        )
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count lesson assets");
        assert_eq!(assets, 1, "exactly one governed asset remains");
        let source_version: i64 =
            sqlx::query_scalar("SELECT version FROM source WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(source_id)
                .fetch_one(&db.super_pool)
                .await
                .expect("read the source version");
        assert_eq!(
            source_version, expected_source_version,
            "each repair bumps the source version once"
        );
    }

    // A final promote with the projection current bumps nothing.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let unchanged = promote_tx(&mut tx, tenant, inserted.id, None)
        .await
        .expect("a no-op promote");
    tx.commit().await.expect("commit");
    assert_eq!(unchanged.state, "promoted");
    assert_eq!(unchanged.version, version);
    assert_eq!(unchanged.promoted_asset_id, Some(asset_id));
    let final_source_version: i64 =
        sqlx::query_scalar("SELECT version FROM source WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(source_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the final source version");
    assert_eq!(
        final_source_version, 4,
        "a promote on a current projection does not touch the source row"
    );
}

/// MEM-8: the finding-key uniqueness is partial — only a non-null cadence makes a non-blank key
/// unique. The same non-blank key is allowed across two cadences and with a NULL cadence, while
/// a duplicate within one cadence is refused by `uq_lesson_cadence_finding_key`.
#[tokio::test]
async fn non_blank_finding_key_is_unique_only_within_a_non_null_cadence() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Retro lessons') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the programme");
    let cadence_a: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'retro', 'PI 1 retro', '{}'::jsonb) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the first cadence");
    let cadence_b: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'retro', 'PI 2 retro', '{}'::jsonb) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the second cadence");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    for (cadence, statement) in [
        (Some(cadence_a), "keyed in the first cadence"),
        (Some(cadence_b), "keyed in the second cadence"),
        (None, "keyed with no cadence, first"),
        (None, "keyed with no cadence, second"),
    ] {
        sqlx::query(
            "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement,
                                 evidence, independent_count, source)
             VALUES ($1, $2, $3, 'F-KEY', $4, '[]'::jsonb, 0, 'retro')",
        )
        .bind(tenant.as_uuid())
        .bind(programme)
        .bind(cadence)
        .bind(statement)
        .execute(&mut *tx)
        .await
        .expect("the same non-blank key is allowed across cadences and without one");
    }
    tx.commit().await.expect("commit the legal rows");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let duplicate = sqlx::query(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement,
                             evidence, independent_count, source)
         VALUES ($1, $2, $3, 'F-KEY', 'a duplicate within one cadence', '[]'::jsonb, 0, 'retro')",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(cadence_a)
    .execute(&mut *tx)
    .await
    .expect_err("a duplicate non-blank key in one cadence is refused");
    let database = duplicate
        .as_database_error()
        .unwrap_or_else(|| panic!("expected a unique violation, got {duplicate}"));
    assert_eq!(
        database.constraint(),
        Some("uq_lesson_cadence_finding_key"),
        "the refusal comes from the partial unique index: {database}"
    );
    tx.rollback().await.expect("roll back the duplicate");

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count lessons");
    assert_eq!(
        count, 4,
        "the four legal rows exist and the duplicate is not stored"
    );
}

/// A promoted lesson with no recorded governed asset id and a missing/stale source projection
/// is refused as `IllegalState` rather than re-projected. The 0069 CHECK forbids such a row, so
/// the test drops it on this ephemeral database to exercise the defensive branch.
#[tokio::test]
async fn promoting_a_promoted_lesson_without_a_governed_asset_id_is_illegal_state() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let reviewer = reviewer(&db).await;
    sqlx::query("ALTER TABLE lesson DROP CONSTRAINT lesson_promoted_is_sourced")
        .execute(&db.super_pool)
        .await
        .expect("drop the promoted-asset CHECK on this ephemeral database");

    let statement = "a legacy promoted row with no governed asset";
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, source,
                             reviewed_by, reviewed_at, promoted_at, fingerprint)
         VALUES ($1, $2, $3, 2, 'promoted', 'propose', $4, now(), now(), $5)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(statement)
    .bind(json!([
        {"kind": "card", "id": Uuid::now_v7()},
        {"kind": "run", "id": Uuid::now_v7()},
    ]))
    .bind(reviewer)
    .bind(statement_fingerprint(statement))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the promoted row without an asset id");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let refused = promote_tx(&mut tx, tenant, id, Some(reviewer)).await;
    tx.rollback().await.expect("rollback");
    match refused {
        Err(LessonStoreError::IllegalState {
            id: got,
            state,
            expected,
        }) => {
            assert_eq!(got, id);
            assert_eq!(state, "promoted");
            assert_eq!(expected, "promoted with a promoted_asset_id");
        }
        other => panic!("expected IllegalState, got {other:?}"),
    }
}

/// Transaction atomicity: if promotion fails at the final lesson update — after the governed
/// asset and the source projection were already written in the transaction — rolling back leaves
/// the lesson `reviewed` with no asset, source or passage rows behind. A positive-control
/// promotion first proves the tables are actually written in this build.
#[tokio::test]
async fn a_failed_promotion_rolls_back_the_asset_and_source_projection() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let reviewer = reviewer(&db).await;
    let statement = "a lesson that fails mid-promotion";
    let control_statement = "a control lesson promoted before the failure";

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let control = insert_tx(
        &mut tx,
        tenant,
        proposal(
            None,
            None,
            "",
            control_statement,
            Some(statement_fingerprint(control_statement)),
        ),
    )
    .await
    .expect("insert the control proposal");
    let inserted = insert_tx(
        &mut tx,
        tenant,
        proposal(
            None,
            None,
            "",
            statement,
            Some(statement_fingerprint(statement)),
        ),
    )
    .await
    .expect("insert the proposal");
    review_tx(&mut tx, tenant, control.id, "approved", reviewer, None)
        .await
        .expect("review the control proposal");
    let reviewed = review_tx(&mut tx, tenant, inserted.id, "approved", reviewer, None)
        .await
        .expect("review");
    tx.commit().await.expect("commit");

    // Positive control: a real promotion writes one governed asset, source and passage.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let promoted = promote_tx(&mut tx, tenant, control.id, Some(reviewer))
        .await
        .expect("promote the control lesson");
    tx.commit().await.expect("commit");
    assert_eq!(promoted.state, "promoted", "the control lesson promoted");

    // Inject a failure at the final lesson UPDATE, after the governed asset insert and the
    // source/source_passage upsert have already run in the same transaction.
    support::install_raising_trigger(
        &db.owner,
        "test_fail_lesson_promote",
        "lesson",
        "UPDATE",
        Some("NEW.state = 'promoted'"),
        "injected promotion failure",
    )
    .await;

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let failed = promote_tx(&mut tx, tenant, inserted.id, Some(reviewer)).await;
    assert!(
        failed.is_err(),
        "the injected failure aborts promotion: {failed:?}"
    );
    tx.rollback().await.expect("rollback the failed promotion");

    let (state, version, asset): (String, i64, Option<Uuid>) = sqlx::query_as(
        "SELECT state, version, promoted_asset_id FROM lesson WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(inserted.id)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the lesson after rollback");
    assert_eq!(state, "reviewed", "the lesson stays reviewed");
    assert_eq!(version, reviewed.version, "the lesson version is unchanged");
    assert_eq!(asset, None, "no promoted asset id is recorded");

    for (table, query) in [
        (
            "governed_asset",
            "SELECT count(*) FROM governed_asset WHERE tenant_id = $1",
        ),
        ("source", "SELECT count(*) FROM source WHERE tenant_id = $1"),
        (
            "source_passage",
            "SELECT count(*) FROM source_passage WHERE tenant_id = $1",
        ),
    ] {
        let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(query))
            .bind(tenant.as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .unwrap_or_else(|error| panic!("count {table}: {error}"));
        assert_eq!(
            count, 1,
            "{table} keeps only the control lesson's row after the failed promotion"
        );
    }
    let failed_key = format!("lesson/{}", inserted.id);
    for (table, query) in [
        (
            "governed_asset",
            "SELECT count(*) FROM governed_asset WHERE tenant_id = $1 AND key = $2",
        ),
        (
            "source",
            "SELECT count(*) FROM source WHERE tenant_id = $1 AND key = $2",
        ),
    ] {
        let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(query))
            .bind(tenant.as_uuid())
            .bind(&failed_key)
            .fetch_one(&db.super_pool)
            .await
            .unwrap_or_else(|error| panic!("count {table} for the failed lesson: {error}"));
        assert_eq!(
            count, 0,
            "{table} has no row for the failed lesson after rollback"
        );
    }
    let failed_passages: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM source_passage p
           JOIN source s
             ON s.tenant_id = p.tenant_id AND s.id = p.source_id
          WHERE s.tenant_id = $1 AND s.key = $2",
    )
    .bind(tenant.as_uuid())
    .bind(&failed_key)
    .fetch_one(&db.super_pool)
    .await
    .expect("count passages for the failed lesson");
    assert_eq!(
        failed_passages, 0,
        "source_passage has no row for the failed lesson after rollback"
    );
}

/// A legacy row storing `independent_count = 2` over two refs to one anchor cannot be approved:
/// the review guard recomputes the independent count from the evidence it stores.
#[tokio::test]
async fn review_refuses_a_legacy_stored_count_over_duplicate_refs() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let reviewer = reviewer(&db).await;
    let statement = "A duplicated card does not make two independent refs";
    let card = Uuid::now_v7();
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, source, \
                             fingerprint) \
         VALUES ($1, $2, $3, 2, 'proposed', 'retro', $4) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(statement)
    .bind(json!([
        {"kind": "card", "id": card},
        {"card_id": card},
    ]))
    .bind(statement_fingerprint(statement))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the legacy duplicate-ref row");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let refused = review_tx(&mut tx, tenant, id, "approved", reviewer, None).await;
    // A Rust-level validation error leaves the transaction usable; commit so a write-then-error
    // regression would stay visible instead of being hidden by a rollback.
    tx.commit().await.expect("commit");
    assert!(
        matches!(refused, Err(LessonStoreError::EvidenceInsufficient(1))),
        "approval recounts the stored evidence: {refused:?}"
    );
    let state: String =
        sqlx::query_scalar("SELECT state FROM lesson WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the lesson state");
    assert_eq!(
        state, "proposed",
        "a refused approval leaves the lesson proposed"
    );
}

/// A legacy reviewed row storing `independent_count = 2` over two refs to one anchor cannot be
/// promoted: the promotion guard recomputes the independent count from the stored evidence.
#[tokio::test]
async fn promote_refuses_a_legacy_stored_count_over_duplicate_refs() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let reviewer = reviewer(&db).await;
    let statement = "A legacy reviewed row cites the same card twice";
    let card = Uuid::now_v7();
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, source, \
                             reviewed_by, reviewed_at, fingerprint) \
         VALUES ($1, $2, $3, 2, 'reviewed', 'retro', $4, now(), $5) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(statement)
    .bind(json!([
        {"kind": "card", "id": card},
        {"card_id": card},
    ]))
    .bind(reviewer)
    .bind(statement_fingerprint(statement))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the legacy reviewed duplicate-ref row");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let refused = promote_tx(&mut tx, tenant, id, Some(reviewer)).await;
    // A Rust-level validation error leaves the transaction usable; commit so a write-then-error
    // regression would stay visible instead of being hidden by a rollback.
    tx.commit().await.expect("commit");
    assert!(
        matches!(refused, Err(LessonStoreError::EvidenceInsufficient(1))),
        "promotion recounts the stored evidence: {refused:?}"
    );
    let state: String =
        sqlx::query_scalar("SELECT state FROM lesson WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the lesson state");
    assert_eq!(
        state, "reviewed",
        "a refused promotion leaves the lesson reviewed"
    );
    let assets: i64 =
        sqlx::query_scalar("SELECT count(*) FROM governed_asset WHERE tenant_id = $1")
            .bind(tenant.as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .expect("count governed assets");
    assert_eq!(assets, 0, "a refused promotion writes no governed asset");
    let sources: i64 = sqlx::query_scalar("SELECT count(*) FROM source WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count sources");
    assert_eq!(sources, 0, "a refused promotion writes no source");
}

/// A legacy row storing `independent_count = 0` over two genuine anchors is reviewable, and the
/// recomputed count is persisted by review and promotion so the promoted CHECK holds and the
/// asset/source metadata matches the evidence.
#[tokio::test]
async fn review_and_promote_persist_the_recomputed_independent_count() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let reviewer = reviewer(&db).await;
    let statement = "A legacy zero-count row with two genuine anchors is promotable";
    let first = Uuid::now_v7();
    let second = Uuid::now_v7();
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, source, \
                             fingerprint) \
         VALUES ($1, $2, $3, 0, 'proposed', 'retro', $4) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(statement)
    .bind(json!([
        {"kind": "card", "id": first},
        {"card_id": second},
    ]))
    .bind(statement_fingerprint(statement))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the legacy zero-count row");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let reviewed = review_tx(&mut tx, tenant, id, "approved", reviewer, None)
        .await
        .expect("approve the legacy row");
    tx.commit().await.expect("commit");
    assert_eq!(
        reviewed.independent_count, 2,
        "approval persists the recomputed count"
    );

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let promoted = promote_tx(&mut tx, tenant, id, Some(reviewer))
        .await
        .expect("promote the reviewed row");
    tx.commit().await.expect("commit");
    assert_eq!(promoted.state, "promoted");
    assert_eq!(
        promoted.independent_count, 2,
        "promotion persists the recomputed count"
    );
    let asset_count: i32 = sqlx::query_scalar(
        "SELECT (meta->>'independent_count')::int FROM governed_asset \
          WHERE tenant_id = $1 AND kind = 'lesson_source' AND key = $2",
    )
    .bind(tenant.as_uuid())
    .bind(format!("lesson/{id}"))
    .fetch_one(&db.super_pool)
    .await
    .expect("read the governed asset meta");
    assert_eq!(
        asset_count, 2,
        "the governed asset records the recomputed count"
    );
    let source_count: i32 = sqlx::query_scalar(
        "SELECT (meta->>'independent_count')::int FROM source \
          WHERE tenant_id = $1 AND kind = 'lesson' AND key = $2",
    )
    .bind(tenant.as_uuid())
    .bind(format!("lesson/{id}"))
    .fetch_one(&db.super_pool)
    .await
    .expect("read the source meta");
    assert_eq!(
        source_count, 2,
        "the derived source records the recomputed count"
    );
}

/// Round 4: approval requires two independent refs; a zero-ref execution lesson can be rejected
/// but not approved (`review_tx` guard, matching `promote_tx`).
#[tokio::test]
async fn approving_a_zero_ref_execution_lesson_is_refused_but_rejecting_is_allowed() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "lesson-zero-ref-review").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant id");
    let reviewer = reviewer(&db).await;
    sqlx::query("UPDATE run SET status = 'failed', error_class = 'tool_error' WHERE id = $1")
        .bind(seeded.run)
        .execute(&db.super_pool)
        .await
        .expect("mark the seeded run failed");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let recorded = record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: seeded.run,
            card_id: Some(seeded.card),
            programme_id: Some(seeded.programme),
            statement: "A zero-ref execution lesson cannot be approved".to_owned(),
            recorded_by: Some(seeded.user),
            proposer_kind: Some("service".to_owned()),
            meta: json!({"trigger": "failed_run"}),
        },
    )
    .await
    .expect("record the failed run's execution lesson");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let refused = review_tx(&mut tx, tenant, recorded.id, "approved", reviewer, None).await;
    assert!(
        matches!(refused, Err(LessonStoreError::EvidenceInsufficient(0))),
        "approval requires two independent refs: {refused:?}"
    );
    let row = get_tx(&mut tx, tenant, recorded.id)
        .await
        .expect("read the lesson");
    tx.rollback().await.expect("rollback");
    assert_eq!(row.state, "proposed");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let rejected = review_tx(
        &mut tx,
        tenant,
        recorded.id,
        "rejected",
        reviewer,
        Some("no evidence"),
    )
    .await
    .expect("reject the zero-ref lesson");
    tx.commit().await.expect("commit");
    assert_eq!(rejected.state, "rejected");

    // Approving an already-rejected zero-ref lesson is an illegal state transition (409), not
    // an evidence refusal (422): the state guard runs before the approval evidence guard.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let already_rejected =
        review_tx(&mut tx, tenant, recorded.id, "approved", reviewer, None).await;
    tx.rollback().await.expect("rollback");
    match already_rejected {
        Err(LessonStoreError::IllegalState {
            id,
            state,
            expected,
        }) => {
            assert_eq!(id, recorded.id);
            assert_eq!(state, "rejected");
            assert_eq!(expected, "proposed");
        }
        other => panic!("expected IllegalState for a rejected lesson, got {other:?}"),
    }
}

/// Round 4 defect fix: reopening a rejected `execution` lesson turns it into a human proposal
/// (`source = 'propose'`), while a rejected `propose` lesson keeps its source.
#[tokio::test]
async fn reopening_a_rejected_execution_lesson_turns_it_into_a_proposal() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "lesson-reopen-execution").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant id");
    let reviewer = reviewer(&db).await;
    sqlx::query("UPDATE run SET status = 'failed', error_class = 'tool_error' WHERE id = $1")
        .bind(seeded.run)
        .execute(&db.super_pool)
        .await
        .expect("mark the seeded run failed");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let recorded = record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: seeded.run,
            card_id: Some(seeded.card),
            programme_id: Some(seeded.programme),
            statement: "Reopening a rejected execution lesson makes it a proposal".to_owned(),
            recorded_by: Some(seeded.user),
            proposer_kind: Some("service".to_owned()),
            meta: json!({"trigger": "failed_run"}),
        },
    )
    .await
    .expect("record the failed run's execution lesson");
    tx.commit().await.expect("commit");
    assert_eq!(recorded.source, "execution");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let rejected = review_tx(
        &mut tx,
        tenant,
        recorded.id,
        "rejected",
        reviewer,
        Some("no evidence"),
    )
    .await
    .expect("reject the execution lesson");
    tx.commit().await.expect("commit");
    assert_eq!(rejected.state, "rejected");
    assert_eq!(rejected.source, "execution");

    let evidence = json!([
        {"kind": "card", "id": seeded.card},
        {"kind": "run", "id": seeded.run},
    ]);
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let reopened = reopen_rejected_tx(
        &mut tx,
        tenant,
        recorded.id,
        evidence,
        2,
        Some((seeded.other_user, "user".to_owned())),
        json!({}),
    )
    .await
    .expect("reopen the rejected execution lesson");
    tx.commit().await.expect("commit");
    assert_eq!(
        reopened.source, "propose",
        "a reopened execution lesson becomes a proposal"
    );
    assert_eq!(reopened.state, "proposed");
    assert_eq!(reopened.independent_count, 2);
    assert_eq!(reopened.proposer_id, Some(seeded.other_user));
    assert_eq!(reopened.proposer_kind.as_deref(), Some("user"));
    assert_eq!(reopened.reviewed_by, None);
    assert_eq!(reopened.review_note, None);

    // A rejected `propose`-source lesson keeps its source through reopen.
    let statement = "A rejected proposal keeps its propose source when reopened";
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let inserted = insert_tx(
        &mut tx,
        tenant,
        proposal(
            None,
            None,
            "",
            statement,
            Some(statement_fingerprint(statement)),
        ),
    )
    .await
    .expect("insert a proposal");
    let rejected = review_tx(
        &mut tx,
        tenant,
        inserted.id,
        "rejected",
        reviewer,
        Some("needs more"),
    )
    .await
    .expect("reject the proposal");
    assert_eq!(rejected.source, "propose");
    tx.commit().await.expect("commit");

    let mut merged = rejected
        .evidence
        .as_array()
        .cloned()
        .expect("evidence array");
    merged.push(json!({"kind": "card", "id": seeded.card}));
    let merged = serde_json::Value::Array(merged);
    let merged_count = independent_count(&merged);
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let reopened = reopen_rejected_tx(
        &mut tx,
        tenant,
        inserted.id,
        merged,
        merged_count,
        Some((seeded.other_user, "user".to_owned())),
        json!({}),
    )
    .await
    .expect("reopen the rejected proposal");
    tx.commit().await.expect("commit");
    assert_eq!(reopened.source, "propose");
    assert_eq!(reopened.state, "proposed");
    assert_eq!(reopened.independent_count, 3);
}

/// Round 7: reopening a legacy rejected lesson with `fingerprint IS NULL` fills the
/// fingerprint from the statement, so the row joins `uq_lesson_fingerprint`.
#[tokio::test]
async fn reopening_a_legacy_rejected_lesson_sets_its_fingerprint() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let reviewer = reviewer(&db).await;
    let statement = "A legacy rejected lesson without a fingerprint";
    let old_a = Uuid::now_v7();
    let old_b = Uuid::now_v7();
    let fresh = Uuid::now_v7();
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, \
                             source, reviewed_by, reviewed_at) \
         VALUES ($1, $2, $3, 2, 'rejected', 'propose', $4, now()) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(statement)
    .bind(json!([
        {"kind": "card", "id": old_a},
        {"kind": "card", "id": old_b},
    ]))
    .bind(reviewer)
    .fetch_one(&mut *tx)
    .await
    .expect("insert a legacy rejected row without a fingerprint");
    tx.commit().await.expect("commit");

    let evidence = json!([
        {"kind": "card", "id": old_a},
        {"kind": "card", "id": old_b},
        {"kind": "card", "id": fresh},
    ]);
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let reopened = reopen_rejected_tx(
        &mut tx,
        tenant,
        id,
        evidence,
        3,
        Some((reviewer, "user".to_owned())),
        json!({}),
    )
    .await
    .expect("reopen the legacy rejected lesson");
    tx.commit().await.expect("commit");
    assert_eq!(reopened.state, "proposed");
    assert_eq!(
        reopened.fingerprint.as_deref(),
        Some(statement_fingerprint(statement).as_str()),
        "reopen fills a missing fingerprint from the statement"
    );

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let duplicate = sqlx::query(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, source, \
                             fingerprint) \
         VALUES ($1, 'a different statement', $2, 2, 'propose', $3)",
    )
    .bind(tenant.as_uuid())
    .bind(json!([{"run_id": "r-1"}, {"run_id": "r-2"}]))
    .bind(statement_fingerprint(statement))
    .execute(&mut *tx)
    .await
    .expect_err("the unique fingerprint index refuses a second row");
    let database = duplicate
        .as_database_error()
        .unwrap_or_else(|| panic!("expected a unique violation, got {duplicate}"));
    assert_eq!(database.constraint(), Some("uq_lesson_fingerprint"));
    tx.rollback().await.expect("rollback");
}

/// Round 7: adopting a legacy execution lesson with `fingerprint IS NULL` fills the
/// fingerprint from the statement, so the row joins `uq_lesson_fingerprint`.
#[tokio::test]
async fn adopting_a_legacy_execution_lesson_sets_its_fingerprint() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let statement = "A legacy zero-ref execution lesson without a fingerprint";
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, source) \
         VALUES ($1, $2, '[]'::jsonb, 0, 'proposed', 'execution') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(statement)
    .fetch_one(&mut *tx)
    .await
    .expect("insert a legacy execution row without a fingerprint");
    tx.commit().await.expect("commit");

    let evidence = vec![
        ResolvedEvidence {
            kind: "card".to_owned(),
            id: Uuid::now_v7(),
            anchor: "card:1".to_owned(),
        },
        ResolvedEvidence {
            kind: "run".to_owned(),
            id: Uuid::now_v7(),
            anchor: "run:1".to_owned(),
        },
    ];
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let adopted = adopt_execution_lesson_tx(&mut tx, tenant, id, &evidence, None, json!({}))
        .await
        .expect("adopt the legacy execution lesson");
    tx.commit().await.expect("commit");
    assert_eq!(adopted.source, "propose");
    assert_eq!(adopted.state, "proposed");
    assert_eq!(adopted.independent_count, 2);
    assert_eq!(
        adopted.fingerprint.as_deref(),
        Some(statement_fingerprint(statement).as_str()),
        "adoption fills a missing fingerprint from the statement"
    );

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let duplicate = sqlx::query(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, source, \
                             fingerprint) \
         VALUES ($1, 'a different statement', $2, 2, 'propose', $3)",
    )
    .bind(tenant.as_uuid())
    .bind(json!([{"run_id": "r-1"}, {"run_id": "r-2"}]))
    .bind(statement_fingerprint(statement))
    .execute(&mut *tx)
    .await
    .expect_err("the unique fingerprint index refuses a second row");
    let database = duplicate
        .as_database_error()
        .unwrap_or_else(|| panic!("expected a unique violation, got {duplicate}"));
    assert_eq!(database.constraint(), Some("uq_lesson_fingerprint"));
    tx.rollback().await.expect("rollback");
}

/// Round 7: recording a failed root run's execution lesson matches a legacy pre-fingerprint
/// proposal (`fingerprint IS NULL`) by its trimmed statement and returns that row instead of
/// inserting a second execution lesson.
#[tokio::test]
async fn record_execution_lesson_matches_a_legacy_fingerprint_null_lesson() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "lesson-legacy-exec").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant id");
    let statement = "A legacy pre-fingerprint proposal with no run lesson";
    // Surrounding whitespace in the stored row makes the match exercise the `btrim(statement)`
    // trim on the legacy row rather than passing by exact byte equality.
    let legacy_statement = format!("  {statement}  ");
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let legacy: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, programme_id, statement, evidence, independent_count, \
                             state, source) \
         VALUES ($1, $2, $3, $4, 2, 'proposed', 'propose') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(seeded.programme)
    .bind(&legacy_statement)
    .bind(json!([
        {"kind": "card", "id": seeded.card},
        {"kind": "run", "id": seeded.run},
    ]))
    .fetch_one(&mut *tx)
    .await
    .expect("seed a legacy proposal without a fingerprint");
    tx.commit().await.expect("commit");

    sqlx::query("UPDATE run SET status = 'failed', error_class = 'tool_error' WHERE id = $1")
        .bind(seeded.run)
        .execute(&db.super_pool)
        .await
        .expect("mark the seeded run failed");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let recorded = record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: seeded.run,
            card_id: Some(seeded.card),
            programme_id: Some(seeded.programme),
            statement: statement.to_owned(),
            recorded_by: Some(seeded.user),
            proposer_kind: Some("service".to_owned()),
            meta: json!({"trigger": "failed_run"}),
        },
    )
    .await
    .expect("record the failed run's execution lesson");
    tx.commit().await.expect("commit");
    assert_eq!(
        recorded.id, legacy,
        "a legacy fingerprint-NULL row is returned instead of a second lesson"
    );
    let rows: Vec<(Uuid, Option<String>, String)> = sqlx::query_as(
        "SELECT id, fingerprint, source FROM lesson \
          WHERE tenant_id = $1 AND btrim(statement) = $2 ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(statement)
    .fetch_all(&db.super_pool)
    .await
    .expect("lessons carrying the statement");
    assert_eq!(rows.len(), 1, "only the legacy row exists: {rows:?}");
    assert_eq!(rows[0].0, legacy);
    assert_eq!(rows[0].1, None, "the legacy row stays fingerprint-NULL");
    assert_eq!(rows[0].2, "propose");
}
