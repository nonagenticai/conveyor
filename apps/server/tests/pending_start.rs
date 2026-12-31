//! #2654 P9 (UF9.1) — a pending project start is retried unattended.
//!
//! `projects.create` records `meta.start_state = pending` with `start_reason =
//! start_process_missing` when the tenant has no published start process, claiming the project
//! "starts once the prerequisite is ready". The unattended worker tick (`cadence::tick`) must
//! retry that pending start once the start process is published: exactly one start run is
//! created for the project's start card, the pending state clears, and a second tick creates
//! no second run.

use crate::common;

use conveyor_actions::InvokeRequest;
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const START_CARD_TYPE: &str = "project_start_request_analysis";
const START_PROCESS_KEY: &str = "project_start_request_analysis.READY";

struct Fixture {
    db: common::TestDb,
    tenant: TenantId,
    user_id: Uuid,
}

impl Fixture {
    async fn new() -> Self {
        let db = common::TestDb::fresh().await;
        let tenant_id: Uuid = sqlx::query_scalar(
            "INSERT INTO tenant (slug, name) VALUES ('dev-a', 'Dev A') RETURNING id",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("insert the tenant");
        let user_id: Uuid = sqlx::query_scalar(
            "INSERT INTO app_user (oidc_subject, email, display_name)
             VALUES ('dev:alice', 'alice@dev.invalid', 'Alice') RETURNING id",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("insert the user");
        sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
            .bind(tenant_id)
            .bind(user_id)
            .execute(&db.super_pool)
            .await
            .expect("insert the membership");
        let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
        // `seed::catalogue` seeds the `standard` board template and the
        // `project_start_request_analysis` card type `projects.create` needs.
        store::seed::catalogue(&db.owner)
            .await
            .expect("the catalogue seed");
        Self {
            db,
            tenant,
            user_id,
        }
    }

    /// Invoke one action as the seeded owner and return `(status, etag, body)`.
    async fn call(&self, action: &str, input: Value) -> (u16, Option<String>, Value) {
        let request = InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: self.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: None,
            trace_id: None,
            depth: 0,
            app_key: "conveyor".to_owned(),
            usage: None,
        };
        match conveyor_actions::invoke(
            &self.db.runtime,
            conveyor_actions::registry(),
            self.tenant,
            request,
        )
        .await
        {
            Ok(outcome) => (outcome.status, outcome.etag, outcome.body),
            Err(error) => (error.status, None, error.problem(None, None)),
        }
    }

    /// Publish a ready `project_start_request_analysis.READY` process: a `cards.comment` step
    /// over a fresh published SOP, with no capability binding that could make the start unready.
    async fn publish_start_process(&self) {
        let sop_key = format!("start-sop-{}", Uuid::now_v7().simple());
        let (status, _, body) = self
            .call(
                "procedures.create",
                json!({
                    "key": sop_key,
                    "title": sop_key,
                    "definition_of_ready": {},
                    "definition_of_done": {},
                    "acceptance_criteria": ["the output is present"],
                    "inspection": {"kind": "checker", "rule": "non_empty"},
                    "outputs": [],
                }),
            )
            .await;
        assert_eq!(status, 201, "procedures.create {sop_key}: {body}");
        let sop = id_of(&body["output"]["id"]);
        let (status, _, body) = self
            .call("procedures.publish", json!({"procedure_id": sop}))
            .await;
        assert_eq!(status, 200, "procedures.publish {sop_key}: {body}");
        let (status, _, body) = self
            .call(
                "processes.create",
                json!({
                    "key": START_PROCESS_KEY,
                    "title": "Project start request analysis",
                    "card_type_code": START_CARD_TYPE,
                    "steps": [{
                        "action": "cards.comment",
                        "procedure_id": sop,
                        "input_template": {"id": "{{card.id}}", "body": "start"},
                    }],
                }),
            )
            .await;
        assert_eq!(status, 201, "processes.create start process: {body}");
        let process_id = id_of(&body["output"]["id"]);
        let (status, _, body) = self
            .call("processes.publish", json!({"process_id": process_id}))
            .await;
        assert_eq!(status, 200, "processes.publish start process: {body}");
    }
}

fn id_of(value: &Value) -> Uuid {
    value
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("not a uuid: {value}"))
}

