//! #4607 — a merge that touches a protected path needs an independent approval of that exact head
//! (`409 dev_gate_protected`).
//!
//! These tests drive the generic doors a merge can leave through; `development_pr_actions`,
//! `delivery_executor`, `work_package_pr`, `content_delivery` and `tool_authoring` each prove
//! their own. Every test runs on a real Postgres and one local stub that is both GitHub's REST API
//! and the coding gateway, so "nothing was merged" is read from the wire.

use crate::support;

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// The base URLs are process-global: one test at a time.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const ALICE: &str = "dev:alice";
const GATE: &str = "dev.protected_paths";
const SITE: &str = "acme/site";
const HEAD: &str = "1111111111111111111111111111111111111111";
const NEXT_HEAD: &str = "2222222222222222222222222222222222222222";
const MERGE_SHA: &str = "3333333333333333333333333333333333333333";
const LANE: &str = "issue/7-lane";

/// What the stub answers, and what reached it.
pub(crate) struct GithubState {
    pub(crate) head: String,
    pub(crate) head_ref: String,
    pub(crate) base_ref: String,
    pub(crate) files: Vec<Value>,
    /// `changed_files` where it differs from the listed files.
    pub(crate) changed_files: Option<usize>,
    /// The status of the pull request read and of the file list read.
    pub(crate) pull_status: u16,
    pub(crate) files_status: u16,
    /// The head the pull request gets while its files are being read.
    pub(crate) moves_to: Option<String>,
    /// Repositories that were renamed: the old name and the new one, both of one repository.
    pub(crate) renamed: Vec<(String, String)>,
    /// The status of reading a repository, where that is not 200.
    pub(crate) repository_status: Vec<(String, u16)>,
    /// The branches GitHub itself protects, and the status of reading a branch.
    pub(crate) protected_branches: Vec<String>,
    pub(crate) branch_status: u16,
    /// The author and the message of each commit of the pull request.
    pub(crate) commits: Vec<(String, String)>,
    /// The public e-mail address of the account that opened it; empty when it shows none.
    pub(crate) opener: String,
    /// The status of the commit list read.
    pub(crate) commits_status: u16,
    /// How many GitHub reads were made.
    pub(crate) reads: usize,
    /// Every write that left the server: its method and path, and its body.
    pub(crate) writes: Vec<(String, Value)>,
}

/// GitHub's REST API and the coding gateway in one local server.
pub(crate) struct GithubStub {
    pub(crate) base: String,
    state: Arc<Mutex<GithubState>>,
}

pub(crate) fn file(name: &str) -> Value {
    json!({"filename": name, "status": "modified"})
}

async fn answer(
    State(state): State<Arc<Mutex<GithubState>>>,
    method: Method,
    uri: Uri,
    body: axum::body::Bytes,
) -> Response {
    let mut state = state.lock().expect("stub state");
    let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    if method != Method::GET {
        state
            .writes
            .push((format!("{method} {}", uri.path()), body));
        let merged = json!({"sha": MERGE_SHA, "merged": true, "message": "merged"});
        return axum::Json(merged).into_response();
    }
    state.reads += 1;
    let segments: Vec<&str> = uri
        .path()
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    let (status, body) = match segments.as_slice() {
        ["repos", owner, name] => {
            let named = format!("{owner}/{name}").to_ascii_lowercase();
            let status = state
                .repository_status
                .iter()
                .find(|(of, _)| *of == named)
                .map_or(200, |(_, status)| *status);
            let current = state
                .renamed
                .iter()
                .find(|(old, _)| *old == named)
                .map_or(named, |(_, new)| new.clone());
            // Two names have one id only when both are names of one repository.
            let id = current
                .bytes()
                .fold(7_u64, |id, byte| (id * 31 + u64::from(byte)) % 1_000_003);
            (status, json!({"id": id, "full_name": current}))
        }
        ["repos", _, _, "branches", branch @ ..] => {
            let branch = branch.join("/");
            let protected = state.protected_branches.contains(&branch);
            (
                state.branch_status,
                json!({"name": branch, "protected": protected}),
            )
        }
        ["repos", _, _, "pulls", number] => (
            state.pull_status,
            json!({
                "number": number.parse::<u64>().expect("a pull request number"),
                "state": "open",
                "head": {"sha": state.head, "ref": state.head_ref},
                "base": {"sha": MERGE_SHA, "ref": state.base_ref},
                "changed_files": state.changed_files.unwrap_or(state.files.len()),
                "commits": state.commits.len(),
                "user": {"login": "Opener[bot]"},
            }),
        ),
        ["repos", _, _, "pulls", _, "commits"] => {
            // GitHub lists 250 commits in all, a hundred to a page.
            let page = uri.query().unwrap_or_default();
            let page = page.rsplit("page=").next().unwrap_or("1");
            let skip = 100 * (page.parse::<usize>().expect("a page") - 1);
            let rows: Vec<Value> = state
                .commits
                .iter()
                .take(250)
                .skip(skip)
                .take(100)
                .map(|(email, message)| {
                    json!({"commit": {
                        "author": {"email": email},
                        "committer": {"email": "noreply@github.com"},
                        "message": message,
                    }})
                })
                .collect();
            (state.commits_status, Value::Array(rows))
        }
        ["users", "opener%5Bbot%5D"] => (
            200,
            json!({"login": "Opener[bot]", "email": Some(&state.opener).filter(|email| !email.is_empty())}),
        ),
        ["repos", _, _, "pulls", _, "files"] => {
            let query = uri.query().unwrap_or_default();
            let of = |key: &str| {
                query
                    .split('&')
                    .filter_map(|pair| pair.split_once('='))
                    .find(|(name, _)| *name == key)
                    .and_then(|(_, value)| value.parse::<usize>().ok())
            };
            let (size, page) = (of("per_page").unwrap_or(30), of("page").unwrap_or(1));
            let rows: Vec<Value> = state
                .files
                .iter()
                .skip(size * (page - 1))
                .take(size)
                .cloned()
                .collect();
            if let Some(head) = state.moves_to.take() {
                state.head = head;
            }
            (state.files_status, Value::Array(rows))
        }
        _ => (404, json!({"message": "Not Found"})),
    };
    let status = StatusCode::from_u16(status).expect("a stub status");
    (status, axum::Json(body)).into_response()
}

