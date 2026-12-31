//! Session lifecycle rules (issue #4430): the refresh-token payload, the refresh outcome, the
//! boot-resume rule, the stale-workspace rule and the zero-membership state.
//!
//! Native and tested; `runtime.rs` carries the state, owns the storage keys and performs the
//! bridge calls. Nothing here ever holds or persists an access token.

use serde_json::Value;

use super::problem::Problem;
use super::tenant;

/// The sessionStorage key of the refresh token. Session-scoped, like the access token's
/// lifetime: the access token itself stays in memory and is never written anywhere.
pub const REFRESH_KEY: &str = "conveyor.walk.oidc.refresh";
/// The sessionStorage key of the chosen workspace id.
pub const TENANT_KEY: &str = "conveyor.walk.tenant";
/// The readable notice shown when the session ended because renewal was refused.
pub const EXPIRED_NOTICE: &str = "Your session expired — sign in again.";

/// The two tokens one token-endpoint answer carries; `refresh_token` is absent when the
/// provider did not rotate it (the client keeps the one it already holds).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: Option<String>,
}

/// Reads a token-endpoint JSON body (the authorization-code exchange or the refresh grant).
pub fn parse_token_payload(body: &str) -> Result<TokenPair, String> {
    let payload: Value = serde_json::from_str(body).map_err(|error| error.to_string())?;
    let access_token = payload
        .get("access_token")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if access_token.is_empty() {
        return Err("token endpoint returned no access token".to_string());
    }
    let refresh_token = payload
        .get("refresh_token")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    Ok(TokenPair {
        access_token,
        refresh_token,
    })
}

/// The 401 retry state of the one open SSE stream (#4430). A live stream may renew once; after
/// a renewal the reopened stream must deliver a chunk before another renewal is allowed, so a
/// stream that keeps refusing its fresh bearer ends the session instead of looping, while a
/// later expiry on a healthy reopened stream renews again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StreamAuth {
    /// A live (or freshly opened) stream: a 401 may renew once.
    #[default]
    Live,
    /// The stream already renewed and reopened; its first chunk has not arrived yet.
    Retried,
}

impl StreamAuth {
    /// A 401 arrived from the stream: `true` allows the single renewal and reconnect.
    pub fn on_unauthorized(self) -> (bool, Self) {
        match self {
            Self::Live => (true, Self::Retried),
            Self::Retried => (false, Self::Retried),
        }
    }

    /// A chunk from the open stream proves it is live; the next expiry may renew again.
    pub fn on_chunk(self) -> Self {
        Self::Live
    }
}

/// What one refresh-grant attempt means for the session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefreshOutcome {
    /// The token endpoint answered a new access token (and possibly a rotated refresh token).
    Renewed {
        access_token: String,
        refresh_token: Option<String>,
    },
    /// The grant was refused (4xx, or a 2xx without an access token): the session is dead.
    Refused,
    /// The token endpoint was unreachable or answered 5xx/429: the session is kept and the
    /// refresh token is not discarded.
    Unavailable,
}

/// Maps the token endpoint's answer to a refresh outcome. A network failure is status 0.
pub fn refresh_outcome(status: u16, body: &str) -> RefreshOutcome {
    if status == 0 || status == 408 || status == 429 || status >= 500 {
        return RefreshOutcome::Unavailable;
    }
    if (200..300).contains(&status) {
        return match parse_token_payload(body) {
            Ok(pair) => RefreshOutcome::Renewed {
                access_token: pair.access_token,
                refresh_token: pair.refresh_token,
            },
            Err(_) => RefreshOutcome::Refused,
        };
    }
    RefreshOutcome::Refused
}

/// Whether boot should exchange the stored refresh token: no PKCE callback was present, the
/// mode is OIDC, no access token is in memory and a stored refresh token exists.
pub fn should_resume(
    auth_mode: &str,
    has_callback: bool,
    has_token: bool,
    stored_refresh: &str,
) -> bool {
    auth_mode == "oidc" && !has_callback && !has_token && !stored_refresh.is_empty()
}

/// The server refused the `X-Active-Tenant` header the client sent: the stored workspace is
/// stale (403 `active_tenant_not_permitted`) or malformed (400 `active_tenant_invalid`). The
/// client clears the stored workspace and re-reads `/api/me` without the header.
pub fn stale_tenant(problem: &Problem) -> bool {
    (problem.status == 403 && problem.kind == "active_tenant_not_permitted")
        || (problem.status == 400 && problem.kind == "active_tenant_invalid")
}

