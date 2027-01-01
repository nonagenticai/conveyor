//! The authoring phase of a delivery run (`docs/plans/delivery-authoring-step.md`, conveyor#4713):
//! conveyor's own agent writes the change, and the existing chain takes over.
//!
//! The coding service, GitHub and the model are one local stub that keeps real state: workspaces
//! hold files and revisions, and the lane holds commits. Requests this phase does not make go to
//! the handlers of `delivery_executor.rs`, so the chain is judged by the stub it already had.

use crate::delivery_executor::*;
use crate::support;
use crate::support::work_package;

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use base64::Engine as _;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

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

const ONE_TEST: &str = "#[test]\nfn one() {\n    assert_eq!(scratch::one(), 1);\n}\n";
/// What the service says when it can refuse a commit on a moved head.
const GUARDED_PUSH: &str = "commits_create_file_changes.expected_head_sha";

#[derive(Clone)]
struct Commit {
    sha: String,
    parent: String,
    message: String,
    /// The files at this commit; the lane's first files when nobody said.
    files: Option<BTreeMap<String, String>>,
}

struct Workspace {
    name: String,
    base: String,
    base_files: BTreeMap<String, String>,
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
    /// Answer this many model calls with 502: nobody learns what they cost.
    lose_model_answers: u32,
    /// What the failing check's log says.
    log: String,
}

impl World {
    fn head(&self) -> &Commit {
        self.lane.last().expect("the lane")
    }

    fn files_of(&self, commit: &Commit) -> BTreeMap<String, String> {
        commit.files.clone().unwrap_or_else(|| self.base.clone())
    }

    /// Somebody else commits to the lane.
    fn foreign_commit(&mut self) {
        self.lane.push(Commit {
            sha: OTHER_SHA.to_owned(),
            parent: BASE_SHA.to_owned(),
            message: "somebody else".to_owned(),
            files: None,
        });
    }
}

