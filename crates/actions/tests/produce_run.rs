//! conveyor#2064 P5 — `produce.run`: a committed blueprint becomes a published workflow and a run.
//!
//! The scenarios pin the whole contract: the first call publishes `produce.<blueprint>` and starts
//! a run whose steps follow the blueprint's order; a second call reuses the same published
//! workflow (no version churn); and an unknown blueprint or a missing phase input is a typed 422
//! naming the field. A blueprint with a procedure-bound phase needs a card-scoped run: card-less
//! is refused up front with `produce.procedure_requires_card`, while an unbound blueprint stays
//! card-less capable and its one-live-project-run rule surfaces as a 409 (the last test).
//!
//! `cargo test -p conveyor-actions --test produce_run`.

mod support;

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

/// The published procedure the `course` blueprint's outline phase binds.
const COURSE_PROCEDURE: &str = "merqi.produce.authoring";

/// A fresh database with the dev catalogue seeded (projects.create needs a board template) and
/// the procedure the `course` blueprint's bound phase names, published.
async fn fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    support::publish_sop(&running, COURSE_PROCEDURE).await;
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

/// The `course` blueprint's four phases, each with an (empty) caller input.
fn course_phases() -> Value {
    json!({
        "outline": {},
        "per_lesson_compilation": {},
        "stitch": {},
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
    let card_id = card(&running, &project_id, "Course run").await;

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
        ["outline", "per_lesson_compilation", "stitch", "thumbnail"]
    );
    assert_eq!(
        definition["nodes"][0]["kind"], "procedure",
        "the blueprint's bound outline phase compiles to a procedure step"
    );
    assert_eq!(
        definition["nodes"][0]["procedure_key"], COURSE_PROCEDURE,
        "the procedure step carries the published procedure key"
    );
    assert_eq!(
        definition["nodes"][0]["inputs"], "{{ run.inputs.phases.outline }}",
        "the caller's input travels as the procedure node's input template"
    );
    assert!(
        definition["nodes"][0].get("action").is_none(),
        "a procedure step carries no action"
    );
    assert_eq!(definition["edges"].as_array().expect("edges").len(), 3);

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
    let card_id = card(&running, &project_id, "Course draft").await;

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
                "card_id": card_id,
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
        ["outline", "per_lesson_compilation", "stitch", "thumbnail"]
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

/// A procedure-bound blueprint needs a card-scoped run: the procedure node starts a child
/// procedure under the parent run and the workflow executor requires a card for that edge. A
/// card-less `produce.run` is refused up front with `produce.procedure_requires_card` naming the
/// phase, and writes no workflow or run row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_less_procedure_bound_blueprint_is_refused_by_name() {
    let (pg, _seeded, running) = fixture().await;
    let project_id = project(&running, "Produce card-less procedure").await;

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
            Some("rid-prn-cardless-procedure"),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        codes(&body).contains(&"produce.procedure_requires_card".to_owned()),
        "the refusal names its code: {body}"
    );
    let errors = body["errors"].as_array().expect("field errors");
    let detail = errors[0]["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("outline"),
        "the refusal names the procedure-bound phase: {body}"
    );
    assert!(
        detail.contains("card_id"),
        "the refusal names the missing field: {body}"
    );

    let runs: i64 = sqlx::query_scalar("SELECT count(*) FROM run")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count runs");
    assert_eq!(runs, 0, "the refusal wrote no run row");
    let workflows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM workflow WHERE key = 'produce.course'")
            .fetch_one(&pg.super_pool)
            .await
            .expect("count workflows");
    assert_eq!(
        workflows, 0,
        "the refusal wrote no workflow row before the card check"
    );
}

