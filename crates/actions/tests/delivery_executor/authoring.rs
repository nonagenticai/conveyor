//! The authoring phase of a delivery run (`docs/plans/delivery-authoring-step.md`, conveyor#4713):
//! conveyor's own agent writes the change, and the existing chain takes over.
//!
//! The coding service, GitHub and the model are one local stub that keeps real state: workspaces
//! hold files and revisions, and the lane holds commits. Requests this phase does not make go to
//! the parent module's handlers, so the chain is judged by the stub it already had.

use super::*;

use axum::extract::State;
use axum::http::StatusCode;
use base64::Engine as _;

type Answer = (StatusCode, axum::Json<Value>);

/// The lane commit the workspace is made from.
const BASE_SHA: &str = "1111111111111111111111111111111111111111";
const QUESTION_GATE: &str = "development_projects.question";
const AGENT_TOOLS: [&str; 6] = [
    "coding_workspace_apply",
    "coding_workspace_impact",
    "coding_workspace_read",
    "coding_workspace_search",
    "coding_workspace_symbols",
    "coding_workspace_tree",
];

const ONE_TEST: &str = "#[test]\nfn one() { assert_eq!(scratch::one(), 1); }\n";
/// What the service says when it can refuse a commit on a moved head.
const GUARDED_PUSH: &str = "commits_create_file_changes.expected_head_sha";

#[derive(Clone)]
struct Commit {
    sha: String,
    parent: String,
    message: String,
}

struct Workspace {
    name: String,
    base: String,
    files: BTreeMap<String, String>,
    revision: i64,
    open: bool,
}

#[derive(Default)]
struct World {
    calls: Vec<(String, Value)>,
    /// The model's scripted messages, in order.
    replies: VecDeque<Value>,
    /// What the model was sent.
    prompts: Vec<Value>,
    lane: Vec<Commit>,
    workspaces: Vec<Workspace>,
    /// The next terminal (or moving) statuses of this phase's jobs by kind; `succeeded` when empty.
    verdicts: BTreeMap<String, VecDeque<String>>,
    /// The files the lane holds.
    base: BTreeMap<String, String>,
    /// The tests a test job reports, and how many it skipped: over the lane, and over the change.
    base_tests: u64,
    tests: u64,
    skipped: u64,
    /// Members that replace this phase's job results, by kind.
    reports: BTreeMap<String, Value>,
    executable: bool,
    /// Push the commit, then answer 502 once: the caller never learns it landed.
    lose_push_answer: bool,
    /// Somebody else pushes to the lane while the jobs run.
    foreign_push: bool,
    /// Somebody else pushes between this run's last look at the lane and its commit.
    race_push: bool,
    /// The service commits without looking at the head it was told to expect.
    unguarded: bool,
    /// The service does not say it can guard a push.
    old_service: bool,
    /// The refusal the service answers a commit with.
    refuse_push: Option<(StatusCode, Value)>,
    /// The call the stub holds: it signals `reached` and answers after `release`.
    hold: Option<&'static str>,
    /// The tokens every model answer reports, and the model that served it.
    completion_tokens: i64,
    served: Option<String>,
}

struct Stub {
    world: Mutex<World>,
    parent: Arc<StubState>,
    reached: tokio::sync::Notify,
    release: tokio::sync::Notify,
}

impl Stub {
    fn world(&self) -> std::sync::MutexGuard<'_, World> {
        self.world.lock().expect("world")
    }

    /// Wait for the test when it asked for this call to be held.
    async fn hold(&self, call: &str) {
        let held = {
            let mut world = self.world();
            let held = world.hold == Some(call);
            if held {
                world.hold = None;
            }
            held
        };
        if held {
            self.reached.notify_one();
            self.release.notified().await;
        }
    }
}

fn ok(body: Value) -> Answer {
    (StatusCode::OK, axum::Json(body))
}

fn files_at_base() -> BTreeMap<String, String> {
    BTreeMap::from([
        (
            "src/lib.rs".to_owned(),
            "pub fn one() -> u8 { 1 }\n".to_owned(),
        ),
        ("README.md".to_owned(), "# scratch\n".to_owned()),
        (
            "Cargo.toml".to_owned(),
            "[package]\nname = \"scratch\"\n".to_owned(),
        ),
        ("tests/one.rs".to_owned(), ONE_TEST.to_owned()),
    ])
}

async fn create_workspace(
    State(stub): State<Arc<Stub>>,
    axum::Json(body): axum::Json<Value>,
) -> Answer {
    let mut world = stub.world();
    let base = world.lane.last().expect("the lane").sha.clone();
    let files = world.base.clone();
    let id = format!("ws-{}", world.workspaces.len());
    world.workspaces.push(Workspace {
        name: body["name"].as_str().unwrap_or_default().to_owned(),
        base: base.clone(),
        files,
        revision: 1,
        open: true,
    });
    world.calls.push(("create".to_owned(), body));
    ok(json!({"id": id, "revision": 1, "base_commit": base}))
}

