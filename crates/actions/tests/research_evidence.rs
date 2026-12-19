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
    ArtifactKind, ArtifactLookupIn, BookQueryIn, CaptureResult, artifact_lookup, book_query,
    capture_document_id, capture_static, document_from_capture, media_search, media_transcript,
    papers_search, repo_read, repo_snapshot, research_http,
};
use conveyor_actions::integrations::strata::{RAG_URL_ENV, Strata};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

mod support;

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

/// One recorded request: what the stub saw, so an assertion can prove the header/body the action
/// sent (the tenant the caller cannot forge, the edition id, the bearer).
#[derive(Clone)]
struct Recorded {
    method: String,
    path: String,
    query: String,
    authorization: String,
    tenant: String,
    body: Value,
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
    let tenant = request
        .headers()
        .get("x-tenant-id")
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
        tenant,
        body: body.clone(),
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

    let missing =
        serde_json::to_value(repo_read(&github, &repo(), SHA, "docs/blog/missing.toml").await)
            .expect("json");
    assert_eq!(missing["status"], "not_found");
}

// ── B03.3 ───────────────────────────────────────────────────────────────────────────────────

/// `@verify=B03.3` — every book hit carries title, source and a page span; the query is sent under
/// the caller's tenancy, and the input cannot name a tenant (so a caller cannot forge the header).
#[tokio::test]
async fn b03_3_book_query_page_spans() {
    let (stub, base) = start().await;
    let strata = Strata::from_lookup(|key| match key {
        RAG_URL_ENV => Some(base.clone()),
        _ => None,
    })
    .expect("strata");
    let tenant = tenant();

    let found = serde_json::to_value(
        book_query(
            &strata,
            "tenant-token",
            tenant,
            "the question",
            &["edition-1".to_owned()],
            &[],
            4,
        )
        .await,
    )
    .expect("json");
    assert_eq!(found["status"], "found");
    let hits = found["hits"].as_array().expect("hits");
    assert_eq!(hits.len(), 2);
    for hit in hits {
        assert!(hit.get("title").is_some(), "a hit carries its title: {hit}");
        assert!(
            hit.get("source").is_some(),
            "a hit carries its source: {hit}"
        );
        assert!(
            hit.get("page_start").is_some(),
            "a hit carries its page_start: {hit}"
        );
        assert!(
            hit.get("page_end").is_some(),
            "a hit carries its page_end: {hit}"
        );
    }
    assert_eq!(hits[0]["page_start"], 12);
    assert_eq!(hits[0]["page_end"], 14);
    assert_eq!(hits[1]["page_start"], 3);

    let query = stub.find("POST", "/api/query").expect("a strata query");
    assert_eq!(
        query.tenant,
        tenant.to_string(),
        "the action sets X-Tenant-Id from the caller's tenancy"
    );
    assert_eq!(query.body["source_ids"][0], "edition-1");
    // An external caller cannot supply the tenant: the closed input refuses the field.
    assert!(
        serde_json::from_value::<BookQueryIn>(json!({"query": "q", "tenant": "forged"})).is_err()
    );

    // A wrong-shaped `results` member is a typed absence, never a Found with no hits.
    let malformed = serde_json::to_value(
        book_query(&strata, "tenant-token", tenant, "malformed", &[], &[], 4).await,
    )
    .expect("json");
    assert_eq!(malformed["status"], "unavailable");
    assert!(
        malformed.get("hits").is_none(),
        "not an empty hit list: {malformed}"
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