/// The server answered 400 `active_tenant_required`: several memberships and no header, so
/// the caller must choose a workspace.
pub fn tenant_required(problem: &Problem) -> bool {
    problem.status == 400 && problem.kind == "active_tenant_required"
}

/// What `/api/me`'s identity resolves to on the client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TenantState {
    /// A workspace is named (or the single membership is picked) and the session can load.
    Ready,
    /// Several memberships and no active tenant: the panel offers the picker; nothing
    /// tenant-scoped is sent until one is named (#1546).
    TenantRequired,
    /// An authenticated human with zero memberships: no workspace exists to load. Never a
    /// signed-in session without a tenant and never a dead-end error (#4430).
    NoWorkspace,
}

/// The state the membership set resolves to: zero memberships is the honest no-workspace
/// state; several with no active tenant must choose; otherwise ready.
pub fn tenant_state(active: Option<&str>, memberships: &[tenant::Membership]) -> TenantState {
    if memberships.is_empty() {
        return TenantState::NoWorkspace;
    }
    if tenant::needs_choice(active, memberships) {
        return TenantState::TenantRequired;
    }
    TenantState::Ready
}

/// The facts that decide whether the bundled local samples may stand in for the record. Only
/// an anonymous guest, or a page whose configuration never loaded, may see them: a signed-in
/// principal, a refused read and an ended session all show their own state instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SampleGate {
    /// No session exists.
    pub signed_out: bool,
    /// The boot failed before any sign-in mode was known, so no session can exist.
    pub offline_boot: bool,
    /// An access or refresh token is held.
    pub credential: bool,
    /// A principal, workspace, membership or manifest is known.
    pub identity: bool,
    /// A boot or session message is waiting to be read (an expired session, a failed sign-in).
    pub notice: bool,
    /// The server refused something and the refusal is on screen.
    pub refused: bool,
}

