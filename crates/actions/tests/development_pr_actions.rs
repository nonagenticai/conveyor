//! C5 — the work-package PR/merge callers (`development_projects.pr_open` and
//! `development_projects.pr_merge`).
//!
//! The two actions are the non-test callers of the coding gateway's `github.pulls_create` and
//! `github.pulls_merge` actions. They resolve the development project's registered repository
//! and lane, call the gateway through the engine under `Authority::Internal` (the coding
//! service keeps the GitHub App credential; no bearer leaves the conveyor), and keep the
//! existing development gates:
//!
//! * `pr_open` records the `pull_request` step from the gateway's response under
//!   `record_step`'s rules (the branch step is its predecessor and must name the head); a
//!   repeat adopts the recorded step and opens nothing.
//! * `pr_merge` requires the recorded CI verdict at green, the approved human review gate, the
//!   approved merge gate (human or earned auto-merge; no self-approval) and the exact CI head
//!   as the merge's `sha`, and returns the merge commit for the caller to record after the
//!   GitHub facts are synced.
//!
//! The tests stub the coding gateway with a local HTTP server (`CONVEYOR_EXTERNAL_CODING_URL`)
//! and serialise on one lock because the environment is process-global.

use crate::support;

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// One test at a time: `CONVEYOR_EXTERNAL_CODING_URL` is process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const CODING_URL: &str = "CONVEYOR_EXTERNAL_CODING_URL";
const REPO_URL: &str = "https://github.com/nonagenticai/conveyor";
const REPO_SLUG: &str = "nonagenticai/conveyor";
const LANE: &str = "wp/t0-1d8b9fcb-demo";

fn head_sha() -> String {
    format!("{:040x}", Uuid::now_v7().as_u128())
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
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn ok(pg: &support::Pg, tenant: TenantId, actor: Uuid, action: &str, input: Value) -> Value {
    let (_, output) = ok_status(pg, tenant, actor, action, input).await;
    output
}

async fn ok_status(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    action: &str,
    input: Value,
) -> (u16, Value) {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        tenant,
        request(actor, action, input),
    )
    .await
    .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    (outcome.status, outcome.body["output"].clone())
}

async fn refused(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    action: &str,
    input: Value,
) -> conveyor_actions::ActionError {
    invoke(
        &pg.runtime,
        registry(),
        tenant,
        request(actor, action, input),
    )
    .await
    .expect_err(&format!("{action} must be refused"))
}

/// A third principal, so the implementer, the reviewer and the deciding admin are three people.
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

#[derive(Clone)]
struct Seen {
    authorization: Option<String>,
    body: Value,
}

#[derive(Clone)]
struct StubState {
    seen: Arc<Mutex<Vec<Seen>>>,
    reply: Arc<Mutex<(StatusCode, Value)>>,
}

async fn answer(
    State(state): State<StubState>,
    headers: HeaderMap,
    axum::Json(body): axum::Json<Value>,
) -> Response {
    let authorization = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    state.seen.lock().expect("stub seen").push(Seen {
        authorization,
        body,
    });
    let (status, body) = state.reply.lock().expect("stub reply").clone();
    (status, axum::Json(body)).into_response()
}

/// The coding gateway's `POST /api/github` stub.
struct Stub {
    base: String,
    state: StubState,
}

impl Stub {
    async fn start() -> Stub {
        let state = StubState {
            seen: Arc::new(Mutex::new(Vec::new())),
            reply: Arc::new(Mutex::new((StatusCode::OK, json!({"ok": true})))),
        };
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the coding gateway stub");
        let address = listener.local_addr().expect("stub address");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{address}"),
            state,
        }
    }

    fn reply(&self, status: StatusCode, body: Value) {
        *self.state.reply.lock().expect("stub reply") = (status, body);
    }

    fn seen(&self) -> Vec<Seen> {
        self.state.seen.lock().expect("stub seen").clone()
    }
}

