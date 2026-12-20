//! SPEC_V2 §5.8 (D69): a work package is a card of the `delivery` type **or** a card a
//! `wbs_node(kind='work_package')` links to. The link is a fact about the work, not a type name,
//! so delivery work carried under another card type still owes both gates (conveyor#1459, DG.4).
//!
//! `cargo test -p conveyor-actions --test work_package_scope`.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, Precondition, invoke, registry,
};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

const APP_KEY: &str = "conveyor-test";

fn request_with(
    actor: Uuid,
    action: &str,
    input: Value,
    precondition: Option<Precondition>,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some(format!("rid-scope-{}", Uuid::now_v7())),
        trace_id: Some("trace-scope".to_owned()),
        depth: 0,
        app_key: APP_KEY.to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    request_with(actor, action, input, None)
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    request: InvokeRequest,
) -> Result<InvokeOutcome, ActionError> {
    invoke(&pg.runtime, registry(), seeded.tenant, request).await
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    (pg, seeded)
}

/// A delivery project, its board, and the `active` and `done` lanes.
async fn project_board_and_lanes(
    pg: &support::Pg,
    seeded: &support::Seeded,
) -> (String, String, String, String) {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "projects.create",
            json!({
                "title": format!("Scope {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery"
            }),
        ),
    )
    .await
    .expect("create the project");
    assert_eq!(created.status, 201, "{}", created.body);
    let project = text(output(&created.body), "id");
    let view = call(
        pg,
        seeded,
        request(seeded.user_id, "projects.get", json!({ "id": project })),
    )
    .await
    .expect("read the project");
    assert_eq!(view.status, 200, "{}", view.body);
    let board_id = text(&output(&view.body)["boards"][0], "id");
    let board = call(
        pg,
        seeded,
        request(seeded.user_id, "boards.get", json!({ "id": board_id })),
    )
    .await
    .expect("read the board");
    assert_eq!(board.status, 200, "{}", board.body);
    let lists = output(&board.body)["lists"]
        .as_array()
        .expect("the board's lanes");
    let lane = |kind: &str| {
        lists
            .iter()
            .find(|row| row["list"]["kind"] == kind)
            .map(|row| text(&row["list"], "id"))
            .unwrap_or_else(|| panic!("no {kind} lane in {}", board.body))
    };
    (project, board_id, lane("active"), lane("done"))
}

async fn create_card_of_type(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: &str,
    lane: &str,
    card_type: &str,
) -> (String, i64) {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "cards.create",
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Scope card {}", Uuid::now_v7().simple()),
                "card_type_code": card_type
            }),
        ),
    )
    .await
    .expect("create the card");
    assert_eq!(created.status, 201, "{}", created.body);
    let card = text(output(&created.body), "id");
    let version = output(&created.body)["version"].as_i64().unwrap_or(1);
    (card, version)
}

fn ready_dor() -> Value {
    json!({
        "independent": {"met": true, "evidence": "no blocked-by link"},
        "negotiable": {"met": true, "evidence": "outcome fixed; approach settled at delivery"},
        "valuable": {"met": true, "evidence": "the story's so-that names the benefit"},
        "estimable": {"met": true, "evidence": "baseline and every file are named"},
        "small": {"met": true, "evidence": "one work package, one run"},
        "testable": {"met": true, "evidence": "every scenario carries @verify"},
    })
}

async fn put_spec(pg: &support::Pg, seeded: &support::Seeded, card: &str) -> InvokeOutcome {
    call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "cards.spec_put",
            json!({
                "card_id": card,
                "story_persona": "a delivery team",
                "story_action": "the work package to carry its acceptance",
                "story_benefit": "done is judged per scenario, not by a checkbox",
                "feature": "Feature: the work package\n  @verify=S1\n  Scenario: the one part\n    Given a work package\n    When it runs\n    Then it is judged\n",
                "dor": ready_dor(),
            }),
        ),
    )
    .await
    .expect("the spec write runs")
}

async fn create_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
) -> Result<InvokeOutcome, ActionError> {
    call(
        pg,
        seeded,
        request(seeded.user_id, "runs.create", json!({ "card_id": card })),
    )
    .await
}

async fn link_work_package(pg: &support::Pg, seeded: &support::Seeded, project: &str, card: &str) {
    let linked = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "wbs.create",
            json!({
                "project_id": project,
                "kind": "work_package",
                "title": "Ship it",
                "card_id": card
            }),
        ),
    )
    .await
    .expect("link the work-package node");
    assert_eq!(linked.status, 201, "{}", linked.body);
}

async fn move_to_done(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
    version: i64,
    done: &str,
) -> Result<InvokeOutcome, ActionError> {
    call(
        pg,
        seeded,
        request_with(
            seeded.user_id,
            "cards.move",
            json!({ "id": card, "list_id": done }),
            Some(Precondition::Version(version)),
        ),
    )
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delivery_card_under_another_type_code_needs_the_link() {
    let (pg, seeded) = fixture().await;
    let (project, board, active, done) = project_board_and_lanes(&pg, &seeded).await;

    // A `feature` card is not a work package by type; without the link neither gate applies.
    let (unlinked, _unlinked_version) =
        create_card_of_type(&pg, &seeded, &board, &active, "feature").await;
    let unlinked_run = create_run(&pg, &seeded, &unlinked)
        .await
        .expect("an unlinked feature card starts a run without a spec");
    assert_eq!(unlinked_run.status, 201, "{}", unlinked_run.body);

    // The same type, linked to a work-package WBS node, is a work package. The DoR applies...
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "feature").await;
    link_work_package(&pg, &seeded, &project, &card).await;
    let refused = create_run(&pg, &seeded, &card)
        .await
        .expect_err("the linked card owes an INVEST-ready spec before its run starts");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_dor_unmet");

    // ...and, once the spec exists, the DoD: entering done needs the approved scenario gate.
    let spec = put_spec(&pg, &seeded, &card).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready linked card starts its run");
    assert_eq!(run.status, 201, "{}", run.body);
    let refused = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("the linked card owes the per-scenario card_done gate");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "card_done_criteria_unmet");
}
