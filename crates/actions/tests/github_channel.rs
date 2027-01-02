//! T6 — the GitHub channel (SPEC_V2 §9.1, §12 row T6; conveyor#3177).
//!
//! Five offline scenarios against an ephemeral Postgres 19 and a GitHub stub:
//!
//! * GHCHP1.1 `ghchp1_1_sync_records_issue_branch_pr_check_and_merge_facts`
//! * GHCHP1.2 `ghchp1_2_repeated_sync_is_idempotent_and_retains_history`
//! * GHCHP2.1 `ghchp2_1_ci_passing_claim_refused_when_synced_check_failed`
//! * GHCHP2.2 `ghchp2_2_merge_step_accepted_only_for_synced_merge_sha`
//! * GHCHP3.1 `ghchp3_1_unit_state_read_from_synced_rows_without_github`
//!
//! conveyor#4437 (development_projects.sync_github completes within its timeout):
//!
//! * @verify=SYNCGH.1 `ghchp1_1_sync_records_issue_branch_pr_check_and_merge_facts`
//! * @verify=SYNCGH.2 `ghchp1_2_repeated_sync_is_idempotent_and_retains_history`
//! * @verify=SYNCGH.3 `sync_github_fetches_check_runs_with_bounded_concurrency_and_dedupes`
//! * @verify=SYNCGH.4 `sync_github_is_registered_once_with_a_600_s_timeout`
//! * @verify=SYNCGH.5 the live sync on nonagenticai/conveyor after deploy: a produced
//!   outcome deferred to `acceptance-blocked-by #1285`; no offline test proves it
//!
//! conveyor#4557 (development_projects.sync_github paginates the pull-request list):
//!
//! * @verify=SYNCPAGE.1 `sync_github_paginates_pull_requests_until_a_short_page`
//! * @verify=SYNCPAGE.2 `sync_github_dedupes_pull_requests_across_page_boundaries`
//! * @verify=SYNCPAGE.3 `sync_github_reads_the_checks_of_an_open_pr_beyond_the_first_page`
//!
//! conveyor#4577 (development_projects.sync_github completes after pull-list pagination):
//!
//! * @verify=SYNCTO.1 `sync_github_bounds_check_run_fetch_to_the_head_window`
//! * @verify=SYNCTO.2 `sync_github_declares_a_600000_ms_timeout`

use crate::support;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use conveyor_actions::{InvokeRequest, invoke, invoke_with_build, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_actions::sources::IntegrationSources;

const REPO_SLUG: &str = "nonagenticai/conveyor";
const REPO_URL: &str = "https://github.com/nonagenticai/conveyor";

fn hex_sha(seed: u64) -> String {
    format!("{seed:040x}")
}

// ── the GitHub stub ─────────────────────────────────────────────────────────────────────

#[derive(Default)]
struct StubState {
    issues: Vec<Value>,
    branches: Vec<Value>,
    pulls: Vec<Value>,
    check_runs: BTreeMap<String, Vec<Value>>,
    calls: Vec<String>,
    /// Check-run reads currently being served; `max_in_flight` is the high-water mark
    /// (conveyor#4437: the per-SHA reads run concurrently, bounded to 8).
    in_flight: usize,
    max_in_flight: usize,
    /// An artificial delay in the check-run handler so overlapping reads are observable.
    check_run_delay_ms: u64,
}

struct GhStub {
    base: String,
    state: Arc<Mutex<StubState>>,
    task: tokio::task::JoinHandle<()>,
}

async fn stub_issues(State(state): State<Arc<Mutex<StubState>>>) -> axum::Json<Value> {
    let mut state = state.lock().expect("stub state");
    state.calls.push("issues".to_owned());
    axum::Json(Value::Array(state.issues.clone()))
}

async fn stub_branches(State(state): State<Arc<Mutex<StubState>>>) -> axum::Json<Value> {
    let mut state = state.lock().expect("stub state");
    state.calls.push("branches".to_owned());
    axum::Json(Value::Array(state.branches.clone()))
}

async fn stub_pulls(
    State(state): State<Arc<Mutex<StubState>>>,
    Query(query): Query<BTreeMap<String, String>>,
) -> axum::Json<Value> {
    let page: usize = query
        .get("page")
        .and_then(|value| value.parse().ok())
        .filter(|page: &usize| *page > 0)
        .unwrap_or(1);
    let per_page: usize = query
        .get("per_page")
        .and_then(|value| value.parse().ok())
        .filter(|size: &usize| *size > 0)
        .unwrap_or(30);
    let sort = query.get("sort").cloned().unwrap_or_default();
    let direction = query.get("direction").cloned().unwrap_or_default();
    let mut state = state.lock().expect("stub state");
    state.calls.push(format!(
        "pulls:page={page}:per_page={per_page}:sort={sort}:direction={direction}"
    ));
    let start = page.saturating_sub(1).saturating_mul(per_page);
    let rows = if start >= state.pulls.len() {
        Vec::new()
    } else {
        let end = (start + per_page).min(state.pulls.len());
        state.pulls[start..end].to_vec()
    };
    axum::Json(Value::Array(rows))
}

async fn stub_check_runs(
    State(state): State<Arc<Mutex<StubState>>>,
    Path((_owner, _repo, sha)): Path<(String, String, String)>,
) -> axum::Json<Value> {
    let (runs, delay_ms) = {
        let mut state = state.lock().expect("stub state");
        state.calls.push(format!("check-runs:{sha}"));
        state.in_flight += 1;
        if state.in_flight > state.max_in_flight {
            state.max_in_flight = state.in_flight;
        }
        (
            state.check_runs.get(&sha).cloned().unwrap_or_default(),
            state.check_run_delay_ms,
        )
    };
    if delay_ms > 0 {
        tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
    }
    state.lock().expect("stub state").in_flight -= 1;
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
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind github stub");
        let addr = listener.local_addr().expect("github stub addr");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        GhStub {
            base: format!("http://{addr}"),
            state,
            task,
        }
    }

    fn sources(&self) -> IntegrationSources {
        IntegrationSources {
            github_read_token: Some("test-github-read-token".to_owned()),
            github_api_base: self.base.clone(),
            ..Default::default()
        }
    }

    fn update(&self, change: impl FnOnce(&mut StubState)) {
        let mut state = self.state.lock().expect("stub state");
        change(&mut state);
    }

    fn calls(&self) -> Vec<String> {
        self.state.lock().expect("stub state").calls.clone()
    }

    fn shutdown(self) {
        self.task.abort();
    }
}

