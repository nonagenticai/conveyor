//! R11 (#3423) — the research governance board's RACI accountable rule on protocol acceptance.
//!
//! @verify=R11.3 a `research.protocol_lock` request is refused with a typed 409 when the
//! protocol's project has no RACI accountable (`research_accountable_missing`), when the
//! accountable seat is vacant (`position_vacant`), or when the accountable holder is the
//! requester (`research_accountable_is_requester`); with a seated accountable the gate opens
//! and only the accountable holder's approval locks the version — an approver who is not the
//! holder is refused (`research_accountable_required`) and the version stays draft.

use crate::support;

use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";
const REVIEWER_TWO: &str = "dev:reviewer2";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        conveyor_store::seed_organisation::seed_research_organisation(&pg.super_pool, "dev-a")
            .await
            .expect("install the research organisation");
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke(&self, token: &str, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, token, input, None, None, None)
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

    async fn lead_seat(&self) -> Uuid {
        sqlx::query_scalar(
            "SELECT p.id FROM position p
               JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
              WHERE p.tenant_id = $1 AND j.job_key = 'research_lead'",
        )
        .bind(self.seeded.tenant_id)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("the seeded research lead seat")
    }

    async fn assign_accountable(&self, project: Uuid, position: Uuid) {
        sqlx::query(
            "INSERT INTO raci_assignment (tenant_id, subject_kind, subject_id, letter, position_id)
             VALUES ($1, 'project', $2, 'A', $3)",
        )
        .bind(self.seeded.tenant_id)
        .bind(project)
        .bind(position)
        .execute(&self.pg.super_pool)
        .await
        .expect("assign the project's accountable");
    }

    async fn seat(&self, position: Uuid, holder: Uuid) {
        sqlx::query(
            "UPDATE position SET holder_user_id = $3, status = 'active'
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.seeded.tenant_id)
        .bind(position)
        .bind(holder)
        .execute(&self.pg.super_pool)
        .await
        .expect("seat the accountable");
    }
}

/// R11.3 — the RACI accountable rule refuses a lock request without a seated accountable, and
/// only the seated accountable holder's approval locks the version.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_protocol_lock_needs_a_seated_accountable_who_is_not_the_requester() {
    let fixture = Fixture::new().await;
    let project = fixture.seed_project("gov").await;
    let version = fixture.seed_protocol_version(project, "gov").await;
    let seat = fixture.lead_seat().await;
    let alice = fixture.seeded.user_id;
    let reviewer = support::reviewer_id(&fixture.pg).await;
    let reviewer_two = support::reviewer_two_id(&fixture.pg).await;

    let lock = json!({"version_id": version});

    // No RACI A row on the project: missing.
    let (status, body) = fixture
        .invoke(ALICE, "research.protocol_lock", lock.clone())
        .await;
    assert_eq!(status, 409, "no accountable: {body}");
    assert_eq!(body["type"], "research_accountable_missing", "{body}");

    // The accountable seat is vacant: position_vacant.
    fixture.assign_accountable(project, seat).await;
    let (status, body) = fixture
        .invoke(ALICE, "research.protocol_lock", lock.clone())
        .await;
    assert_eq!(status, 409, "vacant accountable: {body}");
    assert_eq!(body["type"], "position_vacant", "{body}");

    // The requester is the accountable holder: the accountable is the decider, so a request by
    // the accountable holder is refused before a gate opens.
    fixture.seat(seat, alice).await;
    let (status, body) = fixture
        .invoke(ALICE, "research.protocol_lock", lock.clone())
        .await;
    assert_eq!(status, 409, "requester accountable: {body}");
    assert_eq!(body["type"], "research_accountable_is_requester", "{body}");

    // Seated by the reviewer: the gate opens.
    fixture.seat(seat, reviewer).await;
    let (status, body) = fixture
        .invoke(ALICE, "research.protocol_lock", lock.clone())
        .await;
    assert_eq!(status, 200, "seated accountable: {body}");
    let approval_id = output(&body)["approval_id"]
        .as_str()
        .expect("approval id")
        .to_owned();
    assert_eq!(output(&body)["status"], "pending");

    // A different approver cannot lock: only the RACI accountable holder decides.
    let (status, body) = fixture
        .invoke(
            REVIEWER_TWO,
            "approvals.decide",
            json!({"approval_id": approval_id, "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 409, "non-accountable approver: {body}");
    assert_eq!(body["type"], "research_accountable_required", "{body}");

    // The seat moves after the gate opened: the old holder's approval is refused anew.
    fixture.seat(seat, reviewer_two).await;
    let (status, body) = fixture
        .invoke(
            REVIEWER,
            "approvals.decide",
            json!({"approval_id": approval_id, "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 409, "moved seat: {body}");
    assert_eq!(body["type"], "research_accountable_required", "{body}");

    // The new holder's approval locks the version.
    let (status, body) = fixture
        .invoke(
            REVIEWER_TWO,
            "approvals.decide",
            json!({"approval_id": approval_id, "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 200, "the accountable decides: {body}");
    let locked: String = sqlx::query_scalar(
        "SELECT status FROM research_protocol_version WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(version)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("read the locked version");
    assert_eq!(locked, "locked");
}
