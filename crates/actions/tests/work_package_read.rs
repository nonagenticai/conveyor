//! A stored work-package spec the current validator refuses (conveyor#1694): a legacy row that
//! carries a `Background:` is refused by ONE typed refusal everywhere it is re-parsed — a `409
//! work_package_spec_unsupported` naming the card and the validator's message — never a `500` and
//! never a misleading `422`. A refused run start writes no run row.
//!
//! `cargo test -p conveyor-actions --test work_package_read`.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, Precondition, invoke, registry,
};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use conveyor_store::work_package_spec::NewWorkPackageSpec;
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
        request_id: Some(format!("rid-read-{}", Uuid::now_v7())),
        trace_id: Some("trace-read".to_owned()),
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
async fn board_and_lanes(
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
                "title": format!("Read {}", Uuid::now_v7().simple()),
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
        request(
            seeded.user_id,
            "boards.get",
            json!({ "id": board_id.clone() }),
        ),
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

/// A `delivery` card type so `cards.create` can name it.
async fn seed_delivery_card_type(pg: &support::Pg, seeded: &support::Seeded) {
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'delivery', 'Delivery')
         ON CONFLICT (tenant_id, code) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the delivery card type");
}

async fn create_delivery_card(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: &str,
    lane: &str,
) -> String {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "cards.create",
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Read card {}", Uuid::now_v7().simple()),
                "card_type_code": "delivery"
            }),
        ),
    )
    .await
    .expect("create the card");
    assert_eq!(created.status, 201, "{}", created.body);
    text(output(&created.body), "id")
}

/// A feature-level `Background:`, as a row written before the validator refused it. The store's
/// `upsert_tx` does not validate, so the legacy row can be inserted directly.
const LEGACY_FEATURE: &str = r#"Feature: a legacy background

  Background:
    Given a shared precondition

  @verify=L1
  Scenario: one scenario
    Given a card
    When the spec is read
    Then the read refuses
"#;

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

async fn insert_legacy_spec(pg: &support::Pg, seeded: &support::Seeded, card: &str) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    conveyor_store::work_package_spec::upsert_tx(
        &mut tx,
        seeded.tenant,
        Uuid::parse_str(card).expect("card id"),
        &NewWorkPackageSpec {
            story_persona: "a delivery team".to_owned(),
            story_action: "read a legacy work-package spec".to_owned(),
            story_benefit: "a legacy row answers one typed refusal".to_owned(),
            feature: LEGACY_FEATURE.to_owned(),
            dor: ready_dor(),
        },
    )
    .await
    .expect("the store inserts a row it does not validate");
    tx.commit().await.expect("commit");
}

/// Create and publish a one-version workflow over the supplied nodes.
async fn published_workflow(pg: &support::Pg, seeded: &support::Seeded, nodes: Value) -> String {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "workflows.create",
            json!({
                "key": format!("read.{}", Uuid::now_v7().simple()),
                "title": "Read workflow",
                "definition": {"schema": 1, "nodes": nodes, "edges": []}
            }),
        ),
    )
    .await
    .expect("create the workflow");
    assert_eq!(created.status, 201, "{}", created.body);
    let workflow_id = text(output(&created.body), "workflow_id");
    let published = call(
        pg,
        seeded,
        request_with(
            seeded.user_id,
            "workflows.publish",
            json!({"workflow_id": workflow_id}),
            Some(Precondition::Version(1)),
        ),
    )
    .await
    .expect("publish the workflow");
    assert_eq!(published.status, 200, "{}", published.body);
    workflow_id
}

async fn run_count(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count runs")
}

fn assert_unsupported(refused: &ActionError, card: &str) {
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(
        refused.code, "work_package_spec_unsupported",
        "{}",
        refused.detail
    );
    assert!(
        refused.detail.contains(card),
        "the refusal names the card: {}",
        refused.detail
    );
    assert!(
        refused.detail.contains("Background"),
        "the refusal carries the validator's message: {}",
        refused.detail
    );
}

