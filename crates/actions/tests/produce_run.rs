//! conveyor#2064 P5 — `produce.run`: a committed blueprint becomes a published workflow and a run.
//!
//! The scenarios pin the whole contract: the first call publishes `produce.<blueprint>` and starts
//! a run whose steps follow the blueprint's order; a second call reuses the same published
//! workflow (no version churn); and an unknown blueprint or a missing phase input is a typed 422
//! naming the field. The last test pins the store's own rule — one live card-less run per project —
//! so the 409 is a documented contract, not a surprise.
//!
//! `cargo test -p conveyor-actions --test produce_run`.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, key: &str) -> String {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("{key} is missing from {value}"))
        .to_owned()
}

fn codes(body: &Value) -> Vec<String> {
    body["errors"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row["code"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// A fresh database with the dev catalogue seeded (projects.create needs a board template).
async fn fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    // WP-M6 (D3): blueprints/audits invoke decks.render, which enforces the approval-policy
    // gate; this fixture admits it through an earned waiver (gate suite: deck_policy.rs).
    support::allow_action(&pg, seeded.tenant, "decks.render").await;
    support::allow_action(&pg, seeded.tenant, "produce.deck").await;
    let running = support::Running::start(&pg).await;
    (pg, seeded, running)
}

/// Create a project (with its board and lists).
async fn project(running: &support::Running, title: &str) -> String {
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": title}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    id_of(output(&created), "id")
}

/// Create one `feature` card in the project's second lane.
async fn card(running: &support::Running, project_id: &str, name: &str) -> String {
    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let boards = output(&view)["boards"].as_array().expect("boards");
    let board_id = id_of(&boards[0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let list_id = id_of(&output(&board)["lists"][1]["list"], "id");
    let (status, created) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_id,
                "list_id": list_id,
                "name": name,
                "card_type_code": "feature"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    id_of(output(&created), "id")
}

/// The `course` blueprint's five phases, each with an (empty) caller input.
fn course_phases() -> Value {
    json!({
        "outline": {},
        "per_lesson_compilation": {},
        "stitch": {},
        "growth_bundle": {},
        "thumbnail": {},
    })
}

/// The run's workflow: key, status and document, read straight from the store.
async fn run_workflow(pg: &support::Pg, run_id: &str) -> (Uuid, String, String, Value) {
    let run_id = Uuid::parse_str(run_id).expect("run uuid");
    sqlx::query_as(
        "SELECT w.id, w.key, w.status, w.definition
           FROM run r JOIN workflow w ON w.id = r.workflow_id
          WHERE r.id = $1",
    )
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the run names a workflow")
}

/// PRB.5.1 — the first call publishes `produce.course` and starts a run in blueprint order.
// @verify=PRB.5.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_blueprint_starts_a_run_whose_steps_follow_the_blueprint() {
    let (pg, _seeded, running) = fixture().await;
    let project_id = project(&running, "Produce run").await;

    let (status, body) = running
        .invoke(
            "produce.run",
            "dev:alice",
            json!({
                "blueprint": "course",
                "project_id": project_id,
                "phases": course_phases(),
            }),
            None,
            None,
            Some("rid-prn-1"),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run = output(&body);
    assert_eq!(run["status"], "running", "{run}");
    assert_eq!(run["project_id"].as_str(), Some(project_id.as_str()));

    let (workflow_id, key, wf_status, definition) = run_workflow(&pg, &id_of(run, "id")).await;
    assert_eq!(key, "produce.course");
    assert_eq!(wf_status, "published");
    let ids: Vec<&str> = definition["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .map(|node| node["id"].as_str().expect("node id"))
        .collect();
    assert_eq!(
        ids,
        [
            "outline",
            "per_lesson_compilation",
            "stitch",
            "growth_bundle",
            "thumbnail"
        ]
    );
    assert_eq!(
        definition["nodes"][0]["action"], "produce.script",
        "the run's first step is the blueprint's first action"
    );
    assert_eq!(
        definition["nodes"][0]["input_template"]["lessons"],
        "{{ run.inputs.phases.outline.lessons }}",
        "the outline phase's authored params carry the caller's syllabus as a run input"
    );
    assert_eq!(definition["edges"].as_array().expect("edges").len(), 4);

    // The run row names that workflow and exactly one tick was enqueued for it. Counting the job
    // row (not its status) is race-free: the executor may already have claimed it.
    let queued: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE payload->>'run_id' = $1")
        .bind(id_of(run, "id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("count jobs");
    assert_eq!(queued, 1, "one tick per run");

    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM workflow WHERE key = 'produce.course'")
            .fetch_one(&pg.super_pool)
            .await
            .expect("count workflows");
    assert_eq!(rows, 1, "one published workflow: {workflow_id}");
}

/// A draft at the key but no published row: the find-or-create branch publishes the next version
/// (a reuse would run the unpublished draft; a collision would have `create_draft_tx` fail).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_draft_at_the_key_is_published_as_the_next_version() {
    let (pg, _seeded, running) = fixture().await;
    let project_id = project(&running, "Produce draft").await;

    // The caller's own draft occupies v1. `produce.run` must not reuse an unpublished row.
    let (status, body) = running
        .invoke(
            "workflows.create",
            "dev:alice",
            json!({
                "key": "produce.course",
                "title": "A hand-written draft",
                "definition": {"schema": 1, "nodes": [
                    {"id": "outline", "kind": "action", "action": "produce.script",
                     "input_template": {}}
                ], "edges": []},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["version"], 1, "the draft is v1: {body}");

    let (status, body) = running
        .invoke(
            "produce.run",
            "dev:alice",
            json!({
                "blueprint": "course",
                "project_id": project_id,
                "phases": course_phases(),
            }),
            None,
            None,
            Some("rid-prn-draft"),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run = output(&body);
    assert_eq!(run["status"], "running", "{run}");
    assert_eq!(run["project_id"].as_str(), Some(project_id.as_str()));

    let (workflow_id, key, wf_status, definition) = run_workflow(&pg, &id_of(run, "id")).await;
    assert_eq!(key, "produce.course");
    assert_eq!(wf_status, "published", "the run names the published row");
    let version: i64 = sqlx::query_scalar("SELECT version FROM workflow WHERE id = $1")
        .bind(workflow_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the published version");
    assert_eq!(version, 2, "the draft held v1, so the published row is v2");
    let ids: Vec<&str> = definition["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .map(|node| node["id"].as_str().expect("node id"))
        .collect();
    assert_eq!(
        ids,
        [
            "outline",
            "per_lesson_compilation",
            "stitch",
            "growth_bundle",
            "thumbnail"
        ]
    );

    let rows: Vec<(i64, String)> = sqlx::query_as(
        "SELECT version, status FROM workflow WHERE key = 'produce.course' ORDER BY version",
    )
    .fetch_all(&pg.super_pool)
    .await
    .expect("the versions of the key");
    assert_eq!(
        rows,
        vec![(1, "draft".to_owned()), (2, "published".to_owned())],
        "the caller's draft stays at v1; the run's row is the published v2"
    );
}

/// PRB.5.2 — a second run reuses the published workflow; no version 2 appears.
// @verify=PRB.5.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_run_reuses_the_published_workflow() {
    let (pg, _seeded, running) = fixture().await;
    let project_id = project(&running, "Produce reuse").await;
    let first_card = card(&running, &project_id, "First").await;
    let second_card = card(&running, &project_id, "Second").await;

    let mut runs = Vec::new();
    for (index, card_id) in [first_card, second_card].into_iter().enumerate() {
        let rid = format!("rid-prn-reuse-{index}");
        let (status, body) = running
            .invoke(
                "produce.run",
                "dev:alice",
                json!({
                    "blueprint": "course",
                    "project_id": project_id,
                    "card_id": card_id,
                    "phases": course_phases(),
                }),
                None,
                None,
                Some(rid.as_str()),
            )
            .await;
        assert_eq!(status, 201, "{body}");
        runs.push(id_of(output(&body), "id"));
    }

    let first = run_workflow(&pg, &runs[0]).await;
    let second = run_workflow(&pg, &runs[1]).await;
    assert_eq!(first.0, second.0, "both runs name the same workflow");
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM workflow WHERE key = 'produce.course'")
            .fetch_one(&pg.super_pool)
            .await
            .expect("count workflows");
    assert_eq!(rows, 1, "no second version was created");
}

/// PRB.5.3 — an unknown blueprint and a missing phase input are refused by name.
// @verify=PRB.5.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_blueprint_and_missing_phase_input_are_typed_refusals() {
    let (pg, _seeded, running) = fixture().await;
    let project_id = project(&running, "Produce refusals").await;

    let (status, body) = running
        .invoke(
            "produce.run",
            "dev:alice",
            json!({"blueprint": "nope", "project_id": project_id, "phases": {}}),
            None,
            None,
            Some("rid-prn-unknown"),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        codes(&body).contains(&"produce.blueprint_unknown".to_owned()),
        "{body}"
    );

    let (status, body) = running
        .invoke(
            "produce.run",
            "dev:alice",
            json!({
                "blueprint": "course",
                "project_id": project_id,
                "phases": {"stitch": {}},
            }),
            None,
            None,
            Some("rid-prn-missing"),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        codes(&body).contains(&"produce.phase_input_missing".to_owned()),
        "{body}"
    );

    let (status, body) = running
        .invoke(
            "produce.run",
            "dev:alice",
            json!({
                "blueprint": "course",
                "project_id": project_id,
                "phases": {"not_a_phase": {}},
            }),
            None,
            None,
            Some("rid-prn-unknown-phase"),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        codes(&body).contains(&"produce.phase_input_unknown".to_owned()),
        "{body}"
    );

    // No refused call wrote a run row.
    let runs: i64 = sqlx::query_scalar("SELECT count(*) FROM run")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count runs");
    assert_eq!(runs, 0, "a refusal wrote run state");
}

/// A card-less `produce.run` of a blueprint whose phase binds a published procedure is refused
/// up front with `produce.procedure_requires_card`, naming the blueprint and the phase. The
/// handler calls this guard before any workflow or run write; the test drives the guard directly
/// because no committed blueprint binds a procedure.
///
/// @verify=UF4.1 — a card-less procedure-bound blueprint is refused by name.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn card_less_procedure_bound_blueprint_refused_by_name() {
    use std::collections::BTreeMap;

    use conveyor_domain::process::ActionFacts;
    use conveyor_workflow::definition::{NodeKindTag, PublishFacts, validate_publish};

    let (_pg, _seeded, running) = fixture().await;
    let project_id = project(&running, "Produce card-less procedure").await;

    // The bound procedure key is published in the tenant, so publish validation — which runs
    // before the card check in `produce.run` — accepts the compiled definition.
    const PROCEDURE: &str = "merqi.produce.authoring";
    support::publish_sop(&running, PROCEDURE).await;

    // Build an in-memory blueprint whose outline phase binds the published procedure. No
    // committed blueprint binds one (`crates/produce/tests/define.rs` pins the committed phases
    // unbound), so this drives the handler's own refusal guard — `produce.run` calls exactly
    // `procedure_requires_card` — with a real compiled definition and the live registry.
    let names = conveyor_actions::registry().names();
    let loaded =
        conveyor_produce::manifest::load_all(&names).expect("the committed blueprints load");
    let mut blueprint = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "course")
        .expect("course is committed")
        .clone();
    blueprint
        .phases
        .iter_mut()
        .find(|phase| phase.id == "outline")
        .expect("course has an outline phase")
        .procedure_key = Some(PROCEDURE.to_owned());
    let phases: BTreeMap<String, Value> = blueprint
        .phases
        .iter()
        .map(|phase| (phase.id.clone(), json!({})))
        .collect();
    let definition = conveyor_produce::define::build(&blueprint, &phases)
        .expect("the procedure-bound blueprint compiles");
    assert_eq!(
        definition.nodes[0].kind,
        NodeKindTag::Procedure,
        "the bound outline phase compiles to a procedure node"
    );

    // The bound procedure is published, so publish validation accepts the definition: the card
    // check is the only refusal left to fire.
    let actions: Vec<ActionFacts> = conveyor_actions::registry()
        .iter()
        .map(|spec| ActionFacts {
            name: spec.name.to_string(),
            idempotent: spec.idempotent,
        })
        .collect();
    let procedures = vec![PROCEDURE.to_owned()];
    validate_publish(
        &definition,
        &PublishFacts {
            actions: &actions,
            procedures: &procedures,
            gates: &[],
        },
    )
    .expect("the bound procedure key is published");

    let refusal = conveyor_actions::produce::procedure_requires_card(&blueprint, &definition, None)
        .expect_err("a card-less procedure-bound run is refused");
    assert_eq!(refusal.status, 422, "the refusal is a 422: {refusal:?}");
    assert_eq!(
        refusal.code, "action-invalid-input",
        "the refusal is the typed schema refusal: {refusal:?}"
    );
    assert_eq!(
        refusal.errors.len(),
        1,
        "the refusal carries one field error: {refusal:?}"
    );
    let error = &refusal.errors[0];
    assert_eq!(error.field, "card_id", "{refusal:?}");
    assert_eq!(
        error.code, "produce.procedure_requires_card",
        "the field error carries the refusal's own code: {refusal:?}"
    );
    assert!(
        error.detail.contains("course"),
        "the refusal names the blueprint: {refusal:?}"
    );
    assert!(
        error.detail.contains("outline"),
        "the refusal names the procedure-bound phase: {refusal:?}"
    );
    assert!(
        error.detail.contains("card_id"),
        "the refusal names the missing field: {refusal:?}"
    );

    // A card-scoped run of the same blueprint passes the guard.
    let card_id = card(&running, &project_id, "Bound phase").await;
    let card_uuid = Uuid::parse_str(&card_id).expect("card id");
    conveyor_actions::produce::procedure_requires_card(&blueprint, &definition, Some(card_uuid))
        .expect("a card-scoped run of a procedure-bound blueprint is allowed");
}

/// The store's rule, surfaced: a card-less run is project-scoped and one live run per project is
/// permitted (`uq_run_project_live`, migration 0023), so the second start is a 409.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_live_project_scoped_run_is_a_conflict() {
    let (_pg, _seeded, running) = fixture().await;
    let project_id = project(&running, "Produce one live").await;

    let input = json!({
        "blueprint": "course",
        "project_id": project_id,
        "phases": course_phases(),
    });
    let (status, body) = running
        .invoke(
            "produce.run",
            "dev:alice",
            input.clone(),
            None,
            None,
            Some("rid-prn-live-1"),
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "produce.run",
            "dev:alice",
            input,
            None,
            None,
            Some("rid-prn-live-2"),
        )
        .await;
    assert_eq!(
        status, 409,
        "a second card-less live run is refused: {body}"
    );
}
