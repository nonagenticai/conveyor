//! T8 (#79) P1.3 — the database itself refuses a lesson with one independent reference.
//!
//! The action is not the only writer: a migration, a retro or a repair script can reach the
//! table directly. `0069_lesson_lifecycle.sql` carries `CHECK (independent_count <> 1)`, so the
//! same rule holds without the action layer. Zero (an execution/retro record awaiting its second
//! reference) and two or more (a reviewable proposal) are both accepted.
//!
//! `cargo test -p conveyor-store --test lesson`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::lesson::{
    LessonStoreError, NewLesson, ResolvedEvidence, insert_tx, promote_tx, review_tx,
    statement_fingerprint,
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

/// Transaction atomicity: if promotion fails at the final lesson update — after the governed
/// asset and the source projection were already written in the transaction — rolling back leaves
/// the lesson `reviewed` with no asset, source or passage rows behind.
#[tokio::test]
async fn a_failed_promotion_rolls_back_the_asset_and_source_projection() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let reviewer = reviewer(&db).await;
    let statement = "a lesson that fails mid-promotion";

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
    let reviewed = review_tx(&mut tx, tenant, inserted.id, "approved", reviewer, None)
        .await
        .expect("review");
    tx.commit().await.expect("commit");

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
        assert_eq!(count, 0, "{table} has no rows after the failed promotion");
    }
}
