//! #1749 M5V W8 — collaboration and permissions, `@verify=M5V.7`
//! (`docs/plans/merqi/M5V/video-editor-design.md` §9, §11 W8).
//!
//! Two editors share one timeline without a silent overwrite: the second save at a stale base is
//! refused `409 version_mismatch` with the `studio.conflict/1` per-path diff, rebased with a dry
//! run and written as the next revision. Presence is the invocation log's heartbeat
//! (`studio.presence_report`) read back by `studio.presence_list`; comments are the project
//! card's existing message thread with the timeline timecode in `meta.studio`; a viewer's
//! `studio.*` write is the action layer's `403 action-forbidden`; and a second tenant reads
//! neither the project, the timeline, the presence roster nor the comment.
//!
//! `cargo test -p conveyor-actions --test studio_collab -- --nocapture`.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    pg: support::Pg,
    alice: support::Seeded,
    bob: support::Seeded,
    carol: support::Seeded,
    eve: support::Seeded,
    board_id: Uuid,
    list_id: Uuid,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    // One tenant (dev-a) with an owner/editor (alice, admin), an editor (bob, member) and a
    // viewer (carol); a second tenant (dev-b) with its own admin (eve).
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-a", "bob", "Bob").await;
    let carol = support::seed(&pg, "dev-a", "carol", "Carol").await;
    let eve = support::seed(&pg, "dev-b", "eve", "Eve").await;
    for (member, role) in [(&bob, "member"), (&carol, "viewer")] {
        sqlx::query("UPDATE membership SET role = $1 WHERE tenant_id = $2 AND user_id = $3")
            .bind(role)
            .bind(alice.tenant_id)
            .bind(member.user_id)
            .execute(&pg.owner)
            .await
            .expect("set the member's tenant role");
    }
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
        bob,
        carol,
        eve,
        board_id,
        list_id,
    }
}

fn request(seeded: &support::Seeded, role: Role, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

async fn invoke_as(
    fx: &Fixture,
    seeded: &support::Seeded,
    role: Role,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &fx.pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded, role, action, input),
    )
    .await
}

/// A `video_project` card and its revision-1 timeline, through the real action.
async fn project(fx: &Fixture) -> (Uuid, Uuid) {
    let created = invoke_as(
        fx,
        &fx.alice,
        Role::Admin,
        "studio.project_create",
        json!({
            "board_id": fx.board_id,
            "list_id": fx.list_id,
            "name": "Collaboration film",
        }),
    )
    .await
    .expect("studio.project_create succeeds");
    let card_id = created.body["output"]["card_id"]
        .as_str()
        .expect("card_id")
        .parse()
        .expect("a uuid");
    let timeline_id = created.body["output"]["timeline_document_id"]
        .as_str()
        .expect("timeline_document_id")
        .parse()
        .expect("a uuid");
    (card_id, timeline_id)
}

async fn apply(
    fx: &Fixture,
    seeded: &support::Seeded,
    role: Role,
    document_id: Uuid,
    expected_version: u64,
    patch: Value,
    dry_run: bool,
) -> Result<InvokeOutcome, conveyor_actions::ActionError> {
    invoke_as(
        fx,
        seeded,
        role,
        "studio.timeline_apply",
        json!({
            "document_id": document_id,
            "expected_version": expected_version,
            "patch": patch,
            "dry_run": dry_run,
        }),
    )
    .await
}

async fn timeline(fx: &Fixture, seeded: &support::Seeded, role: Role, id: Uuid) -> Value {
    invoke_as(
        fx,
        seeded,
        role,
        "studio.timeline_get",
        json!({"document_id": id}),
    )
    .await
    .expect("studio.timeline_get succeeds")
    .body["output"]
        .clone()
}