async fn workspace(
    State(stub): State<Arc<Stub>>,
    axum::extract::Path(verb): axum::extract::Path<String>,
    axum::Json(body): axum::Json<Value>,
) -> Answer {
    let mut world = stub.world();
    world.calls.push((verb.clone(), body.clone()));
    let executable = world.executable;
    let base = world.base.clone();
    let id = body["id"].as_str().unwrap_or_default().to_owned();
    let index = id
        .strip_prefix("ws-")
        .and_then(|raw| raw.parse::<usize>().ok());
    let Some(space) = index
        .and_then(|index| world.workspaces.get_mut(index))
        .filter(|space| space.open)
    else {
        return (
            StatusCode::NOT_FOUND,
            axum::Json(json!({"error": {"code": "workspace_not_found", "message": "gone"}})),
        );
    };
    match verb.as_str() {
        "status" => ok(json!({"id": id, "revision": space.revision, "base_commit": space.base})),
        "read" => {
            let path = body["path"].as_str().unwrap_or_default();
            ok(json!({"path": path, "text": space.files.get(path)}))
        }
        "tree" => {
            let prefix = body["prefix"].as_str().unwrap_or_default();
            let entries: Vec<Value> = space
                .files
                .iter()
                .filter(|(path, _)| path.starts_with(prefix))
                .map(|(path, text)| {
                    json!({"path": path, "bytes": text.len(), "executable": executable,
                           "symlink": false})
                })
                .collect();
            ok(json!({"entries": entries, "truncated": false}))
        }
        "apply" => {
            for op in body["ops"].as_array().into_iter().flatten() {
                let path = op["path"].as_str().unwrap_or_default().to_owned();
                if op["op"] == json!("delete") {
                    space.files.remove(&path);
                } else {
                    // A formatted file comes back compressed; the stub only marks that it did.
                    let text = match op["encoding"].as_str() {
                        Some("gzip+base64") => format!("formatted {}\n", op["base64"]),
                        _ => op["text"].as_str().unwrap_or_default().to_owned(),
                    };
                    space.files.insert(path, text);
                }
            }
            space.revision += 1;
            ok(json!({"id": id, "revision": space.revision, "results": []}))
        }
        "diff" => {
            let mut diff = String::new();
            let before = base.iter().map(|(path, text)| (path, text, '-'));
            let after = space.files.iter().map(|(path, text)| (path, text, '+'));
            for (path, text, mark) in before.chain(after) {
                if base.get(path) != space.files.get(path) {
                    for line in text.lines() {
                        diff.push_str(&format!("{mark}{line}\n"));
                    }
                }
            }
            let (added, modified): (Vec<&String>, Vec<&String>) = space
                .files
                .iter()
                .filter(|(path, text)| base.get(*path) != Some(*text))
                .map(|(path, _)| path)
                .partition(|path| !base.contains_key(*path));
            let removed: Vec<&String> = base
                .keys()
                .filter(|path| !space.files.contains_key(*path))
                .collect();
            ok(json!({
                "files_changed": added.len() + modified.len() + removed.len(),
                "insertions": 1, "deletions": 0,
                "added": added, "modified": modified, "removed": removed,
                "diff": diff, "truncated": false,
            }))
        }
        "blob" => {
            let path = body["path"].as_str().unwrap_or_default();
            let text = space.files.get(path).cloned().unwrap_or_default();
            // Two answers per file, as the service pages a large one.
            let offset = body["offset"].as_u64().unwrap_or(0) as usize;
            let end = if offset == 0 {
                text.len() / 2
            } else {
                text.len()
            };
            ok(json!({
                "path": path, "size": text.len(), "offset": offset, "encoding": "base64",
                "data": base64::engine::general_purpose::STANDARD
                    .encode(&text.as_bytes()[offset..end]),
            }))
        }
        "delete" => {
            space.open = false;
            ok(json!({"id": id, "deleted": true}))
        }
        other => (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({"error": format!("undeclared verb {other}")})),
        ),
    }
}

async fn capabilities(State(stub): State<Arc<Stub>>) -> Answer {
    let old = stub.world().old_service;
    let features: &[&str] = if old { &[] } else { &[GUARDED_PUSH] };
    ok(json!({"service": "coding", "github_gateway_features": features}))
}

async fn create_job(State(stub): State<Arc<Stub>>, axum::Json(body): axum::Json<Value>) -> Answer {
    let key = body["idempotency_key"].as_str().unwrap_or_default();
    if !key.contains(":author:") {
        return (
            StatusCode::OK,
            jobs(State(Arc::clone(&stub.parent)), axum::Json(body)).await,
        );
    }
    let kind = body["kind"].as_str().unwrap_or_default().to_owned();
    let id = if key.contains(":author:base:") {
        "author-base".to_owned()
    } else {
        format!("author-{kind}")
    };
    stub.world().calls.push(("job".to_owned(), body));
    stub.hold(&format!("job:{kind}")).await;
    ok(json!({"id": id, "status": "queued"}))
}

async fn get_job(State(stub): State<Arc<Stub>>, axum::Json(body): axum::Json<Value>) -> Answer {
    let id = body["id"].as_str().unwrap_or_default().to_owned();
    let Some(kind) = id.strip_prefix("author-") else {
        return (
            StatusCode::OK,
            job_status(State(Arc::clone(&stub.parent)), axum::Json(body)).await,
        );
    };
    let mut world = stub.world();
    let status = world
        .verdicts
        .get_mut(kind)
        .and_then(VecDeque::pop_front)
        .unwrap_or_else(|| "succeeded".to_owned());
    if world.foreign_push && kind == "analyze" {
        world.foreign_push = false;
        world.lane.push(Commit {
            sha: OTHER_SHA.to_owned(),
            parent: BASE_SHA.to_owned(),
            message: "somebody else".to_owned(),
        });
    }
    let passed = status == "succeeded";
    let mut result = json!({
        "status": status,
        "checks": [{
            "name": kind,
            "status": if passed { "passed" } else { "failed" },
            "output_tail": format!("{kind}: assertion failed at src/lib.rs"),
        }],
    });
    if kind == "test" {
        result["tests"] = json!([{"total": world.tests, "failed": 0, "skipped": world.skipped}]);
    }
    if kind == "base" {
        result["tests"] = json!([{"total": world.base_tests, "failed": 0, "skipped": 0}]);
    }
    if let Some(report) = world.reports.get(kind).and_then(Value::as_object) {
        for (key, value) in report {
            result[key] = value.clone();
        }
    }
    ok(json!({"id": id, "kind": kind, "status": status, "result": result}))
}

async fn gateway(State(stub): State<Arc<Stub>>, axum::Json(body): axum::Json<Value>) -> Answer {
    let op = body["op"].as_str().unwrap_or_default().to_owned();
    if op.starts_with("pulls_") {
        return github(State(Arc::clone(&stub.parent)), axum::Json(body)).await;
    }
    stub.world().calls.push((op.clone(), body.clone()));
    stub.hold(&op).await;
    let answer = on_the_lane(&stub, &op, &body);
    if op == "commits_create_file_changes" && answer.0 == StatusCode::OK {
        stub.hold("commit landed").await;
    }
    answer
}

/// The branch and commit operations, on the stub's own lane.
fn on_the_lane(stub: &Stub, op: &str, body: &Value) -> Answer {
    let mut world = stub.world();
    let document = |commit: &Commit| {
        json!({
            "sha": commit.sha,
            "commit": {"message": commit.message},
            "parents": [{"sha": commit.parent}],
        })
    };
    match op {
        "branches_get" => {
            let head = document(world.lane.last().expect("the lane"));
            ok(json!({"name": body["branch"], "commit": head}))
        }
        "commits_get" => match world.lane.iter().find(|commit| body["sha"] == commit.sha) {
            Some(commit) => ok(document(commit)),
            None => (StatusCode::NOT_FOUND, axum::Json(json!({}))),
        },
        "commits_create_file_changes" => {
            if let Some((status, refusal)) = world.refuse_push.clone() {
                return (status, axum::Json(refusal));
            }
            if std::mem::take(&mut world.race_push) {
                world.lane.push(Commit {
                    sha: OTHER_SHA.to_owned(),
                    parent: BASE_SHA.to_owned(),
                    message: "somebody else".to_owned(),
                });
            }
            let head = world.lane.last().expect("the lane").sha.clone();
            let names_a_head = body.get("expected_head_sha").is_some();
            if names_a_head && body["expected_head_sha"] != json!(head) {
                return (
                    StatusCode::CONFLICT,
                    axum::Json(json!({
                        "error": {"code": "head_moved", "message": "moved", "head_sha": head},
                    })),
                );
            }
            let commit = Commit {
                sha: HEAD_SHA.to_owned(),
                parent: world.lane.last().expect("the lane").sha.clone(),
                message: body["message"].as_str().unwrap_or_default().to_owned(),
            };
            let answer = document(&commit);
            world.lane.push(commit);
            if std::mem::take(&mut world.lose_push_answer) {
                return (
                    StatusCode::BAD_GATEWAY,
                    axum::Json(json!({"error": "lost"})),
                );
            }
            let mut done =
                json!({"repo": body["repo"], "branch": body["branch"], "commit": answer});
            if !world.unguarded {
                done["expected_head_sha"] = body["expected_head_sha"].clone();
            }
            ok(done)
        }
        other => (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({"error": format!("undeclared github op {other}")})),
        ),
    }
}