fn issue_fixture(number: u64, id: u64, state: &str) -> Value {
    json!({
        "id": id,
        "number": number,
        "title": format!("T6: GitHub channel #{number}"),
        "state": state,
        "html_url": format!("https://github.com/{REPO_SLUG}/issues/{number}"),
    })
}

fn branch_fixture(name: &str, sha: &str) -> Value {
    json!({"name": name, "commit": {"sha": sha}})
}

fn pull_fixture(
    number: u64,
    id: u64,
    head_ref: &str,
    head_sha: &str,
    body: &str,
    merged: Option<(&str, &str)>,
) -> Value {
    let (state, merged_at, merge_commit_sha) = match merged {
        Some((merge_sha, merged_at)) => ("closed", json!(merged_at), json!(merge_sha)),
        None => ("open", Value::Null, Value::Null),
    };
    json!({
        "id": id,
        "number": number,
        "title": format!("#{number} GitHub channel"),
        "body": body,
        "state": state,
        "head": {"ref": head_ref, "sha": head_sha},
        "base": {"ref": "main"},
        "merged": merged.is_some(),
        "merged_at": merged_at,
        "merge_commit_sha": merge_commit_sha,
        "html_url": format!("https://github.com/{REPO_SLUG}/pull/{number}"),
    })
}

fn check_run_fixture(
    id: u64,
    name: &str,
    head_sha: &str,
    status: &str,
    conclusion: Option<&str>,
    pull_numbers: &[u64],
) -> Value {
    json!({
        "id": id,
        "name": name,
        "status": status,
        "conclusion": conclusion,
        "head_sha": head_sha,
        "pull_requests": pull_numbers
            .iter()
            .map(|number| json!({"number": number}))
            .collect::<Vec<_>>(),
    })
}

// ── request + seed helpers ──────────────────────────────────────────────────────────────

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
        app_key: "conveyor-test".to_owned(),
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

async fn refused(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    action: &str,
    input: Value,
    sources: IntegrationSources,
) -> conveyor_actions::ActionError {
    invoke_with_build(
        &pg.runtime,
        registry(),
        tenant,
        request(actor, action, input),
        Default::default(),
        sources,
    )
    .await
    .expect_err("the action must be refused")
}

/// A tenant, one admin and a distinct implementer member, plus a registered repository with a
/// sealed GitHub credential.
async fn setup() -> (support::Pg, support::Seeded, Uuid, Uuid, Uuid) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let admin = seeded.user_id;
    let implementer = coder(&pg, seeded.tenant).await;
    let repository_id = repository(&pg, &seeded).await;
    (pg, seeded, admin, implementer, repository_id)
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

async fn charter(
    pg: &support::Pg,
    seeded: &support::Seeded,
    admin: Uuid,
    implementer: Uuid,
    tag: &str,
) -> String {
    support::seed_board_template(pg, seeded.tenant).await;
    let project = ok(
        pg,
        seeded.tenant,
        admin,
        "development_projects.charter",
        json!({
            "title": format!("GitHub channel unit {tag} {}", Uuid::now_v7().simple()),
            "repo": REPO_SLUG,
            "lane": format!("issue/3177-{tag}"),
            "issue_ref": format!("{REPO_SLUG}#3177"),
            "implementer_id": implementer,
            "acceptance_command": "bash scripts/ci/tests/github_channel.sh",
        }),
    )
    .await;
    project["id"].as_str().expect("a project id").to_owned()
}

