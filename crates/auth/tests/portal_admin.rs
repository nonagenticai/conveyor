//! The portal-admin service door's fail-closed behaviour (TSVC.ADMIN.3).

use std::sync::Arc;

use axum::http::HeaderMap;
use conveyor_auth::jwks::{FetchFuture, JwksSource, TrustedIssuer};
use conveyor_auth::{PortalAdminError, PortalAdminVerifier};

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

/// @verify=TSVC.ADMIN.3 — the portal-admin door refuses missing, malformed or non-bearer
/// credentials before any JWKS fetch, and requires both service and forwarded-user tokens.
#[tokio::test]
async fn missing_or_malformed_tokens_are_refused_before_any_jwks_fetch() {
    let verifier = verifier();

    assert_eq!(
        verifier.authenticate(&HeaderMap::new()).await,
        Err(PortalAdminError::Unauthorized)
    );

    let mut only_service = HeaderMap::new();
    only_service.insert("authorization", "Bearer not-a-jwt".parse().unwrap());
    assert_eq!(
        verifier.authenticate(&only_service).await,
        Err(PortalAdminError::Unauthorized)
    );

    let mut basic = HeaderMap::new();
    basic.insert("authorization", "Basic abc".parse().unwrap());
    basic.insert(
        "x-forwarded-user-authorization",
        "Bearer also-not-a-jwt".parse().unwrap(),
    );
    assert_eq!(
        verifier.authenticate(&basic).await,
        Err(PortalAdminError::Unauthorized)
    );

    let mut two_values = HeaderMap::new();
    two_values.append("authorization", "Bearer a".parse().unwrap());
    two_values.append("authorization", "Bearer b".parse().unwrap());
    two_values.insert(
        "x-forwarded-user-authorization",
        "Bearer also-not-a-jwt".parse().unwrap(),
    );
    assert_eq!(
        verifier.authenticate(&two_values).await,
        Err(PortalAdminError::Unauthorized)
    );
}
