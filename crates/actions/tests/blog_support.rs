#![allow(dead_code)]
//! A stateful GitHub / site fake for B07's publish and retrieval tests.
//!
//! The GitHub stub answers the Git Data API and the pull/check reads the transport makes, keeping
//! enough state that a second publish can adopt the PR the first opened. It records every call,
//! so a test asserts "one branch, one commit, one PR, no merge" from the record rather than from
//! a mock's return value. The site stub answers the knowledge resync fire, the resync run read
//! and the site chat.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::to_bytes;
use axum::extract::{Request, State};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use conveyor_actions::sources::IntegrationSources;
use conveyor_actions::{InvokeRequest, UsageContext};
use conveyor_auth::Role;
use conveyor_domain::inference::CallerKind;
use serde_json::{Value, json};
use uuid::Uuid;

/// One recorded call: `method`, `path`, parsed `body`.
#[derive(Clone, Debug)]
pub struct Call {
    pub method: String,
    pub path: String,
    pub body: Value,
    /// Every request header, names lower-cased (the shape axum hands back).
    pub headers: Vec<(String, String)>,
}

impl Call {
    /// The value of a request header, by lower-cased name.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub path: String,
    pub sha: String,
}

#[derive(Clone, Debug)]
pub struct Pull {
    pub number: u64,
    pub html_url: String,
    pub body: String,
    pub branch: String,
    pub sha: String,
}

#[derive(Default)]
pub struct GhState {
    pub base_branch: String,
    pub base_commit: String,
    pub base_tree: String,
    pub base_entries: Vec<Entry>,
    pub blobs: BTreeMap<String, Vec<u8>>,
    /// Files served by the Contents API (`GET /repos/<o>/<r>/contents/<path>`), keyed by path.
    pub files: BTreeMap<String, Vec<u8>>,
    pub trees: BTreeMap<String, Vec<Entry>>,
    pub commits: BTreeMap<String, String>,
    pub refs: BTreeMap<String, String>,
    pub pulls: Vec<Pull>,
    pub merged: BTreeMap<u64, Value>,
    pub check_runs: BTreeMap<String, Vec<Value>>,
    pub calls: Vec<Call>,
    pub next: u64,
    pub login: String,
    pub user_id: u64,
}

/// The GitHub fake.
#[derive(Clone)]
pub struct GitHubStub {
    pub base: String,
    pub state: Arc<Mutex<GhState>>,
}

