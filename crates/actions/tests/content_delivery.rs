#![allow(dead_code)]
//! CONTENT WP4 (conveyor#2944) — the git delivery lane and its governance.
//!
//! `@verify=contentwp4.4` `commit_adopts_plan_bounded_retry`: `content.page_commit` claims the
//! branch first, commits the rendered file plan and build outputs through the GitHub transport,
//! retries a non-fast-forward commit at most twice after re-reading the base and never forces,
//! and adopts the existing branch for a repeat of the same plan.
//! `@verify=contentwp4.5` `build_verify_one_pr_no_merge`: `content.page_open_pr` requires the
//! copy/evidence/figure/SEO/caveats checks ok and a passing `content.qa_report/1` for the same
//! `page_plan_sha` plus any configured approval, opens or adopts exactly one non-draft PR with
//! `Closes`, BDD story, per-scenario DoD evidence and the plan sha, refuses a changed plan on an
//! open branch, and never merges.
//! `@verify=contentwp4.6` `status_approval_merge_cleanup`: `content.page_status` is one bounded
//! read, `content.page_merge` exists only behind an explicit approved gate with merge-queue
//! semantics and refuses self-approval, and `content.page_cleanup` removes the merged head branch
//! and records the delivery closed under the retention policy (also refusing self-approval).
//!
//! Run with `conveyor-actions --test content_delivery`.

use crate::blog_support;
use crate::support;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::to_bytes;
use axum::extract::Request;
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";
/// The mint endpoint of the installation `blog_support::app_credential_json` names.
const INSTALLATION_MINT: &str = "/app/installations/131797507/access_tokens";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

// ── the stateful GitHub stub ──────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
struct StubPull {
    number: u64,
    html_url: String,
    body: String,
    branch: String,
    base: String,
    sha: String,
    state: String,
    merged: bool,
    merge_commit_sha: Option<String>,
}

/// One request as it arrived: the bearer, and every header value plus the body as sent.
#[derive(Clone, Debug)]
struct StubCall {
    method: String,
    path: String,
    authorization: Option<String>,
    wire: String,
}

#[derive(Default)]
struct StubState {
    calls: Vec<StubCall>,
    base_head: String,
    commits: BTreeMap<String, String>,
    trees: BTreeMap<String, BTreeMap<String, String>>,
    blobs: BTreeMap<String, Vec<u8>>,
    refs: BTreeMap<String, String>,
    pulls: Vec<StubPull>,
    check_runs: BTreeMap<String, Vec<Value>>,
    next: u64,
    fail_update_count: u32,
    bump_base_on_fail: bool,
    create_ref_calls: usize,
    update_ref_bodies: Vec<Value>,
    delete_calls: usize,
    branch_head_calls: usize,
    check_run_reads: usize,
    graphql_reads: usize,
    graphql_enqueues: usize,
    merge_rest_calls: usize,
    /// The files every pull request changes.
    files: Vec<Value>,
}

#[derive(Clone)]
struct GhStub {
    base: String,
    state: Arc<Mutex<StubState>>,
}

impl GhStub {
    async fn start() -> GhStub {
        let mut trees = BTreeMap::new();
        trees.insert("tree-base-1".to_owned(), BTreeMap::new());
        let mut commits = BTreeMap::new();
        commits.insert("base-1".to_owned(), "tree-base-1".to_owned());
        let state = Arc::new(Mutex::new(StubState {
            base_head: "base-1".to_owned(),
            commits,
            trees,
            next: 100,
            ..StubState::default()
        }));
        let stub = GhStub {
            base: String::new(),
            state,
        };
        stub.seed_base_index(
            "content/index.json",
            &json!([{
                "route": "/old",
                "locale": "en-GB",
                "path": "content/pages/old.md",
                "title": "Old page",
                "page_plan_sha": "0".repeat(64)
            }]),
        );
        let app = Router::new()
            .fallback(stub_handler)
            .with_state(stub.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind github stub");
        let addr = listener.local_addr().expect("github stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        GhStub {
            base: format!("http://{addr}"),
            ..stub
        }
    }

    /// Take the recorded requests, leaving the record empty.
    fn take_calls(&self) -> Vec<StubCall> {
        std::mem::take(&mut self.state.lock().expect("stub state").calls)
    }

    fn set_check_runs(&self, sha: &str, runs: Vec<Value>) {
        self.state
            .lock()
            .expect("stub state")
            .check_runs
            .insert(sha.to_owned(), runs);
    }

    fn mark_merged(&self, number: u64, merge_sha: &str) {
        let mut state = self.state.lock().expect("stub state");
        if let Some(pull) = state.pulls.iter_mut().find(|pull| pull.number == number) {
            pull.merged = true;
            pull.state = "closed".to_owned();
            pull.merge_commit_sha = Some(merge_sha.to_owned());
        }
    }

    fn set_pull_body(&self, number: u64, body: &str) {
        let mut state = self.state.lock().expect("stub state");
        if let Some(pull) = state.pulls.iter_mut().find(|pull| pull.number == number) {
            pull.body = body.to_owned();
        }
    }

    fn set_update_failures(&self, count: u32, bump_base: bool) {
        let mut state = self.state.lock().expect("stub state");
        state.fail_update_count = count;
        state.bump_base_on_fail = bump_base;
    }

    fn set_branch_head(&self, branch: &str, sha: &str) {
        let mut state = self.state.lock().expect("stub state");
        state.refs.insert(branch.to_owned(), sha.to_owned());
    }

    fn seed_base_index(&self, path: &str, entries: &Value) {
        let mut state = self.state.lock().expect("stub state");
        let bytes = serde_json::to_vec_pretty(entries).expect("index json");
        let sha = "blob-base-index".to_owned();
        state.blobs.insert(sha.clone(), bytes);
        if let Some(tree) = state.trees.get_mut("tree-base-1") {
            tree.insert(path.to_owned(), sha);
        }
    }
}

async fn stub_handler(
    axum::extract::State(stub): axum::extract::State<GhStub>,
    request: Request,
) -> Response {
    let method = request.method().as_str().to_owned();
    let path = request.uri().path().to_owned();
    let authorization = request
        .headers()
        .get("authorization")
        .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned());
    let mut wire = request
        .headers()
        .values()
        .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let body_bytes = to_bytes(request.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    wire.push('\n');
    wire.push_str(&String::from_utf8_lossy(&body_bytes));
    let body: Value = if body_bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&body_bytes).unwrap_or(Value::Null)
    };
    let mut state = stub.state.lock().expect("stub state");
    state.calls.push(StubCall {
        method: method.clone(),
        path: path.clone(),
        authorization,
        wire,
    });
    let answer = route(&mut state, &method, &path, &body);
    match answer {
        Some((204, _)) => axum::http::StatusCode::NO_CONTENT.into_response(),
        Some((status, value)) => (
            axum::http::StatusCode::from_u16(status).expect("status"),
            axum::Json(value),
        )
            .into_response(),
        None => (
            axum::http::StatusCode::NOT_FOUND,
            axum::Json(json!({"message": "Not Found"})),
        )
            .into_response(),
    }
}