impl GithubStub {
    /// A pull request at `head` on branch `head_ref` that changes `files`.
    pub(crate) async fn start(head: &str, head_ref: &str, files: Vec<Value>) -> GithubStub {
        let state = Arc::new(Mutex::new(GithubState {
            head: head.to_owned(),
            head_ref: head_ref.to_owned(),
            base_ref: "main".to_owned(),
            files,
            changed_files: None,
            pull_status: 200,
            files_status: 200,
            moves_to: None,
            renamed: Vec::new(),
            repository_status: Vec::new(),
            protected_branches: Vec::new(),
            branch_status: 200,
            commits: vec![("lane@dev.invalid".to_owned(), "a change".to_owned())],
            opener: String::new(),
            commits_status: 200,
            reads: 0,
            writes: Vec::new(),
        }));
        let app = axum::Router::new()
            .fallback(answer)
            .with_state(Arc::clone(&state));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the GitHub stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        GithubStub {
            base: format!("http://{addr}"),
            state,
        }
    }

    pub(crate) fn set(&self, change: impl FnOnce(&mut GithubState)) {
        change(&mut self.state.lock().expect("stub state"));
    }

    pub(crate) fn reads(&self) -> usize {
        self.state.lock().expect("stub state").reads
    }

    /// The writes that reached the stub since the last call.
    pub(crate) fn take_writes(&self) -> Vec<(String, Value)> {
        std::mem::take(&mut self.state.lock().expect("stub state").writes)
    }
}

/// Register `slug` with a sealed credential and `protected` paths.
pub(crate) async fn protect(pg: &support::Pg, tenant: TenantId, slug: &str, protected: Value) {
    let mut tx = store::begin_scoped(&pg.owner, tenant).await.expect("scope");
    let secret = store::secret::create_secret_tx(
        &mut tx,
        tenant,
        &format!("github.protected.{slug}"),
        b"test-delivery-token",
        "tenant",
    )
    .await
    .expect("the sealed GitHub credential");
    let repository = store::repository::create_repository_tx(
        &mut tx,
        tenant,
        &store::repository::NewRepository {
            provider: "github".to_owned(),
            url: format!("https://github.com/{slug}"),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: Some(secret.id),
        },
    )
    .await
    .expect("the repository row");
    store::development::set_gate_set_tx(
        &mut tx,
        tenant,
        repository.id,
        &protected,
        &json!([]),
        false,
        None,
    )
    .await
    .expect("the repository gate set");
    tx.commit().await.expect("commit");
}

/// Replace the protected paths of every gate set of the tenant.
pub(crate) async fn set_protected(pg: &support::Pg, tenant: TenantId, protected: Value) {
    let changed = sqlx::query("UPDATE dev_gate_set SET protected_paths = $2 WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .bind(protected)
        .execute(&pg.super_pool)
        .await
        .expect("set the protected paths");
    assert_eq!(changed.rows_affected(), 1, "one gate set");
}

/// Replace the stored address of the tenant's one repository.
async fn set_address(pg: &support::Pg, tenant: TenantId, address: &str) {
    let changed = sqlx::query("UPDATE repository SET url = $2 WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .bind(address)
        .execute(&pg.super_pool)
        .await
        .expect("set the repository's address");
    assert_eq!(changed.rows_affected(), 1, "one repository");
}

/// Register the account of `support::REVIEWER` as `kind`.
pub(crate) async fn register_reviewer(pg: &support::Pg, kind: &str) {
    let changed = sqlx::query("UPDATE app_user SET kind = $2 WHERE id = $1")
        .bind(support::reviewer_id(pg).await)
        .bind(kind)
        .execute(&pg.super_pool)
        .await
        .expect("register the account's kind");
    assert_eq!(changed.rows_affected(), 1, "one account");
}

fn target(head: &str) -> String {
    format!("{SITE}#7@{head}:main")
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
    stub: GithubStub,
}

impl Fixture {
    /// Pull request 7 of `acme/site`, which protects `migrations/**` and `docs/plans/**`.
    async fn new(files: Vec<Value>) -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = GithubStub::start(HEAD, LANE, files).await;
        support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);
        support::set_env("CONVEYOR_GITHUB_API_BASE", &stub.base);
        protect(
            &pg,
            seeded.tenant,
            SITE,
            json!(["migrations/**", "docs/plans/**"]),
        )
        .await;
        let running =
            support::Running::start_with_config(support::config_with_github(&pg, &stub.base)).await;
        Fixture {
            pg,
            seeded,
            running,
            stub,
        }
    }

    async fn call(&self, token: &str, action: &str, input: Value) -> (u16, Value) {
        let (status, body) = self
            .running
            .invoke(action, token, input, None, None, None)
            .await;
        (status, body.get("output").cloned().unwrap_or(body))
    }

    /// `github.pulls_merge` of pull request 7, pinned to `head` when one is named.
    async fn merge_as(&self, token: &str, head: Option<&str>) -> (u16, Value) {
        let mut input = json!({"op": "pulls_merge", "repo": SITE, "pull_number": 7});
        if let Some(head) = head {
            input["sha"] = json!(head);
        }
        self.call(token, "github.pulls_merge", input).await
    }

    /// Expect the refusal, naming each of `paths`, with nothing written to GitHub.
    fn expect_protected(&self, answer: &(u16, Value), paths: &[&str]) {
        let (status, body) = answer;
        assert_eq!(*status, 409, "{body}");
        assert_eq!(body["type"], json!("dev_gate_protected"), "{body}");
        let detail = body["detail"].as_str().expect("the refusal's detail");
        for path in paths {
            assert!(detail.contains(path), "{path} is named: {detail}");
        }
        assert_eq!(self.stub.take_writes(), vec![], "nothing left the server");
    }

    async fn request_approval(&self, target: &str) -> String {
        let (status, gate) = self
            .call(
                ALICE,
                "approvals.request",
                json!({
                    "gate": GATE,
                    "kind": "gate",
                    "description": "A protected path changes",
                    "target": target,
                }),
            )
            .await;
        assert_eq!(status, 200, "approvals.request: {gate}");
        gate["id"].as_str().expect("the gate id").to_owned()
    }

    async fn decide(&self, token: &str, approval_id: &str) -> (u16, Value) {
        self.call(
            token,
            "approvals.decide",
            json!({"approval_id": approval_id, "decision": "approve"}),
        )
        .await
    }

    /// Alice asks and `token` approves.
    async fn approve_as(&self, token: &str, target: &str) {
        let id = self.request_approval(target).await;
        let (status, decided) = self.decide(token, &id).await;
        assert_eq!(status, 200, "approvals.decide: {decided}");
    }

    /// An approved gate whose one decision was written by `approver` as `kind`.
    async fn approved_by(&self, approver: Uuid, kind: &str, target: &str) {
        let id = self.request_approval(target).await;
        let id = Uuid::parse_str(&id).expect("an approval id");
        sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
            .bind(id)
            .execute(&self.pg.super_pool)
            .await
            .expect("mark the gate approved");
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, decided_by_kind)
             VALUES ($1, $2, $3, 'approve', $4)",
        )
        .bind(self.seeded.tenant_id)
        .bind(id)
        .bind(approver)
        .bind(kind)
        .execute(&self.pg.super_pool)
        .await
        .expect("write the decision");
    }

    /// A second possible approver.
    async fn carol(&self) -> &'static str {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO app_user (oidc_subject, email, display_name)
             VALUES ('dev:carol', 'carol@dev.invalid', 'Carol') RETURNING id",
        )
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert carol");
        sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
            .bind(self.seeded.tenant_id)
            .bind(id)
            .execute(&self.pg.super_pool)
            .await
            .expect("carol's membership");
        "dev:carol"
    }

    /// The imported external action `widgets.list`, with its credential sealed.
    async fn import_widgets(&self) {
        support::set_env("CONVEYOR_EXTERNAL_WIDGETS_URL", &self.stub.base);
        conveyor_actions::ingest::ingest_production(
            &self.pg.owner,
            self.seeded.tenant,
            "widgets",
            include_bytes!("fixtures/external/widgets_v1.json"),
            false,
        )
        .await
        .expect("ingest widgets");
        let (status, sealed) = self
            .call(
                ALICE,
                "secrets.create",
                json!({"name": "widgets-token", "value": "s3cret"}),
            )
            .await;
        assert!(
            (200..300).contains(&status),
            "seal the credential: {sealed}"
        );
    }

    /// Make `widgets.list` send `method path`, with `path_members` in the address and
    /// `body_members` in the body.
    async fn point_widgets(
        &self,
        method: &str,
        path: &str,
        path_members: &[&str],
        body_members: &[&str],
    ) {
        let spec = json!({
            "method": method,
            "path": path,
            "input": {"type": "object"},
            "output": {"type": "object"},
            "schema_hash": "merge",
            "runtime": {"auth": "widgets-token"},
            "bindings": {"path": path_members, "query": [], "body": body_members}
        });
        sqlx::query(
            "UPDATE action_registry SET spec = $2 WHERE tenant_id = $1 AND name = 'widgets.list'",
        )
        .bind(self.seeded.tenant_id)
        .bind(spec)
        .execute(&self.pg.super_pool)
        .await
        .expect("point the approved row at the route");
    }

    /// A development project on the pull request's lane, implemented by `implementer`.
    async fn deliver_as(&self, implementer: Uuid) {
        let mut tx = store::begin_scoped(&self.pg.owner, self.seeded.tenant)
            .await
            .expect("scope");
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'PROT', 'Protected') RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the project");
        store::development::insert_tx(
            &mut tx,
            self.seeded.tenant,
            &store::development::NewDevelopmentProject {
                project_id,
                repo: SITE.to_owned(),
                lane: LANE.to_owned(),
                issue_ref: None,
                implementer_id: implementer,
                gate_set: json!(["review", "merge", "deploy"]),
                instrument_ref: None,
                acceptance_command: "true".to_owned(),
                created_by: Some(self.seeded.user_id),
            },
        )
        .await
        .expect("the development project");
        tx.commit().await.expect("commit");
    }
}

