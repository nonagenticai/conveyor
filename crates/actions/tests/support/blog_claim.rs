#![allow(dead_code)]
//! A local GitHub stub for B02's claim reads (issue #1714).
//!
//! The four signals and the register are faked here, never by mutating the process environment:
//! each test starts its own listener and supplies its base URL through
//! [`conveyor_actions::sources::IntegrationSources`], the same seam the HTTP door uses. No
//! network leaves the box.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use conveyor_actions::sources::IntegrationSources;
use serde_json::{Value, json};

/// The stub's mutable answers. A test sets only what its scenario needs; everything else is a
/// clean, empty read.
#[derive(Clone, Default)]
struct Answers {
    backlog: String,
    /// The pinned `docs/blog/taxonomy.json` a brief's audience and word target are validated
    /// against. Empty means the file is not served and the read fails closed.
    taxonomy: String,
    /// Other repository files served under `contents/<path>` (the vocabulary fetch's role map,
    /// research questions, sources registry and build.py).
    files: BTreeMap<String, String>,
    branches: Vec<String>,
    /// Named ref → commit SHA answers for `/commits/<ref>` (a branch resolves to its commit).
    ref_shas: BTreeMap<String, String>,
    prs: Vec<PullAnswer>,
    commits: Vec<CommitAnswer>,
    /// `"base...head"` → compare status (`ahead`, `behind`, `diverged`, `identical`). Unset
    /// answers `ahead` (an active commit not contained in the reference).
    compares: BTreeMap<String, String>,
    paths: Vec<String>,
    /// One endpoint that answers `500`, to prove an unreadable signal is `unknown`.
    fail: Option<String>,
}

#[derive(Clone)]
struct PullAnswer {
    number: u64,
    state: String,
    title: String,
    head_ref: String,
    body: Option<String>,
}

#[derive(Clone)]
struct CommitAnswer {
    sha: String,
    message: String,
}

/// One recorded request: method, raw path and Authorization header.
#[derive(Clone, Debug)]
pub struct Call {
    pub method: String,
    pub path: String,
    pub authorization: Option<String>,
}

/// A running stub. Dropping it leaves the spawned task to end when the runtime does.
#[derive(Clone)]
pub struct BlogStub {
    base: String,
    answers: Arc<Mutex<Answers>>,
    calls: Arc<Mutex<Vec<Call>>>,
}

#[derive(Clone)]
struct HandlerState {
    answers: Arc<Mutex<Answers>>,
    calls: Arc<Mutex<Vec<Call>>>,
}

