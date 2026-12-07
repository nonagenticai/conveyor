#![forbid(unsafe_code)]
//! The container-registry v2 read and the live-check probe behind `development_projects.close`
//! (#1764).
//!
//! A closure receipt may not certify a digest that no source confirms. Before a closure is
//! written, its recorded `deploy.digest` is resolved to the registry's manifest digest
//! (`HEAD /v2/<repo>/manifests/<reference>`, reading `Docker-Content-Digest`), and its recorded
//! live check is re-observed as an HTTP `GET` of `live_verify.check_url`.
//!
//! ⚠️ **Transports, not external actions.** The close handler owns the call, its timeout and its
//! error mapping, exactly as [`super::github`] does for the CI-run and merge-ancestry resolution.
//! The registry credential never leaves the process: it is opened from a tenant secret by the
//! handler and held only in [`Registry`], whose `Debug` redacts it.
//!
//! **Unset is a refusal.** A missing `check_url`, an unopenable secret or a malformed credential
//! is answered by the caller as `503` or `409`; no source is guessed.

use std::time::Duration;

use chrono::{DateTime, Utc};
use reqwest::{Client, Method, StatusCode};
use serde_json::Value;

/// The per-call timeout for a registry manifest read.
pub const REGISTRY_TIMEOUT_MS: u64 = 10_000;

/// The per-call timeout for the live-check probe (the issue's default, 5 s).
pub const LIVE_CHECK_TIMEOUT_MS: u64 = 5_000;

/// The OCI and Docker manifest media types the registry `HEAD` accepts.
///
/// A registry may answer a manifest list (an index) or a single-platform manifest; the digest in
/// `Docker-Content-Digest` is the value the closure compares, whichever the registry serves.
pub const MANIFEST_ACCEPT: &str = "application/vnd.oci.image.index.v1+json, \
     application/vnd.oci.image.manifest.v1+json, \
     application/vnd.docker.distribution.manifest.list.v2+json, \
     application/vnd.docker.distribution.manifest.v2+json";

/// The credential a registry call carries, read from the tenant secret payload.
#[derive(Clone)]
pub enum RegistryCredential {
    /// `Authorization: Bearer <token>`.
    Bearer(String),
    /// `Authorization: Basic base64(<username>:<password>)`.
    Basic {
        /// The registry user.
        username: String,
        /// The registry password or token.
        password: String,
    },
}

impl std::fmt::Debug for RegistryCredential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bearer(_) => f.write_str("RegistryCredential::Bearer(<redacted>)"),
            Self::Basic { username, .. } => f
                .debug_struct("RegistryCredential::Basic")
                .field("username", username)
                .field("password", &"<redacted>")
                .finish(),
        }
    }
}

impl RegistryCredential {
    /// Read the tenant secret's payload.
    ///
    /// A plain, non-JSON value is a bearer token. A JSON object names either a bearer token
    /// (`token`, `bearer` or `access_token`) or a basic credential (`username` + `password`).
    /// Anything else is a refusal: the payload is configuration, never a guess.
    pub fn from_secret(payload: &[u8]) -> Result<Self, RegistryError> {
        let text = std::str::from_utf8(payload)
            .map_err(|_| RegistryError::Unavailable("the registry credential is not UTF-8".into()))?
            .trim();
        if text.is_empty() {
            return Err(RegistryError::Unavailable(
                "the registry credential is empty".into(),
            ));
        }
        if !text.starts_with('{') {
            return Ok(Self::Bearer(text.to_owned()));
        }
        let value: Value = serde_json::from_str(text).map_err(|error| {
            RegistryError::Unavailable(format!(
                "the registry credential is not readable JSON: {error}"
            ))
        })?;
        let token = ["token", "bearer", "access_token"]
            .iter()
            .find_map(|key| value.get(*key).and_then(Value::as_str))
            .map(str::trim)
            .filter(|token| !token.is_empty());
        if let Some(token) = token {
            return Ok(Self::Bearer(token.to_owned()));
        }
        let username = value
            .get("username")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let password = value
            .get("password")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty());
        if let (Some(username), Some(password)) = (username, password) {
            return Ok(Self::Basic {
                username: username.to_owned(),
                password: password.to_owned(),
            });
        }
        Err(RegistryError::Unavailable(
            "the registry credential names neither a bearer token nor a username and password"
                .into(),
        ))
    }
}

