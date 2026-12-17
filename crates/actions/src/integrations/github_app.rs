#![forbid(unsafe_code)]
//! GitHub App credentials: App JWT signing and installation-token mint/cache.
//!
//! The estate already runs one App for repository work — `code-graph-helper-app` (id 2333879,
//! installation 131797507). This module reuses it rather than minting a second identity: a
//! tenant's sealed credential may be either a raw bearer token (a PAT; the existing behaviour) or
//! the JSON App credential:
//!
//! ```json
//! {"app_id": 2333879, "installation_id": 131797507, "private_key_pem": "-----BEGIN ..."}
//! ```
//!
//! Detection is by JSON parse, never by a global environment variable: tenancy stays in the
//! database secret. A raw token is not JSON. A value that starts with `{` is an App credential
//! and is refused, fail-closed, when it is malformed — it is never downgraded to a bearer token.
//!
//! Fail-safe rules:
//!
//! * A non-empty `repository.installation_ref` must equal the credential's `installation_id`; a
//!   mismatch is refused so a repository cannot be pointed at another installation by accident.
//! * The private key is parsed into a signer and never logged, never returned and never put in
//!   an error. [`AppCredential`]'s `Debug` redacts it.
//! * A minted installation token is cached for 50 minutes (GitHub issues them for one hour); the
//!   cache lock is never held across the network request, so a hung mint cannot block other
//!   callers.

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use base64::Engine as _;
use jsonwebtoken::{Algorithm, EncodingKey};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::Mutex;

use super::github::GitHubError;

/// How long a minted installation token is reused. GitHub issues them for an hour; the margin
/// covers clock skew and the longest API sequence.
pub const TOKEN_TTL: Duration = Duration::from_secs(50 * 60);
/// The App JWT's lifetime: GitHub rejects anything over 10 minutes.
pub const JWT_TTL_SECONDS: u64 = 540;
/// How far in the past `iat` sits, for a host whose clock runs slightly fast.
pub const JWT_BACKDATE_SECONDS: u64 = 60;

/// Signs the JWT's signing input and returns the raw RS256 signature bytes.
type Signer = Arc<dyn Fn(&[u8]) -> Result<Vec<u8>, String> + Send + Sync>;

/// An App credential as carried in a sealed secret. The private key is redacted in `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct AppCredential {
    /// The GitHub App's numeric id as text.
    pub app_id: String,
    /// The App installation's numeric id as text.
    pub installation_id: String,
    /// The PEM-encoded RSA private key.
    pub private_key_pem: String,
}

impl fmt::Debug for AppCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppCredential")
            .field("app_id", &self.app_id)
            .field("installation_id", &self.installation_id)
            .field("private_key_pem", &"<redacted>")
            .finish()
    }
}

/// A sealed repository or tenant credential: a raw bearer token or an App credential.
#[derive(Clone, PartialEq, Eq)]
pub enum GitHubCredential {
    /// A raw bearer token (PAT or installation token), the existing behaviour.
    Token(String),
    /// A GitHub App credential.
    App(AppCredential),
}

impl fmt::Debug for GitHubCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token(_) => f.write_str("GitHubCredential::Token(<redacted>)"),
            Self::App(app) => f.debug_tuple("GitHubCredential::App").field(app).finish(),
        }
    }
}

