//! #1749 M5V W2 — the timeline engine and history, `@verify=M5V.2` and `@verify=M5V.9`
//! (`docs/plans/merqi/M5V/video-editor-design.md` §4.6–§4.7, §11 W2).
//!
//! The patch engine is a closed RFC 6902 subset against the revisioned `studio.timeline/1`
//! document: trim, split, a cross-track move and a transition each write exactly one revision
//! with its operation record; undo copies the prior body into a new version and redo copies the
//! edited body back. A named version restores exactly and the restore is itself a revision.
//! The typed refusals are proved too: a stale save carries the `studio.conflict/1` diff, a
//! locked track is `409 track_locked`, a failed `test` aborts the whole apply, a dry run writes
//! nothing, and an over-cap patch is refused before any read.
//!
//! `cargo test -p conveyor-actions --test studio_timeline -- --nocapture`.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use conveyor_store::document::NewDocument;
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    pg: support::Pg,
    alice: support::Seeded,
    board_id: Uuid,
    list_id: Uuid,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'M5V', 'M5V')
         RETURNING id",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let board_id: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Board', 0) RETURNING id",
    )
    .bind(alice.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board");
    let list_id: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
    )
    .bind(alice.tenant_id)
    .bind(board_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the lane");
    Fixture {
        pg,
        alice,
        board_id,
        list_id,
    }
}