async fn record(
    pg: &support::Pg,
    seeded: &support::Seeded,
    actor: Uuid,
    development_project_id: &str,
    step: &str,
    evidence: Value,
) -> Value {
    ok(
        pg,
        seeded.tenant,
        actor,
        "development_projects.record_step",
        json!({
            "development_project_id": development_project_id,
            "step": step,
            "evidence": evidence,
        }),
    )
    .await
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

async fn count(pg: &support::Pg, table: &str, repository_id: Uuid) -> i64 {
    let sql = format!("SELECT count(*) FROM {table} WHERE repository_id = $1");
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(repository_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the fact rows")
}

/// The base state: issue #3177, the lane branch and an open PR with one failing check.
fn base_state(elsewhere: bool) -> StubState {
    let main_sha = hex_sha(0xaa01);
    let open_head = hex_sha(0xbb01);
    let merged_head = hex_sha(0xcc01);
    let merge_sha = hex_sha(0xdd01);
    let mut state = StubState {
        issues: vec![issue_fixture(
            3177,
            900001,
            if elsewhere { "closed" } else { "open" },
        )],
        branches: vec![
            branch_fixture("main", &main_sha),
            branch_fixture("issue/3177-github-channel-sync", &open_head),
            branch_fixture("issue/999-elsewhere", &merged_head),
        ],
        pulls: vec![
            pull_fixture(
                4001,
                800001,
                "issue/3177-github-channel-sync",
                &open_head,
                "Closes #3177",
                None,
            ),
            pull_fixture(
                4002,
                800002,
                "issue/999-elsewhere",
                &merged_head,
                "Closes #999",
                Some((&merge_sha, "2026-12-20T10:00:00Z")),
            ),
        ],
        ..StubState::default()
    };
    state.check_runs.insert(
        open_head.clone(),
        vec![check_run_fixture(
            700001,
            "checks",
            &open_head,
            "completed",
            Some("failure"),
            &[4001],
        )],
    );
    state.check_runs.insert(
        merged_head.clone(),
        vec![check_run_fixture(
            700002,
            "checks",
            &merged_head,
            "completed",
            Some("success"),
            &[4002],
        )],
    );
    state
}

// ── GHCHP1.1 ────────────────────────────────────────────────────────────────────────────

/// @verify=SYNCGH.1 — the concurrent fetch writes the same issue, branch, PR, check-run and
/// merge facts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ghchp1_1_sync_records_issue_branch_pr_check_and_merge_facts() {
    let (pg, seeded, admin, _implementer, repository_id) = setup().await;
    let stub = GhStub::start(base_state(false)).await;
    let output = ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;

    assert_eq!(output["repository_id"], repository_id.to_string());
    assert_eq!(output["issues"], 1, "{output}");
    assert_eq!(output["branches"], 3, "{output}");
    assert_eq!(output["pull_requests"], 2, "{output}");
    assert_eq!(output["check_runs"], 2, "{output}");
    assert_eq!(output["merges"], 1, "{output}");
    assert_eq!(output["inserted"], 9, "{output}");
    assert_eq!(output["updated"], 0, "{output}");
    assert_eq!(output["history"], 0, "{output}");

    assert_eq!(count(&pg, "github_issue_fact", repository_id).await, 1);
    assert_eq!(count(&pg, "github_branch_fact", repository_id).await, 3);
    assert_eq!(
        count(&pg, "github_pull_request_fact", repository_id).await,
        2
    );
    assert_eq!(count(&pg, "github_check_run_fact", repository_id).await, 2);
    assert_eq!(count(&pg, "github_merge_fact", repository_id).await, 1);
    assert_eq!(count(&pg, "github_fact_history", repository_id).await, 0);

    // Keyed by GitHub identifiers and SHAs.
    let issue: (i64, i64, String) = sqlx::query_as(
        "SELECT github_id, number, state FROM github_issue_fact
          WHERE repository_id = $1 AND number = 3177",
    )
    .bind(repository_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the issue fact row");
    assert_eq!(issue, (900001, 3177, "open".to_owned()));

    let head_sha = hex_sha(0xbb01);
    let pr: (i64, String) = sqlx::query_as(
        "SELECT number, head_sha FROM github_pull_request_fact
          WHERE repository_id = $1 AND number = 4001",
    )
    .bind(repository_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the PR fact row");
    assert_eq!(pr, (4001, head_sha.clone()));

    let check: (i64, Option<String>) = sqlx::query_as(
        "SELECT github_id, conclusion FROM github_check_run_fact
          WHERE repository_id = $1 AND head_sha = $2",
    )
    .bind(repository_id)
    .bind(&head_sha)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the check-run fact row");
    assert_eq!(check, (700001, Some("failure".to_owned())));

    let merge_sha = hex_sha(0xdd01);
    let merge: (i64, String) = sqlx::query_as(
        "SELECT pull_number, merge_sha FROM github_merge_fact
          WHERE repository_id = $1 AND merge_sha = $2",
    )
    .bind(repository_id)
    .bind(&merge_sha)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the merge fact row");
    assert_eq!(merge, (4002, merge_sha));

    stub.shutdown();
}

// ── GHCHP1.2 ────────────────────────────────────────────────────────────────────────────

/// @verify=SYNCGH.2 — a repeated sync stays idempotent and retains the changed fact in history.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ghchp1_2_repeated_sync_is_idempotent_and_retains_history() {
    let (pg, seeded, admin, _implementer, repository_id) = setup().await;
    let stub = GhStub::start(base_state(false)).await;
    let first = ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;
    assert_eq!(first["check_runs"], 2, "{first}");
    assert_eq!(first["history"], 0, "{first}");

    // The open PR's check changes from failing to passing.
    let open_head = hex_sha(0xbb01);
    stub.update(|state| {
        state.check_runs.insert(
            open_head.clone(),
            vec![check_run_fixture(
                700001,
                "checks",
                &open_head,
                "completed",
                Some("success"),
                &[4001],
            )],
        );
    });
    let second = ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;
    assert_eq!(second["issues"], 0, "{second}");
    assert_eq!(second["branches"], 0, "{second}");
    assert_eq!(second["pull_requests"], 0, "{second}");
    assert_eq!(second["check_runs"], 1, "{second}");
    assert_eq!(second["merges"], 0, "{second}");
    assert_eq!(second["inserted"], 0, "{second}");
    assert_eq!(second["updated"], 1, "{second}");
    assert_eq!(second["history"], 1, "{second}");

    // No duplicate rows; the check row reflects the new conclusion.
    assert_eq!(count(&pg, "github_check_run_fact", repository_id).await, 2);
    assert_eq!(count(&pg, "github_issue_fact", repository_id).await, 1);
    assert_eq!(count(&pg, "github_branch_fact", repository_id).await, 3);
    assert_eq!(
        count(&pg, "github_pull_request_fact", repository_id).await,
        2
    );
    assert_eq!(count(&pg, "github_merge_fact", repository_id).await, 1);
    let conclusion: Option<String> = sqlx::query_scalar(
        "SELECT conclusion FROM github_check_run_fact
          WHERE repository_id = $1 AND github_id = 700001",
    )
    .bind(repository_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the updated check row");
    assert_eq!(conclusion.as_deref(), Some("success"));

    // The previous fact is retained as history.
    let (previous, current): (Value, Value) = sqlx::query_as(
        "SELECT previous, current FROM github_fact_history
          WHERE repository_id = $1 AND fact_kind = 'check_run' AND fact_key = '700001'",
    )
    .bind(repository_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the retained history row");
    assert_eq!(previous["conclusion"], "failure", "{previous}");
    assert_eq!(current["conclusion"], "success", "{current}");
    stub.shutdown();
}

// ── GHCHP2.1 ────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ghchp2_1_ci_passing_claim_refused_when_synced_check_failed() {
    let (pg, seeded, admin, implementer, repository_id) = setup().await;
    let stub = GhStub::start(base_state(false)).await;
    ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;
    let head_sha = hex_sha(0xbb01);
    let project = charter(&pg, &seeded, admin, implementer, "p21").await;
    record(
        &pg,
        &seeded,
        implementer,
        &project,
        "branch",
        json!({"name": "issue/3177-github-channel-sync", "base": "main"}),
    )
    .await;
    record(
        &pg,
        &seeded,
        implementer,
        &project,
        "pull_request",
        json!({
            "number": 4001,
            "url": "https://github.com/nonagenticai/conveyor/pull/4001",
            "head_sha": head_sha,
            "paths": ["crates/actions/src/development.rs"],
        }),
    )
    .await;

    let refusal = refused(
        &pg,
        seeded.tenant,
        implementer,
        "development_projects.record_step",
        json!({
            "development_project_id": project,
            "step": "ci",
            "evidence": {"run_id": "run-1", "sha": head_sha, "verdict": "green"},
        }),
        stub.sources(),
    )
    .await;
    assert_eq!(refusal.status, 409, "{refusal:?}");
    assert_eq!(refusal.code, "github_fact_mismatch", "{refusal:?}");
    assert!(
        refusal.detail.contains("failure") && refusal.detail.contains("checks"),
        "the mismatch error names the failing synced check: {}",
        refusal.detail
    );

    // No step row is written for the refused claim.
    let ci_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM development_step
          WHERE development_project_id = $1 AND step = 'ci'",
    )
    .bind(Uuid::parse_str(&project).expect("project uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the ci steps");
    assert_eq!(ci_rows, 0);
    stub.shutdown();
}

// ── GHCHP2.2 ────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ghchp2_2_merge_step_accepted_only_for_synced_merge_sha() {
    let (pg, seeded, admin, implementer, repository_id) = setup().await;
    let stub = GhStub::start(base_state(false)).await;
    ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;
    let reviewer = support::reviewer_id(&pg).await;
    let merged_head = hex_sha(0xcc01);
    let merge_sha = hex_sha(0xdd01);
    let project = charter(&pg, &seeded, admin, implementer, "p22").await;
    record(
        &pg,
        &seeded,
        implementer,
        &project,
        "branch",
        json!({"name": "issue/999-elsewhere", "base": "main"}),
    )
    .await;
    record(
        &pg,
        &seeded,
        implementer,
        &project,
        "pull_request",
        json!({
            "number": 4002,
            "url": "https://github.com/nonagenticai/conveyor/pull/4002",
            "head_sha": merged_head,
        }),
    )
    .await;
    let ci = record(
        &pg,
        &seeded,
        implementer,
        &project,
        "ci",
        json!({"run_id": "run-merge", "sha": merged_head, "verdict": "green"}),
    )
    .await;
    assert_eq!(ci["evidence"]["github_fact"]["kind"], "check_runs", "{ci}");

    // Review + merge gate approvals, then the merge step at the synced merge SHA.
    let review = ok(
        &pg,
        seeded.tenant,
        implementer,
        "development_projects.review_gate",
        json!({"development_project_id": project}),
    )
    .await;
    decide(
        &pg,
        seeded.tenant,
        reviewer,
        review["approval_id"].as_str().expect("review approval id"),
    )
    .await;
    let merge_gate = ok(
        &pg,
        seeded.tenant,
        implementer,
        "development_projects.merge_gate",
        json!({"development_project_id": project}),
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

    let merged = record(
        &pg,
        &seeded,
        implementer,
        &project,
        "merge",
        json!({"merge_sha": merge_sha}),
    )
    .await;
    assert_eq!(
        merged["evidence"]["github_fact"]["kind"], "merge",
        "{merged}"
    );
    assert_eq!(merged["evidence"]["github_fact"]["merge_sha"], merge_sha);
    assert_eq!(merged["evidence"]["github_fact"]["pull_number"], 4002);

    // An unmerged SHA is refused by the synced facts (not recorded as a merge).
    let unmerged_sha = hex_sha(0xee99);
    let refusal = refused(
        &pg,
        seeded.tenant,
        implementer,
        "development_projects.record_step",
        json!({
            "development_project_id": project,
            "step": "merge",
            "evidence": {"merge_sha": unmerged_sha},
        }),
        stub.sources(),
    )
    .await;
    assert_eq!(refusal.status, 409, "{refusal:?}");
    assert_eq!(refusal.code, "github_fact_mismatch", "{refusal:?}");
    let merge_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM development_step
          WHERE development_project_id = $1 AND step = 'merge'",
    )
    .bind(Uuid::parse_str(&project).expect("project uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the merge steps");
    assert_eq!(merge_rows, 1);
    stub.shutdown();
}

// ── GHCHP3.1 ────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ghchp3_1_unit_state_read_from_synced_rows_without_github() {
    let (pg, seeded, admin, _implementer, repository_id) = setup().await;
    let stub = GhStub::start(base_state(false)).await;
    ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;
    let calls_before = stub.calls().len();

    // A dead API base and no token: a read that called GitHub would fail here.
    let dead_sources = IntegrationSources {
        github_read_token: None,
        github_api_base: "http://127.0.0.1:9".to_owned(),
        ..Default::default()
    };
    let state = ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.github_state",
        json!({"issue_ref": format!("{REPO_SLUG}#3177")}),
        dead_sources,
    )
    .await;
    assert_eq!(
        stub.calls().len(),
        calls_before,
        "the read must not call GitHub"
    );

    assert_eq!(state["repository_id"], repository_id.to_string());
    assert_eq!(state["issue"]["number"], 3177, "{state}");
    assert_eq!(state["issue"]["state"], "open", "{state}");
    let branches = state["branches"].as_array().expect("branches");
    assert!(
        branches
            .iter()
            .any(|branch| branch["name"] == "issue/3177-github-channel-sync"),
        "{state}"
    );
    let pulls = state["pull_requests"].as_array().expect("pull requests");
    assert!(pulls.iter().any(|pull| pull["number"] == 4001), "{state}");
    let checks = state["checks"].as_array().expect("checks");
    assert!(
        checks
            .iter()
            .any(|check| check["github_id"] == 700001 && check["conclusion"] == "failure"),
        "{state}"
    );
    // The merged PR belongs to issue #999, not this unit's state.
    assert!(
        pulls.iter().all(|pull| pull["number"] != 4002),
        "another unit's PR must not appear: {state}"
    );
    stub.shutdown();
}

// ── SYNCGH.3 / SYNCGH.4 (conveyor#4437) ─────────────────────────────────────────────────

/// @verify=SYNCGH.4 — the action declares a 600000 ms timeout, in the one entry it has.
#[test]
fn sync_github_is_registered_once_with_a_600_s_timeout() {
    let timeouts: Vec<u32> = registry()
        .iter()
        .filter(|spec| spec.name == "development_projects.sync_github")
        .map(|spec| spec.timeout_ms)
        .collect();
    assert_eq!(timeouts, [600_000]);
}

/// @verify=SYNCTO.2 — the raised timeout is 600000 ms (was 240000).
#[test]
fn sync_github_declares_a_600000_ms_timeout() {
    let spec = registry()
        .get("development_projects.sync_github")
        .expect("development_projects.sync_github is registered");
    assert_eq!(
        spec.timeout_ms, 600_000,
        "the paginated sync walled out four attempts at 240 s (conveyor#4577; 231.9 s pre-pagination)"
    );
}

/// @verify=SYNCGH.3 — per-SHA check-run reads fan out with bounded concurrency (at most 8 in
/// flight) and dedupe by check-run id.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn sync_github_fetches_check_runs_with_bounded_concurrency_and_dedupes() {
    let (pg, seeded, admin, _implementer, repository_id) = setup().await;
    let main_sha = hex_sha(0xaa02);
    let mut state = StubState {
        branches: vec![branch_fixture("main", &main_sha)],
        check_run_delay_ms: 40,
        ..StubState::default()
    };
    for i in 0..20u64 {
        let sha = hex_sha(0x1000 + i);
        state.pulls.push(pull_fixture(
            5000 + i,
            900_000 + i,
            &format!("issue/{}-sync", 5000 + i),
            &sha,
            "",
            None,
        ));
        // One run per SHA, plus one run id GitHub repeats on every SHA (deduped to one row).
        state.check_runs.insert(
            sha.clone(),
            vec![
                check_run_fixture(
                    700_000 + i,
                    "checks",
                    &sha,
                    "completed",
                    Some("success"),
                    &[5000 + i],
                ),
                check_run_fixture(
                    799_999,
                    "shared",
                    &sha,
                    "completed",
                    Some("success"),
                    &[5000 + i],
                ),
            ],
        );
    }
    let stub = GhStub::start(state).await;
    let output = ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;

    // 20 per-SHA runs + the shared run once; the default branch head has no check runs.
    assert_eq!(output["check_runs"], 21, "{output}");
    assert_eq!(count(&pg, "github_check_run_fact", repository_id).await, 21);

    let (max_in_flight, calls) = {
        let state = stub.state.lock().expect("stub state");
        (state.max_in_flight, state.calls.clone())
    };
    assert!(
        max_in_flight > 1,
        "the per-SHA check-run reads must run concurrently; max in flight was {max_in_flight}"
    );
    assert!(
        max_in_flight <= 8,
        "the check-run fan-out is bounded to 8; max in flight was {max_in_flight}"
    );
    let check_calls = calls
        .iter()
        .filter(|call| call.starts_with("check-runs:"))
        .count();
    assert_eq!(
        check_calls, 21,
        "one check-run read per distinct SHA (20 PR heads + the default branch): {calls:?}"
    );
    stub.shutdown();
}

