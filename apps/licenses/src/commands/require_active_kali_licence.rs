//! `require-active-kali-licence`: fail closed BEFORE the reconcile mint can print a raw token.
//!
//! Port of the archived `nonagenticai/licenses@ceee414` helper `require_active_kali_licence.py`
//! (carried in the gitops `kali-licence-provision-script` ConfigMap), run against the post-0007
//! licences schema.
//!
//! The gitops `kali-licence-provision` Job is recreated by Flux on every reconcile. If the active
//! kali licence is missing, lapsed or revoked, `provision-service-token` would create a fresh
//! licence and PRINT THE RAW TOKEN to pod stdout, which anyone who can read pod logs can see.
//! This guard refuses (exit 1, writes nothing) in that case; the normal path prints the active
//! licence line and lets `provision-service-token` take its idempotent `(unchanged)` path.
//!
//! The lookup reuses [`crate::db::user_licenses::find_active_license`] — the same predicate and
//! the same lazy expire of stale rows the archived `models.find_active_license` runs — with the
//! deterministic service tenant `uuid5(SERVICE_TENANT_NS, "svc-kali-mcp")` that
//! `provision-service-token` derives for the same subject.
//!
//! Exit codes: 0 active licence present / 1 refused (no active licence) or DB failure / 2 missing
//! `DATABASE_URL`.

use std::fmt::Write as _;

use sqlx::PgPool;

use super::provision_service_token::default_tenant_id;
use crate::db::{catalogue_apps, user_licenses};

pub const APP_KEY: &str = "kali";
/// The service identity slug (`subject.keycloak_sub`) the kali bearer is minted for.
pub const SUBJECT: &str = "svc-kali-mcp";
/// The archived script's refusal text, verbatim.
pub const REFUSAL_MESSAGE: &str = "ERROR: no active 'kali' licence for subject 'svc-kali-mcp' -- \
refusing to auto-mint a token from the reconcile Job (the raw token would be written to pod \
logs). No token was minted and no licence was created. Mint or rotate deliberately with an \
explicit operator run of scripts/provision_service_token.py (--plan kali-mcp, and --rotate for \
an existing licence), then store the token securely.";

const EXIT_OK: i32 = 0;
const EXIT_REFUSED: i32 = 1;

/// A command's verdict: exit code plus the stdout/stderr text the binary prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// The testable core: run the guard against an existing pool. Never panics; the verdict is the
/// returned [`Outcome`].
pub async fn run(pool: &PgPool) -> Outcome {
    let app = match catalogue_apps::get_app_by_key(pool, APP_KEY).await {
        Ok(app) => app,
        Err(error) => {
            return Outcome {
                code: EXIT_REFUSED,
                stdout: String::new(),
                stderr: format!("ERROR: cannot read app '{APP_KEY}': {error}\n"),
            };
        }
    };
    let subject = match user_licenses::subject_by_keycloak_sub(pool, SUBJECT).await {
        Ok(subject) => subject,
        Err(error) => {
            return Outcome {
                code: EXIT_REFUSED,
                stdout: String::new(),
                stderr: format!("ERROR: cannot read subject '{SUBJECT}': {error}\n"),
            };
        }
    };

    let licence = match (app, subject) {
        (Some(app), Some(subject)) => {
            match user_licenses::find_active_license(
                pool,
                default_tenant_id(SUBJECT),
                app.id,
                subject.id,
            )
            .await
            {
                Ok(licence) => licence,
                Err(error) => {
                    return Outcome {
                        code: EXIT_REFUSED,
                        stdout: String::new(),
                        stderr: format!("ERROR: cannot read the active kali licence: {error}\n"),
                    };
                }
            }
        }
        _ => None,
    };

    match licence {
        Some(licence) => {
            let mut stdout = String::new();
            let _ = writeln!(
                stdout,
                "active kali licence present ({}); proceeding with idempotent check",
                licence.id
            );
            Outcome {
                code: EXIT_OK,
                stdout,
                stderr: String::new(),
            }
        }
        None => Outcome {
            code: EXIT_REFUSED,
            stdout: String::new(),
            stderr: format!("{REFUSAL_MESSAGE}\n"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusal_message_is_the_archived_scripts_text() {
        assert!(
            REFUSAL_MESSAGE.starts_with(
                "ERROR: no active 'kali' licence for subject 'svc-kali-mcp' -- refusing"
            )
        );
        assert!(REFUSAL_MESSAGE.contains("No token was minted and no licence was created."));
        assert!(
            REFUSAL_MESSAGE.contains("(--plan kali-mcp, and --rotate for an existing licence)")
        );
    }

    #[test]
    fn subject_is_the_kali_mcp_service_identity() {
        assert_eq!(APP_KEY, "kali");
        assert_eq!(SUBJECT, "svc-kali-mcp");
    }
}