struct Fixture {
    pg: support::Pg,
    tenant: TenantId,
    admin: Uuid,
    reviewer: Uuid,
    implementer: Uuid,
    stub: Stub,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let reviewer = support::reviewer_id(&pg).await;
        let implementer = coder(&pg, alice.tenant).await;
        let stub = Stub::start().await;
        support::set_env(CODING_URL, &stub.base);
        Fixture {
            pg,
            tenant: alice.tenant,
            admin: alice.user_id,
            reviewer,
            implementer,
            stub,
        }
    }

    async fn register_repository(&self) -> Value {
        ok(
            &self.pg,
            self.tenant,
            self.admin,
            "repositories.create",
            json!({"url": REPO_URL}),
        )
        .await
    }

    async fn charter(&self, tag: &str, key: &str, repo: &str, lane: &str) -> String {
        support::seed_board_template(&self.pg, self.tenant).await;
        let project = ok(
            &self.pg,
            self.tenant,
            self.admin,
            "development_projects.charter",
            json!({
                "title": format!("C5 work package {tag}"),
                "key": key,
                "repo": repo,
                "lane": lane,
                "implementer_id": self.implementer,
                "acceptance_command":
                    "cargo test -p conveyor-actions --test development_pr_actions",
                "instrument_ref": "eval:development-project-v1",
            }),
        )
        .await;
        project["id"]
            .as_str()
            .expect("a development project id")
            .to_owned()
    }

    async fn record(&self, actor: Uuid, development_project_id: &str, step: &str, evidence: Value) {
        ok(
            &self.pg,
            self.tenant,
            actor,
            "development_projects.record_step",
            json!({
                "development_project_id": development_project_id,
                "step": step,
                "evidence": evidence,
            }),
        )
        .await;
    }

    async fn gate(&self, actor: Uuid, action: &str, development_project_id: &str) -> String {
        let gate = ok(
            &self.pg,
            self.tenant,
            actor,
            action,
            json!({"development_project_id": development_project_id}),
        )
        .await;
        gate["approval_id"]
            .as_str()
            .expect("an approval id")
            .to_owned()
    }

    async fn decide(&self, actor: Uuid, approval_id: &str) {
        ok(
            &self.pg,
            self.tenant,
            actor,
            "approvals.decide",
            json!({"approval_id": approval_id, "decision": "approve"}),
        )
        .await;
    }

    async fn open(
        &self,
        actor: Uuid,
        development_project_id: &str,
        extra: Value,
    ) -> Result<(u16, Value), conveyor_actions::ActionError> {
        let mut input = json!({
            "development_project_id": development_project_id,
            "title": "C5: work-package PR callers",
            "body": "Closes #4044",
        });
        if let (Some(target), Some(extra)) = (input.as_object_mut(), extra.as_object()) {
            for (field, value) in extra {
                target.insert(field.clone(), value.clone());
            }
        }
        invoke(
            &self.pg.runtime,
            registry(),
            self.tenant,
            request(actor, "development_projects.pr_open", input),
        )
        .await
        .map(|outcome| (outcome.status, outcome.body["output"].clone()))
    }

    async fn merge(
        &self,
        actor: Uuid,
        development_project_id: &str,
        extra: Value,
    ) -> Result<(u16, Value), conveyor_actions::ActionError> {
        let mut input = json!({"development_project_id": development_project_id});
        if let (Some(target), Some(extra)) = (input.as_object_mut(), extra.as_object()) {
            for (field, value) in extra {
                target.insert(field.clone(), value.clone());
            }
        }
        invoke(
            &self.pg.runtime,
            registry(),
            self.tenant,
            request(actor, "development_projects.pr_merge", input),
        )
        .await
        .map(|outcome| (outcome.status, outcome.body["output"].clone()))
    }
}

/// The gateway's answer for `pulls_create`.
fn pull_created(number: u64, head: &str) -> Value {
    json!({
        "number": number,
        "html_url": format!("https://github.com/{REPO_SLUG}/pull/{number}"),
        "head": {"sha": head},
    })
}