/// Why a registry read did not produce a manifest digest.
#[derive(Debug, thiserror::Error)]
pub enum RegistryError {
    /// The registry has no manifest at the repository and reference.
    #[error("the registry has no manifest for {repo}:{reference}")]
    NotFound {
        /// The repository path.
        repo: String,
        /// The tag or digest asked for.
        reference: String,
    },
    /// The registry refused the credential (401/403).
    #[error("the registry refused the credential")]
    Auth,
    /// The registry could not be reached, answered 5xx, or answered an unreadable 2xx.
    #[error("the registry is unavailable: {0}")]
    Unavailable(String),
}

/// A registry v2 client for one tenant source.
#[derive(Clone)]
pub struct Registry {
    client: Client,
    base: String,
    credential: RegistryCredential,
}

impl std::fmt::Debug for Registry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Registry")
            .field("base", &self.base)
            .field("credential", &"<redacted>")
            .finish()
    }
}

impl Registry {
    /// Build against a caller-named registry base and its tenant credential.
    pub fn new(base: &str, credential: RegistryCredential) -> Result<Self, RegistryError> {
        let base = base.trim().trim_end_matches('/');
        if !(base.starts_with("http://") || base.starts_with("https://")) {
            return Err(RegistryError::Unavailable(
                "the registry base is not an http(s) URL".into(),
            ));
        }
        let client = Client::builder()
            .timeout(Duration::from_millis(REGISTRY_TIMEOUT_MS))
            .build()
            .map_err(|error| RegistryError::Unavailable(error.to_string()))?;
        Ok(Self {
            client,
            base: base.to_owned(),
            credential,
        })
    }

    fn request(&self, url: &str) -> reqwest::RequestBuilder {
        let request = self
            .client
            .request(Method::HEAD, url)
            .header("Accept", MANIFEST_ACCEPT)
            .header("User-Agent", "conveyor-closure-receipt");
        match &self.credential {
            RegistryCredential::Bearer(token) => request.bearer_auth(token),
            RegistryCredential::Basic { username, password } => {
                request.basic_auth(username, Some(password))
            }
        }
    }

    /// The manifest digest the registry serves for `repo` at `reference`.
    ///
    /// `reference` is a tag or a digest. A digest reference confirms the manifest exists; a tag
    /// reference resolves the tag to the digest the closure must equal.
    pub async fn manifest_digest(
        &self,
        repo: &str,
        reference: &str,
    ) -> Result<String, RegistryError> {
        let repo = repo.trim().trim_start_matches('/');
        let reference = reference.trim();
        if repo.is_empty() || reference.is_empty() {
            return Err(RegistryError::Unavailable(
                "the registry source names no repository or reference".into(),
            ));
        }
        let url = format!("{}/v2/{repo}/manifests/{reference}", self.base);
        let response = self
            .request(&url)
            .send()
            .await
            .map_err(|error| RegistryError::Unavailable(error.to_string()))?;
        let status = response.status();
        if status.is_success() {
            return response
                .headers()
                .get("docker-content-digest")
                .and_then(|value| value.to_str().ok())
                .map(str::trim)
                .filter(|digest| !digest.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| {
                    RegistryError::Unavailable(
                        "the registry answered without a Docker-Content-Digest header".into(),
                    )
                });
        }
        Err(match status {
            StatusCode::NOT_FOUND => RegistryError::NotFound {
                repo: repo.to_owned(),
                reference: reference.to_owned(),
            },
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => RegistryError::Auth,
            other => RegistryError::Unavailable(format!("the registry answered {other}")),
        })
    }
}

