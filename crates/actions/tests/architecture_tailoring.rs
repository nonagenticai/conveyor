//! #1593 (0138) — one vocabulary for the programme stage, and the architecture iteration focus
//! matrix that cannot weaken a mandatory gate.
//!
//! Bindings: `@verify=plateau-vocab`, `@verify=plateau-unknown-refused`,
//! `@verify=iteration-focus`, `@verify=iteration-focus-vocab`,
//! `@verify=mandatory-informal-refused` and `@verify=mandatory-gate-regression` (the walk
//! fixture binds `@verify=adm-fixture-plateau` in `adm.spec.ts`). The unit's acceptance command
//! is `cargo-guard.py test -p conveyor-actions --test architecture_tailoring`.

#[path = "support/mod.rs"]
mod support;

#[path = "../../api/tests/architecture_support/mod.rs"]
mod arch;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn stage_fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn create_project(running: &support::Running) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": "A staged project", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// `@verify=plateau-vocab` — the stage moves to `project.programme_stage`, and the meta key is
/// gone.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn programme_stage_vocab() {
    let (pg, running, seeded) = stage_fixture().await;
    let project = create_project(&running).await;

    let (status, body) = running
        .invoke(
            "projects.update",
            TOKEN,
            json!({"id": project, "programme_stage": "delivery"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (stage, meta): (Option<String>, Value) = sqlx::query_as(
        "SELECT programme_stage, meta FROM project WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project).expect("a project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the project row");
    assert_eq!(stage.as_deref(), Some("delivery"));
    assert!(
        meta.get("plateau").is_none(),
        "the stage is a column, not a meta key: {meta}"
    );
}

/// `@verify=plateau-unknown-refused` — a stage outside the three values is a named 422.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn programme_stage_unknown_refused() {
    let (_pg, running, _seeded) = stage_fixture().await;
    let project = create_project(&running).await;

    let (status, body) = running
        .invoke(
            "projects.update",
            TOKEN,
            json!({"id": project, "programme_stage": "operations"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "programme_stage", "{body}");
    assert_eq!(body["errors"][0]["code"], "unknown_stage", "{body}");
}

/// A fixture with the standard seeded and one project.
async fn iteration_fixture() -> (arch::Fixture, String, String) {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let iteration = arch::created(
        &f.running,
        "architecture.iterations_create",
        json!({"project_id": project, "kind": "development", "ordinal": 1}),
        None,
    )
    .await;
    let iteration_id = text(&iteration, "id");
    (f, project, iteration_id)
}

async fn set_focus(
    running: &support::Running,
    iteration: &str,
    artifact_type: &str,
    focus: &str,
) -> (u16, Value) {
    running
        .invoke(
            "architecture.iterations_focus_set",
            TOKEN,
            json!({
                "iteration_id": iteration,
                "artifact_type_id": artifact_type,
                "focus": focus,
            }),
            None,
            None,
            None,
        )
        .await
}

/// The focus cell of one artefact type in an `iterations_get` answer.
fn focus_cell<'a>(detail: &'a Value, artifact_type: &str) -> &'a Value {
    output(detail)["focus"]
        .as_array()
        .unwrap_or_else(|| panic!("the detail has no focus matrix: {detail}"))
        .iter()
        .find(|cell| cell["artifact_type_id"] == artifact_type)
        .unwrap_or_else(|| panic!("the matrix has no cell for {artifact_type}: {detail}"))
}

/// `@verify=iteration-focus` — two set cells are returned and the unset third is blank.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn iteration_focus() {
    let (f, _project, iteration) = iteration_fixture().await;
    let type_one = arch::type_id(&f.running, "principles_catalog").await;
    let type_two = arch::type_id(&f.running, "solution_concept").await;
    let type_blank = arch::type_id(&f.running, "technology_standards").await;

    for (artifact_type, focus) in [(&type_one, "core"), (&type_two, "light")] {
        let (status, body) = set_focus(&f.running, &iteration, artifact_type, focus).await;
        assert_eq!(status, 200, "{body}");
        assert_eq!(text(output(&body), "focus"), focus, "{body}");
    }

    let (status, body) = f
        .running
        .invoke(
            "architecture.iterations_get",
            TOKEN,
            json!({"id": iteration}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(focus_cell(&body, &type_one)["focus"], "core", "{body}");
    assert_eq!(focus_cell(&body, &type_two)["focus"], "light", "{body}");
    assert!(
        focus_cell(&body, &type_blank)["focus"].is_null(),
        "a type without a row is a blank cell: {body}"
    );
}

/// `@verify=iteration-focus-vocab` — a focus outside the three levels is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn iteration_focus_vocab() {
    let (f, _project, iteration) = iteration_fixture().await;
    let artifact_type = arch::type_id(&f.running, "solution_concept").await;

    let (status, body) = set_focus(&f.running, &iteration, &artifact_type, "primary").await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "focus", "{body}");
    assert_eq!(body["errors"][0]["code"], "unknown_focus", "{body}");
}

/// `@verify=mandatory-informal-refused` — a mandatory type cannot be marked informal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mandatory_informal_refused() {
    let (f, _project, iteration) = iteration_fixture().await;
    let mandatory = arch::type_id(&f.running, "principles_catalog").await;

    let (status, body) = set_focus(&f.running, &iteration, &mandatory, "informal").await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "mandatory", "{body}");
    assert_eq!(body["errors"][0]["code"], "mandatory_informal", "{body}");
}

/// `@verify=mandatory-gate-regression` — a core focus does not let a phase close over its
/// mandatory artefact; the gate refuses exactly as it did before #1593.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mandatory_gate_regression() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let iteration = arch::created(
        &f.running,
        "architecture.iterations_create",
        json!({"project_id": project, "kind": "development", "ordinal": 1}),
        None,
    )
    .await;
    let iteration_id = text(&iteration, "id");
    let mandatory = arch::type_id(&f.running, "principles_catalog").await;

    // The mandatory preliminary artefact exists but is only a draft, and the iteration marks
    // it core.
    arch::created(
        &f.running,
        "architecture.artifacts_create",
        json!({
            "project_id": project,
            "artifact_type_id": mandatory,
            "phase_code": "preliminary",
            "plateau": "psa",
            "artifact_kind": "principles_catalog",
            "title": "Principle catalog (draft)",
        }),
        None,
    )
    .await;
    let (status, body) = set_focus(&f.running, &iteration_id, &mandatory, "core").await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = f
        .running
        .invoke(
            "architecture.phases_advance",
            TOKEN,
            json!({"project_id": project, "phase_code": "preliminary"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "architecture_artifact_missing", "{body}");
}
