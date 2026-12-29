//! A3 — archive an active, unstarted project (`surface-archive-active-row`).
//!
//! `projects.archive` used to accept only a `closed` project, so an active, non-programme project
//! with no closure gate to earn had no governed way to reach its terminal disposition (the A4
//! gap `surface-archive-active-row`). The archive now also accepts an `active`, non-programme
//! project that has never started — no start recorded, no run, no card beyond its start card, no
//! WBS node — and still refuses a started project, a programme project and any other status.
//!
//! Every call goes through `POST /api/actions/<name>/invocations` against a real Postgres and the
//! served router.
//!
//! * `@verify=ARCA.1` `archive_an_active_unstarted_project_succeeds`
//! * `@verify=ARCA.2` `archive_an_active_started_project_is_refused`
//! * `@verify=ARCA.3` `archive_a_closed_project_is_unchanged`
//! * `@verify=ARCA.4` `archive_an_unknown_project_is_refused`
//! * `@verify=ARCA.5` `archive_an_active_project_with_a_work_card_is_refused`
//! * `@verify=ARCA.6` `archive_a_programme_project_is_refused`

use crate::support;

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

fn error_code(body: &Value) -> &str {
    body["errors"][0]["code"]
        .as_str()
        .or_else(|| body["type"].as_str())
        .unwrap_or_else(|| panic!("no error code in {body}"))
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

/// Create a standalone delivery project. With no published start process the create path records
/// a pending start: the row is `active`, carries its one start card, and has no run.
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

async fn project(running: &support::Running, id: &str) -> Value {
    let (status, body) = running
        .invoke("projects.get", TOKEN, json!({"id": id}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    output(&body)["project"].clone()
}

async fn archive(running: &support::Running, id: &str) -> (u16, Value) {
    running
        .invoke(
            "projects.archive",
            TOKEN,
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await
}

/// @verify=ARCA.1 — an active, non-programme project that never started archives, and the
/// archive is terminal: a second call is refused 409, never a silent no-op.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn archive_an_active_unstarted_project_succeeds() {
    let (_pg, running, _seeded) = fixture().await;
    let id = create_project(&running, "Unstarted archive").await;
    let before = project(&running, &id).await;
    assert_eq!(before["status"].as_str(), Some("active"), "{before}");
    assert_eq!(
        before["meta"]["start_state"].as_str(),
        Some("pending"),
        "the fixture's project never started: {before}"
    );

    let (status, body) = archive(&running, &id).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["project"]["status"].as_str(),
        Some("archived"),
        "{body}"
    );
    assert_eq!(
        project(&running, &id).await["status"].as_str(),
        Some("archived")
    );

    let (status, body) = archive(&running, &id).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(error_code(&body), "conflict", "{body}");
    assert_eq!(
        project(&running, &id).await["status"].as_str(),
        Some("archived")
    );
}

/// @verify=ARCA.2 — a project whose start run exists is started: archiving it is refused 409
/// `project_started` and the row stays active.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn archive_an_active_started_project_is_refused() {
    let (_pg, running, _seeded) = fixture().await;
    let id = create_project(&running, "Started archive").await;
    support::publish_start_process(&running, TOKEN).await;
    let (status, body) = running
        .invoke(
            "projects.execute",
            TOKEN,
            json!({"project_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let started = project(&running, &id).await;
    assert_eq!(started["status"].as_str(), Some("active"), "{started}");
    assert_eq!(
        started["meta"]["start_state"].as_str(),
        Some("started"),
        "the start run recorded the start: {started}"
    );

    let (status, body) = archive(&running, &id).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(error_code(&body), "project_started", "{body}");
    assert_eq!(
        project(&running, &id).await["status"].as_str(),
        Some("active")
    );
}

/// @verify=ARCA.3 — the closed → archived path is unchanged: a closed project archives.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn archive_a_closed_project_is_unchanged() {
    let (pg, running, seeded) = fixture().await;
    let id = create_project(&running, "Closed archive").await;
    let (status, body) = running
        .invoke_gated(
            &pg,
            seeded.tenant,
            "projects.close",
            TOKEN,
            json!({"id": id}),
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["project"]["status"].as_str(),
        Some("closed"),
        "{body}"
    );

    let (status, body) = archive(&running, &id).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["project"]["status"].as_str(),
        Some("archived"),
        "{body}"
    );
    assert_eq!(
        project(&running, &id).await["status"].as_str(),
        Some("archived")
    );
}

/// @verify=ARCA.4 — an absent project is refused 404 `not_found`, never archived silently.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn archive_an_unknown_project_is_refused() {
    let (_pg, running, _seeded) = fixture().await;
    let unknown = Uuid::now_v7().to_string();
    let (status, body) = archive(&running, &unknown).await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(error_code(&body), "not_found", "{body}");
}

/// @verify=ARCA.5 — a card on the project's board other than its start card is recorded work:
/// the project is not unstarted and the archive is refused 409 `project_started`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn archive_an_active_project_with_a_work_card_is_refused() {
    let (_pg, running, _seeded) = fixture().await;
    let id = create_project(&running, "Work card archive").await;
    let (status, view) = running
        .invoke("projects.get", TOKEN, json!({"id": id}), None, None, None)
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let lane_id = text(&lane["list"], "id");
    let (status, card) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board_id,
                "list_id": lane_id,
                "name": format!("Work {}", Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");

    let (status, body) = archive(&running, &id).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(error_code(&body), "project_started", "{body}");
    assert_eq!(
        project(&running, &id).await["status"].as_str(),
        Some("active")
    );
}

/// @verify=ARCA.6 — a programme project closes through its closure gate: even an active,
/// unstarted one is refused 409 `programme_project_archive_requires_close`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn archive_a_programme_project_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let id = create_project(&running, "Programme archive").await;
    let project_uuid = Uuid::parse_str(&id).expect("project uuid");
    let portfolio_id: Uuid = sqlx::query_scalar("SELECT portfolio_id FROM project WHERE id = $1")
        .bind(project_uuid)
        .fetch_one(&pg.super_pool)
        .await
        .expect("project portfolio");
    let programme_id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, portfolio_id)
         VALUES ($1, 'Archive programme', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(portfolio_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert programme");
    sqlx::query("UPDATE project SET programme_id = $2 WHERE id = $1")
        .bind(project_uuid)
        .bind(programme_id)
        .execute(&pg.super_pool)
        .await
        .expect("attach programme");

    let (status, body) = archive(&running, &id).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        error_code(&body),
        "programme_project_archive_requires_close",
        "{body}"
    );
    assert_eq!(
        project(&running, &id).await["status"].as_str(),
        Some("active")
    );
}