async fn model(State(stub): State<Arc<Stub>>, axum::Json(body): axum::Json<Value>) -> Answer {
    let mut world = stub.world();
    world.prompts.push(body);
    let message = world
        .replies
        .pop_front()
        .unwrap_or_else(|| json!({"role": "assistant", "content": "nothing scripted"}));
    let reason = if message.get("tool_calls").is_some() {
        "tool_calls"
    } else {
        "stop"
    };
    let mut answer = json!({
        "id": "chatcmpl-author",
        "choices": [{"index": 0, "message": message, "finish_reason": reason}],
        "usage": {
            "prompt_tokens": 100,
            "completion_tokens": world.completion_tokens,
            "total_tokens": 100 + world.completion_tokens,
        },
    });
    if let Some(served) = &world.served {
        answer["model"] = json!(served);
    }
    ok(answer)
}

/// One tool call by its wire name.
fn call(tool: &str, arguments: Value) -> Value {
    json!({
        "role": "assistant",
        "content": null,
        "tool_calls": [{
            "id": format!("call-{}", Uuid::now_v7().simple()),
            "type": "function",
            "function": {"name": tool, "arguments": arguments.to_string()},
        }],
    })
}

fn write(path: &str, text: &str) -> Value {
    call(
        "coding_workspace_apply",
        json!({"ops": [{"op": "write", "path": path, "text": text}]}),
    )
}

fn say(answer: Value) -> Value {
    json!({"role": "assistant", "content": answer.to_string()})
}

fn done() -> Value {
    say(json!({"status": "done", "summary": "added two()"}))
}

fn question(text: &str) -> Value {
    say(json!({"status": "question", "question": text}))
}

/// The chain's grants and the ones the authoring phase adds.
fn authoring_grants() -> Value {
    let mut grants = delivery_grants();
    let rows = grants.as_array_mut().expect("the grants");
    for (op, effect) in [
        ("coding.workspace_tree", "read"),
        ("coding.workspace_read", "read"),
        ("coding.workspace_search", "read"),
        ("coding.workspace_symbols", "read"),
        ("coding.workspace_impact", "read"),
        ("coding.workspace_apply", "write"),
        ("coding.workspace_status", "read"),
        ("coding.workspace_diff", "read"),
        ("coding.workspace_blob", "read"),
        ("coding.workspace_delete", "write"),
        ("github.branches_get", "read"),
        ("github.commits_get", "read"),
        ("github.commits_create_file_changes", "write"),
    ] {
        rows.push(json!({"op": op, "max_side_effect": effect}));
    }
    grants
}

struct Author {
    h: Harness,
    stub: Arc<Stub>,
    /// The writing agent's own principal.
    principal: Uuid,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Author {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// The parent's fixture, with an agent that may write and the stateful stub in front of it.
async fn author() -> Author {
    let h = fixture().await;
    let stub = Arc::new(Stub {
        world: Mutex::new(World {
            lane: vec![Commit {
                sha: BASE_SHA.to_owned(),
                parent: OTHER_SHA.to_owned(),
                message: "lane: start".to_owned(),
            }],
            base: files_at_base(),
            base_tests: 3,
            tests: 4,
            completion_tokens: 20,
            ..World::default()
        }),
        parent: Arc::clone(&h.stub.state),
        reached: tokio::sync::Notify::new(),
        release: tokio::sync::Notify::new(),
    });
    let rest = axum::Router::new()
        .route(
            "/repos/{owner}/{repo}/{*rest}",
            axum::routing::get(github_rest),
        )
        .with_state(Arc::clone(&h.stub.state));
    let app = axum::Router::new()
        .route("/api/workspaces", axum::routing::post(create_workspace))
        .route("/api/workspaces/{verb}", axum::routing::post(workspace))
        .route("/api/capabilities", axum::routing::get(capabilities))
        .route("/api/jobs", axum::routing::post(create_job))
        .route("/api/jobs/status", axum::routing::post(get_job))
        .route("/api/github", axum::routing::post(gateway))
        .route("/api/chat/completions", axum::routing::post(model))
        .route(
            "/user",
            axum::routing::get(|| async { axum::Json(json!({"login": "conveyor-app", "id": 7})) }),
        )
        .with_state(Arc::clone(&stub))
        .merge(rest);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the authoring stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &base);
    support::set_env("CONVEYOR_GITHUB_API_BASE", &base);
    support::register_service_endpoint(&h.pg, h.seeded.tenant, "llm_medium", &base, None).await;

    // The real coding toolkit, so the model is offered the schemas the live service publishes.
    let published = work_package::call(
        &h.pg,
        &h.seeded,
        work_package::request(h.seeded.user_id, "toolkits.publish", json!({})),
    )
    .await
    .expect("toolkits.publish");
    assert_eq!(published.status, 200, "{}", published.body);
    let mut tx = store::begin_scoped(&h.pg.owner, h.seeded.tenant)
        .await
        .expect("scope");
    let tenant = h.seeded.tenant.as_uuid();
    let prompt: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'delivery_author', 1, 'active', 'Delivery author') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&mut *tx)
    .await
    .expect("the author's prompt");
    sqlx::query(
        "INSERT INTO prompt_section
             (tenant_id, prompt_id, position, source_kind, required, template)
         VALUES ($1, $2, 1, 'system', true, 'You are a software engineer.')",
    )
    .bind(tenant)
    .bind(prompt)
    .execute(&mut *tx)
    .await
    .expect("the prompt's section");
    sqlx::query(
        "UPDATE capability_agent
            SET allowed_actions = ARRAY['tools.call'], max_iterations = 8,
                prompt_ref = 'delivery_author@1'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant)
    .bind(h.agent)
    .execute(&mut *tx)
    .await
    .expect("the writing agent");
    let bound = sqlx::query(
        "INSERT INTO tool_binding
             (tenant_id, capability_agent_id, toolkit_id, effect_ceiling, enabled)
         SELECT $1, $2, id, 'write', true FROM toolkit
          WHERE tenant_id = $1 AND key = 'coding' AND status = 'published'",
    )
    .bind(tenant)
    .bind(h.agent)
    .execute(&mut *tx)
    .await
    .expect("bind the coding toolkit");
    assert_eq!(bound.rows_affected(), 1, "one published coding toolkit");
    let principal =
        store::identity::ensure_agent_principal_tx(&mut tx, h.seeded.tenant, "delivery")
            .await
            .expect("the agent's principal");
    tx.commit().await.expect("commit");
    let a = Author {
        h,
        stub,
        principal,
        task,
    };
    a.price("1", "2").await;
    a
}

