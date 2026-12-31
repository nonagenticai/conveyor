//! GitHub credential transport: token-kind-aware identity and installation-token minting.
//!
//! The stub answers `/app`, `/users/<slug>[bot]`, the installation token endpoint, `/user` and
//! one git ref read. No key material is committed: the App key is generated at test runtime.

use crate::blog_support;

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use axum::response::IntoResponse;
use base64::Engine as _;
use conveyor_actions::integrations::github::{GitHub, GitHubError, RepoRef};
use conveyor_actions::integrations::github_app::{
    AppCredential, GitHubApp, GitHubCredential, parse_credential,
};
use conveyor_actions::sources::IntegrationSources;
use serde_json::{Value, json};

fn repo() -> RepoRef {
    RepoRef {
        owner: "o".to_owned(),
        name: "r".to_owned(),
    }
}

fn jwt_claims(token: &str) -> Value {
    let payload = token
        .split('.')
        .nth(1)
        .expect("a JWT has a payload segment");
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload)
        .expect("payload is base64url");
    serde_json::from_slice(&bytes).expect("payload is JSON")
}

/// @verify=GA.1 — an App credential signs an RS256 App JWT over the App claims.
#[test]
fn a_jwt_is_three_url_segments_over_the_app_claims() {
    // The signer is injected: a real key here would be a private key in the repository.
    let app = GitHubApp::with_signer("2333879", "131797507", "http://127.0.0.1:1", |input| {
        assert!(input.starts_with(b"eyJ"), "the signer sees header.payload");
        Ok(vec![7u8; 256])
    });
    let jwt = app.jwt().expect("signs");
    let parts: Vec<&str> = jwt.split('.').collect();
    assert_eq!(parts.len(), 3, "{jwt}");
    let header = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(parts[0])
        .expect("header base64");
    assert_eq!(
        String::from_utf8(header).unwrap(),
        r#"{"alg":"RS256","typ":"JWT"}"#
    );
    let claims_bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(parts[1])
        .expect("claims base64");
    let claims: Value = serde_json::from_slice(&claims_bytes).expect("claims json");
    assert_eq!(claims["iss"], json!("2333879"));
    let iat = claims["iat"].as_u64().expect("iat");
    let exp = claims["exp"].as_u64().expect("exp");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs();
    assert!(iat <= now, "iat={iat} now={now}");
    assert!(exp > now, "exp={exp} now={now}");
    assert!(
        exp - iat <= 600,
        "GitHub rejects a JWT over ten minutes: exp-iat={}",
        exp - iat
    );
    let signature = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(parts[2])
        .expect("signature base64");
    assert_eq!(signature, vec![7u8; 256]);

    // A signer that fails must surface, not be papered over.
    let broken = GitHubApp::with_signer("1", "2", "http://x", |_| Err("no key".to_owned()));
    assert!(broken.jwt().unwrap_err().contains("no key"));
}

/// A token endpoint whose FIRST request hangs until released, and whose later requests answer at
/// once. Proves the mint lock is not held across the network call.
#[derive(Clone, Default)]
struct MintStub {
    requests: Arc<std::sync::Mutex<usize>>,
    started: Arc<tokio::sync::Notify>,
    release: Arc<tokio::sync::Notify>,
}

async fn mint_token(
    axum::extract::State(stub): axum::extract::State<MintStub>,
) -> axum::Json<serde_json::Value> {
    let number = {
        let mut requests = stub.requests.lock().expect("stub lock");
        *requests += 1;
        *requests
    };
    if number == 1 {
        stub.started.notify_one();
        stub.release.notified().await;
    }
    axum::Json(serde_json::json!({"token": format!("token-{number}")}))
}

async fn mint_stub() -> (String, MintStub) {
    let stub = MintStub::default();
    let app = axum::Router::new()
        .route(
            "/app/installations/{id}/access_tokens",
            axum::routing::post(mint_token),
        )
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), stub)
}

