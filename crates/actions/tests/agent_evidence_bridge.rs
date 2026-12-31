//! C4 — the agent-step → delivery evidence bridge (status overview 2026-12-27 §2.1).
//!
//! Offline integration scenarios against an ephemeral Postgres 19 and a GitHub stub:
//!
//! * EB1.1 `a_step_output_records_the_matching_delivery_step`
//! * EB1.2 `a_claim_contradicting_synced_github_facts_is_refused`
//! * EB1.3 `close_on_acceptance_closes_the_unit`
//! * EB1.4 `the_same_step_twice_is_an_idempotent_no_op`
//! * EB1.5 `a_contradicting_second_claim_is_refused_step_conflict`
//! * EB1.6 `the_agent_output_parser_reads_a_fenced_delivery_object`
//! * EB1.7 `an_unknown_step_is_a_typed_refusal`
//! * EB1.8 `a_run_without_a_development_charter_is_unaffected`
//! * EB1.9 `bridge_run_output_records_a_development_runs_step`
//!
//! The bridge is the `executor::evidence_bridge` helper the `internal_agent` executor calls:
//! it turns an agent step's structured output into `development_projects.record_step` (and
//! `development_projects.close` on acceptance), through the same actions the operator calls,
//! so the predecessor order, the synced GitHub-fact check and the gate semantics are
//! unchanged.

use crate::support;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::{Path, State};
use axum::routing::get;
use conveyor_actions::executor::evidence_bridge::{
    AgentBridgeOutcome, AgentStepOutput, agent_step_from_output, bridge_run_output,
    record_agent_step,
};
use conveyor_actions::sources::IntegrationSources;
use conveyor_actions::{InvokeRequest, invoke, invoke_with_build, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const REPO_SLUG: &str = "nonagenticai/conveyor";
const REPO_URL: &str = "https://github.com/nonagenticai/conveyor";
const APP_KEY: &str = "conveyor-test";

fn hex_sha(seed: u64) -> String {
    format!("{seed:040x}")
}

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        credential_alias: None,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: APP_KEY.to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn ok(pg: &support::Pg, tenant: TenantId, actor: Uuid, action: &str, input: Value) -> Value {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        tenant,
        request(actor, action, input),
    )
    .await
    .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    outcome.body["output"].clone()
}

async fn ok_with_sources(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    action: &str,
    input: Value,
    sources: IntegrationSources,
) -> Value {
    let outcome = invoke_with_build(
        &pg.runtime,
        registry(),
        tenant,
        request(actor, action, input),
        Default::default(),
        sources,
    )
    .await
    .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    outcome.body["output"].clone()
}

async fn coder(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ('dev:coder', 'coder@dev.invalid', 'Coder')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("insert the implementer");
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the membership");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .execute(&mut *tx)
    .await
    .expect("the implementer's membership");
    tx.commit().await.expect("commit");
    id
}

async fn charter(
    pg: &support::Pg,
    tenant: TenantId,
    admin: Uuid,
    implementer: Uuid,
    tag: &str,
) -> String {
    support::seed_board_template(pg, tenant).await;
    let project = ok(
        pg,
        tenant,
        admin,
        "development_projects.charter",
        json!({
            "title": format!("C4 evidence bridge {tag} {}", Uuid::now_v7().simple()),
            "repo": REPO_SLUG,
            "lane": format!("issue/4282-{tag}-{}", Uuid::now_v7().simple()),
            "implementer_id": implementer,
            "acceptance_command": "true",
        }),
    )
    .await;
    project["id"].as_str().expect("a project id").to_owned()
}

async fn decide(pg: &support::Pg, tenant: TenantId, actor: Uuid, approval_id: &str) {
    ok(
        pg,
        tenant,
        actor,
        "approvals.decide",
        json!({"approval_id": approval_id, "decision": "approve"}),
    )
    .await;
}

