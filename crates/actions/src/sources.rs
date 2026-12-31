//! The integration credentials a transport supplies to a compiled handler.
//!
//! A compiled handler runs with a database transaction and a [`crate::invoke::HandlerCtx`]; it
//! has no HTTP configuration of its own. #1480's close path must resolve a recorded CI run and a
//! merge ancestry against GitHub, so the transport supplies the same read token the HTTP issue
//! and record routes already use.
//!
//! This mirrors [`crate::build::BuildIdentity`] (#1317): the serving process parses `Config`
//! once, and the value reaches the handler through the invocation boundary — never a mutable
//! process-environment read inside a handler.
//!
//! **Unset is `None`, never a guess.** An action that needs the token refuses rather than calling
//! GitHub anonymously; a deployment that did not set `GITHUB_READ_TOKEN` says so.
//!
//! The token is `Option<String>` here because this crate cannot depend on the API's `Secret`; the
//! API exposes it exactly where it builds this value. [`std::fmt::Debug`] redacts it, because
//! `HandlerCtx` derives `Debug` and is printed by diagnostics.

/// The integration credentials a transport supplies to a compiled handler.
#[derive(Clone)]
pub struct IntegrationSources {
    /// `GITHUB_READ_TOKEN` — a read-only GitHub credential: a raw token or the JSON App credential,
    /// so a handler builds its client with `GitHub::with_credential`. `None` when the
    /// deployment did not set one, or set an empty value.
    pub github_read_token: Option<String>,
    /// `CONVEYOR_GITHUB_API_BASE` — the GitHub API base; the tests point it at a stub.
    pub github_api_base: String,
    /// `CONVEYOR_LEAD_RETENTION_APPLY` — whether the held-enquiry retention job may delete
    /// (#4618). Off unless deliberately set truthy; the Sales screen reads it to decide whether
    /// the notice carries a deletion date, and the sweep uses it to decide whether to delete.
    pub lead_retention_apply: bool,
}

impl IntegrationSources {
    /// The public GitHub API.
    pub const DEFAULT_GITHUB_API: &'static str = "https://api.github.com";

    /// Read the two variables through `get`.
    ///
    /// A lookup rather than a direct `std::env::var` so the parse can be tested without mutating
    /// the process environment, which every test in the binary shares.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        let api = get("CONVEYOR_GITHUB_API_BASE")
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| Self::DEFAULT_GITHUB_API.to_owned());
        Self {
            github_read_token: get("GITHUB_READ_TOKEN").filter(|value| !value.trim().is_empty()),
            github_api_base: api.trim().trim_end_matches('/').to_owned(),
            lead_retention_apply: crate::lead_held::parse_retention_apply(
                get(crate::lead_held::RETENTION_APPLY_ENV).as_deref(),
            ),
        }
    }

    /// The process's own environment. Every transport that is not the HTTP `Config` uses this,
    /// exactly as [`crate::build::BuildIdentity::from_env`] does.
    pub fn from_env() -> Self {
        Self::from_lookup(|key| std::env::var(key).ok())
    }
}

impl Default for IntegrationSources {
    fn default() -> Self {
        Self {
            github_read_token: None,
            github_api_base: Self::DEFAULT_GITHUB_API.to_owned(),
            lead_retention_apply: false,
        }
    }
}

impl std::fmt::Debug for IntegrationSources {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IntegrationSources")
            .field(
                "github_read_token",
                &self.github_read_token.as_ref().map(|_| "<redacted>"),
            )
            .field("github_api_base", &self.github_api_base)
            .field("lead_retention_apply", &self.lead_retention_apply)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamped_lookup_supplies_both_values() {
        let sources = IntegrationSources::from_lookup(|key| match key {
            "GITHUB_READ_TOKEN" => Some("ghp_read_token".into()),
            "CONVEYOR_GITHUB_API_BASE" => Some("http://127.0.0.1:9/".into()),
            _ => None,
        });
        assert_eq!(sources.github_read_token.as_deref(), Some("ghp_read_token"));
        assert_eq!(sources.github_api_base, "http://127.0.0.1:9");
    }

    #[test]
    fn an_unset_token_is_none_not_a_default() {
        let sources = IntegrationSources::from_lookup(|_| None);
        assert_eq!(sources.github_read_token, None);
        assert_eq!(
            sources.github_api_base,
            IntegrationSources::DEFAULT_GITHUB_API
        );
    }

    #[test]
    fn the_retention_switch_defaults_off_and_follows_the_variable() {
        assert!(
            !IntegrationSources::from_lookup(|_| None).lead_retention_apply,
            "off unless set"
        );
        assert!(
            IntegrationSources::from_lookup(|key| match key {
                "CONVEYOR_LEAD_RETENTION_APPLY" => Some("1".into()),
                _ => None,
            })
            .lead_retention_apply
        );
        assert!(
            !IntegrationSources::from_lookup(|key| match key {
                "CONVEYOR_LEAD_RETENTION_APPLY" => Some("0".into()),
                _ => None,
            })
            .lead_retention_apply
        );
    }

    #[test]
    fn an_empty_token_is_none() {
        let sources = IntegrationSources::from_lookup(|key| match key {
            "GITHUB_READ_TOKEN" => Some("   ".into()),
            _ => None,
        });
        assert_eq!(sources.github_read_token, None);
    }

    #[test]
    fn the_debug_impl_redacts_the_token() {
        let sources = IntegrationSources {
            github_read_token: Some("ghp_secret_token_value".into()),
            github_api_base: IntegrationSources::DEFAULT_GITHUB_API.into(),
            lead_retention_apply: false,
        };
        let debug = format!("{sources:?}");
        assert!(!debug.contains("ghp_secret_token_value"), "{debug}");
        assert!(debug.contains("<redacted>"), "{debug}");
    }
}