impl GitHubStub {
    /// A repository whose base branch carries one BACKLOG row and one existing article.
    pub async fn start() -> GitHubStub {
        let mut state = GhState {
            base_branch: "main".to_owned(),
            base_commit: "base-commit".to_owned(),
            base_tree: "base-tree".to_owned(),
            login: "conveyor-publisher".to_owned(),
            user_id: 42,
            next: 1,
            ..GhState::default()
        };
        let backlog = b"# Backlog\n\n## Published\n| a |\n\n## Draft\n| b |\n".to_vec();
        state.blobs.insert("blob-backlog".to_owned(), backlog);
        state.base_entries.push(Entry {
            path: "docs/blog/BACKLOG.md".to_owned(),
            sha: "blob-backlog".to_owned(),
        });
        let stub = GitHubStub {
            base: String::new(),
            state: Arc::new(Mutex::new(state)),
        };
        let app = Router::new().fallback(handler).with_state(stub.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind github stub");
        let addr = listener.local_addr().expect("github stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        GitHubStub {
            base: format!("http://{addr}"),
            ..stub
        }
    }

    /// The sources a direct `invoke_with_build` caller hands the action.
    pub fn sources(&self) -> IntegrationSources {
        IntegrationSources {
            github_read_token: Some("test-github-token".to_owned()),
            github_api_base: self.base.clone(),
            ..Default::default()
        }
    }

    /// Serve one file through the Contents API at any repo path (vocabulary reads).
    pub fn set_file(&self, path: &str, body: impl AsRef<[u8]>) {
        self.state
            .lock()
            .expect("gh")
            .files
            .insert(path.to_owned(), body.as_ref().to_vec());
    }

    /// Put one file in the base branch tree and serve it through the Contents API.
    pub fn add_base_file(&self, path: &str, body: &[u8]) {
        let mut state = self.state.lock().expect("gh");
        let sha = format!("blob-base-{}", path.replace('/', "-"));
        state.blobs.insert(sha.clone(), body.to_vec());
        state.files.insert(path.to_owned(), body.to_vec());
        if !state.base_entries.iter().any(|entry| entry.path == path) {
            state.base_entries.push(Entry {
                path: path.to_owned(),
                sha,
            });
        }
    }

    /// The bytes a created tree carries for `path` (from the blob its entry names).
    pub fn created_file_bytes(&self, path: &str) -> Option<Vec<u8>> {
        let state = self.state.lock().expect("gh");
        let mut tree_keys: Vec<&String> = state
            .trees
            .keys()
            .filter(|key| key.starts_with("tree-new-"))
            .collect();
        tree_keys.sort();
        for key in tree_keys.into_iter().rev() {
            if let Some(entry) = state
                .trees
                .get(key)
                .and_then(|entries| entries.iter().find(|entry| entry.path == path))
            {
                return state.blobs.get(&entry.sha).cloned();
            }
        }
        None
    }

    /// Register a merged PR with its merge commit and head SHA.
    pub fn add_merged_pull(&self, number: u64, merge_sha: &str, head_sha: &str, head_ref: &str) {
        let mut state = self.state.lock().expect("gh");
        state.merged.insert(
            number,
            json!({
                "number": number,
                "state": "closed",
                "merged": true,
                "merge_commit_sha": merge_sha,
                "mergeable": false,
                "html_url": format!("https://github.example/o/r/pull/{number}"),
                "head": {"sha": head_sha, "ref": head_ref},
            }),
        );
    }

    /// Register an open PR without a merge (the refusal path).
    pub fn add_open_pull(&self, number: u64, head_ref: &str, head_sha: &str) {
        let mut state = self.state.lock().expect("gh");
        state.merged.insert(
            number,
            json!({
                "number": number,
                "state": "open",
                "merged": false,
                "merge_commit_sha": null,
                "mergeable": true,
                "html_url": format!("https://github.example/o/r/pull/{number}"),
                "head": {"sha": head_sha, "ref": head_ref},
            }),
        );
    }

    /// An open PR that GitHub reports with a *test-merge* SHA — the case that must not be read
    /// as a merged SHA (`merged=false`).
    pub fn add_open_pull_with_test_merge_sha(
        &self,
        number: u64,
        head_ref: &str,
        head_sha: &str,
        test_merge_sha: &str,
    ) {
        let mut state = self.state.lock().expect("gh");
        state.merged.insert(
            number,
            json!({
                "number": number,
                "state": "open",
                "merged": false,
                "merge_commit_sha": test_merge_sha,
                "mergeable": true,
                "html_url": format!("https://github.example/o/r/pull/{number}"),
                "head": {"sha": head_sha, "ref": head_ref},
            }),
        );
    }

    /// Register check runs for a commit.
    pub fn set_check_runs(&self, sha: &str, runs: Vec<Value>) {
        self.state
            .lock()
            .expect("gh")
            .check_runs
            .insert(sha.to_owned(), runs);
    }

    /// Register a tree (path → blob sha) and its blob bytes, for the merged-tree reads.
    pub fn add_tree(&self, tree_sha: &str, entries: &[(&str, &[u8])]) {
        let mut state = self.state.lock().expect("gh");
        let mut stored = Vec::new();
        for (path, bytes) in entries {
            let blob = format!("blob-{}", path.replace('/', "-"));
            state.blobs.insert(blob.clone(), bytes.to_vec());
            stored.push(Entry {
                path: (*path).to_owned(),
                sha: blob,
            });
        }
        state.trees.insert(tree_sha.to_owned(), stored);
    }

    /// Register a commit pointing at a tree.
    pub fn add_commit(&self, commit: &str, tree: &str) {
        self.state
            .lock()
            .expect("gh")
            .commits
            .insert(commit.to_owned(), tree.to_owned());
    }

    pub fn calls(&self) -> Vec<Call> {
        self.state.lock().expect("gh").calls.clone()
    }

    /// How many calls of `method` hit a path ending with `suffix`.
    pub fn count(&self, method: &str, suffix: &str) -> usize {
        self.calls()
            .iter()
            .filter(|call| call.method == method && call.path.ends_with(suffix))
            .count()
    }

    /// Any call that looks like a merge.
    pub fn merge_calls(&self) -> Vec<Call> {
        self.calls()
            .into_iter()
            .filter(|call| call.path.contains("merge"))
            .collect()
    }

    pub fn open_pull_count(&self) -> usize {
        self.state.lock().expect("gh").pulls.len()
    }

    /// The union of paths across every tree the stub created (not the base tree).
    pub fn created_tree_paths(&self) -> Vec<String> {
        let state = self.state.lock().expect("gh");
        let mut paths: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for entries in state.trees.values() {
            for entry in entries {
                paths.insert(entry.path.clone());
            }
        }
        paths.into_iter().collect()
    }
}

/// An ephemeral RSA private key generated at test runtime — no key material is committed.
pub fn test_private_key_pem() -> String {
    static KEY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    KEY.get_or_init(|| {
        let output = std::process::Command::new("openssl")
            .args([
                "genpkey",
                "-algorithm",
                "RSA",
                "-pkeyopt",
                "rsa_keygen_bits:2048",
            ])
            .stderr(std::process::Stdio::null())
            .output()
            .expect("openssl genpkey");
        assert!(output.status.success(), "openssl genpkey failed");
        String::from_utf8(output.stdout).expect("PEM is UTF-8")
    })
    .clone()
}

/// The JSON App credential the estate App uses (key generated at runtime).
pub fn app_credential_json() -> String {
    json!({
        "app_id": 2333879,
        "installation_id": 131797507,
        "private_key_pem": test_private_key_pem(),
    })
    .to_string()
}

/// The JSON body of a request to a stub; a request without a body is `Value::Null`. A body that
/// breaks off or is not JSON fails the request: the stub gives no answer to it.
async fn read_json_body(method: &str, path: &str, body: axum::body::Body) -> Value {
    let bytes = to_bytes(body, usize::MAX)
        .await
        .unwrap_or_else(|error| panic!("{method} {path}: the body could not be read: {error}"));
    if bytes.is_empty() {
        return Value::Null;
    }
    serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        let start: String = String::from_utf8_lossy(&bytes).chars().take(200).collect();
        panic!("{method} {path}: the body is not JSON: {error}; it starts with {start:?}")
    })
}

