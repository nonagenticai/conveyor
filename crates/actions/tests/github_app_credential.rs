//! GitHub credential transport: token-kind-aware identity and installation-token minting.
//!
//! The stub answers `/app`, `/users/<slug>[bot]`, the installation token endpoint, `/user` and
//! one git ref read. No key material is committed: the App key is generated at test runtime.

mod blog_support;

use base64::Engine as _;
use conveyor_actions::integrations::github::{GitHub, RepoRef};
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