// ── SYNCPAGE.1–3 (conveyor#4557) ─────────────────────────────────────────────────────────

/// @verify=SYNCPAGE.1 — the pull list is read page by page in created-desc order until a short
/// page, so a merged PR beyond the first 100 (PR #4423 on page 2) is synced as a fact row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sync_github_paginates_pull_requests_until_a_short_page() {
    let (pg, seeded, admin, _implementer, repository_id) = setup().await;
    let mut state = StubState::default();
    for index in 0..100u64 {
        let number = 6000 - index;
        let head_sha = hex_sha(0x2000 + index);
        let merge_sha = hex_sha(0x3000 + index);
        state.pulls.push(pull_fixture(
            number,
            900_000 + index,
            &format!("issue/{number}-page-one"),
            &head_sha,
            "",
            Some((&merge_sha, "2026-12-28T00:00:00Z")),
        ));
    }
    let work_package = "01a2c136-9811-79c7-8bbe-e33cac272b92";
    let pr_head = hex_sha(0x4423);
    let pr_merge = "3407a5cecb46c41dc4dd5ccb7fa6ea174c2a50e3";
    state.pulls.push(pull_fixture(
        4423,
        800_423,
        "wp/T0-10b4a322-sync",
        &pr_head,
        &format!("## Work packages\n\n| {work_package} |"),
        Some((pr_merge, "2026-12-29T10:23:16Z")),
    ));
    let stub = GhStub::start(state).await;
    let output = ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;

    assert_eq!(output["pull_requests"], 101, "{output}");
    assert_eq!(
        count(&pg, "github_pull_request_fact", repository_id).await,
        101
    );
    let calls = stub.calls();
    let pull_calls: Vec<&String> = calls
        .iter()
        .filter(|call| call.starts_with("pulls:"))
        .collect();
    assert_eq!(
        pull_calls.len(),
        2,
        "page 1 and then the short page 2 stop the loop: {calls:?}"
    );
    for (call, page) in pull_calls.iter().zip(["page=1", "page=2"]) {
        assert!(call.contains(page), "{call}");
        assert!(call.contains("sort=created"), "{call}");
        assert!(call.contains("direction=desc"), "{call}");
        assert!(call.contains("per_page=100"), "{call}");
    }
    assert!(
        calls.iter().all(|call| !call.contains("page=3")),
        "the short second page ends the pagination: {calls:?}"
    );

    let (github_id, number, merged, merge_sha, body): (i64, i64, bool, Option<String>, String) =
        sqlx::query_as(
            "SELECT github_id, number, merged, merge_commit_sha, body
               FROM github_pull_request_fact
              WHERE repository_id = $1 AND number = 4423",
        )
        .bind(repository_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the PR #4423 fact row");
    assert_eq!(github_id, 800_423);
    assert_eq!(number, 4423);
    assert!(merged, "the merged PR fact carries merged = true");
    assert_eq!(merge_sha.as_deref(), Some(pr_merge));
    assert!(
        body.contains(work_package),
        "the work-package id stays in the body fact: {body}"
    );
    stub.shutdown();
}