/// Every request header as `(lower-cased name, value)`.
fn request_headers(request: &Request) -> Vec<(String, String)> {
    request
        .headers()
        .iter()
        .map(|(name, value)| {
            (
                name.as_str().to_lowercase(),
                value.to_str().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

async fn handler(State(stub): State<GitHubStub>, request: Request) -> Response {
    let method = request.method().as_str().to_owned();
    let path = request.uri().path().to_owned();
    let headers = request_headers(&request);
    let parsed = read_json_body(&method, &path, request.into_body()).await;
    let mut state = stub.state.lock().expect("gh");
    state.calls.push(Call {
        method: method.clone(),
        path: path.clone(),
        body: parsed.clone(),
        headers,
    });

    let decoded = path
        .replace("%5B", "[")
        .replace("%5b", "[")
        .replace("%5D", "]")
        .replace("%5d", "]");
    let segments: Vec<&str> = decoded.trim_matches('/').split('/').collect();
    let answer: Option<(u16, Value)> = route(&mut state, &method, &segments, &parsed);
    match answer {
        Some((status, value)) => (
            axum::http::StatusCode::from_u16(status).expect("status"),
            axum::Json(value),
        )
            .into_response(),
        None => (
            axum::http::StatusCode::NOT_FOUND,
            axum::Json(json!({"message": "no stub"})),
        )
            .into_response(),
    }
}

fn route(
    state: &mut GhState,
    method: &str,
    segments: &[&str],
    body: &Value,
) -> Option<(u16, Value)> {
    // GET /user
    if method == "GET" && segments.len() == 1 && segments[0] == "user" {
        return Some((200, json!({"login": state.login, "id": state.user_id})));
    }
    // POST /app/installations/<id>/access_tokens — the App JWT exchange.
    if method == "POST"
        && segments.len() == 4
        && segments[0] == "app"
        && segments[1] == "installations"
        && segments[3] == "access_tokens"
    {
        return Some((
            201,
            json!({
                "token": "ghs_installation_token",
                "expires_at": "2099-01-01T00:00:00Z",
            }),
        ));
    }
    // GET /app — the App identity behind the App JWT.
    if method == "GET" && segments.len() == 1 && segments[0] == "app" {
        return Some((200, json!({"slug": "code-graph-helper-app", "id": 2333879})));
    }
    // GET /users/<slug>[bot] — the public bot user.
    if method == "GET" && segments.len() == 2 && segments[0] == "users" {
        if segments[1] == "code-graph-helper-app[bot]" {
            return Some((
                200,
                json!({"login": "code-graph-helper-app[bot]", "id": 245520411}),
            ));
        }
        return Some((404, json!({"message": "Not Found"})));
    }
    if segments.len() < 4 || segments[0] != "repos" {
        return None;
    }
    // GET /repos/<owner>/<repo>/contents/<path> — the vocabulary reads and the base register.
    if method == "GET" && segments[3] == "contents" && segments.len() >= 5 {
        let path = segments[4..].join("/");
        return state.files.get(&path).map(|bytes| {
            (
                200,
                json!({
                    "type": "file",
                    "path": path,
                    "sha": format!("{}-blob", path.replace('/', "-")),
                    "encoding": "base64",
                    "content": base64::engine::general_purpose::STANDARD.encode(bytes),
                }),
            )
        });
    }
    // Conveyor never merges: record and refuse any merge-shaped call so a test can see it.
    if method == "POST" && segments.last().copied() == Some("merge") {
        return Some((422, json!({"message": "conveyor never merges"})));
    }
    // repos/o/r/git/…
    if segments.len() >= 5 && segments[3] == "git" {
        match (method, segments[4]) {
            ("GET", "ref") if segments.len() >= 7 && segments[5] == "heads" => {
                let branch = segments[6..].join("/");
                let sha = if branch == state.base_branch {
                    Some(state.base_commit.clone())
                } else {
                    state.refs.get(&branch).cloned()
                };
                return sha.map(|sha| (200, json!({"object": {"sha": sha, "type": "commit"}})));
            }
            ("GET", "commits") if segments.len() == 6 => {
                let sha = segments[5];
                if sha == state.base_commit {
                    return Some((200, json!({"tree": {"sha": state.base_tree}})));
                }
                return state
                    .commits
                    .get(sha)
                    .map(|tree| (200, json!({"tree": {"sha": tree}})));
            }
            ("GET", "trees") if segments.len() == 6 => {
                let tree = segments[5];
                let entries = if tree == state.base_tree {
                    Some(state.base_entries.clone())
                } else {
                    state.trees.get(tree).cloned()
                };
                return entries.map(|entries| {
                    (
                        200,
                        json!({
                            "truncated": false,
                            "tree": entries
                                .iter()
                                .map(|entry| json!({"path": entry.path, "type": "blob", "sha": entry.sha}))
                                .collect::<Vec<_>>(),
                        }),
                    )
                });
            }
            ("GET", "blobs") if segments.len() == 6 => {
                return state.blobs.get(segments[5]).map(|bytes| {
                    (
                        200,
                        json!({
                            "content": base64::engine::general_purpose::STANDARD.encode(bytes),
                            "encoding": "base64",
                        }),
                    )
                });
            }
            ("POST", "blobs") if segments.len() == 5 => {
                let content = body.get("content").and_then(Value::as_str)?;
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(content.as_bytes())
                    .ok()?;
                state.next += 1;
                let sha = format!("blob-new-{}", state.next);
                state.blobs.insert(sha.clone(), bytes);
                return Some((201, json!({"sha": sha})));
            }
            ("POST", "trees") if segments.len() == 5 => {
                let base = body
                    .get("base_tree")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let mut entries = if base == state.base_tree {
                    state.base_entries.clone()
                } else {
                    state.trees.get(base).cloned().unwrap_or_default()
                };
                for change in body
                    .get("tree")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or_default()
                {
                    let Some(path) = change.get("path").and_then(Value::as_str) else {
                        continue;
                    };
                    let sha = change.get("sha").and_then(Value::as_str);
                    match sha {
                        Some(sha) => {
                            if let Some(entry) = entries.iter_mut().find(|entry| entry.path == path)
                            {
                                entry.sha = sha.to_owned();
                            } else {
                                entries.push(Entry {
                                    path: path.to_owned(),
                                    sha: sha.to_owned(),
                                });
                            }
                        }
                        None => entries.retain(|entry| entry.path != path),
                    }
                }
                state.next += 1;
                let sha = format!("tree-new-{}", state.next);
                state.trees.insert(sha.clone(), entries);
                return Some((201, json!({"sha": sha})));
            }
            ("POST", "commits") if segments.len() == 5 => {
                let tree = body.get("tree").and_then(Value::as_str)?.to_owned();
                state.next += 1;
                let sha = format!("commit-new-{}", state.next);
                state.commits.insert(sha.clone(), tree);
                return Some((201, json!({"sha": sha})));
            }
            ("POST", "refs") if segments.len() == 5 => {
                let reference = body.get("ref").and_then(Value::as_str)?;
                let sha = body.get("sha").and_then(Value::as_str)?.to_owned();
                let branch = reference.trim_start_matches("refs/heads/").to_owned();
                if state.refs.contains_key(&branch) || branch == state.base_branch {
                    return Some((422, json!({"message": "Reference already exists"})));
                }
                state.refs.insert(branch, sha);
                return Some((201, json!({"ref": reference})));
            }
            _ => return None,
        }
    }
    // repos/o/r/pulls
    if segments.len() == 4 && segments[3] == "pulls" {
        match method {
            "GET" => {
                let value: Vec<Value> = state
                    .pulls
                    .iter()
                    .map(|pull| {
                        json!({
                            "number": pull.number,
                            "html_url": pull.html_url,
                            "body": pull.body,
                            "head": {"ref": pull.branch, "sha": pull.sha},
                        })
                    })
                    .collect();
                return Some((200, Value::Array(value)));
            }
            "POST" => {
                let head = body.get("head").and_then(Value::as_str)?.to_owned();
                let body_text = body
                    .get("body")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                state.next += 1;
                let number = state.next;
                let sha = state.refs.get(&head).cloned().unwrap_or_default();
                state.pulls.push(Pull {
                    number,
                    html_url: format!("https://github.example/o/r/pull/{number}"),
                    body: body_text,
                    branch: head,
                    sha,
                });
                return Some((
                    201,
                    json!({
                        "number": number,
                        "html_url": format!("https://github.example/o/r/pull/{number}"),
                    }),
                ));
            }
            _ => return None,
        }
    }
    // repos/o/r/pulls/{n}
    if segments.len() == 5 && segments[3] == "pulls" {
        let number: u64 = segments[4].parse().ok()?;
        if method != "GET" {
            return None;
        }
        if let Some(merged) = state.merged.get(&number) {
            return Some((200, merged.clone()));
        }
        if let Some(pull) = state.pulls.iter().find(|pull| pull.number == number) {
            return Some((
                200,
                json!({
                    "number": number,
                    "state": "open",
                    "merged": false,
                    "merge_commit_sha": null,
                    "mergeable": true,
                    "html_url": pull.html_url,
                    "head": {"sha": pull.sha, "ref": pull.branch},
                }),
            ));
        }
        return None;
    }
    // repos/o/r/commits/{sha}/check-runs
    if segments.len() == 6 && segments[3] == "commits" && segments[5] == "check-runs" {
        if method != "GET" {
            return None;
        }
        let runs = state
            .check_runs
            .get(segments[4])
            .cloned()
            .unwrap_or_default();
        let total = runs.len();
        return Some((200, json!({"total_count": total, "check_runs": runs})));
    }
    None
}

// ── the site fake ───────────────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct SiteStub {
    pub base: String,
    pub state: Arc<Mutex<SiteState>>,
}

#[derive(Default)]
pub struct SiteState {
    pub resync_status: u16,
    pub resync_body: Value,
    pub resync_location: Option<String>,
    pub run_id: String,
    pub run_status: String,
    pub session_token: String,
    pub answer: Value,
    pub calls: Vec<Call>,
}

const STUB_SOURCE_ID: &str = "11111111-1111-4111-8111-111111111111";

fn source_run(id: &str, status: &str) -> Value {
    json!({
        "id": id,
        "source_id": STUB_SOURCE_ID,
        "status": status,
        "started_at": "2026-12-17T00:00:00Z",
        "finished_at": null,
        "started_by": "service:carebus-api-source-refresh",
        "ingest_job_ids": [],
        "document_ids": [],
        "error": null,
        "replaced_run_id": null,
        "replace_report": null,
    })
}

impl SiteStub {
    /// A care-bus whose resync is `202`, whose run is `completed`, and a webchat edge whose
    /// answer is an empty `{text, citations}` document.
    pub async fn start() -> SiteStub {
        let stub = SiteStub {
            base: String::new(),
            state: Arc::new(Mutex::new(SiteState {
                resync_status: 202,
                resync_body: source_run("run-1", "running"),
                resync_location: None,
                run_id: "run-1".to_owned(),
                run_status: "completed".to_owned(),
                session_token: "session-token-1".to_owned(),
                answer: json!({"text": "", "citations": []}),
                calls: Vec::new(),
            })),
        };
        let app = Router::new()
            .fallback(site_handler)
            .with_state(stub.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind site stub");
        let addr = listener.local_addr().expect("site stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        SiteStub {
            base: format!("http://{addr}"),
            ..stub
        }
    }

    pub fn set_resync(&self, status: u16, body: Value) {
        let mut state = self.state.lock().expect("site");
        state.resync_status = status;
        state.resync_body = body;
    }

    /// Answer the resync with a 302 redirect to `location` (the client must not follow it).
    pub fn set_resync_redirect(&self, location: &str) {
        let mut state = self.state.lock().expect("site");
        state.resync_status = 302;
        state.resync_body = json!({});
        state.resync_location = Some(location.to_owned());
    }

    pub fn set_run_status(&self, status: &str) {
        self.state.lock().expect("site").run_status = status.to_owned();
    }

    pub fn set_run_id(&self, run_id: &str) {
        self.state.lock().expect("site").run_id = run_id.to_owned();
    }

    pub fn set_answer(&self, answer: Value) {
        self.state.lock().expect("site").answer = answer;
    }

    pub fn calls(&self) -> Vec<Call> {
        self.state.lock().expect("site").calls.clone()
    }

    pub fn count(&self, method: &str, suffix: &str) -> usize {
        self.calls()
            .iter()
            .filter(|call| call.method == method && call.path.ends_with(suffix))
            .count()
    }
}

async fn site_handler(State(stub): State<SiteStub>, request: Request) -> Response {
    let method = request.method().as_str().to_owned();
    let path = request.uri().path().to_owned();
    let headers = request_headers(&request);
    let parsed = read_json_body(&method, &path, request.into_body()).await;
    let mut state = stub.state.lock().expect("site");
    state.calls.push(Call {
        method: method.clone(),
        path: path.clone(),
        body: parsed.clone(),
        headers: headers.clone(),
    });
    if method == "POST" && path.ends_with("/resync") {
        let status = state.resync_status;
        let location = state.resync_location.clone();
        let mut response = (
            axum::http::StatusCode::from_u16(status).expect("status"),
            axum::Json(state.resync_body.clone()),
        )
            .into_response();
        if let Some(location) = location {
            response.headers_mut().insert(
                axum::http::header::LOCATION,
                axum::http::HeaderValue::from_str(&location).expect("location header"),
            );
        }
        return response;
    }
    let header = |name: &str| -> Option<String> {
        headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    };
    // care-bus GET /api/internal/knowledge/sources/{id}/run → newest SourceRun.
    if method == "GET"
        && path.contains("/api/internal/knowledge/sources/")
        && path.ends_with("/run")
    {
        let source_id = path
            .split('/')
            .collect::<Vec<_>>()
            .windows(2)
            .find(|pair| pair[0] == "sources")
            .map(|pair| pair[1].to_owned())
            .unwrap_or_else(|| STUB_SOURCE_ID.to_owned());
        let mut run = source_run(&state.run_id, &state.run_status);
        run["source_id"] = json!(source_id);
        return (axum::http::StatusCode::OK, axum::Json(run)).into_response();
    }
    // Public webchat edge POST /api/webchat/sessions.
    if method == "POST" && path == "/api/webchat/sessions" {
        if header("origin").is_none_or(|origin| origin.trim().is_empty()) {
            return (
                axum::http::StatusCode::FORBIDDEN,
                axum::Json(json!({"error": {"code": "origin_not_allowed"}})),
            )
                .into_response();
        }
        let widget_key = parsed
            .get("widget_key")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if widget_key.is_empty() {
            return (
                axum::http::StatusCode::BAD_REQUEST,
                axum::Json(json!({"error": {"code": "invalid_body"}})),
            )
                .into_response();
        }
        return (
            axum::http::StatusCode::CREATED,
            axum::Json(json!({
                "session_token": state.session_token.clone(),
                "expires_at": "2026-12-17T00:00:00Z",
                "display": {},
                "csat_enabled": false,
                "identified": false,
            })),
        )
            .into_response();
    }
    // Public webchat edge POST /api/webchat/messages.
    if method == "POST" && path == "/api/webchat/messages" {
        if header("origin").is_none_or(|origin| origin.trim().is_empty()) {
            return (
                axum::http::StatusCode::FORBIDDEN,
                axum::Json(json!({"error": {"code": "origin_not_allowed"}})),
            )
                .into_response();
        }
        let expected_auth = format!("Bearer {}", state.session_token);
        if header("authorization").as_deref() != Some(expected_auth.as_str()) {
            return (
                axum::http::StatusCode::UNAUTHORIZED,
                axum::Json(json!({"error": {"code": "session_invalid"}})),
            )
                .into_response();
        }
        let valid_token = |value: Option<&str>, min: usize| {
            value.is_some_and(|v| {
                (min..=64).contains(&v.len())
                    && v.chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            })
        };
        let widget_key = parsed
            .get("widget_key")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if widget_key.is_empty() {
            return (
                axum::http::StatusCode::BAD_REQUEST,
                axum::Json(json!({"error": {"code": "invalid_body"}})),
            )
                .into_response();
        }
        if !valid_token(parsed.get("visitor_id").and_then(Value::as_str), 8) {
            return (
                axum::http::StatusCode::UNPROCESSABLE_ENTITY,
                axum::Json(json!({"error": {"code": "invalid_visitor_id"}})),
            )
                .into_response();
        }
        if !valid_token(parsed.get("message_id").and_then(Value::as_str), 8) {
            return (
                axum::http::StatusCode::UNPROCESSABLE_ENTITY,
                axum::Json(json!({"error": {"code": "invalid_message_id"}})),
            )
                .into_response();
        }
        let last_ok = parsed
            .get("messages")
            .and_then(Value::as_array)
            .and_then(|messages| messages.last())
            .is_some_and(|message| {
                message.get("role").and_then(Value::as_str) == Some("user")
                    && message
                        .get("text")
                        .and_then(Value::as_str)
                        .is_some_and(|text| !text.trim().is_empty())
            });
        if !last_ok {
            return (
                axum::http::StatusCode::UNPROCESSABLE_ENTITY,
                axum::Json(json!({"error": {"code": "invalid_messages"}})),
            )
                .into_response();
        }
        return (axum::http::StatusCode::OK, axum::Json(state.answer.clone())).into_response();
    }
    (
        axum::http::StatusCode::NOT_FOUND,
        axum::Json(json!({"message": "no site stub"})),
    )
        .into_response()
}

// ── the action request ──────────────────────────────────────────────────────────────────────

/// The `InvokeRequest` a direct `invoke_with_build` caller builds.
pub fn request(action: &str, user_id: Uuid, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some(format!("rid-{}", action.replace('.', "-"))),
        trace_id: Some("trace-b07".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::AgentRun,
            run_id: Some(Uuid::now_v7()),
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: Some("agent@1".to_owned()),
            prompt_version: Some("1".to_owned()),
            prompt_sha256: None,
            correlation_id: Some("corr-b07".to_owned()),
            benchmark_case_id: None,
            call_role: Some("subject".to_owned()),
        }),
    }
}
