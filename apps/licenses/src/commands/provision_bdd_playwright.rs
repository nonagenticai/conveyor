//! `provision-bdd-playwright`: idempotent licence provisioning for the `bdd_playwright` licence.
//!
//! Port of the gitops `bdd-playwright-licence` Job's ConfigMap script (`provision.py`) and its
//! `scripts/provision_tenant_bundle.py --tenant 01a1ff14-338d-7293-93ea-28e5e17ac4b0 --bundle
//! bdd-playwright --plan standard --apply` child, run against the post-0007 licences schema
//! (migration `0007_byo_mode_contract_drop.sql` dropped `tenants.byo_mode`, so the archived
//! Python ORM no longer selects against this database).
//!
//! What it ensures (each step SELECT-before-INSERT or an idempotent helper):
//!
//! | row | value |
//! |---|---|
//! | tenant | `01a1ff14-338d-7293-93ea-28e5e17ac4b0` name `netcare`, kind `customer`, owner `platform` |
//! | app | `bdd_playwright`, audience `platform`, issuer `platform` |
//! | plan | `standard` on that app: 1M quota + 1B tokens/month, 600 rpm / burst 60 |
//! | bundle | `bdd-playwright` (ensurer `platform`) containing that app |
//! | licence | tenant-level licence for `(netcare, bdd_playwright)` on the bundle, via the shared
//!   `db::bundle_ensure_apply::plan_and_apply_with` decision/write path |
//!
//! The archived script returned the `provision_tenant_bundle.py` child's exit code; this command
//! keeps those codes (0 ok, 1 bundle not found/empty, 2 bad input/other, 3 refused or lost race,
//! 4 tenant not found/archived, 6 unmetered insert, 7 both 3 and 6). It never mints a token.

use std::fmt::Write as _;

use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::billing::metering::MeteringProvisioner;
use crate::db::bundle_ensure::{AppAction, EnsureError, EnsureErrorCode, EnsurePlan};
use crate::db::bundle_ensure_apply::plan_and_apply_with;
use crate::db::catalogue_plans::NewPlan;
use crate::db::tenants_crud::EnsureTenant;
use crate::db::{bundles, catalogue_apps, catalogue_plans, tenants_crud};

/// `TENANT_ID` in the reference script.
pub const TENANT_ID: Uuid = Uuid::from_u128(0x01a1_ff14_338d_7293_93ea_28e5_e17a_c4b0);
pub const TENANT_NAME: &str = "netcare";
pub const TENANT_KIND: &str = "customer";
pub const OWNER: &str = "platform";
pub const APP_KEY: &str = "bdd_playwright";
pub const APP_NAME: &str = "BDD Playwright";
pub const APP_DESCRIPTION: &str =
    "Gherkin + playwright-bdd test-suite generation (nonagenticai/bdd_playwright_service)";
pub const APP_AUDIENCE: &str = "platform";
pub const PLAN_CODE: &str = "standard";
pub const PLAN_NAME: &str = "Standard";
pub const PLAN_DESCRIPTION: &str = "Default per-tenant plan for the bdd_playwright package.";
pub const QUOTA_MONTHLY: i32 = 1_000_000;
pub const TOKEN_BUDGET_MONTHLY: i32 = 1_000_000_000;
pub const RATE_LIMIT_RPM: i32 = 600;
pub const RATE_LIMIT_BURST: i32 = 60;
pub const BUNDLE_KEY: &str = "bdd-playwright";
pub const BUNDLE_NAME: &str = "BDD Playwright";
pub const BUNDLE_DESCRIPTION: &str = "Per-tenant licence bundle for bdd_playwright";
/// `provisioned_by` recorded on every licence INSERTED by the ensure (the reference's literal).
pub const PROVISIONED_BY: &str = "provision_tenant_bundle.py";
/// `granted_by` on every `tenant_app_grant` row the ensure writes (the reference's default).
pub const GRANTED_BY: &str = "bundle_ensure";

const EXIT_OK: i32 = 0;
const EXIT_BAD_BUNDLE: i32 = 1;
const EXIT_USAGE: i32 = 2;
const EXIT_REFUSED: i32 = 3;
const EXIT_BAD_TENANT: i32 = 4;
const EXIT_METERING_PENDING: i32 = 6;
const EXIT_REFUSED_AND_METERING_PENDING: i32 = 7;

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

/// `final_exit`: one exit code that reports BOTH conditions; neither masks the other.
fn final_exit(refused_or_lost: bool, unmetered: bool) -> i32 {
    if refused_or_lost && unmetered {
        EXIT_REFUSED_AND_METERING_PENDING
    } else if refused_or_lost {
        EXIT_REFUSED
    } else if unmetered {
        EXIT_METERING_PENDING
    } else {
        EXIT_OK
    }
}