/// @verify=spec-legacy-read — reading a stored spec the validator refuses is the typed 409.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn spec_get_refuses_a_stored_background_spec_with_the_typed_409() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (_project, board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    insert_legacy_spec(&pg, &seeded, &card).await;

    let refused = call(
        &pg,
        &seeded,
        request(seeded.user_id, "cards.spec_get", json!({"card_id": card})),
    )
    .await
    .expect_err("a stored Background: is refused on read");
    assert_unsupported(&refused, &card);

    // `cards.get` carries the same read model: the same row refuses there too, and the refusal
    // is the typed 409 rather than the scrubbed 500 the card view once produced.
    let refused_via_card = call(
        &pg,
        &seeded,
        request(seeded.user_id, "cards.get", json!({"id": card})),
    )
    .await
    .expect_err("the card read refuses the same stored row");
    assert_unsupported(&refused_via_card, &card);
}

/// @verify=spec-legacy-run — a run start re-parsing the same row answers the typed 409 and
/// writes no run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn run_start_refuses_a_stored_background_spec_with_the_typed_409() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (project, board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    insert_legacy_spec(&pg, &seeded, &card).await;
    let workflow = published_workflow(
        &pg,
        &seeded,
        json!([{
            "id": "read",
            "kind": "action",
            "action": "cards.get",
            "input_template": {"id": "{{card.id}}"}
        }]),
    )
    .await;

    let refused = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "workflow_runs.start",
            json!({"workflow_id": workflow, "project_id": project, "card_id": card}),
        ),
    )
    .await
    .expect_err("a stored Background: cannot start a run");
    assert_unsupported(&refused, &card);
    assert_eq!(run_count(&pg, &seeded).await, 0, "a refusal wrote no run");
}

/// A feature whose scenario carries a docstring on its Given and a data table on its Then: the
/// structure the read model must carry (conveyor#1694 C2).
const STRUCTURED_FEATURE: &str = r#"Feature: structured steps

  @verify=S2-one
  Scenario: a reviewed scenario reads back as written
    Given a card with a spec
      """
      the authored docstring
      """
    When the spec is read
    Then the step carries its table
      | column | value |
      | kind   | then  |
    And the arrays are unchanged
"#;

/// @verify=spec-structure — `cards.spec_put` then `cards.spec_get` returns each scenario step
/// with its docstring and data table, additively to the given/when/then text arrays.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn spec_put_then_get_returns_each_steps_structure() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (_project, board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;

    let put = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "cards.spec_put",
            json!({
                "card_id": card,
                "story_persona": "a delivery team",
                "story_action": "read a reviewed scenario as written",
                "story_benefit": "the structure survives the round trip",
                "feature": STRUCTURED_FEATURE,
                "dor": ready_dor(),
            }),
        ),
    )
    .await
    .expect("write the structured spec");
    assert_eq!(put.status, 200, "{}", put.body);

    let got = call(
        &pg,
        &seeded,
        request(seeded.user_id, "cards.spec_get", json!({"card_id": card})),
    )
    .await
    .expect("read the structured spec");
    assert_eq!(got.status, 200, "{}", got.body);
    let scenario = &output(&got.body)["scenarios"][0];
    assert_eq!(
        scenario["key"],
        json!("a-reviewed-scenario-reads-back-as-written")
    );
    let steps = scenario["steps"].as_array().expect("the scenario's steps");
    assert_eq!(steps.len(), 4, "{steps:?}");

    assert_eq!(steps[0]["kind"], json!("given"));
    assert_eq!(steps[0]["text"], json!("a card with a spec"));
    assert_eq!(
        steps[0]["docstring"].as_str().map(str::trim),
        Some("the authored docstring"),
        "the Given's docstring is read back: {:?}",
        steps[0]
    );
    assert!(steps[0].get("table").is_none(), "{}", steps[0]);

    assert_eq!(steps[1]["kind"], json!("when"));
    assert_eq!(steps[1]["text"], json!("the spec is read"));
    assert!(steps[1].get("docstring").is_none(), "{}", steps[1]);

    assert_eq!(steps[2]["kind"], json!("then"));
    assert_eq!(steps[2]["text"], json!("the step carries its table"));
    assert_eq!(
        steps[2]["table"],
        json!([["column", "value"], ["kind", "then"]]),
        "the Then's data table is read back with its header row"
    );

    // `And` resolves to the preceding `Then` and keeps its context.
    assert_eq!(steps[3]["kind"], json!("then"));
    assert_eq!(steps[3]["text"], json!("the arrays are unchanged"));

    // Additive: the three text arrays stay exactly as they were.
    assert_eq!(scenario["given"], json!(["a card with a spec"]));
    assert_eq!(scenario["when"], json!(["the spec is read"]));
    assert_eq!(
        scenario["then"],
        json!(["the step carries its table", "the arrays are unchanged"])
    );
}