// ── pr_open ──────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pr_open_calls_the_gateway_and_records_the_pull_request_step() {
    let _serial = SERIAL.lock().await;
    let fx = Fixture::new().await;
    fx.register_repository().await;

    let dev = fx.charter("open", "t0", REPO_SLUG, LANE).await;
    fx.record(
        fx.implementer,
        &dev,
        "branch",
        json!({"name": LANE, "base": "project/t0"}),
    )
    .await;

    let head = head_sha();
    fx.stub.reply(StatusCode::CREATED, pull_created(42, &head));

    let (status, output) = fx
        .open(
            fx.admin,
            &dev,
            json!({"paths": ["crates/actions/src/development.rs"]}),
        )
        .await
        .expect("pr_open opens the pull request");
    assert_eq!(status, 201, "{output}");
    assert_eq!(output["adopted"], json!(false));
    assert_eq!(output["repo"], json!(REPO_SLUG));
    assert_eq!(output["head"], json!(LANE));
    assert_eq!(output["base"], json!("project/t0"), "{output}");
    assert_eq!(output["pr_number"], json!(42));
    assert_eq!(
        output["pr_url"],
        json!(format!("https://github.com/{REPO_SLUG}/pull/42"))
    );
    assert_eq!(output["head_sha"], json!(head));
    assert_eq!(output["step"]["step"], json!("pull_request"));
    assert_eq!(output["step"]["evidence"]["number"], json!(42));
    assert_eq!(
        output["step"]["evidence"]["paths"],
        json!(["crates/actions/src/development.rs"])
    );

    let seen = fx.stub.seen();
    assert_eq!(seen.len(), 1, "one call reached the coding gateway");
    assert_eq!(
        seen[0].body,
        json!({
            "op": "pulls_create",
            "repo": REPO_SLUG,
            "title": "C5: work-package PR callers",
            "head": LANE,
            "base": "project/t0",
            "body": "Closes #4044",
            "draft": false,
        }),
        "the gateway body names the project's repo, lane and base"
    );
    assert!(
        seen[0].authorization.is_none(),
        "no bearer or GitHub credential leaves the conveyor"
    );

    // A repeat adopts the recorded step and opens nothing.
    let (status, output) = fx
        .open(fx.admin, &dev, json!({}))
        .await
        .expect("the repeat adopts the recorded pull request");
    assert_eq!(status, 200, "{output}");
    assert_eq!(output["adopted"], json!(true));
    assert_eq!(output["pr_number"], json!(42));
    assert_eq!(fx.stub.seen().len(), 1, "no second gateway call");

    // The step was recorded under record_step's rules: recording it again is refused.
    let again = refused(
        &fx.pg,
        fx.tenant,
        fx.implementer,
        "development_projects.record_step",
        json!({
            "development_project_id": dev,
            "step": "pull_request",
            "evidence": {"number": 42, "url": "https://example.invalid/pull/42", "head_sha": head},
        }),
    )
    .await;
    assert_eq!(again.status, 409, "{}", again.detail);
    assert_eq!(again.code, "step_already_recorded");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pr_open_refuses_a_missing_repository_and_a_mismatched_branch() {
    let _serial = SERIAL.lock().await;
    let fx = Fixture::new().await;

    // The repository is not registered in this tenant: refused before any gateway call.
    let dev = fx.charter("missing-repo", "t0", REPO_SLUG, LANE).await;
    fx.record(
        fx.implementer,
        &dev,
        "branch",
        json!({"name": LANE, "base": "project/t0"}),
    )
    .await;
    let missing = fx
        .open(fx.admin, &dev, json!({}))
        .await
        .expect_err("no repository");
    assert_eq!(missing.status, 422, "{}", missing.detail);
    assert_eq!(missing.code, "repository_missing");
    assert!(
        fx.stub.seen().is_empty(),
        "no gateway call without a repository"
    );

    // A project whose repo is not a GitHub repository at all is refused typed.
    let invalid = fx
        .charter("bad-repo", "t1", "not-a-repo", "wp/t0-bad-repo")
        .await;
    fx.record(
        fx.implementer,
        &invalid,
        "branch",
        json!({"name": "wp/t0-bad-repo", "base": "project/t1"}),
    )
    .await;
    let bad = fx
        .open(fx.admin, &invalid, json!({}))
        .await
        .expect_err("invalid repo");
    assert_eq!(bad.status, 422, "{}", bad.detail);
    assert_eq!(bad.code, "repository_url_invalid");

    fx.register_repository().await;

    // A head branch that is not the project's lane is refused: the project delivers on one lane.
    let mismatch = fx
        .open(fx.admin, &dev, json!({"head": "other/branch"}))
        .await
        .expect_err("a head outside the lane");
    assert_eq!(mismatch.status, 409, "{}", mismatch.detail);
    assert_eq!(mismatch.code, "branch_mismatch");

    // A wp/... lane never targets main.
    let wrong_base = fx
        .open(fx.admin, &dev, json!({"base": "main"}))
        .await
        .expect_err("a wp/... branch targets its project branch");
    assert_eq!(wrong_base.status, 422, "{}", wrong_base.detail);
    assert_eq!(wrong_base.code, "wrong_base");

    // The pull_request step cannot skip the branch step.
    let skipped = fx
        .charter("skip", "t2", REPO_SLUG, "wp/t2-1d8b9fcb-demo")
        .await;
    let out_of_order = fx
        .open(fx.admin, &skipped, json!({}))
        .await
        .expect_err("no branch step");
    assert_eq!(out_of_order.status, 409, "{}", out_of_order.detail);
    assert_eq!(out_of_order.code, "step_out_of_order");

    // The recorded branch step must name the head the pull request opens from.
    let other = fx
        .charter("other-branch", "t3", REPO_SLUG, "wp/t3-1d8b9fcb-demo")
        .await;
    fx.record(
        fx.implementer,
        &other,
        "branch",
        json!({"name": "issue/80-other", "base": "main"}),
    )
    .await;
    let branch_mismatch = fx
        .open(fx.admin, &other, json!({}))
        .await
        .expect_err("the recorded branch is not the lane");
    assert_eq!(branch_mismatch.status, 409, "{}", branch_mismatch.detail);
    assert_eq!(branch_mismatch.code, "branch_mismatch");
    assert!(
        fx.stub.seen().is_empty(),
        "a refused open makes no gateway call"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pr_open_propagates_a_gateway_refusal_and_records_nothing() {
    let _serial = SERIAL.lock().await;
    let fx = Fixture::new().await;
    fx.register_repository().await;
    let dev = fx.charter("refusal", "t0", REPO_SLUG, LANE).await;
    fx.record(
        fx.implementer,
        &dev,
        "branch",
        json!({"name": LANE, "base": "project/t0"}),
    )
    .await;

    // A gateway 5xx is a retryable upstream failure.
    fx.stub.reply(
        StatusCode::INTERNAL_SERVER_ERROR,
        json!({"code": "github_api_error"}),
    );
    let failed = fx
        .open(fx.admin, &dev, json!({}))
        .await
        .expect_err("gateway 5xx");
    assert_eq!(failed.status, 502, "{}", failed.detail);
    assert_eq!(failed.code, "action-upstream-failed");
    assert!(
        failed.detail.contains("github.pulls_create"),
        "{}",
        failed.detail
    );

    // A gateway 404 is a caller-visible external refusal.
    fx.stub
        .reply(StatusCode::NOT_FOUND, json!({"code": "github_not_found"}));
    let refused_open = fx
        .open(fx.admin, &dev, json!({}))
        .await
        .expect_err("gateway 404");
    assert_eq!(refused_open.status, 422, "{}", refused_open.detail);
    assert_eq!(refused_open.code, "action-external-refused");

    // A malformed gateway answer is refused, never recorded as a step.
    fx.stub.reply(StatusCode::OK, json!({"number": 0}));
    let malformed = fx
        .open(fx.admin, &dev, json!({}))
        .await
        .expect_err("malformed gateway answer");
    assert_eq!(malformed.status, 502, "{}", malformed.detail);
    assert_eq!(malformed.code, "github_gateway_response_invalid");

    // Nothing was recorded: the first successful call still opens (adopted false) and records.
    let head = head_sha();
    fx.stub.reply(StatusCode::CREATED, pull_created(43, &head));
    let (status, output) = fx
        .open(fx.admin, &dev, json!({}))
        .await
        .expect("the open succeeds");
    assert_eq!(status, 201, "{output}");
    assert_eq!(output["adopted"], json!(false));
    assert_eq!(output["pr_number"], json!(43));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pr_open_refuses_when_the_coding_gateway_is_unconfigured() {
    let _serial = SERIAL.lock().await;
    let fx = Fixture::new().await;
    fx.register_repository().await;
    let dev = fx.charter("unconfigured", "t0", REPO_SLUG, LANE).await;
    fx.record(
        fx.implementer,
        &dev,
        "branch",
        json!({"name": LANE, "base": "project/t0"}),
    )
    .await;

    support::unset_env(CODING_URL);
    let unconfigured = fx
        .open(fx.admin, &dev, json!({}))
        .await
        .expect_err("no coding destination");
    assert_eq!(unconfigured.status, 503, "{}", unconfigured.detail);
    assert_eq!(unconfigured.code, "action-service-unconfigured");
    // Restore the stub for any sibling test that runs after this one.
    support::set_env(CODING_URL, &fx.stub.base);
}

// ── pr_merge ─────────────────────────────────────────────────────────────────────────────

/// branch → pull_request → green CI on the recorded project.
async fn ready_to_merge(fx: &Fixture, tag: &str) -> (String, String) {
    let dev = fx.charter(tag, "t0", REPO_SLUG, LANE).await;
    let head = head_sha();
    fx.record(
        fx.implementer,
        &dev,
        "branch",
        json!({"name": LANE, "base": "project/t0"}),
    )
    .await;
    fx.record(
        fx.implementer,
        &dev,
        "pull_request",
        json!({
            "number": 77,
            "url": format!("https://github.com/{REPO_SLUG}/pull/77"),
            "head_sha": head,
        }),
    )
    .await;
    fx.record(
        fx.implementer,
        &dev,
        "ci",
        json!({"run_id": format!("run-{tag}"), "sha": head, "verdict": "green"}),
    )
    .await;
    (dev, head)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pr_merge_requires_the_ci_verdict_the_review_gate_and_the_merge_gate() {
    let _serial = SERIAL.lock().await;
    let fx = Fixture::new().await;
    fx.register_repository().await;
    let (dev, head) = ready_to_merge(&fx, "gates").await;

    // The review gate is not open yet.
    let pending = fx
        .merge(fx.admin, &dev, json!({}))
        .await
        .expect_err("no review gate");
    assert_eq!(pending.status, 409, "{}", pending.detail);
    assert_eq!(pending.code, "review_gate_pending");

    // The review gate opened by the implementer and approved by a distinct human reviewer.
    let review = fx
        .gate(fx.implementer, "development_projects.review_gate", &dev)
        .await;
    fx.decide(fx.reviewer, &review).await;

    // The merge gate is still pending: a green CI result is evidence, not an approval.
    let pending = fx
        .merge(fx.admin, &dev, json!({}))
        .await
        .expect_err("no merge gate");
    assert_eq!(pending.status, 409, "{}", pending.detail);
    assert_eq!(pending.code, "merge_gate_pending");

    // The merge gate opened by the implementer and approved by the admin.
    let merge_gate = fx
        .gate(fx.implementer, "development_projects.merge_gate", &dev)
        .await;
    fx.decide(fx.admin, &merge_gate).await;

    // A caller-named head that is not the recorded CI head is refused before the gateway.
    let stale = fx
        .merge(fx.admin, &dev, json!({"expected_head_sha": head_sha()}))
        .await
        .expect_err("a stale expected head");
    assert_eq!(stale.status, 409, "{}", stale.detail);
    assert_eq!(stale.code, "merge_head_mismatch");
    assert!(
        fx.stub.seen().is_empty(),
        "a refused merge makes no gateway call"
    );

    // The gateway merges with the exact CI head.
    let merge_sha = head_sha();
    fx.stub.reply(
        StatusCode::OK,
        json!({
            "merged": true,
            "sha": merge_sha,
            "message": "Pull Request successfully merged",
        }),
    );
    let (status, output) = fx
        .merge(
            fx.admin,
            &dev,
            json!({"expected_head_sha": head, "commit_title": "C5: merge"}),
        )
        .await
        .expect("the merge succeeds");
    assert_eq!(status, 200, "{output}");
    assert_eq!(output["merged"], json!(true));
    assert_eq!(output["merge_sha"], json!(merge_sha));
    assert_eq!(output["head_sha"], json!(head));
    assert_eq!(output["pr_number"], json!(77));
    assert_eq!(output["repo"], json!(REPO_SLUG));

    let seen = fx.stub.seen();
    assert_eq!(seen.len(), 1, "one call reached the coding gateway");
    assert_eq!(
        seen[0].body,
        json!({
            "op": "pulls_merge",
            "repo": REPO_SLUG,
            "pull_number": 77,
            "merge_method": "squash",
            "sha": head,
            "commit_title": "C5: merge",
        }),
        "the merge is bound to the recorded CI head"
    );
    assert!(
        seen[0].authorization.is_none(),
        "no credential leaves the conveyor"
    );

    // A caller naming another pull request number is refused.
    let wrong_pr = fx
        .merge(fx.admin, &dev, json!({"pr_number": 78}))
        .await
        .expect_err("a different pull request number");
    assert_eq!(wrong_pr.status, 409, "{}", wrong_pr.detail);
    assert_eq!(wrong_pr.code, "pr_mismatch");
}

/// A reworked change adds its commit's evidence and replaces nothing (conveyor#4713).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_attempt_adds_its_evidence_and_needs_its_own_approvals() {
    let _serial = SERIAL.lock().await;
    let fx = Fixture::new().await;
    fx.register_repository().await;
    let step = async |dev: &str, step: &str, evidence: Value| {
        invoke(
            &fx.pg.runtime,
            registry(),
            fx.tenant,
            request(
                fx.implementer,
                "development_projects.record_step",
                json!({"development_project_id": dev, "step": step, "evidence": evidence}),
            ),
        )
        .await
        .map(|outcome| outcome.body["output"]["evidence"].clone())
        .map_err(|error| error.code)
    };
    let pull = |head: &str| {
        json!({
            "number": 77,
            "url": format!("https://github.com/{REPO_SLUG}/pull/77"),
            "head_sha": head,
        })
    };
    let ci = |sha: &str| json!({"run_id": "run-again", "sha": sha, "verdict": "green"});
    let already: Result<Value, &str> = Err("step_already_recorded");
    let approve = async |dev: &str| {
        for (gate, person) in [
            ("development_projects.review_gate", fx.reviewer),
            ("development_projects.merge_gate", fx.admin),
        ] {
            let approval = fx.gate(fx.implementer, gate, dev).await;
            fx.decide(person, &approval).await;
        }
    };

    // The first commit is approved at both gates and not merged.
    let (dev, first) = ready_to_merge(&fx, "again").await;
    approve(&dev).await;

    // The same branch is answered with the recorded row; another branch or base is refused.
    let branch = json!({"name": LANE, "base": "project/t0"});
    assert_eq!(step(&dev, "branch", branch.clone()).await, Ok(branch));
    for other in [
        json!({"name": "wp/t0-1d8b9fcb-other", "base": "project/t0"}),
        json!({"name": LANE, "base": "project/t1"}),
    ] {
        assert_eq!(step(&dev, "branch", other).await, already);
    }

    // Nothing is said twice about one commit, and CI follows the pull request's head.
    let second = head_sha();
    assert_eq!(step(&dev, "pull_request", pull(&first)).await, already);
    assert_eq!(step(&dev, "ci", ci(&first)).await, already);
    assert_eq!(step(&dev, "ci", ci(&second)).await, already);
    fx.record(fx.implementer, &dev, "pull_request", pull(&second))
        .await;
    fx.record(fx.implementer, &dev, "ci", ci(&second)).await;

    // The approvals of the first commit do not merge the second.
    let early = fx
        .merge(fx.admin, &dev, json!({}))
        .await
        .expect_err("nobody has judged the second commit");
    assert_eq!(early.code, "review_gate_pending", "{}", early.detail);
    let merge = |sha: &str| json!({"merge_sha": sha});
    assert_eq!(
        step(&dev, "merge", merge(&second)).await,
        Err("merge_gate_pending")
    );
    assert!(fx.stub.seen().is_empty(), "no merge reached the gateway");

    approve(&dev).await;
    assert_eq!(
        step(&dev, "merge", merge(&first)).await,
        Err("merge_head_mismatch")
    );
    fx.record(fx.implementer, &dev, "merge", merge(&second))
        .await;
    assert_eq!(
        step(&dev, "pull_request", pull(&head_sha())).await,
        already,
        "it is merged"
    );

    // Both attempts are on record, and readers see the latest.
    let mut tx = store::begin_scoped(&fx.pg.owner, fx.tenant)
        .await
        .expect("scope the step read");
    let rows: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT split_part(step, '@', 1), COALESCE(evidence->>'head_sha', evidence->>'sha')
           FROM development_step
          WHERE development_project_id = $1
            AND split_part(step, '@', 1) IN ('branch', 'pull_request', 'ci')
          ORDER BY 1, created_at",
    )
    .bind(Uuid::parse_str(&dev).expect("a uuid"))
    .fetch_all(&mut *tx)
    .await
    .expect("the recorded steps");
    tx.commit().await.expect("commit");
    let row = |step: &str, sha: Option<&str>| (step.to_owned(), sha.map(str::to_owned));
    assert_eq!(
        rows,
        [
            row("branch", None),
            row("ci", Some(&first)),
            row("ci", Some(&second)),
            row("pull_request", Some(&first)),
            row("pull_request", Some(&second)),
        ]
    );
    let read = ok(
        &fx.pg,
        fx.tenant,
        fx.admin,
        "development_projects.get",
        json!({"development_project_id": dev}),
    )
    .await;
    let seen = read["steps"].as_array().expect("the steps");
    assert_eq!(seen.len(), 4, "one row per step: {seen:?}");
    assert_eq!(seen[1]["evidence"]["head_sha"], json!(second));
    assert_eq!(seen[2]["evidence"]["sha"], json!(second));
}

/// Open a gate beside the approved one, as a delivery run does, and reject it. Both decisions then
/// carry the same time, which says nothing about their order.
async fn reject_later(fx: &Fixture, person: Uuid, approved: &str) {
    let approved = Uuid::parse_str(approved).expect("a uuid");
    let later: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, requested_by, meta, created_at)
         SELECT tenant_id, project_id, gate, kind, requested_by, meta, created_at
           FROM approval WHERE id = $1
         RETURNING id",
    )
    .bind(approved)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("open a later gate");
    ok(
        &fx.pg,
        fx.tenant,
        person,
        "approvals.decide",
        json!({"approval_id": later, "decision": "reject", "note": "On second thought, no."}),
    )
    .await;
    sqlx::query(
        "UPDATE approval_decision
            SET created_at = (SELECT created_at FROM approval_decision WHERE approval_id = $1)
          WHERE approval_id = $2",
    )
    .bind(approved)
    .bind(later)
    .execute(&fx.pg.super_pool)
    .await
    .expect("two decisions at one moment");
}

