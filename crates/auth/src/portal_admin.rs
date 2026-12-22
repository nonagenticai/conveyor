#![forbid(unsafe_code)]
//! The portal-admin service door: an allowlisted service account plus a forwarded
//! portal-realm administrator JWT.
//!
//! This is the conveyor counterpart of the inference-router `/api/admin/*` verifier:
//!
//! 1. `Authorization: Bearer <SA JWT>` must be signed by a pinned realm (secure-apps), carry an
//!    `azp` in the configured allowlist and hold the configured realm role;
//! 2. `X-Forwarded-User-Authorization: Bearer <portal JWT>` must be signed by the pinned portal
//!    realm and carry one of the configured administrator realm roles.
//!
//! The service token's `aud` is not checked: the secure-apps realm issues client-credentials
//! tokens with the default `account` audience, and the `azp` allowlist plus the required realm
//! role is the cross-app guard (the same rule the inference-router admin verifier uses).
//!
//! Both tokens are verified against separate JWKS caches, and an unlisted issuer is refused
//! before any key fetch. No raw subject is returned for audit: the principal carries
//! `sha256("iss|sub")`, so a log or event can name the actor without storing the subject.

use axum::http::HeaderMap;
use jsonwebtoken::{Validation, decode, decode_header};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::jwks::{JwksCache, JwksSource, TrustedIssuer, is_asymmetric, unverified_iss};

/// The header carrying the forwarded human portal JWT.
pub const USER_HEADER: &str = "x-forwarded-user-authorization";

/// Clock skew allowed on both tokens.
const LEEWAY_SECONDS: u64 = 5;

/// What the two-token door proved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortalAdminPrincipal {
    /// `sha256("iss|sub")` of the forwarded portal user, lowercase hex.
    pub actor_ref: String,
    /// The allowlisted service account's `azp`.
    pub sa_azp: String,
}

/// Why the portal-admin service door refused a request.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PortalAdminError {
    /// Missing, malformed, unverifiable or expired token (401).
    #[error("valid service and portal administrator tokens are required")]
    Unauthorized,
    /// A verified token failed an allowlist, role or subject condition (403).
    #[error("the caller is not allowed to use the portal admin service door")]
    Forbidden,
    /// The door has no configured issuer/allowlist/role (503).
    #[error("the portal admin service door is not configured")]
    Unconfigured,
}

/// Verifies the service token and the forwarded portal administrator token.
pub struct PortalAdminVerifier {
    sa_issuers: Vec<TrustedIssuer>,
    user_issuers: Vec<TrustedIssuer>,
    sa_azp: Vec<String>,
    sa_role: String,
    user_roles: Vec<String>,
    sa_cache: JwksCache,
    user_cache: JwksCache,
}

impl PortalAdminVerifier {
    /// Build with explicit trusted issuer lists and allowlists. Empty configuration is refused
    /// by [`PortalAdminVerifier::is_configured`] at the caller, before construction.
    pub fn new(
        sa_issuers: Vec<TrustedIssuer>,
        user_issuers: Vec<TrustedIssuer>,
        sa_azp: Vec<String>,
        sa_role: String,
        user_roles: Vec<String>,
        source: std::sync::Arc<dyn JwksSource>,
    ) -> Self {
        // Separate caches: a key signed for one slot's realm must never answer the other slot
        // even if the two realms happened to publish the same `kid`.
        let sa_cache = JwksCache::new(std::sync::Arc::clone(&source));
        let user_cache = JwksCache::new(source);
        Self {
            sa_issuers,
            user_issuers,
            sa_azp,
            sa_role,
            user_roles,
            sa_cache,
            user_cache,
        }
    }

    /// Verify both tokens on the request headers.
    pub async fn authenticate(
        &self,
        headers: &HeaderMap,
    ) -> Result<PortalAdminPrincipal, PortalAdminError> {
        let sa_token =
            header_bearer(headers, "authorization").ok_or(PortalAdminError::Unauthorized)?;
        let sa_claims = self
            .decode(sa_token, &self.sa_cache, &self.sa_issuers)
            .await?;
        let sa_azp = check_sa_claims(&sa_claims, &self.sa_azp, &self.sa_role)?;

        let user_token =
            header_bearer(headers, USER_HEADER).ok_or(PortalAdminError::Unauthorized)?;
        let user_claims = self
            .decode(user_token, &self.user_cache, &self.user_issuers)
            .await?;
        let actor_ref = check_user_claims(&user_claims, &self.user_roles)?;
        Ok(PortalAdminPrincipal { actor_ref, sa_azp })
    }