fn request(seeded: &support::Seeded, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

fn uuid_of(body: &Value, field: &str) -> Uuid {
    body["output"][field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {body}"))
        .parse()
        .expect("a uuid")
}

async fn invoke_as(
    fx: &Fixture,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &fx.pg.runtime,
        registry(),
        fx.alice.tenant,
        request(&fx.alice, action, input),
    )
    .await
}

/// Open a project and return its revision-1 timeline id.
async fn project(fx: &Fixture) -> Uuid {
    let created = invoke_as(
        fx,
        "studio.project_create",
        json!({
            "board_id": fx.board_id,
            "list_id": fx.list_id,
            "name": "Launch film",
        }),
    )
    .await
    .expect("studio.project_create succeeds");
    uuid_of(&created.body, "timeline_document_id")
}

/// A committed media document with the given content hash.
async fn media(fx: &Fixture, hash: &str, title: &str) -> Uuid {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the media insert");
    let record = conveyor_store::document::create_document_tx(
        &mut tx,
        fx.alice.tenant,
        &NewDocument {
            id: Uuid::now_v7(),
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(hash.to_owned()),
            body: None,
            external_ref: None,
            meta: json!({"studio": {"role": "media"}}),
            publishable: false,
            category: None,
            unit: None,
            created_by: Some(fx.alice.user_id),
            updated_by: Some(fx.alice.user_id),
        },
    )
    .await
    .expect("create the media document");
    tx.commit().await.expect("commit the media document");
    record.id
}

/// A valid `studio.timeline/1` clip referencing a media document.
fn clip(
    id: &str,
    media_document_id: Uuid,
    media_hash: &str,
    start: u64,
    source_in: u64,
    source_out: u64,
) -> Value {
    json!({
        "id": id,
        "media_document_id": media_document_id,
        "media_hash": media_hash,
        "source_in_ticks": source_in,
        "source_out_ticks": source_out,
        "start_ticks": start,
        "speed": {"num": 1, "den": 1},
        "fit": "cover",
        "volume": 1.0,
    })
}

async fn apply(
    fx: &Fixture,
    document_id: Uuid,
    expected_version: u64,
    patch: Value,
) -> Result<InvokeOutcome, conveyor_actions::ActionError> {
    invoke_as(
        fx,
        "studio.timeline_apply",
        json!({
            "document_id": document_id,
            "expected_version": expected_version,
            "patch": patch,
        }),
    )
    .await
}

async fn timeline(fx: &Fixture, document_id: Uuid) -> Value {
    invoke_as(
        fx,
        "studio.timeline_get",
        json!({"document_id": document_id}),
    )
    .await
    .expect("studio.timeline_get succeeds")
    .body["output"]
        .clone()
}

/// The revision rows for one document: `(seq, label)`, ascending.
async fn revision_rows(fx: &Fixture, document_id: Uuid) -> Vec<(i32, String)> {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the revision read");
    let rows: Vec<(i32, String)> = sqlx::query_as(
        "SELECT seq, label FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2
          ORDER BY seq",
    )
    .bind(fx.alice.tenant_id)
    .bind(document_id)
    .fetch_all(&mut *tx)
    .await
    .expect("read the revisions");
    tx.commit().await.expect("commit the revision read");
    rows
}

/// One revision's stored post-image.
async fn revision_content(fx: &Fixture, document_id: Uuid, seq: i32) -> Value {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the revision read");
    let content: Value = sqlx::query_scalar(
        "SELECT content FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2 AND seq = $3",
    )
    .bind(fx.alice.tenant_id)
    .bind(document_id)
    .bind(seq)
    .fetch_one(&mut *tx)
    .await
    .expect("read the revision content");
    tx.commit().await.expect("commit the revision read");
    content
}

/// `@verify=M5V.2` — trim, split, cross-track move and transition each write a revision with
/// its operation record; undo restores the exact prior body and redo restores the edited body.
#[tokio::test(flavor = "multi_thread")]
async fn a_multi_track_edit_persists_undoes_and_redoes_with_exact_bodies() {
    let fx = fixture().await;
    let timeline_id = project(&fx).await;
    let hash_a = "a".repeat(64);
    let hash_b = "b".repeat(64);
    let media_a = media(&fx, &hash_a, "A-roll").await;
    let media_b = media(&fx, &hash_b, "B-roll").await;

    // Revision 2: the first clip lands on the video track.
    let added = apply(
        &fx,
        timeline_id,
        1,
        json!([{
            "op": "add",
            "path": "/tracks/0/clips/-",
            "value": clip("clip_a", media_a, &hash_a, 0, 0, 1_500_000),
        }]),
    )
    .await
    .expect("the clip add succeeds");
    assert_eq!(added.body["output"]["version"], 2, "{:?}", added.body);

    // Revision 3: trim the clip's tail.
    let trimmed = apply(
        &fx,
        timeline_id,
        2,
        json!([{
            "op": "replace",
            "path": "/tracks/0/clips/0/source_out_ticks",
            "value": 1_200_000,
        }]),
    )
    .await
    .expect("the trim succeeds");
    assert_eq!(trimmed.body["output"]["version"], 3);
    assert_eq!(trimmed.body["output"]["revision_seq"], 3);

    // Revision 4: split — a second clip butts against the first.
    let split = apply(
        &fx,
        timeline_id,
        3,
        json!([{
            "op": "add",
            "path": "/tracks/0/clips/-",
            "value": clip("clip_b", media_b, &hash_b, 1_200_000, 0, 450_450),
        }]),
    )
    .await
    .expect("the split succeeds");
    assert_eq!(split.body["output"]["version"], 4);

    // Revision 5: move the second clip to the overlay track.
    let moved = apply(
        &fx,
        timeline_id,
        4,
        json!([{
            "op": "move",
            "from": "/tracks/0/clips/1",
            "path": "/tracks/1/clips/0",
        }]),
    )
    .await
    .expect("the cross-track move succeeds");
    assert_eq!(moved.body["output"]["version"], 5);
    let after_move = timeline(&fx, timeline_id).await;
    assert_eq!(
        after_move["body"]["tracks"][0]["clips"]
            .as_array()
            .expect("a clip array")
            .len(),
        1,
        "the video track keeps one clip"
    );
    assert_eq!(
        after_move["body"]["tracks"][1]["clips"][0]["id"], "clip_b",
        "the moved clip lands on the overlay track"
    );

    // Revision 6: a fade out on the first clip. The clip carries no `transition_out` member
    // yet (absent options are skipped in the canonical body), so the RFC 6902 op is `add`.
    let transitioned = apply(
        &fx,
        timeline_id,
        5,
        json!([{
            "op": "add",
            "path": "/tracks/0/clips/0/transition_out",
            "value": {"kind": "fade", "duration_ticks": 30030, "alignment": "center"},
        }]),
    )
    .await
    .expect("the transition succeeds");
    assert_eq!(transitioned.body["output"]["version"], 6);

    let after_transition = timeline(&fx, timeline_id).await;
    assert_eq!(
        after_transition["body"]["tracks"][0]["clips"][0]["transition_out"]["kind"],
        "fade"
    );
    assert_eq!(
        after_transition["body"]["tracks"][0]["clips"][0]["source_out_ticks"], 1_200_000,
        "the trim persisted"
    );

    // Each apply wrote exactly one revision carrying its operation record.
    let rows = revision_rows(&fx, timeline_id).await;
    assert_eq!(
        rows.iter().map(|(seq, _)| *seq).collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 5, 6],
        "one created revision and one per apply"
    );
    let trim_record = revision_content(&fx, timeline_id, 3).await;
    assert_eq!(
        trim_record["meta"]["studio"]["last_operation"]["kind"],
        "apply"
    );
    assert_eq!(
        trim_record["meta"]["studio"]["last_operation"]["ops"][0]["op"], "replace",
        "the trim's operation record rides the revision"
    );
    let move_record = revision_content(&fx, timeline_id, 5).await;
    assert_eq!(
        move_record["meta"]["studio"]["last_operation"]["ops"][0]["op"],
        "move"
    );

    // Undo: a new version whose body equals revision 5 exactly, naming redo seq 6.
    let undo = invoke_as(
        &fx,
        "studio.timeline_revert",
        json!({"document_id": timeline_id, "expected_version": 6, "label": "undo the fade"}),
    )
    .await
    .expect("the undo succeeds");
    assert_eq!(undo.body["output"]["version"], 7);
    assert_eq!(undo.body["output"]["revision_seq"], 7);
    assert_eq!(undo.body["output"]["restored_from_seq"], 5);
    let after_undo = timeline(&fx, timeline_id).await;
    let undo_record = revision_content(&fx, timeline_id, 7).await;
    assert_eq!(
        undo_record["meta"]["studio"]["last_operation"]["kind"], "undo",
        "the undo names itself"
    );
    assert_eq!(
        undo_record["meta"]["studio"]["last_operation"]["redo_seq"], 6,
        "the undo names its redo target"
    );

    // Redo: revert to the seq the undo named; the body equals revision 6 exactly.
    let redo = invoke_as(
        &fx,
        "studio.timeline_revert",
        json!({"document_id": timeline_id, "expected_version": 7, "target_seq": 6}),
    )
    .await
    .expect("the redo succeeds");
    assert_eq!(redo.body["output"]["version"], 8);
    assert_eq!(redo.body["output"]["restored_from_seq"], 6);
    let after_redo = timeline(&fx, timeline_id).await;
    let redo_record = revision_content(&fx, timeline_id, 8).await;
    assert_eq!(
        redo_record["meta"]["studio"]["last_operation"]["kind"], "redo",
        "the redo names itself"
    );

    // The exact-body claim: rebuild the two prior bodies from their revisions and compare.
    let revision_five = revision_content(&fx, timeline_id, 5).await;
    let revision_six = revision_content(&fx, timeline_id, 6).await;
    let body_five: Value =
        serde_json::from_str(revision_five["body"].as_str().expect("a body string"))
            .expect("the revision body parses");
    let body_six: Value =
        serde_json::from_str(revision_six["body"].as_str().expect("a body string"))
            .expect("the revision body parses");
    assert_eq!(
        after_undo["body"], body_five,
        "undo restores the exact prior body"
    );
    assert_eq!(
        after_redo["body"], body_six,
        "redo restores the exact edited body"
    );

    // The history read is newest first.
    let listed = invoke_as(
        &fx,
        "studio.timeline_revisions",
        json!({"document_id": timeline_id}),
    )
    .await
    .expect("studio.timeline_revisions succeeds");
    let revisions = listed.body["output"]["revisions"]
        .as_array()
        .expect("a revision array");
    assert_eq!(revisions.len(), 8);
    assert_eq!(revisions[0]["seq"], 8);
    assert_eq!(revisions[0]["label"], "restored");
    assert_eq!(revisions[1]["seq"], 7);
    assert_eq!(revisions[1]["operation"]["kind"], "undo");
    assert_eq!(revisions[7]["seq"], 1);
}