/// Detect and validate a sealed credential.
///
/// # Errors
///
/// [`GitHubError::Unavailable`] for blank text, and [`GitHubError::Credential`] for malformed
/// JSON, missing App fields, a non-numeric id or an `installation_ref` that does not match the
/// credential's `installation_id`. No error carries any part of the secret.
pub fn parse_credential(
    text: &str,
    installation_ref: Option<&str>,
) -> Result<GitHubCredential, GitHubError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(GitHubError::Unavailable);
    }
    if !trimmed.starts_with('{') {
        return Ok(GitHubCredential::Token(trimmed.to_owned()));
    }
    let value: Value = serde_json::from_str(trimmed)
        .map_err(|_| GitHubError::Credential("the App credential is not valid JSON".to_owned()))?;
    let Some(object) = value.as_object() else {
        return Err(GitHubError::Credential(
            "the App credential must be a JSON object".to_owned(),
        ));
    };
    let app_id = numeric_field(object.get("app_id")).ok_or_else(|| {
        GitHubError::Credential("the App credential has no numeric app_id".to_owned())
    })?;
    let installation_id = numeric_field(object.get("installation_id")).ok_or_else(|| {
        GitHubError::Credential("the App credential has no numeric installation_id".to_owned())
    })?;
    let private_key_pem = object
        .get("private_key_pem")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|pem| !pem.is_empty())
        .ok_or_else(|| {
            GitHubError::Credential("the App credential has no private_key_pem".to_owned())
        })?
        .to_owned();
    if let Some(reference) = installation_ref
        .map(str::trim)
        .filter(|reference| !reference.is_empty())
        && reference != installation_id
    {
        return Err(GitHubError::Credential(format!(
            "the repository installation_ref does not match the App credential's installation_id {installation_id}"
        )));
    }
    Ok(GitHubCredential::App(AppCredential {
        app_id,
        installation_id,
        private_key_pem,
    }))
}

/// A numeric GitHub id, as a JSON number or a string of digits.
fn numeric_field(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::Number(number) => number.as_u64().map(|value| value.to_string()),
        Value::String(text) => {
            let trimmed = text.trim();
            if !trimmed.is_empty() && trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
                Some(trimmed.to_owned())
            } else {
                None
            }
        }
        _ => None,
    }
}

/// The App identity, with one cached installation token.
#[derive(Clone)]
pub struct GitHubApp {
    app_id: String,
    installation_id: String,
    sign: Signer,
    /// Where the API answers. Overridable so a test can point it at a local server.
    api_base: String,
    cached: Arc<Mutex<Option<(String, Instant)>>>,
}

impl fmt::Debug for GitHubApp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GitHubApp")
            .field("app_id", &self.app_id)
            .field("installation_id", &self.installation_id)
            .field("api_base", &self.api_base)
            .field("sign", &"<redacted>")
            .finish()
    }
}

impl GitHubApp {
    /// Build from a parsed App credential and an API base.
    ///
    /// # Errors
    ///
    /// [`GitHubError::Credential`] when the PEM is not a usable RSA private key.
    pub fn from_credential(
        credential: &AppCredential,
        api_base: &str,
    ) -> Result<Self, GitHubError> {
        let key =
            EncodingKey::from_rsa_pem(credential.private_key_pem.as_bytes()).map_err(|_| {
                GitHubError::Credential(
                    "the App credential's private_key_pem is not a valid RSA private key"
                        .to_owned(),
                )
            })?;
        Ok(Self {
            app_id: credential.app_id.clone(),
            installation_id: credential.installation_id.clone(),
            sign: key_signer(key),
            api_base: api_base.trim().trim_end_matches('/').to_owned(),
            cached: Arc::new(Mutex::new(None)),
        })
    }