/// A card-scoped run of a procedure-bound phase actually executes as a procedure step: the
/// workflow tick starts a child procedure under the parent run and step, and the phase settles
/// when the child succeeds.
// @verify=BP7.2 — the blueprint's bound phases run as procedure steps through the workflow executor.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_scoped_bound_phase_executes_as_a_procedure_step() {
    let (pg, seeded, running) = fixture().await;
    let project_id = project(&running, "Produce procedure execution").await;
    let card_id = card(&running, &project_id, "Bound phase").await;

    // The child process the bound phase names. The fixture already published a SOP under the
    // same key for publish validation; this process is what `start_procedure` starts at runtime.
    let step_sop = support::publish_sop(&running, "course.authoring.step").await;
    let (status, body) = running
        .invoke(
            "processes.create",
            "dev:alice",
            json!({
                "key": COURSE_PROCEDURE,
                "title": "Course authoring child",
                "steps": [{
                    "action": "cards.get",
                    "procedure_id": step_sop,
                    "input_template": {"id": "{{card.id}}"}
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let process_id = id_of(output(&body), "id");
    let (status, body) = running
        .invoke(
            "processes.publish",
            "dev:alice",
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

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
            Some("rid-prn-exec"),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = id_of(output(&body), "id");
    let run_uuid = Uuid::parse_str(&run_id).expect("run id");

    // One tick runs the bound outline phase: it starts the child procedure and parks on it.
    conveyor_actions::workflow::node::execute_node(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_uuid,
    )
    .await
    .unwrap_or_else(|failure| panic!("workflow tick: {}", failure.message));

    let (node_id, action, status, step_id, step_output): (
        Option<String>,
        String,
        String,
        Uuid,
        Value,
    ) = sqlx::query_as(
        "SELECT node_id, action, status, id, output FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(run_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the outline run_step row");
    assert_eq!(node_id.as_deref(), Some("outline"));
    assert_eq!(
        action, COURSE_PROCEDURE,
        "the procedure step records its procedure key"
    );
    assert_eq!(
        status, "running",
        "the bound phase is parked on its child procedure"
    );
    let child_id = step_output["child_run_id"]
        .as_str()
        .expect("the step records its child run id")
        .to_owned();
    let child_uuid = Uuid::parse_str(&child_id).expect("child run id");

    let (parent_run, child_workflow_step, depth, child_status, child_step): (
        Option<Uuid>,
        Option<Uuid>,
        i32,
        String,
        Option<Uuid>,
    ) = sqlx::query_as(
        "SELECT parent_run_id, workflow_step_id, depth, status, step_id FROM run
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(child_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the child procedure run");
    assert_eq!(
        parent_run,
        Some(run_uuid),
        "the child procedure runs under the blueprint run"
    );
    assert_eq!(
        child_workflow_step,
        Some(step_id),
        "the run-tree edge names the bound phase's run_step"
    );
    assert_eq!(depth, 1, "a child sits one level below its parent");
    assert_eq!(child_status, "running");
    assert_eq!(
        child_step, None,
        "a workflow child names no process_step (the edge is a run_step, 0037)"
    );

    // Execute the child procedure's step, then tick the parent once: the bound phase settles.
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        child_uuid,
        1,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("child step: {}", failure.message));
    conveyor_actions::workflow::node::execute_node(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_uuid,
    )
    .await
    .unwrap_or_else(|failure| panic!("settling tick: {}", failure.message));

    let (status, output): (String, Value) = sqlx::query_as(
        "SELECT status, output FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(run_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the settled outline row");
    assert_eq!(
        status, "succeeded",
        "the bound phase succeeds once its child procedure does"
    );
    assert_eq!(output["child_run_id"], json!(child_id));
}

/// The store's rule, surfaced: a card-less run is project-scoped and one live run per project is
/// permitted (`uq_run_project_live`, migration 0023), so the second start is a 409. An unbound
/// analysis blueprint (`website_review`) stays card-less capable.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_live_project_scoped_run_is_a_conflict() {
    let (_pg, _seeded, running) = fixture().await;
    let project_id = project(&running, "Produce one live").await;

    let input = json!({
        "blueprint": "website_review",
        "project_id": project_id,
        "phases": {
            "capture": {},
            "analyse": {},
            "slide_plan": {},
            "slides": {},
            "report": {},
        },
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