    async fn decode(
        &self,
        token: &str,
        cache: &JwksCache,
        issuers: &[TrustedIssuer],
    ) -> Result<Value, PortalAdminError> {
        let header = decode_header(token).map_err(|_| PortalAdminError::Unauthorized)?;
        if !is_asymmetric(header.alg) {
            return Err(PortalAdminError::Unauthorized);
        }
        let iss = unverified_iss(token).ok_or(PortalAdminError::Unauthorized)?;
        let trusted = issuers
            .iter()
            .find(|trusted| trusted.issuer == iss)
            .ok_or(PortalAdminError::Unauthorized)?;
        let kid = header
            .kid
            .as_deref()
            .ok_or(PortalAdminError::Unauthorized)?;
        let key = cache
            .key(&trusted.jwks_url, kid)
            .await
            .map_err(|_| PortalAdminError::Unauthorized)?;
        let mut validation = Validation::new(header.alg);
        validation.leeway = LEEWAY_SECONDS;
        // The service realm issues the default `account` audience; the allowlisted `azp` and
        // required realm role are the cross-app guard.
        validation.validate_aud = false;
        validation.set_required_spec_claims(&["exp", "iss"]);
        validation.set_issuer(&[&trusted.issuer]);
        decode::<Value>(token, &key, &validation)
            .map(|data| data.claims)
            .map_err(|_| PortalAdminError::Unauthorized)
    }
}

/// A single-valued `Bearer <token>` header, case-insensitive scheme.
fn header_bearer<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let mut values = headers.get_all(name).iter();
    let value = values.next()?;
    if values.next().is_some() {
        return None;
    }
    let raw = value.to_str().ok()?.trim();
    let (scheme, token) = raw.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = token.trim();
    (!token.is_empty()).then_some(token)
}

/// True when the claims carry `wanted` in `realm_access.roles` or the top-level `roles` array.
fn has_role(claims: &Value, wanted: &str) -> bool {
    if wanted.is_empty() {
        return false;
    }
    let realm = claims
        .get("realm_access")
        .and_then(|value| value.get("roles"))
        .and_then(Value::as_array);
    let top_level = claims.get("roles").and_then(Value::as_array);
    [realm, top_level]
        .into_iter()
        .flatten()
        .flatten()
        .any(|role| role.as_str() == Some(wanted))
}

fn check_sa_claims(
    claims: &Value,
    allowed_azp: &[String],
    role: &str,
) -> Result<String, PortalAdminError> {
    let azp = claims
        .get("azp")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(PortalAdminError::Unauthorized)?;
    if !allowed_azp.iter().any(|allowed| allowed.as_str() == azp) {
        return Err(PortalAdminError::Forbidden);
    }
    let has_subject = claims
        .get("sub")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty());
    if !has_subject {
        return Err(PortalAdminError::Unauthorized);
    }
    if !has_role(claims, role) {
        return Err(PortalAdminError::Forbidden);
    }
    Ok(azp.to_owned())
}

fn check_user_claims(claims: &Value, allowed_roles: &[String]) -> Result<String, PortalAdminError> {
    let sub = claims
        .get("sub")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(PortalAdminError::Unauthorized)?;
    if !allowed_roles
        .iter()
        .any(|role| has_role(claims, role.as_str()))
    {
        return Err(PortalAdminError::Forbidden);
    }
    let iss = claims.get("iss").and_then(Value::as_str).unwrap_or("");
    Ok(actor_ref(iss, sub))
}

