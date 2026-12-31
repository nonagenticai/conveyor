//! B03 (#1715): the eight research evidence actions, driven against a local stub.
//!
//! The external services (GitHub, strata-rag, media-discovery, the webscraper and the literature
//! provider) are faked by one axum stub that records every request; no network leaves the box.
//! The typed-absence paths are asserted against the same stub's 404/401 answers and against an
//! unconfigured provider, never against an empty success.
//!
//! `cargo nextest -p conveyor-actions --test research_evidence`.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::to_bytes;
use axum::extract::{Request, State};
use axum::response::{IntoResponse, Response};
use conveyor_actions::integrations::github::{GitHub, RepoRef};
use conveyor_actions::integrations::research_evidence::{
    ArtifactKind, ArtifactLookupIn, BOOK_QUERY_RETIRED, BookQueryIn, CaptureResult,
    artifact_lookup, capture_document_id, capture_static, document_from_capture, media_search,
    media_transcript, papers_search, repo_read, repo_snapshot, research_http,
};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support;

/// A realistic, full 40-hex commit SHA: `repo_read` must refuse anything shorter (a branch).
const SHA: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678";

fn tenant() -> TenantId {
    TenantId::from_uuid(Uuid::from_u128(42)).expect("a non-nil tenant")
}

fn repo() -> RepoRef {
    RepoRef {
        owner: "o".to_owned(),
        name: "r".to_owned(),
    }
}

/// One recorded request: what the stub saw, so an assertion can prove the header/query the
/// action sent (the pinned ref and the bearer).
#[derive(Clone, Debug)]
struct Recorded {
    method: String,
    path: String,
    query: String,
    authorization: String,
}

#[derive(Clone, Default)]
struct Stub {
    requests: Arc<Mutex<Vec<Recorded>>>,
}

impl Stub {
    fn recorded(&self) -> Vec<Recorded> {
        self.requests.lock().expect("requests").clone()
    }

    fn find(&self, method: &str, path: &str) -> Option<Recorded> {
        self.recorded()
            .into_iter()
            .find(|request| request.method == method && request.path == path)
    }
}

/// The path and query a request carried, split so a test can name either.
fn split(uri: &axum::http::Uri) -> (String, String) {
    (
        uri.path().to_owned(),
        uri.query().unwrap_or_default().to_owned(),
    )
}