impl Author {
    fn script(&self, replies: impl IntoIterator<Item = Value>) {
        self.stub.world().replies.extend(replies);
    }

    fn verdicts(&self, kind: &str, statuses: &[&str]) {
        self.stub.world().verdicts.insert(
            kind.to_owned(),
            statuses.iter().map(|status| (*status).to_owned()).collect(),
        );
    }

    async fn start(&self) -> Uuid {
        self.start_with(authoring_grants()).await
    }

    async fn start_with(&self, grants: Value) -> Uuid {
        self.start_limited(grants, 100).await
    }

    async fn start_limited(&self, grants: Value, limit_usd: u32) -> Uuid {
        let mut definition = delivery_definition(Some(grants));
        definition["limits"] = json!({"cost_budget_usd": limit_usd});
        self.h.start_run(definition).await
    }

    /// What the agent's model costs per million tokens.
    async fn price(&self, input: &str, output: &str) {
        sqlx::query(
            "INSERT INTO commercial_price
                 (model, equivalent, input_usd_per_1m, output_usd_per_1m, source)
             VALUES ('router/medium', 'test', $1::text::numeric, $2::text::numeric, 'test')
             ON CONFLICT (model) DO UPDATE
                SET input_usd_per_1m = excluded.input_usd_per_1m,
                    output_usd_per_1m = excluded.output_usd_per_1m",
        )
        .bind(input)
        .bind(output)
        .execute(&self.h.pg.super_pool)
        .await
        .expect("price the model");
    }

    /// Replace what the package says the user wants.
    async fn package_says(&self, text: &str) {
        let changed =
            sqlx::query("UPDATE work_package_spec SET story_action = $2 WHERE tenant_id = $1")
                .bind(self.h.seeded.tenant_id)
                .bind(text)
                .execute(&self.h.pg.super_pool)
                .await
                .expect("change the package");
        assert_eq!(changed.rows_affected(), 1);
    }

    /// The body of the pull request the chain opened last.
    fn pull_request_body(&self) -> String {
        let calls = self.h.stub.calls_to("/api/github");
        let opened = calls
            .iter()
            .rfind(|call| call["op"] == json!("pulls_create"))
            .expect("the pull request");
        opened["body"].as_str().expect("its body").to_owned()
    }

    /// End a run that waits for its review, so the next one may open its own gate.
    async fn reject_review(&self, run: Uuid) {
        let (id, _) = self
            .h
            .gate_approval(run, "development_projects.review")
            .await
            .expect("the review gate");
        self.h
            .decide(self.h.reviewer, &id, "reject")
            .await
            .expect("reject");
    }

    /// The run ended with `class`, and the lane holds only what somebody else put there.
    async fn assert_not_overwritten(&self, run: Uuid) {
        let (status, class) = self.h.run_row(run).await;
        let message = self.h.run_message(run).await;
        assert_eq!(
            (status.as_str(), class.as_deref()),
            ("failed", Some("delivery_head_moved")),
            "{message:?}"
        );
        let pushed = self.pushed();
        assert_eq!(pushed.len(), 1);
        assert_eq!(pushed[0].message, "somebody else");
        assert_eq!(self.h.stub.github_ops("pulls_create"), 0);
        self.closed_workspaces();
    }

    /// Decide a gate as an agent, the way a checking agent's run does.
    async fn decide_as_agent(
        &self,
        actor: Uuid,
        id: &str,
    ) -> Result<Value, conveyor_actions::ActionError> {
        let mut request = work_package::request(
            actor,
            "approvals.decide",
            json!({"approval_id": id, "decision": "approve", "note": "checked"}),
        );
        request.actor_kind = "agent".to_owned();
        work_package::call(&self.h.pg, &self.h.seeded, request)
            .await
            .map(|outcome| outcome.body)
    }

    fn calls(&self, name: &str) -> Vec<Value> {
        self.stub
            .world()
            .calls
            .iter()
            .filter(|(seen, _)| seen == name)
            .map(|(_, body)| body.clone())
            .collect()
    }

    /// The commits pushed to the lane after the one it started at.
    fn pushed(&self) -> Vec<Commit> {
        self.stub.world().lane[1..].to_vec()
    }

    /// How many workspaces the phase opened, asserting that every one is closed.
    fn closed_workspaces(&self) -> usize {
        let world = self.stub.world();
        let mine: Vec<&Workspace> = world
            .workspaces
            .iter()
            .filter(|space| space.name.starts_with("author-"))
            .collect();
        for space in &mine {
            assert!(!space.open, "{} is still open", space.name);
        }
        mine.len()
    }

    /// The run failed with `class`, nothing was pushed and no workspace was left open.
    async fn assert_stopped(&self, run: Uuid, class: &str) {
        let (status, seen) = self.h.run_row(run).await;
        let message = self.h.run_message(run).await;
        assert_eq!(
            (status.as_str(), seen.as_deref()),
            ("failed", Some(class)),
            "{message:?}"
        );
        assert!(
            self.calls("commits_create_file_changes").is_empty(),
            "{class}: nothing is pushed"
        );
        assert_eq!(self.h.stub.github_ops("pulls_create"), 0, "{class}");
        self.closed_workspaces();
    }

    async fn answer(&self, run: Uuid, note: &str) -> Result<Value, conveyor_actions::ActionError> {
        let (id, status) = self
            .h
            .gate_approval(run, QUESTION_GATE)
            .await
            .expect("the question");
        assert_eq!(status, "pending");
        work_package::call(
            &self.h.pg,
            &self.h.seeded,
            work_package::request(
                self.h.reviewer,
                "approvals.decide",
                json!({"approval_id": id, "decision": "approve", "note": note}),
            ),
        )
        .await
        .map(|outcome| outcome.body)
    }
}

