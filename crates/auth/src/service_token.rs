//! Verification of the two dedicated service-account doors used by signup (conveyor#2441 P3).
//!
//! Ported from fr's `services/signup/service-token.ts`. A service token is verified against
//! the pinned Keycloak realm JWKS, with the same four conditions:
//!
//! 1. `azp` is one of the configured clients (a realm role can be mapped onto the wrong
//!    client, so the client is pinned too);
//! 2. `aud` contains that same `azp` (Keycloak's `<id>-audience` mapper);
//! 3. the configured realm role is present;
//! 4. a token carrying `super_admin` is REFUSED — an operator acts on the super-admin
//!    surface, never through a service door.
//!
//! `exp`, `iss` and `sub` are required; only asymmetric signature algorithms are accepted.
//! A missing or malformed token is [`ServiceTokenError::Unauthorized`] (401); a verified
//! token refused by one of the four conditions is [`ServiceTokenError::Forbidden`] (403).

use jsonwebtoken::{Validation, decode, decode_header};
use serde::Deserialize;

use crate::jwks::{JwksCache, TrustedIssuer, is_asymmetric, unverified_iss};

/// The verified service account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceCaller {
    /// The service account's subject — audit metadata only.
    pub subject: String,
    /// The client the token was issued to.
    pub azp: String,
}