/// @verify=SYNCPAGE.2 — a pull request repeated at a page boundary (a creation during
/// pagination shifts the window) is written once, keeping the first (newest-page) occurrence.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sync_github_dedupes_pull_requests_across_page_boundaries() {
    let (pg, seeded, admin, _implementer, repository_id) = setup().await;
    let mut state = StubState::default();
    for index in 0..100u64 {
        let number = 7000 - index;
        let head_sha = hex_sha(0x4000 + index);
        state.pulls.push(pull_fixture(
            number,
            1_000_000 + number,
            &format!("issue/{number}-boundary"),
            &head_sha,
            "",
            None,
        ));
    }
    let repeated = 6901;
    state.pulls.push(pull_fixture(
        repeated,
        1_000_000 + repeated,
        "issue/6901-boundary",
        &hex_sha(0x4000 + 99),
        "",
        None,
    ));
    state.pulls.push(pull_fixture(
        6900,
        1_000_000 + 6900,
        "issue/6900-boundary",
        &hex_sha(0x4000 + 100),
        "",
        None,
    ));
    let stub = GhStub::start(state).await;
    let output = ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;

    assert_eq!(output["pull_requests"], 101, "{output}");
    assert_eq!(
        count(&pg, "github_pull_request_fact", repository_id).await,
        101
    );
    let repeated_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM github_pull_request_fact
          WHERE repository_id = $1 AND number = $2",
    )
    .bind(repository_id)
    .bind(repeated as i64)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the repeated PR");
    assert_eq!(repeated_rows, 1);
    stub.shutdown();
}