impl SampleGate {
    /// Whether samples may be shown. An offline boot carries its own notice; a signed-out
    /// page with one is a session that ended, not a guest.
    pub fn open(self) -> bool {
        ((self.signed_out && !self.notice) || self.offline_boot)
            && !self.credential
            && !self.identity
            && !self.refused
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn problem(status: u16, kind: &str) -> Problem {
        Problem {
            status,
            kind: kind.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn samples_open_only_for_a_guest_or_an_offline_boot() {
        let guest = SampleGate {
            signed_out: true,
            ..Default::default()
        };
        let offline = SampleGate {
            offline_boot: true,
            notice: true,
            ..Default::default()
        };
        assert!(guest.open());
        assert!(offline.open());
        // Booting, signed in, choosing a workspace or failed after sign-in: none of them.
        assert!(!SampleGate::default().open());
        for base in [guest, offline] {
            assert!(
                !SampleGate {
                    credential: true,
                    ..base
                }
                .open()
            );
            assert!(
                !SampleGate {
                    identity: true,
                    ..base
                }
                .open()
            );
            assert!(
                !SampleGate {
                    refused: true,
                    ..base
                }
                .open()
            );
        }
        // An expired session says so; it never turns into the guest tour.
        assert!(
            !SampleGate {
                notice: true,
                ..guest
            }
            .open()
        );
    }

    #[test]
    fn the_token_payload_keeps_a_rotated_refresh_token_and_tolerates_its_absence() {
        let pair = parse_token_payload(
            &json!({
                "access_token": "access-1",
                "refresh_token": "refresh-1",
                "expires_in": 300
            })
            .to_string(),
        )
        .unwrap();
        assert_eq!(pair.access_token, "access-1");
        assert_eq!(pair.refresh_token.as_deref(), Some("refresh-1"));

        let rotated_absent = parse_token_payload(
            &json!({
                "access_token": "access-2"
            })
            .to_string(),
        )
        .unwrap();
        assert_eq!(rotated_absent.refresh_token, None);

        assert!(parse_token_payload(&json!({ "refresh_token": "r" }).to_string()).is_err());
        assert!(parse_token_payload("not json").is_err());
    }

    #[test]
    fn the_refresh_outcome_separates_refusal_from_an_unreachable_endpoint() {
        let ok = json!({ "access_token": "a", "refresh_token": "r" }).to_string();
        assert_eq!(
            refresh_outcome(200, &ok),
            RefreshOutcome::Renewed {
                access_token: "a".to_string(),
                refresh_token: Some("r".to_string()),
            }
        );
        // Keycloak refuses a dead refresh token with 400 invalid_grant.
        assert_eq!(refresh_outcome(400, "{}"), RefreshOutcome::Refused);
        assert_eq!(refresh_outcome(401, "{}"), RefreshOutcome::Refused);
        assert_eq!(refresh_outcome(403, "{}"), RefreshOutcome::Refused);
        // A malformed 200 is not a renewal either.
        assert_eq!(refresh_outcome(200, "{}"), RefreshOutcome::Refused);
        // A transport error or a 5xx keeps the refresh token for a later attempt.
        assert_eq!(refresh_outcome(0, ""), RefreshOutcome::Unavailable);
        assert_eq!(refresh_outcome(503, ""), RefreshOutcome::Unavailable);
        assert_eq!(refresh_outcome(429, ""), RefreshOutcome::Unavailable);
    }

    #[test]
    fn boot_resumes_only_in_oidc_without_callback_or_memory_token_and_with_stored_refresh() {
        assert!(should_resume("oidc", false, false, "refresh-1"));
        assert!(!should_resume("oidc", true, false, "refresh-1"));
        assert!(!should_resume("oidc", false, true, "refresh-1"));
        assert!(!should_resume("oidc", false, false, ""));
        assert!(!should_resume("dev", false, false, "refresh-1"));
        assert!(!should_resume("none", false, false, "refresh-1"));
    }

    #[test]
    fn a_stale_workspace_is_the_two_tenant_header_refusals_only() {
        assert!(stale_tenant(&problem(403, "active_tenant_not_permitted")));
        assert!(stale_tenant(&problem(400, "active_tenant_invalid")));
        assert!(!stale_tenant(&problem(400, "active_tenant_required")));
        assert!(!stale_tenant(&problem(403, "forbidden")));
        assert!(!stale_tenant(&problem(401, "unauthorized")));
        assert!(tenant_required(&problem(400, "active_tenant_required")));
        assert!(!tenant_required(&problem(
            403,
            "active_tenant_not_permitted"
        )));
    }

    #[test]
    fn zero_memberships_is_no_workspace_not_a_choice_and_not_signed_in() {
        assert_eq!(tenant_state(None, &[]), TenantState::NoWorkspace);
        // Even a stray active tenant cannot make an empty membership list ready.
        assert_eq!(tenant_state(Some("t-1"), &[]), TenantState::NoWorkspace);

        let one = vec![tenant::Membership {
            id: "t-1".to_string(),
            slug: "nonagentic".to_string(),
            ..Default::default()
        }];
        assert_eq!(tenant_state(None, &one), TenantState::Ready);

        let two = vec![
            tenant::Membership {
                id: "t-1".to_string(),
                ..Default::default()
            },
            tenant::Membership {
                id: "t-2".to_string(),
                ..Default::default()
            },
        ];
        assert_eq!(tenant_state(None, &two), TenantState::TenantRequired);
        assert_eq!(tenant_state(Some("t-2"), &two), TenantState::Ready);
    }

    #[test]
    fn a_reopened_stream_renews_again_at_the_next_expiry_but_not_immediately() {
        // First expiry: the live stream may renew once and reconnect.
        let (renew, auth) = StreamAuth::Live.on_unauthorized();
        assert!(renew);
        assert_eq!(auth, StreamAuth::Retried);
        // A 401 before the reopened stream delivers any chunk ends the session (no loop).
        assert_eq!(auth.on_unauthorized(), (false, StreamAuth::Retried));
        // Once the reopened stream delivers a chunk it is live again...
        let auth = auth.on_chunk();
        assert_eq!(auth, StreamAuth::Live);
        // ...so the NEXT 300 s expiry renews again instead of ending the session.
        let (renew, auth) = auth.on_unauthorized();
        assert!(renew);
        assert_eq!(auth, StreamAuth::Retried);
        // And after another healthy chunk, a third episode is allowed too.
        let (renew, _) = auth.on_chunk().on_unauthorized();
        assert!(renew);
    }

    #[test]
    fn the_storage_keys_name_session_scoped_values_never_the_access_token() {
        assert_eq!(REFRESH_KEY, "conveyor.walk.oidc.refresh");
        assert_eq!(TENANT_KEY, "conveyor.walk.tenant");
        assert!(!REFRESH_KEY.contains("access"));
        assert!(EXPIRED_NOTICE.to_lowercase().contains("expired"));
    }
}