/// `sha256("iss|sub")` in lowercase hex. The only actor identifier kept for audit.
pub fn actor_ref(iss: &str, sub: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(iss.as_bytes());
    hasher.update(b"|");
    hasher.update(sub.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use crate::jwks::{FetchFuture, JwksSource};

    struct NoFetch;

    impl JwksSource for NoFetch {
        fn fetch<'a>(&'a self, _url: &'a str) -> FetchFuture<'a> {
            Box::pin(async { Err("must not fetch".to_owned()) })
        }
    }

    fn verifier() -> PortalAdminVerifier {
        PortalAdminVerifier::new(
            vec![TrustedIssuer {
                issuer: "https://auth.example/realms/secure-apps".into(),
                jwks_url: "https://auth.example/realms/secure-apps/certs".into(),
            }],
            vec![TrustedIssuer {
                issuer: "https://auth.example/realms/portal".into(),
                jwks_url: "https://auth.example/realms/portal/certs".into(),
            }],
            vec!["portal-bff-provisioner".into()],
            "provision-caller".into(),
            vec!["platform-admin".into(), "super_admin".into()],
            Arc::new(NoFetch),
        )
    }

    /// @verify=TSVC.ADMIN.3 — the portal-admin door requires an allowlisted service azp,
    /// its realm role, a subject, and a forwarded portal admin JWT with the door closed on
    /// malformed/no-credential requests.
    #[test]
    fn service_claims_require_allowlisted_azp_role_and_subject() {
        let good = serde_json::json!({
            "iss": "https://auth.example/realms/secure-apps",
            "sub": "sa-user",
            "azp": "portal-bff-provisioner",
            "realm_access": {"roles": ["provision-caller"]}
        });
        assert_eq!(
            check_sa_claims(
                &good,
                &["portal-bff-provisioner".to_owned()],
                "provision-caller"
            ),
            Ok("portal-bff-provisioner".to_owned())
        );
        let wrong_azp = serde_json::json!({
            "azp": "other-client",
            "sub": "sa-user",
            "realm_access": {"roles": ["provision-caller"]}
        });
        assert_eq!(
            check_sa_claims(
                &wrong_azp,
                &["portal-bff-provisioner".to_owned()],
                "provision-caller"
            ),
            Err(PortalAdminError::Forbidden)
        );
        let missing_role = serde_json::json!({
            "azp": "portal-bff-provisioner",
            "sub": "sa-user",
            "realm_access": {"roles": ["default-roles-secure-apps"]}
        });
        assert_eq!(
            check_sa_claims(
                &missing_role,
                &["portal-bff-provisioner".to_owned()],
                "provision-caller"
            ),
            Err(PortalAdminError::Forbidden)
        );
        let missing_sub = serde_json::json!({
            "azp": "portal-bff-provisioner",
            "realm_access": {"roles": ["provision-caller"]}
        });
        assert_eq!(
            check_sa_claims(
                &missing_sub,
                &["portal-bff-provisioner".to_owned()],
                "provision-caller"
            ),
            Err(PortalAdminError::Unauthorized)
        );
    }

    #[test]
    fn user_claims_require_an_admin_role_and_hash_the_actor() {
        let good = serde_json::json!({
            "iss": "https://auth.example/realms/portal",
            "sub": "admin-sub",
            "realm_access": {"roles": ["platform-admin"]}
        });
        let hash = check_user_claims(&good, &["platform-admin".to_owned()]).expect("admitted");
        assert_eq!(hash.len(), 64);
        assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(
            hash,
            actor_ref("https://auth.example/realms/portal", "admin-sub")
        );
        assert!(!hash.contains("admin-sub"));

        let no_role = serde_json::json!({
            "iss": "https://auth.example/realms/portal",
            "sub": "admin-sub",
            "realm_access": {"roles": ["portal-user"]}
        });
        assert_eq!(
            check_user_claims(&no_role, &["platform-admin".to_owned()]),
            Err(PortalAdminError::Forbidden)
        );
        let top_level = serde_json::json!({
            "iss": "https://auth.example/realms/portal",
            "sub": "admin-sub",
            "roles": ["super_admin"]
        });
        assert!(check_user_claims(&top_level, &["super_admin".to_owned()]).is_ok());
    }

    #[test]
    fn bearer_header_is_single_valued_and_case_insensitive() {
        let mut headers = HeaderMap::new();
        headers.insert("authorization", "Bearer abc.def.ghi".parse().unwrap());
        assert_eq!(
            header_bearer(&headers, "authorization"),
            Some("abc.def.ghi")
        );
        let mut two = HeaderMap::new();
        two.append("authorization", "Bearer a".parse().unwrap());
        two.append("authorization", "Bearer b".parse().unwrap());
        assert_eq!(header_bearer(&two, "authorization"), None);
        let mut basic = HeaderMap::new();
        basic.insert("authorization", "Basic abc".parse().unwrap());
        assert_eq!(header_bearer(&basic, "authorization"), None);
    }

    #[tokio::test]
    async fn a_malformed_request_is_refused_before_any_jwks_fetch() {
        let verifier = verifier();
        let mut headers = HeaderMap::new();
        headers.insert("authorization", "Bearer not-a-jwt".parse().unwrap());
        headers.insert(USER_HEADER, "Bearer also-not-a-jwt".parse().unwrap());
        assert_eq!(
            verifier.authenticate(&headers).await,
            Err(PortalAdminError::Unauthorized)
        );
        let empty = HeaderMap::new();
        assert_eq!(
            verifier.authenticate(&empty).await,
            Err(PortalAdminError::Unauthorized)
        );
    }
}