/// Call the bridge with one agent step output and the given integration sources.
async fn bridge(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    development_project_id: &str,
    output: AgentStepOutput,
    sources: IntegrationSources,
) -> Result<AgentBridgeOutcome, conveyor_actions::ActionError> {
    record_agent_step(
        &pg.runtime,
        tenant,
        APP_KEY,
        actor,
        Uuid::parse_str(development_project_id).expect("a development project uuid"),
        &output,
        sources,
    )
    .await
}

async fn bridge_ok(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    development_project_id: &str,
    step: &str,
    evidence: Value,
    sources: IntegrationSources,
) -> AgentBridgeOutcome {
    bridge(
        pg,
        tenant,
        actor,
        development_project_id,
        AgentStepOutput {
            step: step.to_owned(),
            evidence,
        },
        sources,
    )
    .await
    .unwrap_or_else(|error| panic!("bridge {step} refused: {} — {}", error.code, error.detail))
}

async fn step_rows(pg: &support::Pg, development_project_id: &str, step: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM development_step
          WHERE development_project_id = $1 AND step = $2",
    )
    .bind(Uuid::parse_str(development_project_id).expect("a development project uuid"))
    .bind(step)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the step rows")
}

// ── the GitHub sync stub (issues / branches / pulls / check-runs) ──────────────────────

#[derive(Default)]
struct StubState {
    issues: Vec<Value>,
    branches: Vec<Value>,
    pulls: Vec<Value>,
    check_runs: BTreeMap<String, Vec<Value>>,
}

struct GhStub {
    base: String,
    task: tokio::task::JoinHandle<()>,
}

async fn stub_issues(State(state): State<Arc<Mutex<StubState>>>) -> axum::Json<Value> {
    axum::Json(Value::Array(
        state.lock().expect("stub state").issues.clone(),
    ))
}

async fn stub_branches(State(state): State<Arc<Mutex<StubState>>>) -> axum::Json<Value> {
    axum::Json(Value::Array(
        state.lock().expect("stub state").branches.clone(),
    ))
}

async fn stub_pulls(State(state): State<Arc<Mutex<StubState>>>) -> axum::Json<Value> {
    axum::Json(Value::Array(
        state.lock().expect("stub state").pulls.clone(),
    ))
}

async fn stub_check_runs(
    State(state): State<Arc<Mutex<StubState>>>,
    Path((_owner, _repo, sha)): Path<(String, String, String)>,
) -> axum::Json<Value> {
    let runs = state
        .lock()
        .expect("stub state")
        .check_runs
        .get(&sha)
        .cloned()
        .unwrap_or_default();
    axum::Json(json!({"total_count": runs.len(), "check_runs": runs}))
}

impl GhStub {
    async fn start(state: StubState) -> GhStub {
        let state = Arc::new(Mutex::new(state));
        let app = Router::new()
            .route("/repos/{owner}/{repo}/issues", get(stub_issues))
            .route("/repos/{owner}/{repo}/branches", get(stub_branches))
            .route("/repos/{owner}/{repo}/pulls", get(stub_pulls))
            .route(
                "/repos/{owner}/{repo}/commits/{sha}/check-runs",
                get(stub_check_runs),
            )
            .with_state(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind github stub");
        let addr = listener.local_addr().expect("github stub addr");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        GhStub {
            base: format!("http://{addr}"),
            task,
        }
    }

    fn sources(&self) -> IntegrationSources {
        IntegrationSources {
            github_read_token: Some("test-github-read-token".to_owned()),
            github_api_base: self.base.clone(),
            lead_retention_apply: false,
        }
    }

    fn shutdown(self) {
        self.task.abort();
    }
}

fn issue_fixture(number: u64, id: u64, state: &str) -> Value {
    json!({
        "id": id,
        "number": number,
        "title": format!("C4 bridge #{number}"),
        "state": state,
        "html_url": format!("https://github.com/{REPO_SLUG}/issues/{number}"),
    })
}

fn branch_fixture(name: &str, sha: &str) -> Value {
    json!({"name": name, "commit": {"sha": sha}})
}

fn pull_fixture(number: u64, id: u64, head_ref: &str, head_sha: &str, body: &str) -> Value {
    json!({
        "id": id,
        "number": number,
        "title": format!("#{number} C4 bridge"),
        "body": body,
        "state": "open",
        "head": {"ref": head_ref, "sha": head_sha},
        "base": {"ref": "main"},
        "merged": false,
        "merged_at": Value::Null,
        "merge_commit_sha": Value::Null,
        "html_url": format!("https://github.com/{REPO_SLUG}/pull/{number}"),
    })
}

fn check_run_fixture(
    id: u64,
    name: &str,
    head_sha: &str,
    conclusion: &str,
    pull_numbers: &[u64],
) -> Value {
    json!({
        "id": id,
        "name": name,
        "status": "completed",
        "conclusion": conclusion,
        "head_sha": head_sha,
        "pull_requests": pull_numbers
            .iter()
            .map(|number| json!({"number": number}))
            .collect::<Vec<_>>(),
    })
}

async fn repository(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.channel",
        b"test-github-channel-token",
        "tenant",
    )
    .await
    .expect("the sealed GitHub credential");
    let repository = store::repository::create_repository_tx(
        &mut tx,
        seeded.tenant,
        &store::repository::NewRepository {
            provider: "github".to_owned(),
            url: REPO_URL.to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: Some(secret.id),
        },
    )
    .await
    .expect("the repository row");
    tx.commit().await.expect("commit");
    repository.id
}