fn route(state: &mut StubState, method: &str, path: &str, body: &Value) -> Option<(u16, Value)> {
    let segments: Vec<&str> = path.trim_matches('/').split('/').collect();
    if method == "GET" && segments.len() == 1 && segments[0] == "user" {
        return Some((200, json!({"login": "conveyor-bot", "id": 42})));
    }
    // The GitHub App endpoints: the installation-token mint, the App and its public bot user.
    if method == "POST" && path == INSTALLATION_MINT {
        return Some((201, json!({"token": "ghs_installation_token"})));
    }
    if method == "GET" && path == "/app" {
        return Some((200, json!({"slug": "code-graph-helper-app", "id": 2333879})));
    }
    if method == "GET" && segments.len() == 2 && segments[0] == "users" {
        return Some((200, json!({"id": 245520411})));
    }
    if method == "POST" && segments.len() == 1 && segments[0] == "graphql" {
        let query = body
            .get("query")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if query.contains("enqueuePullRequest") {
            state.graphql_enqueues += 1;
            return Some((
                200,
                json!({"data": {"enqueuePullRequest": {"mergeQueueEntry": {"position": 1, "state": "QUEUED"}}}}),
            ));
        }
        state.graphql_reads += 1;
        let number = body
            .pointer("/variables/number")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let pull = state.pulls.iter().find(|pull| pull.number == number);
        let (state_name, head_ref, head_sha) = match pull {
            Some(pull) => (
                if pull.merged {
                    "MERGED"
                } else if pull.state == "open" {
                    "OPEN"
                } else {
                    "CLOSED"
                },
                pull.branch.clone(),
                state
                    .refs
                    .get(&pull.branch)
                    .cloned()
                    .unwrap_or_else(|| pull.sha.clone()),
            ),
            None => ("OPEN", String::new(), String::new()),
        };
        let head = if head_sha.is_empty() {
            state.refs.values().next().cloned().unwrap_or_default()
        } else {
            head_sha
        };
        return Some((
            200,
            json!({"data": {"repository": {"pullRequest": {
                "id": "PR_node_1",
                "state": state_name,
                "headRefOid": head,
                "ref": head_ref,
            }}}}),
        ));
    }
    if method == "GET" && segments.len() == 3 && segments[0] == "repos" {
        let slug = format!("https://github.com/{}/{}", segments[1], segments[2]);
        return Some((
            200,
            json!({
                "private": false,
                "fork": false,
                "license": {"spdx_id": "MIT"},
                "default_branch": "main",
                "html_url": slug,
            }),
        ));
    }
    if segments.len() < 4 || segments[0] != "repos" {
        return None;
    }
    let rest = &segments[3..];
    if method == "GET" && rest.len() == 1 && rest[0] == "pulls" {
        let pulls: Vec<Value> = state
            .pulls
            .iter()
            .filter(|pull| pull.state == "open")
            .map(|pull| {
                json!({
                    "number": pull.number,
                    "html_url": pull.html_url,
                    "body": pull.body,
                    "head": {
                        "ref": pull.branch,
                        "label": format!("acme:{}", pull.branch),
                        "sha": state.refs.get(&pull.branch).cloned().unwrap_or_else(|| pull.sha.clone())
                    },
                    "base": {
                        "ref": pull.base,
                        "label": format!("acme:{}", pull.base),
                    },
                })
            })
            .collect();
        return Some((200, Value::Array(pulls)));
    }
    if method == "POST" && rest.len() == 1 && rest[0] == "pulls" {
        let head = body.get("head").and_then(Value::as_str)?.to_owned();
        let base = body.get("base").and_then(Value::as_str)?.to_owned();
        let body_text = body
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        state.next += 1;
        let number = state.next;
        let sha = state.refs.get(&head).cloned().unwrap_or_default();
        let html_url = format!("https://github.example/acme/site/pull/{number}");
        state.pulls.push(StubPull {
            number,
            html_url: html_url.clone(),
            body: body_text,
            branch: head,
            base,
            sha,
            state: "open".to_owned(),
            merged: false,
            merge_commit_sha: None,
        });
        return Some((201, json!({"number": number, "html_url": html_url})));
    }
    if rest.len() == 3 && rest[0] == "pulls" && rest[2] == "commits" && method == "GET" {
        return Some((200, json!([])));
    }
    if rest.len() == 3 && rest[0] == "pulls" && rest[2] == "files" && method == "GET" {
        return Some((200, json!(state.files)));
    }
    if rest.len() == 2 && rest[0] == "pulls" && method == "GET" {
        let number: u64 = rest[1].parse().ok()?;
        let pull = state.pulls.iter().find(|pull| pull.number == number)?;
        let sha = state
            .refs
            .get(&pull.branch)
            .cloned()
            .unwrap_or_else(|| pull.sha.clone());
        return Some((
            200,
            json!({
                "number": pull.number,
                "state": pull.state,
                "merged": pull.merged,
                "merge_commit_sha": pull.merge_commit_sha,
                "mergeable": true,
                "changed_files": state.files.len(),
                "html_url": pull.html_url,
                "head": {
                    "sha": sha,
                    "ref": pull.branch,
                    "label": format!("acme:{}", pull.branch),
                },
                "base": {
                    "ref": pull.base,
                    "label": format!("acme:{}", pull.base),
                },
            }),
        ));
    }
    if rest.len() == 3 && rest[0] == "commits" && rest[2] == "check-runs" && method == "GET" {
        state.check_run_reads += 1;
        let runs = state.check_runs.get(rest[1]).cloned().unwrap_or_default();
        let total = runs.len();
        return Some((200, json!({"total_count": total, "check_runs": runs})));
    }
    if rest.len() >= 2 && rest[0] == "git" {
        match (method, rest[1]) {
            ("GET", "ref") if rest.len() >= 4 && rest[2] == "heads" => {
                let branch = rest[3..].join("/");
                state.branch_head_calls += 1;
                if branch == "main" {
                    return Some((
                        200,
                        json!({"object": {"sha": state.base_head, "type": "commit"}}),
                    ));
                }
                return state
                    .refs
                    .get(&branch)
                    .cloned()
                    .map(|sha| (200, json!({"object": {"sha": sha, "type": "commit"}})));
            }
            ("POST", "refs") => {
                let reference = body.get("ref").and_then(Value::as_str)?;
                let sha = body.get("sha").and_then(Value::as_str)?.to_owned();
                let branch = reference.trim_start_matches("refs/heads/").to_owned();
                if state.refs.contains_key(&branch) || branch == "main" {
                    return Some((422, json!({"message": "Reference already exists"})));
                }
                state.refs.insert(branch, sha);
                state.create_ref_calls += 1;
                return Some((201, json!({"ref": reference})));
            }
            (method, "refs") if method == "PATCH" || method == "DELETE" => {
                if rest.len() < 4 || rest[2] != "heads" {
                    return None;
                }
                let branch = rest[3..].join("/");
                if method == "DELETE" {
                    state.delete_calls += 1;
                    state.refs.remove(&branch);
                    return Some((204, Value::Null));
                }
                let sha = body.get("sha").and_then(Value::as_str)?.to_owned();
                state.update_ref_bodies.push(body.clone());
                if state.fail_update_count > 0 {
                    state.fail_update_count -= 1;
                    if state.bump_base_on_fail {
                        state.base_head = "base-2".to_owned();
                        state
                            .commits
                            .insert("base-2".to_owned(), "tree-base-2".to_owned());
                        let carried = state.trees.get("tree-base-1").cloned().unwrap_or_default();
                        state.trees.insert("tree-base-2".to_owned(), carried);
                    }
                    return Some((422, json!({"message": "Update is not a fast forward"})));
                }
                state.refs.insert(branch.clone(), sha);
                return Some((200, json!({"ref": format!("refs/heads/{branch}")})));
            }
            ("GET", "commits") if rest.len() == 3 => {
                let sha = rest[2];
                return state
                    .commits
                    .get(sha)
                    .map(|tree| (200, json!({"tree": {"sha": tree}})));
            }
            ("GET", "trees") if rest.len() == 3 => {
                let tree = rest[2];
                return state.trees.get(tree).map(|entries| {
                    (
                        200,
                        json!({
                            "truncated": false,
                            "tree": entries
                                .iter()
                                .map(|(path, sha)| json!({"path": path, "type": "blob", "sha": sha}))
                                .collect::<Vec<_>>(),
                        }),
                    )
                });
            }
            ("GET", "blobs") if rest.len() == 3 => {
                let sha = rest[2];
                return state.blobs.get(sha).map(|bytes| {
                    (
                        200,
                        json!({
                            "encoding": "base64",
                            "content": base64::engine::general_purpose::STANDARD.encode(bytes),
                        }),
                    )
                });
            }
            ("POST", "blobs") if rest.len() == 2 => {
                let encoded = body.get("content").and_then(Value::as_str)?;
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(encoded.as_bytes())
                    .ok()?;
                state.next += 1;
                let sha = format!("blob-{}", state.next);
                state.blobs.insert(sha.clone(), bytes);
                return Some((201, json!({"sha": sha})));
            }
            ("POST", "trees") if rest.len() == 2 => {
                let base_tree = body
                    .get("base_tree")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let mut entries = state.trees.get(base_tree).cloned().unwrap_or_default();
                for change in body
                    .get("tree")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or_default()
                {
                    let Some(path) = change.get("path").and_then(Value::as_str) else {
                        continue;
                    };
                    match change.get("sha").and_then(Value::as_str) {
                        Some(sha) => {
                            entries.insert(path.to_owned(), sha.to_owned());
                        }
                        None => {
                            entries.remove(path);
                        }
                    }
                }
                state.next += 1;
                let sha = format!("tree-{}", state.next);
                state.trees.insert(sha.clone(), entries);
                return Some((201, json!({"sha": sha})));
            }
            ("POST", "commits") if rest.len() == 2 => {
                let tree = body.get("tree").and_then(Value::as_str)?.to_owned();
                state.next += 1;
                let sha = format!("commit-{}", state.next);
                state.commits.insert(sha.clone(), tree);
                return Some((201, json!({"sha": sha})));
            }
            _ => return None,
        }
    }
    if method == "POST" && segments.last().copied() == Some("merge") {
        state.merge_rest_calls += 1;
        return Some((422, json!({"message": "conveyor never merges"})));
    }
    None
}

