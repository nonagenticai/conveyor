#![allow(dead_code)]
//! CONTENT WP5 (conveyor#2945) — the end-to-end deterministic vertical slice and the M1/M2
//! orchestration slice proof.
//!
//! `@verify=contentwp5.6` `deterministic_vertical_slice`: a fixture content brief, pinned evidence
//! and the `homepage_manifest_v1` adapter contract fixture run through the deterministic pipeline
//! without an LLM workflow — rendered source, figures, deterministic checks, QA report,
//! build/verify report and one PR recorded with plan sha, hashes and commands; gate refusals are
//! demonstrated for a missing caveat, a stale figure, a failed QA and a failing verify; no merge
//! is performed.
//! `@verify=contentwp5.7` `orchestration_slice_proof`: the seeded `content.publication` workflow
//! and fixture channel briefs; a correction supersedes a brief claim before delivery, the
//! newsletter send refuses without a distinct approval, the video-input pack hands off without
//! rendering and the workbench reads status through actions only; the recorded run cites the M1
//! and M2 units with no unverified channel action and no merge performed.
//!
//! Run with `conveyor-actions --test content_e2e`.

use crate::support;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::to_bytes;
use axum::extract::Request;
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use conveyor_actions::content::evidence::{EvidenceLedger, claim_is_citable};
use conveyor_domain::process::ActionFacts;
use conveyor_store as store;
use conveyor_workflow::{Definition, PublishFacts, validate_publish};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const REPO: &str = "acme/site";
const PR_URL: &str = "https://github.example/acme/site/pull/100";

/// One test at a time: `CONVEYOR_GITHUB_API_BASE` is process-global for the content evidence
/// ingest path, and the two slice tests share this binary.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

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

#[derive(Default)]
struct StubState {
    base_head: String,
    commits: BTreeMap<String, String>,
    trees: BTreeMap<String, BTreeMap<String, String>>,
    blobs: BTreeMap<String, Vec<u8>>,
    files: BTreeMap<String, Vec<u8>>,
    refs: BTreeMap<String, String>,
    pulls: Vec<StubPull>,
    check_runs: BTreeMap<String, Vec<Value>>,
    next: u64,
    create_ref_calls: usize,
    merge_rest_calls: usize,
    graphql_enqueues: usize,
    hits: usize,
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

    fn set_file(&self, path: &str, body: &[u8]) {
        self.state
            .lock()
            .expect("stub state")
            .files
            .insert(path.to_owned(), body.to_vec());
    }

    fn set_branch_head(&self, branch: &str, sha: &str) {
        self.state
            .lock()
            .expect("stub state")
            .refs
            .insert(branch.to_owned(), sha.to_owned());
    }

