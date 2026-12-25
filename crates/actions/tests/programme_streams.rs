//! #1592 (0137) — programme streams, explicit project stream/tranche membership and the
//! stream × tranche matrix.
//!
//! Bindings: `@verify=stream-create`, `@verify=project-assign`,
//! `@verify=project-assign-refused` and `@verify=matrix-read`. The unit's acceptance command is
//! `cargo-guard.py test -p conveyor-actions --test programme_streams`.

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

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// A project of the programme. `projects.create` writes no `programme_id`, so the test sets
/// it directly — the same row the seed writes.
async fn create_project(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    programme: &str,
    title: &str,
) -> String {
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
    let id = text(output(&body), "id");
    sqlx::query("UPDATE project SET programme_id = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&id).expect("a project id"))
        .bind(Uuid::parse_str(programme).expect("a programme id"))
        .execute(&pg.super_pool)
        .await
        .expect("attach the project to the programme");
    id
}

async fn create_stream(
    running: &support::Running,
    programme: &str,
    code: &str,
    title: &str,
) -> Value {
    let (status, body) = running
        .invoke(
            "programmes.stream_create",
            TOKEN,
            json!({"programme_id": programme, "code": code, "title": title}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    output(&body).clone()
}

async fn create_tranche(running: &support::Running, programme: &str, number: i32) -> String {
    let (status, body) = running
        .invoke(
            "tranches.create",
            TOKEN,
            json!({"programme_id": programme, "number": number}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn assign(
    running: &support::Running,
    project: &str,
    stream: &str,
    tranche: &str,
) -> (u16, Value) {
    running
        .invoke(
            "programmes.project_assign",
            TOKEN,
            json!({"project_id": project, "stream_id": stream, "tranche_id": tranche}),
            None,
            None,
            None,
        )
        .await
}

/// `@verify=stream-create` — a stream is created, listed, retired; the retirement is visible
/// and a duplicate code is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stream_create() {
    let (_pg, running, _seeded) = fixture().await;
    let programme = create_programme(&running, "Stream programme").await;

    let stream = create_stream(&running, &programme, "core", "Core modernization").await;
    let stream_id = text(&stream, "id");
    assert_eq!(text(&stream, "code"), "core", "{stream}");

    let (status, body) = running
        .invoke(
            "programmes.stream_create",
            TOKEN,
            json!({"programme_id": programme, "code": "core", "title": "A second core"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "a duplicate code is refused: {body}");

    let (status, body) = running
        .invoke(
            "programmes.stream_list",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["items"].as_array().map(Vec::len),
        Some(1),
        "{body}"
    );

    let etag = format!("\"{}\"", stream["version"]);
    let (status, body) = running
        .invoke(
            "programmes.stream_retire",
            TOKEN,
            json!({"id": stream_id}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(!output(&body)["retired_at"].is_null(), "{body}");

    let (status, body) = running
        .invoke(
            "programmes.stream_list",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["items"].as_array().map(Vec::len),
        Some(0),
        "a retired stream leaves the live list: {body}"
    );

    let (status, body) = running
        .invoke(
            "programmes.stream_list",
            TOKEN,
            json!({"programme_id": programme, "include_retired": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"]
        .as_array()
        .unwrap_or_else(|| panic!("the list has no items: {body}"));
    assert_eq!(items.len(), 1, "{body}");
    assert!(!items[0]["retired_at"].is_null(), "{body}");
}

/// `@verify=project-assign` — a project joins a stream and a tranche; the repeat is
/// idempotent (the same membership row is returned).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn project_assign() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Membership programme").await;
    let project = create_project(&pg, &running, &seeded, &programme, "A streamed project").await;
    let stream = create_stream(&running, &programme, "core", "Core modernization").await;
    let tranche = create_tranche(&running, &programme, 10).await;

    let (status, body) = assign(&running, &project, &text(&stream, "id"), &tranche).await;
    assert_eq!(status, 201, "{body}");
    let first_stream_membership = text(&output(&body)["stream"], "id");

    let (status, body) = assign(&running, &project, &text(&stream, "id"), &tranche).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(
        text(&output(&body)["stream"], "id"),
        first_stream_membership,
        "the repeat returns the open membership, not a second row: {body}"
    );

    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_stream_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project).expect("a project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the active memberships");
    assert_eq!(rows, 1, "one active stream membership");
}

/// `@verify=project-assign-refused` — a stream of another programme is refused and writes no
/// row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn project_assign_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme_a = create_programme(&running, "Programme A").await;
    let programme_b = create_programme(&running, "Programme B").await;
    let project = create_project(&pg, &running, &seeded, &programme_a, "A project").await;
    let stream_b = create_stream(&running, &programme_b, "data", "Data").await;
    let tranche_b = create_tranche(&running, &programme_b, 10).await;

    let (status, body) = assign(&running, &project, &text(&stream_b, "id"), &tranche_b).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "programme_id", "{body}");
    assert_eq!(
        body["errors"][0]["code"], "stream_programme_mismatch",
        "{body}"
    );

    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_stream_membership
          WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project).expect("a project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the memberships");
    assert_eq!(rows, 0, "a refused assignment writes no row");
}

/// `@verify=matrix-read` — each stream × tranche cell names its project and the unassigned
/// list names the project with no membership.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn matrix_read() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Matrix programme").await;
    let core = create_stream(&running, &programme, "core", "Core modernization").await;
    let data = create_stream(&running, &programme, "data", "Data").await;
    let tranche_9 = create_tranche(&running, &programme, 9).await;
    let tranche_10 = create_tranche(&running, &programme, 10).await;

    let in_core = create_project(&pg, &running, &seeded, &programme, "Core 9 project").await;
    let in_data = create_project(&pg, &running, &seeded, &programme, "Data 10 project").await;
    let unassigned = create_project(&pg, &running, &seeded, &programme, "Unassigned project").await;

    for (project, stream, tranche) in [
        (&in_core, text(&core, "id"), &tranche_9),
        (&in_data, text(&data, "id"), &tranche_10),
    ] {
        let (status, body) = assign(&running, project, &stream, tranche).await;
        assert_eq!(status, 201, "{body}");
    }

    let (status, body) = running
        .invoke(
            "programmes.stream_matrix",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let matrix = output(&body);
    assert_eq!(
        matrix["cells"].as_array().map(Vec::len),
        Some(4),
        "two streams × two tranches = four cells: {body}"
    );

    let cell_projects = |stream_id: &str, tranche_id: &str| -> Vec<String> {
        matrix["cells"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .find(|cell| cell["stream_id"] == stream_id && cell["tranche_id"] == tranche_id)
            .and_then(|cell| cell["projects"].as_array())
            .map(|projects| {
                projects
                    .iter()
                    .filter_map(|project| project["id"].as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    };
    assert_eq!(
        cell_projects(&text(&core, "id"), &tranche_9),
        vec![in_core.clone()],
        "{body}"
    );
    assert_eq!(
        cell_projects(&text(&data, "id"), &tranche_10),
        vec![in_data.clone()],
        "{body}"
    );
    assert!(
        cell_projects(&text(&core, "id"), &tranche_10).is_empty(),
        "an empty cell is reported, not omitted: {body}"
    );

    let unassigned_ids: Vec<String> = matrix["unassigned"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|project| project["id"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(unassigned_ids, vec![unassigned.clone()], "{body}");
}

/// `programmes.project_assign`/`project_unassign` keep `project.tranche_id` and the active
/// `project_tranche_membership` row consistent, closing old rows into history.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn project_tranche_assignment_keeps_the_column_and_history_consistent() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Tranche consistency programme").await;
    let project = create_project(&pg, &running, &seeded, &programme, "A tranched project").await;
    let stream = create_stream(&running, &programme, "core", "Core modernization").await;
    let tranche_10 = create_tranche(&running, &programme, 10).await;
    let tranche_11 = create_tranche(&running, &programme, 11).await;
    let project_uuid = Uuid::parse_str(&project).expect("a project id");
    let tranche_10_uuid = Uuid::parse_str(&tranche_10).expect("a tranche id");
    let tranche_11_uuid = Uuid::parse_str(&tranche_11).expect("a tranche id");

    let (status, body) = assign(&running, &project, &text(&stream, "id"), &tranche_10).await;
    assert_eq!(status, 201, "{body}");
    let column: Option<Uuid> =
        sqlx::query_scalar("SELECT tranche_id FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(project_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the project's tranche column");
    assert_eq!(
        column,
        Some(tranche_10_uuid),
        "assigning a tranche updates project.tranche_id"
    );

    let (status, body) = assign(&running, &project, &text(&stream, "id"), &tranche_11).await;
    assert_eq!(status, 201, "{body}");
    let column: Option<Uuid> =
        sqlx::query_scalar("SELECT tranche_id FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(project_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the moved project's tranche column");
    assert_eq!(
        column,
        Some(tranche_11_uuid),
        "moving tranches updates project.tranche_id"
    );
    let active: Vec<Uuid> = sqlx::query_scalar(
        "SELECT tranche_id FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL",
    )
    .bind(seeded.tenant_id)
    .bind(project_uuid)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the active tranche membership");
    assert_eq!(active, vec![tranche_11_uuid], "the new tranche is active");
    let closed: Vec<Uuid> = sqlx::query_scalar(
        "SELECT tranche_id FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NOT NULL",
    )
    .bind(seeded.tenant_id)
    .bind(project_uuid)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the closed tranche history");
    assert_eq!(
        closed,
        vec![tranche_10_uuid],
        "the old tranche membership is closed, not deleted"
    );

    let (status, body) = running
        .invoke(
            "programmes.project_unassign",
            TOKEN,
            json!({"project_id": project}),
            None,
            None,
            None,
        )
        .await;
    assert!(
        (200..300).contains(&status),
        "project_unassign refused: {status} {body}"
    );
    let column: Option<Uuid> =
        sqlx::query_scalar("SELECT tranche_id FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(project_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the unassigned project's tranche column");
    assert_eq!(column, None, "unassign clears project.tranche_id");
    let active_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL",
    )
    .bind(seeded.tenant_id)
    .bind(project_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count active memberships after unassign");
    assert_eq!(active_count, 0, "unassign closes the active membership");
    let history_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(project_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count all memberships after unassign");
    assert_eq!(history_count, 2, "the membership history is preserved");
}
