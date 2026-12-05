//! T10 — programme streams, project stream/tranche membership and the stream × tranche
//! matrix (SPEC_V2 §8.3, D62; migration 0134; issue #1592).
//!
//! Each test goes through the served action surface against real Postgres. The properties:
//!
//! * a stream is created, listed and retired per programme, a duplicate code is refused;
//! * a project joins a stream and a tranche of its own programme, and a repeat is idempotent;
//! * a cross-programme assignment is a `422 naming programme_id` and writes no row;
//! * the matrix places each project in its stream × tranche cell and lists the unassigned.

mod support;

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

async fn create_programme(running: &support::Running) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": format!("Streams {}", Uuid::now_v7().simple())}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_job(pg: &support::Pg, seeded: &support::Seeded) -> String {
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, $2, 'Software') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("ind_{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert an industry");
    sqlx::query_scalar(
        "INSERT INTO job_catalogue
             (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, $2, $3, 'delivery', 'Stream owner', 'active', '{}'::jsonb)
         RETURNING id::text",
    )
    .bind(seeded.tenant_id)
    .bind(format!("job_{}", Uuid::now_v7().simple()))
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a job")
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

async fn create_project(running: &support::Running, programme: &str, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": title, "project_type_code": "delivery", "programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_stream(
    running: &support::Running,
    programme: &str,
    code: &str,
    title: &str,
    job: &str,
) -> (u16, Value) {
    running
        .invoke(
            "programmes.stream_create",
            TOKEN,
            json!({
                "programme_id": programme,
                "code": code,
                "title": title,
                "owner_job_id": job,
            }),
            None,
            None,
            None,
        )
        .await
}

/// A stream is created, listed and retired; a duplicate code in the programme is refused.
/// @verify=stream-create
#[tokio::test(flavor = "multi_thread")]
async fn stream_create() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running).await;
    let job = create_job(&pg, &seeded).await;

    let (status, body) =
        create_stream(&running, &programme, "core", "Core modernization", &job).await;
    assert_eq!(status, 201, "{body}");
    let stream = text(output(&body), "id");
    assert_eq!(text(output(&body), "code"), "core", "{body}");
    assert_eq!(text(output(&body), "status"), "active", "{body}");
    assert_eq!(text(output(&body), "owner_job_id"), job, "{body}");

    let (status, list) = running
        .invoke(
            "programmes.stream_list",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{list}");
    let items = output(&list)["items"].as_array().expect("items[]");
    assert_eq!(items.len(), 1, "{list}");
    assert_eq!(text(&items[0], "id"), stream, "{list}");

    let (status, body) = create_stream(&running, &programme, "core", "Duplicate", &job).await;
    assert_eq!(status, 409, "a duplicate code must be refused: {body}");

    let (status, body) = running
        .invoke(
            "programmes.stream_retire",
            TOKEN,
            json!({"id": stream}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "retired", "{body}");

    let (status, list) = running
        .invoke(
            "programmes.stream_list",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{list}");
    let items = output(&list)["items"].as_array().expect("items[]");
    assert_eq!(items.len(), 1, "{list}");
    assert_eq!(
        text(&items[0], "status"),
        "retired",
        "the retirement is visible"
    );
}

/// A project joins a stream and a tranche of its programme; the repeat is idempotent.
/// @verify=project-assign
#[tokio::test(flavor = "multi_thread")]
async fn project_assign() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running).await;
    let job = create_job(&pg, &seeded).await;
    let tranche = create_tranche(&running, &programme, 10).await;
    let project = create_project(&running, &programme, "Assigned project").await;

    let (status, body) = create_stream(&running, &programme, "core", "Core", &job).await;
    assert_eq!(status, 201, "{body}");
    let stream = text(output(&body), "id");

    let (status, body) = running
        .invoke(
            "programmes.stream_assign",
            TOKEN,
            json!({"project_id": project, "stream_id": stream}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let membership = text(output(&body), "id");
    let (status, repeat) = running
        .invoke(
            "programmes.stream_assign",
            TOKEN,
            json!({"project_id": project, "stream_id": stream}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "a repeat is idempotent: {repeat}");
    assert_eq!(text(output(&repeat), "id"), membership, "{repeat}");

    let (status, body) = running
        .invoke(
            "programmes.tranche_assign",
            TOKEN,
            json!({"project_id": project, "tranche_id": tranche}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, repeat) = running
        .invoke(
            "programmes.tranche_assign",
            TOKEN,
            json!({"project_id": project, "tranche_id": tranche}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "a repeat is idempotent: {repeat}");

    let (status, matrix) = running
        .invoke(
            "programmes.stream_matrix",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{matrix}");
    let cells = output(&matrix)["streams"][0]["cells"]
        .as_array()
        .expect("cells[]");
    let cell = cells
        .iter()
        .find(|cell| cell["tranche"] == json!(10))
        .expect("the tranche-10 cell");
    let projects = cell["projects"].as_array().expect("projects[]");
    assert_eq!(projects.len(), 1, "the membership reads once: {matrix}");
    assert_eq!(text(&projects[0], "id"), project, "{matrix}");
}

/// A cross-programme assignment is refused naming `programme_id` and writes no row.
/// @verify=project-assign-refused
#[tokio::test(flavor = "multi_thread")]
async fn project_assign_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme_a = create_programme(&running).await;
    let programme_b = create_programme(&running).await;
    let job = create_job(&pg, &seeded).await;
    let project = create_project(&running, &programme_a, "Programme A project").await;

    let (status, body) = create_stream(&running, &programme_b, "other", "Other", &job).await;
    assert_eq!(status, 201, "{body}");
    let stream = text(output(&body), "id");

    let (status, body) = running
        .invoke(
            "programmes.stream_assign",
            TOKEN,
            json!({"project_id": project, "stream_id": stream}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "a cross-programme assignment must be refused: {body}"
    );
    assert_eq!(body["errors"][0]["field"], "programme_id", "{body}");

    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM project_stream_membership WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the memberships");
    assert_eq!(rows, 0, "a refused assignment writes no row");
}

/// The matrix places each project in its stream × tranche cell and names the unassigned.
/// @verify=matrix-read
#[tokio::test(flavor = "multi_thread")]
async fn matrix_read() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running).await;
    let job = create_job(&pg, &seeded).await;
    let tranche_9 = create_tranche(&running, &programme, 9).await;
    let tranche_10 = create_tranche(&running, &programme, 10).await;

    let (status, body) = create_stream(&running, &programme, "core", "Core", &job).await;
    assert_eq!(status, 201, "{body}");
    let core = text(output(&body), "id");
    let (status, body) = create_stream(&running, &programme, "data", "Data", &job).await;
    assert_eq!(status, 201, "{body}");
    let data = text(output(&body), "id");

    let core_project = create_project(&running, &programme, "Core nine").await;
    let data_project = create_project(&running, &programme, "Data ten").await;
    let unassigned = create_project(&running, &programme, "Nowhere").await;

    for (project, stream, tranche) in [
        (&core_project, &core, &tranche_9),
        (&data_project, &data, &tranche_10),
    ] {
        let (status, body) = running
            .invoke(
                "programmes.stream_assign",
                TOKEN,
                json!({"project_id": project, "stream_id": stream}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
        let (status, body) = running
            .invoke(
                "programmes.tranche_assign",
                TOKEN,
                json!({"project_id": project, "tranche_id": tranche}),
                None,
                None,
                None,
            )
            .await;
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
    assert_eq!(matrix["tranches"], json!([9, 10]), "{body}");
    let streams = matrix["streams"].as_array().expect("streams[]");
    assert_eq!(streams.len(), 2, "{body}");

    let cell = |stream_id: &str, number: i32| -> Vec<Value> {
        streams
            .iter()
            .find(|stream| stream["id"] == json!(stream_id))
            .unwrap_or_else(|| panic!("stream {stream_id} in {body}"))["cells"]
            .as_array()
            .expect("cells[]")
            .iter()
            .find(|cell| cell["tranche"] == json!(number))
            .unwrap_or_else(|| panic!("cell {number} in {body}"))["projects"]
            .as_array()
            .expect("projects[]")
            .clone()
    };
    let core_cell = cell(&core, 9);
    assert_eq!(core_cell.len(), 1, "{body}");
    assert_eq!(text(&core_cell[0], "id"), core_project, "{body}");
    let data_cell = cell(&data, 10);
    assert_eq!(data_cell.len(), 1, "{body}");
    assert_eq!(text(&data_cell[0], "id"), data_project, "{body}");

    let unassigned_rows = matrix["unassigned"].as_array().expect("unassigned[]");
    assert_eq!(unassigned_rows.len(), 1, "{body}");
    assert_eq!(text(&unassigned_rows[0], "id"), unassigned, "{body}");
}
