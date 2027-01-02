//! CONTENT WP1 (conveyor#2941) — the evidence ledger, pinned ingest, typed absences, grounding
//! audit corrections and the evidence precedence rule.
//!
//! `@verify=contentwp1.4` `ledger_ingest_pinned_and_absent`: pinned committed sources record
//! repository/ref/full commit/path/sha256/retrieved_at, a repeat content hash is idempotent, a
//! missing path becomes a typed absence open question, and short/branch/uncommitted requests are
//! refused with a typed 422 before the transport is called.
//! `@verify=contentwp1.5` `ledger_trace_and_supersedes`: a grounding-audit correction writes a new
//! ledger revision marking the old claim superseded with the corrected claim citing the
//! correction evidence, an unknown claim or evidence-free correction is refused leaving the
//! ledger unchanged, and the citable helper refuses superseded claims.
//!
//! `cargo test -p conveyor-actions --test content_evidence`.

use crate::blog_support;
use crate::support;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::to_bytes;
use axum::extract::{Request, State};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use conveyor_actions::content::evidence::{EvidenceLedger, assert_claim_citable, claim_is_citable};
use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const REPO: &str = "acme/site";

/// One test at a time: `CONVEYOR_GITHUB_API_BASE` is process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

// ── the local GitHub Contents stub ──────────────────────────────────────────────────────

#[derive(Clone, Debug)]
struct GhCall {
    path: String,
    query: Option<String>,
    authorization: Option<String>,
}

#[derive(Default)]
struct GhState {
    files: BTreeMap<String, Vec<u8>>,
    calls: Vec<GhCall>,
}

#[derive(Clone)]
struct GhStub {
    base: String,
    state: Arc<Mutex<GhState>>,
}

impl GhStub {
    async fn start() -> GhStub {
        let state: Arc<Mutex<GhState>> = Arc::new(Mutex::new(GhState::default()));
        let app = Router::new().fallback(gh_handler).with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind github stub");
        let addr = listener.local_addr().expect("github stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        GhStub {
            base: format!("http://{addr}"),
            state,
        }
    }

    fn set_file(&self, path: &str, body: &[u8]) {
        self.state
            .lock()
            .expect("gh stub state")
            .files
            .insert(path.to_owned(), body.to_vec());
    }

    fn calls(&self) -> Vec<GhCall> {
        self.state.lock().expect("gh stub state").calls.clone()
    }
}

async fn gh_handler(State(state): State<Arc<Mutex<GhState>>>, request: Request) -> Response {
    let method = request.method().as_str().to_owned();
    let path = request.uri().path().to_owned();
    let query = request.uri().query().map(str::to_owned);
    let authorization = request
        .headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let _body = to_bytes(request.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let segments: Vec<&str> = path.trim_matches('/').split('/').collect();
    let mut guard = state.lock().expect("gh stub state");
    guard.calls.push(GhCall {
        path: path.clone(),
        query,
        authorization,
    });
    if method == "GET" && segments.len() >= 5 && segments[0] == "repos" && segments[3] == "contents"
    {
        let file_path = segments[4..].join("/");
        if let Some(bytes) = guard.files.get(&file_path) {
            let sha = format!("blob-{}", file_path.replace('/', "-"));
            let content = base64::engine::general_purpose::STANDARD.encode(bytes);
            return (
                axum::http::StatusCode::OK,
                axum::Json(json!({
                    "type": "file",
                    "path": file_path,
                    "sha": sha,
                    "encoding": "base64",
                    "content": content,
                })),
            )
                .into_response();
        }
        return (
            axum::http::StatusCode::NOT_FOUND,
            axum::Json(json!({"message": "Not Found"})),
        )
            .into_response();
    }
    (
        axum::http::StatusCode::NOT_FOUND,
        axum::Json(json!({"message": "no stub route"})),
    )
        .into_response()
}

// ── fixtures ─────────────────────────────────────────────────────────────────────────────

async fn ingest_fixture() -> (support::Pg, support::Seeded, support::Running, GhStub) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = GhStub::start().await;
    support::set_env("CONVEYOR_GITHUB_API_BASE", &stub.base);
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.token",
        b"test-github-token",
        "tenant",
    )
    .await
    .expect("seal the github token");
    tx.commit().await.expect("commit secret");
    let running = support::Running::start(&pg).await;
    (pg, seeded, running, stub)
}

async fn plain_fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    (pg, seeded, running)
}