/// Why a service token was refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ServiceTokenError {
    /// Missing, malformed, unverifiable or expired (401).
    #[error("{0}")]
    Unauthorized(&'static str),
    /// A verified token that fails a door condition (403).
    #[error("{0}")]
    Forbidden(&'static str),
}

#[derive(Deserialize)]
struct RawServiceClaims {
    #[serde(default)]
    sub: Option<String>,
    #[serde(default)]
    azp: Option<String>,
    #[serde(default)]
    aud: Option<serde_json::Value>,
    #[serde(default)]
    realm_access: Option<RealmAccess>,
}

#[derive(Deserialize)]
struct RealmAccess {
    #[serde(default)]
    roles: Vec<String>,
}

fn audiences(aud: &serde_json::Value) -> Vec<&str> {
    match aud {
        serde_json::Value::String(value) => vec![value.as_str()],
        serde_json::Value::Array(values) => values
            .iter()
            .filter_map(serde_json::Value::as_str)
            .collect(),
        _ => Vec::new(),
    }
}

/// Apply the four door conditions to verified claims.
fn admit_claims(
    claims: RawServiceClaims,
    allowed_azp: &[String],
    role: &str,
) -> Result<ServiceCaller, ServiceTokenError> {
    let subject = claims.sub.unwrap_or_default();
    if subject.trim().is_empty() {
        return Err(ServiceTokenError::Unauthorized("Invalid or expired token."));
    }
    let roles = claims
        .realm_access
        .map(|access| access.roles)
        .unwrap_or_default();
    if roles.iter().any(|value| value.as_str() == "super_admin") {
        return Err(ServiceTokenError::Forbidden(
            "The service door accepts only its dedicated service-account token, never an \
             operator session.",
        ));
    }
    let azp = claims.azp.unwrap_or_default();
    if azp.is_empty() || !allowed_azp.iter().any(|allowed| allowed == &azp) {
        return Err(ServiceTokenError::Forbidden(
            "This client is not allowed to use the service door.",
        ));
    }
    if !claims
        .aud
        .as_ref()
        .is_some_and(|aud| audiences(aud).iter().any(|value| *value == azp.as_str()))
    {
        return Err(ServiceTokenError::Forbidden(
            "The token is not addressed to the service door.",
        ));
    }
    if role.is_empty() || !roles.iter().any(|value| value.as_str() == role) {
        return Err(ServiceTokenError::Forbidden(
            "The required service role is missing for the service door.",
        ));
    }
    Ok(ServiceCaller { subject, azp })
}

/// Verify a service-account bearer against the pinned realm issuers and door conditions.
pub async fn verify_service_token(
    token: &str,
    cache: &JwksCache,
    issuers: &[TrustedIssuer],
    allowed_azp: &[String],
    role: &str,
) -> Result<ServiceCaller, ServiceTokenError> {
    let header = decode_header(token)
        .map_err(|_| ServiceTokenError::Unauthorized("Invalid or expired token."))?;
    // Only asymmetric algorithms: accepting HS* would let an attacker sign with the public key
    // as an HMAC secret before the key set is ever consulted.
    if !is_asymmetric(header.alg) {
        return Err(ServiceTokenError::Unauthorized("Invalid or expired token."));
    }
    let iss = unverified_iss(token)
        .ok_or(ServiceTokenError::Unauthorized("Invalid or expired token."))?;
    let trusted = issuers
        .iter()
        .find(|trusted| trusted.issuer == iss)
        .ok_or(ServiceTokenError::Unauthorized("Invalid or expired token."))?;
    let kid = header
        .kid
        .as_deref()
        .ok_or(ServiceTokenError::Unauthorized("Invalid or expired token."))?;
    let key = cache
        .key(&trusted.jwks_url, kid)
        .await
        .map_err(|_| ServiceTokenError::Unauthorized("Invalid or expired token."))?;

    let mut validation = Validation::new(header.alg);
    validation.set_required_spec_claims(&["exp", "iss", "sub"]);
    // The audience is the client (`azp`), checked explicitly below; jsonwebtoken's audience
    // validator needs one fixed audience and cannot express "aud contains azp".
    validation.validate_aud = false;
    validation.set_issuer(&[&trusted.issuer]);
    validation.leeway = 5;
    let claims = decode::<RawServiceClaims>(token, &key, &validation)
        .map_err(|_| ServiceTokenError::Unauthorized("Invalid or expired token."))?
        .claims;
    admit_claims(claims, allowed_azp, role)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use base64::Engine as _;

    use super::*;
    use crate::jwks::{FetchFuture, JwksSource};

    struct NoFetch;

    impl JwksSource for NoFetch {
        fn fetch<'a>(&'a self, _url: &'a str) -> FetchFuture<'a> {
            Box::pin(async { Err("must not fetch".to_owned()) })
        }
    }

    fn b64(bytes: &[u8]) -> String {
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
    }

    fn token(header: &[u8], payload: &[u8]) -> String {
        format!("{}.{}.{}", b64(header), b64(payload), b64(b"sig"))
    }

    fn trusted() -> Vec<TrustedIssuer> {
        vec![TrustedIssuer {
            issuer: "https://auth.example/realms/secure-apps".to_owned(),
            jwks_url: "https://auth.example/realms/secure-apps/protocol/openid-connect/certs"
                .to_owned(),
        }]
    }

    fn claims(azp: &str, aud: serde_json::Value, roles: &[&str]) -> RawServiceClaims {
        RawServiceClaims {
            sub: Some("svc-intake".to_owned()),
            azp: Some(azp.to_owned()),
            aud: Some(aud),
            realm_access: Some(RealmAccess {
                roles: roles.iter().map(|role| (*role).to_owned()).collect(),
            }),
        }
    }

    #[test]
    fn the_four_conditions_admit_a_well_formed_service_token() {
        let allowed = vec!["fr-signup-intake".to_owned()];
        let caller = admit_claims(
            claims(
                "fr-signup-intake",
                serde_json::json!(["fr-signup-intake", "account"]),
                &["fr-signup-intake"],
            ),
            &allowed,
            "fr-signup-intake",
        )
        .expect("a valid service caller");
        assert_eq!(caller.subject, "svc-intake");
        assert_eq!(caller.azp, "fr-signup-intake");
    }

    #[test]
    fn every_door_condition_refuses() {
        let allowed = vec!["fr-signup-intake".to_owned()];
        // super_admin is refused even when the client and role also match.
        assert!(matches!(
            admit_claims(
                claims(
                    "fr-signup-intake",
                    serde_json::json!("fr-signup-intake"),
                    &["fr-signup-intake", "super_admin"]
                ),
                &allowed,
                "fr-signup-intake"
            ),
            Err(ServiceTokenError::Forbidden(_))
        ));
        // Wrong client.
        assert!(matches!(
            admit_claims(
                claims(
                    "another-client",
                    serde_json::json!("another-client"),
                    &["fr-signup-intake"]
                ),
                &allowed,
                "fr-signup-intake"
            ),
            Err(ServiceTokenError::Forbidden(_))
        ));
        // Missing the audience.
        assert!(matches!(
            admit_claims(
                claims(
                    "fr-signup-intake",
                    serde_json::json!(["account"]),
                    &["fr-signup-intake"]
                ),
                &allowed,
                "fr-signup-intake"
            ),
            Err(ServiceTokenError::Forbidden(_))
        ));
        // Missing the realm role.
        assert!(matches!(
            admit_claims(
                claims(
                    "fr-signup-intake",
                    serde_json::json!("fr-signup-intake"),
                    &["other-role"]
                ),
                &allowed,
                "fr-signup-intake"
            ),
            Err(ServiceTokenError::Forbidden(_))
        ));
        // A token without a subject is not a service identity.
        let mut absent = claims(
            "fr-signup-intake",
            serde_json::json!("fr-signup-intake"),
            &["fr-signup-intake"],
        );
        absent.sub = None;
        assert!(matches!(
            admit_claims(absent, &allowed, "fr-signup-intake"),
            Err(ServiceTokenError::Unauthorized(_))
        ));
    }

    #[tokio::test]
    async fn a_symmetric_algorithm_is_refused_before_any_jwks_fetch() {
        let cache = JwksCache::new(Arc::new(NoFetch));
        let token = token(
            br#"{"alg":"HS256","kid":"k1","typ":"JWT"}"#,
            br#"{"iss":"https://auth.example/realms/secure-apps","sub":"svc","aud":"fr-signup-intake","azp":"fr-signup-intake","exp":4102444800,"realm_access":{"roles":["fr-signup-intake"]}}"#,
        );
        let error = verify_service_token(
            &token,
            &cache,
            &trusted(),
            &["fr-signup-intake".to_owned()],
            "fr-signup-intake",
        )
        .await
        .expect_err("HS256 must be refused");
        assert!(matches!(error, ServiceTokenError::Unauthorized(_)));
    }

    #[tokio::test]
    async fn an_unlisted_issuer_is_refused_before_any_jwks_fetch() {
        let cache = JwksCache::new(Arc::new(NoFetch));
        let token = token(
            br#"{"alg":"RS256","kid":"k1","typ":"JWT"}"#,
            br#"{"iss":"https://evil.example/realms/secure-apps","sub":"svc","aud":"fr-signup-intake","azp":"fr-signup-intake","exp":4102444800,"realm_access":{"roles":["fr-signup-intake"]}}"#,
        );
        let error = verify_service_token(
            &token,
            &cache,
            &trusted(),
            &["fr-signup-intake".to_owned()],
            "fr-signup-intake",
        )
        .await
        .expect_err("an unlisted issuer must be refused");
        assert!(matches!(error, ServiceTokenError::Unauthorized(_)));
    }
}