/// @verify=PROTMERGE.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gateway_merge_needs_an_approval_of_the_exact_head() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("README.md"), file("migrations/9.sql")]).await;

    let refused = f.merge_as(ALICE, Some(HEAD)).await;
    f.expect_protected(&refused, &["migrations/9.sql", &target(HEAD)]);
    let detail = refused.1["detail"].as_str().expect("detail");
    assert!(!detail.contains("README.md"), "only the matches: {detail}");

    // A pending approval, and an approval of another pull request, admit nothing.
    let pending = f.request_approval(&target(HEAD)).await;
    f.approve_as(support::REVIEWER, &format!("{SITE}#8@{HEAD}:main"))
        .await;
    f.expect_protected(&f.merge_as(ALICE, Some(HEAD)).await, &["migrations/9.sql"]);

    let (status, decided) = f.decide(support::REVIEWER, &pending).await;
    assert_eq!(status, 200, "{decided}");
    let (status, merged) = f.merge_as(ALICE, Some(HEAD)).await;
    assert_eq!(status, 200, "the approved merge: {merged}");
    assert_eq!(merged["merged"], json!(true), "{merged}");

    // A merge that names no head is pinned to the approved one.
    let (status, merged) = f.merge_as(ALICE, None).await;
    assert_eq!(status, 200, "the unpinned merge: {merged}");
    let writes = f.stub.take_writes();
    assert_eq!(writes.len(), 2, "{writes:?}");
    for (route, body) in writes {
        assert_eq!(route, "POST /api/github");
        assert_eq!(body["op"], json!("pulls_merge"));
        assert_eq!(body["sha"], json!(HEAD), "the merge is pinned");
    }
}

/// @verify=PROTMERGE.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn imported_and_raw_gateway_merges_need_the_approval() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("migrations/9.sql")]).await;

    // The coding gateway's raw door, which only the engine itself may open.
    let raw = || InvokeRequest {
        action: "coding_github.call".to_owned(),
        input: json!({"op": "pulls_merge", "repo": SITE, "pull_number": 7, "sha": HEAD}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: f.seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        credential_alias: None,
        request_id: Some("rid-protected".to_owned()),
        trace_id: Some("trace-protected".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    };
    let refused = invoke(&f.pg.runtime, registry(), f.seeded.tenant, raw())
        .await
        .expect_err("the raw gateway merge is refused");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "dev_gate_protected", "{}", refused.detail);
    assert_eq!(f.stub.take_writes(), vec![], "nothing left the server");

    // An imported action that is GitHub's own merge route.
    f.import_widgets().await;
    f.point_widgets(
        "PUT",
        "/repos/{owner}/{repo}/pulls/{number}/merge",
        &["owner", "repo", "number"],
        &["sha"],
    )
    .await;
    let input = json!({"owner": "Acme", "repo": "site", "number": 7});
    let refused = f.call(ALICE, "widgets.list", input.clone()).await;
    f.expect_protected(&refused, &["migrations/9.sql"]);

    // Both go through behind the approval, pinned to the approved head.
    f.approve_as(support::REVIEWER, &target(HEAD)).await;
    invoke(&f.pg.runtime, registry(), f.seeded.tenant, raw())
        .await
        .unwrap_or_else(|error| panic!("the raw merge: {} {}", error.code, error.detail));
    let (status, merged) = f.call(ALICE, "widgets.list", input).await;
    assert_eq!(status, 200, "the imported merge: {merged}");
    let writes = f.stub.take_writes();
    assert_eq!(writes.len(), 2, "{writes:?}");
    assert_eq!(writes[0].0, "POST /api/github");
    assert_eq!(writes[0].1["sha"], json!(HEAD));
    assert_eq!(writes[1].0, "PUT /repos/Acme/site/pulls/7/merge");
    assert_eq!(writes[1].1, json!({"sha": HEAD}));
}