async fn compose(running: &support::Running, title: &str, body: &str, meta: Value) -> Value {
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
    output(&response).clone()
}

/// A tenant `github.token` holding the App credential ingests with a minted installation token.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_app_credential_ingests_with_a_minted_token() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = blog_support::GitHubStub::start().await;
    stub.set_file("docs/evidence/report.md", b"# Pinned report\n");
    support::set_env("CONVEYOR_GITHUB_API_BASE", &stub.base);
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.token",
        blog_support::app_credential_json().as_bytes(),
        "tenant",
    )
    .await
    .expect("seal the App credential");
    tx.commit().await.expect("commit secret");
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "content.evidence_ingest",
            TOKEN,
            json!({
                "repository": REPO,
                "ref": "refs/heads/main",
                "commit": COMMIT,
                "paths": ["docs/evidence/report.md"],
                "title": "App credential evidence",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.evidence_ingest: {body}");
    assert_eq!(output(&body)["absent_paths"], json!([]));

    let calls = stub.calls();
    let mints = calls
        .iter()
        .filter(|call| call.path == "/app/installations/131797507/access_tokens")
        .count();
    assert_eq!(mints, 1, "one installation token mint");
    let read = calls
        .iter()
        .find(|call| call.path.ends_with("/contents/docs/evidence/report.md"))
        .expect("the evidence read");
    assert_eq!(
        read.header("authorization"),
        Some("Bearer ghs_installation_token")
    );
    let key = blog_support::test_private_key_pem();
    let key_line = key.lines().nth(1).expect("a key body line");
    for call in &calls {
        let wire = format!("{:?} {}", call.headers, call.body);
        assert!(
            !wire.contains("private_key_pem") && !wire.contains(key_line),
            "{} {} carried the App credential",
            call.method,
            call.path
        );
    }
    running.shutdown().await;
}

/// A `github.token` that is no usable credential is reported as such, not as a missing secret.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_malformed_credential_is_not_reported_as_missing() {
    let _serial = SERIAL.lock().await;
    let (pg, seeded, running) = plain_fixture().await;
    let ingest = json!({
        "repository": REPO,
        "ref": "refs/heads/main",
        "commit": COMMIT,
        "paths": ["docs/evidence/report.md"],
        "title": "Bad credential evidence",
    });
    let (status, body) = running
        .invoke(
            "content.evidence_ingest",
            TOKEN,
            ingest.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "github_unconfigured", "{body}");

    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.token",
        br#"{"app_id":1,"private_key_pem":"KEY_MARKER"}"#,
        "tenant",
    )
    .await
    .expect("seal the malformed credential");
    tx.commit().await.expect("commit secret");
    let (status, body) = running
        .invoke("content.evidence_ingest", TOKEN, ingest, None, None, None)
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "publish_not_configured", "{body}");
    assert!(!body.to_string().contains("KEY_MARKER"), "{body}");
    running.shutdown().await;
}

