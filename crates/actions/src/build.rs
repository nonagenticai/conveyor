//! The process's own build identity — the sha and time the running image was built from.
//!
//! The `Dockerfile` stamps `CONVEYOR_GIT_SHA` and `CONVEYOR_BUILD_TIME` into the image
//! environment (`Dockerfile:168-172`). `conveyor_api::Config` parses them once at startup for
//! the public design snapshot; this type is the same two facts for the action surface, so an
//! operator reading the runtime can name the code that is answering.
//!
//! **Unset is `None`, never a guess.** There is no default sha, no "unknown" string and no
//! fallback to the migration version: a process that was not built from a stamped image says so.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The build the answering process carries, exactly as the image environment states it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct BuildIdentity {
    /// `CONVEYOR_GIT_SHA` — the commit the image was built from; `None` when the image was not
    /// stamped with one.
    pub git_sha: Option<String>,
    /// `CONVEYOR_BUILD_TIME` — when the image was built (RFC 3339), verbatim; `None` when unset.
    pub build_time: Option<String>,
}

impl BuildIdentity {
    /// Read the two variables through `get`.
    ///
    /// A lookup rather than a direct `std::env::var` so the parse can be tested without
    /// mutating the process environment (which is shared by every test in the binary).
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            git_sha: get("CONVEYOR_GIT_SHA"),
            build_time: get("CONVEYOR_BUILD_TIME"),
        }
    }

    /// The process's own environment.
    pub fn from_env() -> Self {
        Self::from_lookup(|key| std::env::var(key).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamped_process_reports_both_values_verbatim() {
        let build = BuildIdentity::from_lookup(|key| match key {
            "CONVEYOR_GIT_SHA" => Some("abc123".into()),
            "CONVEYOR_BUILD_TIME" => Some("2026-12-03T00:00:00Z".into()),
            _ => None,
        });
        assert_eq!(build.git_sha.as_deref(), Some("abc123"));
        assert_eq!(build.build_time.as_deref(), Some("2026-12-03T00:00:00Z"));
    }

    #[test]
    fn an_unstamped_process_is_null_not_a_default() {
        let build = BuildIdentity::from_lookup(|_| None);
        assert_eq!(build.git_sha, None);
        assert_eq!(build.build_time, None);
    }
}
