//! GitHub credential transport: token-kind-aware identity and installation-token minting.
//!
//! The stub answers `/app`, `/users/<slug>[bot]`, the installation token endpoint, `/user` and
//! one git ref read. No key material is committed: the App key is generated at test runtime.

mod blog_support;

use std::sync::Arc;
use std::time::Duration;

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