    /// A test App pointed at a local API, with a caller-supplied signer.
    pub fn with_signer(
        app_id: &str,
        installation_id: &str,
        api_base: &str,
        sign: impl Fn(&[u8]) -> Result<Vec<u8>, String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            app_id: app_id.to_owned(),
            installation_id: installation_id.to_owned(),
            sign: Arc::new(sign),
            api_base: api_base.trim().trim_end_matches('/').to_owned(),
            cached: Arc::new(Mutex::new(None)),
        }
    }

    /// The App id as configured.
    #[must_use]
    pub fn app_id(&self) -> &str {
        &self.app_id
    }

    /// The installation id as configured.
    #[must_use]
    pub fn installation_id(&self) -> &str {
        &self.installation_id
    }

    /// The API base this App talks to (github.com, or a test stub).
    #[must_use]
    pub fn api_base(&self) -> &str {
        &self.api_base
    }

    /// The App JWT: RS256 over `header.payload`, valid for [`JWT_TTL_SECONDS`].
    ///
    /// # Errors
    ///
    /// A `String` naming the failure when the system clock is before the Unix epoch or the
    /// signer rejects the signing input.
    pub fn jwt(&self) -> Result<String, String> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|err| format!("system clock is before the epoch: {err}"))?
            .as_secs();
        #[derive(Serialize)]
        struct Claims<'a> {
            iat: u64,
            exp: u64,
            iss: &'a str,
        }
        let header = base64_url(br#"{"alg":"RS256","typ":"JWT"}"#);
        let claims_json = serde_json::to_vec(&Claims {
            iat: now.saturating_sub(JWT_BACKDATE_SECONDS),
            exp: now + JWT_TTL_SECONDS,
            iss: &self.app_id,
        })
        .map_err(|err| format!("cannot encode the App JWT claims: {err}"))?;
        let claims = base64_url(&claims_json);
        let signing_input = format!("{header}.{claims}");
        let signature = (self.sign)(signing_input.as_bytes())?;
        Ok(format!("{signing_input}.{}", base64_url(&signature)))
    }

    /// An installation token, reusing the cached one until shortly before it expires.
    ///
    /// # Errors
    ///
    /// The mint failed, was refused, or answered an unreadable or empty token.
    pub async fn installation_token(&self) -> Result<String, GitHubError> {
        // The lock covers the cache, never the mint: holding it across `mint().await` lets one
        // hung token request block every call in the process. A concurrent pair of callers may
        // mint twice; an installation token is not single-use, so that is harmless.
        if let Some((token, minted)) = self.cached.lock().await.as_ref()
            && minted.elapsed() < TOKEN_TTL
        {
            return Ok(token.clone());
        }
        let token = self.mint().await?;
        *self.cached.lock().await = Some((token.clone(), Instant::now()));
        Ok(token)
    }

    /// Exchange a fresh App JWT for an installation token.
    async fn mint(&self) -> Result<String, GitHubError> {
        let jwt = self.jwt().map_err(GitHubError::Credential)?;
        let url = format!(
            "{}/app/installations/{}/access_tokens",
            self.api_base, self.installation_id
        );
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|err| {
                GitHubError::Transport(format!("could not build the GitHub App client: {err}"))
            })?;
        let response = client
            .post(&url)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .header("User-Agent", "conveyor-publish")
            .bearer_auth(&jwt)
            .send()
            .await
            .map_err(|err| {
                GitHubError::Transport(format!("the GitHub App token request failed: {err}"))
            })?;
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        if !status.is_success() {
            if status == reqwest::StatusCode::UNAUTHORIZED {
                return Err(GitHubError::Unauthorized);
            }
            let body = body.chars().take(300).collect::<String>();
            return Err(GitHubError::Forbidden {
                status: status.as_u16(),
                body,
            });
        }
        let minted: Minted = serde_json::from_str(&body).map_err(|err| {
            GitHubError::Protocol(format!("unreadable installation token response: {err}"))
        })?;
        if minted.token.is_empty() {
            return Err(GitHubError::Protocol(
                "GitHub returned an empty installation token".to_owned(),
            ));
        }
        Ok(minted.token)
    }
}

/// The slice of GitHub's token response this module needs.
#[derive(Debug, Deserialize)]
struct Minted {
    token: String,
}

/// Wrap an RSA key as the production signer.
fn key_signer(key: EncodingKey) -> Signer {
    Arc::new(move |input: &[u8]| {
        let encoded = jsonwebtoken::crypto::sign(input, &key, Algorithm::RS256)
            .map_err(|err| format!("cannot sign the App JWT: {err}"))?;
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(encoded.as_bytes())
            .map_err(|err| format!("cannot decode the App signature: {err}"))
    })
}

/// base64url without padding, as JWT requires.
fn base64_url(input: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A token endpoint whose FIRST request hangs until released, and whose later requests
    /// answer at once. Proves the mint lock is not held across the network call.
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
        assert_eq!(claims["iss"], serde_json::json!("2333879"));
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
        let error = GitHubApp::from_credential(&credential, "http://127.0.0.1:1")
            .expect_err("unusable key");
        assert!(matches!(error, GitHubError::Credential(_)), "{error:?}");
        let rendered = format!("{error} {error:?}");
        assert!(!rendered.contains("SECRET_KEY_MARKER"), "{rendered}");
    }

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

        let json =
            r#"{"app_id":2333879,"installation_id":131797507,"private_key_pem":"not-a-key"}"#;
        let GitHubCredential::App(app) = parse_credential(json, None).expect("app credential")
        else {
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
}