/// @verify=AUTHOR.31
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_later_rejection_of_the_same_commit_outranks_an_earlier_approval() {
    let _serial = SERIAL.lock().await;
    let fx = Fixture::new().await;
    fx.register_repository().await;
    let (dev, head) = ready_to_merge(&fx, "latest").await;
    let review = ("development_projects.review_gate", fx.reviewer);
    let merge = ("development_projects.merge_gate", fx.admin);
    let approve = async |(action, person): (&str, Uuid)| {
        let approval = fx.gate(fx.implementer, action, &dev).await;
        fx.decide(person, &approval).await;
        approval
    };
    let mut approved = [approve(review).await, approve(merge).await];
    for (at, gate, code) in [
        (0, review, "review_gate_pending"),
        (1, merge, "merge_gate_pending"),
    ] {
        reject_later(&fx, gate.1, &approved[at]).await;
        let rejected = fx
            .merge(fx.admin, &dev, json!({}))
            .await
            .expect_err("the last word on this commit is a rejection");
        assert_eq!(rejected.code, code, "{}", rejected.detail);
        // Asking again opens a new gate; only a decision after the rejection counts.
        let again = approve(gate).await;
        assert_ne!(again, approved[at], "the old approval is not handed out");
        approved[at] = again;
    }

    // After a person's rejection the tenant's automatic policy does not decide.
    let mut tx = store::begin_scoped(&fx.pg.owner, fx.tenant)
        .await
        .expect("scope the policy write");
    store::approval_policy::set(
        &mut tx,
        fx.tenant,
        &store::approval_policy::ApprovalPolicy {
            action: "development_projects.merge_gate".to_owned(),
            approval: store::approval_policy::ApprovalRequirement::Required,
            self_approval: store::approval_policy::SelfApproval::Forbidden,
            approver_kind: conveyor_domain::development::ApproverKind::Auto,
            conditions: json!({"consecutive_green_runs": 1, "independent_reviewer": true}),
            expires_at: Some(chrono::Utc::now() + chrono::Duration::hours(1)),
            required_decisions: 1,
        },
        Some(fx.admin),
    )
    .await
    .expect("record the policy");
    tx.commit().await.expect("commit");
    reject_later(&fx, fx.admin, &approved[1]).await;
    let asked = ok(
        &fx.pg,
        fx.tenant,
        fx.implementer,
        "development_projects.merge_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    assert_eq!(asked["status"], json!("pending"), "{asked}");
    assert_eq!(asked["auto_merge"], json!(false), "{asked}");
    let merge_step = refused(
        &fx.pg,
        fx.tenant,
        fx.implementer,
        "development_projects.record_step",
        json!({"development_project_id": dev, "step": "merge", "evidence": {"merge_sha": head}}),
    )
    .await;
    assert_eq!(merge_step.code, "merge_gate_pending");
    assert!(fx.stub.seen().is_empty(), "no merge reached the gateway");

    fx.decide(fx.admin, asked["approval_id"].as_str().expect("an id"))
        .await;
    fx.stub.reply(
        StatusCode::OK,
        json!({"merged": true, "sha": head_sha(), "message": "merged"}),
    );
    let (status, output) = fx
        .merge(fx.admin, &dev, json!({}))
        .await
        .expect("the latest decision is an approval");
    assert_eq!(status, 200, "{output}");
    assert_eq!(output["head_sha"], json!(head));
}

/// A file of this repository, by its path from the root.
fn repository_file(path: &str) -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(path)).unwrap_or_else(|error| panic!("read {path}: {error}"))
}