/// @verify=GA.2 — installation tokens are minted once and a hung mint does not block other
/// callers.
#[tokio::test]
async fn a_hung_mint_does_not_block_a_second_caller() {
    let (base, stub) = mint_stub().await;
    let github = Arc::new(GitHubApp::with_signer(
        "2333879",
        "131797507",
        &base,
        |_| Ok(vec![1u8; 256]),
    ));

    let first = {
        let github = Arc::clone(&github);
        tokio::spawn(async move { github.installation_token().await })
    };
    stub.started.notified().await;
    let second = tokio::time::timeout(Duration::from_secs(2), github.installation_token())
        .await
        .expect("a hung mint must not block another caller")
        .expect("the second mint answers");
    assert_eq!(second, "token-2");
    stub.release.notify_one();
    let first = first.await.expect("join").expect("the first mint answers");
    assert_eq!(first, "token-1");
    // Both tokens are cached; a later call reuses one without another mint.
    let before = *stub.requests.lock().expect("stub lock");
    let cached = github.installation_token().await.expect("cached token");
    assert!(cached == "token-1" || cached == "token-2", "{cached}");
    assert_eq!(
        *stub.requests.lock().expect("stub lock"),
        before,
        "the cached token must not mint again"
    );
}

/// @verify=GA.3 — a malformed App credential fails closed without leaking the key material.
#[test]
fn a_bad_credential_fails_closed_without_leaking_the_key() {
    for bad in [
        r#"{"app_id":2333879,"installation_id":131797507}"#,
        r#"{"app_id":2333879,"installation_id":"abc","private_key_pem":"SECRET_KEY_MARKER"}"#,
        r#"{"app_id":2333879,"installation_id":131797507,"private_key_pem":""}"#,
        r#"{"app_id":"#,
        r#"{}"#,
    ] {
        let error = parse_credential(bad, None).expect_err("malformed credential");
        assert!(
            matches!(error, GitHubError::Credential(_)),
            "{bad}: {error:?}"
        );
        let rendered = format!("{error} {error:?}");
        assert!(!rendered.contains("SECRET_KEY_MARKER"), "{rendered}");
    }

    let credential = AppCredential {
        app_id: "2333879".to_owned(),
        installation_id: "131797507".to_owned(),
        private_key_pem: "SECRET_KEY_MARKER not a pem".to_owned(),
    };
    let debug = format!("{credential:?}");
    assert!(!debug.contains("SECRET_KEY_MARKER"), "{debug}");
    let error =
        GitHubApp::from_credential(&credential, "http://127.0.0.1:1").expect_err("unusable key");
    assert!(matches!(error, GitHubError::Credential(_)), "{error:?}");
    let rendered = format!("{error} {error:?}");
    assert!(!rendered.contains("SECRET_KEY_MARKER"), "{rendered}");
}

/// @verify=GA.4 — credential shape and installation_ref are validated.
#[test]
fn the_credential_shape_and_installation_ref_are_validated() {
    // A raw token is a PAT, not JSON.
    assert_eq!(
        parse_credential("  ghp_raw_token  ", None).expect("raw token"),
        GitHubCredential::Token("ghp_raw_token".to_owned())
    );
    assert!(matches!(
        parse_credential("   ", None),
        Err(GitHubError::Unavailable)
    ));

    let json = r#"{"app_id":2333879,"installation_id":131797507,"private_key_pem":"not-a-key"}"#;
    let GitHubCredential::App(app) = parse_credential(json, None).expect("app credential") else {
        panic!("expected an App credential");
    };
    assert_eq!(app.app_id, "2333879");
    assert_eq!(app.installation_id, "131797507");
    assert_eq!(app.private_key_pem, "not-a-key");

    // A matching repository installation_ref is accepted; a mismatch is refused.
    assert!(parse_credential(json, Some("131797507")).is_ok());
    let mismatch = parse_credential(json, Some("999"))
        .expect_err("installation_ref must match the credential");
    assert!(
        matches!(mismatch, GitHubError::Credential(_)),
        "{mismatch:?}"
    );
    assert!(!mismatch.to_string().contains("not-a-key"));
}

