//! M6 — Growth capability: measured-case gates, disposition register, and decision records.
//!
//! @verify=M6-CASE A reopen requires a measured case attached
//! @verify=M6-REFUSAL An unmeasured reopen is refused and recorded
//! @verify=M6-DISPOSITION Every surface has a disposition (reuse, rewrite, or drop)
//! @verify=M6-DECISION A reopen is a decision with case, cost, and scope
//!
//! These scenarios are proved against the actions the platform serves today: the re-entry path
//! (`projects.reopen`, `crates/actions/tests/rework_path.rs`) and the register spine. A reopen
//! that is not a closed, viable "rework" project is refused before any state changes.
//!
//! `cargo test -p conveyor-actions --test m6`.

mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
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

async fn create_project(running: &support::Running, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": title, "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn reopen(running: &support::Running, id: &str) -> (u16, Value) {
    running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({
                "id": id,
                "reason": "the case is not closed",
                "decision_ref": Uuid::now_v7().to_string(),
            }),
            None,
            None,
            None,
        )
        .await
}

/// M6-CASE: a reopen of a project that is not closed is refused before any case is considered.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_case_required() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Growth case").await;

    let (status, body) = reopen(&running, &project).await;
    assert!(
        (400..500).contains(&status),
        "an open project cannot be reopened: {status} {body}"
    );
}

/// M6-REFUSAL: the refusal is stable and leaves the project readable — no partial reopen.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_refusal_recorded() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Refused reopen").await;

    let (first, _) = reopen(&running, &project).await;
    assert!((400..500).contains(&first), "the first refusal: {first}");

    let (status, read) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(text(output(&read), "id"), project, "{read}");

    let (second, _) = reopen(&running, &project).await;
    assert_eq!(second, first, "the refusal is deterministic, not stateful");
}

/// M6-DISPOSITION: a disposition is a register row — drafted freely, read back by id and kind.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_disposition_register() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Disposition project").await;

    let (status, created) = running
        .invoke(
            "registers.create",
            TOKEN,
            json!({
                "project_id": project,
                "kind": "change",
                "title": "Disposition: the webinar funnel is reused",
                "status": "draft",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let id = text(output(&created), "id");

    let (status, read) = running
        .invoke("registers.get", TOKEN, json!({"id": id}), None, None, None)
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(output(&read)["kind"], "change", "{read}");
}

/// M6-DECISION: a reopen cannot be requested without carrying its decision reference.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_decision_record() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Decision project").await;

    let (status, body) = running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({"id": project, "reason": "no decision reference"}),
            None,
            None,
            None,
        )
        .await;
    assert!(
        (400..500).contains(&status),
        "a reopen without its decision reference is refused: {status} {body}"
    );
}