// ── EB1.1 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_output_records_the_matching_delivery_step() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let dev = charter(&pg, alice.tenant, alice.user_id, implementer, "eb1").await;

    let branch = bridge_ok(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "branch",
        json!({"name": "issue/4282-c4-evidence-bridge", "base": "main"}),
        IntegrationSources::default(),
    )
    .await;
    assert_eq!(branch.outcome, "recorded", "{branch:?}");
    assert_eq!(branch.step, "branch");
    assert_eq!(branch.result["step"], json!("branch"));
    assert_eq!(
        branch.result["evidence"]["name"],
        json!("issue/4282-c4-evidence-bridge")
    );

    let head = hex_sha(0xab01);
    let pr = bridge_ok(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "pull_request",
        json!({
            "number": 4300,
            "url": format!("https://github.com/{REPO_SLUG}/pull/4300"),
            "head_sha": head,
        }),
        IntegrationSources::default(),
    )
    .await;
    assert_eq!(pr.outcome, "recorded", "{pr:?}");
    assert_eq!(pr.result["step"], json!("pull_request"));
    assert_eq!(pr.result["evidence"]["head_sha"], json!(head));

    let read = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.get",
        json!({"development_project_id": dev}),
    )
    .await;
    let steps: Vec<&str> = read["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .filter_map(|step| step["step"].as_str())
        .collect();
    assert_eq!(steps, vec!["branch", "pull_request"], "{read}");
    assert_eq!(step_rows(&pg, &dev, "branch").await, 1);
}

