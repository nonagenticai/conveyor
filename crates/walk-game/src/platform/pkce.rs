//! PKCE (RFC 7636, S256) helpers and the authorize URL (SPEC §9).
//!
//! The verifier and its SHA-256 challenge are computed by WebCrypto in `web/platform.js`: the
//! browser already has the only correct implementation, and the Rust side must not ship a
//! second hash. What is native — and therefore testable — is the URL the player is sent to,
//! its parameter set, and the redirect rule.

/// The token endpoint's path under the issuer (Keycloak's standard layout).
pub const TOKEN_PATH: &str = "/protocol/openid-connect/token";
/// The authorize endpoint's path under the issuer.
pub const AUTHORIZE_PATH: &str = "/protocol/openid-connect/auth";
/// The end-session endpoint's path under the issuer (sign-out, #4430).
pub const LOGOUT_PATH: &str = "/protocol/openid-connect/logout";
/// The requested scopes (the JS client's set, `apps/walk/src/auth/pkce.js`).
pub const SCOPE: &str = "openid email profile";

/// The redirect URI: the origin root. A signed-out deep link is restored from the saved
/// fragment after the callback, so the deep link never has to be a registered redirect URI.
pub fn redirect_uri(origin: &str) -> String {
    format!("{}/", origin.trim_end_matches('/'))
}

/// The authorize URL for the authorization-code + PKCE flow.
pub fn authorize_url(
    issuer: &str,
    client_id: &str,
    redirect_uri: &str,
    challenge: &str,
    state: &str,
) -> String {
    let base = issuer.trim_end_matches('/');
    format!(
        "{base}{AUTHORIZE_PATH}?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}\
         &code_challenge={}&code_challenge_method=S256",
        encode(client_id),
        encode(redirect_uri),
        encode(SCOPE),
        encode(state),
        encode(challenge),
    )
}

/// The token endpoint for the exchange.
pub fn token_url(issuer: &str) -> String {
    format!("{}{TOKEN_PATH}", issuer.trim_end_matches('/'))
}

/// The `application/x-www-form-urlencoded` body of the code exchange.
pub fn token_body(client_id: &str, redirect_uri: &str, code: &str, verifier: &str) -> String {
    format!(
        "grant_type=authorization_code&client_id={}&redirect_uri={}&code={}&code_verifier={}",
        encode(client_id),
        encode(redirect_uri),
        encode(code),
        encode(verifier),
    )
}

/// The `application/x-www-form-urlencoded` body of the refresh grant (#4430).
pub fn refresh_body(client_id: &str, refresh_token: &str) -> String {
    format!(
        "grant_type=refresh_token&client_id={}&refresh_token={}",
        encode(client_id),
        encode(refresh_token),
    )
}

/// The issuer's end-session URL: `client_id` names the public client and
/// `post_logout_redirect_uri` is the origin root the browser returns to after sign-out.
pub fn logout_url(issuer: &str, client_id: &str, redirect_uri: &str) -> String {
    format!(
        "{}{LOGOUT_PATH}?client_id={}&post_logout_redirect_uri={}",
        issuer.trim_end_matches('/'),
        encode(client_id),
        encode(redirect_uri),
    )
}

/// Percent-encodes everything outside the RFC 3986 unreserved set, as the JS client's
/// `URLSearchParams` does for these values (` ` becomes `%20`, not `+`).
fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ISSUER: &str = "https://auth.nonagentic.ai/realms/portal/";

    #[test]
    fn the_authorize_url_carries_the_pkce_parameters() {
        let url = authorize_url(
            ISSUER,
            "conveyor-game",
            "https://game.nonagentic.ai/",
            "challenge_-1",
            "state123",
        );
        assert_eq!(
            url,
            "https://auth.nonagentic.ai/realms/portal/protocol/openid-connect/auth\
             ?response_type=code&client_id=conveyor-game\
             &redirect_uri=https%3A%2F%2Fgame.nonagentic.ai%2F\
             &scope=openid%20email%20profile&state=state123\
             &code_challenge=challenge_-1&code_challenge_method=S256"
        );
        // The trailing slash on the issuer never doubles.
        assert!(!url.contains("portal//protocol"));
    }

    #[test]
    fn the_redirect_uri_is_the_origin_root() {
        assert_eq!(
            redirect_uri("http://127.0.0.1:8977"),
            "http://127.0.0.1:8977/"
        );
        assert_eq!(
            redirect_uri("https://game.nonagentic.ai/"),
            "https://game.nonagentic.ai/"
        );
    }

    #[test]
    fn the_exchange_body_names_the_verifier_and_the_code() {
        assert_eq!(
            token_body("conveyor-game", "https://game.nonagentic.ai/", "a b", "v-1"),
            "grant_type=authorization_code&client_id=conveyor-game\
             &redirect_uri=https%3A%2F%2Fgame.nonagentic.ai%2F&code=a%20b&code_verifier=v-1"
        );
        assert_eq!(
            token_url(ISSUER),
            "https://auth.nonagentic.ai/realms/portal/protocol/openid-connect/token"
        );
    }

    #[test]
    fn the_refresh_body_carries_the_grant_and_the_encoded_token() {
        assert_eq!(
            refresh_body("conveyor-game", "r-1+2/3"),
            "grant_type=refresh_token&client_id=conveyor-game&refresh_token=r-1%2B2%2F3"
        );
    }

    #[test]
    fn the_logout_url_names_the_client_and_the_origin_redirect() {
        assert_eq!(
            logout_url(ISSUER, "conveyor-game", "https://game.nonagentic.ai/"),
            "https://auth.nonagentic.ai/realms/portal/protocol/openid-connect/logout\
             ?client_id=conveyor-game\
             &post_logout_redirect_uri=https%3A%2F%2Fgame.nonagentic.ai%2F"
        );
    }
}