async fn stub_handler(State(stub): State<Stub>, request: Request) -> Response {
    let method = request.method().as_str().to_owned();
    let (path, query) = split(request.uri());
    let authorization = request
        .headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let bytes = to_bytes(request.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let body: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    stub.requests.lock().expect("record").push(Recorded {
        method: method.clone(),
        path: path.clone(),
        query,
        authorization: authorization.clone(),
    });

    // A deliberately slow scrape, so a test can prove a client timeout is a typed absence.
    if path == "/api/scrape/url"
        && body
            .get("url")
            .and_then(Value::as_str)
            .is_some_and(|url| url.contains("slow"))
    {
        tokio::time::sleep(Duration::from_millis(400)).await;
    }

    // HTTP 200 responses whose body is not a JSON object: an HTML challenge page and a JSON array.
    if method == "POST" && path == "/api/scrape/url" {
        let requested = body.get("url").and_then(Value::as_str).unwrap_or_default();
        if requested.contains("mu-artifact") {
            return (
                axum::http::StatusCode::OK,
                axum::Json(json!({
                    "status": "completed",
                    "error": null,
                    "title": "Visual Management - Lean Enterprise Institute",
                    "text_content": "MU\nVisual Management - Lean Enterprise Institute\nVisual Management\nThe placement in plain view of all tools, parts, production activities, and indicators of production system performance, so the status of the system can be understood at a glance by everyone involved.\nSee:\nAndon\n;\nJidoka",
                    "links": []
                })),
            )
                .into_response();
        }
        if requested.contains("unreadable-html") {
            return (
                axum::http::StatusCode::OK,
                [(axum::http::header::CONTENT_TYPE, "text/html")],
                "<html><body>Cloudflare challenge</body></html>",
            )
                .into_response();
        }
        if requested.contains("unreadable-array") {
            return (
                axum::http::StatusCode::OK,
                axum::Json(json!(["not", "an", "object"])),
            )
                .into_response();
        }
        if requested.contains("null-error-200") && !requested.contains("non-null-error-200") {
            return (
                axum::http::StatusCode::OK,
                axum::Json(json!({
                    "status": "completed",
                    "error": null,
                    "title": "Null Error Page",
                    "text_content": "# Hello\n\nworld",
                    "links": []
                })),
            )
                .into_response();
        }
        if requested.contains("non-null-error-200") {
            return (
                axum::http::StatusCode::OK,
                axum::Json(json!({
                    "status": "failed",
                    "error": "scrape refused",
                    "text_content": null
                })),
            )
                .into_response();
        }
        if requested.contains("status-500") {
            return (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(json!({"status": "failed", "error": null, "text_content": ""})),
            )
                .into_response();
        }
    }

    let (status, value) = respond(&method, &path, &authorization, &body);
    (status, axum::Json(value)).into_response()
}

fn respond(
    method: &str,
    path: &str,
    authorization: &str,
    body: &Value,
) -> (axum::http::StatusCode, Value) {
    use axum::http::StatusCode as S;
    let ok = S::OK;
    match (method, path) {
        ("GET", "/repos/o/r/git/ref/heads/main") => {
            (ok, json!({"object": {"sha": "commit-1", "type": "commit"}}))
        }
        ("GET", "/repos/o/r/git/ref/heads/branch") => (ok, json!({"object": {"sha": "branch-1"}})),
        ("GET", "/repos/o/r/git/commits/commit-1") => (ok, json!({"tree": {"sha": "tree-1"}})),
        ("GET", "/repos/o/r/git/trees/tree-1") => (
            ok,
            json!({
                "truncated": false,
                "tree": [
                    {"path": "docs/blog/sources.toml", "type": "blob", "sha": "blob-sources"},
                    {"path": "docs/blog/books.toml", "type": "blob", "sha": "blob-books"},
                    {"path": "docs/SPEC_V2.md", "type": "blob", "sha": "blob-spec"},
                    {"path": "docs/design/GEMBA-WALK-PRESENCE.md", "type": "blob", "sha": "blob-presence"},
                    {"path": "src/main.rs", "type": "blob", "sha": "blob-main"}
                ]
            }),
        ),
        ("GET", "/repos/o/r/contents/docs/blog/sources.toml") => (
            ok,
            json!({
                "type": "file",
                "path": "docs/blog/sources.toml",
                "sha": "blob-sources",
                "encoding": "base64",
                // base64("# sources\n")
                "content": "IyBzb3VyY2VzCg=="
            }),
        ),
        ("GET", "/repos/o/r/contents/docs/SPEC_V2.md") => (
            ok,
            json!({
                "type": "file",
                "path": "docs/SPEC_V2.md",
                "sha": "blob-spec",
                "encoding": "base64",
                // base64("# spec\n")
                "content": "IyBzcGVjCg=="
            }),
        ),
        ("GET", "/repos/o/r/contents/docs/design/GEMBA-WALK-PRESENCE.md") => (
            ok,
            json!({
                "type": "file",
                "path": "docs/design/GEMBA-WALK-PRESENCE.md",
                "sha": "blob-presence",
                "encoding": "base64",
                // base64("# presence\n")
                "content": "IyBwcmVzZW5jZQo="
            }),
        ),
        ("GET", "/repos/o/r/contents/docs/blog/missing.toml") => {
            (S::NOT_FOUND, json!({"message": "Not Found"}))
        }
        ("POST", "/api/query") => {
            let malformed = body
                .get("query")
                .and_then(Value::as_str)
                .is_some_and(|query| query.contains("malformed"));
            if malformed {
                // A wrong-shaped `results` member: not an array, so not a no-hits answer.
                (ok, json!({"results": {"oops": true}}))
            } else {
                (
                    ok,
                    json!({
                        "results": [
                            {"title": "A Book", "source": "edition-1", "page_start": 12, "page_end": 14, "text": "one"},
                            {"title": "Another Book", "source": "edition-2", "page_start": 3, "page_end": 5, "text": "two"}
                        ]
                    }),
                )
            }
        }
        ("POST", "/api/search") => {
            if authorization == "Bearer refuse" {
                (S::UNAUTHORIZED, json!({"detail": "licence required"}))
            } else if body
                .get("query")
                .and_then(Value::as_str)
                .is_some_and(|query| query.contains("malformed"))
            {
                // An `items` member that is not an array: never read as an empty result.
                (ok, json!({"items": "nope"}))
            } else {
                (ok, json!({"items": [{"id": "m1", "title": "clip"}]}))
            }
        }
        ("GET", "/api/items/m1/transcript") => (ok, json!({"transcript": "hello world"})),
        ("GET", "/api/items/none/transcript") => (S::NOT_FOUND, json!({"detail": "no transcript"})),
        ("POST", "/api/scrape/url") => {
            let requested = body.get("url").and_then(Value::as_str).unwrap_or_default();
            if requested.contains("refuse-error") {
                // HTTP 200 with an explicit non-null error: a refusal, never a capture.
                (
                    ok,
                    json!({
                        "status": "failed",
                        "error": "scrape refused",
                        "text_content": null
                    }),
                )
            } else if requested.contains("refuse-status") {
                (
                    S::INTERNAL_SERVER_ERROR,
                    json!({"status": "failed", "error": null, "text_content": ""}),
                )
            } else if requested.contains("js-only") {
                (
                    ok,
                    json!({
                        "status": "completed",
                        "error": null,
                        "title": "JS only",
                        "text_content": "   "
                    }),
                )
            } else {
                (
                    ok,
                    json!({
                        "status": "completed",
                        "error": null,
                        "title": "A Page",
                        "text_content": "# Hello\n\nworld",
                        "links": [
                            {"url": "https://example.test/a"},
                            {"url": "https://example.test/b"}
                        ]
                    }),
                )
            }
        }
        ("GET", "/repos/o/r/pulls/7") => (
            ok,
            json!({
                "number": 7,
                "state": "closed",
                "merged": true,
                "merged_at": "2026-01-02T03:04:05Z",
                "head": {"sha": "head-7"},
                "merge_commit_sha": "merge-7"
            }),
        ),
        ("GET", "/repos/o/r/pulls/999") => (S::NOT_FOUND, json!({"message": "Not Found"})),
        ("GET", "/repos/o/r/pulls/8") => (
            ok,
            json!({
                "number": 8,
                "state": "open",
                "merged": false,
                "merged_at": null,
                "head": {"sha": "head-8"},
                "merge_commit_sha": null
            }),
        ),
        ("GET", "/repos/o/r/pulls/9") => (
            ok,
            json!({
                "number": 9,
                "state": "open",
                "merged": false,
                "merged_at": null,
                "head": {"sha": "head-9"},
                "merge_commit_sha": null
            }),
        ),
        ("GET", "/repos/o/r/commits/abc") => (ok, json!({"sha": "abc"})),
        ("GET", "/repos/o/r/commits/merge-7/check-runs") => (
            ok,
            json!({"check_runs": [{"name": "ci", "status": "completed", "conclusion": "success"}]}),
        ),
        ("GET", "/repos/o/r/commits/abc/check-runs") => (
            ok,
            json!({"check_runs": [{"name": "ci", "status": "completed", "conclusion": "success"}]}),
        ),
        ("GET", "/repos/o/r/commits/branch-1/check-runs") => (ok, json!({"check_runs": []})),
        // A check-runs read that 404s for a PR whose state resolved.
        ("GET", "/repos/o/r/commits/head-8/check-runs") => {
            (S::NOT_FOUND, json!({"message": "Not Found"}))
        }
        // A wrong-shaped check-runs body (no `check_runs` array).
        ("GET", "/repos/o/r/commits/head-9/check-runs") => (ok, json!({"runs": []})),
        // The pinned file's commit has a genuinely empty check-run array.
        (method, path)
            if method == "GET"
                && path == format!("/repos/o/r/commits/{SHA}/check-runs").as_str() =>
        {
            (ok, json!({"check_runs": []}))
        }
        _ => (S::NOT_FOUND, json!({"message": "no stub", "path": path})),
    }
}

async fn start() -> (Stub, String) {
    let stub = Stub::default();
    let app = Router::new()
        .fallback(stub_handler)
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (stub, format!("http://{addr}"))
}

// ── B03.1 ───────────────────────────────────────────────────────────────────────────────────

/// `@verify=B03.1` — a snapshot names the resolved commit and every matched blob's SHA; an
/// unresolved branch is a typed `unavailable`, never an empty snapshot.
#[tokio::test]
async fn b03_1_repo_snapshot_pins() {
    let (stub, base) = start().await;
    let github = GitHub::with_api("token", &base).expect("github");

    let found =
        serde_json::to_value(repo_snapshot(&github, &repo(), "main", &[]).await).expect("json");
    assert_eq!(found["status"], "found");
    assert_eq!(found["commit"], "commit-1");
    assert_eq!(
        stub.find("GET", "/repos/o/r/git/ref/heads/main")
            .expect("the branch read")
            .authorization,
        "Bearer token",
        "the GitHub bearer is sent"
    );
    let entries = found["entries"].as_array().expect("entries");
    assert_eq!(
        entries.len(),
        2,
        "only the two research registers match the default set"
    );
    assert!(entries.iter().any(|entry| {
        entry["path"] == "docs/blog/sources.toml" && entry["blob_sha"] == "blob-sources"
    }));
    assert!(entries.iter().any(|entry| {
        entry["path"] == "docs/blog/books.toml" && entry["blob_sha"] == "blob-books"
    }));

    let missing =
        serde_json::to_value(repo_snapshot(&github, &repo(), "no-such-branch", &[]).await)
            .expect("json");
    assert_eq!(missing["status"], "unavailable");
    assert!(
        missing.get("entries").is_none(),
        "an unresolved branch must not read as an empty snapshot: {missing}"
    );
}

// ── B03.2 ───────────────────────────────────────────────────────────────────────────────────

/// `@verify=B03.2` — a file is read at a pinned commit with its blob SHA and content hash; a path
/// outside the allow-list is refused before any call; a missing path is a typed `not_found`.
#[tokio::test]
async fn b03_2_repo_read_pins_sha() {
    let (stub, base) = start().await;
    let github = GitHub::with_api("token", &base).expect("github");

    let found =
        serde_json::to_value(repo_read(&github, &repo(), SHA, "docs/blog/sources.toml").await)
            .expect("json");
    assert_eq!(found["status"], "found");
    assert_eq!(found["content"], "# sources\n");
    assert_eq!(found["blob_sha"], "blob-sources");
    // The hash is over the exact bytes, not the path or a branch name.
    assert_eq!(
        found["content_sha256"],
        "bc7b7c2911d2235be71533220d9835addf0ff1095df5f40fdfbb126459e631b8"
    );
    let contents = stub
        .find("GET", "/repos/o/r/contents/docs/blog/sources.toml")
        .expect("a contents read");
    assert_eq!(
        contents.query,
        format!("ref={SHA}"),
        "the read is pinned to the commit sha"
    );

    // A branch name is a moving ref: refused before any call.
    let branch =
        serde_json::to_value(repo_read(&github, &repo(), "main", "docs/blog/sources.toml").await)
            .expect("json");
    assert_eq!(branch["status"], "refused");
    assert!(
        !stub
            .recorded()
            .iter()
            .any(|request| request.query == "ref=main"),
        "a branch must never reach GitHub as a ref"
    );

    let refused =
        serde_json::to_value(repo_read(&github, &repo(), SHA, "src/main.rs").await).expect("json");
    assert_eq!(refused["status"], "refused");
    assert!(
        stub.find("GET", "/repos/o/r/contents/src/main.rs")
            .is_none(),
        "a path outside the allow-list is never read"
    );

    let traversal =
        serde_json::to_value(repo_read(&github, &repo(), SHA, "docs/blog/../secrets").await)
            .expect("json");
    assert_eq!(traversal["status"], "refused");
    assert!(
        stub.recorded()
            .iter()
            .all(|request| !request.path.contains("secrets")),
        "a traversal path is never read: {:?}",
        stub.recorded()
    );

    let missing =
        serde_json::to_value(repo_read(&github, &repo(), SHA, "docs/blog/missing.toml").await)
            .expect("json");
    assert_eq!(missing["status"], "not_found");
}

/// `@verify=BLR.10` — the research allow-list covers the documented public `docs/` subtree, so
/// `docs/SPEC_V2.md` and `docs/design/GEMBA-WALK-PRESENCE.md` read at the pinned commit with their
/// blob SHA and content hash, while a path outside `docs/` is refused before any GitHub call.
#[tokio::test]
async fn repo_read_allows_public_docs_and_refuses_outside_paths() {
    let (stub, base) = start().await;
    let github = GitHub::with_api("token", &base).expect("github");

    let spec = serde_json::to_value(repo_read(&github, &repo(), SHA, "docs/SPEC_V2.md").await)
        .expect("json");
    assert_eq!(spec["status"], "found");
    assert_eq!(spec["path"], "docs/SPEC_V2.md");
    assert_eq!(spec["blob_sha"], "blob-spec");
    assert_eq!(spec["content"], "# spec\n");
    assert_eq!(
        spec["content_sha256"],
        conveyor_actions::spec::sha256_hex(b"# spec\n")
    );

    let presence = serde_json::to_value(
        repo_read(&github, &repo(), SHA, "docs/design/GEMBA-WALK-PRESENCE.md").await,
    )
    .expect("json");
    assert_eq!(presence["status"], "found");
    assert_eq!(presence["path"], "docs/design/GEMBA-WALK-PRESENCE.md");
    assert_eq!(presence["blob_sha"], "blob-presence");
    assert_eq!(presence["content"], "# presence\n");
    assert_eq!(
        presence["content_sha256"],
        conveyor_actions::spec::sha256_hex(b"# presence\n")
    );

    let refused =
        serde_json::to_value(repo_read(&github, &repo(), SHA, "src/main.rs").await).expect("json");
    assert_eq!(refused["status"], "refused");
    assert!(
        refused["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("allow-list") && reason.contains("docs/")),
        "{refused}"
    );
    assert!(
        stub.find("GET", "/repos/o/r/contents/src/main.rs")
            .is_none(),
        "a path outside docs/ is never read"
    );
}

/// `@verify=BLR.11` — a traversal, absolute, backslash or dot/empty-segment path is refused before
/// any GitHub request; the prefix check cannot be widened by `..`.
#[tokio::test]
async fn repo_read_refuses_path_traversal() {
    let (stub, base) = start().await;
    let github = GitHub::with_api("token", &base).expect("github");

    for path in [
        "docs/blog/../secrets",
        "docs/../.env",
        "docs/design/../../src/main.rs",
        "/etc/passwd",
        "/docs/SPEC_V2.md",
        "docs//SPEC_V2.md",
        "docs/./SPEC_V2.md",
        "docs\\SPEC_V2.md",
        "docs/blog/",
        "",
    ] {
        let refused =
            serde_json::to_value(repo_read(&github, &repo(), SHA, path).await).expect("json");
        assert_eq!(refused["status"], "refused", "path {path:?}: {refused}");
        assert_eq!(refused["path"], path);
        assert!(
            refused["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("allow-list")),
            "path {path:?}: {refused}"
        );
    }
    assert!(
        stub.recorded().is_empty(),
        "no refused path reaches GitHub: {:?}",
        stub.recorded()
    );
}

/// `@verify=BLR.12` — `repo_snapshot` applies the same `docs/` allow-list to caller patterns and
/// never lists a path `repo_read` would refuse.
#[tokio::test]
async fn repo_snapshot_applies_the_read_allow_list() {
    let (_stub, base) = start().await;
    let github = GitHub::with_api("token", &base).expect("github");

    let design = serde_json::to_value(
        repo_snapshot(&github, &repo(), "main", &["docs/design/*".to_owned()]).await,
    )
    .expect("json");
    assert_eq!(design["status"], "found");
    let entries = design["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 1, "{design}");
    assert_eq!(entries[0]["path"], "docs/design/GEMBA-WALK-PRESENCE.md");
    assert_eq!(entries[0]["blob_sha"], "blob-presence");

    let src =
        serde_json::to_value(repo_snapshot(&github, &repo(), "main", &["src/*".to_owned()]).await)
            .expect("json");
    assert_eq!(src["status"], "found");
    assert!(
        src["entries"].as_array().expect("entries").is_empty(),
        "caller patterns cannot list paths outside docs/: {src}"
    );

    let all =
        serde_json::to_value(repo_snapshot(&github, &repo(), "main", &["*".to_owned()]).await)
            .expect("json");
    let paths: Vec<&str> = all["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .filter_map(|entry| entry["path"].as_str())
        .collect();
    assert!(
        paths.iter().all(|path| path.starts_with("docs/")),
        "only docs entries are listed: {paths:?}"
    );
    assert!(
        !paths.contains(&"src/main.rs"),
        "src/main.rs is outside the allow-list: {paths:?}"
    );
}

// ── B03.3 ───────────────────────────────────────────────────────────────────────────────────

/// `@verify=B03.3` — `research.book_query` is retired (owner ruling 2026-12-07): the registered
/// action handler fails closed with a typed `unavailable` naming the retirement, never an empty
/// hit list or a shelf request, and the closed input still refuses a forged tenant field.
/// `@verify=BLR.7`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn b03_3_book_query_returns_retired_unavailable() {
    let (stub, base) = start().await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &base);
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-book-retired", "alice", "Alice").await;
    let request = conveyor_actions::InvokeRequest {
        action: "research.book_query".to_owned(),
        input: json!({"query": "the question", "source_ids": ["edition-1"]}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: conveyor_auth::Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        credential_alias: None,
        request_id: Some("rid-research.book_query".to_owned()),
        trace_id: Some("trace-research.book_query".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    };
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request,
    )
    .await
    .expect("the retired book query action answers typed unavailable");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let out = &outcome.body["output"];
    assert_eq!(out["status"], "unavailable", "{out}");
    let reason = out["reason"].as_str().expect("the retirement reason");
    assert_eq!(reason, BOOK_QUERY_RETIRED);
    assert!(
        reason.contains("book_query retired"),
        "the reason names the retired tool: {reason}"
    );
    assert!(
        reason.contains("secondary") && reason.contains("research.web_capture"),
        "the reason names the secondary-capture route: {reason}"
    );
    assert!(out.get("hits").is_none(), "not an empty hit list: {out}");
    assert!(
        stub.recorded().is_empty(),
        "the retired handler must not contact the shelf: {:?}",
        stub.recorded()
    );
    support::unset_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL");
    // An external caller cannot supply the tenant: the closed input refuses the field.
    assert!(
        serde_json::from_value::<BookQueryIn>(json!({"query": "q", "tenant": "forged"})).is_err()
    );
}

// ── B03.4 ───────────────────────────────────────────────────────────────────────────────────

/// `@verify=B03.4` — a configured service returns its item list; a missing token or a 401 is a
/// typed `unavailable`, never an empty result.
#[tokio::test]
async fn b03_4_media_search_unavailable() {
    let (stub, base) = start().await;
    let http = reqwest::Client::new();

    let found = serde_json::to_value(media_search(&http, &base, Some("good"), "clip", 5).await)
        .expect("json");
    assert_eq!(found["status"], "found");
    assert_eq!(found["items"][0]["id"], "m1");
    assert_eq!(
        stub.find("POST", "/api/search")
            .expect("a media search")
            .authorization,
        "Bearer good",
        "the licence bearer is sent"
    );

    let no_token =
        serde_json::to_value(media_search(&http, &base, None, "clip", 5).await).expect("json");
    assert_eq!(no_token["status"], "unavailable");
    assert!(no_token.get("items").is_none());

    let refused = serde_json::to_value(media_search(&http, &base, Some("refuse"), "clip", 5).await)
        .expect("json");
    assert_eq!(refused["status"], "unavailable");
    assert!(refused.get("items").is_none());

    // A wrong-shaped `items` member is a typed absence, never an empty item list.
    let malformed =
        serde_json::to_value(media_search(&http, &base, Some("good"), "malformed", 5).await)
            .expect("json");
    assert_eq!(malformed["status"], "unavailable");
    assert!(malformed.get("items").is_none());
}

// ── B03.5 ───────────────────────────────────────────────────────────────────────────────────

/// `@verify=B03.5` — a transcript is returned when the item has one; a missing transcript is a
/// typed `unavailable` with no `transcript` field, never a fabricated one.
#[tokio::test]
async fn b03_5_media_transcript_typed() {
    let (_stub, base) = start().await;
    let http = reqwest::Client::new();

    let found = serde_json::to_value(media_transcript(&http, &base, Some("good"), "m1").await)
        .expect("json");
    assert_eq!(found["status"], "found");
    assert_eq!(found["transcript"], "hello world");

    let missing = serde_json::to_value(media_transcript(&http, &base, Some("good"), "none").await)
        .expect("json");
    assert_eq!(missing["status"], "unavailable");
    assert!(
        missing.get("transcript").is_none(),
        "absence is not a fabricated transcript: {missing}"
    );
}

// ── B03.6 ───────────────────────────────────────────────────────────────────────────────────

/// `@verify=B03.6` — an empty literature provider URL fails closed: a typed `unavailable` naming
/// the missing provider, never an empty list that reads as "no literature exists".
#[tokio::test]
async fn b03_6_papers_fail_closed() {
    let http = reqwest::Client::new();
    let absent =
        serde_json::to_value(papers_search(&http, None, "the question").await).expect("json");
    assert_eq!(absent["status"], "unavailable");
    assert!(
        absent["reason"]
            .as_str()
            .expect("a reason")
            .contains("RESEARCH_LITERATURE_URL"),
        "the reason names the missing provider: {absent}"
    );
    assert!(
        absent.get("hits").is_none(),
        "never an empty list that reads as no literature: {absent}"
    );

    let empty =
        serde_json::to_value(papers_search(&http, Some("  "), "the question").await).expect("json");
    assert_eq!(empty["status"], "unavailable");
}

// ── B03.7 ───────────────────────────────────────────────────────────────────────────────────

/// `@verify=B03.7` — a static page is captured as Markdown and the row it is stored as carries
/// that Markdown; a page with no static text is a typed `unavailable`, not a retry loop.
#[tokio::test]
async fn b03_7_web_capture_document() {
    let (_stub, base) = start().await;
    let http = research_http(Duration::from_secs(5));

    let capture = match capture_static(&http, &base, "https://example.test/page").await {
        CaptureResult::Captured(capture) => capture,
        CaptureResult::Unavailable { reason } => panic!("expected a capture: {reason}"),
    };
    assert_eq!(capture.title, "A Page");
    assert_eq!(capture.markdown, "# Hello\n\nworld");
    assert_eq!(capture.word_count, 3);
    assert_eq!(capture.links.len(), 2);

    let tenant = tenant();
    let document = document_from_capture(&capture, tenant, Uuid::now_v7());
    assert_eq!(document.kind, "document");
    assert_eq!(
        document.body.as_deref(),
        Some("# Hello\n\nworld"),
        "the Markdown is what is stored"
    );
    assert_eq!(document.content_hash.as_deref().map(str::len), Some(64));
    // Content-addressed: a repeat capture of unchanged evidence is the same row.
    let again = document_from_capture(&capture, tenant, Uuid::now_v7());
    assert_eq!(document.id, again.id);
    assert_eq!(document.id, capture_document_id(&capture, tenant));
    // Tenant-scoped: another tenant capturing the same page gets a distinct id, so the two
    // inserts cannot collide on the global document primary key (no 500).
    let other = TenantId::from_uuid(Uuid::from_u128(43)).expect("a second tenant");
    assert_ne!(document.id, capture_document_id(&capture, other));

    let js_only = capture_static(&http, &base, "https://example.test/js-only").await;
    match js_only {
        CaptureResult::Unavailable { reason } => {
            assert!(
                reason.contains("static text"),
                "the reason names the cause: {reason}"
            );
        }
        CaptureResult::Captured(_) => panic!("a JS-only page must not be captured"),
    }

    // A client timeout is a typed `unavailable`, not a hung call or a fabricated capture.
    let slow = research_http(Duration::from_millis(100));
    match capture_static(&slow, &base, "https://example.test/slow").await {
        CaptureResult::Unavailable { reason } => {
            assert!(
                reason.contains("timed out"),
                "a timeout is named as one: {reason}"
            );
        }
        CaptureResult::Captured(_) => panic!("a slow page must not be captured within the timeout"),
    }
}

/// `@verify=B023.1` — the webscraper's HTTP 200 success body carries `"error": null`; a JSON null
/// error is not a refusal, so the static capture succeeds with its title, Markdown and links.
#[tokio::test]
async fn web_capture_accepts_http_200_with_null_error() {
    let (_stub, base) = start().await;
    let http = research_http(Duration::from_secs(5));

    let capture = match capture_static(&http, &base, "https://example.test/page").await {
        CaptureResult::Captured(capture) => capture,
        CaptureResult::Unavailable { reason } => panic!("expected a capture: {reason}"),
    };
    assert_eq!(capture.title, "A Page");
    assert_eq!(capture.markdown, "# Hello\n\nworld");
    assert_eq!(capture.word_count, 3);
    assert_eq!(capture.links.len(), 2);
}

/// `@verify=B023.2` — a non-null error (even with HTTP 200) and a non-success status both refuse
/// as typed `unavailable`, naming the webscraper refusal and returning no capture.
#[tokio::test]
async fn web_capture_refuses_non_null_error() {
    let (_stub, base) = start().await;
    let http = research_http(Duration::from_secs(5));

    match capture_static(&http, &base, "https://example.test/refuse-error").await {
        CaptureResult::Unavailable { reason } => {
            assert!(
                reason.contains("refused"),
                "the reason names the refusal: {reason}"
            );
            assert!(
                reason.contains("scrape refused"),
                "the non-null error detail is kept: {reason}"
            );
        }
        CaptureResult::Captured(_) => panic!("a non-null error must not be captured"),
    }

    match capture_static(&http, &base, "https://example.test/refuse-status").await {
        CaptureResult::Unavailable { reason } => {
            assert!(
                reason.contains("refused"),
                "a non-success status is a refusal: {reason}"
            );
        }
        CaptureResult::Captured(_) => panic!("HTTP 500 must not be captured"),
    }
}

// ── B03.8 ───────────────────────────────────────────────────────────────────────────────────

/// `@verify=B03.8` — an artefact lookup returns the state, the SHA, a PR's `merged_at` and its
/// check runs; an unknown reference is a typed `not_found`, never an invented state.
#[tokio::test]
async fn b03_8_artifact_lookup_state() {
    let (_stub, base) = start().await;
    let github = GitHub::with_api("token", &base).expect("github");

    let pr = ArtifactLookupIn {
        repo: "o/r".to_owned(),
        kind: ArtifactKind::Pr,
        reference: "7".to_owned(),
        pin: None,
    };
    let found = serde_json::to_value(artifact_lookup(&github, &repo(), &pr).await).expect("json");
    assert_eq!(found["status"], "found");
    assert_eq!(found["kind"], "pr");
    assert_eq!(found["state"], "merged");
    assert_eq!(found["sha"], "merge-7");
    assert_eq!(found["merged_at"], "2026-01-02T03:04:05Z");
    assert_eq!(found["check_runs"][0]["name"], "ci");
    assert_eq!(found["check_runs"][0]["conclusion"], "success");

    let unknown = ArtifactLookupIn {
        reference: "999".to_owned(),
        ..pr.clone()
    };
    let missing =
        serde_json::to_value(artifact_lookup(&github, &repo(), &unknown).await).expect("json");
    assert_eq!(missing["status"], "not_found");
    assert!(
        missing.get("state").is_none(),
        "no invented state: {missing}"
    );

    // The PR resolves but its check runs cannot be read: a typed absence, not Found{[]}.
    let no_checks = ArtifactLookupIn {
        reference: "8".to_owned(),
        ..pr.clone()
    };
    let no_checks =
        serde_json::to_value(artifact_lookup(&github, &repo(), &no_checks).await).expect("json");
    assert_eq!(no_checks["status"], "unavailable");
    assert!(
        no_checks.get("check_runs").is_none(),
        "an unread check-runs list is not an empty Found: {no_checks}"
    );

    // A wrong-shaped check-runs body is likewise a typed absence.
    let malformed = ArtifactLookupIn {
        reference: "9".to_owned(),
        ..pr.clone()
    };
    let malformed =
        serde_json::to_value(artifact_lookup(&github, &repo(), &malformed).await).expect("json");
    assert_eq!(malformed["status"], "unavailable");

    let branch = ArtifactLookupIn {
        kind: ArtifactKind::Branch,
        reference: "branch".to_owned(),
        ..pr.clone()
    };
    let branch =
        serde_json::to_value(artifact_lookup(&github, &repo(), &branch).await).expect("json");
    assert_eq!(branch["status"], "found");
    assert_eq!(branch["sha"], "branch-1");
    assert_eq!(branch["state"], "branch");

    // A file read requires a full-sha pin; the default branch is a moving ref.
    let file = "docs/blog/sources.toml".to_owned();
    let unpinned = ArtifactLookupIn {
        kind: ArtifactKind::File,
        reference: file.clone(),
        pin: None,
        ..pr.clone()
    };
    let unpinned =
        serde_json::to_value(artifact_lookup(&github, &repo(), &unpinned).await).expect("json");
    assert_eq!(unpinned["status"], "unavailable");
    let branch_pin = ArtifactLookupIn {
        kind: ArtifactKind::File,
        reference: file.clone(),
        pin: Some("main".to_owned()),
        ..pr.clone()
    };
    let branch_pin =
        serde_json::to_value(artifact_lookup(&github, &repo(), &branch_pin).await).expect("json");
    assert_eq!(branch_pin["status"], "unavailable");
    let pinned = ArtifactLookupIn {
        kind: ArtifactKind::File,
        reference: file,
        pin: Some(SHA.to_owned()),
        ..pr
    };
    let pinned =
        serde_json::to_value(artifact_lookup(&github, &repo(), &pinned).await).expect("json");
    assert_eq!(pinned["status"], "found");
    assert_eq!(pinned["sha"], "blob-sources");
    assert_eq!(
        pinned["check_runs"].as_array().map(Vec::len),
        Some(0),
        "a genuinely empty check-run array stays a Found with no checks"
    );
}

async fn invoke_web_capture(
    pg: &support::Pg,
    seeded: &support::Seeded,
    url: &str,
) -> conveyor_actions::InvokeOutcome {
    let request = conveyor_actions::InvokeRequest {
        action: "research.web_capture".to_owned(),
        input: json!({"url": url}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: conveyor_auth::Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        credential_alias: None,
        request_id: Some("rid-research.web_capture".to_owned()),
        trace_id: Some("trace-research.web_capture".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    };
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request,
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "research.web_capture refused: {} — {}",
            error.code, error.detail
        )
    })
}

/// @verify=VCP.5 — `research.web_capture` persists and returns `fetched_at` and `text_sha256`;
/// a repeat capture of the same page resolves to the same stored document and metadata.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn web_capture_reports_hash_and_fetched_at() {
    let (_stub, base) = start().await;
    support::set_env("CONVEYOR_EXTERNAL_WEBSCRAPER_URL", &base);
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-capture", "alice", "Alice").await;

    let first = invoke_web_capture(&pg, &seeded, "https://example.test/page").await;
    assert_eq!(first.status, 200, "{}", first.body);
    let out = &first.body["output"];
    assert_eq!(out["status"], "found", "{out}");
    let expected = conveyor_blog::sha256_hex(b"# Hello\n\nworld");
    assert_eq!(out["text_sha256"], json!(expected), "{out}");
    let fetched_at = out["fetched_at"].as_str().expect("fetched_at");
    assert!(
        fetched_at.len() == 20 && fetched_at.ends_with('Z'),
        "fetched_at is RFC 3339 UTC: {fetched_at:?}"
    );
    let document_id = out["document_id"].as_str().expect("document id");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let document = conveyor_store::document::get_document_tx(
        &mut tx,
        seeded.tenant,
        Uuid::parse_str(document_id).expect("document uuid"),
    )
    .await
    .expect("read capture document")
    .expect("the capture document exists");
    assert_eq!(document.meta["fetched_at"], json!(fetched_at));
    assert_eq!(document.meta["text_sha256"], json!(expected));
    assert_eq!(
        document.external_ref.as_deref(),
        Some("https://example.test/page")
    );

    // Repeat capture is the same document with the same persisted hash and timestamp.
    let second = invoke_web_capture(&pg, &seeded, "https://example.test/page").await;
    assert_eq!(second.status, 200, "{}", second.body);
    assert_eq!(second.body["output"]["document_id"], json!(document_id));
    assert_eq!(second.body["output"]["fetched_at"], json!(fetched_at));
    assert_eq!(second.body["output"]["text_sha256"], json!(expected));
    support::unset_env("CONVEYOR_EXTERNAL_WEBSCRAPER_URL");
}

// ── BLR.8 ────────────────────────────────────────────────────────────────────────────────────

/// `@verify=BLR.8` — an HTTP 200 whose body is not a JSON object (an HTML challenge page or a
/// JSON array) is a typed unreadable response, never the misleading "no static text / may need
/// JavaScript" reason.
#[tokio::test]
async fn web_capture_refuses_an_unreadable_response() {
    let (_stub, base) = start().await;
    let http = research_http(Duration::from_secs(5));

    for url in [
        "https://example.test/unreadable-html",
        "https://example.test/unreadable-array",
    ] {
        match capture_static(&http, &base, url).await {
            CaptureResult::Unavailable { reason } => {
                assert!(
                    reason.contains("unreadable response"),
                    "the reason names the unreadable response: {reason}"
                );
                assert!(
                    reason.contains("not a JSON object"),
                    "the reason names the body shape: {reason}"
                );
                assert!(
                    !reason.contains("JavaScript") && !reason.contains("static text"),
                    "an unreadable body is not misclassified as JS-only: {reason}"
                );
            }
            CaptureResult::Captured(_) => {
                panic!("an unreadable response must not be captured: {url}")
            }
        }
    }
}

// ── BLR.9 ────────────────────────────────────────────────────────────────────────────────────

/// `@verify=BLR.9` — the HTTP 200 JSON `null` error is success with its text, while a non-null
/// error (even on HTTP 200) and a non-success status are typed refusals naming the refusal.
#[tokio::test]
async fn web_capture_keeps_null_error_success_and_non_null_refusal() {
    let (_stub, base) = start().await;
    let http = research_http(Duration::from_secs(5));

    match capture_static(&http, &base, "https://example.test/null-error-200").await {
        CaptureResult::Captured(capture) => {
            assert_eq!(capture.title, "Null Error Page");
            assert_eq!(capture.markdown, "# Hello\n\nworld");
            assert_eq!(capture.word_count, 3);
        }
        CaptureResult::Unavailable { reason } => {
            panic!("JSON null error is not a refusal: {reason}")
        }
    }

    match capture_static(&http, &base, "https://example.test/non-null-error-200").await {
        CaptureResult::Unavailable { reason } => {
            assert!(reason.contains("refused"), "names the refusal: {reason}");
            assert!(
                reason.contains("scrape refused"),
                "keeps the non-null error detail: {reason}"
            );
        }
        CaptureResult::Captured(_) => panic!("a non-null error must not capture"),
    }

    match capture_static(&http, &base, "https://example.test/status-500").await {
        CaptureResult::Unavailable { reason } => {
            assert!(
                reason.contains("refused"),
                "a non-success status is a refusal: {reason}"
            );
        }
        CaptureResult::Captured(_) => panic!("HTTP 500 must not capture"),
    }
}

/// `@verify=B023CAP.2` — capture extraction strips the stray leading `MU` artifact line while
/// preserving the page title and definition text, and hashes/word-counts the cleaned bytes.
#[tokio::test]
async fn capture_static_strips_stray_leading_mu_line() {
    let (_stub, base) = start().await;
    let http = research_http(Duration::from_secs(5));
    let capture = match capture_static(&http, &base, "https://www.lean.org/mu-artifact").await {
        CaptureResult::Captured(capture) => capture,
        CaptureResult::Unavailable { reason } => panic!("expected a capture: {reason}"),
    };
    assert!(
        capture
            .markdown
            .starts_with("Visual Management - Lean Enterprise Institute"),
        "the stray MU line is stripped: {:?}",
        capture.markdown
    );
    assert!(
        !capture.markdown.lines().any(|line| line.trim() == "MU"),
        "no stray MU line remains: {:?}",
        capture.markdown
    );
    assert!(
        capture
            .markdown
            .contains("The placement in plain view of all tools, parts, production activities"),
        "the definition text is preserved: {:?}",
        capture.markdown
    );
    assert_eq!(
        capture.title,
        "Visual Management - Lean Enterprise Institute"
    );
    assert_eq!(
        capture.word_count,
        capture.markdown.split_whitespace().count() as u32,
        "word count is computed from the cleaned text"
    );
    let document = document_from_capture(&capture, tenant(), Uuid::now_v7());
    assert_eq!(
        document.meta["text_sha256"],
        json!(conveyor_blog::sha256_hex(capture.markdown.as_bytes())),
        "the stored hash matches the cleaned markdown"
    );

    // A clean capture remains byte-identical.
    let clean = match capture_static(&http, &base, "https://example.test/page").await {
        CaptureResult::Captured(capture) => capture,
        CaptureResult::Unavailable { reason } => panic!("expected a capture: {reason}"),
    };
    assert_eq!(clean.markdown, "# Hello\n\nworld");
}

// ── TOOLSCHEMA.4 (#2013) ────────────────────────────────────────────────────────────────────

/// Invoke one action as the seeded admin and return its outcome.
async fn invoke_research(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: conveyor_auth::Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            credential_alias: None,
            request_id: Some(format!("rid-{action}")),
            trace_id: Some(format!("trace-{action}")),
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None::<conveyor_actions::UsageContext>,
        },
    )
    .await
}