// ── EB1.2 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_claim_contradicting_synced_github_facts_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let admin = seeded.user_id;
    let implementer = coder(&pg, seeded.tenant).await;
    let repository_id = repository(&pg, &seeded).await;

    let head = hex_sha(0xbb01);
    let mut state = StubState {
        issues: vec![issue_fixture(4282, 900001, "open")],
        branches: vec![
            branch_fixture("main", &hex_sha(0xaa01)),
            branch_fixture("issue/4282-c4-evidence-bridge", &head),
        ],
        pulls: vec![pull_fixture(
            4301,
            800001,
            "issue/4282-c4-evidence-bridge",
            &head,
            "Closes #4282",
        )],
        ..StubState::default()
    };
    state.check_runs.insert(
        head.clone(),
        vec![check_run_fixture(
            700001,
            "checks",
            &head,
            "failure",
            &[4301],
        )],
    );
    let stub = GhStub::start(state).await;
    ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;

    let dev = charter(&pg, seeded.tenant, admin, implementer, "eb2").await;
    bridge_ok(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        "branch",
        json!({"name": "issue/4282-c4-evidence-bridge", "base": "main"}),
        IntegrationSources::default(),
    )
    .await;

    let pr = bridge_ok(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        "pull_request",
        json!({
            "number": 4301,
            "url": format!("https://github.com/{REPO_SLUG}/pull/4301"),
            "head_sha": head,
        }),
        IntegrationSources::default(),
    )
    .await;
    assert_eq!(pr.outcome, "recorded", "{pr:?}");
    assert_eq!(
        pr.result["evidence"]["github_fact"]["kind"],
        json!("pull_request"),
        "the accepted step carries the verified GitHub fact reference: {pr:?}"
    );

    // The same pull_request claim again is a no-op: the server-added `github_fact` key does
    // not make the evidence differ.
    let repeat = bridge_ok(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        "pull_request",
        json!({
            "number": 4301,
            "url": format!("https://github.com/{REPO_SLUG}/pull/4301"),
            "head_sha": head,
        }),
        IntegrationSources::default(),
    )
    .await;
    assert_eq!(repeat.outcome, "already_recorded", "{repeat:?}");
    assert_eq!(step_rows(&pg, &dev, "pull_request").await, 1);

    // The synced check run on `head` concluded `failure`; claiming a green CI is refused.
    let refusal = bridge(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        AgentStepOutput {
            step: "ci".to_owned(),
            evidence: json!({"run_id": "run-1", "sha": head, "verdict": "green"}),
        },
        IntegrationSources::default(),
    )
    .await
    .expect_err("a contradicting CI claim must be refused");
    assert_eq!(refusal.status, 409, "{refusal:?}");
    assert_eq!(refusal.code, "github_fact_mismatch", "{refusal:?}");
    assert!(
        refusal.detail.contains("failure") && refusal.detail.contains("checks"),
        "the mismatch names the failing synced check: {}",
        refusal.detail
    );
    assert_eq!(
        step_rows(&pg, &dev, "ci").await,
        0,
        "no ci step row is written for the refused claim"
    );
    stub.shutdown();
}

// ── EB1.3 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_on_acceptance_closes_the_unit() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let admin = seeded.user_id;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, seeded.tenant).await;

    let head = hex_sha(0xcc01);
    let digest = "sha256:serving-c4";
    let github = support::GitHubStub::start("ahead").await;
    github.add_run("run-eb3", "success", &head);
    let probe = support::ProbeStub::start(200, digest).await;

    let dev = charter(&pg, seeded.tenant, admin, implementer, "eb3").await;

    bridge_ok(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        "branch",
        json!({"name": "issue/4282-eb3", "base": "main"}),
        IntegrationSources::default(),
    )
    .await;
    bridge_ok(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        "pull_request",
        json!({
            "number": 1764,
            "url": format!("https://github.com/{REPO_SLUG}/pull/1764"),
            "head_sha": head,
        }),
        IntegrationSources::default(),
    )
    .await;
    bridge_ok(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        "ci",
        json!({"run_id": "run-eb3", "sha": head, "verdict": "green"}),
        IntegrationSources::default(),
    )
    .await;

    // The independent review gate: the implementer opens it, the reviewer decides it.
    let review = ok(
        &pg,
        seeded.tenant,
        implementer,
        "development_projects.review_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    decide(
        &pg,
        seeded.tenant,
        reviewer,
        review["approval_id"].as_str().expect("review approval id"),
    )
    .await;

    // The merge gate: a person other than the implementer approves; then the merge step.
    let merge_gate = ok(
        &pg,
        seeded.tenant,
        implementer,
        "development_projects.merge_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    decide(
        &pg,
        seeded.tenant,
        admin,
        merge_gate["approval_id"]
            .as_str()
            .expect("merge approval id"),
    )
    .await;
    bridge_ok(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        "merge",
        json!({"merge_sha": head}),
        IntegrationSources::default(),
    )
    .await;

    bridge_ok(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        "rollback_plan",
        json!({
            "prior_digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
            "method": "flux: pin the image digest back to the previous release",
            "tested": true,
            "backward_compatible": true,
            "evidence": ["staging rollback exercised; /health 200 at the prior digest"],
        }),
        IntegrationSources::default(),
    )
    .await;

    let deploy_gate = ok(
        &pg,
        seeded.tenant,
        implementer,
        "development_projects.deploy_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    decide(
        &pg,
        seeded.tenant,
        admin,
        deploy_gate["approval_id"]
            .as_str()
            .expect("deploy approval id"),
    )
    .await;
    bridge_ok(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        "deploy",
        json!({"digest": digest, "migration_generation": 70}),
        IntegrationSources::default(),
    )
    .await;
    bridge_ok(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        "live_verify",
        json!({
            "health_status": 200,
            "serving_digest": digest,
            "check_url": probe.check_url(),
            "acceptance_command": "true",
            "acceptance_exit": 0,
        }),
        IntegrationSources::default(),
    )
    .await;

    let closed = bridge_ok(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        "close",
        json!({}),
        github.sources(),
    )
    .await;
    assert_eq!(closed.outcome, "closed", "{closed:?}");
    assert_eq!(closed.step, "close");
    assert_eq!(closed.result["merge_sha"], json!(head), "{closed:?}");
    assert_eq!(closed.result["deployed_digest"], json!(digest));
    assert_eq!(closed.result["ci_run_id"], json!("run-eb3"));
    assert_eq!(closed.result["reviewer_id"], json!(reviewer.to_string()));

    let read = ok(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.get",
        json!({"development_project_id": dev}),
    )
    .await;
    assert_eq!(read["status"], json!("closed"), "{read}");
    assert_eq!(read["steps"].as_array().map(Vec::len), Some(7));
    assert_eq!(read["closure"]["deployed_digest"], json!(digest));

    // Closing again is a no-op: the same closure is returned.
    let repeat = bridge_ok(
        &pg,
        seeded.tenant,
        implementer,
        &dev,
        "close",
        json!({}),
        github.sources(),
    )
    .await;
    assert_eq!(repeat.outcome, "already_closed", "{repeat:?}");
    assert_eq!(repeat.result["merge_sha"], json!(head));
}