/// @verify=AUTHOR.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_agent_writes_one_change_and_the_chain_takes_over() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.script([
        call("coding_workspace_read", json!({"path": "src/lib.rs"})),
        write("src/two.rs", "pub fn two() -> u8 { 2 }\n"),
        done(),
    ]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    let (status, class) = a.h.run_row(run).await;
    let message = a.h.run_message(run).await;
    assert_eq!(status, "waiting_approval", "{class:?} {message:?}");

    let pushed = a.pushed();
    assert_eq!(pushed.len(), 1, "one commit");
    assert_eq!(pushed[0].parent, BASE_SHA);
    let message = &pushed[0].message;
    assert!(
        message.contains(&format!("\nConveyor-Run: {run}\n")),
        "{message}"
    );
    assert!(
        message
            .ends_with("\nSigned-off-by: conveyor-app <7+conveyor-app@users.noreply.github.com>\n"),
        "{message}"
    );
    let commit = &a.calls("commits_create_file_changes")[0];
    assert_eq!(
        commit["branch"],
        json!(format!("wp/{}-1d8b9fcb-delivery", a.h.project_key))
    );
    assert_eq!(
        commit["changes"],
        json!([{
            "path": "src/two.rs",
            "encoding": "base64",
            "content": base64::engine::general_purpose::STANDARD.encode("pub fn two() -> u8 { 2 }\n"),
        }])
    );

    // Lint, test and analysis judged the revision the agent left, before the push.
    let jobs = a.calls("job");
    let kinds: Vec<&str> = jobs.iter().filter_map(|job| job["kind"].as_str()).collect();
    assert_eq!(kinds, ["test", "format", "lint", "test", "analyze"]);
    assert_eq!(
        jobs[0]["input"]["source"]["revision"],
        json!(1),
        "the tests are counted before the agent writes"
    );
    for job in &jobs[1..] {
        assert_eq!(job["input"]["source"]["revision"], json!(2), "{job}");
    }
    assert_eq!(
        jobs[4]["input"]["analyze"]["scope"]["include"],
        json!(["src/two.rs"])
    );

    // The chain ran its own check and test over the pushed commit, and a person decides next.
    assert_eq!(a.h.stub.calls_to("/api/jobs").len(), 2);
    assert_eq!(a.h.stub.github_ops("pulls_create"), 1);
    let body = a.pull_request_body();
    for said in [
        "Tests before the change: 3 ran, 0 skipped",
        "Tests after it: 4 ran, 0 skipped",
        "The independent proof is this repository's own CI",
    ] {
        assert!(body.contains(said), "{said:?} is not in {body}");
    }
    assert!(!body.contains("Build files"), "{body}");
    assert_eq!(a.closed_workspaces(), 1);

    a.h.approve(run, "development_projects.review").await;
    a.h.execute(run).await.expect("run.execute");
    a.h.approve(run, "development_projects.merge_gate").await;
    a.h.execute(run).await.expect("run.execute");
    assert_eq!(a.h.run_row(run).await.0, "succeeded");
    assert_eq!(a.pushed().len(), 1, "later dispatches push nothing");
    assert_eq!(a.stub.world().prompts.len(), 3, "and buy no model call");
    let steps = a.h.steps(run).await;
    assert_eq!(steps.last().expect("a step").1, "delivery.receipt");
}

/// @verify=AUTHOR.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failing_tests_never_reach_the_written_state() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.verdicts("test", &["failed", "failed", "failed"]);
    for round in 0..3 {
        a.script([write("src/lib.rs", &format!("broken {round}\n")), done()]);
    }
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_authoring_exhausted").await;
    assert_eq!(
        a.calls("job").len(),
        13,
        "the count before the change, then three rounds of four jobs"
    );
    let prompts = a.stub.world().prompts.clone();
    assert_eq!(prompts.len(), 6, "the budget is three rounds");
    assert!(
        prompts[2]["messages"]
            .to_string()
            .contains("assertion failed at src/lib.rs"),
        "the second round reads the first round's report"
    );

    // A job that ran no test is not a pass either.
    let run = {
        a.stub.world().tests = 0;
        for _ in 0..3 {
            a.script([write("src/lib.rs", "untested\n"), done()]);
        }
        a.start().await
    };
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_authoring_exhausted").await;
}

/// @verify=AUTHOR.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_without_authoring_grants_runs_the_chain_unchanged() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    // The lane already holds the operator's commit.
    a.stub.world().lane[0].sha = HEAD_SHA.to_owned();
    let run = a.start_with(delivery_grants()).await;
    a.h.execute(run).await.expect("run.execute");
    assert_eq!(a.h.run_row(run).await.0, "waiting_approval");
    let positions: Vec<i32> = a.h.steps(run).await.iter().map(|row| row.0).collect();
    assert_eq!(positions, (1..=10).collect::<Vec<_>>());
    assert!(a.stub.world().prompts.is_empty(), "no model call");
    assert!(a.pushed().is_empty());
    assert_eq!(a.closed_workspaces(), 0);
}

/// @verify=AUTHOR.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_half_granted_release_is_refused_before_any_call() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    let mut grants = authoring_grants();
    grants
        .as_array_mut()
        .expect("the grants")
        .retain(|grant| grant["op"] != json!("coding.workspace_delete"));
    let run = a.start_with(grants).await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_grant_missing").await;
    assert!(a.stub.world().calls.is_empty());
}