/// What one live-check probe observed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveCheckObservation {
    /// The HTTP status the URL answered.
    pub status: u16,
    /// The digest the body named (JSON `digest`, or the expected digest found in the body).
    pub digest: Option<String>,
    /// When the probe ran.
    pub checked_at: DateTime<Utc>,
}

/// Why a live-check probe produced no observation at all.
#[derive(Debug, thiserror::Error)]
pub enum ProbeError {
    /// The URL is malformed or is not http(s).
    #[error("the live-check URL is not usable: {0}")]
    InvalidUrl(String),
    /// The URL could not be reached or timed out.
    #[error("the live-check URL is unavailable: {0}")]
    Unavailable(String),
}

/// Re-observe the live check at `url`.
///
/// The body is read as JSON first (`{"digest": "..."}`); when it is not JSON carrying a digest,
/// the expected digest must occur literally in the body. A response of any status is returned as
/// an observation so the caller can name what it saw; only a transport failure is an error.
pub async fn probe_live_check(
    url: &str,
    expected_digest: &str,
) -> Result<LiveCheckObservation, ProbeError> {
    let parsed = reqwest::Url::parse(url.trim())
        .map_err(|error| ProbeError::InvalidUrl(error.to_string()))?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(ProbeError::InvalidUrl(
            "the live-check URL must be http(s)".into(),
        ));
    }
    let client = Client::builder()
        .timeout(Duration::from_millis(LIVE_CHECK_TIMEOUT_MS))
        .build()
        .map_err(|error| ProbeError::Unavailable(error.to_string()))?;
    let response = client
        .get(parsed)
        .header("Accept", "application/json, text/plain;q=0.9, */*;q=0.1")
        .header("User-Agent", "conveyor-closure-receipt")
        .send()
        .await
        .map_err(|error| ProbeError::Unavailable(error.to_string()))?;
    let status = response.status().as_u16();
    let body = response.text().await.unwrap_or_default();
    let json_digest = serde_json::from_str::<Value>(&body).ok().and_then(|value| {
        value
            .get("digest")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|digest| !digest.is_empty())
            .map(str::to_owned)
    });
    let digest = json_digest.or_else(|| {
        (!expected_digest.is_empty() && body.contains(expected_digest))
            .then(|| expected_digest.to_owned())
    });
    Ok(LiveCheckObservation {
        status,
        digest,
        checked_at: Utc::now(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_secret_is_a_bearer_token() {
        let credential = RegistryCredential::from_secret(b"  pull-token  ").expect("a credential");
        assert!(matches!(credential, RegistryCredential::Bearer(token) if token == "pull-token"));
    }

    #[test]
    fn a_json_secret_names_either_a_bearer_or_a_basic_credential() {
        let bearer = RegistryCredential::from_secret(br#"{"token": "abc"}"#).expect("bearer");
        assert!(matches!(bearer, RegistryCredential::Bearer(token) if token == "abc"));
        let basic = RegistryCredential::from_secret(br#"{"username": "u", "password": "p"}"#)
            .expect("basic");
        assert!(
            matches!(basic, RegistryCredential::Basic { username, password } if username == "u" && password == "p")
        );
    }

    #[test]
    fn an_empty_secret_is_a_refusal() {
        assert!(matches!(
            RegistryCredential::from_secret(b"   "),
            Err(RegistryError::Unavailable(_))
        ));
    }

    #[test]
    fn the_debug_impl_redacts_the_credential() {
        let credential = RegistryCredential::Bearer("secret-token-value".into());
        let debug = format!("{credential:?}");
        assert!(!debug.contains("secret-token-value"), "{debug}");
        assert!(debug.contains("<redacted>"), "{debug}");
    }
}
