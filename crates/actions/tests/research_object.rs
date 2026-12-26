//! R20-G of the research capability (conveyor#3423): the ResearchObject study grouping actions.
//!
//! Suite: `conveyor-actions --test integration research_object` (cargo-guard on m4).
//!
//! @verify=R20.7 `research.object_create`, `research.object_add`, `research.object_get` and
//! `research.object_list` group one primary report and included-only members; an uncited
//! report, a second primary and an excluded role are refused with 422, a duplicate member with
//! 409.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";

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
            .invoke(action, ALICE, input, None, None, None)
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
        let definition = json!({"question": "Does the study hold?"});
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
        let hash = conveyor_domain::compare::content_hash(&definition);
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

    async fn seed_document(&self, title: &str, cited: bool) -> Uuid {
        let document_id: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, title, content_hash)
             VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(title)
        .bind("ab".repeat(32))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed document");
        if cited {
            sqlx::query(
                "INSERT INTO research_evidence
                     (tenant_id, document_id, locator, selector, quote, content_hash)
                 VALUES ($1, $2, 'p. 1', '{}'::jsonb, 'quote', $3)",
            )
            .bind(self.seeded.tenant_id)
            .bind(document_id)
            .bind("cd".repeat(32))
            .execute(&self.pg.super_pool)
            .await
            .expect("seed evidence");
        }
        document_id
    }
}

/// R20.7 — the object actions create a grouping, add cited primary and included reports, refuse
/// an uncited report, a second primary, an excluded role and a duplicate member, and return the
/// members primary first.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn object_actions_group_a_study_and_enforce_membership_rules() {
    let fixture = Fixture::new("research-object-actions").await;
    let project = fixture.seed_project("object").await;
    let version = fixture.seed_protocol_version(project, "object").await;
    let primary_doc = fixture.seed_document("Primary report", true).await;
    let second_doc = fixture.seed_document("Second report", true).await;
    let uncited_doc = fixture.seed_document("Uncited report", false).await;

    let (status, created) = fixture
        .invoke(
            "research.object_create",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "title": "Trial 1",
                "description": "one study",
            }),
        )
        .await;
    assert_eq!(status, 201, "object_create: {created}");
    let object_id = output(&created)["object"]["id"]
        .as_str()
        .expect("object id")
        .to_owned();

    let (status, refused) = fixture
        .invoke(
            "research.object_add",
            json!({
                "object_id": object_id,
                "role": "included",
                "document_id": uncited_doc,
            }),
        )
        .await;
    assert_eq!(status, 422, "an uncited report is refused: {refused}");

    let (status, added) = fixture
        .invoke(
            "research.object_add",
            json!({
                "object_id": object_id,
                "role": "primary",
                "document_id": primary_doc,
            }),
        )
        .await;
    assert_eq!(status, 201, "add the primary report: {added}");
    assert_eq!(output(&added)["member"]["role"], json!("primary"));

    let (status, refused) = fixture
        .invoke(
            "research.object_add",
            json!({
                "object_id": object_id,
                "role": "primary",
                "document_id": second_doc,
            }),
        )
        .await;
    assert_eq!(status, 409, "a second primary is refused: {refused}");
    assert_eq!(refused["type"], json!("object_primary_exists"));

    let (status, included) = fixture
        .invoke(
            "research.object_add",
            json!({
                "object_id": object_id,
                "role": "included",
                "document_id": second_doc,
            }),
        )
        .await;
    assert_eq!(status, 201, "add an included report: {included}");

    let (status, refused) = fixture
        .invoke(
            "research.object_add",
            json!({
                "object_id": object_id,
                "role": "included",
                "document_id": second_doc,
            }),
        )
        .await;
    assert_eq!(status, 409, "a duplicate member is refused: {refused}");
    assert_eq!(refused["type"], json!("object_member_exists"));

    let (status, refused) = fixture
        .invoke(
            "research.object_add",
            json!({
                "object_id": object_id,
                "role": "excluded",
                "document_id": second_doc,
            }),
        )
        .await;
    assert_eq!(status, 422, "the excluded role is refused: {refused}");

    let (status, got) = fixture
        .invoke("research.object_get", json!({"object_id": object_id}))
        .await;
    assert_eq!(status, 200, "object_get: {got}");
    let members = output(&got)["members"].as_array().expect("members");
    assert_eq!(members.len(), 2);
    assert_eq!(members[0]["role"], json!("primary"));
    assert_eq!(members[1]["role"], json!("included"));

    let (status, listed) = fixture
        .invoke("research.object_list", json!({"project_id": project}))
        .await;
    assert_eq!(status, 200, "object_list: {listed}");
    assert_eq!(output(&listed)["objects"].as_array().map(Vec::len), Some(1));
}