// @verify=contentwp1.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ledger_ingest_pinned_and_absent() {
    let _serial = SERIAL.lock().await;
    let (_pg, _seeded, running, stub) = ingest_fixture().await;
    let report = b"# Pinned report\n\nThe measured number is 42.\n";
    stub.set_file("docs/evidence/report.md", report);

    let input = json!({
        "repository": REPO,
        "ref": "refs/heads/main",
        "commit": COMMIT,
        "paths": ["docs/evidence/report.md", "docs/evidence/missing.md"],
        "title": "WP1 pinned evidence",
    });
    let (status, body) = running
        .invoke(
            "content.evidence_ingest",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.evidence_ingest: {body}");
    let out = output(&body);
    let document_id = out["document_id"]
        .as_str()
        .expect("ledger document id")
        .to_owned();
    assert_eq!(out["created"], json!(true));
    assert_eq!(out["schema"], json!("content.evidence_ledger/1"));
    assert_eq!(out["version"], json!(1));
    assert_eq!(out["absent_paths"], json!(["docs/evidence/missing.md"]));

    let ledger = &out["ledger"];
    assert_eq!(ledger["schema"], json!("content.evidence_ledger/1"));
    assert_eq!(ledger["tenant"], json!("dev-a"));
    let sources = ledger["sources"].as_array().expect("sources");
    assert_eq!(sources.len(), 1, "{ledger}");
    let source = &sources[0];
    let expected_sha = conveyor_actions::spec::sha256_hex(report);
    assert_eq!(source["kind"], json!("repo_file"), "{source}");
    assert_eq!(source["repository"], json!(REPO), "{source}");
    assert_eq!(source["ref"], json!("refs/heads/main"), "{source}");
    assert_eq!(source["commit"], json!(COMMIT), "{source}");
    assert_eq!(source["path"], json!("docs/evidence/report.md"), "{source}");
    assert_eq!(source["sha256"], json!(expected_sha), "{source}");
    assert!(source["retrieved_at"].is_string(), "{source}");
    assert!(
        source["id"].as_str().is_some_and(|id| !id.is_empty()),
        "{source}"
    );

    // The missing path is a typed absence open question, never an invented source.
    let questions = ledger["open_questions"].as_array().expect("open_questions");
    assert_eq!(questions.len(), 1, "{ledger}");
    assert_eq!(questions[0]["kind"], json!("typed_absence"));
    assert_eq!(questions[0]["absence"]["kind"], json!("path_not_found"));
    assert_eq!(questions[0]["absence"]["repository"], json!(REPO));
    assert_eq!(questions[0]["absence"]["commit"], json!(COMMIT));
    assert_eq!(
        questions[0]["absence"]["path"],
        json!("docs/evidence/missing.md")
    );

    // The read went through the tenant's sealed token at the pinned ref.
    let calls = stub.calls();
    let expected_query = format!("ref={COMMIT}");
    assert_eq!(calls.len(), 2, "one read per path: {calls:?}");
    assert!(
        calls
            .iter()
            .all(|call| call.authorization.as_deref() == Some("Bearer test-github-token")),
        "{calls:?}"
    );
    assert!(
        calls
            .iter()
            .all(|call| call.query.as_deref() == Some(expected_query.as_str())),
        "{calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|call| call.path == "/repos/acme/site/contents/docs/evidence/report.md"),
        "{calls:?}"
    );

    // Stored as a tenant-scoped document with structured meta and a readable body summary.
    let (status, got) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get: {got}");
    let got = output(&got);
    assert_eq!(
        got["meta"]["evidence_ledger"]["schema"],
        json!("content.evidence_ledger/1")
    );
    assert_eq!(got["meta"]["evidence_ledger"]["tenant"], json!("dev-a"));
    assert_eq!(got["meta"]["content_hash"], out["content_hash"]);
    let stored_body = got["body"].as_str().expect("ledger body");
    assert!(
        stored_body.contains("docs/evidence/report.md"),
        "{stored_body}"
    );
    assert!(
        stored_body.contains("docs/evidence/missing.md"),
        "{stored_body}"
    );

    // A repeat of the same content hash is idempotent: same document, same version.
    let (status, repeat) = running
        .invoke(
            "content.evidence_ingest",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "repeat content.evidence_ingest: {repeat}");
    let repeat_out = output(&repeat);
    assert_eq!(repeat_out["created"], json!(false));
    assert_eq!(repeat_out["document_id"], json!(document_id));
    assert_eq!(repeat_out["version"], json!(1));
    assert_eq!(repeat_out["content_hash"], out["content_hash"]);
    assert_eq!(repeat_out["ledger"]["sources"], out["ledger"]["sources"]);

    // Short SHAs, branches and uncommitted/worktree markers are typed 422s before transport.
    let calls_before_refusals = stub.calls().len();
    let (status, refused) = running
        .invoke(
            "content.evidence_ingest",
            TOKEN,
            json!({
                "repository": REPO,
                "ref": "main",
                "commit": "abc123",
                "paths": ["docs/evidence/report.md"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        json!("invalid_commit"),
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        json!("commit"),
        "{refused}"
    );

    let (status, refused) = running
        .invoke(
            "content.evidence_ingest",
            TOKEN,
            json!({
                "repository": REPO,
                "ref": "main",
                "commit": "main",
                "paths": ["docs/evidence/report.md"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        json!("invalid_commit"),
        "{refused}"
    );

    let (status, refused) = running
        .invoke(
            "content.evidence_ingest",
            TOKEN,
            json!({
                "repository": REPO,
                "ref": "worktree/local",
                "commit": COMMIT,
                "paths": ["docs/evidence/report.md"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        json!("uncommitted_worktree"),
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        json!("ref"),
        "{refused}"
    );

    let (status, refused) = running
        .invoke(
            "content.evidence_ingest",
            TOKEN,
            json!({
                "repository": REPO,
                "ref": "main",
                "commit": COMMIT,
                "paths": [".worktrees/issue-1/docs/evidence/report.md"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        json!("uncommitted_worktree"),
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        json!("paths[0]"),
        "{refused}"
    );
    assert_eq!(
        stub.calls().len(),
        calls_before_refusals,
        "refusals must not reach the GitHub transport"
    );

    running.shutdown().await;
}

// @verify=contentwp1.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ledger_trace_and_supersedes() {
    let _serial = SERIAL.lock().await;
    let (_pg, _seeded, running) = plain_fixture().await;

    let ledger_doc = compose(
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
                "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "retrieved_at": "2026-12-17T00:00:00Z"
            }],
            "claims": [
                {
                    "id": "c1",
                    "text": "The old claim",
                    "status": "verified",
                    "evidence": [{
                        "source_id": "s1",
                        "locator": "docs/evidence/report.md:1",
                        "quote": "old"
                    }]
                },
                {
                    "id": "c2",
                    "text": "A second claim",
                    "status": "verified",
                    "evidence": [{
                        "source_id": "s1",
                        "locator": "docs/evidence/report.md:2",
                        "quote": "second"
                    }]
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
    let ledger_id = ledger_doc["id"].as_str().expect("ledger id").to_owned();
    let ledger_version = ledger_doc["version"].as_i64().expect("ledger version");

    let audit_doc = compose(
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
    let audit_id = audit_doc["id"].as_str().expect("audit id").to_owned();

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
    let out = output(&revised);
    assert_eq!(out["ledger_document_id"], json!(ledger_id));
    assert_eq!(out["previous_version"], json!(ledger_version));
    assert_eq!(out["version"], json!(ledger_version + 1));
    assert_eq!(out["corrections_applied"], json!(1));
    assert_eq!(out["superseded_claim_ids"], json!(["c1"]));
    let revised_id = out["revised_claim_ids"][0]
        .as_str()
        .expect("revised claim id")
        .to_owned();
    assert_eq!(out["audit_document_id"], json!(audit_id));

    let claims = out["ledger"]["claims"].as_array().expect("claims");
    let old_claim = claims
        .iter()
        .find(|claim| claim["id"] == json!("c1"))
        .expect("old claim");
    assert_eq!(old_claim["status"], json!("superseded"), "{old_claim}");
    let corrected = claims
        .iter()
        .find(|claim| claim["id"] == json!(revised_id))
        .expect("corrected claim");
    assert_eq!(corrected["status"], json!("corrected"), "{corrected}");
    assert_eq!(corrected["text"], json!("The corrected claim"));
    assert_eq!(corrected["supersedes"], json!("c1"));
    assert_eq!(corrected["evidence"][0]["source_id"], json!("s1"));
    assert!(
        corrected["evidence"][0]["locator"]
            .as_str()
            .is_some_and(|locator| locator.contains("issue-1")),
        "{corrected}"
    );
    let trace = out["ledger"]["audit_trace"]
        .as_array()
        .expect("audit trace");
    assert_eq!(trace.len(), 1, "{trace:?}");
    assert_eq!(trace[0]["audit_document_id"], json!(audit_id));
    assert_eq!(trace[0]["superseded_claim_id"], json!("c1"));
    assert_eq!(trace[0]["corrected_claim_id"], json!(revised_id));

    // A new revision was written: prior state + the revised ledger.
    let (status, got) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": ledger_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get: {got}");
    let got_out = output(&got);
    assert_eq!(got_out["version"], json!(ledger_version + 1));
    let stored_meta = got_out["meta"].clone();
    let stored_version = got_out["version"].clone();
    assert_eq!(
        stored_meta["evidence_ledger"]["claims"],
        out["ledger"]["claims"]
    );
    assert_eq!(
        stored_meta["evidence_ledger"]["audit_trace"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );
    let (status, revisions) = running
        .invoke(
            "documents.revision_list",
            TOKEN,
            json!({"id": ledger_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.revision_list: {revisions}");
    let list = output(&revisions).as_array().expect("revision list");
    assert_eq!(list.len(), 2, "{revisions}");
    assert_eq!(list[0]["seq"], json!(2));
    assert_eq!(list[0]["label"], json!("evidence_revised"));
    assert_eq!(list[1]["seq"], json!(1));

    // A correction naming an unknown claim is refused and leaves the ledger unchanged.
    let unknown_audit = compose(
        &running,
        "Unknown claim audit",
        "# Grounding audit\n",
        json!({"architecture_audit": {
            "target_commits": [COMMIT],
            "corrections": [{
                "target_claim_id": "missing-claim",
                "issue": "issue-2",
                "corrected_claim": "Something else",
                "evidence_refs": ["s1"],
                "severity": "high"
            }]
        }}),
    )
    .await;
    let unknown_audit_id = unknown_audit["id"].as_str().expect("audit id").to_owned();
    let (status, refused) = running
        .invoke(
            "content.evidence_revise",
            TOKEN,
            json!({
                "ledger_document_id": ledger_id,
                "audit_document_id": unknown_audit_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        json!("unknown_claim"),
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        json!("corrections[0].target_claim_id"),
        "{refused}"
    );

    // A correction citing no evidence is refused and leaves the ledger unchanged.
    let evidence_free_audit = compose(
        &running,
        "Evidence-free audit",
        "# Grounding audit\n",
        json!({"architecture_audit": {
            "target_commits": [COMMIT],
            "corrections": [{
                "target_claim_id": "c2",
                "issue": "issue-3",
                "corrected_claim": "Second corrected",
                "evidence_refs": [],
                "severity": "medium"
            }]
        }}),
    )
    .await;
    let evidence_free_id = evidence_free_audit["id"]
        .as_str()
        .expect("audit id")
        .to_owned();
    let (status, refused) = running
        .invoke(
            "content.evidence_revise",
            TOKEN,
            json!({
                "ledger_document_id": ledger_id,
                "audit_document_id": evidence_free_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        json!("evidence_required"),
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        json!("corrections[0].evidence_refs"),
        "{refused}"
    );

    let (status, unchanged) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": ledger_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get: {unchanged}");
    let unchanged_out = output(&unchanged);
    assert_eq!(
        unchanged_out["version"], stored_version,
        "a refused revision must leave the ledger unchanged"
    );
    assert_eq!(
        unchanged_out["meta"], stored_meta,
        "a refused revision must leave the ledger unchanged"
    );

    // The evidence precedence helper refuses the superseded claim and accepts citable ones.
    let parsed: EvidenceLedger =
        serde_json::from_value(unchanged_out["meta"]["evidence_ledger"].clone())
            .expect("stored ledger shape");
    let old_claim = parsed
        .claims
        .iter()
        .find(|claim| claim.id == "c1")
        .expect("stored old claim");
    let corrected_claim = parsed
        .claims
        .iter()
        .find(|claim| claim.id == revised_id)
        .expect("stored corrected claim");
    let c2 = parsed
        .claims
        .iter()
        .find(|claim| claim.id == "c2")
        .expect("stored c2");
    assert!(!claim_is_citable(old_claim));
    let refusal = assert_claim_citable(old_claim).expect_err("superseded claim is refused");
    assert_eq!(refusal.status, 422);
    assert_eq!(refusal.code, "claim_not_citable");
    assert!(claim_is_citable(corrected_claim));
    assert!(assert_claim_citable(corrected_claim).is_ok());
    assert!(claim_is_citable(c2));

    // An inline audit applies the same correction path without an audit document.
    let (status, inline) = running
        .invoke(
            "content.evidence_revise",
            TOKEN,
            json!({
                "ledger_document_id": ledger_id,
                "audit": {
                    "target_commits": [COMMIT],
                    "decisions": [],
                    "corrections": [{
                        "target_claim_id": "c2",
                        "issue": "issue-4",
                        "corrected_claim": "Second corrected inline",
                        "evidence_refs": ["s1"],
                        "severity": "low"
                    }],
                    "open_questions": []
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "inline audit revise: {inline}");
    let inline_out = output(&inline);
    assert_eq!(inline_out["version"], json!(ledger_version + 2));
    assert!(inline_out["audit_document_id"].is_null(), "{inline}");
    assert_eq!(inline_out["superseded_claim_ids"], json!(["c2"]));
    let inline_revised_id = inline_out["revised_claim_ids"][0]
        .as_str()
        .expect("inline revised claim id")
        .to_owned();
    let inline_claims = inline_out["ledger"]["claims"]
        .as_array()
        .expect("inline claims");
    let inline_c2 = inline_claims
        .iter()
        .find(|claim| claim["id"] == json!("c2"))
        .expect("inline c2");
    assert_eq!(inline_c2["status"], json!("superseded"));
    let inline_corrected = inline_claims
        .iter()
        .find(|claim| claim["id"] == json!(inline_revised_id))
        .expect("inline corrected");
    assert_eq!(inline_corrected["supersedes"], json!("c2"));
    assert_eq!(inline_corrected["text"], json!("Second corrected inline"));

    running.shutdown().await;
}