// ── fixtures ─────────────────────────────────────────────────────────────────────────────

async fn repository(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    repository_with_credential(pg, seeded, b"test-delivery-token", None).await
}

async fn repository_with_credential(
    pg: &support::Pg,
    seeded: &support::Seeded,
    credential: &[u8],
    installation_ref: Option<&str>,
) -> Uuid {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.delivery",
        credential,
        "tenant",
    )
    .await
    .expect("the delivery secret");
    store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.token",
        b"test-github-read-token",
        "tenant",
    )
    .await
    .expect("the tenant github read token");
    let repo = store::repository::create_repository_tx(
        &mut tx,
        seeded.tenant,
        &store::repository::NewRepository {
            provider: "github".to_owned(),
            url: "https://github.com/acme/site".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: installation_ref.map(str::to_owned),
            credential_secret_id: Some(secret.id),
        },
    )
    .await
    .expect("the repository row");
    tx.commit().await.expect("commit repository");
    repo.id
}

async fn compose(running: &support::Running, title: &str, body: &str, meta: Value) -> String {
    let (status, response) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": title, "body": body, "meta": meta}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose {title}: {response}");
    output(&response)["id"]
        .as_str()
        .expect("composed id")
        .to_owned()
}

async fn render_plan(
    running: &support::Running,
    page_path: &str,
    route: &str,
    hero: &str,
) -> (String, String, String) {
    render_plan_with_body(running, page_path, route, hero, "Checked copy.").await
}