/// @verify=GA.5 — an App credential resolves the bot identity without calling `/user`.
#[tokio::test]
async fn app_identity_and_token_are_resolved_without_user_endpoint() {
    let stub = blog_support::GitHubStub::start().await;
    let credential = blog_support::app_credential_json();
    let github = GitHub::with_credential(&credential, &stub.base, Some("131797507"))
        .expect("the App credential builds a client");

    let identity = github.user_identity().await.expect("the App identity");
    assert_eq!(
        identity,
        ("code-graph-helper-app[bot]".to_owned(), 245520411)
    );
    // A second call uses the cache: no second /app or /users request.
    assert_eq!(
        github.user_identity().await.expect("cached identity"),
        identity
    );

    let head = github
        .branch_head(&repo(), "main")
        .await
        .expect("the branch read");
    assert_eq!(head, "base-commit");

    let calls = stub.calls();
    assert!(
        !calls
            .iter()
            .any(|call| call.method == "GET" && call.path == "/user"),
        "an App credential must never call GET /user: {:?}",
        calls.iter().map(|call| &call.path).collect::<Vec<_>>()
    );

    let app_calls: Vec<_> = calls
        .iter()
        .filter(|call| call.method == "GET" && call.path == "/app")
        .collect();
    assert_eq!(app_calls.len(), 1, "GET /app is called once and cached");
    let app_auth = app_calls[0].header("authorization").expect("App JWT");
    let app_jwt = app_auth.trim_start_matches("Bearer ");
    assert!(app_jwt.starts_with("eyJ"), "{app_auth}");
    assert_eq!(jwt_claims(app_jwt)["iss"], json!("2333879"));

    let mints: Vec<_> = calls
        .iter()
        .filter(|call| {
            call.method == "POST" && call.path == "/app/installations/131797507/access_tokens"
        })
        .collect();
    assert_eq!(mints.len(), 1, "one installation token mint per client");
    let mint_auth = mints[0]
        .header("authorization")
        .expect("App JWT for the mint");
    let mint_jwt = mint_auth.trim_start_matches("Bearer ");
    assert_eq!(jwt_claims(mint_jwt)["iss"], json!("2333879"));

    let users: Vec<_> = calls
        .iter()
        .filter(|call| call.method == "GET" && call.path.starts_with("/users/"))
        .collect();
    assert_eq!(users.len(), 1, "the public bot user is read once");
    assert!(
        users[0].header("authorization").is_none(),
        "the public /users read carries no credential"
    );

    let branch_calls: Vec<_> = calls
        .iter()
        .filter(|call| call.method == "GET" && call.path.ends_with("/git/ref/heads/main"))
        .collect();
    assert_eq!(branch_calls.len(), 1);
    assert_eq!(
        branch_calls[0].header("authorization"),
        Some("Bearer ghs_installation_token"),
        "repository calls use the minted installation token"
    );
}

/// @verify=GA.6 — a PAT credential keeps the `/user` identity path and mints no token.
#[tokio::test]
async fn pat_identity_uses_user_and_no_mint() {
    let stub = blog_support::GitHubStub::start().await;
    let github = GitHub::with_credential("ghp_pat_token", &stub.base, None)
        .expect("a raw token builds a static client");

    let identity = github.user_identity().await.expect("the PAT identity");
    assert_eq!(identity, ("conveyor-publisher".to_owned(), 42));
    assert_eq!(
        github.user_identity().await.expect("cached identity"),
        identity
    );

    let head = github
        .branch_head(&repo(), "main")
        .await
        .expect("the branch read");
    assert_eq!(head, "base-commit");

    let calls = stub.calls();
    let user_calls: Vec<_> = calls
        .iter()
        .filter(|call| call.method == "GET" && call.path == "/user")
        .collect();
    assert_eq!(user_calls.len(), 1, "GET /user is called once and cached");
    assert_eq!(
        user_calls[0].header("authorization"),
        Some("Bearer ghp_pat_token")
    );
    assert!(
        !calls.iter().any(|call| call.path == "/app"
            || call.path.contains("/access_tokens")
            || call.path.starts_with("/users/")),
        "a PAT never uses the App endpoints: {:?}",
        calls.iter().map(|call| &call.path).collect::<Vec<_>>()
    );
    let branch_calls: Vec<_> = calls
        .iter()
        .filter(|call| call.method == "GET" && call.path.ends_with("/git/ref/heads/main"))
        .collect();
    assert_eq!(
        branch_calls[0].header("authorization"),
        Some("Bearer ghp_pat_token")
    );
}

/// @verify=GA.12 — no new required global environment variable is introduced.
#[test]
fn no_new_required_global_env_for_credentials() {
    let sources = IntegrationSources::from_lookup(|_| None);
    assert_eq!(sources.github_read_token, None);
    assert_eq!(
        sources.github_api_base,
        IntegrationSources::DEFAULT_GITHUB_API
    );
}

#[derive(Clone, Debug)]
struct RecordedCall {
    method: String,
    path: String,
    bearer: Option<String>,
    status: u16,
}