/// @verify=TOOLSCHEMA.4 — every action on the researcher's surface, invoked through the registry,
/// takes a valid input past the schema and refuses an unknown field, a missing member and a
/// wrongly typed member as `action-invalid-input`. The tenant has no credential and no service, so
/// a valid input ends in a typed absence and nothing leaves the box.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_researcher_action_accepts_a_valid_input_and_refuses_a_malformed_one() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-toolschema", "alice", "Alice").await;
    // (action, a valid input, one required member)
    let cases = [
        (
            "research.repo_snapshot",
            json!({"repo": "o/r", "ref": "main", "paths": ["docs/blog/*"]}),
            "ref",
        ),
        (
            "research.repo_read",
            json!({"repo": "o/r", "commit": SHA, "path": "docs/blog/sources.toml"}),
            "commit",
        ),
        (
            "research.media_search",
            json!({"query": "andon", "limit": 5}),
            "query",
        ),
        (
            "research.media_transcript",
            json!({"item_id": "m1"}),
            "item_id",
        ),
        ("research.papers_search", json!({"query": "andon"}), "query"),
        (
            "research.web_capture",
            json!({"url": "https://example.test/page"}),
            "url",
        ),
        (
            "research.artifact_lookup",
            json!({"repo": "o/r", "kind": "pr", "reference": "7"}),
            "kind",
        ),
    ];
    assert_eq!(
        cases.each_ref().map(|case| case.0),
        conveyor_workflow::blog_research::RESEARCH_TOOLS,
        "one case per action on the surface"
    );

    for (action, valid, member) in cases {
        if let Err(error) = invoke_research(&pg, &seeded, action, valid.clone()).await {
            assert_ne!(
                error.code, "action-invalid-input",
                "{action} refused a valid input: {:?}",
                error.errors
            );
        }

        let mut unknown = valid.clone();
        unknown["not_a_field"] = json!(true);
        let mut missing = valid.clone();
        missing.as_object_mut().expect("an object").remove(member);
        let mut mistyped = valid;
        mistyped[member] = json!(7);
        for (label, input) in [
            ("an unknown field", unknown),
            ("a missing member", missing),
            ("a wrongly typed member", mistyped),
        ] {
            let error = invoke_research(&pg, &seeded, action, input)
                .await
                .err()
                .unwrap_or_else(|| panic!("{action} accepted {label}"));
            assert_eq!(error.status, 422, "{action}, {label}: {}", error.detail);
            assert_eq!(error.code, "action-invalid-input", "{action}, {label}");
        }
    }
}