async fn render_plan_with_body(
    running: &support::Running,
    page_path: &str,
    route: &str,
    hero: &str,
    hero_body: &str,
) -> (String, String, String) {
    let brief_id = compose(
        running,
        "Delivery brief",
        "# Brief\n",
        json!({"content_brief": {
            "schema": "content.content_brief/1",
            "channel": "website",
            "audience": "Tenant content owners",
            "goals": ["Deliver checked content"],
            "claims": ["One governed lane delivers checked content"],
            "caveats": ["Benchmarks are not official ranks"],
            "i18n": "en_only",
            "target": {"repository_id": "repo-1", "adapter": "homepage_manifest_v1", "base": "main", "page_path": page_path, "route": route}
        }}),
    )
    .await;
    let spec_id = compose(
        running,
        "Delivery page spec",
        "# Page spec\n",
        json!({"page_spec": {
            "schema": "site.page_spec/2",
            "domain": "merqi.nl",
            "channel": "website",
            "locale": "en-GB",
            "i18n": "en_only",
            "brief": {"document_id": brief_id, "summary": "Deliver checked content"},
            "target": {"repository_id": "repo-1", "adapter": "homepage_manifest_v1", "base": "main", "page_path": page_path, "route": route, "asset_root": "assets/pages/", "index_entry": "content/index.json"},
            "blocks": [{"id": "hero", "kind": "hero", "title": hero, "body": hero_body}],
            "links": [{"kind": "internal", "label": "Home", "href": "/"}]
        }}),
    )
    .await;
    let (status, rendered) = running
        .invoke(
            "content.page_render",
            TOKEN,
            json!({"document_id": spec_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_render: {rendered}");
    let out = output(&rendered);
    (
        out["document_id"].as_str().expect("plan id").to_owned(),
        out["page_plan_sha"].as_str().expect("plan sha").to_owned(),
        out["branch"].as_str().expect("branch").to_owned(),
    )
}

/// Seed a trusted QA report document directly (simulating `content.qa_record`, which writes the
/// report server-side; `documents.compose` refuses `meta.qa_report`).
async fn insert_qa_document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    plan_sha: &str,
    qa: Value,
) -> String {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let id = Uuid::now_v7();
    let body = "# QA report\n".to_owned();
    let mut meta = serde_json::Map::new();
    meta.insert("content_type".to_owned(), json!("text/markdown"));
    meta.insert("size_bytes".to_owned(), json!(body.len() as i64));
    meta.insert("schema".to_owned(), json!("content.qa_report/1"));
    meta.insert("page_plan_sha".to_owned(), json!(plan_sha));
    meta.insert("qa_report".to_owned(), qa);
    let document = store::document::NewDocument {
        id,
        project_id: None,
        card_id: None,
        parent_document_id: None,
        kind: "document".to_owned(),
        title: "QA report".to_owned(),
        status: "active".to_owned(),
        object_key: None,
        content_hash: None,
        body: Some(body),
        external_ref: None,
        meta: Value::Object(meta),
        publishable: false,
        category: Some("content_qa_report".to_owned()),
        unit: None,
        created_by: Some(seeded.user_id),
        updated_by: Some(seeded.user_id),
    };
    store::document::create_document_tx(&mut tx, seeded.tenant, &document)
        .await
        .expect("create the QA report document");
    tx.commit().await.expect("commit QA report");
    id.to_string()
}

fn empty_build_outputs_digest() -> String {
    conveyor_actions::content::delivery::build_outputs_digest(&[])
}

fn passing_qa_checks() -> Value {
    json!([
        {"name": "copy", "ok": true},
        {"name": "evidence", "ok": true},
        {"name": "figure", "ok": true},
        {"name": "seo", "ok": true},
        {"name": "caveats", "ok": true}
    ])
}

async fn insert_qa(
    pg: &support::Pg,
    seeded: &support::Seeded,
    plan_sha: &str,
    status: &str,
    checks_ok: bool,
) -> String {
    let qa = json!({
        "schema": "content.qa_report/1",
        "page_plan_sha": plan_sha,
        "status": status,
        "source_commit": "sha",
        "profile": {"name": "content.qa", "runner": "content.qa_record", "render_path": "content.qa_record"},
        "viewports": ["desktop"],
        "checks": [
            {"name": "copy", "ok": checks_ok},
            {"name": "evidence", "ok": checks_ok},
            {"name": "figure", "ok": checks_ok},
            {"name": "seo", "ok": checks_ok},
            {"name": "caveats", "ok": checks_ok}
        ],
        "build_outputs_sha256": empty_build_outputs_digest(),
        "caveats": [],
        "artifacts": []
    });
    insert_qa_document(pg, seeded, plan_sha, qa).await
}

fn ok_checks() -> Value {
    json!({"copy": "ok", "evidence": "ok", "figure": "ok", "seo": "ok", "caveats": "ok"})
}

fn story() -> Value {
    json!({
        "role": "tenant content owner",
        "capability": "checked content is delivered through one governed lane",
        "value": "no channel receives unreviewed content"
    })
}

async fn request_and_approve(running: &support::Running, gate: &str, target: &str) -> Uuid {
    let (status, gate_body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": gate,
                "kind": "gate",
                "description": "Human gate for the content delivery lane",
                "target": target,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.request {gate}: {gate_body}");
    let id = Uuid::parse_str(output(&gate_body)["id"].as_str().expect("the gate id"))
        .expect("approval uuid");
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide {gate}: {decided}");
    id
}

async fn self_approve_gate(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    gate: &str,
    target: &str,
) -> Uuid {
    let (status, gate_body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": gate,
                "kind": "gate",
                "description": "Self-approval fixture",
                "target": target,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.request self {gate}: {gate_body}");
    let id = Uuid::parse_str(output(&gate_body)["id"].as_str().expect("gate id")).expect("uuid");
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .expect("mark self-approved");
    sqlx::query(
        "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, decided_by_kind)
         VALUES ($1, $2, $3, 'approve', 'human')",
    )
    .bind(seeded.tenant_id)
    .bind(id)
    .bind(seeded.user_id)
    .execute(&mut *tx)
    .await
    .expect("insert self decision");
    tx.commit().await.expect("commit self approval");
    id
}

async fn open_pr_flow(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    delivery_id: &str,
    plan_sha: &str,
) -> u64 {
    let qa_id = insert_qa(pg, seeded, plan_sha, "pass", true).await;
    let (status, opened) = running
        .invoke(
            "content.page_open_pr",
            TOKEN,
            json!({
                "delivery_document_id": delivery_id,
                "title": "content: deliver the checked page",
                "closes_issue": 2944,
                "story": story(),
                "dod_evidence": [{"scenario": "contentwp4.5", "evidence": "content_delivery::build_verify_one_pr_no_merge"}],
                "checks": ok_checks(),
                "qa_report_document_id": qa_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_open_pr: {opened}");
    output(&opened)["pr_number"].as_u64().expect("pr number")
}

// @verify=contentwp4.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn commit_adopts_plan_bounded_retry() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = GhStub::start().await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &stub.base)).await;
    let repository_id = repository(&pg, &seeded).await;
    let (plan_id, plan_sha, branch) =
        render_plan(&running, "content/pages/home.md", "/", "A clear promise").await;
    assert!(branch.starts_with("content/"));

    // The first non-fast-forward update is refused; the lane re-reads the base and retries.
    stub.set_update_failures(1, true);
    let (status, committed) = running
        .invoke(
            "content.page_commit",
            TOKEN,
            json!({
                "repository_id": repository_id,
                "base": "main",
                "plan_document_id": plan_id,
                "build_outputs": [{"repo_path": "dist/index.html", "content": "<html>home</html>", "media_type": "text/html"}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_commit: {committed}");
    let out = output(&committed);
    let delivery_id = out["delivery_document_id"]
        .as_str()
        .expect("delivery id")
        .to_owned();
    let commit_sha = out["commit_sha"].as_str().expect("commit sha").to_owned();
    assert_eq!(out["branch_claimed"], json!(true));
    assert_eq!(out["adopted"], json!(false));
    assert_eq!(out["retries"], json!(1));
    assert_eq!(out["plan_sha"], json!(plan_sha));
    let files: Vec<&str> = out["files"]
        .as_array()
        .expect("files")
        .iter()
        .map(|file| file.as_str().expect("path"))
        .collect();
    assert!(files.contains(&"content/pages/home.md"), "{files:?}");
    assert!(files.contains(&"content/index.json"), "{files:?}");
    assert!(files.contains(&"dist/index.html"), "{files:?}");
    {
        let state = stub.state.lock().expect("stub state");
        assert_eq!(state.create_ref_calls, 1, "one branch claimed");
        assert_eq!(
            state.refs.get(&branch),
            Some(&commit_sha),
            "branch moved to commit"
        );
        assert_eq!(
            state.update_ref_bodies.len(),
            2,
            "initial attempt plus one retry"
        );
        assert!(
            state
                .update_ref_bodies
                .iter()
                .all(|body| body["force"] == json!(false)),
            "never forces: {:?}",
            state.update_ref_bodies
        );
        assert!(
            state.branch_head_calls >= 3,
            "base re-read before the retry"
        );
        let tree = state
            .commits
            .get(&commit_sha)
            .and_then(|tree| state.trees.get(tree))
            .expect("commit tree");
        assert!(tree.contains_key("dist/index.html"));
        // The index-entry patch merges into the existing index file instead of clobbering it.
        let index_blob = tree
            .get("content/index.json")
            .and_then(|sha| state.blobs.get(sha))
            .expect("merged index blob");
        let merged: Value = serde_json::from_slice(index_blob).expect("merged index JSON");
        let merged = merged.as_array().expect("index array");
        assert_eq!(
            merged.len(),
            2,
            "existing index entry preserved: {merged:?}"
        );
        assert!(merged.iter().any(|entry| entry["route"] == json!("/old")));
        assert!(merged.iter().any(|entry| entry["route"] == json!("/")));
    }

    // A protected build-output path (.github/workflows, scripts, Dockerfile, k8s) is refused.
    let (other_plan, _other_sha, _other_branch) = render_plan(
        &running,
        "content/pages/protected.md",
        "/protected",
        "Protected",
    )
    .await;
    let (status, refused) = running
        .invoke(
            "content.page_commit",
            TOKEN,
            json!({
                "repository_id": repository_id,
                "base": "main",
                "plan_document_id": other_plan,
                "build_outputs": [{"repo_path": ".github/workflows/evil.yml", "content": "name: evil"}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "protected build output refused: {refused}");
    assert_eq!(refused["errors"][0]["code"], json!("protected_path"));

    // A repeat for the same plan adopts the existing branch and opens no second branch.
    let (status, repeat) = running
        .invoke(
            "content.page_commit",
            TOKEN,
            json!({
                "repository_id": repository_id,
                "base": "main",
                "plan_document_id": plan_id,
                "build_outputs": [{"repo_path": "dist/index.html", "content": "<html>home</html>"}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "repeat content.page_commit: {repeat}");
    assert_eq!(output(&repeat)["adopted"], json!(true));
    assert_eq!(output(&repeat)["commit_sha"], json!(commit_sha));
    assert_eq!(output(&repeat)["branch"], json!(branch));
    {
        let state = stub.state.lock().expect("stub state");
        assert_eq!(state.create_ref_calls, 1, "never opens a second branch");
        assert_eq!(state.refs.len(), 1, "only the delivery branch exists");
    }

    // A changed plan on the same branch is refused (never a second branch).
    let (changed_plan, changed_sha, changed_branch) =
        render_plan(&running, "content/pages/home.md", "/", "A changed promise").await;
    assert_eq!(changed_branch, branch);
    assert_ne!(changed_sha, plan_sha);
    let (status, refused) = running
        .invoke(
            "content.page_commit",
            TOKEN,
            json!({
                "repository_id": repository_id,
                "base": "main",
                "plan_document_id": changed_plan,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "changed plan refused: {refused}");
    assert_eq!(refused["type"], json!("adopted_plan_changed"));
    assert_eq!(stub.state.lock().expect("stub state").create_ref_calls, 1);

    // Exhausting the bounded retries refuses without forcing.
    stub.set_update_failures(10, false);
    let (other_plan, _other_sha, other_branch) = render_plan(
        &running,
        "content/pages/other.md",
        "/other",
        "Other promise",
    )
    .await;
    let (status, refused) = running
        .invoke(
            "content.page_commit",
            TOKEN,
            json!({
                "repository_id": repository_id,
                "base": "main",
                "plan_document_id": other_plan,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "retry exhaustion refused: {refused}");
    assert_eq!(refused["type"], json!("non_fast_forward"));
    {
        let state = stub.state.lock().expect("stub state");
        assert_eq!(
            state.update_ref_bodies.len(),
            5,
            "two retried plans: 2 attempts + 3 attempts (initial + at most 2 retries)"
        );
        assert!(
            state
                .update_ref_bodies
                .iter()
                .all(|body| body["force"] == json!(false))
        );
        assert_eq!(
            state.refs.get(&other_branch).map(String::as_str),
            Some("base-2"),
            "the claimed branch stays at the claimed base and is never force-moved"
        );
        assert!(state.refs.contains_key(&branch));
        let _ = delivery_id;
    }

    // The generic update path refuses to rewrite server-owned page-plan metadata.
    let (status, refused) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({"id": plan_id, "meta": {"page_plan": {"tampered": true}}}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "page_plan meta tamper refused: {refused}");
    assert_eq!(refused["type"], json!("server_owned_meta"));

    // A tampered stored page plan fails the recomputed page_plan_sha integrity check.
    {
        let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped tx");
        sqlx::query(
            "UPDATE document SET meta = jsonb_set(meta, '{page_plan,title}', to_jsonb('Tampered'::text))
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&plan_id).expect("plan uuid"))
        .execute(&mut *tx)
        .await
        .expect("tamper the stored page plan");
        tx.commit().await.expect("commit tamper");
    }
    let (status, refused) = running
        .invoke(
            "content.page_commit",
            TOKEN,
            json!({
                "repository_id": repository_id,
                "base": "main",
                "plan_document_id": plan_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "tampered page plan refused: {refused}");
    assert_eq!(refused["errors"][0]["code"], json!("plan_integrity_failed"));
    running.shutdown().await;
}

// @verify=contentwp4.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn build_verify_one_pr_no_merge() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = GhStub::start().await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &stub.base)).await;
    let repository_id = repository(&pg, &seeded).await;
    let (plan_id, plan_sha, branch) =
        render_plan(&running, "content/pages/home.md", "/", "A clear promise").await;
    let (status, committed) = running
        .invoke(
            "content.page_commit",
            TOKEN,
            json!({
                "repository_id": repository_id,
                "base": "main",
                "plan_document_id": plan_id,
                "requires_approval": true
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_commit: {committed}");
    let delivery_id = output(&committed)["delivery_document_id"]
        .as_str()
        .expect("delivery id")
        .to_owned();
    let commit_sha = output(&committed)["commit_sha"]
        .as_str()
        .expect("commit sha")
        .to_owned();
    let qa_id = insert_qa(&pg, &seeded, &plan_sha, "pass", true).await;
    let base_input = json!({
        "delivery_document_id": delivery_id,
        "title": "content: deliver the checked page",
        "closes_issue": 2944,
        "story": story(),
        "dod_evidence": [{"scenario": "contentwp4.5", "evidence": "content_delivery::build_verify_one_pr_no_merge"}],
        "qa_report_document_id": qa_id,
    });

    // Missing checks refuse.
    let (status, refused) = running
        .invoke(
            "content.page_open_pr",
            TOKEN,
            base_input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "missing checks refused: {refused}");
    assert_eq!(refused["type"], json!("checks_not_ok"));

    // A failing check refuses naming the field.
    let mut input = base_input.clone();
    input["checks"] =
        json!({"copy": "ok", "evidence": "ok", "figure": "ok", "seo": "fail", "caveats": "ok"});
    let (status, refused) = running
        .invoke("content.page_open_pr", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 422, "failing check refused: {refused}");
    assert_eq!(refused["type"], json!("checks_not_ok"));
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("seo")
    );

    // A missing caveat refuses.
    let mut input = base_input.clone();
    input["checks"] = json!({"copy": "ok", "evidence": "ok", "figure": "ok", "seo": "ok"});
    let (status, refused) = running
        .invoke("content.page_open_pr", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 422, "missing caveat refused: {refused}");
    assert_eq!(refused["type"], json!("checks_not_ok"));
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("caveats")
    );

    // Missing QA report refuses.
    let mut input = base_input.clone();
    input["checks"] = ok_checks();
    input
        .as_object_mut()
        .unwrap()
        .remove("qa_report_document_id");
    let (status, refused) = running
        .invoke("content.page_open_pr", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 422, "missing QA report refused: {refused}");
    assert_eq!(refused["type"], json!("qa_report_required"));

    // A QA report bound to another plan sha refuses.
    let wrong_qa = insert_qa(&pg, &seeded, &"0".repeat(64), "pass", true).await;
    let mut input = base_input.clone();
    input["checks"] = ok_checks();
    input["qa_report_document_id"] = json!(wrong_qa);
    let (status, refused) = running
        .invoke("content.page_open_pr", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 422, "wrong-sha QA report refused: {refused}");
    assert_eq!(refused["type"], json!("qa_report_not_passing"));

    // A QA report whose recorded checks failed cannot claim pass.
    let failing_qa = insert_qa(&pg, &seeded, &plan_sha, "pass", false).await;
    let mut input = base_input.clone();
    input["checks"] = ok_checks();
    input["qa_report_document_id"] = json!(failing_qa);
    let (status, refused) = running
        .invoke("content.page_open_pr", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 422, "failing-check QA report refused: {refused}");
    assert_eq!(refused["type"], json!("qa_report_not_passing"));

    // A QA report missing a required check id cannot back caller-asserted "ok" strings.
    let incomplete_qa = insert_qa_document(
        &pg,
        &seeded,
        &plan_sha,
        json!({
            "schema": "content.qa_report/1",
            "page_plan_sha": plan_sha,
            "status": "pass",
            "source_commit": "sha",
            "checks": [{"name": "copy", "ok": true}, {"name": "seo", "ok": true}],
            "build_outputs_sha256": empty_build_outputs_digest(),
        }),
    )
    .await;
    let mut input = base_input.clone();
    input["checks"] = ok_checks();
    input["qa_report_document_id"] = json!(incomplete_qa);
    let (status, refused) = running
        .invoke("content.page_open_pr", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 422, "unbacked checks refused: {refused}");
    assert_eq!(refused["type"], json!("checks_not_ok"));

    // A QA report bound to a different build-outputs digest is refused.
    let wrong_digest_qa = insert_qa_document(
        &pg,
        &seeded,
        &plan_sha,
        json!({
            "schema": "content.qa_report/1",
            "page_plan_sha": plan_sha,
            "status": "pass",
            "source_commit": "sha",
            "checks": passing_qa_checks(),
            "build_outputs_sha256": "0".repeat(64),
        }),
    )
    .await;
    let mut input = base_input.clone();
    input["checks"] = ok_checks();
    input["qa_report_document_id"] = json!(wrong_digest_qa);
    let (status, refused) = running
        .invoke("content.page_open_pr", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 422, "wrong build digest refused: {refused}");
    assert_eq!(refused["type"], json!("qa_report_not_passing"));

    // Configured approval is required.
    let mut input = base_input.clone();
    input["checks"] = ok_checks();
    let (status, refused) = running
        .invoke("content.page_open_pr", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 403, "missing approval refused: {refused}");
    assert_eq!(refused["type"], json!("approval_required"));

    let target = conveyor_actions::content::delivery::delivery_gate_target(
        &delivery_id,
        &plan_sha,
        Some(&commit_sha),
    );
    let approval_id = request_and_approve(&running, "content.page_open_pr", &target).await;
    // A branch moved after approval is refused before any PR opens.
    stub.set_branch_head(&branch, "moved-sha");
    let mut input = base_input.clone();
    input["checks"] = ok_checks();
    input["approval_id"] = json!(approval_id);
    let (status, refused) = running
        .invoke(
            "content.page_open_pr",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "moved branch refused: {refused}");
    assert_eq!(refused["type"], json!("branch_head_mismatch"));
    assert_eq!(stub.state.lock().expect("stub state").pulls.len(), 0);
    stub.set_branch_head(&branch, &commit_sha);
    let (status, opened) = running
        .invoke(
            "content.page_open_pr",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_open_pr: {opened}");
    let out = output(&opened);
    let pr_number = out["pr_number"].as_u64().expect("pr number");
    assert_eq!(out["adopted"], json!(false));
    assert_eq!(out["draft"], json!(false));
    assert_eq!(out["merged"], json!(false));
    assert_eq!(out["plan_sha"], json!(plan_sha));
    let body = out["body"].as_str().expect("pr body");
    assert!(body.contains("As a tenant content owner"), "{body}");
    assert!(body.contains("contentwp4.5"), "{body}");
    assert!(body.contains(&format!("plan: `{plan_sha}`")), "{body}");
    assert!(body.contains("Closes #2944"), "{body}");
    {
        let state = stub.state.lock().expect("stub state");
        assert_eq!(state.pulls.len(), 1, "exactly one PR");
        assert_eq!(state.merge_rest_calls, 0, "never merges");
        assert_eq!(state.graphql_enqueues, 0, "never enqueues a merge");
    }

    // A repeat adopts the same PR, never opening a second one.
    let (status, adopted) = running
        .invoke("content.page_open_pr", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "adopt content.page_open_pr: {adopted}");
    assert_eq!(output(&adopted)["adopted"], json!(true));
    assert_eq!(output(&adopted)["pr_number"], json!(pr_number));
    assert_eq!(stub.state.lock().expect("stub state").pulls.len(), 1);

    // A changed plan on the open branch is refused.
    stub.set_pull_body(pr_number, "plan: `deadbeef`\n");
    let mut input = base_input.clone();
    input["checks"] = ok_checks();
    input["approval_id"] = json!(approval_id);
    let (status, refused) = running
        .invoke("content.page_open_pr", TOKEN, input, None, None, None)
        .await;
    assert_eq!(
        status, 409,
        "changed plan on open branch refused: {refused}"
    );
    assert_eq!(refused["type"], json!("adopted_plan_changed"));
    assert_eq!(stub.state.lock().expect("stub state").pulls.len(), 1);

    // A passing-looking QA report cannot override a server-side deterministic check failure.
    let (unsafe_plan, unsafe_sha, _unsafe_branch) = render_plan_with_body(
        &running,
        "content/pages/unsafe.md",
        "/unsafe",
        "Unsafe page",
        "See /api/internal/secret for details",
    )
    .await;
    let (status, committed_unsafe) = running
        .invoke(
            "content.page_commit",
            TOKEN,
            json!({
                "repository_id": repository_id,
                "base": "main",
                "plan_document_id": unsafe_plan
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "unsafe page commit: {committed_unsafe}");
    let unsafe_delivery_id = output(&committed_unsafe)["delivery_document_id"]
        .as_str()
        .expect("unsafe delivery id")
        .to_owned();
    let unsafe_qa = insert_qa(&pg, &seeded, &unsafe_sha, "pass", true).await;
    let (status, refused) = running
        .invoke(
            "content.page_open_pr",
            TOKEN,
            json!({
                "delivery_document_id": unsafe_delivery_id,
                "story": story(),
                "dod_evidence": [{"scenario": "contentwp4.5", "evidence": "server recompute"}],
                "checks": ok_checks(),
                "qa_report_document_id": unsafe_qa,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "unsafe copy recomputation refused: {refused}");
    assert_eq!(refused["type"], json!("checks_not_ok"));
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("copy"),
        "{refused}"
    );

    // A caller cannot compose a forged passing QA report document.
    let (status, refused) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({
                "title": "Forged QA report",
                "body": "# QA report\n",
                "meta": {"qa_report": {
                    "schema": "content.qa_report/1",
                    "page_plan_sha": plan_sha,
                    "status": "pass"
                }}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "forged QA report compose refused: {refused}");
    assert_eq!(refused["type"], json!("server_owned_meta"));
    running.shutdown().await;
}

/// Commit the default page on `repository_id`, returning `(delivery_id, plan_sha)`.
async fn commit_page(running: &support::Running, repository_id: Uuid) -> (String, String) {
    let (plan_id, plan_sha, _branch) =
        render_plan(running, "content/pages/home.md", "/", "A clear promise").await;
    let (status, committed) = running
        .invoke(
            "content.page_commit",
            TOKEN,
            json!({
                "repository_id": repository_id,
                "base": "main",
                "plan_document_id": plan_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_commit: {committed}");
    let delivery_id = output(&committed)["delivery_document_id"]
        .as_str()
        .expect("delivery id")
        .to_owned();
    (delivery_id, plan_sha)
}

/// A line from inside the runtime-generated test key: its presence proves the key leaked.
fn key_line() -> String {
    blog_support::test_private_key_pem()
        .lines()
        .nth(1)
        .expect("a key body line")
        .to_owned()
}

/// A sealed GitHub App credential mints an installation token; the JSON never reaches the wire.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_pr_with_an_app_credential_mints_and_never_sends_the_json() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = GhStub::start().await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &stub.base)).await;
    let credential = blog_support::app_credential_json();
    let repository_id =
        repository_with_credential(&pg, &seeded, credential.as_bytes(), Some("131797507")).await;
    let key_line = key_line();

    let (delivery_id, plan_sha) = commit_page(&running, repository_id).await;
    let commit_calls = stub.take_calls();
    open_pr_flow(&pg, &seeded, &running, &delivery_id, &plan_sha).await;
    let open_calls = stub.take_calls();

    let mints: Vec<_> = open_calls
        .iter()
        .filter(|call| call.path == INSTALLATION_MINT)
        .collect();
    assert_eq!(mints.len(), 1, "one mint for content.page_open_pr");
    assert_eq!(mints[0].method, "POST");
    assert!(
        mints[0]
            .authorization
            .as_deref()
            .is_some_and(|value| value.starts_with("Bearer eyJ")),
        "the mint carries the App JWT"
    );
    assert!(
        open_calls
            .iter()
            .any(|call| call.method == "POST" && call.path.ends_with("/pulls")),
        "the PR was opened"
    );
    for call in open_calls
        .iter()
        .filter(|call| call.path.starts_with("/repos/"))
    {
        assert_eq!(
            call.authorization.as_deref(),
            Some("Bearer ghs_installation_token"),
            "{} {}",
            call.method,
            call.path
        );
    }
    for call in commit_calls.iter().chain(&open_calls) {
        assert!(
            !call.wire.contains("private_key_pem") && !call.wire.contains(&key_line),
            "{} {} carried the App credential",
            call.method,
            call.path
        );
    }
    running.shutdown().await;
}

/// A raw token is still sent as the bearer, with no App call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_pr_with_a_raw_token_sends_it_as_the_bearer() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = GhStub::start().await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &stub.base)).await;
    let repository_id = repository(&pg, &seeded).await;
    let (delivery_id, plan_sha) = commit_page(&running, repository_id).await;
    stub.take_calls();
    open_pr_flow(&pg, &seeded, &running, &delivery_id, &plan_sha).await;
    let calls = stub.take_calls();
    assert!(!calls.is_empty());
    for call in &calls {
        assert!(!call.path.starts_with("/app"), "{}", call.path);
        assert_eq!(
            call.authorization.as_deref(),
            Some("Bearer test-delivery-token"),
            "{} {}",
            call.method,
            call.path
        );
    }
    running.shutdown().await;
}

/// A repository bound to another installation is refused before any GitHub call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_pr_refuses_a_mismatched_installation() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = GhStub::start().await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &stub.base)).await;
    let credential = blog_support::app_credential_json();
    let repository_id =
        repository_with_credential(&pg, &seeded, credential.as_bytes(), Some("131797507")).await;
    let (delivery_id, plan_sha) = commit_page(&running, repository_id).await;

    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    sqlx::query("UPDATE repository SET installation_ref = '999' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(repository_id)
        .execute(&mut *tx)
        .await
        .expect("rebind the installation");
    tx.commit().await.expect("commit rebind");
    let qa_id = insert_qa(&pg, &seeded, &plan_sha, "pass", true).await;
    stub.take_calls();

    let (status, refused) = running
        .invoke(
            "content.page_open_pr",
            TOKEN,
            json!({
                "delivery_document_id": delivery_id,
                "story": story(),
                "dod_evidence": [{"scenario": "contentwp4.5", "evidence": "installation mismatch"}],
                "checks": ok_checks(),
                "qa_report_document_id": qa_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "mismatched installation refused: {refused}");
    assert_eq!(refused["type"], json!("publish_not_configured"));
    let rendered = refused.to_string();
    assert!(!rendered.contains("private_key_pem"));
    assert!(!rendered.contains(&key_line()));
    assert!(stub.take_calls().is_empty(), "no GitHub call was made");
    running.shutdown().await;
}

/// The tenant `github.token` client mints from an App credential too.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_tenant_read_client_accepts_an_app_credential() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = GhStub::start().await;
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.token",
        blog_support::app_credential_json().as_bytes(),
        "tenant",
    )
    .await
    .expect("the tenant App credential");
    let github = conveyor_actions::content::common::tenant_github_read_tx(
        &mut tx,
        seeded.tenant,
        &stub.base,
        "content.public_link_check",
    )
    .await
    .unwrap_or_else(|error| panic!("client refused: {} — {}", error.code, error.detail));
    let repo = conveyor_actions::integrations::github::RepoRef::parse_slug("acme/site")
        .expect("the repository slug");
    github
        .repository_metadata(&repo)
        .await
        .expect("the metadata read");
    let calls = stub.take_calls();
    assert_eq!(calls.len(), 2, "one mint, one read: {}", calls.len());
    assert_eq!(calls[0].path, INSTALLATION_MINT);
    assert_eq!(
        calls[1].authorization.as_deref(),
        Some("Bearer ghs_installation_token")
    );
    assert!(
        calls
            .iter()
            .all(|call| !call.wire.contains("private_key_pem"))
    );
}

// @verify=contentwp4.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_approval_merge_cleanup() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = GhStub::start().await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &stub.base)).await;
    let repository_id = repository(&pg, &seeded).await;
    let (plan_id, plan_sha, branch) =
        render_plan(&running, "content/pages/home.md", "/", "A clear promise").await;
    let (status, committed) = running
        .invoke(
            "content.page_commit",
            TOKEN,
            json!({
                "repository_id": repository_id,
                "base": "main",
                "plan_document_id": plan_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_commit: {committed}");
    let delivery_id = output(&committed)["delivery_document_id"]
        .as_str()
        .expect("delivery id")
        .to_owned();
    let commit_sha = output(&committed)["commit_sha"]
        .as_str()
        .expect("commit sha")
        .to_owned();
    let pr_number = open_pr_flow(&pg, &seeded, &running, &delivery_id, &plan_sha).await;
    let head_sha = stub
        .state
        .lock()
        .expect("stub state")
        .refs
        .get(&branch)
        .cloned()
        .expect("branch head");
    stub.set_check_runs(
        &head_sha,
        vec![json!({"name": "ci", "status": "completed", "conclusion": "success"})],
    );

    // Status is one bounded read: branch head, PR state and check runs, no wait loop.
    let (status, reported) = running
        .invoke(
            "content.page_status",
            TOKEN,
            json!({"delivery_document_id": delivery_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_status: {reported}");
    let out = output(&reported);
    assert_eq!(out["bounded"], json!(true));
    assert_eq!(out["reads"], json!(3));
    assert_eq!(out["head_sha"], json!(head_sha));
    assert_eq!(out["pr_number"], json!(pr_number));
    assert_eq!(out["pr_state"], json!("open"));
    assert_eq!(out["merged"], json!(false));
    assert_eq!(out["checks_ok"], json!(true));
    assert_eq!(out["pending_checks"], json!(0));
    assert_eq!(out["check_runs"].as_array().map(Vec::len), Some(1));
    assert_eq!(stub.state.lock().expect("stub state").check_run_reads, 1);

    let target = conveyor_actions::content::delivery::delivery_gate_target(
        &delivery_id,
        &plan_sha,
        Some(&commit_sha),
    );

    // Merge without approval is refused (never automatic).
    let (status, refused) = running
        .invoke(
            "content.page_merge",
            TOKEN,
            json!({"delivery_document_id": delivery_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "merge without approval refused: {refused}");
    assert_eq!(refused["type"], json!("approval_required"));
    assert_eq!(stub.state.lock().expect("stub state").graphql_enqueues, 0);

    // Self-approval is refused.
    let self_gate = self_approve_gate(&pg, &seeded, &running, "content.page_merge", &target).await;
    let (status, refused) = running
        .invoke(
            "content.page_merge",
            TOKEN,
            json!({"delivery_document_id": delivery_id, "approval_id": self_gate}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "self-approved merge refused: {refused}");
    assert_eq!(refused["type"], json!("self_approved"));
    assert_eq!(stub.state.lock().expect("stub state").graphql_enqueues, 0);

    // A branch moved after the merge approval is refused and never enqueued.
    let merge_gate = request_and_approve(&running, "content.page_merge", &target).await;
    stub.set_branch_head(&branch, "moved-sha");
    let (status, refused) = running
        .invoke(
            "content.page_merge",
            TOKEN,
            json!({"delivery_document_id": delivery_id, "approval_id": merge_gate}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "moved branch merge refused: {refused}");
    assert_eq!(refused["type"], json!("branch_head_mismatch"));
    assert_eq!(stub.state.lock().expect("stub state").graphql_enqueues, 0);
    stub.set_branch_head(&branch, &head_sha);

    // An explicit approved gate enqueues on the merge queue (never a direct merge).
    let (status, merged) = running
        .invoke(
            "content.page_merge",
            TOKEN,
            json!({"delivery_document_id": delivery_id, "approval_id": merge_gate}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_merge: {merged}");
    let out = output(&merged);
    assert_eq!(out["queued"], json!(true));
    assert_eq!(out["merge_queue"], json!(true));
    assert_eq!(out["automatic"], json!(false));
    assert_eq!(out["state"], json!("QUEUED"));
    assert_eq!(out["position"], json!(1));
    assert_eq!(out["approval_id"], json!(merge_gate.to_string()));
    {
        let state = stub.state.lock().expect("stub state");
        assert_eq!(state.graphql_enqueues, 1);
        assert_eq!(state.merge_rest_calls, 0);
    }

    // Cleanup refuses self-approval, then refuses before merge, then removes the branch after.
    let self_cleanup =
        self_approve_gate(&pg, &seeded, &running, "content.page_cleanup", &target).await;
    let (status, refused) = running
        .invoke(
            "content.page_cleanup",
            TOKEN,
            json!({"delivery_document_id": delivery_id, "approval_id": self_cleanup}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "self-approved cleanup refused: {refused}");
    assert_eq!(refused["type"], json!("self_approved"));

    let cleanup_gate = request_and_approve(&running, "content.page_cleanup", &target).await;
    let (status, refused) = running
        .invoke(
            "content.page_cleanup",
            TOKEN,
            json!({"delivery_document_id": delivery_id, "approval_id": cleanup_gate}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "cleanup before merge refused: {refused}");
    assert_eq!(refused["type"], json!("not_merged"));
    assert_eq!(stub.state.lock().expect("stub state").delete_calls, 0);

    stub.mark_merged(pr_number, "merge-sha-1");
    let (status, cleaned) = running
        .invoke(
            "content.page_cleanup",
            TOKEN,
            json!({"delivery_document_id": delivery_id, "approval_id": cleanup_gate}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_cleanup: {cleaned}");
    let out = output(&cleaned);
    assert_eq!(out["removed"], json!(true));
    assert_eq!(out["merged"], json!(true));
    assert_eq!(out["status"], json!("closed"));
    assert_eq!(out["merge_commit_sha"], json!("merge-sha-1"));
    assert!(
        out["retention_policy"]
            .as_str()
            .unwrap_or_default()
            .contains("retained")
    );
    {
        let state = stub.state.lock().expect("stub state");
        assert_eq!(state.delete_calls, 1);
        assert!(!state.refs.contains_key(&branch), "head branch removed");
    }
    let (status, stored) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": delivery_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get delivery: {stored}");
    assert_eq!(
        output(&stored)["meta"]["content_delivery"]["status"],
        json!("closed")
    );
    assert!(
        output(&stored)["meta"]["content_delivery"]["retention_policy"]
            .as_str()
            .unwrap_or_default()
            .contains("retained")
    );

    // The generic update path refuses to rewrite the delivery record metadata.
    let stored_version = output(&stored)["version"]
        .as_i64()
        .expect("delivery document version");
    let precondition = format!("\"{stored_version}\"");
    let (status, refused) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({"id": delivery_id, "meta": {"content_delivery": {"branch": "main"}}}),
            Some(&precondition),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "delivery meta tamper refused: {refused}");
    assert_eq!(refused["type"], json!("server_owned_meta"));

    // A tampered delivery record (branch rewritten to main) fails the integrity binding before
    // any read or cleanup can act on it.
    {
        let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped tx");
        sqlx::query(
            "UPDATE document SET meta = jsonb_set(meta, '{content_delivery,branch}', to_jsonb('main'::text))
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&delivery_id).expect("delivery uuid"))
        .execute(&mut *tx)
        .await
        .expect("tamper the delivery record");
        tx.commit().await.expect("commit tamper");
    }
    let (status, refused) = running
        .invoke(
            "content.page_status",
            TOKEN,
            json!({"delivery_document_id": delivery_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "tampered delivery record refused: {refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("delivery_integrity_failed")
    );
    running.shutdown().await;
}

/// @verify=PROTMERGE.5 — the content merge gate does not stand in for the protected-path approval
/// (#4607).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn page_merge_needs_the_protected_path_approval() {
    const PROTECTED_GATE: &str = "dev.protected_paths";
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = GhStub::start().await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &stub.base)).await;
    let repository_id = repository(&pg, &seeded).await;
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    store::development::set_gate_set_tx(
        &mut tx,
        seeded.tenant,
        repository_id,
        &json!(["content/pages/**"]),
        &json!([]),
        false,
        None,
    )
    .await
    .expect("protect the pages");
    tx.commit().await.expect("commit");
    stub.state.lock().expect("stub state").files =
        vec![json!({"filename": "content/pages/home.md", "status": "added"})];

    let (delivery_id, plan_sha) = commit_page(&running, repository_id).await;
    let pr_number = open_pr_flow(&pg, &seeded, &running, &delivery_id, &plan_sha).await;
    let (branch, head) = {
        let state = stub.state.lock().expect("stub state");
        let branch = state
            .pulls
            .iter()
            .find(|pull| pull.number == pr_number)
            .expect("the opened pull request")
            .branch
            .clone();
        let head = state.refs.get(&branch).cloned().expect("the branch head");
        (branch, head)
    };
    let merge_target = conveyor_actions::content::delivery::delivery_gate_target(
        &delivery_id,
        &plan_sha,
        Some(&head),
    );
    let merge_gate = request_and_approve(&running, "content.page_merge", &merge_target).await;
    let merge = || {
        running.invoke(
            "content.page_merge",
            TOKEN,
            json!({"delivery_document_id": delivery_id, "approval_id": merge_gate}),
            None,
            None,
            None,
        )
    };

    let target = format!("acme/site#{pr_number}@{head}:main");
    let (status, refused) = merge().await;
    assert_eq!(status, 409, "{branch}: {refused}");
    assert_eq!(refused["type"], json!("dev_gate_protected"), "{refused}");
    let detail = refused["detail"].as_str().expect("detail");
    assert!(detail.contains("content/pages/home.md"), "{detail}");
    assert!(detail.contains(&target), "{detail}");

    self_approve_gate(&pg, &seeded, &running, PROTECTED_GATE, &target).await;
    let (status, refused) = merge().await;
    assert_eq!(
        status, 409,
        "the author's approval does not count: {refused}"
    );
    assert_eq!(refused["type"], json!("dev_gate_protected"), "{refused}");
    assert_eq!(stub.state.lock().expect("stub state").graphql_enqueues, 0);

    request_and_approve(&running, PROTECTED_GATE, &target).await;
    let (status, merged) = merge().await;
    assert_eq!(status, 200, "content.page_merge: {merged}");
    assert_eq!(stub.state.lock().expect("stub state").graphql_enqueues, 1);
    running.shutdown().await;
}

/// @verify=PROTMERGE.22 — the content merge gate counts only an account registered as a person
/// (#4607 with #4616).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn page_merge_needs_a_registered_person_behind_its_gate() {
    use crate::protected_merge::register_reviewer;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = GhStub::start().await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &stub.base)).await;
    let repository_id = repository(&pg, &seeded).await;
    let (delivery_id, plan_sha) = commit_page(&running, repository_id).await;
    let pr_number = open_pr_flow(&pg, &seeded, &running, &delivery_id, &plan_sha).await;
    let head = {
        let state = stub.state.lock().expect("stub state");
        let pull = state
            .pulls
            .iter()
            .find(|pull| pull.number == pr_number)
            .expect("the opened pull request");
        state
            .refs
            .get(&pull.branch)
            .cloned()
            .expect("the branch head")
    };
    let target = conveyor_actions::content::delivery::delivery_gate_target(
        &delivery_id,
        &plan_sha,
        Some(&head),
    );
    let gate = request_and_approve(&running, "content.page_merge", &target).await;
    let merge = || {
        running.invoke(
            "content.page_merge",
            TOKEN,
            json!({"delivery_document_id": delivery_id, "approval_id": gate}),
            None,
            None,
            None,
        )
    };

    // The decision is stored as a person's; the account became an agent afterwards.
    register_reviewer(&pg, "agent").await;
    let (status, refused) = merge().await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], json!("approval_not_human"), "{refused}");
    assert_eq!(stub.state.lock().expect("stub state").graphql_enqueues, 0);

    register_reviewer(&pg, "human").await;
    let (status, merged) = merge().await;
    assert_eq!(status, 200, "a person's approval counts: {merged}");
    assert_eq!(stub.state.lock().expect("stub state").graphql_enqueues, 1);
    running.shutdown().await;
}