/// `@verify=M5V.9` — a named version restores exactly after later edits; the restore is
/// recorded as a new revision.
#[tokio::test(flavor = "multi_thread")]
async fn a_named_version_restores_exactly_as_a_new_revision() {
    let fx = fixture().await;
    let timeline_id = project(&fx).await;
    let hash = "a".repeat(64);
    let media_a = media(&fx, &hash, "A-roll").await;

    // Revision 2 names the first cut.
    let named = invoke_as(
        &fx,
        "studio.timeline_apply",
        json!({
            "document_id": timeline_id,
            "expected_version": 1,
            "name_version": "first cut",
            "patch": [{
                "op": "add",
                "path": "/tracks/0/clips/-",
                "value": clip("clip_a", media_a, &hash, 0, 0, 1_500_000),
            }],
        }),
    )
    .await
    .expect("the named apply succeeds");
    assert_eq!(named.body["output"]["version"], 2);
    let first_cut = timeline(&fx, timeline_id).await;
    assert_eq!(
        first_cut["named_versions"][0]["name"], "first cut",
        "the name lands on the new revision"
    );
    assert_eq!(first_cut["named_versions"][0]["revision_seq"], 2);

    // Revision 3 edits past the named cut.
    let later = apply(
        &fx,
        timeline_id,
        2,
        json!([{
            "op": "replace",
            "path": "/tracks/0/clips/0/volume",
            "value": 0.4,
        }]),
    )
    .await
    .expect("the later edit succeeds");
    assert_eq!(later.body["output"]["version"], 3);
    let edited = timeline(&fx, timeline_id).await;
    assert_eq!(edited["body"]["tracks"][0]["clips"][0]["volume"], 0.4);

    // A name is unique per timeline: reusing it without replace is refused.
    let reused = apply(
        &fx,
        timeline_id,
        3,
        json!([{
            "op": "replace",
            "path": "/tracks/0/clips/0/volume",
            "value": 0.2,
        }]),
    )
    .await;
    assert!(reused.is_ok(), "the plain apply succeeds");
    let reuse = invoke_as(
        &fx,
        "studio.timeline_apply",
        json!({
            "document_id": timeline_id,
            "expected_version": 4,
            "name_version": "first cut",
            "patch": [{
                "op": "replace",
                "path": "/tracks/0/clips/0/volume",
                "value": 0.1,
            }],
        }),
    )
    .await
    .expect_err("a duplicate name is refused");
    assert_eq!(reuse.status, 409, "{reuse:?}");
    assert_eq!(reuse.code, "name_exists");

    // Restore the named cut: a new revision whose body equals revision 2 exactly.
    let restored = invoke_as(
        &fx,
        "studio.timeline_restore",
        json!({
            "document_id": timeline_id,
            "expected_version": 4,
            "name": "first cut",
        }),
    )
    .await
    .expect("the restore succeeds");
    assert_eq!(restored.body["output"]["version"], 5);
    assert_eq!(restored.body["output"]["revision_seq"], 5);
    assert_eq!(restored.body["output"]["restored_from_seq"], 2);
    let after_restore = timeline(&fx, timeline_id).await;
    assert_eq!(
        after_restore["body"], first_cut["body"],
        "the restore copies the named post-image exactly"
    );
    assert_eq!(
        after_restore["named_versions"][0]["revision_seq"], 2,
        "without replace the name keeps its seq"
    );
    let rows = revision_rows(&fx, timeline_id).await;
    assert_eq!(
        rows.iter()
            .map(|(seq, label)| (*seq, label.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (1, "created"),
            (2, "updated"),
            (3, "updated"),
            (4, "updated"),
            (5, "restored"),
        ],
        "the restore is itself a revision"
    );

    // `replace: true` moves the name to the new revision.
    let replaced = invoke_as(
        &fx,
        "studio.timeline_restore",
        json!({
            "document_id": timeline_id,
            "expected_version": 5,
            "name": "first cut",
            "replace": true,
        }),
    )
    .await
    .expect("the replacing restore succeeds");
    assert_eq!(replaced.body["output"]["version"], 6);
    assert_eq!(replaced.body["output"]["restored_from_seq"], 2);
    let after_replace = timeline(&fx, timeline_id).await;
    assert_eq!(
        after_replace["body"], first_cut["body"],
        "the replacing restore still copies the post-image exactly"
    );
    assert_eq!(
        after_replace["named_versions"][0]["revision_seq"], 6,
        "replace moves the name to the new seq"
    );

    // An unknown name is a typed 404.
    let unknown = invoke_as(
        &fx,
        "studio.timeline_restore",
        json!({"document_id": timeline_id, "expected_version": 6, "name": "no such cut"}),
    )
    .await
    .expect_err("an unknown name is refused");
    assert_eq!(unknown.status, 404, "{unknown:?}");
}

/// The typed refusals: a stale save carries the conflict diff, a locked track is
/// `409 track_locked`, and a failed `test` aborts the whole apply with no revision.
#[tokio::test(flavor = "multi_thread")]
async fn version_mismatch_locked_track_and_failed_test_are_typed_and_write_nothing() {
    let fx = fixture().await;
    let timeline_id = project(&fx).await;
    let hash = "a".repeat(64);
    let media_a = media(&fx, &hash, "A-roll").await;
    apply(
        &fx,
        timeline_id,
        1,
        json!([{
            "op": "add",
            "path": "/tracks/0/clips/-",
            "value": clip("clip_a", media_a, &hash, 0, 0, 1_500_000),
        }]),
    )
    .await
    .expect("the clip add succeeds");

    // A save at the wrong base is refused with the conflict diff.
    let stale = invoke_as(
        &fx,
        "studio.timeline_apply",
        json!({
            "document_id": timeline_id,
            "expected_version": 1,
            "patch": [{"op": "replace", "path": "/tracks/0/locked", "value": true}],
        }),
    )
    .await
    .expect_err("the stale save is refused");
    assert_eq!(stale.status, 409, "{stale:?}");
    assert_eq!(stale.code, "version_mismatch");
    let conflict = stale
        .current
        .as_ref()
        .expect("the conflict body rides the current member");
    assert_eq!(conflict["schema"], "studio.conflict/1");
    assert_eq!(conflict["base_version"], 1);
    assert_eq!(conflict["head_version"], 2);
    assert_eq!(
        conflict["ops"].as_array().expect("the submitted ops").len(),
        1
    );
    assert_eq!(conflict["paths"][0]["path"], "/tracks/0/locked");
    assert_eq!(conflict["paths"][0]["base"], false);
    assert_eq!(conflict["paths"][0]["head"], false);
    assert_eq!(conflict["paths"][0]["incoming"], true);
    assert_eq!(
        timeline(&fx, timeline_id).await["version"],
        2,
        "the stale save wrote nothing"
    );

    // Lock the video track at revision 3.
    apply(
        &fx,
        timeline_id,
        2,
        json!([{"op": "replace", "path": "/tracks/0/locked", "value": true}]),
    )
    .await
    .expect("the lock succeeds");
    let locked = apply(
        &fx,
        timeline_id,
        3,
        json!([{
            "op": "replace",
            "path": "/tracks/0/clips/0/volume",
            "value": 0.5,
        }]),
    )
    .await
    .expect_err("a patch against a locked track is refused");
    assert_eq!(locked.status, 409, "{locked:?}");
    assert_eq!(locked.code, "track_locked");

    // A failed test aborts the whole apply: the replace before it must not survive. Unlock
    // first, so the refusal is the guard and not the lock.
    apply(
        &fx,
        timeline_id,
        3,
        json!([{"op": "replace", "path": "/tracks/0/locked", "value": false}]),
    )
    .await
    .expect("the unlock succeeds");
    let failed = apply(
        &fx,
        timeline_id,
        4,
        json!([
            {"op": "replace", "path": "/tracks/0/clips/0/volume", "value": 0.5},
            {"op": "test", "path": "/tracks/0/clips/0/volume", "value": 0.1},
        ]),
    )
    .await
    .expect_err("the failed test refuses the apply");
    assert_eq!(failed.status, 409, "{failed:?}");
    assert_eq!(failed.code, "patch_test_failed");
    let unchanged = timeline(&fx, timeline_id).await;
    assert_eq!(unchanged["version"], 4, "no revision was written");
    assert_eq!(
        unchanged["body"]["tracks"][0]["clips"][0]["volume"], 1.0,
        "the aborted replace did not survive"
    );
    assert_eq!(revision_rows(&fx, timeline_id).await.len(), 4);
}

/// `@verify=M5V.9` — the lock is a post-image guard, not a path prefix: a whole-`/tracks`
/// replace and a root replace that rewrite a locked track's clips are both `409 track_locked`,
/// and the track's own `locked` flag stays settable.
#[tokio::test(flavor = "multi_thread")]
async fn a_whole_tracks_or_root_replace_cannot_rewrite_a_locked_track() {
    let fx = fixture().await;
    let timeline_id = project(&fx).await;
    let hash = "a".repeat(64);
    let media_a = media(&fx, &hash, "A-roll").await;
    apply(
        &fx,
        timeline_id,
        1,
        json!([{
            "op": "add",
            "path": "/tracks/0/clips/-",
            "value": clip("clip_a", media_a, &hash, 0, 0, 1_500_000),
        }]),
    )
    .await
    .expect("the clip add succeeds");
    apply(
        &fx,
        timeline_id,
        2,
        json!([{"op": "replace", "path": "/tracks/0/locked", "value": true}]),
    )
    .await
    .expect("the lock succeeds");

    let head = timeline(&fx, timeline_id).await;
    let track_id = head["body"]["tracks"][0]["id"]
        .as_str()
        .expect("the track id")
        .to_owned();

    // A replace of the whole /tracks array that rewrites the locked track's clips is refused.
    let mut tracks = head["body"]["tracks"].clone();
    tracks[0]["clips"][0]["volume"] = json!(0.5);
    let whole = apply(
        &fx,
        timeline_id,
        3,
        json!([{"op": "replace", "path": "/tracks", "value": tracks}]),
    )
    .await
    .expect_err("a whole-tracks replace that rewrites a locked track is refused");
    assert_eq!(whole.status, 409, "{whole:?}");
    assert_eq!(whole.code, "track_locked");
    assert!(
        whole.detail.contains(&track_id),
        "the refusal names the track: {whole:?}"
    );

    // A replace of the document root that rewrites the locked track's clips is refused too.
    let mut root = head["body"].clone();
    root["tracks"][0]["clips"][0]["volume"] = json!(0.5);
    let rooted = apply(
        &fx,
        timeline_id,
        3,
        json!([{"op": "replace", "path": "", "value": root}]),
    )
    .await
    .expect_err("a root replace that rewrites a locked track is refused");
    assert_eq!(rooted.status, 409, "{rooted:?}");
    assert_eq!(rooted.code, "track_locked");

    let unchanged = timeline(&fx, timeline_id).await;
    assert_eq!(unchanged["version"], 3, "no revision was written");
    assert_eq!(
        unchanged["body"]["tracks"][0]["clips"][0]["volume"], 1.0,
        "the locked track's clips are untouched"
    );

    // The lock flag itself stays settable — otherwise the track could never be unlocked.
    let unlocked = apply(
        &fx,
        timeline_id,
        3,
        json!([{"op": "replace", "path": "/tracks/0/locked", "value": false}]),
    )
    .await
    .expect("the unlock succeeds");
    assert_eq!(unlocked.body["output"]["version"], 4);
}

/// `@verify=M5V.9` — an `add` at `/tracks` replaces the existing member (RFC 6902 §4.1), so it
/// is the same post-image guard: a full tracks array that rewrites a locked track's clips is
/// `409 track_locked` and writes no revision.
#[tokio::test(flavor = "multi_thread")]
async fn an_add_of_a_whole_tracks_array_cannot_rewrite_a_locked_track() {
    let fx = fixture().await;
    let timeline_id = project(&fx).await;
    let hash = "a".repeat(64);
    let media_a = media(&fx, &hash, "A-roll").await;
    apply(
        &fx,
        timeline_id,
        1,
        json!([{
            "op": "add",
            "path": "/tracks/0/clips/-",
            "value": clip("clip_a", media_a, &hash, 0, 0, 1_500_000),
        }]),
    )
    .await
    .expect("the clip add succeeds");
    apply(
        &fx,
        timeline_id,
        2,
        json!([{"op": "replace", "path": "/tracks/0/locked", "value": true}]),
    )
    .await
    .expect("the lock succeeds");

    let head = timeline(&fx, timeline_id).await;
    let mut tracks = head["body"]["tracks"].clone();
    tracks[0]["clips"][0]["volume"] = json!(0.5);
    let added = apply(
        &fx,
        timeline_id,
        3,
        json!([{"op": "add", "path": "/tracks", "value": tracks}]),
    )
    .await
    .expect_err("an add at /tracks that rewrites a locked track is refused");
    assert_eq!(added.status, 409, "{added:?}");
    assert_eq!(added.code, "track_locked");

    let unchanged = timeline(&fx, timeline_id).await;
    assert_eq!(unchanged["version"], 3, "no revision was written");
    assert_eq!(
        unchanged["body"]["tracks"][0]["clips"][0]["volume"], 1.0,
        "the locked track's clips are untouched"
    );
    assert_eq!(revision_rows(&fx, timeline_id).await.len(), 3);
}

/// `@verify=M5V.9` — an id is stable: a patch that targets a clip's `id` field is
/// `422 id_not_assignable` and writes no revision; a normal edit on the same clip still applies.
#[tokio::test(flavor = "multi_thread")]
async fn a_clip_id_rename_is_refused_and_a_normal_edit_still_applies() {
    let fx = fixture().await;
    let timeline_id = project(&fx).await;
    let hash = "a".repeat(64);
    let media_a = media(&fx, &hash, "A-roll").await;
    apply(
        &fx,
        timeline_id,
        1,
        json!([{
            "op": "add",
            "path": "/tracks/0/clips/-",
            "value": clip("clip_a", media_a, &hash, 0, 0, 1_500_000),
        }]),
    )
    .await
    .expect("the clip add succeeds");

    let renamed = apply(
        &fx,
        timeline_id,
        2,
        json!([{
            "op": "replace",
            "path": "/tracks/0/clips/0/id",
            "value": "clip_renamed",
        }]),
    )
    .await
    .expect_err("a clip id rename is refused");
    assert_eq!(renamed.status, 422, "{renamed:?}");
    assert_eq!(renamed.code, "id_not_assignable");

    let unchanged = timeline(&fx, timeline_id).await;
    assert_eq!(unchanged["version"], 2, "no revision was written");
    assert_eq!(unchanged["body"]["tracks"][0]["clips"][0]["id"], "clip_a");
    assert_eq!(revision_rows(&fx, timeline_id).await.len(), 2);

    // The same clip still accepts a normal field edit.
    let edited = apply(
        &fx,
        timeline_id,
        2,
        json!([{"op": "replace", "path": "/tracks/0/clips/0/volume", "value": 0.5}]),
    )
    .await
    .expect("a normal edit on the same clip applies");
    assert_eq!(edited.body["output"]["version"], 3);
    assert_eq!(
        timeline(&fx, timeline_id).await["body"]["tracks"][0]["clips"][0]["volume"],
        0.5
    );
}

/// `@verify=M5V.9` — id stability is post-image, not path shape: a whole-`/tracks` replace that
/// renames a clip id on an unlocked track is `422 id_not_assignable` and writes no revision.
#[tokio::test(flavor = "multi_thread")]
async fn a_whole_tracks_replace_that_renames_an_unlocked_clip_id_is_refused() {
    let fx = fixture().await;
    let timeline_id = project(&fx).await;
    let hash = "a".repeat(64);
    let media_a = media(&fx, &hash, "A-roll").await;
    apply(
        &fx,
        timeline_id,
        1,
        json!([{
            "op": "add",
            "path": "/tracks/0/clips/-",
            "value": clip("clip_a", media_a, &hash, 0, 0, 1_500_000),
        }]),
    )
    .await
    .expect("the clip add succeeds");

    let head = timeline(&fx, timeline_id).await;
    let mut tracks = head["body"]["tracks"].clone();
    tracks[0]["clips"][0]["id"] = json!("clip_renamed");
    let renamed = apply(
        &fx,
        timeline_id,
        2,
        json!([{"op": "replace", "path": "/tracks", "value": tracks}]),
    )
    .await
    .expect_err("a whole-tracks replace that renames an unlocked clip id is refused");
    assert_eq!(renamed.status, 422, "{renamed:?}");
    assert_eq!(renamed.code, "id_not_assignable");
    assert!(
        renamed.detail.contains("clip_a"),
        "the refusal names the id: {renamed:?}"
    );

    let unchanged = timeline(&fx, timeline_id).await;
    assert_eq!(unchanged["version"], 2, "no revision was written");
    assert_eq!(unchanged["body"]["tracks"][0]["clips"][0]["id"], "clip_a");
    assert_eq!(revision_rows(&fx, timeline_id).await.len(), 2);
}

/// `@verify=M5V.9` — a legitimate removal stays legitimate: an explicit `remove` of the old
/// clip followed by an `add` of a new id applies and writes a revision.
#[tokio::test(flavor = "multi_thread")]
async fn an_explicit_remove_then_add_of_a_new_id_still_applies() {
    let fx = fixture().await;
    let timeline_id = project(&fx).await;
    let hash_a = "a".repeat(64);
    let hash_b = "b".repeat(64);
    let media_a = media(&fx, &hash_a, "A-roll").await;
    let media_b = media(&fx, &hash_b, "B-roll").await;
    apply(
        &fx,
        timeline_id,
        1,
        json!([{
            "op": "add",
            "path": "/tracks/0/clips/-",
            "value": clip("clip_a", media_a, &hash_a, 0, 0, 1_500_000),
        }]),
    )
    .await
    .expect("the clip add succeeds");

    let replaced = apply(
        &fx,
        timeline_id,
        2,
        json!([
            {"op": "remove", "path": "/tracks/0/clips/0"},
            {"op": "add", "path": "/tracks/0/clips/-", "value": clip("clip_b", media_b, &hash_b, 0, 0, 1_500_000)},
        ]),
    )
    .await
    .expect("an explicit remove then add of a new id applies");
    assert_eq!(replaced.body["output"]["version"], 3);

    let after = timeline(&fx, timeline_id).await;
    let clips = after["body"]["tracks"][0]["clips"]
        .as_array()
        .expect("a clip array");
    assert_eq!(clips.len(), 1);
    assert_eq!(clips[0]["id"], "clip_b");
    assert_eq!(revision_rows(&fx, timeline_id).await.len(), 3);
}

/// A dry run answers the would-be body/version or a per-op conflict and writes nothing; it
/// replays a stale patch against the head (the conflict-rebase path of §4.7).
#[tokio::test(flavor = "multi_thread")]
async fn a_dry_run_answers_the_would_be_body_or_conflict_and_writes_nothing() {
    let fx = fixture().await;
    let timeline_id = project(&fx).await;
    let hash = "a".repeat(64);
    let media_a = media(&fx, &hash, "A-roll").await;
    apply(
        &fx,
        timeline_id,
        1,
        json!([{
            "op": "add",
            "path": "/tracks/0/clips/-",
            "value": clip("clip_a", media_a, &hash, 0, 0, 1_500_000),
        }]),
    )
    .await
    .expect("the clip add succeeds");

    // Stale base, dry run: the ops replay against the head and the would-be body comes back.
    let dry = invoke_as(
        &fx,
        "studio.timeline_apply",
        json!({
            "document_id": timeline_id,
            "expected_version": 1,
            "dry_run": true,
            "patch": [{
                "op": "replace",
                "path": "/tracks/0/clips/0/volume",
                "value": 0.6,
            }],
        }),
    )
    .await
    .expect("the dry run succeeds");
    assert_eq!(dry.body["output"]["dry_run"], true);
    assert_eq!(dry.body["output"]["version"], 3, "the would-be version");
    assert_eq!(
        dry.body["output"]["body"]["tracks"][0]["clips"][0]["volume"],
        0.6
    );
    assert_eq!(
        timeline(&fx, timeline_id).await["version"],
        2,
        "the dry run wrote nothing"
    );
    assert_eq!(revision_rows(&fx, timeline_id).await.len(), 2);

    // A dry run whose guard fails answers a per-op conflict instead of a refusal.
    let conflict_run = invoke_as(
        &fx,
        "studio.timeline_apply",
        json!({
            "document_id": timeline_id,
            "expected_version": 1,
            "dry_run": true,
            "patch": [{
                "op": "test",
                "path": "/tracks/0/clips/0/volume",
                "value": 0.1,
            }],
        }),
    )
    .await
    .expect("the dry-run conflict is an answer, not a refusal");
    assert_eq!(conflict_run.body["output"]["dry_run"], true);
    let conflict = &conflict_run.body["output"]["conflict"];
    assert_eq!(conflict["schema"], "studio.conflict/1");
    assert_eq!(conflict["failed_op"], 0);
    assert_eq!(conflict["path"], "/tracks/0/clips/0/volume");
    assert_eq!(
        timeline(&fx, timeline_id).await["version"],
        2,
        "the conflicting dry run wrote nothing"
    );
}

/// The §4.6 caps: at most 64 operations and 256 KiB of canonical patch per apply.
#[tokio::test(flavor = "multi_thread")]
async fn an_over_cap_patch_is_refused() {
    let fx = fixture().await;
    let timeline_id = project(&fx).await;

    let too_many: Vec<Value> = (0..65)
        .map(|_| json!({"op": "test", "path": "/tracks/0/locked", "value": false}))
        .collect();
    let many = apply(&fx, timeline_id, 1, Value::Array(too_many))
        .await
        .expect_err("65 operations are too many");
    assert_eq!(many.status, 422, "{many:?}");
    assert_eq!(many.errors[0].field, "patch");
    assert_eq!(many.errors[0].code, "too_many_ops");

    let huge = apply(
        &fx,
        timeline_id,
        1,
        json!([{
            "op": "replace",
            "path": "/tracks/0/name",
            "value": "x".repeat(300_000),
        }]),
    )
    .await
    .expect_err("a patch over 256 KiB is refused");
    assert_eq!(huge.status, 422, "{huge:?}");
    assert_eq!(huge.errors[0].field, "patch");
    assert_eq!(huge.errors[0].code, "too_large");

    let unchanged = timeline(&fx, timeline_id).await;
    assert_eq!(unchanged["version"], 1);
    assert_eq!(revision_rows(&fx, timeline_id).await.len(), 1);
}