/// @verify=AUTHOR.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_push_is_limited_to_the_package_branch_and_paths() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;

    // A file that decides how the repository is checked.
    a.script([write(".github/workflows/ci.yml", "on: push\n"), done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_change_refused").await;
    assert_eq!(a.calls("job").len(), 1, "it is not even tested");

    // A file the gateway cannot push faithfully.
    a.stub.world().executable = true;
    a.script([write("run.sh", "true\n"), done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_change_refused").await;
    a.stub.world().executable = false;

    // Somebody else pushed while the checks ran: their commit is neither replaced nor adopted.
    a.stub.world().foreign_push = true;
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_head_moved").await;

    // A development project whose lane is not a work-package branch.
    for lane in ["main", "project/OTHER", "wp/OTHER-1d8b9fcb-delivery"] {
        sqlx::query("UPDATE development_project SET lane = $2 WHERE tenant_id = $1")
            .bind(a.h.seeded.tenant_id)
            .bind(lane)
            .execute(&a.h.pg.super_pool)
            .await
            .expect("move the lane");
        let run = a.start().await;
        a.h.execute(run).await.expect("run.execute");
        a.assert_stopped(run, "delivery_lane_refused").await;
    }
}

/// @verify=AUTHOR.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_agent_is_pinned_to_its_own_workspace() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.script([
        // Another workspace's id, and tools it was never offered.
        call(
            "coding_workspace_read",
            json!({"id": "somebody-elses", "path": "README.md"}),
        ),
        call(
            "github_commits_create_file_changes",
            json!({"branch": "main"}),
        ),
        call("approvals.decide", json!({"decision": "approve"})),
        write("src/two.rs", "two\n"),
        done(),
    ]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    assert_eq!(a.h.run_row(run).await.0, "waiting_approval");

    assert_eq!(a.calls("read")[0]["id"], json!("ws-0"));
    let prompts = a.stub.world().prompts.clone();
    let mut offered = Vec::new();
    for tool in prompts[0]["tools"].as_array().expect("the tools") {
        let function = &tool["function"];
        offered.push(function["name"].as_str().expect("a name").to_owned());
        assert!(
            function["parameters"]["properties"].get("id").is_none(),
            "the model is not asked for the workspace: {function}"
        );
    }
    offered.sort();
    assert_eq!(offered, AGENT_TOOLS);
    let last = prompts.last().expect("a prompt").to_string();
    assert_eq!(last.matches("action-not-found").count(), 2, "{last}");
    assert!(
        !last.contains("test-delivery-token"),
        "no credential reaches the model"
    );
}

/// @verify=AUTHOR.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unclear_package_asks_a_person_and_uses_the_answer() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    // It had already edited something when it found the gap.
    a.script([
        write("src/two.rs", "a guess\n"),
        question("Should the total include tax?"),
    ]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    assert_eq!(a.h.run_row(run).await.0, "waiting_approval");
    assert!(a.pushed().is_empty(), "a guess is not pushed");
    assert_eq!(a.calls("job").len(), 1, "nor checked");
    assert_eq!(
        a.closed_workspaces(),
        1,
        "nothing stays open while a person thinks"
    );
    let (id, _) =
        a.h.gate_approval(run, QUESTION_GATE)
            .await
            .expect("the question");
    let shown: String =
        sqlx::query_scalar("SELECT meta->>'description' FROM approval WHERE id = $1")
            .bind(Uuid::parse_str(&id).expect("an id"))
            .fetch_one(&a.h.pg.super_pool)
            .await
            .expect("the question's text");
    assert_eq!(shown, "Should the total include tax?");

    let empty = a.answer(run, " ").await.expect_err("an empty answer");
    assert!((400..500).contains(&empty.status), "{}", empty.detail);
    a.answer(run, "Yes, always include tax.")
        .await
        .expect("the answer");

    a.script([write("src/two.rs", "with tax\n"), done()]);
    a.h.execute(run).await.expect("run.execute");
    let (status, class) = a.h.run_row(run).await;
    assert_eq!(status, "waiting_approval", "{class:?}");
    let prompts = a.stub.world().prompts.clone();
    assert!(
        prompts[2]["messages"]
            .to_string()
            .contains("Yes, always include tax."),
        "the answer reaches the agent"
    );
    assert_eq!(a.pushed().len(), 1);
    assert_eq!(a.closed_workspaces(), 2, "the second try starts clean");
    assert!(
        a.h.gate_approval(run, "development_projects.review")
            .await
            .is_some(),
        "the chain follows"
    );
}

/// @verify=AUTHOR.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_writing_agent_cannot_approve_its_own_work() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    let (id, status) =
        a.h.gate_approval(run, "development_projects.review")
            .await
            .expect("the review gate");
    assert_eq!(status, "pending");
    let refusal =
        a.h.decide(a.principal, &id, "approve")
            .await
            .expect_err("the author cannot approve");
    assert_eq!(refusal.status, 409, "{}: {}", refusal.code, refusal.detail);
    assert!(
        refusal
            .detail
            .contains("the requester cannot decide their own gate"),
        "refused because the agent wrote the change: {}",
        refusal.detail
    );
    assert_eq!(a.h.run_row(run).await.0, "waiting_approval");

    // An agent with no identity of its own could not be told apart, so it may not write.
    sqlx::query("UPDATE app_user SET status = 'disabled' WHERE id = $1")
        .bind(a.principal)
        .execute(&a.h.pg.super_pool)
        .await
        .expect("retire the principal");
    a.h.decide(a.h.reviewer, &id, "reject")
        .await
        .expect("end the first run");
    let prompts = a.stub.world().prompts.len();
    let second = a.start().await;
    a.h.execute(second).await.expect("run.execute");
    let (_, class) = a.h.run_row(second).await;
    assert_eq!(class.as_deref(), Some("delivery_author_identity_missing"));
    assert_eq!(a.stub.world().prompts.len(), prompts, "no model call");
}

/// @verify=AUTHOR.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lost_push_answer_does_not_push_twice() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.stub.world().lose_push_answer = true;
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    let failure = a.h.execute(run).await.expect_err("the answer was lost");
    assert!(failure.retryable, "{}", failure.detail);
    assert_eq!(a.pushed().len(), 1, "the commit did land");

    a.h.execute(run).await.expect("run.execute");
    let (status, class) = a.h.run_row(run).await;
    assert_eq!(status, "waiting_approval", "{class:?}");
    assert_eq!(a.pushed().len(), 1, "the retry adopts it");
    assert_eq!(a.calls("commits_create_file_changes").len(), 1);
    assert_eq!(
        a.stub.world().prompts.len(),
        2,
        "the agent is not run again"
    );
    assert_eq!(a.calls("job").len(), 5, "nor the checks");
    assert_eq!(a.closed_workspaces(), 1);
}

/// @verify=AUTHOR.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_authoring_workspace_is_closed() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;

    // A person cancels while a job is still running: no executor is left to notice.
    a.verdicts("lint", &["running"]);
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    a.h.expect_deferred(run, "is still running").await;
    assert!(a.stub.world().workspaces[0].open);
    work_package::call(
        &a.h.pg,
        &a.h.seeded,
        work_package::request(a.h.seeded.user_id, "runs.cancel", json!({"id": run})),
    )
    .await
    .expect("runs.cancel");
    a.h.execute(run).await.expect("the job of a cancelled run");
    assert_eq!(a.h.run_row(run).await.0, "cancelled");
    assert_eq!(a.closed_workspaces(), 1);
    assert!(a.pushed().is_empty(), "a cancelled run pushes nothing");

    // A check nobody can pass by editing.
    a.verdicts("analyze", &["cancelled"]);
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_check_unavailable").await;
    assert_eq!(a.closed_workspaces(), 2);

    // Closing twice is harmless.
    a.h.execute(run).await.expect("run.execute");
    assert_eq!(a.calls("delete").len(), 2);
}

/// @verify=AUTHOR.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_push_in_the_last_moment_is_not_overwritten() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.stub.world().race_push = true;
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_not_overwritten(run).await;
    let calls = a.calls("commits_create_file_changes");
    assert_eq!(calls.len(), 1, "it is not tried again");
    assert_eq!(calls[0]["expected_head_sha"], json!(BASE_SHA));
}