/// The reference's `_print_table` row width over every app's plan/action/plan/licence/subject.
fn render_plan(ep: &EnsurePlan, tenant_name: &str, stdout: &mut String, stderr: &mut String) {
    let _ = writeln!(
        stdout,
        "=== APPLY: tenant {} ({}) <- bundle '{}' ===",
        ep.tenant_id, tenant_name, ep.bundle_key
    );
    let _ = writeln!(
        stdout,
        "tenant_bundle : {}",
        if ep.holds { "exists" } else { "INSERT" }
    );
    let _ = writeln!(
        stdout,
        "apps          : {} (plan preference for inserts: {})",
        ep.apps.len(),
        ep.plans.join(",")
    );
    if let Some(currency) = &ep.budget_currency {
        let _ = writeln!(
            stdout,
            "budget        : {currency} money tenant — quota only, no token budget"
        );
    }
    if ep.token_budget_override.is_some() || ep.quota_override.is_some() {
        let _ = writeln!(
            stdout,
            "overrides     : token_budget={} quota={} (INSERTED licences only)",
            py_opt(ep.token_budget_override),
            py_opt(ep.quota_override)
        );
    }

    let mut w_app = "app".len();
    let mut w_sub = "subject".len();
    let mut w_plan = "plan".len();
    for p in &ep.apps {
        w_app = w_app.max(p.app_key.chars().count());
        w_sub = w_sub.max(p.subject.chars().count());
        w_plan = w_plan.max(p.plan_code.chars().count());
    }
    let _ = writeln!(
        stdout,
        "{:<w_app$}  {:<7}  {:<w_plan$}  {:<36}  {:<w_sub$}  note",
        "app", "action", "plan", "license_id", "subject"
    );
    for p in &ep.apps {
        let plan_cell = if p.plan_code.is_empty() {
            "-"
        } else {
            p.plan_code.as_str()
        };
        let licence_cell = p
            .license_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "-".to_owned());
        let subject_cell = if p.subject.is_empty() {
            "-"
        } else {
            p.subject.as_str()
        };
        let _ = writeln!(
            stdout,
            "{:<w_app$}  {:<7}  {:<w_plan$}  {:<36}  {:<w_sub$}  {}",
            p.app_key,
            p.action.as_str(),
            plan_cell,
            licence_cell,
            subject_cell,
            p.note
        );
        for candidate in &p.candidates {
            let _ = writeln!(stdout, "{:<w_app$}    candidate: {}", "", candidate);
        }
    }
    let mut exists = 0usize;
    let mut adopt = 0usize;
    let mut insert = 0usize;
    for p in &ep.apps {
        match p.action {
            AppAction::Exists => exists += 1,
            AppAction::Adopt => adopt += 1,
            AppAction::Insert => insert += 1,
            AppAction::Refuse => {}
        }
    }
    let refused = ep.refused();
    let _ = writeln!(
        stdout,
        "summary       : exists={exists} adopt={adopt} insert={insert} REFUSE={}",
        refused.len()
    );
    if !refused.is_empty() {
        let items: Vec<String> = refused
            .iter()
            .map(|p| format!("{} ({})", p.app_key, p.note))
            .collect();
        let _ = writeln!(
            stderr,
            "REFUSED (nothing written for these): {}",
            items.join(", ")
        );
    }

    // The reference's logger lines (stderr) for the apps `apply` inserted/adopted.
    for p in &ep.apps {
        match p.action {
            AppAction::Adopt => {
                let _ = writeln!(
                    stderr,
                    "INFO provision_tenant_bundle | adopted: tenant={} app={} license={}",
                    ep.tenant_id,
                    p.app_key,
                    p.license_id
                        .map(|id| id.to_string())
                        .unwrap_or_else(|| "None".to_owned())
                );
            }
            AppAction::Insert => {
                let licence = p
                    .license_id
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "None".to_owned());
                let _ = writeln!(
                    stderr,
                    "INFO provision_tenant_bundle | inserted: tenant={} app={} license={}",
                    ep.tenant_id, p.app_key, licence
                );
                if p.metering_pending.is_empty() {
                    let _ = writeln!(
                        stderr,
                        "INFO provision_tenant_bundle | metered: tenant={} app={} license={}",
                        ep.tenant_id, p.app_key, licence
                    );
                }
            }
            AppAction::Exists | AppAction::Refuse => {}
        }
    }
    if !ep.unmetered.is_empty() {
        let _ = writeln!(
            stderr,
            "METERING NOT PROVISIONED (licence created, metering_provisioned_at NULL): {}. \
             The daily licenses-metering-reconcile CronJob repairs these; to repair now: \
             kubectl -n licenses create job --from=cronjob/licenses-metering-reconcile \
             metering-reconcile-manual-$(date +%s)",
            ep.unmetered.join("; ")
        );
    }
    if !ep.lost_race.is_empty() {
        let _ = writeln!(
            stderr,
            "ERROR: adoption lost a race (licence re-bundled concurrently): {}. Re-run.",
            ep.lost_race.join(", ")
        );
    } else {
        let _ = writeln!(stdout, "APPLIED.");
    }
}