/// @verify=PROTMERGE.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_head_voids_the_approval() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("migrations/9.sql")]).await;
    f.approve_as(support::REVIEWER, &target(HEAD)).await;

    f.stub.set(|state| state.head = NEXT_HEAD.to_owned());
    // Naming the approved head does not merge it: the pull request is elsewhere.
    let (status, moved) = f.merge_as(ALICE, Some(HEAD)).await;
    assert_eq!(status, 409, "{moved}");
    assert_eq!(moved["type"], json!("dev_gate_head_moved"), "{moved}");
    assert_eq!(f.stub.take_writes(), vec![]);
    // The new head has no approval of its own.
    for head in [Some(NEXT_HEAD), None] {
        f.expect_protected(&f.merge_as(ALICE, head).await, &[&target(NEXT_HEAD)]);
    }

    // The same head against another base is another merge.
    f.stub.set(|state| {
        state.head = HEAD.to_owned();
        state.base_ref = "release".to_owned();
    });
    f.expect_protected(&f.merge_as(ALICE, Some(HEAD)).await, &["migrations/9.sql"]);

    f.stub.set(|state| {
        state.head = NEXT_HEAD.to_owned();
        state.base_ref = "main".to_owned();
    });
    f.approve_as(support::REVIEWER, &target(NEXT_HEAD)).await;
    let (status, merged) = f.merge_as(ALICE, Some(NEXT_HEAD)).await;
    assert_eq!(status, 200, "the re-approved head merges: {merged}");
    assert_eq!(f.stub.take_writes()[0].1["sha"], json!(NEXT_HEAD));
}

/// @verify=PROTMERGE.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn own_and_rule_approvals_do_not_count() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("migrations/9.sql")]).await;
    let reviewer = support::reviewer_id(&f.pg).await;
    let named = ["migrations/9.sql"];

    // The requester cannot decide the gate, and a decision recorded for them does not count.
    let own = f.request_approval(&target(HEAD)).await;
    let (status, refused) = f.decide(ALICE, &own).await;
    assert_ne!(
        status, 200,
        "the requester decided their own gate: {refused}"
    );
    f.approved_by(f.seeded.user_id, "human", &target(HEAD))
        .await;
    f.expect_protected(&f.merge_as(ALICE, Some(HEAD)).await, &named);

    // Neither does a rule's decision.
    f.approved_by(reviewer, "rule", &target(HEAD)).await;
    f.expect_protected(&f.merge_as(ALICE, Some(HEAD)).await, &named);

    // Whoever approved may not be the one who merges.
    f.approve_as(support::REVIEWER, &target(HEAD)).await;
    f.expect_protected(&f.merge_as(support::REVIEWER, Some(HEAD)).await, &named);

    // The implementer of the lane's development project approves nothing.
    f.deliver_as(reviewer).await;
    f.expect_protected(&f.merge_as(ALICE, Some(HEAD)).await, &named);

    let carol = f.carol().await;
    f.approve_as(carol, &target(HEAD)).await;
    let (status, merged) = f.merge_as(ALICE, Some(HEAD)).await;
    assert_eq!(status, 200, "an independent approval counts: {merged}");
    assert_eq!(f.stub.take_writes().len(), 1);
}

/// @verify=PROTMERGE.21 — the account behind the approval is registered as a person (#4616).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approval_by_an_agent_account_does_not_count() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("migrations/9.sql")]).await;
    // The decision is stored as a person's; the account became an agent afterwards.
    f.approve_as(support::REVIEWER, &target(HEAD)).await;
    register_reviewer(&f.pg, "agent").await;
    f.expect_protected(&f.merge_as(ALICE, Some(HEAD)).await, &["migrations/9.sql"]);

    register_reviewer(&f.pg, "human").await;
    let (status, merged) = f.merge_as(ALICE, Some(HEAD)).await;
    assert_eq!(status, 200, "a person's approval counts: {merged}");
    assert_eq!(f.stub.take_writes().len(), 1);
}

/// @verify=PROTMERGE.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn renames_deletions_and_later_pages_count() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(Vec::new()).await;

    let renamed = |from: &str, to: &str| json!({"filename": to, "status": "renamed", "previous_filename": from});
    let mut pages: Vec<Value> = (0..150).map(|n| file(&format!("src/{n}.rs"))).collect();
    pages.push(file("docs/plans/last.md"));
    for (files, path) in [
        (
            vec![renamed("docs/plans/a.md", "notes/a.md")],
            "docs/plans/a.md",
        ),
        (
            vec![renamed("notes/b.md", "docs/plans/b.md")],
            "docs/plans/b.md",
        ),
        (
            vec![json!({"filename": "migrations/1.sql", "status": "removed"})],
            "migrations/1.sql",
        ),
        (pages, "docs/plans/last.md"),
    ] {
        f.stub.set(|state| state.files = files);
        f.expect_protected(&f.merge_as(ALICE, Some(HEAD)).await, &[path]);
    }
}