/// The revision rows for one document, ascending:
/// `(seq, label, stored post-image)`.
async fn revisions(fx: &Fixture, document_id: Uuid) -> Vec<(i32, String, Value)> {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the revision read");
    let rows: Vec<(i32, String, Value)> = sqlx::query_as(
        "SELECT seq, label, content FROM revision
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

/// One revision row's stored post-image body: the snapshot carries the canonical body text
/// under `body`, not the parsed object.
fn revision_body(content: &Value) -> Value {
    serde_json::from_str(
        content["body"]
            .as_str()
            .expect("the revision carries a body string"),
    )
    .expect("the revision body parses")
}

/// A tenant seat the card thread is anchored to.
async fn seat(fx: &Fixture) -> Uuid {
    let created = invoke_as(
        fx,
        &fx.alice,
        Role::Admin,
        "positions.create",
        json!({
            "chain": "line",
            "scope_kind": "tenant",
            "holder_user_id": fx.alice.user_id,
            "title": "Video editor",
        }),
    )
    .await
    .expect("positions.create succeeds");
    created.body["output"]["id"]
        .as_str()
        .expect("the seat id")
        .parse()
        .expect("a uuid")
}

// ── M5V.7 ────────────────────────────────────────────────────────────────────────────────

/// A stale save is refused with the per-path diff, replayed by a dry run against the head and
/// written as the next revision — never a silent last-writer-wins (§9.2).
#[tokio::test]
async fn a_stale_save_is_refused_with_the_diff_and_rebased_to_the_next_revision() {
    let fx = fixture().await;
    let (_card, document) = project(&fx).await;

    // Alice saves first: revision 2.
    let first = apply(
        &fx,
        &fx.alice,
        Role::Admin,
        document,
        1,
        json!([{"op": "replace", "path": "/tracks/0/name", "value": "A-roll (alice)"}]),
        false,
    )
    .await
    .expect("alice's save writes revision 2");
    assert_eq!(first.body["output"]["version"], 2);

    // Bob saves against revision 1: refused 409 with the studio.conflict/1 diff.
    let stale = apply(
        &fx,
        &fx.bob,
        Role::Member,
        document,
        1,
        json!([{"op": "replace", "path": "/tracks/0/name", "value": "A-roll (bob)"}]),
        false,
    )
    .await
    .expect_err("the stale save is refused");
    assert_eq!(stale.status, 409);
    assert_eq!(stale.code, "version_mismatch");
    let conflict = stale
        .current
        .as_ref()
        .expect("the conflict body rides the current member");
    assert_eq!(conflict["schema"], "studio.conflict/1");
    assert_eq!(conflict["base_version"], 1);
    assert_eq!(conflict["head_version"], 2);
    assert_eq!(conflict["ops"][0]["path"], "/tracks/0/name");
    assert_eq!(conflict["paths"][0]["path"], "/tracks/0/name");
    assert_eq!(conflict["paths"][0]["base"], "A-roll");
    assert_eq!(conflict["paths"][0]["head"], "A-roll (alice)");
    assert_eq!(conflict["paths"][0]["incoming"], "A-roll (bob)");
    // The refusal wrote nothing: the head is still alice's revision 2.
    let head = timeline(&fx, &fx.bob, Role::Member, document).await;
    assert_eq!(head["version"], 2);
    assert_eq!(head["body"]["tracks"][0]["name"], "A-roll (alice)");

    // The rebase: a dry run at the head replays the same operation without writing.
    let dry = apply(
        &fx,
        &fx.bob,
        Role::Member,
        document,
        2,
        json!([{"op": "replace", "path": "/tracks/0/name", "value": "A-roll (bob)"}]),
        true,
    )
    .await
    .expect("the dry-run rebase answers");
    assert_eq!(dry.body["output"]["dry_run"].as_bool(), Some(true));
    assert!(dry.body["output"]["conflict"].is_null());
    assert_eq!(dry.body["output"]["version"], 3);
    assert_eq!(
        dry.body["output"]["body"]["tracks"][0]["name"],
        "A-roll (bob)"
    );
    assert_eq!(
        revisions(&fx, document).await.len(),
        2,
        "the dry run wrote no revision"
    );

    // The retry is a normal revision at the new head.
    let rebased = apply(
        &fx,
        &fx.bob,
        Role::Member,
        document,
        2,
        json!([{"op": "replace", "path": "/tracks/0/name", "value": "A-roll (bob)"}]),
        false,
    )
    .await
    .expect("the rebased save writes revision 3");
    assert_eq!(rebased.body["output"]["version"], 3);

    let rows = revisions(&fx, document).await;
    assert_eq!(rows.len(), 3, "created + alice + the rebased bob save");
    assert_eq!(
        revision_body(&rows[1].2)["tracks"][0]["name"],
        "A-roll (alice)"
    );
    assert_eq!(
        revision_body(&rows[2].2)["tracks"][0]["name"],
        "A-roll (bob)"
    );
    let head = timeline(&fx, &fx.alice, Role::Admin, document).await;
    assert_eq!(head["version"], 3);
    assert_eq!(head["body"]["tracks"][0]["name"], "A-roll (bob)");
}

/// Presence is the recent invocation heartbeat and comments are the card thread's notes with
/// the timeline timecode in `meta.studio` (§9.3, §9.4).
#[tokio::test]
async fn presence_and_timecoded_comments_are_visible_to_both_editors() {
    let fx = fixture().await;
    let (card, document) = project(&fx).await;

    // Both editors' heartbeats land; the viewer's read is allowed too.
    for (member, role) in [(&fx.alice, Role::Admin), (&fx.bob, Role::Member)] {
        let report = invoke_as(
            &fx,
            member,
            role,
            "studio.presence_report",
            json!({"document_id": document, "cursor_ticks": 90000}),
        )
        .await
        .expect("studio.presence_report succeeds");
        assert!(
            report.body["output"]["seen_at"]
                .as_str()
                .is_some_and(|s| !s.is_empty()),
            "the heartbeat answers its instant: {}",
            report.body
        );
    }
    let roster = invoke_as(
        &fx,
        &fx.carol,
        Role::Viewer,
        "studio.presence_list",
        json!({"document_id": document}),
    )
    .await
    .expect("the viewer reads the roster");
    assert_eq!(roster.body["output"]["ttl_s"], 30);
    let members = roster.body["output"]["members"]
        .as_array()
        .expect("members[]");
    let ids: Vec<String> = members
        .iter()
        .filter_map(|member| member["user_id"].as_str().map(str::to_owned))
        .collect();
    assert!(
        ids.contains(&fx.alice.user_id.to_string()),
        "alice is present: {}",
        roster.body
    );
    assert!(
        ids.contains(&fx.bob.user_id.to_string()),
        "bob is present: {}",
        roster.body
    );
    let names: Vec<&str> = members
        .iter()
        .filter_map(|member| member["name"].as_str())
        .collect();
    assert!(
        names.contains(&"Alice") && names.contains(&"Bob"),
        "{names:?}"
    );
    assert!(
        members
            .iter()
            .all(|member| member["last_seen"].as_str().is_some()),
        "every member carries last-seen: {}",
        roster.body
    );

    // The comment is the project card's existing thread; the timecode rides meta.studio.
    let seat = seat(&fx).await;
    let thread = invoke_as(
        &fx,
        &fx.alice,
        Role::Admin,
        "messages.open_thread",
        json!({"subject_kind": "card", "subject_id": card, "position_id": seat}),
    )
    .await
    .expect("the card thread opens");
    let thread_id = thread.body["output"]["id"].as_str().expect("thread id");
    let note = invoke_as(
        &fx,
        &fx.bob,
        Role::Member,
        "messages.post",
        json!({
            "thread_id": thread_id,
            "to_position_id": seat,
            "intent": "inform",
            "body": "Tighten the cut at the reveal",
            "meta": {
                "studio": {
                    "document_id": document,
                    "timecode_ticks": 1_350_000,
                    "clip_id": "clip_reveal",
                    "track_id": "trk_video_1",
                }
            },
        }),
    )
    .await
    .expect("the timecoded comment posts");
    assert_eq!(
        note.body["output"]["meta"]["studio"]["timecode_ticks"],
        1_350_000
    );
    assert_eq!(note.body["output"]["body"], "Tighten the cut at the reveal");

    // Both editors read the same note rows in the same thread.
    for (member, role) in [(&fx.alice, Role::Admin), (&fx.bob, Role::Member)] {
        let listed = invoke_as(
            &fx,
            member,
            role,
            "messages.list",
            json!({"thread_id": thread_id}),
        )
        .await
        .expect("the thread log reads");
        let notes = listed.body["output"]["messages"]
            .as_array()
            .expect("messages[]");
        assert_eq!(notes.len(), 1, "{}", listed.body);
        assert_eq!(notes[0]["body"], "Tighten the cut at the reveal");
        assert_eq!(
            notes[0]["meta"]["studio"]["document_id"],
            document.to_string()
        );
        assert_eq!(notes[0]["meta"]["studio"]["timecode_ticks"], 1_350_000);
        assert_eq!(notes[0]["meta"]["studio"]["clip_id"], "clip_reveal");
    }
    // The card-subject read finds the thread.
    let threads = invoke_as(
        &fx,
        &fx.alice,
        Role::Admin,
        "messages.list",
        json!({"subject_kind": "card", "subject_id": card}),
    )
    .await
    .expect("the card thread list reads");
    assert!(
        threads.body["output"]["threads"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|row| row["id"] == thread_id)),
        "{}",
        threads.body
    );

    // A comment whose document is outside the tenant is the studio's typed 404, not a note.
    let foreign = invoke_as(
        &fx,
        &fx.eve,
        Role::Admin,
        "messages.post",
        json!({
            "to_position_id": seat,
            "intent": "inform",
            "body": "cross-tenant comment",
            "meta": {"studio": {"document_id": document, "timecode_ticks": 0}},
        }),
    )
    .await
    .expect_err("a foreign timeline cannot be commented on");
    assert_eq!(foreign.status, 404);
    assert_eq!(foreign.code, "not_found");
}

/// Viewer writes to `studio.*` are the action layer's named refusal; editor writes are allowed
/// (§9.1: `studio:write` is the two human editing roles, never the viewer or a machine).
#[tokio::test]
async fn viewer_writes_are_refused_and_reads_are_allowed() {
    let fx = fixture().await;
    let (card, document) = project(&fx).await;

    for (action, input) in [
        (
            "studio.timeline_apply",
            json!({
                "document_id": document,
                "expected_version": 1,
                "patch": [{"op": "replace", "path": "/tracks/0/name", "value": "viewer"}],
            }),
        ),
        (
            "studio.project_create",
            json!({"board_id": fx.board_id, "list_id": fx.list_id, "name": "viewer project"}),
        ),
    ] {
        let refused = invoke_as(&fx, &fx.carol, Role::Viewer, action, input)
            .await
            .expect_err("a viewer write is refused");
        assert_eq!(refused.status, 403, "{action}");
        assert_eq!(refused.code, "action-forbidden", "{action}");
    }
    // The refused write wrote nothing.
    assert_eq!(revisions(&fx, document).await.len(), 1);

    // `studio:write` is the two human editing roles literally: the machine tenant-admin role
    // does not hold it either (design §9.1; it proposes, never applies).
    let machine = invoke_as(
        &fx,
        &fx.alice,
        Role::KataExecutor,
        "studio.timeline_apply",
        json!({
            "document_id": document,
            "expected_version": 1,
            "patch": [{"op": "replace", "path": "/tracks/0/name", "value": "machine"}],
        }),
    )
    .await
    .expect_err("a machine role cannot edit the timeline");
    assert_eq!(machine.status, 403);
    assert_eq!(machine.code, "action-forbidden");
    assert_eq!(revisions(&fx, document).await.len(), 1);

    // The viewer's studio reads still work: the project (with its role) and the timeline.
    let project = invoke_as(
        &fx,
        &fx.carol,
        Role::Viewer,
        "studio.project_get",
        json!({"card_id": card}),
    )
    .await
    .expect("the viewer reads the project");
    assert_eq!(project.body["output"]["role"], "viewer");
    let head = timeline(&fx, &fx.carol, Role::Viewer, document).await;
    assert_eq!(head["version"], 1);
    invoke_as(
        &fx,
        &fx.carol,
        Role::Viewer,
        "studio.presence_report",
        json!({"document_id": document}),
    )
    .await
    .expect("the viewer's heartbeat is a read");

    // A member/editor does hold the write scope (the contrast that makes the refusal the role).
    apply(
        &fx,
        &fx.bob,
        Role::Member,
        document,
        1,
        json!([{"op": "replace", "path": "/tracks/0/name", "value": "A-roll (editor)"}]),
        false,
    )
    .await
    .expect("an editor writes");
}

/// Every studio read resolves in the caller's tenant: a cross-tenant card, timeline or presence
/// target is a typed 404, never a store error leak (§9.5).
#[tokio::test]
async fn a_second_tenant_reads_nothing() {
    let fx = fixture().await;
    let (card, document) = project(&fx).await;

    for (action, input) in [
        ("studio.project_get", json!({"card_id": card})),
        ("studio.timeline_get", json!({"document_id": document})),
        (
            "studio.timeline_revisions",
            json!({"document_id": document, "limit": 10}),
        ),
        ("studio.presence_list", json!({"document_id": document})),
        ("studio.presence_report", json!({"document_id": document})),
        (
            "studio.timeline_apply",
            json!({
                "document_id": document,
                "expected_version": 1,
                "patch": [{"op": "replace", "path": "/tracks/0/name", "value": "eve"}],
            }),
        ),
    ] {
        let refused = invoke_as(&fx, &fx.eve, Role::Admin, action, input)
            .await
            .expect_err("a foreign id resolves to 404");
        assert_eq!(refused.status, 404, "{action}: {refused:?}");
        assert_eq!(refused.code, "not_found", "{action}");
    }
    // And tenant A's head is untouched.
    let head = timeline(&fx, &fx.alice, Role::Admin, document).await;
    assert_eq!(head["version"], 1);
    assert_eq!(head["body"]["tracks"][0]["name"], "A-roll");
}
