//! #1749 M5V W1 — the project and timeline foundation, stored-document half of
//! `@verify=M5V.1` (`docs/plans/merqi/M5V/video-editor-design.md` §3–§4, §11 W1).
//!
//! The media (`stored document + web URL`) half is W3; these tests prove the half W1 owns:
//! a `video_project` card opens with exactly one revision-1 `studio.timeline/1` document, the
//! document is canonical and structurally valid, and a second tenant reads neither the card nor
//! the timeline. The second test proves the one-timeline-per-card rule (`409 timeline_exists`).
//!
//! `cargo test -p conveyor-actions --test studio_media -- --nocapture`.

mod support;

use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    pg: support::Pg,
    alice: support::Seeded,
    bob: support::Seeded,
    board_id: Uuid,
    list_id: Uuid,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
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
    actor: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &fx.pg.runtime,
        registry(),
        actor.tenant,
        request(actor, action, input),
    )
    .await
}

/// `@verify=M5V.1` (stored-document half): one project opens with one revision-1 timeline, and
/// the second tenant reads neither row.
#[tokio::test(flavor = "multi_thread")]
async fn a_video_project_opens_with_one_revision_one_timeline_and_is_tenant_isolated() {
    let fx = fixture().await;
    let created = invoke_as(
        &fx,
        &fx.alice,
        "studio.project_create",
        json!({
            "board_id": fx.board_id,
            "list_id": fx.list_id,
            "name": "Launch film",
            "description": "A 60-second launch cut",
        }),
    )
    .await
    .expect("studio.project_create succeeds");
    assert_eq!(created.status, 201, "{:?}", created.body);
    let card_id = uuid_of(&created.body, "card_id");
    let timeline_id = uuid_of(&created.body, "timeline_document_id");
    assert_eq!(
        created.body["output"]["version"], 1,
        "the timeline is created at revision 1: {:?}",
        created.body
    );

    // The project read returns the card, its settings, the timeline pointer and an empty bin.
    let project = invoke_as(
        &fx,
        &fx.alice,
        "studio.project_get",
        json!({"card_id": card_id}),
    )
    .await
    .expect("studio.project_get succeeds");
    let output = &project.body["output"];
    assert_eq!(output["card"]["id"], card_id.to_string());
    assert_eq!(output["card"]["card_type_code"], "video_project");
    assert_eq!(output["card"]["settings"]["schema"], "studio.project/1");
    assert_eq!(output["timeline"]["id"], timeline_id.to_string());
    assert_eq!(output["timeline"]["version"], 1);
    assert_eq!(output["role"], "admin");
    assert_eq!(output["media"], json!([]), "no media is imported in W1");
    assert!(output["last_render"].is_null());

    // The timeline read returns the canonical body at revision 1.
    let timeline = invoke_as(
        &fx,
        &fx.alice,
        "studio.timeline_get",
        json!({"document_id": timeline_id}),
    )
    .await
    .expect("studio.timeline_get succeeds");
    let output = &timeline.body["output"];
    assert_eq!(output["version"], 1);
    assert_eq!(output["revision_seq"], 1);
    assert_eq!(output["named_versions"], json!([]));
    assert_eq!(output["body"]["schema"], "studio.timeline/1");
    assert_eq!(output["body"]["timebase"]["ticks_per_second"], 90000);
    assert_eq!(
        output["body"]["timebase"]["frame_rate"],
        json!([30000, 1001])
    );
    assert_eq!(output["body"]["duration_ticks"], 0);
    let tracks = output["body"]["tracks"]
        .as_array()
        .expect("the body carries a track array");
    assert_eq!(tracks.len(), 5, "the standard preset's five tracks");

    // Exactly one revision is written, at seq 1, and the body on the row is the canonical text.
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the revision count");
    let revisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2",
    )
    .bind(fx.alice.tenant_id)
    .bind(timeline_id)
    .fetch_one(&mut *tx)
    .await
    .expect("count the timeline revisions");
    let (body, category): (String, String) =
        sqlx::query_as("SELECT body, category FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(fx.alice.tenant_id)
            .bind(timeline_id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the timeline row");
    tx.commit().await.expect("commit the revision count");
    assert_eq!(revisions, 1, "one created revision at seq 1");
    assert_eq!(category, "timeline");
    let parsed: Value = serde_json::from_str(&body).expect("the stored body parses");
    assert_eq!(parsed["schema"], "studio.timeline/1");
    assert_eq!(
        body,
        conveyor_domain::compare::canonical_json(&parsed),
        "the body is stored as canonical JSON"
    );

    // Tenant isolation: the second tenant reads neither the project nor the timeline.
    let project_refusal = invoke_as(
        &fx,
        &fx.bob,
        "studio.project_get",
        json!({"card_id": card_id}),
    )
    .await
    .expect_err("another tenant cannot read the project");
    assert_eq!(project_refusal.status, 404, "{project_refusal:?}");
    let timeline_refusal = invoke_as(
        &fx,
        &fx.bob,
        "studio.timeline_get",
        json!({"document_id": timeline_id}),
    )
    .await
    .expect_err("another tenant cannot read the timeline");
    assert_eq!(timeline_refusal.status, 404, "{timeline_refusal:?}");
}

/// The project owns exactly one active timeline: a second create is refused `timeline_exists`.
#[tokio::test(flavor = "multi_thread")]
async fn a_second_timeline_on_the_same_project_is_refused() {
    let fx = fixture().await;
    let created = invoke_as(
        &fx,
        &fx.alice,
        "studio.project_create",
        json!({
            "board_id": fx.board_id,
            "list_id": fx.list_id,
            "name": "One timeline",
        }),
    )
    .await
    .expect("studio.project_create succeeds");
    let card_id = uuid_of(&created.body, "card_id");
    let refusal = invoke_as(
        &fx,
        &fx.alice,
        "studio.timeline_create",
        json!({"card_id": card_id}),
    )
    .await
    .expect_err("a second active timeline is refused");
    assert_eq!(refusal.status, 409, "{refusal:?}");
    assert_eq!(refusal.code, "timeline_exists", "{refusal:?}");
}