/// @verify=SYNCPAGE.3 — the check-run fan-out stays bounded and an open PR beyond the first
/// page is still read.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn sync_github_reads_the_checks_of_an_open_pr_beyond_the_first_page() {
    let (pg, seeded, admin, _implementer, repository_id) = setup().await;
    let main_sha = hex_sha(0xaa04);
    let open_head = hex_sha(0x7778);
    let mut state = StubState {
        branches: vec![branch_fixture("main", &main_sha)],
        check_run_delay_ms: 20,
        ..StubState::default()
    };
    for index in 0..100u64 {
        let number = 9000 - index;
        state.pulls.push(pull_fixture(
            number,
            1_300_000 + index,
            &format!("issue/{number}-merged"),
            &hex_sha(0xb000 + index),
            "",
            Some((&hex_sha(0xc000 + index), "2026-12-28T00:00:00Z")),
        ));
    }
    state.pulls.push(pull_fixture(
        4425,
        800_425,
        "issue/4425-open",
        &open_head,
        "",
        None,
    ));
    state.check_runs.insert(
        open_head.clone(),
        vec![check_run_fixture(
            710_000,
            "checks",
            &open_head,
            "completed",
            Some("success"),
            &[4425],
        )],
    );
    let stub = GhStub::start(state).await;
    let output = ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;

    assert_eq!(output["pull_requests"], 101, "{output}");
    assert_eq!(output["check_runs"], 1, "the open PR's own run: {output}");
    let calls = stub.calls();
    let reads = calls
        .iter()
        .filter(|call| call.starts_with("check-runs:"))
        .count();
    assert_eq!(
        reads, 22,
        "the default branch, the open PR and the 20 newest merges, not all 102 heads: {calls:?}"
    );
    assert!(
        calls.contains(&format!("check-runs:{open_head}")),
        "the open PR of page 2 is read: {calls:?}"
    );
    let max_in_flight = stub.state.lock().expect("stub state").max_in_flight;
    assert!(
        max_in_flight <= 8,
        "at most 8 reads at a time; max in flight was {max_in_flight}"
    );
    stub.shutdown();
}

