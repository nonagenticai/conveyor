//! `ensure-kali-app`: ensure the `kali` app row and its dedicated `kali-mcp` plan exist.
//!
//! Port of the archived `nonagenticai/licenses@ceee414` helper `ensure_kali_app.py` (carried in
//! the gitops `kali-licence-provision-script` ConfigMap), run against the post-0007 licences
//! schema (migration `0007_byo_mode_contract_drop.sql` dropped the retired columns the archived
//! Python ORM still maps).
//!
//! Why the app row and the plan exist at all: the Kali MCP gateway is licence-gated at the
//! istio gateway and `create_license()` needs an app id; the plan is the dedicated 120 rpm ceiling
//! the gateway rate limiter keys on plan code, with NULL quota and token budget (unlimited,
//! migration 017 — internal tool, not metered).
//!
//! The write paths are the catalogue routes' own helpers — the same
//! [`crate::db::catalogue_apps::create_app`] and [`crate::db::catalogue_plans::create_plan`]
//! `POST /apps` and `POST /plans` take — so the ensure and the routes cannot drift. Both steps are
//! SELECT-before-INSERT: a re-run writes nothing and reports the existing rows.
//!
//! Output is the archived script's plain-text lines (the gitops Job reads them as the audit
//! trail), not the JSON-line contract of the CronJob commands: exit 0 ok / 1 DB failure / 2
//! missing `DATABASE_URL`.

use std::fmt::Write as _;

use sqlx::PgPool;
use uuid::Uuid;

use crate::db::catalogue_plans::NewPlan;
use crate::db::{catalogue_apps, catalogue_plans};

/// The app key the gate and `provision-service-token --app-key kali` name.
pub const APP_KEY: &str = "kali";
pub const APP_NAME: &str = "Kali MCP";
// The archived script's description names the internal gateway hostname; the public-repo scrub
// (scripts/ci/no-private-refs.sh) forbids publishing it, so the wording says "the Kali MCP
// gateway" instead. The live row already exists and is read by key, never overwritten.
pub const APP_DESCRIPTION: &str = "Kali Linux MCP server (nmap, gobuster, nikto, sqlmap, hydra, \
john) for authorised pentest work - the bearer that gates the Kali MCP gateway in the strato \
cluster.";
pub const APP_AUDIENCE: &str = "automation";
/// The `tenant_owner` key allowed to mint/revoke this app's licences.
pub const OWNER: &str = "platform";
/// The dedicated plan code the gateway rate limiter maps to 120 rpm.
pub const PLAN_CODE: &str = "kali-mcp";
pub const PLAN_NAME: &str = "Kali MCP (rate-limited)";
pub const PLAN_DESCRIPTION: &str = "Dedicated 120 rpm plan for the Kali MCP bearer. The \
gateway rate limiter keys its descriptor on plan.code (services/ratelimit/configmap.yaml), so \
this distinct code carries the kali-specific ceiling without changing the shared `perpetual` \
code. NULL quota and token budget mean unlimited (migration 017): internal tool, not metered.";
pub const RATE_LIMIT_RPM: i32 = 120;
pub const RATE_LIMIT_BURST: i32 = 10;

const EXIT_OK: i32 = 0;
const EXIT_FAILURE: i32 = 1;

/// A command's verdict: exit code plus the stdout/stderr text the binary prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Outcome {
    fn fail(code: i32, stdout: String, stderr: String) -> Self {
        Self {
            code,
            stdout,
            stderr,
        }
    }
}

/// The testable core: run the command against an existing pool. Never panics; the verdict is the
/// returned [`Outcome`].
pub async fn run(pool: &PgPool) -> Outcome {
    let mut stdout = String::new();

    // 1. app `kali`
    let (app, app_created) = match catalogue_apps::get_app_by_key(pool, APP_KEY).await {
        Ok(Some(app)) => (app, false),
        Ok(None) => {
            let issuers = [OWNER.to_owned()];
            match catalogue_apps::create_app(
                pool,
                APP_KEY,
                APP_NAME,
                Some(APP_DESCRIPTION),
                APP_AUDIENCE,
                &issuers,
            )
            .await
            {
                Ok(app) => (app, true),
                Err(error) => {
                    return Outcome::fail(
                        EXIT_FAILURE,
                        stdout,
                        format!("ERROR: cannot create app '{APP_KEY}': {error}\n"),
                    );
                }
            }
        }
        Err(error) => {
            return Outcome::fail(
                EXIT_FAILURE,
                stdout,
                format!("ERROR: cannot read app '{APP_KEY}': {error}\n"),
            );
        }
    };
    if app_created {
        let _ = writeln!(stdout, "created app '{APP_KEY}' ({})", app.id);
    } else {
        let _ = writeln!(
            stdout,
            "app '{APP_KEY}' already exists ({}); nothing to do",
            app.id
        );
    }

    // 2. plan `kali/kali-mcp` (default region: region_id IS NULL)
    let existing: Result<Option<Uuid>, sqlx::Error> = sqlx::query_scalar(
        "SELECT id FROM plan WHERE app_id = $1 AND code = $2 AND region_id IS NULL",
    )
    .bind(app.id)
    .bind(PLAN_CODE)
    .fetch_optional(pool)
    .await;
    match existing {
        Ok(Some(plan_id)) => {
            let _ = writeln!(
                stdout,
                "plan {APP_KEY}/{PLAN_CODE} already exists ({plan_id}); nothing to do"
            );
        }
        Ok(None) => {
            let plan = NewPlan {
                app_id: app.id,
                code: PLAN_CODE.to_owned(),
                name: PLAN_NAME.to_owned(),
                description: Some(PLAN_DESCRIPTION.to_owned()),
                region_id: None,
                duration_days: None,
                rate_limit_rpm: Some(RATE_LIMIT_RPM),
                rate_limit_burst: Some(RATE_LIMIT_BURST),
                quota_monthly: None,
                token_budget_monthly: None,
                entitlements: Vec::new(),
            };
            match catalogue_plans::create_plan(pool, &plan).await {
                Ok(row) => {
                    let _ = writeln!(stdout, "created plan {APP_KEY}/{PLAN_CODE} ({})", row.id);
                }
                Err(error) => {
                    return Outcome::fail(
                        EXIT_FAILURE,
                        stdout,
                        format!("ERROR: cannot create plan {APP_KEY}/{PLAN_CODE}: {error}\n"),
                    );
                }
            }
        }
        Err(error) => {
            return Outcome::fail(
                EXIT_FAILURE,
                stdout,
                format!("ERROR: cannot read plan {APP_KEY}/{PLAN_CODE}: {error}\n"),
            );
        }
    }

    Outcome {
        code: EXIT_OK,
        stdout,
        stderr: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_values_match_the_configmap_script() {
        assert_eq!(APP_KEY, "kali");
        assert_eq!(APP_AUDIENCE, "automation");
        assert_eq!(OWNER, "platform");
        assert_eq!(PLAN_CODE, "kali-mcp");
        assert_eq!(RATE_LIMIT_RPM, 120);
        assert_eq!(RATE_LIMIT_BURST, 10);
        assert!(APP_DESCRIPTION.ends_with("strato cluster."));
        assert!(PLAN_DESCRIPTION.contains("NULL quota and token budget mean unlimited"));
    }
}