// ── EB1.4 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_same_step_twice_is_an_idempotent_no_op() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let dev = charter(&pg, alice.tenant, alice.user_id, implementer, "eb4").await;

    let evidence = json!({"name": "issue/4282-eb4", "base": "main"});
    let first = bridge_ok(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "branch",
        evidence.clone(),
        IntegrationSources::default(),
    )
    .await;
    assert_eq!(first.outcome, "recorded", "{first:?}");

    let second = bridge_ok(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "branch",
        evidence,
        IntegrationSources::default(),
    )
    .await;
    assert_eq!(second.outcome, "already_recorded", "{second:?}");
    assert_eq!(second.step, "branch");
    assert_eq!(second.result["step"], first.result["step"]);
    assert_eq!(second.result["evidence"], first.result["evidence"]);
    assert_eq!(step_rows(&pg, &dev, "branch").await, 1);
}

// ── EB1.5 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_contradicting_second_claim_is_refused_step_conflict() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let dev = charter(&pg, alice.tenant, alice.user_id, implementer, "eb5").await;

    bridge_ok(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "branch",
        json!({"name": "issue/4282-eb5-a", "base": "main"}),
        IntegrationSources::default(),
    )
    .await;

    let refusal = bridge(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        AgentStepOutput {
            step: "branch".to_owned(),
            evidence: json!({"name": "issue/4282-eb5-b", "base": "main"}),
        },
        IntegrationSources::default(),
    )
    .await
    .expect_err("a contradicting second claim must be refused");
    assert_eq!(refusal.status, 409, "{refusal:?}");
    assert_eq!(refusal.code, "step_conflict", "{refusal:?}");
    assert_eq!(step_rows(&pg, &dev, "branch").await, 1);
}