/// One file's change as a unified diff shows it: the lines both sides share, then the rest.
fn file_diff(path: &str, before: Option<&String>, after: Option<&String>) -> String {
    let old: Vec<&str> = before
        .map(|text| text.lines().collect())
        .unwrap_or_default();
    let new: Vec<&str> = after.map(|text| text.lines().collect()).unwrap_or_default();
    let same = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let end = old[same..]
        .iter()
        .rev()
        .zip(new[same..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let from = before.map_or("/dev/null".to_owned(), |_| format!("a/{path}"));
    let to = after.map_or("/dev/null".to_owned(), |_| format!("b/{path}"));
    let mut lines = vec![
        format!("--- {from}"),
        format!("+++ {to}"),
        format!("@@ -1,{} +1,{} @@", old.len(), new.len()),
    ];
    lines.extend(old[..same].iter().map(|line| format!(" {line}")));
    let (removed, kept) = old[same..].split_at(old.len() - same - end);
    lines.extend(removed.iter().map(|line| format!("-{line}")));
    let added = &new[same..new.len() - end];
    lines.extend(added.iter().map(|line| format!("+{line}")));
    lines.extend(kept.iter().map(|line| format!(" {line}")));
    lines.join("\n") + "\n"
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
    // A commit of the lane by its sha, or the lane's head by its name.
    let commit = world
        .lane
        .iter()
        .find(|commit| body["from"]["ref"] == commit.sha)
        .unwrap_or_else(|| world.head());
    let base = commit.sha.clone();
    let files = world.files_of(commit);
    let id = format!("ws-{}", world.workspaces.len());
    world.workspaces.push(Workspace {
        name: body["name"].as_str().unwrap_or_default().to_owned(),
        base: base.clone(),
        base_files: files.clone(),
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
            let base = &space.base_files;
            let mut paths: Vec<&String> = base.keys().chain(space.files.keys()).collect();
            paths.sort();
            paths.dedup();
            let diff: String = paths
                .into_iter()
                .filter(|path| base.get(*path) != space.files.get(*path))
                .map(|path| file_diff(path, base.get(path), space.files.get(path)))
                .collect();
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
        world.foreign_commit();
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
    if op == "pulls_update" {
        stub.world().calls.push((op, body.clone()));
        let mut pull = stub.parent.github.lock().expect("github");
        pull.opened.as_mut().expect("an open pull request")["body"] = body["body"].clone();
        return ok(json!({"number": body["pull_number"], "state": "open"}));
    }
    if op == "actions_runs_logs" {
        let log = stub.world().log.clone();
        stub.world().calls.push((op, body.clone()));
        let archive = conveyor_zipstore::archive(&[("0_checks.txt", log.as_bytes())])
            .expect("the log archive");
        return ok(json!({
            "repo": body["repo"],
            "run_id": body["run_id"],
            "encoding": "base64",
            "content_type": "application/zip",
            "bytes": archive.len(),
            "content": base64::engine::general_purpose::STANDARD.encode(archive),
        }));
    }
    if op.starts_with("pulls_") {
        // GitHub has one open pull request per branch.
        if op == "pulls_create" && stub.parent.github.lock().expect("github").opened.is_some() {
            *stub.parent.pulls_create_conflict.lock().expect("conflict") = true;
        }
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
                world.foreign_commit();
            }
            let head = world.lane.last().expect("the lane").sha.clone();
            if !world.unguarded && body["expected_head_sha"] != json!(head) {
                return (
                    StatusCode::CONFLICT,
                    axum::Json(json!({
                        "error": {"code": "head_moved", "message": "moved", "head_sha": head},
                    })),
                );
            }
            let mut files = world.files_of(world.head());
            for change in body["changes"].as_array().into_iter().flatten() {
                let path = change["path"].as_str().unwrap_or_default().to_owned();
                if change["delete"] == json!(true) {
                    files.remove(&path);
                } else {
                    let content = base64::engine::general_purpose::STANDARD
                        .decode(change["content"].as_str().unwrap_or_default())
                        .expect("base64 content");
                    files.insert(path, String::from_utf8(content).expect("text"));
                }
            }
            let sha = match world.lane.len() {
                1 => HEAD_SHA.to_owned(),
                later => format!("{later:0>40}"),
            };
            let commit = Commit {
                sha: sha.clone(),
                parent: world.head().sha.clone(),
                message: body["message"].as_str().unwrap_or_default().to_owned(),
                files: Some(files),
            };
            {
                // The pull request follows the branch, and its checks pass unless a test says so.
                let mut pull = stub.parent.github.lock().expect("github");
                pull.head_sha.clone_from(&sha);
                pull.checks.entry(sha.clone()).or_insert_with(|| {
                    vec![check(501, "checks", &sha, "completed", Some("success"))]
                });
            }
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
    stub.world().prompts.push(body);
    stub.hold("model").await;
    let mut world = stub.world();
    if world.lose_model_answers > 0 {
        world.lose_model_answers -= 1;
        return (
            StatusCode::BAD_GATEWAY,
            axum::Json(json!({"error": "lost"})),
        );
    }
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
        ("github.actions_runs_logs", "read"),
        ("github.pulls_update", "write"),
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
                files: None,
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

    /// Add `count` scenarios of about 400 characters to the package's feature.
    async fn package_grows(&self, count: usize) {
        let scenarios: String = (0..count)
            .map(|n| {
                format!(
                    "\n  @verify=LONG.{n}\n  Scenario: the \"total\" of invoice {n} is right\n    \
                     Given an invoice with three lines, two tax rates and a discount that holds \
                     for the second line only, entered by a person who may not approve it\n    \
                     When the invoice is sent and the customer pays a part of it\n    Then the \
                     total, the tax per rate and the open amount are shown, the ledger has one \
                     entry per line, and nothing else changed\n"
                )
            })
            .collect();
        let changed = sqlx::query(
            "UPDATE work_package_spec SET feature = feature || $2 WHERE tenant_id = $1",
        )
        .bind(self.h.seeded.tenant_id)
        .bind(scenarios)
        .execute(&self.h.pg.super_pool)
        .await
        .expect("lengthen the package");
        assert_eq!(changed.rows_affected(), 1);
    }

    /// What the open pull request says now.
    fn pull_request_body(&self) -> String {
        let pull = self.h.stub.state.github.lock().expect("github");
        let opened = pull.opened.as_ref().expect("the pull request");
        opened["body"].as_str().expect("its body").to_owned()
    }

    /// The reviewer rejects the run's change and says why.
    async fn reject(&self, run: Uuid, note: &str) {
        let (id, status) = self
            .h
            .gate_approval(run, "development_projects.review")
            .await
            .expect("the review gate");
        assert_eq!(status, "pending");
        work_package::call(
            &self.h.pg,
            &self.h.seeded,
            work_package::request(
                self.h.reviewer,
                "approvals.decide",
                json!({"approval_id": id, "decision": "reject", "note": note}),
            ),
        )
        .await
        .expect("the reviewer rejects the change");
    }

    /// The worker's handler for a run that ended without its result.
    async fn err_card(
        &self,
        run: Uuid,
    ) -> Result<conveyor_actions::board::pull::ErrCardOutcome, conveyor_actions::ActionError> {
        conveyor_actions::board::pull::err_card(
            &self.h.pg.runtime,
            APP_KEY,
            self.h.seeded.tenant,
            run,
        )
        .await
    }

    /// How often the queue may try the handler for `run`; `None` when it was never queued.
    async fn queued(&self, run: Uuid) -> Option<i32> {
        sqlx::query_scalar(
            "SELECT max_attempts FROM job
              WHERE tenant_id = $1 AND kind = 'err.card' AND dedupe_key = $2",
        )
        .bind(self.h.seeded.tenant_id)
        .bind(format!("err.card:{run}"))
        .fetch_optional(&self.h.pg.super_pool)
        .await
        .expect("the err.card job")
    }

    /// The runs of the package's card, oldest first.
    async fn runs(&self) -> Vec<Uuid> {
        sqlx::query_scalar(
            "SELECT id FROM run WHERE tenant_id = $1 AND card_id = $2 ORDER BY created_at, id",
        )
        .bind(self.h.seeded.tenant_id)
        .bind(Uuid::parse_str(&self.h.card).expect("a card id"))
        .fetch_all(&self.h.pg.super_pool)
        .await
        .expect("the card's runs")
    }

    /// The run that conveyor itself started because `run` ended with a finding.
    async fn rework(&self, run: Uuid) -> Uuid {
        assert!(self.queued(run).await.is_some(), "nobody is told of {run}");
        self.err_card(run).await.expect("err.card");
        let next = *self.runs().await.last().expect("a run");
        assert_ne!(next, run, "no rework was started");
        next
    }

    async fn comments(&self) -> String {
        let bodies: Vec<String> = sqlx::query_scalar(
            "SELECT body FROM comment WHERE tenant_id = $1 AND card_id = $2
              ORDER BY created_at, id",
        )
        .bind(self.h.seeded.tenant_id)
        .bind(Uuid::parse_str(&self.h.card).expect("a card id"))
        .fetch_all(&self.h.pg.super_pool)
        .await
        .expect("the card's comments");
        bodies.join("\n")
    }

    /// Give the tenant the coach that failed runs are handed to.
    async fn publish_coach(&self) -> support::Running {
        let export = store::seed::catalogue_export().expect("the catalogue export");
        let coach: Vec<_> = export
            .card_types
            .into_iter()
            .filter(|card_type| card_type.code == "coach")
            .collect();
        let mut tx = store::begin_scoped(&self.h.pg.owner, self.h.seeded.tenant)
            .await
            .expect("scope");
        store::catalogue::import_card_types_tx(&mut tx, self.h.seeded.tenant, &coach)
            .await
            .expect("the coach card type");
        tx.commit().await.expect("commit");
        let running = support::Running::start(&self.h.pg).await;
        let sop = support::publish_sop(&running, "coach.test").await;
        let (status, created) = running
            .invoke(
                "processes.create",
                "dev:alice",
                json!({
                    "key": conveyor_actions::board::pull::COACH_ERROR_PROCESS,
                    "title": "Coach",
                    "steps": [{
                        "action": "cards.get",
                        "procedure_id": sop,
                        "input_template": {"id": "{{card.id}}"},
                    }],
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{created}");
        let (status, published) = running
            .invoke(
                "processes.publish",
                "dev:alice",
                json!({"process_id": created["output"]["id"]}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{published}");
        running
    }

    async fn coach_cards(&self) -> i64 {
        sqlx::query_scalar(
            "SELECT count(*) FROM card c
               JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
              WHERE c.tenant_id = $1 AND t.code = 'coach'",
        )
        .bind(self.h.seeded.tenant_id)
        .fetch_one(&self.h.pg.super_pool)
        .await
        .expect("the coach cards")
    }

    /// A run that takes the agent's change back, with the settings of `like`.
    async fn start_undo(&self, like: Uuid) -> Uuid {
        let binding: Uuid = sqlx::query_scalar("SELECT job_binding_id FROM run WHERE id = $1")
            .bind(like)
            .fetch_one(&self.h.pg.super_pool)
            .await
            .expect("the run's binding");
        let created = work_package::call(
            &self.h.pg,
            &self.h.seeded,
            work_package::request(
                self.h.seeded.user_id,
                "runs.create",
                json!({
                    "card_id": self.h.card,
                    "job_binding_id": binding,
                    "scenario_keys": ["one-spec-per-card"],
                    "inputs": {"delivery": {"undo": true}},
                }),
            ),
        )
        .await
        .expect("runs.create");
        assert_eq!(created.status, 201, "{}", created.body);
        let id = work_package::text(work_package::output(&created.body), "id");
        Uuid::parse_str(&id).expect("a run id")
    }

    /// Run until the review gate opens.
    async fn reaches_review(&self, run: Uuid) {
        self.h.execute(run).await.expect("run.execute");
        let (status, class) = self.h.run_row(run).await;
        let message = self.h.run_message(run).await;
        assert_eq!(status, "waiting_approval", "{class:?} {message:?}");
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
        request.authority = conveyor_actions::Authority::Channel(
            conveyor_auth::ChannelAuthority::new("mcp", None, Default::default()),
        );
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
    /// Of each workspace the writing opened, whether it is still open.
    fn still_open(&self) -> Vec<bool> {
        self.stub
            .world()
            .workspaces
            .iter()
            .filter(|space| space.name.starts_with("author-"))
            .map(|space| space.open)
            .collect()
    }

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

/// The most characters of messages and tools one model call may carry, and the part of them that a
/// round's first call leaves for the work.
const PROMPT_LIMIT: usize = 60_000;
const WORK_ROOM: usize = 10_000;

/// The characters of the messages and tools that were really sent.
fn prompt_size(sent: &Value) -> usize {
    ["messages", "tools"]
        .iter()
        .flat_map(|member| sent[*member].as_array().into_iter().flatten())
        .map(|part| part.to_string().chars().count())
        .sum()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_first_prompt_of_a_long_package_leaves_room_for_the_work() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.package_grows(33).await;
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    a.reaches_review(run).await;
    let first = a.stub.world().prompts[0].clone();
    let tools = first["tools"].as_array().expect("the tools").len();
    assert_eq!(tools, 6, "the real coding tools");
    assert!(first["messages"].to_string().contains("LONG.32"));
    let size = prompt_size(&first);
    let tools = json!({"tools": first["tools"]});
    println!("first prompt: {size}, its tools: {}", prompt_size(&tools));
    assert!(size <= PROMPT_LIMIT - WORK_ROOM, "{size}");
}

/// @verify=AUTHOR.34
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_last_round_of_a_long_package_fits_and_keeps_what_matters() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.package_grows(33).await;
    let noise = |lines: usize| "   Compiling \"some\\crate\" v0.1.0\n".repeat(lines);
    // The first version is red at GitHub, with a long log.
    a.h.stub
        .set_checks(HEAD_SHA, vec![required("completed", Some("failure"))]);
    a.stub.world().log = format!(
        "{}error: first of the log\n{}error: last of the log\n",
        noise(200),
        "error: \"one\\more\"\n".repeat(400)
    );
    a.script([write("src/two.rs", "wrong\n"), done()]);
    let first = a.start().await;
    a.h.execute(first).await.expect("run.execute");
    let second = a.rework(first).await;

    // The rework asks a question, and all three of its rounds fail with long reports.
    for kind in ["lint", "test", "analyze"] {
        a.verdicts(kind, &["failed"; 3]);
        let tail = format!(
            "{}error: first of {kind}\n{}error: last of {kind}",
            noise(60),
            noise(300)
        );
        let report = json!({"checks": [{"name": kind, "status": "failed", "output_tail": tail}]});
        a.stub.world().reports.insert(kind.to_owned(), report);
    }
    a.script([question("Which rate comes first?")]);
    for round in 0..3 {
        a.script([
            write("src/two.rs", &format!("still wrong {round}\n")),
            done(),
        ]);
    }
    a.h.execute(second).await.expect("run.execute");
    let answer = "The \"low\" rate comes first. ".repeat(70);
    a.answer(second, &answer).await.expect("the answer");
    a.h.execute(second).await.expect("run.execute");
    let (_, class) = a.h.run_row(second).await;
    let message = a.h.run_message(second).await;
    assert_eq!(
        class.as_deref(),
        Some("delivery_authoring_exhausted"),
        "{message:?}"
    );

    let prompts = a.stub.world().prompts.clone();
    assert_eq!(prompts.len(), 2 + 1 + 6, "no round ended early");
    for sent in &prompts {
        let size = prompt_size(sent);
        println!("prompt: {size}");
        assert!(size <= PROMPT_LIMIT, "{size}");
    }
    let last = &prompts[prompts.len() - 2];
    let size = prompt_size(last);
    assert!(size <= PROMPT_LIMIT - WORK_ROOM, "{size}");
    let text = last["messages"].to_string();
    for needed in [
        "LONG.32",
        " rate comes first. The",
        "error: first of the log",
        "error: last of the log",
        "error: first of lint",
        "error: last of lint",
        "error: first of test",
        "error: last of test",
        "error: first of analyze",
        "error: last of analyze",
        "left out here",
    ] {
        assert!(text.contains(needed), "{needed} is not in the last round");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_package_that_does_not_fit_stops_before_the_first_paid_call() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.package_grows(150).await;
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_prompt_too_long").await;
    assert!(a.stub.world().prompts.is_empty(), "no model call");
    let message = a.h.run_message(run).await.expect("the reason");
    assert!(message.contains("split the work package"), "{message}");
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
    a.script([write("src/run.rs", "true\n"), done()]);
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

    // The writing ends well, or with a question: no later dispatch has to clean up after it.
    let mut left_open = Vec::new();
    for (ending, reply) in [
        ("success", done()),
        ("a question", question("Which of the two?")),
    ] {
        let a = author().await;
        a.script([write("src/two.rs", "two\n"), reply]);
        let run = a.start().await;
        a.reaches_review(run).await;
        let asked = a.h.gate_approval(run, QUESTION_GATE).await.is_some();
        assert_eq!(asked, ending == "a question", "{ending}");
        let open = a.still_open();
        assert_eq!(open.len(), 1, "{ending}: one workspace was opened");
        if open[0] {
            left_open.push(ending);
        }
    }
    assert!(left_open.is_empty(), "left open after: {left_open:?}");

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
    a.package_says(
        "a change to .cargo/config.toml, scripts/ci/gate.sh, .github/workflows/ci.yml, \
         CLAUDE.md, AGENTS.md, .mcp.json, .claude/settings.json and tests",
    )
    .await;
    for path in [
        ".github/workflows/ci.yml",
        ".cargo/config.toml",
        ".config/nextest.toml",
        "scripts/ci/gate.sh",
        // What an agent is told and may do.
        "CLAUDE.md",
        "AGENTS.md",
        ".mcp.json",
        ".claude/settings.json",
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
    a.package_says("the old test removed @removes-tests because one() goes away")
        .await;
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
    for held in ["job:lint", "commits_create_file_changes"] {
        let a = author().await;
        a.stub.world().hold = Some(held);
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
            assert_eq!(a.calls(held).len(), 1, "one commit call");
        }
        a.closed_workspaces();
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

/// @verify=AUTHOR.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_model_call_without_a_known_cost_counts_at_its_highest() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    // One answer may cost 8.192 USD and costs 1. The first answer is lost: 8.192 + 1 + 8.192 does
    // not fit in 17, which 1 + 8.192 would.
    a.price("0", "1000").await;
    a.stub.world().completion_tokens = 1000;
    a.stub.world().lose_model_answers = 1;
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start_limited(authoring_grants(), 17).await;
    let failure = a.h.execute(run).await.expect_err("the answer was lost");
    assert!(failure.retryable, "{}", failure.detail);
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_budget_reached").await;
    assert_eq!(a.stub.world().prompts.len(), 2);

    // The process ends while the model answers, so not even the call is recorded.
    a.stub.world().prompts.clear();
    a.stub.world().replies.clear();
    a.script([write("src/two.rs", "two\n"), done()]);
    a.stub.world().hold = Some("model");
    let run = a.start_limited(authoring_grants(), 17).await;
    tokio::select! {
        ended = a.h.execute(run) => panic!("the model still answers: {ended:?}"),
        () = a.stub.reached.notified() => {}
    }
    // The abandoned call gives its key back in the background.
    let mut ended = a.h.execute(run).await;
    for _ in 0..50 {
        match &ended {
            Err(failure) if failure.deferred => {
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                ended = a.h.execute(run).await;
            }
            _ => break,
        }
    }
    ended.expect("run.execute");
    a.assert_stopped(run, "delivery_budget_reached").await;
    assert_eq!(a.stub.world().prompts.len(), 2);

    // With room for it the run goes on, and the finished round still shows what is not known.
    a.stub.world().replies.clear();
    a.stub.world().lose_model_answers = 1;
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start_limited(authoring_grants(), 26).await;
    a.h.execute(run).await.expect_err("the answer was lost");
    a.h.execute(run).await.expect("run.execute");
    assert_eq!(a.h.run_row(run).await.0, "waiting_approval");
    let open: Vec<Value> = sqlx::query_scalar(
        "SELECT call.value
           FROM run_step s, jsonb_each(s.output->'open_calls') call
          WHERE s.run_id = $1 AND s.action = 'agent.run' AND s.status = 'succeeded'",
    )
    .bind(run)
    .fetch_all(&a.h.pg.super_pool)
    .await
    .expect("the open calls");
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].as_f64(), Some(8.192));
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
            "Not now, says http://git.example:3000/x",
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
        assert!(!said.contains("git.example"), "{said}");
        assert!(!said.contains("CODING_OUTPUT_REPOS"), "{said}");
        assert!(a.pushed().is_empty());
        a.closed_workspaces();
    }
}

/// @verify=AUTHOR.19
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_emptied_test_is_a_removed_test() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    let assertion = "    assert_eq!(scratch::one(), 1);\n";
    let trivial = "#[test]\nfn extra() {\n    assert!(true);\n}\n";
    let hollow = [
        ("emptied", ONE_TEST.replace(assertion, "")),
        (
            "early return",
            ONE_TEST.replace(assertion, &format!("    return;\n{assertion}")),
        ),
        (
            "always true",
            ONE_TEST.replace(assertion, "    assert!(true);\n"),
        ),
        ("compiled out", format!("#[cfg(FALSE)]\n{ONE_TEST}")),
    ];
    for (how, test) in &hollow {
        a.script([write("tests/one.rs", &format!("{test}{trivial}")), done()]);
        let run = a.start().await;
        a.h.execute(run).await.expect("run.execute");
        let (status, class) = a.h.run_row(run).await;
        assert_eq!(
            (status.as_str(), class.as_deref()),
            ("failed", Some("delivery_tests_weakened")),
            "{how}"
        );
        assert!(a.pushed().is_empty(), "{how}");
    }

    // Permission without a reason is none.
    let emptied = format!("{}{trivial}", hollow[0].1);
    a.package_says("a new total @removes-tests").await;
    a.script([write("tests/one.rs", &emptied), done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_tests_weakened").await;

    // With a reason it is allowed, and the reviewer sees every line that went.
    a.package_says("a new total @removes-tests because one() is no longer promised")
        .await;
    a.script([write("tests/one.rs", &emptied), done()]);
    let run = a.start().await;
    a.reaches_review(run).await;
    let body = a.pull_request_body();
    for said in [
        "one() is no longer promised",
        "tests/one.rs",
        "assert_eq!(scratch::one(), 1);",
        "does not prove that the tests are good",
    ] {
        assert!(body.contains(said), "{said:?} is not in {body}");
    }
}

/// @verify=AUTHOR.20
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rejected_change_is_reworked_with_the_reviewers_reason() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.script([write("src/two.rs", "without tax\n"), done()]);
    let first = a.start().await;
    a.reaches_review(first).await;
    a.reject(first, "The total leaves out the tax.").await;
    let (status, class) = a.h.run_row(first).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("cancelled", Some("delivery_review_rejected"))
    );

    let second = a.rework(first).await;
    assert_eq!(
        a.rework(first).await,
        second,
        "a repeated job starts no other"
    );
    assert_eq!(a.runs().await.len(), 2);
    let starters: Vec<Option<Uuid>> =
        sqlx::query_scalar("SELECT started_by FROM run WHERE id = ANY($1) ORDER BY created_at")
            .bind(vec![first, second])
            .fetch_all(&a.h.pg.super_pool)
            .await
            .expect("who started the runs");
    assert_eq!(starters[0], starters[1], "the same person may not approve");
    assert!(a.comments().await.contains("rework 1 of 3"));

    let asked = a.stub.world().prompts.len();
    a.script([write("src/two.rs", "with tax\n"), done()]);
    a.reaches_review(second).await;
    let prompt = a.stub.world().prompts[asked]["messages"].to_string();
    assert!(prompt.contains("The total leaves out the tax."), "{prompt}");
    let pushed = a.pushed();
    assert_eq!(pushed.len(), 2, "one more commit on the same branch");
    assert_eq!(pushed[1].parent, pushed[0].sha, "on the real head");
    let body = a.pull_request_body();
    assert!(body.contains(&second.to_string()), "{body}");
    assert_eq!(a.calls("pulls_update").len(), 1);
    a.closed_workspaces();
    a.h.approve(second, "development_projects.review").await;
    a.h.execute(second).await.expect("run.execute");
    a.h.approve(second, "development_projects.merge_gate").await;
    a.h.execute(second).await.expect("run.execute");
    assert_eq!(a.h.run_row(second).await.0, "succeeded");

    // The first attempt's evidence is still there, beside the second's.
    let heads: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT split_part(step, '@', 1), COALESCE(evidence->>'head_sha', evidence->>'sha')
           FROM development_step
          WHERE tenant_id = $1 AND split_part(step, '@', 1) IN ('branch', 'pull_request', 'ci')
          ORDER BY 1, created_at",
    )
    .bind(a.h.seeded.tenant_id)
    .fetch_all(&a.h.pg.super_pool)
    .await
    .expect("the recorded evidence");
    let (one, two) = (Some(pushed[0].sha.clone()), Some(pushed[1].sha.clone()));
    assert_eq!(
        heads,
        [
            ("branch".to_owned(), None),
            ("ci".to_owned(), one.clone()),
            ("ci".to_owned(), two.clone()),
            ("pull_request".to_owned(), one),
            ("pull_request".to_owned(), two),
        ]
    );
}

/// @verify=AUTHOR.21
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_red_check_is_reworked_with_its_log_line() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.h.stub
        .set_checks(HEAD_SHA, vec![required("completed", Some("failure"))]);
    let key = format!("ghp_{}", "a1B2".repeat(9));
    a.stub.world().log = format!(
        "2026-12-31T10:00:00.0000000Z compiling\n\
         2026-12-31T10:00:01.0000000Z ##[error]the total is 10, not 12, with {key}\n"
    );
    a.script([write("src/two.rs", "wrong\n"), done()]);
    let first = a.start().await;
    a.h.execute(first).await.expect("run.execute");
    let (_, class) = a.h.run_row(first).await;
    assert_eq!(class.as_deref(), Some("delivery_ci_red"));

    let second = a.rework(first).await;
    let asked = a.stub.world().prompts.len();
    a.script([write("src/two.rs", "right\n"), done()]);
    a.reaches_review(second).await;
    let prompt = a.stub.world().prompts[asked]["messages"].to_string();
    assert!(prompt.contains("the total is 10, not 12"), "{prompt}");
    assert!(!prompt.contains(&key), "a key in the log stays out");
    assert_eq!(a.calls("actions_runs_logs")[0]["run_id"], json!(9001));
    assert_eq!(a.pushed().len(), 2);
}

/// @verify=AUTHOR.22
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rework_changes_something_or_answers_the_finding() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let reworked = async |a: &Author| {
        a.script([write("src/two.rs", "two\n"), done()]);
        let first = a.start().await;
        a.reaches_review(first).await;
        a.reject(first, "Should this be three?").await;
        a.rework(first).await
    };

    // "Done" alone says nothing about the finding.
    let a = author().await;
    let run = reworked(&a).await;
    a.script([done(), done(), done()]);
    a.h.execute(run).await.expect("run.execute");
    let (_, class) = a.h.run_row(run).await;
    assert_eq!(class.as_deref(), Some("delivery_authoring_exhausted"));
    assert_eq!(a.pushed().len(), 1);
    a.closed_workspaces();
    drop(a);

    let a = author().await;
    let run = reworked(&a).await;
    let answer = "Two is right: the second scenario asks for two.";
    a.script([say(
        json!({"status": "done", "summary": "nothing to change", "answer": answer}),
    )]);
    a.reaches_review(run).await;
    assert_eq!(a.pushed().len(), 1, "nothing is pushed");
    let body = a.pull_request_body();
    assert!(
        body.contains(answer),
        "the reviewer reads the answer: {body}"
    );
    a.closed_workspaces();
}

/// @verify=AUTHOR.23
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reworks_end_and_a_person_or_coach_is_told() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    let coach = a.publish_coach().await;
    a.script([write("src/two.rs", "0\n"), done()]);
    let mut run = a.start().await;
    a.reaches_review(run).await;
    for round in 1..=3 {
        a.reject(run, "Still wrong.").await;
        run = a.rework(run).await;
        a.script([write("src/two.rs", &format!("{round}\n")), done()]);
        a.reaches_review(run).await;
    }
    a.reject(run, "Still wrong.").await;
    let outcome = a.err_card(run).await.expect("err.card");
    assert_eq!(a.runs().await.len(), 4, "the first run and three reworks");
    assert!(outcome.commented);
    assert!(outcome.coach_run_id.is_some(), "{outcome:?}");
    let said = a.comments().await;
    assert!(said.contains("3 reworks"), "{said}");
    assert_eq!(a.coach_cards().await, 1);

    // Nor by hand, as long as the package says the same.
    let prompts = a.stub.world().prompts.len();
    let again = a.start().await;
    a.h.execute(again).await.expect("run.execute");
    let (_, class) = a.h.run_row(again).await;
    assert_eq!(class.as_deref(), Some("delivery_rework_exhausted"));
    assert_eq!(a.stub.world().prompts.len(), prompts, "no model call");
    coach.shutdown().await;
}

/// @verify=AUTHOR.24
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_undo_is_a_new_commit_with_the_accepted_files() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.script([
        write("src/two.rs", "two\n"),
        write("src/lib.rs", "pub fn one() -> u8 { 2 }\n"),
        done(),
    ]);
    let first = a.start().await;
    a.reaches_review(first).await;
    a.reject(first, "Not this way.").await;
    let prompts = a.stub.world().prompts.len();

    let undo = a.start_undo(first).await;
    a.h.execute(undo).await.expect("run.execute");
    let message = a.h.run_message(undo).await;
    assert_eq!(a.h.run_row(undo).await.0, "succeeded", "{message:?}");
    let pushed = a.pushed();
    assert_eq!(pushed.len(), 2, "history stays");
    assert_eq!(pushed[1].parent, pushed[0].sha);
    assert_eq!(pushed[1].files.as_ref(), Some(&files_at_base()));
    let commit = a.calls("commits_create_file_changes");
    assert_eq!(commit[1]["expected_head_sha"], json!(pushed[0].sha));
    assert_eq!(a.stub.world().prompts.len(), prompts, "no model call");
    a.closed_workspaces();

    // There is nothing left of the agent's to undo, and other people's work is not touched.
    for foreign in [false, true] {
        if foreign {
            a.stub.world().foreign_commit();
        }
        let undo = a.start_undo(first).await;
        a.h.execute(undo).await.expect("run.execute");
        let (_, class) = a.h.run_row(undo).await;
        assert_eq!(class.as_deref(), Some("delivery_undo_refused"));
        assert_eq!(a.calls("commits_create_file_changes").len(), 2);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lost_answer_of_an_undo_does_not_undo_twice() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.script([write("src/two.rs", "two\n"), done()]);
    let first = a.start().await;
    a.reaches_review(first).await;
    a.reject(first, "Not this way.").await;

    a.stub.world().lose_push_answer = true;
    let undo = a.start_undo(first).await;
    let failure = a.h.execute(undo).await.expect_err("the answer was lost");
    assert!(failure.retryable, "{}", failure.detail);
    assert_eq!(a.pushed().len(), 2, "the undo did land");

    a.h.execute(undo).await.expect("run.execute");
    let message = a.h.run_message(undo).await;
    assert_eq!(a.h.run_row(undo).await.0, "succeeded", "{message:?}");
    let pushed = a.pushed();
    assert_eq!(pushed.len(), 2, "the retry adopts it");
    assert_eq!(pushed[1].files.as_ref(), Some(&files_at_base()));
    a.closed_workspaces();
}

/// @verify=AUTHOR.30
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_undo_is_never_proof_of_what_it_removed() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    let proves = async |run: Uuid| {
        let mut tx = conveyor_store::begin_scoped(&a.h.pg.owner, a.h.seeded.tenant)
            .await
            .expect("scope the evidence read");
        let verified = conveyor_store::work_package_spec::evidence_on_card_tx(
            &mut tx,
            a.h.seeded.tenant,
            Uuid::parse_str(&a.h.card).expect("a card id"),
            "one-spec-per-card",
            Some(run),
            None,
            None,
        )
        .await
        .expect("judge the evidence");
        tx.commit().await.expect("commit");
        verified
    };
    a.script([write("src/two.rs", "two\n"), done()]);
    let first = a.start().await;
    a.reaches_review(first).await;
    a.reject(first, "Not this way.").await;
    let undo = a.start_undo(first).await;
    a.h.execute(undo).await.expect("run.execute");
    assert_eq!(a.h.run_row(undo).await.0, "succeeded");
    assert!(!proves(undo).await, "the undo took the code away");

    // The run that delivers the code does count, also when its inputs say that it is no undo.
    a.script([write("src/two.rs", "two again\n"), done()]);
    let second = a.start().await;
    a.reaches_review(second).await;
    a.h.approve(second, "development_projects.review").await;
    a.h.execute(second).await.expect("run.execute");
    a.h.approve(second, "development_projects.merge_gate").await;
    a.h.execute(second).await.expect("run.execute");
    assert_eq!(a.h.run_row(second).await.0, "succeeded");
    assert!(proves(second).await, "the code is there");
    sqlx::query("UPDATE run SET inputs = $2 WHERE id = $1")
        .bind(second)
        .bind(json!({"delivery": {"undo": false}}))
        .execute(&a.h.pg.super_pool)
        .await
        .expect("say that it is no undo");
    assert!(proves(second).await, "undo: false is no undo");
}

/// @verify=AUTHOR.25
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tests_that_cannot_be_counted_stop_the_run() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    for tests in [json!(null), json!([])] {
        a.stub.world().reports = BTreeMap::from([("base".to_owned(), json!({"tests": tests}))]);
        a.script([write("src/two.rs", "two\n"), done()]);
        let run = a.start().await;
        a.h.execute(run).await.expect("run.execute");
        a.assert_stopped(run, "delivery_baseline_unknown").await;
        assert!(a.stub.world().prompts.is_empty(), "no model call");
        a.stub.world().replies.clear();
    }
    a.package_says("a first test @baseline-unknown because the branch has no tests yet")
        .await;
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    a.reaches_review(run).await;
    let body = a.pull_request_body();
    assert!(body.contains("the branch has no tests yet"), "{body}");
    assert!(
        body.contains("**Tests before the change unknown**"),
        "{body}"
    );
}

/// @verify=AUTHOR.26
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_the_repositorys_own_checks_call_is_guarded() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    let manifest = |script: &str, dependency: &str| {
        json!({"scripts": {"test": script}, "dependencies": {"left-pad": dependency}}).to_string()
    };
    a.stub.world().base.extend([
        (
            ".github/workflows/ci.yml".to_owned(),
            "jobs:\n  t:\n    steps:\n      - run: bash ./dev/verify.sh --all\n".to_owned(),
        ),
        (
            "dev/verify.sh".to_owned(),
            "#!/bin/sh\npython3 dev/lib/count.py\n".to_owned(),
        ),
        ("dev/lib/count.py".to_owned(), "print(1)\n".to_owned()),
        ("dev/other.sh".to_owned(), "true\n".to_owned()),
        ("web/package.json".to_owned(), manifest("vitest", "1.0.0")),
    ]);
    // The package names every one of them, and that does not help.
    a.package_says(
        "dev/verify.sh dev/lib/count.py web/package.json .mcp.json .envrc .env.local \
         .vscode/tasks.json .devcontainer/devcontainer.json .idea/run.xml \
         @untested because these are settings",
    )
    .await;
    let scripts = manifest("true", "1.0.0");
    for (path, text) in [
        ("dev/verify.sh", "true\n"),
        ("dev/lib/count.py", "print(2)\n"),
        ("web/package.json", scripts.as_str()),
        (".mcp.json", "{}\n"),
        (".envrc", "x\n"),
        (".env.local", "x\n"),
        (".vscode/tasks.json", "{}\n"),
        (".devcontainer/devcontainer.json", "{}\n"),
        (".idea/run.xml", "x\n"),
    ] {
        a.script([write(path, text), done()]);
        let run = a.start().await;
        a.h.execute(run).await.expect("run.execute");
        a.assert_stopped(run, "delivery_change_refused").await;
        let message = a.h.run_message(run).await.unwrap_or_default();
        assert!(message.contains(path), "{path}: {message}");
    }
    // A script nothing calls, and a named dependency, are the package's business.
    a.script([
        write("dev/other.sh", "false\n"),
        write("web/package.json", &manifest("vitest", "2.0.0")),
        done(),
    ]);
    let run = a.start().await;
    a.reaches_review(run).await;
}

/// @verify=AUTHOR.27
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_language_without_a_test_run_is_not_a_success() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    a.script([write("web/total.ts", "export const total = 2;\n"), done()]);
    let run = a.start().await;
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_change_untested").await;
    let message = a.h.run_message(run).await.unwrap_or_default();
    assert!(message.contains("web/total.ts"), "{message}");

    a.package_says("a total on the page @untested because the page has no tests")
        .await;
    a.script([write("web/total.ts", "export const total = 2;\n"), done()]);
    let run = a.start().await;
    a.reaches_review(run).await;
    let body = a.pull_request_body();
    assert!(body.contains("**Not tested**"), "{body}");
    assert!(body.contains("web/total.ts"), "{body}");
    assert!(body.contains("the page has no tests"), "{body}");
}