/// @verify=PROTMERGE.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unreadable_answer_refuses_the_merge() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("README.md")]).await;
    let healthy = |state: &mut GithubState| {
        state.head = HEAD.to_owned();
        state.files = vec![file("README.md")];
        state.changed_files = None;
        state.pull_status = 200;
        state.files_status = 200;
        state.moves_to = None;
    };

    type Break = fn(&mut GithubState);
    let breaks: [(&str, u16, &str, Break); 10] = [
        (
            "the credential is rejected",
            409,
            "repositories.update",
            |s| {
                s.pull_status = 401;
            },
        ),
        (
            "the credential may not read",
            409,
            "repositories.update",
            |s| {
                s.pull_status = 403;
            },
        ),
        (
            "the pull request is unknown",
            409,
            "repositories.update",
            |s| s.pull_status = 404,
        ),
        ("the pull request read fails", 503, "try again", |s| {
            s.pull_status = 500
        }),
        ("the file list fails", 503, "try again", |s| {
            s.files_status = 500
        }),
        ("the file list is short", 409, "try again", |s| {
            s.changed_files = Some(2)
        }),
        (
            "the change is as long as the longest list",
            409,
            "split it",
            |s| {
                s.files = (0..3000).map(|n| file(&format!("src/{n}.rs"))).collect();
            },
        ),
        ("the file list is no list of files", 503, "try again", |s| {
            s.files = vec![json!({"path": "README.md"})];
        }),
        ("a rename hides its old name", 503, "try again", |s| {
            s.files = vec![json!({"filename": "a.md", "status": "renamed"})];
        }),
        ("the head moves during the read", 409, "try again", |s| {
            s.moves_to = Some(NEXT_HEAD.to_owned());
        }),
    ];
    for (what, expected, correction, break_it) in breaks {
        f.stub.set(healthy);
        f.stub.set(break_it);
        let (status, refused) = f.merge_as(ALICE, Some(HEAD)).await;
        assert_eq!(status, expected, "{what}: {refused}");
        assert_eq!(
            refused["type"],
            json!("dev_gate_unreadable"),
            "{what}: {refused}"
        );
        let detail = refused["detail"].as_str().unwrap_or_default();
        assert!(detail.contains(correction), "{what}: {refused}");
        assert_eq!(f.stub.take_writes(), vec![], "{what}: nothing was merged");
    }

    // A stored list that is not a list of patterns, and a merge that names no repository.
    f.stub.set(healthy);
    set_protected(&f.pg, f.seeded.tenant, json!(["migrations/**", 7])).await;
    let (status, refused) = f.merge_as(ALICE, Some(HEAD)).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], json!("dev_gate_unreadable"), "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("dev.gate_set_set"), "{refused}");
    set_protected(&f.pg, f.seeded.tenant, json!(["migrations/**"])).await;
    let (status, refused) = f
        .call(
            ALICE,
            "github.pulls_merge",
            json!({"op": "pulls_merge", "repo": "site", "pull_number": 7}),
        )
        .await;
    assert_ne!(status, 200, "{refused}");
    assert_eq!(f.stub.take_writes(), vec![], "nothing was merged");

    // Every form of the repository's address names it, and one that names nothing refuses.
    f.stub
        .set(|state| state.files = vec![file("migrations/9.sql")]);
    for address in [
        "ssh://git@github.com/acme/site.git",
        "ssh://git@ssh.github.com:443/acme/site.git",
        "https://www.github.com/acme/site",
        "https://GitHub.com/Acme/Site.git",
        "https://github.com/acme/site/tree/main",
        "https://api.github.com/repos/acme/site",
        "github.com/acme/site",
        "org-1@github.com:acme/site.git",
    ] {
        set_address(&f.pg, f.seeded.tenant, address).await;
        f.expect_protected(&f.merge_as(ALICE, Some(HEAD)).await, &["migrations/9.sql"]);
    }
    for address in [
        "work:acme/site.git",
        "git@github.com-work:acme/site.git",
        "ssh://git@github.com-work/acme/site.git",
        "github.com:443/acme/site",
        "git@github.com:22/acme/site",
        "https://github.com/acme",
        "github.com/acme",
        "site",
    ] {
        set_address(&f.pg, f.seeded.tenant, address).await;
        let (status, refused) = f.merge_as(ALICE, Some(HEAD)).await;
        assert_eq!(status, 409, "{address}: {refused}");
        assert_eq!(
            refused["type"],
            json!("dev_gate_unreadable"),
            "{address}: {refused}"
        );
        let detail = refused["detail"].as_str().unwrap_or_default();
        assert!(detail.contains("repositories.create"), "{refused}");
        assert_eq!(
            f.stub.take_writes(),
            vec![],
            "{address}: nothing was merged"
        );
    }
    // A repository on another host protects nothing on GitHub.
    for address in [
        "https://git.example.org/acme/site.git",
        "git@gitlab.com:acme/site.git",
    ] {
        set_address(&f.pg, f.seeded.tenant, address).await;
        let (status, merged) = f.merge_as(ALICE, Some(HEAD)).await;
        assert_eq!(status, 200, "{address}: {merged}");
        assert_eq!(f.stub.take_writes().len(), 1, "{address}");
    }
    set_address(&f.pg, f.seeded.tenant, "https://github.com/acme/site").await;

    // The same pull request merges once everything can be read again.
    f.stub.set(healthy);
    let (status, merged) = f.merge_as(ALICE, Some(HEAD)).await;
    assert_eq!(status, 200, "{merged}");
}

/// @verify=PROTMERGE.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unprotected_changes_merge_as_before() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("README.md"), file("docs/planning.md")]).await;

    let (status, merged) = f.merge_as(ALICE, Some(HEAD)).await;
    assert_eq!(status, 200, "no protected path is touched: {merged}");
    assert_eq!(f.stub.take_writes().len(), 1);

    // A read through the same gateway costs no GitHub read, and a repository without a gate set is
    // only told apart from the protected one.
    let reads = f.stub.reads();
    let (status, read) = f
        .call(
            ALICE,
            "github.pulls_get",
            json!({"op": "pulls_get", "repo": SITE, "pull_number": 7}),
        )
        .await;
    assert_eq!(status, 200, "{read}");
    let other = json!({"op": "pulls_merge", "repo": "acme/other", "pull_number": 7});
    let (status, merged) = f.call(ALICE, "github.pulls_merge", other.clone()).await;
    assert_eq!(status, 200, "{merged}");
    assert_eq!(f.stub.take_writes()[1].1, other, "the request is untouched");
    assert_eq!(f.stub.reads(), reads + 2, "each repository was identified");
    let reads = f.stub.reads();

    // An empty list keeps the old behaviour even for a migration.
    set_protected(&f.pg, f.seeded.tenant, json!([])).await;
    f.stub
        .set(|state| state.files = vec![file("migrations/9.sql")]);
    let (status, merged) = f.merge_as(ALICE, None).await;
    assert_eq!(status, 200, "{merged}");
    let writes = f.stub.take_writes();
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].1.get("sha"), None, "nothing is added: {writes:?}");
    assert_eq!(f.stub.reads(), reads, "GitHub was not read");
}