    fn hit_count(&self) -> usize {
        self.state.lock().expect("stub state").hits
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
    let body_bytes = to_bytes(request.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let body: Value = if body_bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&body_bytes).unwrap_or(Value::Null)
    };
    let mut state = stub.state.lock().expect("stub state");
    state.hits += 1;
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
    // Repository contents (pinned evidence ingest).
    if method == "GET" && segments[3] == "contents" && segments.len() >= 5 {
        let file_path = segments[4..].join("/");
        if let Some(bytes) = state.files.get(&file_path) {
            let sha = format!("blob-{}", file_path.replace('/', "-"));
            let content = base64::engine::general_purpose::STANDARD.encode(bytes);
            return Some((
                200,
                json!({
                    "type": "file",
                    "path": file_path,
                    "sha": sha,
                    "encoding": "base64",
                    "content": content,
                }),
            ));
        }
        return Some((404, json!({"message": "Not Found"})));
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
                    "base": {"ref": pull.base, "label": format!("acme:{}", pull.base)},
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
                "html_url": pull.html_url,
                "head": {"sha": sha, "ref": pull.branch, "label": format!("acme:{}", pull.branch)},
                "base": {"ref": pull.base, "label": format!("acme:{}", pull.base)},
            }),
        ));
    }
    if rest.len() == 3 && rest[0] == "commits" && rest[2] == "check-runs" && method == "GET" {
        let runs = state.check_runs.get(rest[1]).cloned().unwrap_or_default();
        let total = runs.len();
        return Some((200, json!({"total_count": total, "check_runs": runs})));
    }
    if rest.len() >= 2 && rest[0] == "git" {
        match (method, rest[1]) {
            ("GET", "ref") if rest.len() >= 4 && rest[2] == "heads" => {
                let branch = rest[3..].join("/");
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
            ("PATCH", "refs") if rest.len() >= 4 && rest[2] == "heads" => {
                let branch = rest[3..].join("/");
                let sha = body.get("sha").and_then(Value::as_str)?.to_owned();
                state.refs.insert(branch.clone(), sha);
                return Some((200, json!({"ref": format!("refs/heads/{branch}")})));
            }
            ("DELETE", "refs") if rest.len() >= 4 && rest[2] == "heads" => {
                let branch = rest[3..].join("/");
                state.refs.remove(&branch);
                return Some((204, Value::Null));
            }
            ("GET", "commits") if rest.len() == 3 => {
                return state
                    .commits
                    .get(rest[2])
                    .map(|tree| (200, json!({"tree": {"sha": tree}})));
            }
            ("GET", "trees") if rest.len() == 3 => {
                return state.trees.get(rest[2]).map(|entries| {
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
                return state.blobs.get(rest[2]).map(|bytes| {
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
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.delivery",
        b"test-delivery-token",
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
            installation_ref: None,
            credential_secret_id: Some(secret.id),
        },
    )
    .await
    .expect("the repository row");
    tx.commit().await.expect("commit repository");
    repo.id
}

async fn seed_sender(pg: &support::Pg, seeded: &support::Seeded, api_base: &str) {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "microsoft365.send",
        b"test-m365-token",
        "tenant",
    )
    .await
    .expect("the sender credential secret");
    sqlx::query(
        "INSERT INTO email_sender
             (tenant_id, provider, from_address, from_name, reply_to, sending_domain,
              api_base, credential_secret_id)
         VALUES ($1, 'microsoft365', 'george@nonagentic.ai', 'George Dekker',
                 'reply@nonagentic.ai', 'nonagentic.ai', $2, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(api_base)
    .bind(secret.id)
    .execute(&mut *tx)
    .await
    .expect("insert the sender config");
    tx.commit().await.expect("commit the sender config");
}

/// Record a positive server-side consent record for `address` using the existing lead flow.
async fn seed_server_consent(running: &support::Running, address: &str) {
    let (status, captured) = running
        .invoke(
            "lead.capture",
            TOKEN,
            json!({
                "address": address,
                "source": "content-e2e",
                "consent_to_contact": true
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.capture {address}: {captured}");
    let card_id = output(&captured)["card_id"]
        .as_str()
        .expect("lead card id")
        .to_owned();
    let (status, qualified) = running
        .invoke(
            "lead.qualify",
            TOKEN,
            json!({
                "card_id": card_id,
                "criteria": [{"key": "consent", "weight": 100, "passed": true, "evidence": "recorded opt-in"}],
                "threshold": 50
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.qualify {address}: {qualified}");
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

fn website_brief_meta(caveats: &[&str]) -> Value {
    json!({"content_brief": {
        "schema": "content.content_brief/1",
        "channel": "website",
        "audience": "Tenant content owners",
        "goals": ["Prove the deterministic content vertical slice"],
        "claims": ["One governed lane delivers checked content"],
        "caveats": caveats,
        "i18n": "en_only",
        "target": {
            "repository_id": "repo-1",
            "adapter": "homepage_manifest_v1",
            "base": "main",
            "page_path": "content/pages/home.md",
            "route": "/"
        }
    }})
}

fn website_spec_meta(brief_id: &str, ledger_id: &str, figure_plan_id: Option<&str>) -> Value {
    let mut spec = json!({
        "schema": "site.page_spec/2",
        "domain": "merqi.nl",
        "channel": "website",
        "locale": "en-GB",
        "i18n": "en_only",
        "brief": {"document_id": brief_id, "summary": "Prove the deterministic vertical slice"},
        "evidence": {"ledger_document_id": ledger_id},
        "target": {
            "repository_id": "repo-1",
            "adapter": "homepage_manifest_v1",
            "base": "main",
            "page_path": "content/pages/home.md",
            "route": "/",
            "asset_root": "assets/pages/",
            "index_entry": "content/index.json"
        },
        "blocks": [{"id": "hero", "kind": "hero", "title": "A clear promise", "body": "Checked copy."}],
        "links": [{"kind": "internal", "label": "Home", "href": "/"}]
    });
    if let Some(figure_plan_id) = figure_plan_id {
        spec["figure_plan_document_id"] = json!(figure_plan_id);
    }
    json!({"page_spec": spec})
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

fn passing_qa_checks() -> Value {
    json!([
        {"name": "copy", "ok": true},
        {"name": "evidence", "ok": true},
        {"name": "figure", "ok": true},
        {"name": "seo", "ok": true},
        {"name": "caveats", "ok": true}
    ])
}

fn qa_report_value(
    plan_sha: &str,
    build_outputs_sha256: &str,
    status: &str,
    checks: Value,
    artifacts: Value,
) -> Value {
    json!({
        "schema": "content.qa_report/1",
        "page_plan_sha": plan_sha,
        "status": status,
        "source_commit": COMMIT,
        "profile": {"name": "content.qa", "runner": "content.qa_record", "render_path": "content.qa_record"},
        "viewports": ["desktop"],
        "checks": checks,
        "checklist_version": "content.checklist/1",
        "build_outputs_sha256": build_outputs_sha256,
        "caveats": ["Benchmarks are not official ranks; reference only."],
        "artifacts": artifacts
    })
}

fn ok_checks() -> Value {
    json!({"copy": "ok", "evidence": "ok", "figure": "ok", "seo": "ok", "caveats": "ok"})
}

fn story() -> Value {
    json!({
        "role": "tenant content owner",
        "capability": "deliver checked content through one governed lane",
        "value": "no channel receives unreviewed content"
    })
}

fn sha256(text: &str) -> String {
    conveyor_actions::spec::sha256_hex(text.as_bytes())
}

/// The seeded `content.publication` workflow passes the same publish validator the publish path
/// uses against the compiled registry and the tenant's gate vocabulary.
fn assert_content_publication_workflow_publishes() -> Definition {
    const WORKFLOWS_YAML: &str = include_str!("../../../seed/processes/workflows/catalogue.yaml");
    assert!(
        WORKFLOWS_YAML.contains("key: content.publication"),
        "the seeded workflow catalogue carries content.publication"
    );
    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Value,
    }
    let envelope: Envelope =
        serde_saphyr::from_str(WORKFLOWS_YAML).expect("the workflow seed parses");
    let spec = envelope
        .workflows
        .into_iter()
        .find(|spec| spec.key == "content.publication")
        .expect("content.publication is seeded");
    let definition =
        Definition::decode(&serde_json::to_vec(&spec.definition).expect("definition serialises"))
            .expect("content.publication decodes");
    let actions: Vec<ActionFacts> = conveyor_actions::registry::registry()
        .iter()
        .map(|spec| ActionFacts {
            name: spec.name.to_string(),
            idempotent: spec.idempotent,
        })
        .collect();
    let gates = vec!["human_approval".to_owned()];
    validate_publish(
        &definition,
        &PublishFacts {
            actions: &actions,
            procedures: &[],
            gates: &gates,
        },
    )
    .expect("content.publication passes the publish validator");
    definition
}

fn newsletter_brief_meta() -> Value {
    json!({"content_brief": {
        "schema": "content.content_brief/1",
        "channel": "newsletter",
        "audience": "Tenant content owners",
        "goals": ["Send the December newsletter issue"],
        "claims": ["Checked content is delivered behind approval"],
        "caveats": ["Unsubscribe at any time."],
        "i18n": "en_only",
        "target": {
            "repository_id": "repo-1",
            "adapter": "newsletter_issue",
            "base": "main",
            "issue_id": "2026-12",
            "route": "/newsletter/2026-12"
        }
    }})
}

fn newsletter_issue_meta(brief_id: &str) -> Value {
    json!({
        "page_spec": {
            "schema": "site.page_spec/2",
            "domain": "merqi.nl",
            "channel": "newsletter",
            "locale": "en-GB",
            "i18n": "en_only",
            "brief": {"document_id": brief_id, "summary": "December newsletter issue"},
            "target": {
                "repository_id": "repo-1",
                "adapter": "newsletter_issue",
                "base": "main",
                "issue_id": "2026-12",
                "route": "/newsletter/2026-12"
            },
            "blocks": [{"id": "body", "kind": "prose", "body": "The December issue."}],
            "assets": [],
            "links": []
        },
        "newsletter_issue": {
            "schema": "content.newsletter_issue/1",
            "subject": "December content update",
            "recipients": ["alice@example.com", "bob@example.com"],
            "plain_text": "Hello, this is the December content update.",
            "html_body": "<p>Hello, this is the December content update.</p>",
            "consent_policy": "explicit_opt_in",
            "caveats": ["Unsubscribe at any time."]
        }
    })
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

// ── contentwp5.6 — the M1 deterministic vertical slice ───────────────────────────────────

// @verify=contentwp5.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn deterministic_vertical_slice() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = GhStub::start().await;
    support::set_env("CONVEYOR_GITHUB_API_BASE", &stub.base);
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &stub.base)).await;
    let repository_id = repository(&pg, &seeded).await;

    // 1. Pinned evidence: the ingest pins the full commit, path and sha256.
    let pinned = "# Pinned report\n\nThe measured pass rate is 0.82.\n";
    stub.set_file("docs/evidence/report.md", pinned.as_bytes());
    let (status, ingested) = running
        .invoke(
            "content.evidence_ingest",
            TOKEN,
            json!({
                "repository": REPO,
                "ref": "refs/heads/main",
                "commit": COMMIT,
                "paths": ["docs/evidence/report.md"],
                "title": "Vertical slice pinned evidence"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.evidence_ingest: {ingested}");
    let ingest_out = output(&ingested);
    let ledger_id = ingest_out["document_id"]
        .as_str()
        .expect("ledger document id")
        .to_owned();
    let ledger_content_hash = ingest_out["content_hash"]
        .as_str()
        .expect("ledger content hash")
        .to_owned();
    assert_eq!(ingest_out["created"], json!(true));
    assert_eq!(ingest_out["absent_paths"], json!([]));
    let pinned_source = &ingest_out["ledger"]["sources"][0];
    assert_eq!(pinned_source["repository"], json!(REPO));
    assert_eq!(pinned_source["commit"], json!(COMMIT));
    assert_eq!(pinned_source["sha256"], json!(sha256(pinned)));

    // 2. Figures: a chart rendered from a ledger with data metrics records the figure plan.
    let chart_ledger = compose(
        &running,
        "Chart data ledger",
        "# Chart data\n",
        json!({"evidence_ledger": {
            "schema": "content.evidence_ledger/1",
            "sources": [],
            "claims": [{"id": "claim-current", "text": "Pass rate is 0.82", "status": "verified", "evidence": []}],
            "data": {"metrics": {"pass_rate": 0.82, "baseline": 0.70}}
        }}),
    )
    .await;
    let (status, chart) = running
        .invoke(
            "content.render_chart",
            TOKEN,
            json!({
                "id": "chart-bar",
                "ledger_document_id": chart_ledger,
                "chart_type": "bar",
                "title": "Pass rate",
                "series": [{
                    "name": "study",
                    "points": [
                        {"label": "Pass", "field": "metrics.pass_rate"},
                        {"label": "Baseline", "field": "metrics.baseline"}
                    ]
                }],
                "alt": "Bar chart comparing the pass rate with the baseline",
                "caption": "Pass rate against the baseline",
                "section_id": "results",
                "width": 640,
                "height": 360
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.render_chart: {chart}");
    let chart_out = output(&chart);
    let figure_plan_id = chart_out["figure_plan_document_id"]
        .as_str()
        .expect("figure plan document id")
        .to_owned();
    let figure_render_id = chart_out["render_document_id"]
        .as_str()
        .expect("figure render document id")
        .to_owned();
    let (status, figure_checked) = running
        .invoke(
            "content.figure_check",
            TOKEN,
            json!({"figure_plan_document_id": figure_plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.figure_check: {figure_checked}");
    assert_eq!(
        output(&figure_checked)["ok"],
        json!(true),
        "{figure_checked}"
    );
    assert_eq!(
        output(&figure_checked)["checklist_version"],
        json!("content.figure_check/1")
    );

    // 3. Brief and content spec (the homepage_manifest_v1 adapter target), rendered to a page plan.
    let brief_id = compose(
        &running,
        "Vertical slice brief",
        "# Brief\n",
        website_brief_meta(&["Benchmarks are not official ranks; reference only."]),
    )
    .await;
    let spec_id = compose(
        &running,
        "Vertical slice page spec",
        "# Page spec\n",
        website_spec_meta(&brief_id, &ledger_id, Some(&figure_plan_id)),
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
    let render_out = output(&rendered);
    let plan_id = render_out["document_id"]
        .as_str()
        .expect("plan document id")
        .to_owned();
    let plan_sha = render_out["page_plan_sha"]
        .as_str()
        .expect("page plan sha")
        .to_owned();
    let branch = render_out["branch"].as_str().expect("branch").to_owned();
    assert_eq!(render_out["schema"], json!("content.page_plan/1"));
    assert_eq!(render_out["adapter"], json!("homepage_manifest_v1"));
    assert!(
        render_out["manifest_front_matter"]
            .as_str()
            .is_some_and(|text| text.contains("<!--build"))
    );
    assert!(
        render_out["files"].as_array().is_some_and(|files| files
            .iter()
            .any(|file| file["repo_path"] == json!("content/pages/home.md"))),
        "the file plan carries the page source: {render_out}"
    );

    // 4. The deterministic checks run against the stored spec and carry the checklist version.
    let (status, spec_doc) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": spec_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get spec: {spec_doc}");
    let spec_value = output(&spec_doc)["meta"]["page_spec"].clone();
    let caveats = json!(["Benchmarks are not official ranks; reference only."]);
    let checks_to_run = [
        (
            "copy",
            json!({
                "content_plan": spec_value.clone(),
                "adapter": "homepage_manifest_v1",
                "caveats": caveats.clone(),
                "ledger_document_id": ledger_id,
            }),
        ),
        (
            "evidence",
            json!({
                "content_plan": spec_value.clone(),
                "caveats": caveats.clone(),
                "ledger_document_id": ledger_id,
            }),
        ),
        (
            "seo",
            json!({
                "content_plan": spec_value.clone(),
                "route": "/",
                "i18n": "en_only",
            }),
        ),
    ];
    for (name, check_input) in checks_to_run {
        let action = match name {
            "copy" => "content.copy_check",
            "evidence" => "content.evidence_check",
            _ => "content.seo_a11y_check",
        };
        let (status, checked) = running
            .invoke(action, TOKEN, check_input, None, None, None)
            .await;
        assert_eq!(status, 200, "{action}: {checked}");
        assert_eq!(output(&checked)["ok"], json!(true), "{action}: {checked}");
        assert_eq!(
            output(&checked)["checklist_version"],
            json!("content.checklist/1"),
            "{action}"
        );
    }

    // 5. Build/verify report and QA report bound to the plan sha, the commit and the build digest.
    // The build report carries the production `content.build_report/1` shape (REPORT_KEY
    // `build_verify`); the runner itself is exercised in content_build_verify.rs.
    let build_html = "<html><body>home</body></html>".to_owned();
    let build_digest = conveyor_actions::content::delivery::build_outputs_digest(&[(
        "dist/index.html".to_owned(),
        sha256(&build_html),
    )]);
    let build_verify_report_id = compose(
        &running,
        "Build verify report",
        "# Build verify\n",
        json!({
            "schema": "content.build_report/1",
            "status": "build_verified",
            "build_verified": true,
            "build_verify": {
                "schema": "content.build_report/1",
                "status": "build_verified",
                "build_verified": true,
                "delivery_eligible": true,
                "page_plan_sha": plan_sha,
                "source_commit": COMMIT,
                "commands": ["npm run build", "npm test"],
                "changed_files": ["dist/index.html"],
                "build_outputs_sha256": build_digest,
                "artifacts": []
            }
        }),
    )
    .await;
    let qa_id = insert_qa_document(
        &pg,
        &seeded,
        &plan_sha,
        qa_report_value(
            &plan_sha,
            &build_digest,
            "pass",
            passing_qa_checks(),
            json!([{"kind": "screenshots", "document_id": figure_render_id}]),
        ),
    )
    .await;
    let (status, qa_doc) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": qa_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get QA: {qa_doc}");
    assert_eq!(
        output(&qa_doc)["meta"]["qa_report"]["status"],
        json!("pass")
    );

    // 6. Commit the rendered plan and build outputs to the delivery branch, then open one PR.
    let (status, committed) = running
        .invoke(
            "content.page_commit",
            TOKEN,
            json!({
                "repository_id": repository_id,
                "base": "main",
                "plan_document_id": plan_id,
                "build_outputs": [
                    {"repo_path": "dist/index.html", "content": build_html, "media_type": "text/html"}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_commit: {committed}");
    let commit_out = output(&committed);
    let delivery_id = commit_out["delivery_document_id"]
        .as_str()
        .expect("delivery document id")
        .to_owned();
    let commit_sha = commit_out["commit_sha"]
        .as_str()
        .expect("commit sha")
        .to_owned();
    assert_eq!(commit_out["branch_claimed"], json!(true));
    assert_eq!(commit_out["plan_sha"], json!(plan_sha));
    assert_eq!(commit_out["branch"], json!(branch));
    let committed_files: Vec<&str> = commit_out["files"]
        .as_array()
        .expect("files")
        .iter()
        .map(|file| file.as_str().expect("path"))
        .collect();
    assert!(committed_files.contains(&"content/pages/home.md"));
    assert!(committed_files.contains(&"dist/index.html"));
    assert_eq!(stub.state.lock().expect("stub state").create_ref_calls, 1);

    let pr_input = json!({
        "delivery_document_id": delivery_id,
        "title": "content: deliver the checked page",
        "closes_issue": 2945,
        "story": story(),
        "dod_evidence": [{
            "scenario": "contentwp5.6",
            "evidence": "content_e2e::deterministic_vertical_slice"
        }],
        "checks": ok_checks(),
        "qa_report_document_id": qa_id
    });
    let (status, opened) = running
        .invoke(
            "content.page_open_pr",
            TOKEN,
            pr_input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_open_pr: {opened}");
    let open_out = output(&opened);
    let pr_number = open_out["pr_number"].as_u64().expect("pr number");
    let pr_url = open_out["pr_url"].as_str().expect("pr url").to_owned();
    assert_eq!(open_out["draft"], json!(false));
    assert_eq!(open_out["merged"], json!(false));
    assert_eq!(open_out["plan_sha"], json!(plan_sha));
    let pr_body = open_out["body"].as_str().expect("pr body");
    assert!(pr_body.contains("As a tenant content owner"), "{pr_body}");
    assert!(pr_body.contains("contentwp5.6"), "{pr_body}");
    assert!(
        pr_body.contains(&format!("plan: `{plan_sha}`")),
        "{pr_body}"
    );
    assert!(pr_body.contains("Closes #2945"), "{pr_body}");
    {
        let state = stub.state.lock().expect("stub state");
        assert_eq!(state.pulls.len(), 1, "exactly one PR");
        assert_eq!(state.merge_rest_calls, 0, "never merges");
        assert_eq!(state.graphql_enqueues, 0, "never enqueues a merge");
    }

    // 7. Gate refusals: missing caveat, stale figure, failed QA and failing verify.
    // (a) Missing caveat in the caller's checks map.
    let mut missing_caveat = pr_input.clone();
    missing_caveat["checks"] = json!({"copy": "ok", "evidence": "ok", "figure": "ok", "seo": "ok"});
    let (status, refused) = running
        .invoke(
            "content.page_open_pr",
            TOKEN,
            missing_caveat,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "missing caveat refused: {refused}");
    assert_eq!(refused["type"], json!("checks_not_ok"));
    assert!(
        refused["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("caveats")),
        "{refused}"
    );

    // (b) A stale figure: change the ledger value without re-rendering, check fails stale and the
    //     server-side recompute at open_pr refuses the PR.
    let (status, ledger_doc) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": chart_ledger}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get chart ledger: {ledger_doc}");
    let ledger_version = output(&ledger_doc)["version"]
        .as_i64()
        .expect("chart ledger version");
    let (status, updated_ledger) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({
                "id": chart_ledger,
                "meta": {"evidence_ledger": {
                    "schema": "content.evidence_ledger/1",
                    "sources": [],
                    "claims": [{"id": "claim-current", "text": "Pass rate is 0.91", "status": "verified", "evidence": []}],
                    "data": {"metrics": {"pass_rate": 0.91, "baseline": 0.70}}
                }}
            }),
            Some(&format!("\"{ledger_version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "update chart ledger: {updated_ledger}");
    let (status, stale) = running
        .invoke(
            "content.figure_check",
            TOKEN,
            json!({"figure_plan_document_id": figure_plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "stale figure check: {stale}");
    let stale_out = output(&stale);
    assert_eq!(stale_out["ok"], json!(false), "{stale_out}");
    assert!(
        stale_out["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|finding| {
                finding["rule"] == json!("figure.stale")
                    && finding["code"] == json!("stale_figure")
                    && finding["block_id"] == json!("chart-bar")
            }),
        "{stale_out}"
    );
    let (status, refused) = running
        .invoke(
            "content.page_open_pr",
            TOKEN,
            pr_input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "stale figure blocks the PR: {refused}");
    assert_eq!(refused["type"], json!("checks_not_ok"));
    assert!(
        refused["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("figure")),
        "{refused}"
    );
    // Re-render the figure from the updated ledger; the check is fresh again.
    let (status, rerendered) = running
        .invoke(
            "content.render_chart",
            TOKEN,
            json!({
                "id": "chart-bar",
                "figure_plan_document_id": figure_plan_id,
                "ledger_document_id": chart_ledger,
                "chart_type": "bar",
                "title": "Pass rate",
                "series": [{"name": "study", "points": [
                    {"label": "Pass", "field": "metrics.pass_rate"},
                    {"label": "Baseline", "field": "metrics.baseline"}
                ]}],
                "alt": "Bar chart comparing the pass rate with the baseline",
                "caption": "Pass rate against the baseline",
                "width": 640,
                "height": 360
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "re-render chart: {rerendered}");
    let (status, fresh) = running
        .invoke(
            "content.figure_check",
            TOKEN,
            json!({"figure_plan_document_id": figure_plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "fresh figure check: {fresh}");
    assert_eq!(output(&fresh)["ok"], json!(true), "{fresh}");

    // (c) A failed QA report.
    let failed_qa = insert_qa_document(
        &pg,
        &seeded,
        &plan_sha,
        qa_report_value(
            &plan_sha,
            &build_digest,
            "fail",
            json!([
                {"name": "copy", "ok": false},
                {"name": "evidence", "ok": true},
                {"name": "figure", "ok": true},
                {"name": "seo", "ok": true},
                {"name": "caveats", "ok": true}
            ]),
            json!([]),
        ),
    )
    .await;
    let mut failed_qa_input = pr_input.clone();
    failed_qa_input["qa_report_document_id"] = json!(failed_qa);
    let (status, refused) = running
        .invoke(
            "content.page_open_pr",
            TOKEN,
            failed_qa_input,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "failed QA refused: {refused}");
    assert_eq!(refused["type"], json!("qa_report_not_passing"));

    // (d) A failing verify: the QA report binds a build-outputs digest that does not match the
    //     committed build outputs (the build/verify binding).
    let mismatched_qa = insert_qa_document(
        &pg,
        &seeded,
        &plan_sha,
        qa_report_value(
            &plan_sha,
            &"0".repeat(64),
            "pass",
            passing_qa_checks(),
            json!([]),
        ),
    )
    .await;
    let mut mismatched_input = pr_input.clone();
    mismatched_input["qa_report_document_id"] = json!(mismatched_qa);
    let (status, refused) = running
        .invoke(
            "content.page_open_pr",
            TOKEN,
            mismatched_input,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "failing build/verify binding refused: {refused}"
    );
    assert_eq!(refused["type"], json!("qa_report_not_passing"));
    assert!(
        refused["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("build outputs digest")),
        "{refused}"
    );

    // 8. No merge performed: merge without an explicit approved gate is refused and no merge
    //    call reaches the transport; the branch head is unchanged.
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
    {
        let state = stub.state.lock().expect("stub state");
        assert_eq!(state.merge_rest_calls, 0, "no merge call reached GitHub");
        assert_eq!(state.graphql_enqueues, 0, "nothing was enqueued for merge");
        assert_eq!(state.refs.get(&branch), Some(&commit_sha));
        assert_eq!(state.pulls.len(), 1, "still exactly one PR");
        assert!(!state.pulls[0].merged, "the PR is never merged");
    }

    // 9. The recorded vertical-slice transcript names the plan sha, hashes and commands.
    let record_id = compose(
        &running,
        "Vertical slice record",
        "# Vertical slice record\n",
        json!({"content_slice_record": {
            "schema": "content.slice_record/1",
            "unit": "M1",
            "page_plan_sha": plan_sha,
            "plan_document_id": plan_id,
            "ledger_document_id": ledger_id,
            "ledger_content_hash": ledger_content_hash,
            "figure_plan_document_id": figure_plan_id,
            "figure_render_document_id": figure_render_id,
            "qa_report_document_id": qa_id,
            "build_verify_report_document_id": build_verify_report_id,
            "delivery_document_id": delivery_id,
            "commit_sha": commit_sha,
            "pr_number": pr_number,
            "pr_url": pr_url,
            "build_outputs_sha256": build_digest,
            "commands": ["npm run build", "npm test"],
            "merged": false
        }}),
    )
    .await;
    let (status, record) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": record_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get slice record: {record}");
    let record_meta = &output(&record)["meta"]["content_slice_record"];
    assert_eq!(record_meta["page_plan_sha"], json!(plan_sha));
    assert_eq!(record_meta["unit"], json!("M1"));
    assert_eq!(record_meta["merged"], json!(false));
    assert_eq!(
        record_meta["commands"],
        json!(["npm run build", "npm test"])
    );
    assert_eq!(record_meta["pr_number"], json!(pr_number));

    running.shutdown().await;
}

// ── contentwp5.7 — the M2 orchestration slice proof ──────────────────────────────────────

// @verify=contentwp5.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn orchestration_slice_proof() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = GhStub::start().await;
    support::set_env("CONVEYOR_GITHUB_API_BASE", &stub.base);
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &stub.base)).await;
    let repository_id = repository(&pg, &seeded).await;
    seed_sender(&pg, &seeded, &stub.base).await;

    // 0. The seeded content.publication workflow passes the publish validator.
    let _workflow = assert_content_publication_workflow_publishes();

    // 1. A correction supersedes a brief claim before delivery: evidence_revise marks c1
    //    superseded and writes the corrected claim c3 citing the pinned source.
    let ledger_id = compose(
        &running,
        "Evidence ledger",
        "# Evidence ledger\n",
        json!({"evidence_ledger": {
            "schema": "content.evidence_ledger/1",
            "tenant": "dev-a",
            "content_hash": "seed",
            "sources": [{
                "id": "s1",
                "kind": "repo_file",
                "repository": REPO,
                "ref": "main",
                "commit": COMMIT,
                "path": "docs/evidence/report.md",
                "sha256": "a".repeat(64),
                "retrieved_at": "2026-12-17T00:00:00Z"
            }],
            "claims": [
                {
                    "id": "c1",
                    "text": "The old claim",
                    "status": "verified",
                    "evidence": [{"source_id": "s1", "locator": "docs/evidence/report.md:1", "quote": "old"}]
                },
                {
                    "id": "c2",
                    "text": "A second claim",
                    "status": "verified",
                    "evidence": [{"source_id": "s1", "locator": "docs/evidence/report.md:2", "quote": "second"}]
                }
            ],
            "decisions": [],
            "benchmarks": [],
            "leaderboards": [],
            "open_questions": [],
            "audit_trace": []
        }}),
    )
    .await;
    let audit_id = compose(
        &running,
        "Grounding audit",
        "# Grounding audit\n",
        json!({"architecture_audit": {
            "schema": "content.architecture_audit/1",
            "tenant": "dev-a",
            "target_commits": [COMMIT],
            "decisions": [],
            "corrections": [{
                "target_claim_id": "c1",
                "claim_text": "The old claim",
                "issue": "issue-1: the old claim overstated the measurement",
                "corrected_claim": "The corrected claim",
                "evidence_refs": ["s1"],
                "severity": "high"
            }],
            "open_questions": []
        }}),
    )
    .await;
    let (status, revised) = running
        .invoke(
            "content.evidence_revise",
            TOKEN,
            json!({"ledger_document_id": ledger_id, "audit_document_id": audit_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.evidence_revise: {revised}");
    let revised_out = output(&revised);
    assert_eq!(revised_out["superseded_claim_ids"], json!(["c1"]));
    let corrected_claim_id = revised_out["revised_claim_ids"][0]
        .as_str()
        .expect("corrected claim id")
        .to_owned();
    let revised_ledger: EvidenceLedger =
        serde_json::from_value(revised_out["ledger"].clone()).expect("the revised ledger parses");
    let old_claim = revised_ledger
        .claims
        .iter()
        .find(|claim| claim.id == "c1")
        .expect("the superseded claim stays in the trace");
    assert!(
        !claim_is_citable(old_claim),
        "c1 is superseded and not citable"
    );
    let corrected = revised_ledger
        .claims
        .iter()
        .find(|claim| claim.id == corrected_claim_id)
        .expect("the corrected claim");
    assert!(
        claim_is_citable(corrected),
        "the corrected claim is citable before delivery"
    );

    // 2. Deliver a page over the corrected ledger: one PR, never merged, with the workbench able
    //    to read its status through content.page_list / content.page_get.
    let brief_id = compose(
        &running,
        "Orchestration brief",
        "# Brief\n",
        website_brief_meta(&["Benchmarks are not official ranks; reference only."]),
    )
    .await;
    let spec_id = compose(
        &running,
        "Orchestration page spec",
        "# Page spec\n",
        website_spec_meta(&brief_id, &ledger_id, None),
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
    let plan_id = output(&rendered)["document_id"]
        .as_str()
        .expect("plan id")
        .to_owned();
    let plan_sha = output(&rendered)["page_plan_sha"]
        .as_str()
        .expect("plan sha")
        .to_owned();
    let empty_digest = conveyor_actions::content::delivery::build_outputs_digest(&[]);
    let qa_id = insert_qa_document(
        &pg,
        &seeded,
        &plan_sha,
        qa_report_value(
            &plan_sha,
            &empty_digest,
            "pass",
            passing_qa_checks(),
            json!([{"kind": "screenshots", "document_id": "orchestration-qa"}]),
        ),
    )
    .await;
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
    let (status, opened) = running
        .invoke(
            "content.page_open_pr",
            TOKEN,
            json!({
                "delivery_document_id": delivery_id,
                "title": "content: deliver the orchestration page",
                "story": story(),
                "dod_evidence": [{
                    "scenario": "contentwp5.7",
                    "evidence": "content_e2e::orchestration_slice_proof"
                }],
                "checks": ok_checks(),
                "qa_report_document_id": qa_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_open_pr: {opened}");
    let pr_number = output(&opened)["pr_number"].as_u64().expect("pr number");
    let pr_url = output(&opened)["pr_url"]
        .as_str()
        .expect("pr url")
        .to_owned();
    assert_eq!(output(&opened)["draft"], json!(false));
    assert_eq!(output(&opened)["merged"], json!(false));

    // 3. The newsletter send refuses without a distinct approval: zero sends, zero network calls.
    let newsletter_brief = compose(
        &running,
        "Newsletter brief",
        "# Newsletter brief\n",
        newsletter_brief_meta(),
    )
    .await;
    let issue_id = compose(
        &running,
        "December newsletter issue",
        "# December newsletter\n",
        newsletter_issue_meta(&newsletter_brief),
    )
    .await;
    let (status, previewed) = running
        .invoke(
            "content.newsletter_preview",
            TOKEN,
            json!({"document_id": issue_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.newsletter_preview: {previewed}");
    let newsletter_qa_id = output(&previewed)["qa_report_document_id"]
        .as_str()
        .expect("newsletter QA id")
        .to_owned();
    let newsletter_plan_sha = output(&previewed)["issue_plan_sha"]
        .as_str()
        .expect("newsletter plan sha")
        .to_owned();
    seed_server_consent(&running, "alice@example.com").await;
    seed_server_consent(&running, "bob@example.com").await;
    let send_input = json!({
        "issue_document_id": issue_id,
        "qa_report_document_id": newsletter_qa_id,
        "recipient_set": {"recipients": ["alice@example.com", "bob@example.com"], "approved": true}
    });
    let hits_before = stub.hit_count();
    let (status, refused) = running
        .invoke(
            "content.newsletter_send",
            TOKEN,
            send_input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "unapproved newsletter send refused: {refused}");
    assert_eq!(refused["type"], json!("newsletter_not_approved"));
    assert_eq!(
        stub.hit_count(),
        hits_before,
        "zero network calls on refusal"
    );
    let sends: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count email_send rows");
    assert_eq!(sends, 0, "an unapproved send writes no email_send row");

    // A self-approved gate is refused too, with zero sends.
    let newsletter_target = conveyor_actions::content::newsletter::newsletter_send_target(
        Uuid::parse_str(&issue_id).expect("issue uuid"),
        &newsletter_plan_sha,
        &["alice@example.com".to_owned(), "bob@example.com".to_owned()],
        None,
    );
    let self_gate = self_approve_gate(
        &pg,
        &seeded,
        &running,
        "content.newsletter_send",
        &newsletter_target,
    )
    .await;
    let mut self_approved = send_input;
    self_approved["approval_id"] = json!(self_gate);
    let hits_before = stub.hit_count();
    let (status, refused) = running
        .invoke(
            "content.newsletter_send",
            TOKEN,
            self_approved,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "self-approved newsletter send refused: {refused}"
    );
    assert_eq!(refused["type"], json!("self_approved"));
    assert_eq!(
        stub.hit_count(),
        hits_before,
        "zero network calls on refusal"
    );

    // 4. The video-input pack hands off to M5V without rendering.
    let video_brief = compose(&running, "Video brief", "# Video brief\n", json!({})).await;
    let video_script = compose(&running, "Video script", "# Script\n", json!({})).await;
    let storyboard = compose(&running, "Storyboard", "# Storyboard\n", json!({})).await;
    let narration = compose(&running, "Narration/VO", "# Narration\n", json!({})).await;
    let captions = compose(
        &running,
        "Captions",
        "1\n00:00:00,000 --> 00:00:02,000\nHello\n",
        json!({}),
    )
    .await;
    let music = compose(&running, "Music", "# Music cue\n", json!({})).await;
    let audio = compose(&running, "Audio", "# Audio mix\n", json!({})).await;
    let timeline = compose(&running, "Studio timeline", "# Timeline\n", json!({})).await;
    let panel = compose(&running, "Storyboard panel", "# Panel\n", json!({})).await;
    let documents_before =
        sqlx::query_scalar::<_, i64>("SELECT count(*)::bigint FROM document WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count documents before the video pack");
    let (status, packed) = running
        .invoke(
            "content.video_input_pack",
            TOKEN,
            json!({
                "brief_document_id": video_brief,
                "script_document_id": video_script,
                "storyboard_document_id": storyboard,
                "narration_document_ids": [narration],
                "caption_document_ids": [captions],
                "music_document_ids": [music],
                "audio_document_ids": [audio],
                "asset_manifest": [{
                    "asset_id": "panel-1",
                    "document_id": panel,
                    "source_sha256": "a".repeat(64),
                    "render_sha256": "b".repeat(64),
                    "role": "panel"
                }],
                "timeline_document_id": timeline,
                "title": "Orchestration video input pack"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.video_input_pack: {packed}");
    let pack_out = output(&packed);
    let pack_id = pack_out["document_id"]
        .as_str()
        .expect("pack document id")
        .to_owned();
    assert_eq!(pack_out["schema"], json!("content.video_input_pack/1"));
    assert_eq!(pack_out["renders"], json!(false));
    assert_eq!(pack_out["render_outputs"], json!([]));
    assert_eq!(
        pack_out["adopted_issues"],
        json!([2433, 2738, 2746, 2711, 2935])
    );
    assert_eq!(pack_out["timeline_handoff"]["owner"], json!("M5V"));
    assert_eq!(
        pack_out["timeline_handoff"]["action_prefix"],
        json!("studio.timeline_*")
    );
    assert_eq!(pack_out["timeline_handoff"]["renders"], json!(false));
    let documents_after =
        sqlx::query_scalar::<_, i64>("SELECT count(*)::bigint FROM document WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count documents after the video pack");
    assert_eq!(
        documents_after,
        documents_before + 1,
        "the pack is one stored document; no render output was created"
    );

    // 5. The workbench reads the delivered page through content.page_list and content.page_get.
    let (status, listed) = running
        .invoke("content.page_list", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "content.page_list: {listed}");
    let page = output(&listed)["items"]
        .as_array()
        .expect("page list items")
        .iter()
        .find(|item| item["document_id"] == json!(spec_id))
        .unwrap_or_else(|| panic!("the delivered page is in page_list: {listed}"))
        .clone();
    assert_eq!(page["delivery_status"], json!("pr_open"));
    assert_eq!(page["pr_number"], json!(pr_number));
    assert_eq!(page["pr_url"], json!(pr_url));
    assert_eq!(page["qa_status"], json!("pass"));
    let (status, got) = running
        .invoke(
            "content.page_get",
            TOKEN,
            json!({"document_id": spec_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_get: {got}");
    let detail = output(&got);
    assert_eq!(detail["spec_status"]["channel"], json!("website"));
    assert_eq!(detail["delivery"]["status"], json!("pr_open"));
    assert_eq!(detail["pr_link"], json!(pr_url));
    assert!(
        detail["check_findings"].as_array().is_some_and(
            |findings| !findings.is_empty() && findings.iter().all(|f| f["ok"] == json!(true))
        ),
        "the workbench reads the passing check findings: {detail}"
    );
    assert!(
        detail["qa_artifacts"]
            .as_array()
            .is_some_and(|refs| !refs.is_empty()),
        "the workbench reads the QA artifact references: {detail}"
    );

    // 6. The recorded run cites the M1 and M2 units, with no unverified channel action and no
    //    merge performed.
    let record_id = compose(
        &running,
        "Orchestration slice record",
        "# Orchestration slice record\n",
        json!({"content_slice_record": {
            "schema": "content.slice_record/1",
            "units": ["M1", "M2"],
            "workflow_key": "content.publication",
            "correction": {
                "superseded_claim_id": "c1",
                "corrected_claim_id": corrected_claim_id,
                "ledger_document_id": ledger_id
            },
            "page_plan_sha": plan_sha,
            "delivery_document_id": delivery_id,
            "pr_number": pr_number,
            "pr_url": pr_url,
            "newsletter": {"sent": 0, "refusal": "distinct_approval_required"},
            "video_input_pack_document_id": pack_id,
            "workbench_reads": ["content.page_list", "content.page_get"],
            "unverified_channel_actions": 0,
            "merged": false
        }}),
    )
    .await;
    let (status, record) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": record_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get orchestration record: {record}");
    let recorded = &output(&record)["meta"]["content_slice_record"];
    assert_eq!(recorded["units"], json!(["M1", "M2"]));
    assert_eq!(recorded["workflow_key"], json!("content.publication"));
    assert_eq!(recorded["newsletter"]["sent"], json!(0));
    assert_eq!(recorded["unverified_channel_actions"], json!(0));
    assert_eq!(recorded["merged"], json!(false));
    let sends: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count email_send rows");
    assert_eq!(sends, 0, "no newsletter send occurred");
    {
        let state = stub.state.lock().expect("stub state");
        assert_eq!(state.merge_rest_calls, 0, "no merge call reached GitHub");
        assert_eq!(state.graphql_enqueues, 0, "nothing was enqueued for merge");
        assert_eq!(state.pulls.len(), 1, "exactly one PR was opened");
        assert!(!state.pulls[0].merged, "the PR was never merged");
    }

    running.shutdown().await;
}
