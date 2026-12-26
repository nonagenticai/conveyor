//! Shared helpers for the two billing terms commands: `seed-tenant-terms` and
//! `close-dormant-terms`.
//!
//! Ported from the gitops `seed-tenant-terms` / `close-dormant-terms` ConfigMap scripts (the
//! archived Python licences service never carried them). The token is minted with the service
//! account (`SERVICE_CLIENT_ID`, `SERVICE_CLIENT_SECRET`) and its realm roles are decoded locally
//! as a PRECONDITION only — billing verifies the signature. The token and the client secret are
//! never printed.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE;
use clap::Args as ClapArgs;
use conveyor_auth::oauth::ClientCredentials;
use conveyor_auth::service::{ServiceError, ServiceHttp};
use serde_json::Value;

/// The edge issuer: the in-cluster Keycloak token endpoint is reset by ambient mesh from
/// application namespaces, so this public URL is the last fallback, exactly as the Python scripts
/// resolve it.
pub const EDGE_TOKEN_URL: &str =
    "https://auth.nonagentic.ai/realms/secure-apps/protocol/openid-connect/token";

/// The Python scripts' `httpx.Client(..., timeout=30.0)` for billing calls.
pub const BILLING_CALL_TIMEOUT: Duration = Duration::from_secs(30);

/// The tenant-list file mounted from the Job's ConfigMap. The gitops Job invokes the command with
/// no arguments; `--tenants-file` exists for operator runs and the binary test.
pub const DEFAULT_TENANTS_FILE: &str = "/config/tenants.txt";

/// The optional `--tenants-file` flag both terms commands accept.
#[derive(Debug, Clone, ClapArgs)]
pub struct TenantsFileArgs {
    /// One tenant UUID per line; `#` starts a comment. Defaults to the Job's ConfigMap mount.
    #[arg(long, default_value = DEFAULT_TENANTS_FILE)]
    pub tenants_file: PathBuf,
}

/// A command's verdict: exit code plus the stdout/stderr text the binary prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Outcome {
    pub fn ok(stdout: String) -> Self {
        Self {
            code: 0,
            stdout,
            stderr: String::new(),
        }
    }

    pub fn fail(code: i32, stdout: String, stderr: String) -> Self {
        Self {
            code,
            stdout,
            stderr,
        }
    }
}

/// The environment-only configuration both commands read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub metering_url: String,
    pub token_url: String,
    pub client_id: String,
    pub client_secret: String,
    pub tenants_file: PathBuf,
}

impl Settings {
    /// Read the process environment: `METERING_SERVICE_URL`, the service-account pair and the
    /// token endpoint resolution below.
    pub fn from_env(tenants_file: PathBuf) -> Result<Self, String> {
        Self::from_lookup(|name| std::env::var(name).ok(), tenants_file)
    }

    /// The testable core of [`Self::from_env`].
    pub fn from_lookup<F: Fn(&str) -> Option<String>>(
        lookup: F,
        tenants_file: PathBuf,
    ) -> Result<Self, String> {
        let metering_url = non_empty(lookup("METERING_SERVICE_URL")).ok_or_else(|| {
            "METERING_SERVICE_URL is required (it lives in the licenses-env Secret)".to_owned()
        })?;
        let client_id = non_empty(lookup("SERVICE_CLIENT_ID"))
            .ok_or_else(|| "SERVICE_CLIENT_ID is required".to_owned())?;
        let client_secret = non_empty(lookup("SERVICE_CLIENT_SECRET"))
            .ok_or_else(|| "SERVICE_CLIENT_SECRET is required".to_owned())?;
        let token_url = resolve_token_url(&lookup);
        Ok(Self {
            metering_url: metering_url.trim_end_matches('/').to_owned(),
            token_url,
            client_id,
            client_secret,
            tenants_file,
        })
    }

    /// Build the service-account credential for the resolved token endpoint.
    pub fn credentials(&self) -> Result<ClientCredentials, String> {
        ClientCredentials::new(&self.token_url, &self.client_id, &self.client_secret)
            .map_err(|error| format!("token credential is unusable: {error}"))
    }

    /// Build the billing HTTP client (30 s timeout, bearer from `creds`, no `X-Tenant-Id`).
    pub fn billing(&self, creds: ClientCredentials) -> Result<ServiceHttp, String> {
        ServiceHttp::with_timeout(
            "billing",
            Some(&self.metering_url),
            Some(creds),
            BILLING_CALL_TIMEOUT,
        )
        .map_err(|error| format!("billing client is unusable: {error}"))
    }
}

/// The Python scripts' `token_url()` resolution:
/// `SERVICE_TOKEN_URL` when set; else `KEYCLOAK_URL` + realm when the base is `https://`; else the
/// edge issuer.
pub fn resolve_token_url<F: Fn(&str) -> Option<String>>(lookup: &F) -> String {
    if let Some(explicit) = non_empty(lookup("SERVICE_TOKEN_URL")) {
        return explicit;
    }
    let base = lookup("KEYCLOAK_URL")
        .unwrap_or_default()
        .trim()
        .trim_end_matches('/')
        .to_owned();
    let realm = non_empty(lookup("KEYCLOAK_REALM")).or_else(|| non_empty(lookup("REALM_NAME")));
    if base.starts_with("https://")
        && let Some(realm) = realm
    {
        return format!("{base}/realms/{realm}/protocol/openid-connect/token");
    }
    EDGE_TOKEN_URL.to_owned()
}