// ── EB1.6 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_agent_output_parser_reads_a_fenced_delivery_object() {
    let fenced = "The step is complete.\n```json\n\
        {\"step\":\"branch\",\"evidence\":{\"name\":\"issue/4282-c4\",\"base\":\"main\"}}\n```\n";
    let parsed = agent_step_from_output(fenced)
        .expect("the fenced object parses")
        .expect("a delivery-evidence object");
    assert_eq!(parsed.step, "branch");
    assert_eq!(parsed.evidence["name"], json!("issue/4282-c4"));

    // An ordinary prose draft carries no delivery-evidence object.
    assert!(
        agent_step_from_output("Here is the draft analysis, with no structured block.")
            .expect("prose is not an error")
            .is_none()
    );
    // A JSON object without a `step` string is not a delivery-evidence object either.
    assert!(
        agent_step_from_output("{\"summary\":\"a draft\"}")
            .expect("an ordinary object is not an error")
            .is_none()
    );
    // A `step` object with an unknown field is a typed refusal, not a silent skip.
    let error = agent_step_from_output("{\"step\":\"branch\",\"unexpected\":true}")
        .expect_err("an unknown field is refused");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "invalid_value", "{error:?}");
}

// ── EB1.7 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_step_is_a_typed_refusal() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let dev = charter(&pg, alice.tenant, alice.user_id, implementer, "eb7").await;

    let refusal = bridge(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        AgentStepOutput {
            step: "teleport".to_owned(),
            evidence: json!({}),
        },
        IntegrationSources::default(),
    )
    .await
    .expect_err("an unknown step must be refused");
    assert_eq!(refusal.status, 422, "{refusal:?}");
    assert_eq!(refusal.code, "invalid_value", "{refusal:?}");
    assert!(
        refusal.detail.contains("teleport"),
        "the refusal names the unknown step: {}",
        refusal.detail
    );

    // Malformed evidence for a known step is refused before any row is written.
    let refusal = bridge(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        AgentStepOutput {
            step: "branch".to_owned(),
            evidence: json!({"name": "issue/4282-eb7"}),
        },
        IntegrationSources::default(),
    )
    .await
    .expect_err("missing `base` must be refused");
    assert_eq!(refusal.status, 422, "{refusal:?}");
    assert_eq!(refusal.code, "invalid_value", "{refusal:?}");
    assert_eq!(step_rows(&pg, &dev, "branch").await, 0);
}

// ── EB1.9 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bridge_run_output_records_a_development_runs_step() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let dev = charter(&pg, alice.tenant, alice.user_id, implementer, "eb9").await;
    let read = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.get",
        json!({"development_project_id": dev}),
    )
    .await;
    let project_id = Uuid::parse_str(read["project_id"].as_str().expect("a project id"))
        .expect("a project uuid");

    // The executor hook parses the agent step's fenced delivery object and records the step.
    let output = bridge_run_output(
        &pg.runtime,
        alice.tenant,
        APP_KEY,
        implementer,
        project_id,
        "Done.\n```json\n{\"step\":\"branch\",\"evidence\":{\"name\":\"issue/4282-eb9\",\"base\":\"main\"}}\n```",
    )
    .await
    .expect("the bridge does not refuse a valid output")
    .expect("a delivery-evidence outcome");
    assert_eq!(output.outcome, "recorded", "{output:?}");
    assert_eq!(output.result["step"], json!("branch"));
    assert_eq!(step_rows(&pg, &dev, "branch").await, 1);

    // An ordinary prose draft on a development project is not a delivery-evidence output.
    let none = bridge_run_output(
        &pg.runtime,
        alice.tenant,
        APP_KEY,
        implementer,
        project_id,
        "A prose draft with no structured delivery block.",
    )
    .await
    .expect("prose is not an error");
    assert!(none.is_none(), "{none:?}");
}

// ── EB1.8 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_without_a_development_charter_is_unaffected() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The run's ordinary project carries no development charter: the bridge returns None and
    // never parses or records the output, so an ordinary agent run is unaffected.
    let output = bridge_run_output(
        &pg.runtime,
        alice.tenant,
        APP_KEY,
        alice.user_id,
        Uuid::now_v7(),
        "{\"step\":\"branch\",\"evidence\":{\"name\":\"issue/4282-x\",\"base\":\"main\"}}",
    )
    .await
    .expect("a non-development run is not an error");
    assert!(output.is_none(), "{output:?}");
}