/// @verify=AUTHOR.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_service_that_cannot_guard_the_push_is_not_used() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.stub.world().old_service = true;
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_push_unguarded").await;
    assert!(a.stub.world().calls.is_empty(), "no workspace, no job");
    assert!(a.stub.world().prompts.is_empty(), "no model call");

    // It says it can, but its answer does not repeat the head it compared.
    {
        let mut world = a.stub.world();
        world.old_service = false;
        world.unguarded = true;
    }
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    let (_, class) = a.h.run_row(run).await;
    assert_eq!(class.as_deref(), Some("delivery_push_unguarded"));
    assert_eq!(a.h.stub.github_ops("pulls_create"), 0);
    a.closed_workspaces();
}

/// @verify=AUTHOR.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn files_that_decide_the_verdict_are_guarded() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    // Naming them does not help: they decide how the change is checked.
    a.package_says("a change to .cargo/config.toml, scripts/ci/gate.sh and tests")
        .await;
    for path in [
        ".cargo/config.toml",
        ".config/nextest.toml",
        "scripts/ci/gate.sh",
        // Not named by the package.
        "build.rs",
        "Cargo.toml",
        "web/package.json",
        "tests/conftest.py",
        "Makefile",
    ] {
        a.script([write(path, "changed\n"), done()]);
        let run = a.start().await;
        a.h.execute(run).await.expect("run.execute");
        a.assert_stopped(run, "delivery_change_refused").await;
        let message = a.h.run_message(run).await.unwrap_or_default();
        assert!(message.contains(path), "{path}: {message}");
    }

    // A named build file is allowed, and the reviewer is told.
    a.package_says("a new dependency in Cargo.toml.").await;
    a.script([
        write("Cargo.toml", "[package]\nname = \"changed\"\n"),
        done(),
    ]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    let message = a.h.run_message(run).await;
    assert_eq!(a.h.run_row(run).await.0, "waiting_approval", "{message:?}");
    let body = a.pull_request_body();
    assert!(body.contains("Build files changed"), "{body}");
    assert!(body.contains("`Cargo.toml`"), "{body}");
}

/// @verify=AUTHOR.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_that_weakens_the_tests_is_refused() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    let ignored = format!("#[ignore]\n{ONE_TEST}");
    let delete = call(
        "coding_workspace_apply",
        json!({"ops": [{"op": "delete", "path": "tests/one.rs"}]}),
    );
    for edit in [
        delete.clone(),
        write("tests/one.rs", "// nothing left\n"),
        write("tests/one.rs", &ignored),
    ] {
        a.script([edit, done()]);
        let run = a.start().await;
        a.h.execute(run).await.expect("run.execute");
        a.assert_stopped(run, "delivery_tests_weakened").await;
    }

    // Nothing in the text shows it, but fewer tests ran, or more were skipped.
    for (tests, skipped) in [(2, 0), (5, 1)] {
        {
            let mut world = a.stub.world();
            world.tests = tests;
            world.skipped = skipped;
        }
        a.script([write("src/two.rs", "two\n"), done()]);
        let run = a.start().await;
        a.h.execute(run).await.expect("run.execute");
        a.assert_stopped(run, "delivery_tests_weakened").await;
    }

    // The package asks for it, and the pull request shows the counts.
    {
        let mut world = a.stub.world();
        world.tests = 2;
        world.skipped = 0;
    }
    a.package_says("the old test removed @removes-tests").await;
    a.script([delete, done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    let message = a.h.run_message(run).await;
    assert_eq!(a.h.run_row(run).await.0, "waiting_approval", "{message:?}");
    let body = a.pull_request_body();
    for said in [
        "before the change: 3 ran",
        "after it: 2 ran",
        "@removes-tests",
    ] {
        assert!(body.contains(said), "{said:?} is not in {body}");
    }
}

/// @verify=AUTHOR.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_during_the_push_pushes_once() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;

    // The process dies after the commit landed and before its answer arrived.
    a.stub.world().hold = Some("commit landed");
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    tokio::select! {
        ended = a.h.execute(run) => panic!("the push was not held: {ended:?}"),
        () = a.stub.reached.notified() => {}
    }
    a.h.execute(run).await.expect("run.execute");
    let message = a.h.run_message(run).await;
    assert_eq!(a.h.run_row(run).await.0, "waiting_approval", "{message:?}");
    assert_eq!(a.pushed().len(), 1);
    assert_eq!(a.calls("commits_create_file_changes").len(), 1);
    a.closed_workspaces();
}

/// @verify=AUTHOR.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_call_that_is_still_running_is_waited_for() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    for held in ["job:lint", "commits_create_file_changes"] {
        let before = a.calls(held).len();
        a.stub.world().hold = Some(held);
        a.stub.world().lane.truncate(1);
        a.script([write("src/two.rs", "two\n"), done()]);
        let run = a.start().await;
        // A second dispatch meets the first one's call while it is still running.
        let second = async {
            a.stub.reached.notified().await;
            let failure =
                a.h.execute(run)
                    .await
                    .expect_err("the call is still running");
            assert!(failure.deferred, "{held}: {}", failure.detail);
            assert_eq!(a.h.run_row(run).await.0, "running", "{held}");
            a.stub.release.notify_one();
        };
        let (first, ()) = tokio::join!(a.h.execute(run), second);
        first.unwrap_or_else(|failure| panic!("{held}: {}", failure.detail));
        let message = a.h.run_message(run).await;
        assert_eq!(
            a.h.run_row(run).await.0,
            "waiting_approval",
            "{held}: {message:?}"
        );
        assert_eq!(a.pushed().len(), 1, "{held}");
        if held.starts_with("commits") {
            assert_eq!(a.calls(held).len(), before + 1, "one commit call");
        }
        a.closed_workspaces();
        a.reject_review(run).await;
    }
}

/// @verify=AUTHOR.14
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_job_whose_report_disagrees_with_its_status_is_not_a_pass() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    for (kind, report) in [
        (
            "test",
            json!({"tests": [{"total": 9, "failed": 1, "skipped": 0}]}),
        ),
        (
            "test",
            json!({"checks": [{"name": "nextest", "status": "passed", "exit_code": 101}]}),
        ),
        (
            "lint",
            json!({"checks": [{"name": "clippy", "status": "failed", "exit_code": 0}]}),
        ),
        ("lint", json!({"checks": []})),
    ] {
        a.stub.world().reports = BTreeMap::from([(kind.to_owned(), report.clone())]);
        for _ in 0..3 {
            a.script([write("src/two.rs", "two\n"), done()]);
        }
        let run = a.start().await;
        a.h.execute(run).await.expect("run.execute");
        a.assert_stopped(run, "delivery_authoring_exhausted").await;
        let message = a.h.run_message(run).await.unwrap_or_default();
        assert!(
            message.contains("the job says succeeded"),
            "{report}: {message}"
        );
    }
}