/// The claims read from the minted token for the role precondition. Signature verification is
/// billing's job, never this command's.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TokenClaims {
    pub azp: Option<String>,
    pub iss: Option<String>,
    pub roles: BTreeSet<String>,
}

/// Decode the JWT payload (no signature check) and collect `realm_access.roles`.
pub fn decode_claims(token: &str) -> Result<TokenClaims, String> {
    let payload = token
        .split('.')
        .nth(1)
        .ok_or_else(|| "token is not a three-part JWT".to_owned())?;
    let mut padded = payload.to_owned();
    let remainder = padded.len() % 4;
    if remainder != 0 {
        padded.push_str(&"=".repeat(4 - remainder));
    }
    let bytes = URL_SAFE
        .decode(padded.as_bytes())
        .map_err(|error| format!("token payload is not base64url: {error}"))?;
    let claims: Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("token payload is not JSON: {error}"))?;
    let roles = claims
        .pointer("/realm_access/roles")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    Ok(TokenClaims {
        azp: claims.get("azp").and_then(Value::as_str).map(str::to_owned),
        iss: claims.get("iss").and_then(Value::as_str).map(str::to_owned),
        roles,
    })
}

/// Read the tenant list: one UUID per line, `#` starts a comment, blank lines ignored.
pub fn read_tenants(path: &Path) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    Ok(text
        .lines()
        .map(|line| line.split('#').next().unwrap_or("").trim())
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}

/// The roles a sorted membership check reports, as the scripts' `sorted(set & set)`.
pub fn held_roles(held: &BTreeSet<String>, accepted: &[&str]) -> Vec<String> {
    let mut matched: Vec<String> = accepted
        .iter()
        .filter(|role| held.contains(**role))
        .map(|role| (*role).to_owned())
        .collect();
    matched.sort();
    matched
}

/// A short, non-secret rendering of a billing failure for the log line.
pub fn describe_error(error: &ServiceError) -> String {
    match error {
        ServiceError::Refused { status, detail, .. } => match detail {
            Some(detail) => format!("HTTP {status} {detail}"),
            None => format!("HTTP {status}"),
        },
        ServiceError::Unavailable { error, .. } => format!("unavailable: {error}"),
        ServiceError::Body { error, .. } => format!("unusable body: {error}"),
        other => other.to_string(),
    }
}

/// Python's `print` rendering of a JSON value: `None` for null, `True`/`False` for booleans.
pub fn display_value(value: &Value) -> String {
    match value {
        Value::Null => "None".to_owned(),
        Value::Bool(true) => "True".to_owned(),
        Value::Bool(false) => "False".to_owned(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use serde_json::json;

    fn lookup_from(pairs: &[(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        let pairs: Vec<(&'static str, &'static str)> = pairs.to_vec();
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        }
    }

    #[test]
    fn token_url_prefers_the_explicit_setting() {
        let lookup = lookup_from(&[
            ("SERVICE_TOKEN_URL", "https://token.example/token"),
            ("KEYCLOAK_URL", "https://auth.example"),
            ("KEYCLOAK_REALM", "portal"),
        ]);
        assert_eq!(
            resolve_token_url(&lookup),
            "https://token.example/token".to_owned()
        );
    }

    #[test]
    fn token_url_derives_only_from_an_https_keycloak_base_and_falls_back_to_the_edge() {
        let derived = lookup_from(&[
            ("KEYCLOAK_URL", "https://auth.example/"),
            ("KEYCLOAK_REALM", "secure-apps"),
        ]);
        assert_eq!(
            resolve_token_url(&derived),
            "https://auth.example/realms/secure-apps/protocol/openid-connect/token"
        );
        let in_cluster = lookup_from(&[
            ("KEYCLOAK_URL", "http://keycloak.keycloak.svc.cluster.local"),
            ("KEYCLOAK_REALM", "secure-apps"),
        ]);
        assert_eq!(resolve_token_url(&in_cluster), EDGE_TOKEN_URL);
    }

    #[test]
    fn claims_decode_roles_azp_and_issuer() {
        let payload = URL_SAFE_NO_PAD.encode(
            json!({
                "azp": "service-account-licenses",
                "iss": "https://auth.example/realms/secure-apps",
                "realm_access": {"roles": ["pricing-writer", "billing-internal"]}
            })
            .to_string(),
        );
        let claims = decode_claims(&format!("header.{payload}.signature")).expect("claims");
        assert_eq!(claims.azp.as_deref(), Some("service-account-licenses"));
        assert_eq!(
            claims.iss.as_deref(),
            Some("https://auth.example/realms/secure-apps")
        );
        assert!(claims.roles.contains("pricing-writer"));
        assert!(claims.roles.contains("billing-internal"));
    }

    #[test]
    fn held_roles_are_sorted_and_intersected() {
        let held: BTreeSet<String> = ["pricing-writer", "billing-internal", "other"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        assert_eq!(
            held_roles(&held, &["pricing-writer", "license-admin"]),
            vec!["pricing-writer".to_owned()]
        );
    }
}