/// The previous release runs beside the new one during a rollout, and alone after a rollback. Its
/// own statements are used here: it reads a step by its plain name, in any order.
///
/// @verify=AUTHOR.32
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_previous_release_cannot_pair_two_attempts() {
    const MIGRATION: &str = "migrations/0346_development_step_per_commit.sql";
    const UNDO: &str = "scripts/undo-0346-development-step.sql";
    let _serial = SERIAL.lock().await;
    let fx = Fixture::new().await;
    fx.register_repository().await;
    let (dev, first) = ready_to_merge(&fx, "two-versions").await;
    let id = Uuid::parse_str(&dev).expect("a uuid");
    let old_reads = async |step: &str, key: &str| -> Vec<String> {
        sqlx::query_scalar(
            "SELECT evidence->>$3 FROM development_step
              WHERE development_project_id = $1 AND step = $2",
        )
        .bind(id)
        .bind(step)
        .bind(key)
        .fetch_all(&fx.pg.super_pool)
        .await
        .expect("read as the previous release does")
    };
    let old_writes = async |step: &str, evidence: Value| {
        sqlx::query(
            "INSERT INTO development_step (tenant_id, development_project_id, step, evidence)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(fx.tenant.as_uuid())
        .bind(id)
        .bind(step)
        .bind(evidence)
        .execute(&fx.pg.super_pool)
        .await
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    let approve = async || {
        for (gate, person) in [
            ("development_projects.review_gate", fx.reviewer),
            ("development_projects.merge_gate", fx.admin),
        ] {
            let approval = fx.gate(fx.implementer, gate, &dev).await;
            fx.decide(person, &approval).await;
        }
    };

    // The second attempt is recorded and approved.
    let second = head_sha();
    let pull = json!({
        "number": 77,
        "url": format!("https://github.com/{REPO_SLUG}/pull/77"),
        "head_sha": second,
    });
    fx.record(fx.implementer, &dev, "pull_request", pull).await;
    let ci = json!({"run_id": "run-second", "sha": second, "verdict": "green"});
    fx.record(fx.implementer, &dev, "ci", ci).await;
    approve().await;

    // The previous release still sees the first attempt only, so GitHub refuses its merge of a
    // head that moved, and it cannot record a merge of its own.
    assert_eq!(
        old_reads("pull_request", "head_sha").await,
        [first.as_str()]
    );
    assert_eq!(old_reads("ci", "sha").await, [first.as_str()]);
    let refused = old_writes("merge", json!({"merge_sha": first}))
        .await
        .expect_err("the approval is not about the first commit");
    assert!(refused.contains("second attempt"), "{refused}");

    // After the merge it finds no merge, so it can neither deploy nor close with the wrong checks.
    fx.record(fx.implementer, &dev, "merge", json!({"merge_sha": second}))
        .await;
    assert!(old_reads("merge", "merge_sha").await.is_empty());
    let read = ok(
        &fx.pg,
        fx.tenant,
        fx.admin,
        "development_projects.get",
        json!({"development_project_id": dev}),
    )
    .await;
    let steps: Vec<&str> = read["steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(|step| step["step"].as_str().expect("a name"))
        .collect();
    assert_eq!(steps, ["branch", "pull_request", "ci", "merge"]);
    let listed = ok(
        &fx.pg,
        fx.tenant,
        fx.admin,
        "development_projects.list",
        json!({"repo": REPO_SLUG}),
    )
    .await;
    let latest: Vec<&Value> = listed
        .as_array()
        .expect("a list")
        .iter()
        .filter(|unit| unit["id"] == json!(dev))
        .map(|unit| &unit["latest_step"])
        .collect();
    assert_eq!(latest, [&json!("merge")], "the list names the step only");

    // The undo says loudly that a second attempt exists, and changes nothing.
    let undo = repository_file(UNDO);
    let mut tx = fx.pg.super_pool.begin().await.expect("begin");
    let refused = sqlx::raw_sql(sqlx::AssertSqlSafe(undo.clone()))
        .execute(&mut *tx)
        .await
        .expect_err("a second attempt exists")
        .to_string();
    tx.rollback().await.expect("rollback");
    assert!(refused.contains("second attempt"), "{refused}");

    // Without one it restores the previous schema, and the migration can be applied again.
    let clean = Fixture::new().await;
    let migration = repository_file(MIGRATION);
    let mut tx = clean.pg.super_pool.begin().await.expect("begin");
    sqlx::raw_sql(sqlx::AssertSqlSafe(undo))
        .execute(&mut *tx)
        .await
        .expect("nothing stands in the way");
    let applied: i64 =
        sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE version = 346")
            .fetch_one(&mut *tx)
            .await
            .expect("read the ledger");
    assert_eq!(applied, 0);
    sqlx::raw_sql(sqlx::AssertSqlSafe(migration))
        .execute(&mut *tx)
        .await
        .expect("apply it again");
    tx.rollback().await.expect("rollback");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pr_merge_refuses_a_red_ci_and_a_skipped_ci_step() {
    let _serial = SERIAL.lock().await;
    let fx = Fixture::new().await;
    fx.register_repository().await;

    // branch → pull_request, no CI step yet.
    let dev = fx.charter("noci", "t0", REPO_SLUG, LANE).await;
    let head = head_sha();
    fx.record(
        fx.implementer,
        &dev,
        "branch",
        json!({"name": LANE, "base": "project/t0"}),
    )
    .await;
    fx.record(
        fx.implementer,
        &dev,
        "pull_request",
        json!({
            "number": 77,
            "url": format!("https://github.com/{REPO_SLUG}/pull/77"),
            "head_sha": head,
        }),
    )
    .await;
    let skipped = fx
        .merge(fx.admin, &dev, json!({}))
        .await
        .expect_err("no CI step");
    assert_eq!(skipped.status, 409, "{}", skipped.detail);
    assert_eq!(skipped.code, "step_out_of_order");

    // A red CI verdict refuses the merge.
    fx.record(
        fx.implementer,
        &dev,
        "ci",
        json!({"run_id": "run-red", "sha": head, "verdict": "red"}),
    )
    .await;
    let red = fx
        .merge(fx.admin, &dev, json!({}))
        .await
        .expect_err("red CI");
    assert_eq!(red.status, 409, "{}", red.detail);
    assert_eq!(red.code, "ci_red");
    assert!(
        fx.stub.seen().is_empty(),
        "a red CI never reaches the gateway"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pr_merge_propagates_a_gateway_refusal_and_a_refused_merge() {
    let _serial = SERIAL.lock().await;
    let fx = Fixture::new().await;
    fx.register_repository().await;
    let (dev, head) = ready_to_merge(&fx, "merge-refusal").await;
    let review = fx
        .gate(fx.implementer, "development_projects.review_gate", &dev)
        .await;
    fx.decide(fx.reviewer, &review).await;
    let merge_gate = fx
        .gate(fx.implementer, "development_projects.merge_gate", &dev)
        .await;
    fx.decide(fx.admin, &merge_gate).await;

    // GitHub answered 200 but did not merge: a typed refusal, not a silent success.
    fx.stub.reply(
        StatusCode::OK,
        json!({"merged": false, "message": "Head branch was modified"}),
    );
    let refused_merge = fx
        .merge(fx.admin, &dev, json!({}))
        .await
        .expect_err("not merged");
    assert_eq!(refused_merge.status, 409, "{}", refused_merge.detail);
    assert_eq!(refused_merge.code, "merge_refused");
    assert!(
        refused_merge.detail.contains("Head branch was modified"),
        "{}",
        refused_merge.detail
    );

    // A gateway 403 (allowlist / permission) is the engine's entitlement refusal.
    fx.stub.reply(
        StatusCode::FORBIDDEN,
        json!({"code": "github_permission_denied", "detail": "not on CODING_OUTPUT_REPOS"}),
    );
    let denied = fx
        .merge(fx.admin, &dev, json!({}))
        .await
        .expect_err("gateway 403");
    assert_eq!(denied.status, 403, "{}", denied.detail);
    assert_eq!(denied.code, "action-upstream-unauthenticated");
    assert!(
        !denied.detail.contains("CODING_OUTPUT_REPOS"),
        "the upstream refusal body is not echoed: {}",
        denied.detail
    );

    // A gateway 5xx keeps its retryable status.
    fx.stub.reply(
        StatusCode::INTERNAL_SERVER_ERROR,
        json!({"code": "github_api_error"}),
    );
    let failed = fx
        .merge(fx.admin, &dev, json!({}))
        .await
        .expect_err("gateway 5xx");
    assert_eq!(failed.status, 502, "{}", failed.detail);
    assert_eq!(failed.code, "action-upstream-failed");

    // A malformed answer (no 40-hex merge commit) is refused.
    fx.stub
        .reply(StatusCode::OK, json!({"merged": true, "sha": "not-a-sha"}));
    let malformed = fx
        .merge(fx.admin, &dev, json!({}))
        .await
        .expect_err("malformed answer");
    assert_eq!(malformed.status, 502, "{}", malformed.detail);
    assert_eq!(malformed.code, "github_gateway_response_invalid");

    // The recorded CI head is unchanged by any refusal; a good answer still succeeds.
    let merge_sha = head_sha();
    fx.stub.reply(
        StatusCode::OK,
        json!({"merged": true, "sha": merge_sha, "message": "merged"}),
    );
    let (status, output) = fx
        .merge(fx.admin, &dev, json!({"expected_head_sha": head}))
        .await
        .expect("merged");
    assert_eq!(status, 200, "{output}");
    assert_eq!(output["merge_sha"], json!(merge_sha));
}