/// A token endpoint plus a repository ref read that accepts only issued tokens not marked
/// revoked, or rejects every repository request when configured. Calls record bearer and status.
#[derive(Clone, Default)]
struct AuthStub {
    mints: Arc<std::sync::Mutex<usize>>,
    revoked: Arc<std::sync::Mutex<HashSet<String>>>,
    reject_all: Arc<AtomicBool>,
    calls: Arc<std::sync::Mutex<Vec<RecordedCall>>>,
    mint_delay: Arc<std::sync::Mutex<Duration>>,
}

impl AuthStub {
    async fn start() -> (String, AuthStub) {
        let stub = AuthStub::default();
        let app = axum::Router::new()
            .route(
                "/app/installations/{id}/access_tokens",
                axum::routing::post(auth_mint),
            )
            .route(
                "/repos/{owner}/{repo}/git/ref/heads/{branch}",
                axum::routing::get(auth_branch_head),
            )
            .with_state(stub.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind auth stub");
        let address = listener.local_addr().expect("auth stub address");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        (format!("http://{address}"), stub)
    }

    fn mints(&self) -> usize {
        *self.mints.lock().expect("stub mints")
    }

    fn revoke(&self, token: &str) {
        self.revoked
            .lock()
            .expect("stub revoked")
            .insert(token.to_owned());
    }

    fn reject_all(&self) {
        self.reject_all.store(true, Ordering::SeqCst);
    }

    fn set_mint_delay(&self, millis: u64) {
        *self.mint_delay.lock().expect("stub delay") = Duration::from_millis(millis);
    }

    fn calls(&self) -> Vec<RecordedCall> {
        self.calls.lock().expect("stub calls").clone()
    }

    fn repo_calls(&self) -> Vec<RecordedCall> {
        self.calls()
            .into_iter()
            .filter(|call| call.method == "GET" && call.path == "/repos/o/r/git/ref/heads/main")
            .collect()
    }

    fn mint_calls(&self) -> Vec<RecordedCall> {
        self.calls()
            .into_iter()
            .filter(|call| call.method == "POST" && call.path.ends_with("/access_tokens"))
            .collect()
    }

    fn record(&self, method: &str, path: &str, bearer: Option<String>, status: u16) {
        self.calls.lock().expect("stub calls").push(RecordedCall {
            method: method.to_owned(),
            path: path.to_owned(),
            bearer,
            status,
        });
    }
}

fn bearer_header(headers: &axum::http::HeaderMap) -> Option<String> {
    headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

async fn auth_mint(
    axum::extract::State(stub): axum::extract::State<AuthStub>,
    axum::extract::OriginalUri(uri): axum::extract::OriginalUri,
    headers: axum::http::HeaderMap,
) -> axum::response::Response {
    let delay = *stub.mint_delay.lock().expect("stub delay");
    if !delay.is_zero() {
        tokio::time::sleep(delay).await;
    }
    let number = {
        let mut mints = stub.mints.lock().expect("stub mints");
        *mints += 1;
        *mints
    };
    stub.record("POST", uri.path(), bearer_header(&headers), 201);
    axum::Json(serde_json::json!({"token": format!("token-{number}")})).into_response()
}

async fn auth_branch_head(
    axum::extract::State(stub): axum::extract::State<AuthStub>,
    axum::extract::OriginalUri(uri): axum::extract::OriginalUri,
    headers: axum::http::HeaderMap,
) -> axum::response::Response {
    let bearer = bearer_header(&headers);
    let token = bearer
        .as_deref()
        .and_then(|value| value.strip_prefix("Bearer "))
        .unwrap_or_default();
    let rejected = stub.reject_all.load(Ordering::SeqCst)
        || stub.revoked.lock().expect("stub revoked").contains(token)
        || !(1..=stub.mints()).any(|number| token == format!("token-{number}"));
    if rejected {
        stub.record("GET", uri.path(), bearer, 401);
        return (
            axum::http::StatusCode::UNAUTHORIZED,
            axum::Json(serde_json::json!({"message": "Bad credentials"})),
        )
            .into_response();
    }
    stub.record("GET", uri.path(), bearer, 200);
    axum::Json(serde_json::json!({"object": {"sha": "base-commit", "type": "commit"}}))
        .into_response()
}

/// @verify=GA.13 — a 401 on a cached installation token invalidates the cache, mints once and
/// retries the original request once.
#[tokio::test]
async fn a_401_with_a_cached_token_invalidates_and_retries_once() {
    let (base, stub) = AuthStub::start().await;
    let github = GitHub::with_credential(
        &blog_support::app_credential_json(),
        &base,
        Some("131797507"),
    )
    .expect("the App credential builds a client");
    assert_eq!(
        github
            .branch_head(&repo(), "main")
            .await
            .expect("initial read"),
        "base-commit"
    );
    assert_eq!(stub.mints(), 1, "the first call mints token-1");
    assert_eq!(
        stub.repo_calls()
            .last()
            .expect("branch call")
            .bearer
            .as_deref(),
        Some("Bearer token-1")
    );

    stub.revoke("token-1");
    assert_eq!(
        github
            .branch_head(&repo(), "main")
            .await
            .expect("the retried read succeeds"),
        "base-commit"
    );
    assert_eq!(
        stub.mints(),
        2,
        "the rejected cached token is replaced by one fresh mint"
    );
    let repo_calls = stub.repo_calls();
    let sequence: Vec<(Option<&str>, u16)> = repo_calls
        .iter()
        .map(|call| (call.bearer.as_deref(), call.status))
        .collect();
    assert_eq!(
        sequence,
        vec![
            (Some("Bearer token-1"), 200),
            (Some("Bearer token-1"), 401),
            (Some("Bearer token-2"), 200),
        ],
        "401 with cached token-1 is retried once with the freshly minted token-2"
    );

    // The cache now holds token-2, not the rejected token-1.
    assert_eq!(
        github
            .branch_head(&repo(), "main")
            .await
            .expect("cached fresh read"),
        "base-commit"
    );
    assert_eq!(stub.mints(), 2, "the fresh token is cached");
    assert_eq!(
        stub.repo_calls()
            .last()
            .expect("cached call")
            .bearer
            .as_deref(),
        Some("Bearer token-2")
    );
}

/// @verify=GA.14 — a second 401 on the freshly minted token surfaces without a retry loop.
#[tokio::test]
async fn a_401_on_the_fresh_token_surfaces_without_a_retry_loop() {
    let (base, stub) = AuthStub::start().await;
    stub.reject_all();
    let github = GitHub::with_credential(&blog_support::app_credential_json(), &base, None)
        .expect("the App credential builds a client");
    let error = github
        .branch_head(&repo(), "main")
        .await
        .expect_err("the second 401 surfaces");
    assert!(
        matches!(error, GitHubError::Unauthorized),
        "expected Unauthorized, got {error:?}"
    );
    let repo_calls = stub.repo_calls();
    assert_eq!(repo_calls.len(), 2, "one original request plus one retry");
    assert_eq!(stub.mints(), 2, "one initial mint plus one fresh mint");
    let sequence: Vec<(Option<&str>, u16)> = repo_calls
        .iter()
        .map(|call| (call.bearer.as_deref(), call.status))
        .collect();
    assert_eq!(
        sequence,
        vec![(Some("Bearer token-1"), 401), (Some("Bearer token-2"), 401),],
        "a freshly minted token's 401 is surfaced, never retried again"
    );
}

/// @verify=GA.15 — a PAT 401 is not retried and mints no installation token.
#[tokio::test]
async fn a_pat_401_is_not_retried() {
    let (base, stub) = AuthStub::start().await;
    stub.reject_all();
    let github = GitHub::with_credential("ghp_pat_token", &base, None)
        .expect("a raw token builds a static client");
    let error = github
        .branch_head(&repo(), "main")
        .await
        .expect_err("the PAT 401 surfaces");
    assert!(
        matches!(error, GitHubError::Unauthorized),
        "expected Unauthorized, got {error:?}"
    );
    let repo_calls = stub.repo_calls();
    assert_eq!(repo_calls.len(), 1, "a PAT 401 is not retried");
    assert_eq!(
        repo_calls[0].bearer.as_deref(),
        Some("Bearer ghp_pat_token")
    );
    assert!(
        stub.mint_calls().is_empty(),
        "a PAT never calls the installation-token endpoint"
    );
}

/// @verify=GA.16 — concurrent 401s share refresh safely without deadlock.
#[tokio::test]
async fn concurrent_401s_share_refresh_without_deadlock() {
    let (base, stub) = AuthStub::start().await;
    stub.set_mint_delay(25);
    let github = GitHub::with_credential(&blog_support::app_credential_json(), &base, None)
        .expect("the App credential builds a client");
    assert_eq!(
        github
            .branch_head(&repo(), "main")
            .await
            .expect("prime cache"),
        "base-commit"
    );
    assert_eq!(stub.mints(), 1);
    stub.revoke("token-1");

    let mut tasks = Vec::new();
    for _ in 0..4 {
        let github = github.clone();
        tasks.push(tokio::spawn(async move {
            github.branch_head(&repo(), "main").await
        }));
    }
    for task in tasks {
        let head = tokio::time::timeout(Duration::from_secs(5), task)
            .await
            .expect("concurrent refresh must not deadlock")
            .expect("join the request task")
            .expect("every retried request succeeds");
        assert_eq!(head, "base-commit");
    }

    let repo_calls = stub.repo_calls();
    let rejected = repo_calls.iter().filter(|call| call.status == 401).count();
    let succeeded = repo_calls.iter().filter(|call| call.status == 200).count();
    assert!(
        (1..=4).contains(&rejected),
        "each concurrent request either hits stale token-1 (401) or the fresh cache: {rejected}"
    );
    assert_eq!(
        succeeded, 5,
        "the prime read plus each of the four requests succeed once"
    );
    assert!(
        repo_calls
            .iter()
            .filter(|call| call.status == 401)
            .all(|call| call.bearer.as_deref() == Some("Bearer token-1")),
        "only the revoked token-1 may be rejected"
    );
    let mints_after_race = stub.mints();
    assert!(
        mints_after_race >= 2,
        "a fresh token is minted after token-1 is revoked"
    );
    assert!(
        mints_after_race <= 5,
        "the initial mint plus at most one mint per concurrent request: {mints_after_race} mints"
    );

    let before = stub.mints();
    assert_eq!(
        github
            .branch_head(&repo(), "main")
            .await
            .expect("post-race cached read"),
        "base-commit"
    );
    assert_eq!(
        stub.mints(),
        before,
        "the cache holds a fresh token that the next call reuses without minting"
    );
}

/// @verify=GA.17 — refreshing a stale token preserves a newer cached token.
#[tokio::test]
async fn refreshing_a_stale_token_preserves_a_newer_cached_token() {
    let (base, stub) = AuthStub::start().await;
    let app = GitHubApp::with_signer("2333879", "131797507", &base, |_| Ok(vec![1u8; 256]));
    assert_eq!(
        app.installation_token().await.expect("initial mint"),
        "token-1"
    );
    assert_eq!(
        app.refresh_token("token-1")
            .await
            .expect("refresh stale token-1"),
        "token-2"
    );
    assert_eq!(stub.mints(), 2);
    assert_eq!(
        app.refresh_token("token-1")
            .await
            .expect("stale refresh reuses the newer cached token"),
        "token-2"
    );
    assert_eq!(
        stub.mints(),
        2,
        "a stale refresh must neither mint nor clobber the newer cached token"
    );
    assert_eq!(
        app.installation_token().await.expect("cached token"),
        "token-2"
    );

    assert_eq!(
        app.refresh_token("token-2")
            .await
            .expect("refresh current token-2"),
        "token-3"
    );
    assert_eq!(stub.mints(), 3);
    app.invalidate_token("token-2").await;
    assert_eq!(
        app.installation_token()
            .await
            .expect("unrelated invalidation leaves the cache"),
        "token-3"
    );
    assert_eq!(
        stub.mints(),
        3,
        "invalidating a non-current token leaves the cache intact"
    );
    app.invalidate_token("token-3").await;
    assert_eq!(
        app.installation_token()
            .await
            .expect("current token invalidated and re-minted"),
        "token-4"
    );
    assert_eq!(stub.mints(), 4);
}

/// A GitHub that echoes the request's `Authorization` value in every refusal: 403 for a REST read,
/// and `errors` on a 200 for GraphQL. `refuse_mint` moves the refusal to the token mint, and
/// `find_pull` lets the merge-queue lookup succeed so the mutation is the one refused.
#[derive(Clone, Default)]
struct EchoStub {
    refuse_mint: bool,
    find_pull: bool,
    seen: Arc<std::sync::Mutex<Vec<String>>>,
}

async fn echo_authorization(
    axum::extract::State(stub): axum::extract::State<EchoStub>,
    request: axum::extract::Request,
) -> axum::response::Response {
    let auth = request
        .headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    stub.seen.lock().expect("stub lock").push(auth.clone());
    let path = request.uri().path().to_owned();
    if path.ends_with("/access_tokens") && !stub.refuse_mint {
        return axum::Json(json!({"token": "ghs_minted_secret"})).into_response();
    }
    if path == "/graphql" {
        let body = axum::body::to_bytes(request.into_body(), usize::MAX)
            .await
            .expect("the GraphQL body");
        let body: Value = serde_json::from_slice(&body).expect("GraphQL JSON");
        let lookup = body["query"]
            .as_str()
            .is_some_and(|query| query.starts_with("query("));
        if lookup && stub.find_pull {
            return axum::Json(json!({"data": {"repository": {"pullRequest": {
                "id": "PR_1", "state": "OPEN", "headRefOid": "abc"
            }}}}))
            .into_response();
        }
        return axum::Json(json!({"errors": [
            {"message": format!("refused {auth}"), "extensions": {"sent": [auth]}}
        ]}))
        .into_response();
    }
    (axum::http::StatusCode::FORBIDDEN, format!("refused {auth}")).into_response()
}

impl EchoStub {
    async fn start(self) -> (String, EchoStub) {
        let app = axum::Router::new()
            .fallback(echo_authorization)
            .with_state(self.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the echo stub");
        let address = listener.local_addr().expect("echo stub address");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        (format!("http://{address}"), self)
    }

    /// The error names the redaction and carries no bearer the stub received.
    fn assert_redacted(&self, error: &GitHubError) {
        let rendered = format!("{error} {error:?}");
        assert!(rendered.contains("<redacted>"), "{rendered}");
        let seen = self.seen.lock().expect("stub lock").clone();
        assert!(!seen.is_empty(), "the stub was called");
        for auth in seen {
            let bearer = auth.strip_prefix("Bearer ").expect("a bearer");
            // A truncated body could carry a part of a long JWT.
            let head: String = bearer.chars().take(40).collect();
            assert!(!rendered.contains(&head), "{rendered}");
        }
    }
}

/// #4335 — a refusal that echoes the bearer reaches the caller without it (`check`).
#[tokio::test]
async fn an_echoed_bearer_is_redacted_from_a_refused_request() {
    let (base, stub) = EchoStub::default().start().await;
    let pat = GitHub::with_api("ghp_echoed_secret", &base).expect("client");
    let error = pat.branch_head(&repo(), "main").await.expect_err("refused");
    assert!(matches!(error, GitHubError::Forbidden { .. }), "{error:?}");
    stub.assert_redacted(&error);

    let app = GitHub::with_credential(&blog_support::app_credential_json(), &base, None)
        .expect("App client");
    let error = app.branch_head(&repo(), "main").await.expect_err("refused");
    assert!(matches!(error, GitHubError::Forbidden { .. }), "{error:?}");
    stub.assert_redacted(&error);
}

/// #4335 — a refused mint that echoes the App JWT reaches the caller without it (`mint`).
#[tokio::test]
async fn an_echoed_jwt_is_redacted_from_a_refused_mint() {
    let (base, stub) = EchoStub {
        refuse_mint: true,
        ..EchoStub::default()
    }
    .start()
    .await;
    let app = GitHub::with_credential(&blog_support::app_credential_json(), &base, None)
        .expect("App client");
    let error = app.branch_head(&repo(), "main").await.expect_err("refused");
    assert!(matches!(error, GitHubError::Forbidden { .. }), "{error:?}");
    stub.assert_redacted(&error);
}

/// #4335 — GraphQL answers its errors with status 200; both merge-queue calls redact them.
#[tokio::test]
async fn an_echoed_bearer_is_redacted_from_graphql_errors() {
    for find_pull in [false, true] {
        let (base, stub) = EchoStub {
            find_pull,
            ..EchoStub::default()
        }
        .start()
        .await;
        let github = GitHub::with_api("ghp_echoed_secret", &base).expect("client");
        let error = github
            .enqueue_pull(&repo(), 7, "abc")
            .await
            .expect_err("refused");
        assert_eq!(
            matches!(error, GitHubError::Validation { status: 409, .. }),
            find_pull,
            "{error:?}"
        );
        stub.assert_redacted(&error);
    }
}