fn py_opt(value: Option<i32>) -> String {
    value.map_or_else(|| "None".to_owned(), |n| n.to_string())
}

/// The testable core: run the command against an existing pool. Never panics; the verdict is the
/// returned [`Outcome`].
pub async fn run(pool: &PgPool, meter: Option<&MeteringProvisioner>) -> Outcome {
    let mut stdout = String::new();
    let mut stderr = String::new();

    // 1. tenant `netcare`
    let tenant = match tenants_crud::ensure_tenant(
        pool,
        &EnsureTenant {
            id: TENANT_ID,
            name: TENANT_NAME,
            keycloak_realm: None,
            kind: Some(TENANT_KIND),
            cost_centre: None,
            budget_currency: None,
            owner_key: OWNER,
        },
    )
    .await
    {
        Ok(tenant) => tenant,
        Err(error) => {
            return Outcome::fail(
                EXIT_USAGE,
                stdout,
                format!("ERROR: cannot ensure tenant {TENANT_ID}: {error}\n"),
            );
        }
    };
    let _ = writeln!(
        stdout,
        "tenant: {} {} kind={}",
        tenant.id, tenant.name, tenant.kind
    );

    // 2. app `bdd_playwright`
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
                        EXIT_USAGE,
                        stdout,
                        format!("ERROR: cannot create app '{APP_KEY}': {error}\n"),
                    );
                }
            }
        }
        Err(error) => {
            return Outcome::fail(
                EXIT_USAGE,
                stdout,
                format!("ERROR: cannot read app '{APP_KEY}': {error}\n"),
            );
        }
    };
    let _ = writeln!(
        stdout,
        "app: {} {} {}",
        if app_created { "created" } else { "exists" },
        app.key,
        app.id
    );

    // 3. plan `standard` on that app
    let existing_plan: Result<Option<Uuid>, sqlx::Error> = sqlx::query_scalar(
        "SELECT id FROM plan WHERE app_id = $1 AND code = $2 AND region_id IS NULL",
    )
    .bind(app.id)
    .bind(PLAN_CODE)
    .fetch_optional(pool)
    .await;
    let plan_created = match existing_plan {
        Ok(Some(_)) => false,
        Ok(None) => {
            match catalogue_plans::create_plan(
                pool,
                &NewPlan {
                    app_id: app.id,
                    code: PLAN_CODE.to_owned(),
                    name: PLAN_NAME.to_owned(),
                    description: Some(PLAN_DESCRIPTION.to_owned()),
                    region_id: None,
                    duration_days: None,
                    rate_limit_rpm: Some(RATE_LIMIT_RPM),
                    rate_limit_burst: Some(RATE_LIMIT_BURST),
                    quota_monthly: Some(QUOTA_MONTHLY),
                    token_budget_monthly: Some(TOKEN_BUDGET_MONTHLY),
                    entitlements: Vec::new(),
                },
            )
            .await
            {
                Ok(_) => true,
                Err(error) => {
                    return Outcome::fail(
                        EXIT_USAGE,
                        stdout,
                        format!("ERROR: cannot create plan '{PLAN_CODE}': {error}\n"),
                    );
                }
            }
        }
        Err(error) => {
            return Outcome::fail(
                EXIT_USAGE,
                stdout,
                format!("ERROR: cannot read plan '{PLAN_CODE}': {error}\n"),
            );
        }
    };
    let _ = writeln!(
        stdout,
        "plan: {} {}",
        if plan_created { "created" } else { "exists" },
        PLAN_CODE
    );

    // 4. bundle `bdd-playwright`
    let (bundle, bundle_created) = match bundles::get_bundle_by_key(pool, BUNDLE_KEY).await {
        Ok(Some(bundle)) => (bundle, false),
        Ok(None) => {
            let ensurers = [OWNER.to_owned()];
            match bundles::create_bundle(
                pool,
                BUNDLE_KEY,
                BUNDLE_NAME,
                Some(BUNDLE_DESCRIPTION),
                &ensurers,
            )
            .await
            {
                Ok(bundle) => (bundle, true),
                Err(error) => {
                    return Outcome::fail(
                        EXIT_USAGE,
                        stdout,
                        format!("ERROR: cannot create bundle '{BUNDLE_KEY}': {error}\n"),
                    );
                }
            }
        }
        Err(error) => {
            return Outcome::fail(
                EXIT_USAGE,
                stdout,
                format!("ERROR: cannot read bundle '{BUNDLE_KEY}': {error}\n"),
            );
        }
    };
    let _ = writeln!(
        stdout,
        "bundle: {} {} {}",
        if bundle_created { "created" } else { "exists" },
        bundle.key,
        bundle.id
    );

    // 5. bundle_app link
    let bundle_app_inserted = match bundles::ensure_bundle_app(pool, bundle.id, app.id).await {
        Ok(inserted) => inserted,
        Err(error) => {
            return Outcome::fail(
                EXIT_USAGE,
                stdout,
                format!("ERROR: cannot ensure bundle app: {error}\n"),
            );
        }
    };
    let _ = writeln!(
        stdout,
        "bundle_app: {}",
        if bundle_app_inserted {
            "inserted"
        } else {
            "exists"
        }
    );

    // 6. the provision_tenant_bundle --apply child
    let plans = [PLAN_CODE.to_owned()];
    let ep = match plan_and_apply_with(
        pool,
        TENANT_ID,
        BUNDLE_KEY,
        &plans,
        None,
        true,
        None,
        PROVISIONED_BY,
        GRANTED_BY,
        meter,
    )
    .await
    {
        Ok(ep) => ep,
        Err(EnsureError::Refused { code, message }) => {
            let (exit_code, line) = match code {
                EnsureErrorCode::TenantNotFound => (
                    EXIT_BAD_TENANT,
                    format!("ERROR: tenant {TENANT_ID} is not in tenants. Nothing was written.\n"),
                ),
                EnsureErrorCode::TenantArchived => (
                    EXIT_BAD_TENANT,
                    format!("ERROR: tenant {TENANT_ID} is ARCHIVED. Nothing was written.\n"),
                ),
                EnsureErrorCode::BundleNotFound => (
                    EXIT_BAD_BUNDLE,
                    format!("ERROR: bundle '{BUNDLE_KEY}' not found or revoked.\n"),
                ),
                EnsureErrorCode::BundleEmpty => (
                    EXIT_BAD_BUNDLE,
                    format!("ERROR: bundle '{BUNDLE_KEY}' has no apps.\n"),
                ),
                _ => (
                    EXIT_USAGE,
                    format!("ERROR: {message}. Nothing was written.\n"),
                ),
            };
            return Outcome::fail(exit_code, stdout, line);
        }
        Err(error) => {
            return Outcome::fail(
                EXIT_USAGE,
                stdout,
                format!("ERROR: {error}. Nothing was written.\n"),
            );
        }
    };

    render_plan(&ep, &tenant.name, &mut stdout, &mut stderr);
    let refused_or_lost = !ep.refused().is_empty() || !ep.lost_race.is_empty();
    let unmetered = !ep.unmetered.is_empty();
    let rc = final_exit(refused_or_lost, unmetered);
    let _ = writeln!(stdout, "provision_tenant_bundle rc={rc}");

    // 7. the active licences of (netcare, bdd_playwright)
    match bundles::list_tenant_app_licences(pool, TENANT_ID, app.id, Utc::now()).await {
        Ok(rows) => {
            for licence in rows {
                let _ = writeln!(
                    stdout,
                    "licence: {} status={} bundle_id={}",
                    licence.id,
                    licence.status,
                    licence
                        .bundle_id
                        .map(|id| id.to_string())
                        .unwrap_or_else(|| "None".to_owned())
                );
            }
        }
        Err(error) => {
            let _ = writeln!(stderr, "ERROR: database read failed: {error}");
            return Outcome {
                code: EXIT_USAGE,
                stdout,
                stderr,
            };
        }
    }

    Outcome {
        code: rc,
        stdout,
        stderr,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_exit_reports_both_conditions_without_masking_either() {
        assert_eq!(final_exit(false, false), 0);
        assert_eq!(final_exit(true, false), 3);
        assert_eq!(final_exit(false, true), 6);
        assert_eq!(final_exit(true, true), 7);
    }

    #[test]
    fn tenant_id_is_the_netcare_uuid_the_reference_script_uses() {
        assert_eq!(
            TENANT_ID.to_string(),
            "01a1ff14-338d-7293-93ea-28e5e17ac4b0"
        );
    }
}
