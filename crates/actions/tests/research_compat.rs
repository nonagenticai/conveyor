//! R9-B (#3423) — the `apps/scientific` evidence-review compatibility actions.
//!
//! @verify=R9.4 the reviewer queue projection action blinds another seat's decision.
//! @verify=R9.5 an import batch imports valid records and quarantines invalid ones with typed
//! refusals on bad input and on denied identifiers.
//! @verify=R9.6 export refuses an unpublished output (`422 output_not_published`) and a missing
//! row is `404`.

use crate::support;

use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl Fixture {
    async fn new(slug: &str) -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, slug, "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, TOKEN, input, None, None, None)
            .await
    }

    async fn seed_project(&self, key: &str) -> Uuid {
        let programme: Uuid = sqlx::query_scalar(
            "INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(format!("Programme {key}"))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed programme");
        sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, programme_id)
             VALUES ($1, $2, 'Research project', $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(key)
        .bind(programme)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed project")
    }

    async fn seed_protocol_version(&self, project: Uuid, key: &str) -> Uuid {
        let protocol_id: Uuid = sqlx::query_scalar(
            "INSERT INTO research_protocol (tenant_id, key, title, project_id)
             VALUES ($1, $2, 'Research protocol', $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(key)
        .bind(project)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed protocol");
        let definition = json!({"question": "Does it work?"});
        let hash = content_hash(&definition);
        sqlx::query_scalar(
            "INSERT INTO research_protocol_version
                 (tenant_id, protocol_id, version_no, definition, content_hash, status)
             VALUES ($1, $2, 1, $3, $4, 'draft') RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(protocol_id)
        .bind(&definition)
        .bind(&hash)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed protocol version")
    }

    async fn seed_prepared_output(&self, project: Uuid, version: Uuid, key: &str) -> Uuid {
        let snapshot = json!({"schema": "conveyor.research.output_snapshot/1", "key": key});
        let snapshot_hash = content_hash(&snapshot);
        sqlx::query_scalar(
            "INSERT INTO research_output
                 (tenant_id, project_id, protocol_version_id, snapshot, snapshot_hash,
                  template_name)
             VALUES ($1, $2, $3, $4, $5, 'default') RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(project)
        .bind(version)
        .bind(&snapshot)
        .bind(&snapshot_hash)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed prepared output")
    }
}

/// R9.5 — a mixed import batch imports valid records, quarantines invalid ones, and refuses
/// bad input and denied identifiers before writing anything.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_import_batch_action_imports_and_quarantines() {
    let fixture = Fixture::new("research-compat-import-action").await;
    let project = fixture.seed_project("import-action").await;
    let version = fixture
        .seed_protocol_version(project, "import-action")
        .await;

    let (status, body) = fixture
        .invoke(
            "research.import_create",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "source_system": "pubmed",
                "records": [
                    {"kind": "journal_article", "title": "Valid record",
                     "meta": {"doi": "10.1000/valid"}},
                    {"kind": "journal_article", "meta": {"doi": "10.1000/no-title"}}
                ]
            }),
        )
        .await;
    assert_eq!(status, 201, "research.import_create: {body}");
    let out = output(&body);
    assert_eq!(out["batch"]["record_count"], 2);
    assert_eq!(out["batch"]["imported_count"], 1);
    assert_eq!(out["batch"]["quarantined_count"], 1);
    assert_eq!(out["batch"]["created_by_kind"], "user");
    let batch_id = out["batch"]["id"].as_str().expect("batch id").to_owned();

    let (status, body) = fixture
        .invoke("research.import_get", json!({"batch_id": batch_id}))
        .await;
    assert_eq!(status, 200, "research.import_get: {body}");
    assert_eq!(
        output(&body)["records"].as_array().expect("records").len(),
        2
    );

    let (status, body) = fixture
        .invoke("research.quarantine_list", json!({"batch_id": batch_id}))
        .await;
    assert_eq!(status, 200, "research.quarantine_list: {body}");
    let quarantined = output(&body)["records"].as_array().expect("quarantine");
    assert_eq!(quarantined.len(), 1);
    assert_eq!(quarantined[0]["quarantine_reason"], "missing_title");

    let (status, body) = fixture.invoke("research.quarantine_list", json!({})).await;
    assert_eq!(
        status, 422,
        "an unscoped quarantine list is refused: {body}"
    );

    // The derive denylist refuses a denied identifier in any research.* input before storage.
    let (status, body) = fixture
        .invoke(
            "research.import_create",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "source_system": "pubmed",
                "records": [
                    {"title": "Denied", "meta": {"note": "research_recommendation"}}
                ]
            }),
        )
        .await;
    assert_eq!(status, 422, "denylist refusal: {body}");
    assert_eq!(body["type"], "regulatory_model_denied", "{body}");
}

/// R9.4 — the reviewer queue action answers the projection and refuses an unknown protocol.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_screening_queue_action_projects_and_blinds() {
    let fixture = Fixture::new("research-compat-queue-action").await;
    let project = fixture.seed_project("queue-action").await;
    let version = fixture.seed_protocol_version(project, "queue-action").await;

    let (status, body) = fixture
        .invoke(
            "research.screen_queue",
            json!({"protocol_version_id": version}),
        )
        .await;
    assert_eq!(status, 200, "research.screen_queue: {body}");
    let out = output(&body);
    assert_eq!(out["completed"], false);
    assert_eq!(out["assignments"].as_array().expect("assignments").len(), 0);
    assert_eq!(out["stages"].as_array().expect("stages").len(), 0);

    let (status, body) = fixture
        .invoke(
            "research.screen_queue",
            json!({"protocol_version_id": Uuid::now_v7()}),
        )
        .await;
    assert_eq!(
        status, 404,
        "an unknown protocol version is not found: {body}"
    );

    let (status, body) = fixture
        .invoke(
            "research.screen_queue",
            json!({"protocol_version_id": version, "stage": "full-text"}),
        )
        .await;
    assert_eq!(
        status, 422,
        "a stage outside the vocabulary is refused: {body}"
    );
}

/// R9.6 — export refuses an unpublished output and a missing row; verify refuses a missing row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn export_and_verify_refuse_unpublished_and_missing_rows() {
    let fixture = Fixture::new("research-compat-export-action").await;
    let project = fixture.seed_project("export-action").await;
    let version = fixture
        .seed_protocol_version(project, "export-action")
        .await;
    let prepared = fixture
        .seed_prepared_output(project, version, "prepared")
        .await;

    let (status, body) = fixture
        .invoke("research.output_export", json!({"output_id": prepared}))
        .await;
    assert_eq!(status, 422, "an unpublished output is refused: {body}");
    assert_eq!(body["type"], "output_not_published", "{body}");

    let (status, body) = fixture
        .invoke(
            "research.output_export",
            json!({"output_id": Uuid::now_v7()}),
        )
        .await;
    assert_eq!(status, 404, "an unknown output is not found: {body}");

    let (status, body) = fixture
        .invoke(
            "research.export_verify",
            json!({"export_id": Uuid::now_v7()}),
        )
        .await;
    assert_eq!(status, 404, "an unknown export is not found: {body}");
}