/// @verify=UF9.1 — a pending project start runs unattended once its process is published.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pending_project_start_retried_when_ready() {
    let fixture = Fixture::new().await;

    // No start process is published yet, so `projects.create` creates the project, board and
    // start card and records the pending start instead of failing.
    let (status, _, created) = fixture
        .call(
            "projects.create",
            json!({"title": "Pending start", "project_type_code": "delivery"}),
        )
        .await;
    assert_eq!(status, 201, "projects.create: {created}");
    let project_id = id_of(&created["output"]["id"]);

    let (state, reason): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT meta->>'start_state', meta->>'start_reason'
           FROM project WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("the project start meta");
    assert_eq!(state.as_deref(), Some("pending"));
    assert_eq!(reason.as_deref(), Some("start_process_missing"));

    let start_card: Uuid = sqlx::query_scalar(
        "SELECT c.id
           FROM card c
           JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND b.project_id = $2
            AND t.code = $3 AND c.archived_at IS NULL
          ORDER BY c.id
          LIMIT 1",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(project_id)
    .bind(START_CARD_TYPE)
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("the project's start card");

    let before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND project_id = $2")
            .bind(fixture.tenant.as_uuid())
            .bind(project_id)
            .fetch_one(&fixture.db.super_pool)
            .await
            .expect("count the project's runs");
    assert_eq!(
        before, 0,
        "no start run exists while the start process is missing"
    );

    fixture.publish_start_process().await;

    // The unattended tick retries the pending start now that the process is published.
    conveyor_server::cadence::tick(&fixture.db.runtime, "conveyor", fixture.tenant)
        .await
        .expect("the first tick");

    let runs: Vec<(Uuid, Option<Uuid>, String)> = sqlx::query_as(
        "SELECT r.id, r.card_id, p.key
           FROM run r
           JOIN process p ON p.tenant_id = r.tenant_id AND p.id = r.process_id
          WHERE r.tenant_id = $1 AND r.project_id = $2
          ORDER BY r.id",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&fixture.db.super_pool)
    .await
    .expect("the project's runs");
    assert_eq!(runs.len(), 1, "exactly one start run is created");
    assert_eq!(
        runs[0].1,
        Some(start_card),
        "the start run is on the project's start card"
    );
    assert_eq!(
        runs[0].2, START_PROCESS_KEY,
        "the start run executes the start process"
    );

    let (state, reason, run_id): (Option<String>, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT meta->>'start_state', meta->>'start_reason', meta->>'start_run_id'
               FROM project WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("the project start meta after the retry");
    assert_eq!(
        state.as_deref(),
        Some("started"),
        "the pending state clears"
    );
    assert!(
        reason.is_none(),
        "the pending reason is removed: {reason:?}"
    );
    assert_eq!(
        run_id,
        Some(runs[0].0.to_string()),
        "the project meta names the started run"
    );

    // A second tick sees the started project and creates no second run.
    conveyor_server::cadence::tick(&fixture.db.runtime, "conveyor", fixture.tenant)
        .await
        .expect("the second tick");
    let after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND project_id = $2")
            .bind(fixture.tenant.as_uuid())
            .bind(project_id)
            .fetch_one(&fixture.db.super_pool)
            .await
            .expect("count the project's runs after the second tick");
    assert_eq!(after, 1, "a second tick creates no second run");
    let state_after: Option<String> = sqlx::query_scalar(
        "SELECT meta->>'start_state' FROM project WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("the project start meta after the second tick");
    assert_eq!(state_after.as_deref(), Some("started"));
}