/// @verify=SYNCTO.1 — check runs are read only for the heads that matter, in priority order
/// under the 100-head cap: the default branch head, every open PR head while under the cap,
/// any PR referencing an open work package awaiting acceptance while under the cap, and the 20
/// most recently merged PR heads while under the cap; every pull request across both pages is
/// still synced.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn sync_github_bounds_check_run_fetch_to_the_head_window() {
    let (pg, seeded, admin, _implementer, repository_id) = setup().await;

    // One open work package awaiting acceptance; merged PR #4300 references it by its UUID.
    // A work package owes its card (`wbs_node_work_package_card_required`, migration 0097), so
    // the fixture seeds project → board → list → card_type → card like any real work package.
    let work_package = Uuid::parse_str("01a2c136-9811-79c7-8bbe-e33cac272b92").expect("wp uuid");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Pending acceptance project') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("WP-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let board_id: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name)
         VALUES ($1, $2, 'Pending acceptance board') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board");
    let list_id: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the list");
    let card_type_id: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'feature', 'Feature') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the card type");
    let card_id: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position, created_by)
         VALUES ($1, $2, $3, $4, 'Pending acceptance work package', 0, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board_id)
    .bind(list_id)
    .bind(card_type_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the card");
    sqlx::query(
        "INSERT INTO wbs_node (id, tenant_id, project_id, kind, title, status, card_id)
         VALUES ($1, $2, $3, 'work_package', 'Pending acceptance work package', 'open', $4)",
    )
    .bind(work_package)
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(card_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the open work package");

    let main_sha = hex_sha(0xaa03);
    let oldest_head = hex_sha(0x5000);
    let open_head = hex_sha(0x7777);
    let pending_head = hex_sha(0x4300);
    let old_head = hex_sha(0x4423);
    let mut state = StubState {
        branches: vec![branch_fixture("main", &main_sha)],
        ..StubState::default()
    };
    // Page 1: 100 merged fillers (merged 2026-12-28), older than the recent-merge window.
    for index in 0..100u64 {
        let number = 8000 - index;
        let head_sha = hex_sha(0x5000 + index);
        let merge_sha = hex_sha(0x6000 + index);
        state.pulls.push(pull_fixture(
            number,
            1_100_000 + index,
            &format!("issue/{number}-window"),
            &head_sha,
            "",
            Some((&merge_sha, "2026-12-28T00:00:00Z")),
        ));
    }
    // Page 2: 25 merges of 2026-12-29 (only the newest 20 are in the window), the old merged
    // PR #4423 (unreferenced), the old merged PR #4300 (pending acceptance) and an open PR.
    for index in 0..25u64 {
        let number = 8500 + index;
        let head_sha = hex_sha(0x8000 + index);
        let merge_sha = hex_sha(0x9000 + index);
        state.pulls.push(pull_fixture(
            number,
            1_200_000 + index,
            &format!("issue/{number}-recent"),
            &head_sha,
            "",
            Some((&merge_sha, "2026-12-29T00:00:00Z")),
        ));
    }
    state.pulls.push(pull_fixture(
        4423,
        800_423,
        "issue/4423-old",
        &old_head,
        "work package body",
        Some((
            "3407a5cecb46c41dc4dd5ccb7fa6ea174c2a50e3",
            "2026-12-01T00:00:00Z",
        )),
    ));
    state.pulls.push(pull_fixture(
        4300,
        800_430,
        "issue/4300-old",
        &pending_head,
        &format!("## Work packages\n\n| {work_package} |"),
        Some((&hex_sha(0x9999), "2026-12-01T00:00:00Z")),
    ));
    state.pulls.push(pull_fixture(
        4424,
        800_424,
        "issue/4424-open",
        &open_head,
        "",
        None,
    ));
    let stub = GhStub::start(state).await;
    let output = ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;

    // Every pull request across both pages is still synced (100 + 25 + 3 = 128).
    assert_eq!(output["pull_requests"], 128, "{output}");
    assert_eq!(
        count(&pg, "github_pull_request_fact", repository_id).await,
        128
    );
    let old_pr_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM github_pull_request_fact
          WHERE repository_id = $1 AND number = 4423",
    )
    .bind(repository_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count PR #4423");
    assert_eq!(
        old_pr_rows, 1,
        "PR #4423 is still a synced pull-request fact"
    );

    let calls = stub.calls();
    let check_calls: Vec<&String> = calls
        .iter()
        .filter(|call| call.starts_with("check-runs:"))
        .collect();
    let check_shas: BTreeSet<&str> = check_calls
        .iter()
        .map(|call| call.strip_prefix("check-runs:").unwrap_or(call.as_str()))
        .collect();

    // Default branch head + the open PR head + the pending-acceptance PR head + the newest 20
    // merged PR heads (numbers 8524 down to 8505, indices 24..5).
    let mut expected: BTreeSet<String> = BTreeSet::new();
    expected.insert(main_sha.clone());
    expected.insert(open_head.clone());
    expected.insert(pending_head.clone());
    for index in 5..25u64 {
        expected.insert(hex_sha(0x8000 + index));
    }
    let expected_refs: BTreeSet<&str> = expected.iter().map(String::as_str).collect();
    assert_eq!(
        check_shas, expected_refs,
        "the check-run reads are the default branch, the open PR, the pending-acceptance PR and the 20 newest merges: {check_calls:?}"
    );
    assert_eq!(
        check_calls.len(),
        expected.len(),
        "one check-run read per selected head: {check_calls:?}"
    );
    assert!(
        !check_shas.contains(old_head.as_str()),
        "the old merged PR #4423 references no open work package and is not read: {check_calls:?}"
    );
    assert!(
        !check_shas.contains(oldest_head.as_str()),
        "the oldest 2026-12-28 merged head is outside the recent-merge window: {check_calls:?}"
    );
    assert_eq!(output["check_runs"], 0, "{output}");
    stub.shutdown();

    // With more open PRs than the cap holds: exactly 100 heads, the default branch and the open
    // PRs in list order. The pending-acceptance PR and the merges find no room left.
    let mut state = StubState {
        branches: vec![branch_fixture("main", &main_sha)],
        ..StubState::default()
    };
    state.pulls.push(pull_fixture(
        4300,
        800_430,
        "issue/4300-old",
        &pending_head,
        &format!("## Work packages\n\n| {work_package} |"),
        Some((&hex_sha(0x9999), "2026-12-01T00:00:00Z")),
    ));
    let mut capped: BTreeSet<String> = BTreeSet::from([format!("check-runs:{main_sha}")]);
    for index in 0..120u64 {
        let number = 9500 - index;
        let head_sha = hex_sha(0xd000 + index);
        if index < 99 {
            capped.insert(format!("check-runs:{head_sha}"));
        }
        state.pulls.push(pull_fixture(
            number,
            1_400_000 + index,
            &format!("issue/{number}-open"),
            &head_sha,
            "",
            None,
        ));
    }
    let stub = GhStub::start(state).await;
    let output = ok_with_sources(
        &pg,
        seeded.tenant,
        admin,
        "development_projects.sync_github",
        json!({"repository_id": repository_id}),
        stub.sources(),
    )
    .await;
    // The merged PR is stored as it was, so only the 120 open ones are written.
    assert_eq!(output["pull_requests"], 120, "{output}");
    let reads: Vec<String> = stub
        .calls()
        .into_iter()
        .filter(|call| call.starts_with("check-runs:"))
        .collect();
    assert_eq!(reads.len(), 100, "the cap is 100 heads: {reads:?}");
    assert_eq!(reads.into_iter().collect::<BTreeSet<String>>(), capped);
    stub.shutdown();
}