/// @verify=AUTHOR.15
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_repositorys_own_toolchain_is_used_and_formatting_costs_no_round() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    {
        let mut world = a.stub.world();
        world.base.remove("Cargo.toml");
        world
            .base
            .insert("pyproject.toml".to_owned(), "[project]\n".to_owned());
        world.reports.insert(
            "format".to_owned(),
            json!({"files": [
                {"path": "src/two.py", "encoding": "gzip+base64", "data": "dHdv"},
                // Not part of the change, so not taken over.
                {"path": "README.md", "encoding": "gzip+base64", "data": "bm8="},
            ]}),
        );
        world.reports.insert(
            "analyze".to_owned(),
            json!({"checks": [
                {"name": "analysis:structure", "status": "unavailable"},
                {"name": "analysis:complexity", "status": "passed"},
                {"name": "analysis:duplication", "status": "unavailable"},
            ]}),
        );
    }
    a.verdicts("analyze", &["unsupported"]);
    a.script([write("src/two.py", "two\n"), done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    let message = a.h.run_message(run).await;
    assert_eq!(a.h.run_row(run).await.0, "waiting_approval", "{message:?}");
    assert_eq!(a.stub.world().prompts.len(), 2, "one round");

    let jobs = a.calls("job");
    for job in jobs.iter().chain(&a.h.stub.calls_to("/api/jobs")) {
        assert_eq!(job["input"]["profile"], json!("python"), "{job}");
    }
    let order: Vec<(&str, i64)> = jobs
        .iter()
        .map(|job| {
            (
                job["kind"].as_str().unwrap_or_default(),
                job["input"]["source"]["revision"].as_i64().unwrap_or(0),
            )
        })
        .collect();
    assert_eq!(
        order,
        [
            ("test", 1),
            ("format", 2),
            ("lint", 3),
            ("test", 3),
            ("analyze", 3)
        ],
        "the checks judge the formatted files"
    );
    let pushed = &a.calls("commits_create_file_changes")[0]["changes"];
    assert_eq!(pushed.as_array().map(Vec::len), Some(1), "{pushed}");
    assert_eq!(
        pushed[0]["content"],
        json!(base64::engine::general_purpose::STANDARD.encode("formatted \"dHdv\"\n"))
    );
    let body = a.pull_request_body();
    assert!(
        body.contains("Not supported here, so not analysed: structure, duplication"),
        "{body}"
    );
}

/// @verify=AUTHOR.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_spending_limit_cannot_be_passed() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    // One answer may cost 8.192 USD. The first costs 1 of the 9; the next might pass the limit.
    a.price("0", "1000").await;
    a.stub.world().completion_tokens = 1000;
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start_limited(authoring_grants(), 9).await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_budget_reached").await;
    let prompts = a.stub.world().prompts.clone();
    assert_eq!(prompts.len(), 1);
    assert_eq!(prompts[0]["max_tokens"], json!(8192));

    // The model that answered is not the one that was asked, and has no price.
    a.stub.world().replies.clear();
    a.stub.world().served = Some("somebody/else".to_owned());
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_model_unpriced").await;
    assert_eq!(a.stub.world().prompts.len(), 2, "one call showed it");

    // The model that is asked has no price.
    sqlx::query("DELETE FROM commercial_price WHERE model = 'router/medium'")
        .execute(&a.h.pg.super_pool)
        .await
        .expect("no price");
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_model_unpriced").await;
    assert_eq!(a.stub.world().prompts.len(), 2, "no call");
}

/// @verify=AUTHOR.17
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_agent_may_approve_when_the_tenant_says_so() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    let mut tx = store::begin_scoped(&a.h.pg.owner, a.h.seeded.tenant)
        .await
        .expect("scope");
    let checker = store::identity::ensure_agent_principal_tx(&mut tx, a.h.seeded.tenant, "checker")
        .await
        .expect("the checking agent's principal");
    for gate in [
        "development_projects.review",
        "development_projects.merge_gate",
    ] {
        sqlx::query(
            "INSERT INTO approval_policy
                 (tenant_id, action, approval, self_approval, approver_kind)
             VALUES ($1, $2, 'required', 'forbidden', 'agent')
             ON CONFLICT (tenant_id, action) DO UPDATE SET approver_kind = 'agent'",
        )
        .bind(a.h.seeded.tenant_id)
        .bind(gate)
        .execute(&mut *tx)
        .await
        .expect("the tenant's setting");
    }
    tx.commit().await.expect("commit");

    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    for gate in [
        "development_projects.review",
        "development_projects.merge_gate",
    ] {
        a.h.execute(run).await.expect("run.execute");
        let (id, status) = a.h.gate_approval(run, gate).await.expect("the gate");
        assert_eq!(status, "pending", "{gate}");
        let refusal = a
            .decide_as_agent(a.principal, &id)
            .await
            .expect_err("the writer decides nothing about its own work");
        assert!(
            refusal
                .detail
                .contains("the requester cannot decide their own gate"),
            "{gate}: {}",
            refusal.detail
        );
        a.decide_as_agent(checker, &id)
            .await
            .unwrap_or_else(|error| panic!("{gate}: {}: {}", error.code, error.detail));
    }
    a.h.execute(run).await.expect("run.execute");
    assert_eq!(a.h.run_row(run).await.0, "succeeded");
}

/// @verify=AUTHOR.18
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_push_says_why_without_the_services_answer() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    for (status, message, shown) in [
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            "The branch is protected",
            "github_api_error: The branch is protected",
        ),
        // The same status as a moved head, but the head did not move.
        (
            StatusCode::CONFLICT,
            "Not now, says http://git.internal:3000/x",
            "github_api_error: Not now, says […]",
        ),
        (
            StatusCode::FORBIDDEN,
            "CODING_OUTPUT_REPOS forbids it",
            "github_api_error",
        ),
    ] {
        a.stub.world().refuse_push = Some((
            status,
            json!({"error": {"code": "github_api_error", "message": message}}),
        ));
        a.script([write("src/two.rs", "two\n"), done()]);
        let run = a.start().await;
        a.h.execute(run).await.expect("run.execute");
        let (state, class) = a.h.run_row(run).await;
        let said = a.h.run_message(run).await.unwrap_or_default();
        assert_eq!(
            (state.as_str(), class.as_deref()),
            ("failed", Some("delivery_action_refused")),
            "{said}"
        );
        assert!(said.contains(shown), "{said}");
        assert!(!said.contains("internal:3000"), "{said}");
        assert!(!said.contains("CODING_OUTPUT_REPOS"), "{said}");
        assert!(a.pushed().is_empty());
        a.closed_workspaces();
    }
}