/// @verify=PROTMERGE.15 — a merge that names no head, and a write straight to the default branch,
/// is refused by name where the repository protects paths, and only there.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_merge_without_a_checked_head_is_refused_by_name() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("README.md")]).await;
    f.import_widgets().await;
    const GATEWAY: &str = "/api/github";
    const MEMBERS: &[&str] = &[
        "op",
        "repo",
        "pull_number",
        "query",
        "branch",
        "ref",
        "base",
    ];
    let op = |op: &str, repo: &str| json!({"op": op, "repo": repo, "pull_number": 7});
    let graphql = |field: &str| json!({"query": format!("mutation {{ {field}(input: {{}}) {{ clientMutationId }} }}")});

    // An approval of the head does not cover them: they would merge whatever is there later.
    f.approve_as(support::REVIEWER, &target(HEAD)).await;
    let refused = [
        (
            "POST",
            GATEWAY,
            op("pulls_merge_queue_enqueue", SITE),
            "pulls_merge_queue_enqueue",
        ),
        (
            "POST",
            GATEWAY,
            op("pulls_auto_merge_enable", SITE),
            "pulls_auto_merge_enable",
        ),
        (
            "POST",
            GATEWAY,
            op("pulls_not_yet_known", SITE),
            "pulls_not_yet_known",
        ),
        (
            "POST",
            "/graphql",
            graphql("enqueuePullRequest"),
            "enqueuePullRequest",
        ),
        (
            "POST",
            "/graphql",
            graphql("mergePullRequest"),
            "mergePullRequest",
        ),
        // Naming a gateway operation does not make it a request of the gateway.
        (
            "POST",
            "/graphql",
            json!({"op": "pulls_get", "query": graphql("mergePullRequest")["query"]}),
            "mergePullRequest",
        ),
        (
            "POST",
            GATEWAY,
            json!({"op": "pulls_get", "query": graphql("mergePullRequest")["query"]}),
            "mergePullRequest",
        ),
        (
            "POST",
            "/repos/acme/site/merges",
            json!({"base": "main"}),
            "/repos/acme/site/merges",
        ),
        (
            "PUT",
            "/repositories/9/pulls/7/merge",
            json!({}),
            "/repositories/9/pulls/7/merge",
        ),
        (
            "PATCH",
            "/repos/acme/site/git/refs/heads/main",
            json!({}),
            "refs/heads/main",
        ),
        (
            "PUT",
            "/repos/acme/site/contents/migrations/9.sql",
            json!({}),
            "migrations/9.sql",
        ),
        (
            "PUT",
            "/repos/acme/site/contents/migr%61tions/9.sql",
            json!({}),
            "contents",
        ),
        (
            "PATCH",
            "/repos/acme/site/git/refs/heads/m%61in",
            json!({}),
            "refs/heads",
        ),
    ];
    for (method, path, input, name) in &refused {
        f.point_widgets(method, path, &[], MEMBERS).await;
        let answer = f.call(ALICE, "widgets.list", input.clone()).await;
        f.expect_protected(&answer, &[*name]);
    }
    // A caller's file name fills one segment of the address, so its slashes arrive encoded.
    f.point_widgets(
        "PUT",
        "/repos/acme/site/contents/{file}",
        &["file"],
        &["branch"],
    )
    .await;
    let write = |file: &str| json!({"file": file});
    let answer = f
        .call(ALICE, "widgets.list", write("migrations/9.sql"))
        .await;
    f.expect_protected(&answer, &["contents"]);
    let (status, body) = f.call(ALICE, "widgets.list", write("guides/a.md")).await;
    assert_eq!(status, 200, "an unprotected file: {body}");
    assert_eq!(f.stub.take_writes().len(), 1);
    assert_eq!(f.stub.reads(), 0, "GitHub was not asked");

    // Reads, lane work, unprotected files and other repositories are left alone.
    for (method, path, input) in [
        ("GET", "/repos/acme/site/pulls/7", json!({})),
        ("POST", GATEWAY, op("pulls_get", SITE)),
        (
            "POST",
            GATEWAY,
            json!({"op": "code_search", "repo": SITE, "query": "mutation mergePullRequest"}),
        ),
        ("POST", GATEWAY, op("pulls_merge_queue_dequeue", SITE)),
        (
            "POST",
            GATEWAY,
            op("pulls_merge_queue_enqueue", "acme/other"),
        ),
        ("POST", "/graphql", graphql("addComment")),
        ("POST", "/repos/acme/other/merges", json!({"base": "main"})),
        (
            "PUT",
            "/repos/acme/site/contents/migrations/9.sql",
            json!({"branch": LANE}),
        ),
        ("PUT", "/repos/acme/site/contents/README.md", json!({})),
        (
            "PATCH",
            "/repos/acme/site/git/refs/heads/issue/7-lane",
            json!({}),
        ),
        ("PUT", "/repos/acme/site/pulls/7/update-branch", json!({})),
    ] {
        f.point_widgets(method, path, &[], MEMBERS).await;
        let (status, body) = f.call(ALICE, "widgets.list", input.clone()).await;
        assert_eq!(status, 200, "{method} {path} {input}: {body}");
        let writes = f.stub.take_writes();
        if method != "GET" {
            assert_eq!(writes, vec![(format!("{method} {path}"), input)]);
        }
    }

    // A tenant that protects nothing sends them all.
    set_protected(&f.pg, f.seeded.tenant, json!([])).await;
    for (method, path, input, name) in &refused {
        f.point_widgets(method, path, &[], MEMBERS).await;
        let (status, body) = f.call(ALICE, "widgets.list", input.clone()).await;
        assert_eq!(status, 200, "{name}: {body}");
        assert_eq!(f.stub.take_writes().len(), 1, "{name}");
    }
}