impl BlogStub {
    /// Start a listener on an OS-assigned port with an empty register and no artefacts.
    pub async fn start() -> BlogStub {
        let answers = Arc::new(Mutex::new(Answers::default()));
        let calls = Arc::new(Mutex::new(Vec::new()));
        let app = Router::new().fallback(handler).with_state(HandlerState {
            answers: answers.clone(),
            calls: calls.clone(),
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the GitHub stub");
        let addr = listener.local_addr().expect("stub address");
        let base = format!("http://{addr}");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        BlogStub {
            base,
            answers,
            calls,
        }
    }

    /// The stub's base URL (for `CONVEYOR_GITHUB_API_BASE` when a process step reads GitHub).
    pub fn api_base(&self) -> &str {
        &self.base
    }

    /// Every recorded request, in order.
    pub fn calls(&self) -> Vec<Call> {
        self.calls.lock().expect("stub").clone()
    }

    /// Sources with no deployment-level read token (the tenant secret must supply the credential).
    pub fn sources_without_read_token(&self) -> IntegrationSources {
        IntegrationSources {
            github_read_token: None,
            github_api_base: self.base.clone(),
            lead_retention_apply: false,
        }
    }

    /// Serve one repository-relative file under `contents/<path>`.
    pub fn set_file(&self, path: impl Into<String>, body: impl Into<String>) -> &Self {
        self.answers
            .lock()
            .expect("stub")
            .files
            .insert(path.into(), body.into());
        self
    }

    /// Make one repository file answer `500` (the unreadable-file refusal).
    pub fn fail_path(&self, path: impl Into<String>) -> &Self {
        self.answers.lock().expect("stub").fail = Some(path.into());
        self
    }

    /// The transport credentials the action reads.
    pub fn sources(&self) -> IntegrationSources {
        IntegrationSources {
            github_read_token: Some("test-read-token".to_owned()),
            github_api_base: self.base.clone(),
            lead_retention_apply: false,
        }
    }

    /// Replace the register body.
    pub fn set_backlog(&self, markdown: impl Into<String>) -> &Self {
        self.answers.lock().expect("stub").backlog = markdown.into();
        self
    }

    /// Serve the pinned taxonomy at `docs/blog/taxonomy.json`.
    pub fn set_taxonomy(&self, json: impl Into<String>) -> &Self {
        self.answers.lock().expect("stub").taxonomy = json.into();
        self
    }

    /// Pin a named ref (branch/tag) to the commit SHA the transport resolves it to.
    pub fn set_ref(&self, name: impl Into<String>, sha: impl Into<String>) -> &Self {
        self.answers
            .lock()
            .expect("stub")
            .ref_shas
            .insert(name.into(), sha.into());
        self
    }

    /// One remote branch name.
    pub fn branch(&self, name: impl Into<String>) -> &Self {
        self.answers
            .lock()
            .expect("stub")
            .branches
            .push(name.into());
        self
    }

    /// One closed pull request (the default any-state shape).
    pub fn pull(
        &self,
        number: u64,
        title: impl Into<String>,
        head_ref: impl Into<String>,
        body: Option<&str>,
    ) -> &Self {
        self.pull_with_state(number, "closed", title, head_ref, body)
    }

    /// One open pull request (an active claim).
    pub fn open_pull(
        &self,
        number: u64,
        title: impl Into<String>,
        head_ref: impl Into<String>,
        body: Option<&str>,
    ) -> &Self {
        self.pull_with_state(number, "open", title, head_ref, body)
    }

    /// One pull request in the named state (`open` or `closed`).
    pub fn pull_with_state(
        &self,
        number: u64,
        state: &str,
        title: impl Into<String>,
        head_ref: impl Into<String>,
        body: Option<&str>,
    ) -> &Self {
        self.answers.lock().expect("stub").prs.push(PullAnswer {
            number,
            state: state.to_owned(),
            title: title.into(),
            head_ref: head_ref.into(),
            body: body.map(str::to_owned),
        });
        self
    }

    /// The compare status `compare(base, head)` answers; unset answers `ahead`.
    pub fn set_compare(
        &self,
        base: impl Into<String>,
        head: impl Into<String>,
        status: &str,
    ) -> &Self {
        self.answers.lock().expect("stub").compares.insert(
            format!("{}...{}", base.into(), head.into()),
            status.to_owned(),
        );
        self
    }

    /// One commit message.
    pub fn commit(&self, sha: impl Into<String>, message: impl Into<String>) -> &Self {
        self.answers
            .lock()
            .expect("stub")
            .commits
            .push(CommitAnswer {
                sha: sha.into(),
                message: message.into(),
            });
        self
    }

    /// One article/research path in the pinned tree.
    pub fn path(&self, path: impl Into<String>) -> &Self {
        self.answers.lock().expect("stub").paths.push(path.into());
        self
    }

    /// Make one endpoint (`branches`, `pulls`, `commits`, `paths`, `backlog`) answer `500`.
    pub fn fail(&self, endpoint: &str) -> &Self {
        self.answers.lock().expect("stub").fail = Some(endpoint.to_owned());
        self
    }

    /// Clear every artefact (branches, PRs, commits, paths) and the failure switch, keeping the
    /// register. Used to isolate one signal at a time.
    pub fn clear_artefacts(&self) -> &Self {
        let mut answers = self.answers.lock().expect("stub");
        answers.branches.clear();
        answers.prs.clear();
        answers.commits.clear();
        answers.paths.clear();
        answers.fail = None;
        drop(answers);
        self
    }
}

async fn handler(State(state): State<HandlerState>, request: axum::extract::Request) -> Response {
    let method = request.method().as_str().to_owned();
    let path = request.uri().path().to_owned();
    let authorization = request
        .headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    state.calls.lock().expect("stub").push(Call {
        method: method.clone(),
        path: path.clone(),
        authorization,
    });
    if method == "POST"
        && path.starts_with("/app/installations/")
        && path.ends_with("/access_tokens")
    {
        return (
            axum::http::StatusCode::CREATED,
            axum::Json(json!({
                "token": "ghs_installation_token",
                "expires_at": "2099-01-01T00:00:00Z",
            })),
        )
            .into_response();
    }
    if method == "GET" && path == "/app" {
        return (
            axum::http::StatusCode::OK,
            axum::Json(json!({"slug": "code-graph-helper-app", "id": 2333879})),
        )
            .into_response();
    }
    if method == "GET" && path.starts_with("/users/") {
        let decoded = path
            .replace("%5B", "[")
            .replace("%5b", "[")
            .replace("%5D", "]")
            .replace("%5d", "]");
        if decoded == "/users/code-graph-helper-app[bot]" {
            return (
                axum::http::StatusCode::OK,
                axum::Json(json!({"login": "code-graph-helper-app[bot]", "id": 245520411})),
            )
                .into_response();
        }
        return not_found();
    }
    if method == "GET" && path == "/user" {
        return (
            axum::http::StatusCode::OK,
            axum::Json(json!({"login": "conveyor-publisher", "id": 42})),
        )
            .into_response();
    }
    let answers = state.answers.lock().expect("stub").clone();
    let fail = |endpoint: &str| answers.fail.as_deref() == Some(endpoint);

    let value = match path.as_str() {
        "/repos/nonagenticai/nonagentic_homepage/contents/docs/blog/BACKLOG.md" => {
            if fail("backlog") {
                return server_error();
            }
            let content =
                base64::engine::general_purpose::STANDARD.encode(answers.backlog.as_bytes());
            json!({
                "type": "file",
                "path": "docs/blog/BACKLOG.md",
                "sha": "backlog-blob",
                "encoding": "base64",
                "content": content,
            })
        }
        "/repos/nonagenticai/nonagentic_homepage/contents/docs/blog/taxonomy.json" => {
            if fail("taxonomy") {
                return server_error();
            }
            let content =
                base64::engine::general_purpose::STANDARD.encode(answers.taxonomy.as_bytes());
            json!({
                "type": "file",
                "path": "docs/blog/taxonomy.json",
                "sha": "taxonomy-blob",
                "encoding": "base64",
                "content": content,
            })
        }
        other if other.starts_with("/repos/nonagenticai/nonagentic_homepage/contents/") => {
            let relative = other
                .strip_prefix("/repos/nonagenticai/nonagentic_homepage/contents/")
                .expect("the guard matched the prefix");
            if fail(relative) {
                return server_error();
            }
            let Some(content) = answers.files.get(relative) else {
                return not_found();
            };
            let encoded = base64::engine::general_purpose::STANDARD.encode(content.as_bytes());
            json!({
                "type": "file",
                "path": relative,
                "sha": format!("{relative}-blob"),
                "encoding": "base64",
                "content": encoded,
            })
        }
        "/repos/nonagenticai/nonagentic_homepage/branches" => {
            if fail("branches") {
                return server_error();
            }
            Value::Array(
                answers
                    .branches
                    .iter()
                    .map(|name| json!({"name": name}))
                    .collect(),
            )
        }
        "/repos/nonagenticai/nonagentic_homepage/pulls" => {
            if fail("pulls") {
                return server_error();
            }
            Value::Array(
                answers
                    .prs
                    .iter()
                    .map(|pr| {
                        json!({
                            "number": pr.number,
                            "state": pr.state,
                            "title": pr.title,
                            "body": pr.body,
                            "head": {"ref": pr.head_ref},
                        })
                    })
                    .collect(),
            )
        }
        "/search/commits" => {
            if fail("commits") {
                return server_error();
            }
            json!({
                "total_count": answers.commits.len(),
                "items": answers
                    .commits
                    .iter()
                    .map(|commit| json!({
                        "sha": commit.sha,
                        "commit": {"message": commit.message},
                    }))
                    .collect::<Vec<_>>(),
            })
        }
        other if other.starts_with("/repos/nonagenticai/nonagentic_homepage/compare/") => {
            if fail("compare") {
                return server_error();
            }
            let spec = other
                .strip_prefix("/repos/nonagenticai/nonagentic_homepage/compare/")
                .expect("the guard matched the prefix");
            let status = answers
                .compares
                .get(spec)
                .cloned()
                .unwrap_or_else(|| "ahead".to_owned());
            json!({"status": status})
        }
        other if other.starts_with("/repos/nonagenticai/nonagentic_homepage/commits/") => {
            if fail("refs") {
                return server_error();
            }
            let reference = other
                .strip_prefix("/repos/nonagenticai/nonagentic_homepage/commits/")
                .expect("the guard matched the prefix");
            let pinned = "1111111111111111111111111111111111111111";
            let sha = if let Some(sha) = answers.ref_shas.get(reference) {
                sha.clone()
            } else if reference.len() == 40
                && reference.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                // A pinned commit SHA resolves to itself.
                reference.to_owned()
            } else if reference == "main" {
                pinned.to_owned()
            } else {
                return not_found();
            };
            json!({"sha": sha})
        }
        other if other.starts_with("/repos/nonagenticai/nonagentic_homepage/git/commits/") => {
            json!({"tree": {"sha": "pinned-tree"}})
        }
        "/repos/nonagenticai/nonagentic_homepage/git/trees/pinned-tree" => {
            if fail("paths") {
                return server_error();
            }
            json!({
                "truncated": false,
                "tree": answers
                    .paths
                    .iter()
                    .map(|path| json!({"path": path, "type": "blob", "sha": "blob-sha"}))
                    .collect::<Vec<_>>(),
            })
        }
        _ => return not_found(),
    };
    (axum::http::StatusCode::OK, axum::Json(value)).into_response()
}

fn server_error() -> Response {
    (
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        axum::Json(json!({"message": "stub failure"})),
    )
        .into_response()
}

fn not_found() -> Response {
    (
        axum::http::StatusCode::NOT_FOUND,
        axum::Json(json!({"message": "no stub"})),
    )
        .into_response()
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

/// One register row, in the homepage's six-column table shape.
pub fn backlog_row(
    id: &str,
    slug: &str,
    series: &str,
    sources: &str,
    rqs: &str,
    status: &str,
) -> String {
    format!("| {id} | `{slug}` | {series} | {sources} | {rqs} | {status} |")
}

/// A register document with the standard header, one or more rows, and a closing note.
pub fn backlog(rows: &[String]) -> String {
    let mut out = String::from(
        "# Commissioning plan\n\n\
         | id | slug | series | sources | rq | status |\n\
         |---|---|---|---|---|---|\n",
    );
    for row in rows {
        out.push_str(row);
        out.push('\n');
    }
    out.push_str("\nTake one row; do not invent a subject that is already assigned.\n");
    out
}