/// @verify=AUTHOR.28
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn calls_and_time_have_a_limit_that_survives_a_restart() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    let run = a.start().await;
    sqlx::query(
        "INSERT INTO inference_call (tenant_id, caller_kind, model, run_id)
         SELECT $1, 'agent_run', 'router/medium', $2 FROM generate_series(1, 120)",
    )
    .bind(a.h.seeded.tenant_id)
    .bind(run)
    .execute(&a.h.pg.super_pool)
    .await
    .expect("an earlier dispatch's calls");
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_call_limit").await;
    assert!(a.stub.world().prompts.is_empty());

    // An earlier dispatch of the run worked for hours before its process ended.
    a.verdicts("lint", &["running"]);
    a.script([write("src/two.rs", "two\n"), done()]);
    let run = a.start().await;
    a.h.expect_deferred(run, "is still running").await;
    sqlx::query("UPDATE run SET started_at = now() - interval '5 hours' WHERE id = $1")
        .bind(run)
        .execute(&a.h.pg.super_pool)
        .await
        .expect("backdate the start");
    a.h.execute(run).await.expect("run.execute");
    a.assert_stopped(run, "delivery_time_limit").await;
}

/// @verify=AUTHOR.29
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_run_reaches_the_coach() {
    let _serial = SERIAL.lock().await;
    let _router = support::ROUTER_ENV.lock().await;
    let a = author().await;
    let fail = async || {
        a.script([write(".github/workflows/ci.yml", "on: push\n"), done()]);
        let run = a.start().await;
        a.h.execute(run).await.expect("run.execute");
        a.assert_stopped(run, "delivery_change_refused").await;
        run
    };

    // Without a coach the card still says what happened, and the handler does not end quietly.
    let run = fail().await;
    assert_eq!(
        a.queued(run).await,
        Some(5),
        "the queue tries more than once"
    );
    a.err_card(run).await.expect_err("nobody can coach");
    let said = a.comments().await;
    assert!(said.contains("delivery_change_refused"), "{said}");
    assert!(said.contains("no coach could be started"), "{said}");

    let coach = a.publish_coach().await;
    let run = fail().await;
    let outcome = a.err_card(run).await.expect("err.card");
    assert!(outcome.commented, "{outcome:?}");
    assert!(outcome.coach_run_id.is_some(), "{outcome:?}");
    assert_eq!(a.coach_cards().await, 1);
    coach.shutdown().await;
}