/// @verify=PROTMERGE.19 — a delegated decision is refused when it is made, so the gate stays open
/// for a person instead of resolving without admitting the merge.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delegated_decision_leaves_the_gate_open_for_a_person() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("migrations/9.sql")]).await;
    // A published decision document: the delegation other gates accept a rule's decision under.
    let delegation: Uuid = sqlx::query_scalar(
        "WITH definition AS (
             INSERT INTO project (tenant_id, key, name)
             VALUES ($1, 'P0', 'Programme definition') RETURNING id
         )
         INSERT INTO document
             (tenant_id, project_id, title, kind, status, category, publishable,
              published_at, published_by)
         SELECT $1, id, 'Standing delegation', 'document', 'active', 'decision', true, now(), $2
           FROM definition
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(f.seeded.user_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the published delegation");
    let gate = f.request_approval(&target(HEAD)).await;

    let (status, refused) = f
        .call(
            support::REVIEWER,
            "approvals.decide",
            json!({"approval_id": gate, "decision": "approve", "delegation_ref": delegation}),
        )
        .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], json!("human_only_gate"), "{refused}");
    let (state, decisions): (String, i64) = sqlx::query_as(
        "SELECT status, (SELECT count(*) FROM approval_decision d WHERE d.approval_id = a.id)
           FROM approval a WHERE id = $1",
    )
    .bind(Uuid::parse_str(&gate).expect("an approval id"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the gate");
    assert_eq!((state.as_str(), decisions), ("pending", 0));
    f.expect_protected(&f.merge_as(ALICE, Some(HEAD)).await, &["migrations/9.sql"]);

    let (status, decided) = f.decide(support::REVIEWER, &gate).await;
    assert_eq!(status, 200, "{decided}");
    let (status, merged) = f.merge_as(ALICE, Some(HEAD)).await;
    assert_eq!(status, 200, "{merged}");
}

/// @verify=PROTMERGE.12 — a tenant without protected paths merges as before, whatever GitHub answers
/// about its repositories.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tenant_without_protected_paths_needs_no_lookup() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("migrations/9.sql")]).await;
    f.stub.set(|state| {
        state.repository_status = vec![(SITE.to_owned(), 500), ("acme/other".to_owned(), 500)];
        state.pull_status = 500;
        state.branch_status = 500;
    });
    f.import_widgets().await;
    let merges = async |what: &str| {
        for repo in [SITE, "acme/other"] {
            let input = json!({"op": "pulls_merge", "repo": repo, "pull_number": 7});
            let (status, merged) = f.call(ALICE, "github.pulls_merge", input).await;
            assert_eq!(status, 200, "{what}: {merged}");
            let path = format!("/repos/{repo}/contents/migrations/9.sql");
            f.point_widgets("PUT", &path, &[], &["branch"]).await;
            let input = json!({"branch": "release"});
            let (status, written) = f.call(ALICE, "widgets.list", input).await;
            assert_eq!(status, 200, "{what}: {written}");
        }
        assert_eq!(f.stub.take_writes().len(), 4, "{what}");
        assert_eq!(f.stub.reads(), 0, "{what}: GitHub was not asked");
    };

    set_protected(&f.pg, f.seeded.tenant, json!([])).await;
    merges("an empty list").await;
    sqlx::query("DELETE FROM dev_gate_set WHERE tenant_id = $1")
        .bind(f.seeded.tenant_id)
        .execute(&f.pg.super_pool)
        .await
        .expect("remove the gate set");
    merges("no gate set").await;
}

/// @verify=PROTMERGE.24 — protection belongs to the repository, not to the name it had when it was
/// registered.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_renamed_repository_keeps_its_protection() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("migrations/9.sql")]).await;
    f.import_widgets().await;
    let merge = |repo: &str| {
        let input = json!({"op": "pulls_merge", "repo": repo, "pull_number": 7});
        f.call(ALICE, "github.pulls_merge", input)
    };

    // The stored name is the old one, then the new one; the merge names the other.
    f.stub
        .set(|state| state.renamed = vec![(SITE.to_owned(), "acme/web".to_owned())]);
    f.expect_protected(&merge("acme/web").await, &["migrations/9.sql"]);
    f.point_widgets(
        "PUT",
        "/repos/acme/web/contents/migrations/9.sql",
        &[],
        &["branch"],
    )
    .await;
    let written = f.call(ALICE, "widgets.list", json!({})).await;
    f.expect_protected(&written, &["acme/web"]);
    // Its implementer is the same person under either name.
    let reviewer = support::reviewer_id(&f.pg).await;
    f.deliver_as(reviewer).await;
    f.approve_as(support::REVIEWER, &format!("acme/web#7@{HEAD}:main"))
        .await;
    f.expect_protected(&merge("acme/web").await, &["migrations/9.sql"]);

    set_address(&f.pg, f.seeded.tenant, "https://github.com/acme/web").await;
    f.expect_protected(&merge(SITE).await, &["migrations/9.sql"]);

    // Another repository is another repository, also when the credential cannot see it.
    let (status, merged) = merge("acme/other").await;
    assert_eq!(status, 200, "{merged}");
    f.stub
        .set(|state| state.repository_status = vec![("acme/other".to_owned(), 404)]);
    let (status, merged) = merge("acme/other").await;
    assert_eq!(status, 200, "{merged}");
    assert_eq!(f.stub.take_writes().len(), 2);

    // What cannot be told apart is refused, and the refusal says what to do.
    for (unreadable, status, expected) in [
        ("acme/web", 404, 409),
        ("acme/web", 500, 503),
        ("acme/other", 500, 503),
    ] {
        f.stub
            .set(|state| state.repository_status = vec![(unreadable.to_owned(), status)]);
        let (answered, refused) = merge("acme/other").await;
        assert_eq!(answered, expected, "{unreadable} {status}: {refused}");
        assert_eq!(refused["type"], json!("dev_gate_unreadable"), "{refused}");
        let detail = refused["detail"].as_str().expect("detail");
        assert!(detail.contains("repositories.update"), "{detail}");
        assert_eq!(f.stub.take_writes(), vec![], "nothing was merged");
    }
}

/// @verify=PROTMERGE.24 — a repository that is stored under two of its names keeps both lists,
/// whichever name a merge uses.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_names_of_one_repository_keep_both_lists() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("migrations/9.sql")]).await;
    protect(&f.pg, f.seeded.tenant, "acme/web", json!(["guides/**"])).await;
    f.stub
        .set(|state| state.renamed = vec![(SITE.to_owned(), "acme/web".to_owned())]);
    let merge = |repo: &str| {
        let input = json!({"op": "pulls_merge", "repo": repo, "pull_number": 7});
        f.call(ALICE, "github.pulls_merge", input)
    };
    for changed in ["migrations/9.sql", "guides/a.md"] {
        f.stub.set(|state| state.files = vec![file(changed)]);
        for repo in [SITE, "acme/web"] {
            f.expect_protected(&merge(repo).await, &[changed]);
        }
    }
    // Two repositories keep to their own list.
    f.stub.set(|state| state.renamed = Vec::new());
    let (status, merged) = merge(SITE).await;
    assert_eq!(status, 200, "{merged}");
    assert_eq!(f.stub.take_writes().len(), 1);
    f.expect_protected(&merge("acme/web").await, &["guides/a.md"]);
}

/// @verify=PROTMERGE.25 — a branch GitHub protects is as closed to a direct write as the default one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_write_to_a_protected_branch_is_refused() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(Vec::new()).await;
    f.import_widgets().await;
    f.point_widgets(
        "PUT",
        "/repos/acme/site/contents/{file}",
        &["file"],
        &["branch"],
    )
    .await;
    f.stub
        .set(|state| state.protected_branches = vec!["release/1".to_owned()]);
    let write = |file: &str, branch: &str| {
        f.call(
            ALICE,
            "widgets.list",
            json!({"file": file, "branch": branch}),
        )
    };
    let refused = write("migrations/9.sql", "release/1").await;
    f.expect_protected(&refused, &["pull request"]);
    for (file, branch) in [("migrations/9.sql", LANE), ("guides/a.md", "release/1")] {
        let (status, written) = write(file, branch).await;
        assert_eq!(status, 200, "{file} on {branch}: {written}");
    }
    assert_eq!(f.stub.take_writes().len(), 2);

    // A branch that does not exist yet is not protected; one that cannot be read may be.
    f.stub.set(|state| state.branch_status = 404);
    let (status, written) = write("migrations/9.sql", "issue/8-new").await;
    assert_eq!(status, 200, "{written}");
    assert_eq!(f.stub.take_writes().len(), 1);
    f.stub.set(|state| state.branch_status = 500);
    let (status, refused) = write("migrations/9.sql", LANE).await;
    assert_eq!(status, 503, "{refused}");
    assert_eq!(refused["type"], json!("dev_gate_unreadable"), "{refused}");
    assert_eq!(f.stub.take_writes(), vec![]);
}

/// @verify=PROTMERGE.28 — whoever made the commits or opened the pull request cannot approve it, and
/// somebody else can.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_authors_of_a_change_cannot_approve_it() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("migrations/9.sql")]).await;
    sqlx::query("UPDATE app_user SET email = 'Reviewer@Dev.invalid' WHERE id = $1")
        .bind(support::reviewer_id(&f.pg).await)
        .execute(&f.pg.super_pool)
        .await
        .expect("give the reviewer an address");
    f.approve_as(support::REVIEWER, &target(HEAD)).await;
    let by = |email: &str, message: &str| vec![(email.to_owned(), message.to_owned())];
    let lane = |count: usize| vec![by("lane@dev.invalid", "a change").remove(0); count];
    let coauthored = "a change\n\nCo-authored-by: R. Viewer <reviewer@dev.invalid>";
    for (what, commits, opener) in [
        ("author", by("reviewer@dev.invalid", "a change"), ""),
        ("co-author", by("lane@dev.invalid", coauthored), ""),
        (
            "author of the last of many",
            [lane(120), by("REVIEWER@dev.invalid", "last")].concat(),
            "",
        ),
        ("opener", lane(1), "reviewer@dev.invalid"),
    ] {
        f.stub.set(|state| {
            state.commits = commits;
            state.opener = opener.to_owned();
        });
        let (status, refused) = f.merge_as(ALICE, Some(HEAD)).await;
        assert_eq!(status, 409, "{what}: {refused}");
        f.expect_protected(&(status, refused), &["migrations/9.sql", "an author"]);
    }

    // A list that is not whole, or cannot be read, proves nothing.
    f.stub.set(|state| {
        state.commits = lane(251);
        state.opener = String::new();
    });
    let (status, refused) = f.merge_as(ALICE, Some(HEAD)).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], json!("dev_gate_unreadable"), "{refused}");
    f.stub.set(|state| {
        state.commits = lane(1);
        state.commits_status = 500;
    });
    let (status, refused) = f.merge_as(ALICE, Some(HEAD)).await;
    assert_eq!(status, 503, "{refused}");
    assert_eq!(f.stub.take_writes(), vec![]);

    // The same approval admits a change that somebody else made.
    f.stub.set(|state| state.commits_status = 200);
    let (status, merged) = f.merge_as(ALICE, Some(HEAD)).await;
    assert_eq!(status, 200, "{merged}");
    assert_eq!(f.stub.take_writes().len(), 1);
}

/// @verify=PROTMERGE.25 — the coding gateway's commit is judged the same way.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gateway_commit_to_a_protected_branch_is_refused() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(Vec::new()).await;
    f.stub
        .set(|state| state.protected_branches = vec!["release/1".to_owned()]);
    let commit = |branch: &str, path: &str| {
        f.call(
            ALICE,
            "github.commits_create_file_changes",
            json!({
                "op": "commits_create_file_changes", "repo": SITE, "branch": branch,
                "message": "a change", "changes": [{"path": path, "content": "x"}],
            }),
        )
    };
    let refused = commit("release/1", "migrations/9.sql").await;
    f.expect_protected(&refused, &["pull request"]);
    for (branch, path) in [(LANE, "migrations/9.sql"), ("release/1", "guides/a.md")] {
        let (status, written) = commit(branch, path).await;
        assert_eq!(status, 200, "{path} on {branch}: {written}");
        assert_eq!(f.stub.take_writes().len(), 1);
    }
    // A branch that is deleted can be made again somewhere else.
    let delete = |branch: &str| {
        f.call(
            ALICE,
            "github.branches_delete",
            json!({"op": "branches_delete", "repo": SITE, "branch": branch}),
        )
    };
    f.expect_protected(&delete("release/1").await, &["pull request"]);
    let (status, deleted) = delete(LANE).await;
    assert_eq!(status, 200, "{deleted}");
    assert_eq!(f.stub.take_writes().len(), 1);
}

/// @verify=PROTMERGE.12 — a model reads a conversation, so a merge that its history quotes is not
/// one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_conversation_that_quotes_a_merge_reaches_the_model() {
    let _serial = SERIAL.lock().await;
    let f = Fixture::new(vec![file("migrations/9.sql")]).await;
    support::register_service_endpoint(&f.pg, f.seeded.tenant, "llm_medium", &f.stub.base, None)
        .await;
    let merge = json!({"op": "pulls_merge", "repo": SITE, "pull_number": 7}).to_string();
    let request = InvokeRequest {
        credential_alias: None,
        action: "inference.chat".to_owned(),
        input: json!({"messages": [
            {"role": "user", "content": "mutation { mergePullRequest(input: {}) { id } }"},
            {"role": "assistant", "content": "", "tool_calls": [{
                "id": "c1", "type": "function",
                "function": {"name": "github__pulls_merge", "arguments": merge},
            }]},
            {"role": "user", "content": "and now?"},
        ]}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: f.seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some("rid-conversation".to_owned()),
        trace_id: Some("trace-conversation".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(conveyor_actions::UsageContext {
            caller_kind: conveyor_domain::inference::CallerKind::Other,
            run_id: None,
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            benchmark_case_id: None,
            call_role: None,
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            correlation_id: None,
        }),
    };
    // The stub is no model, so what it answers does not matter here; what reached it does.
    let answer = invoke(&f.pg.runtime, registry(), f.seeded.tenant, request).await;
    if let Err(error) = &answer {
        assert_ne!(error.code, "dev_gate_protected", "{}", error.detail);
    }
    let writes = f.stub.take_writes();
    assert_eq!(writes.len(), 1, "the call reached the model: {writes:?}");
    assert!(
        writes[0].1.to_string().contains("pulls_merge"),
        "{writes:?}"
    );
}
