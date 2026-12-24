//! `provision-service-token`: Rust replacement for the archived Python
//! `scripts/provision_service_token.py` (nonagenticai/licenses@ceee414), run against the
//! post-0007 licences schema (migration `0007_byo_mode_contract_drop.sql` dropped
//! `tenants.byo_mode`, so the archived Python ORM no longer selects against this database).
//!
//! The script's observable contract is kept: the same flags, the same deterministic service
//! tenant (`uuid5(6f0d1e2a-3b4c-5d6e-7f80-91a2b3c4d5e6, subject)`), the same exit codes
//! (0 success / 1 not found or refused rotation / 2 bad input / 3 duplicate (tenant, app)),
//! the same idempotent no-op on an existing active licence, `--rotate` through
//! `regenerate_token_for_license`, `--register-only`, and the `--grant-owner` grants written
//! through the same `tenant_app_grant` path the PUT route uses.
//!
//! Output is the script's human-readable lines, not the JSON-line contract of the CronJob
//! commands: the gitops Jobs read the `token           : <raw>` line (and kali's shell filter
//! redacts it), so the identity block and its field spacing are part of the interface.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use clap::Args as ClapArgs;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::db;
use crate::db::bundle_apply_rows::{NewLicence, create_or_get_subject};
use crate::db::licence_tokens::{
    LongLivedRegistration, create_token, regenerate_token_for_license,
};
use crate::db::tenants_crud::{EnsureTenant, TenantWriteError, ensure_tenant};

/// The event name in the script's log lines and the `provisioned_by` metadata stamp.
pub const PROVISIONED_BY: &str = "provision_service_token.py";
/// The `granted_by` recorded on every `tenant_app_grant` row this command writes.
pub const GRANTED_BY: &str = "provision_service_token.py";
pub const DEFAULT_APP_KEY: &str = "kag";
pub const DEFAULT_PLAN_CODE: &str = "perpetual";
pub const DEFAULT_REALM: &str = "service";
pub const DEFAULT_LONG_LIVED_REASON: &str = "service identity token minted by \
provision_service_token.py; perpetual pending the service-token lifecycle decision \
(licenses#244, 2026-12-01)";
/// The stable namespace so a per-service tenant is deterministic across re-runs
/// (`_SERVICE_TENANT_NS` in the reference).
pub const SERVICE_TENANT_NS: Uuid = Uuid::from_u128(0x6f0d_1e2a_3b4c_5d6e_7f80_91a2_b3c4_d5e6);

const EXIT_OK: i32 = 0;
const EXIT_NOT_FOUND: i32 = 1;
const EXIT_BAD_INPUT: i32 = 2;
const EXIT_DUPLICATE: i32 = 3;

/// The command as an operator (or a Job) runs it.
#[derive(Debug, Clone, ClapArgs)]
pub struct Args {
    /// Service identity slug (keycloak_sub), e.g. svc-ingestion-graph. Idempotent by this value.
    #[arg(long)]
    pub subject: String,
    /// App key to bind the licence to (default: kag).
    #[arg(long, default_value = "kag")]
    pub app_key: String,
    /// Plan code (default: perpetual).
    #[arg(long, default_value = "perpetual")]
    pub plan: String,
    /// keycloak_realm metadata for the subject (default: service).
    #[arg(long, default_value = "service")]
    pub realm: String,
    /// Service's own tenant UUID (default: deterministic uuid5 of --subject). Not the data tenant.
    #[arg(long)]
    pub tenant_id: Option<String>,
    /// Owner recorded in the long-lived token register (default: the --subject service itself).
    #[arg(long)]
    pub owner: Option<String>,
    /// Reason recorded in the long-lived token register.
    #[arg(
        long = "long-lived-reason",
        default_value = "service identity token minted by provision_service_token.py; perpetual pending the service-token lifecycle decision (licenses#244, 2026-12-01)"
    )]
    pub long_lived_reason: String,
    /// Rotate: revoke every live token on the existing licence and mint a replacement in one
    /// transaction.
    #[arg(long)]
    pub rotate: bool,
    /// Permit minting into a tenant that already holds an active licence for this app under a
    /// different subject.
    #[arg(long = "allow-shared-tenant")]
    pub allow_shared_tenant: bool,
    /// Register the kind='service' tenant ONLY: no subject, no licence, no token.
    #[arg(long = "register-only")]
    pub register_only: bool,
    /// Owning app (tenant_owner key) a NEW tenant is registered under.
    #[arg(long = "tenant-owner")]
    pub tenant_owner: String,
    /// Repeatable. After registering the tenant, grant this OTHER owning app access to it.
    #[arg(long = "grant-owner")]
    pub grant_owner: Vec<String>,
}

/// A command's verdict: exit code plus the stdout/stderr text the binary prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Outcome {
    fn ok(stdout: String) -> Self {
        Self {
            code: EXIT_OK,
            stdout,
            stderr: String::new(),
        }
    }

    fn fail(code: i32, stderr: impl Into<String>) -> Self {
        Self {
            code,
            stdout: String::new(),
            stderr: stderr.into(),
        }
    }
}

/// One active licence row for the duplicate guard and the register-only report.
#[derive(Debug, Clone, sqlx::FromRow)]
struct ActiveLicence {
    id: Uuid,
    subject_id: Uuid,
}

/// The script's deterministic service tenant for `subject`.
pub fn default_tenant_id(subject: &str) -> Uuid {
    Uuid::new_v5(&SERVICE_TENANT_NS, subject.as_bytes())
}

/// The testable core: run the command against an existing pool. Never panics; the verdict is
/// the returned [`Outcome`].
pub async fn run(pool: &PgPool, args: &Args) -> Outcome {
    if args.register_only && (args.rotate || args.allow_shared_tenant) {
        return Outcome::fail(
            EXIT_BAD_INPUT,
            "ERROR: --register-only mints nothing, so --rotate / --allow-shared-tenant have \
             nothing to act on. Drop them.\n",
        );
    }

    let tenant_id = match args.tenant_id.as_deref() {
        Some(raw) => match raw.parse::<Uuid>() {
            Ok(id) => id,
            Err(_) => {
                return Outcome::fail(
                    EXIT_BAD_INPUT,
                    format!("ERROR: --tenant-id {raw:?} is not a UUID.\n"),
                );
            }
        },
        None => default_tenant_id(&args.subject),
    };

    let app = match db::catalogue_apps::get_app_by_key(pool, &args.app_key).await {
        Ok(Some(app)) => app,
        Ok(None) => {
            return Outcome::fail(
                EXIT_NOT_FOUND,
                format!("ERROR: app '{}' not found. Seed it first.\n", args.app_key),
            );
        }
        Err(error) => {
            return Outcome::fail(
                EXIT_NOT_FOUND,
                format!("ERROR: database read failed: {error}\n"),
            );
        }
    };

    let grant_owners: Vec<String> = dedup(&args.grant_owner);
    let mut unknown: Vec<String> = Vec::new();
    for owner in &grant_owners {
        match db::catalogue_apps::owner_exists(pool, owner).await {
            Ok(true) => {}
            Ok(false) => unknown.push(owner.clone()),
            Err(error) => {
                return Outcome::fail(
                    EXIT_NOT_FOUND,
                    format!("ERROR: database read failed: {error}\n"),
                );
            }
        }
    }
    if !unknown.is_empty() {
        return Outcome::fail(
            EXIT_BAD_INPUT,
            format!(
                "ERROR: --grant-owner {}: not a tenant_owner key. Nothing was written.\n",
                unknown.join(", ")
            ),
        );
    }

    if args.register_only {
        return register_only(pool, tenant_id, &app.id, args, &grant_owners).await;
    }

    let plans = match db::catalogue_apps::list_plans(pool, app.id, false).await {
        Ok(plans) => plans,
        Err(error) => {
            return Outcome::fail(
                EXIT_NOT_FOUND,
                format!("ERROR: database read failed: {error}\n"),
            );
        }
    };
    let Some(plan) = plans
        .iter()
        .find(|plan| plan.code.as_str() == args.plan.as_str())
    else {
        let mut available: Vec<String> = plans.iter().map(|plan| plan.code.clone()).collect();
        available.sort();
        available.dedup();
        let codes = if available.is_empty() {
            "(none)".to_owned()
        } else {
            available.join(", ")
        };
        return Outcome::fail(
            EXIT_NOT_FOUND,
            format!(
                "ERROR: plan '{}/{}' not found. Available codes: {codes}. Pass one via --plan.\n",
                args.app_key, args.plan
            ),
        );
    };

    let subject = match create_or_get_subject(pool, &args.subject, &args.realm).await {
        Ok(subject) => subject,
        Err(error) => {
            return Outcome::fail(
                EXIT_NOT_FOUND,
                format!(
                    "ERROR: cannot register subject '{}': {error}\n",
                    args.subject
                ),
            );
        }
    };

    let tenant = match ensure_tenant(
        pool,
        &EnsureTenant {
            id: tenant_id,
            name: &args.subject,
            keycloak_realm: Some(&args.realm),
            kind: Some("service"),
            cost_centre: None,
            budget_currency: None,
            owner_key: &args.tenant_owner,
        },
    )
    .await
    {
        Ok(tenant) => tenant,
        Err(error) => {
            return Outcome::fail(
                EXIT_NOT_FOUND,
                format!("ERROR: cannot register service tenant {tenant_id}: {error}\n"),
            );
        }
    };

    let existing =
        match db::user_licenses::find_active_license(pool, tenant_id, app.id, subject).await {
            Ok(existing) => existing,
            Err(error) => {
                return Outcome::fail(
                    EXIT_NOT_FOUND,
                    format!("ERROR: database read failed: {error}\n"),
                );
            }
        };

    if let Some(existing) = existing.as_ref()
        && !args.rotate
    {
        let mut stdout = String::new();
        if let Err(failure) = apply_grants(
            pool,
            tenant.id,
            &tenant.owner_key,
            &grant_owners,
            &mut stdout,
        )
        .await
        {
            return Outcome::fail(EXIT_NOT_FOUND, failure);
        }
        stdout.push('\n');
        stdout.push_str("=== service identity (existing) ===\n");
        let _ = writeln!(stdout, "subject         : {}", args.subject);
        let _ = writeln!(
            stdout,
            "subject_id      : {subject}   <-- ALLOWLIST KEY (GRAPH_ADAPTER_ONBEHALF_SUBJECTS / KAG_GRAPH_ONBEHALF_SUBJECTS)"
        );
        let _ = writeln!(stdout, "tenant_id       : {tenant_id}");
        let _ = writeln!(stdout, "license_id      : {}", existing.id);
        let _ = writeln!(
            stdout,
            "token           : (unchanged — use --rotate to mint a new one)"
        );
        return Outcome::ok(stdout);
    }

    if existing.is_none() && !args.allow_shared_tenant {
        let others = match active_licences_for(pool, tenant_id, app.id).await {
            Ok(rows) => rows
                .into_iter()
                .filter(|row| row.subject_id != subject)
                .collect::<Vec<_>>(),
            Err(error) => {
                return Outcome::fail(
                    EXIT_NOT_FOUND,
                    format!("ERROR: database read failed: {error}\n"),
                );
            }
        };
        if !others.is_empty() {
            let mut stderr = format!(
                "ERROR: tenant {tenant_id} already holds {} active '{}' license(s) under a \
                 different subject:\n",
                others.len(),
                args.app_key
            );
            for row in &others {
                let _ = writeln!(stderr, "  license={} subject_id={}", row.id, row.subject_id);
            }
            stderr.push_str(
                "Minting another would create a duplicate (tenant, app) pair, which billing \
                 attribution resolves to NOTHING -- every event for this tenant and app would be \
                 stored with a NULL license_id. Nothing was written.\nIf a second subject in this \
                 org is genuinely intended, re-run with --allow-shared-tenant.\n",
            );
            return Outcome::fail(EXIT_DUPLICATE, stderr);
        }
    }

    let (license_id, revoked_count, raw) = if let Some(existing) = existing.as_ref() {
        match regenerate_token_for_license(pool, existing.id).await {
            Ok((revoked, _token, raw)) => (existing.id, revoked, raw),
            Err(error) => {
                return Outcome::fail(
                    EXIT_NOT_FOUND,
                    format!("ERROR: cannot rotate license {}: {error}\n", existing.id),
                );
            }
        }
    } else {
        let license_id = match db::bundle_apply_rows::create_license(
            pool,
            NewLicence {
                subject_id: subject,
                app_id: app.id,
                plan_id: plan.id,
                tenant_id,
                bundle_id: None,
                is_dependency: false,
                token_budget_override: None,
                quota_override: None,
                metadata: json!({"provisioned_by": PROVISIONED_BY, "scope": "service"}),
            },
        )
        .await
        {
            Ok(id) => id,
            Err(error) => {
                return Outcome::fail(
                    EXIT_NOT_FOUND,
                    format!("ERROR: cannot create licence: {error}\n"),
                );
            }
        };
        let registration = LongLivedRegistration {
            owner: args.owner.clone().unwrap_or_else(|| args.subject.clone()),
            reason: args.long_lived_reason.clone(),
            implicit_client: None,
        };
        let raw = match create_token(pool, license_id, "internal", None, &[], Some(&registration))
            .await
        {
            Ok((_token, raw)) => raw,
            Err(error) => {
                return Outcome::fail(
                    EXIT_NOT_FOUND,
                    format!("ERROR: cannot mint token: {error}\n"),
                );
            }
        };
        (license_id, 0, raw)
    };

    let mut stdout = String::new();
    if let Err(failure) = apply_grants(
        pool,
        tenant.id,
        &tenant.owner_key,
        &grant_owners,
        &mut stdout,
    )
    .await
    {
        return Outcome::fail(EXIT_NOT_FOUND, failure);
    }
    stdout.push('\n');
    stdout.push_str("=== service identity (SAVE THE TOKEN — shown once) ===\n");
    let _ = writeln!(stdout, "subject         : {}", args.subject);
    let _ = writeln!(
        stdout,
        "subject_id      : {subject}   <-- ALLOWLIST KEY (GRAPH_ADAPTER_ONBEHALF_SUBJECTS / KAG_GRAPH_ONBEHALF_SUBJECTS)"
    );
    let _ = writeln!(stdout, "tenant_id       : {tenant_id}");
    let _ = writeln!(stdout, "license_id      : {license_id}");
    let _ = writeln!(
        stdout,
        "revoked previous: {revoked_count}   <-- old tokens killed by this rotation"
    );
    let _ = writeln!(stdout, "token           : {raw}");
    Outcome::ok(stdout)
}

fn dedup(values: &[String]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for value in values {
        if seen.insert(value.clone()) {
            out.push(value.clone());
        }
    }
    out
}

async fn active_licences_for(
    pool: &PgPool,
    tenant_id: Uuid,
    app_id: Uuid,
) -> Result<Vec<ActiveLicence>, sqlx::Error> {
    sqlx::query_as(
        "SELECT l.id, l.subject_id
           FROM license l
          WHERE l.tenant_id = $1
            AND l.app_id = $2
            AND l.status = 'active'
            AND (l.expires_at IS NULL OR l.expires_at > now())
          ORDER BY l.created_at DESC",
    )
    .bind(tenant_id)
    .bind(app_id)
    .fetch_all(pool)
    .await
}

async fn ensure_service_tenant(
    pool: &PgPool,
    tenant_id: Uuid,
    args: &Args,
) -> Result<db::tenants_crud::TenantRow, TenantWriteError> {
    ensure_tenant(
        pool,
        &EnsureTenant {
            id: tenant_id,
            name: &args.subject,
            keycloak_realm: Some(&args.realm),
            kind: Some("service"),
            cost_centre: None,
            budget_currency: None,
            owner_key: &args.tenant_owner,
        },
    )
    .await
}

/// `--register-only`: the tenant row (plus any `--grant-owner` grants) and nothing else.
async fn register_only(
    pool: &PgPool,
    tenant_id: Uuid,
    app_id: &Uuid,
    args: &Args,
    grant_owners: &[String],
) -> Outcome {
    let tenant = match ensure_service_tenant(pool, tenant_id, args).await {
        Ok(tenant) => tenant,
        Err(error) => {
            return Outcome::fail(
                EXIT_NOT_FOUND,
                format!("ERROR: cannot register service tenant {tenant_id}: {error}\n"),
            );
        }
    };
    let mut stdout = String::from("\n=== service tenant (registered; no licence minted) ===\n");
    let _ = writeln!(stdout, "tenant_id       : {tenant_id}");
    let _ = writeln!(stdout, "name            : {}", tenant.name);
    let _ = writeln!(stdout, "kind            : {}", tenant.kind);
    let mut stderr = String::new();
    if tenant.kind != "service" {
        let _ = writeln!(
            stderr,
            "WARNING: tenant {tenant_id} already existed with kind={:?}; ensure_tenant never \
             overwrites it.",
            tenant.kind
        );
    }

    let held = match active_licences_for(pool, tenant_id, *app_id).await {
        Ok(held) => held,
        Err(error) => {
            return Outcome::fail(
                EXIT_NOT_FOUND,
                format!("ERROR: database read failed: {error}\n"),
            );
        }
    };
    let own = match db::user_licenses::subject_by_keycloak_sub(pool, &args.subject).await {
        Ok(own) => own,
        Err(error) => {
            return Outcome::fail(
                EXIT_NOT_FOUND,
                format!("ERROR: database read failed: {error}\n"),
            );
        }
    };
    let mine: Vec<&ActiveLicence> = held
        .iter()
        .filter(|row| {
            own.as_ref()
                .is_some_and(|subject| subject.id == row.subject_id)
        })
        .collect();
    if !mine.is_empty() {
        let mut stderr = stderr;
        let _ = writeln!(
            stderr,
            "ERROR: tenant {tenant_id} already holds {} active '{}' license(s) under this \
             script's own subject '{}':",
            mine.len(),
            args.app_key,
            args.subject
        );
        for row in &mine {
            let _ = writeln!(stderr, "  license={} subject_id={}", row.id, row.subject_id);
        }
        stderr.push_str(
            "A consumer that mints its own licence here (e.g. commonpractice \
             ensurePlatformInference) would create a duplicate (tenant, app) pair, which billing \
             attribution resolves to NOTHING. Revoke these first, or use them instead of minting.\n",
        );
        return Outcome {
            code: EXIT_DUPLICATE,
            stdout: String::new(),
            stderr,
        };
    }

    if let Err(failure) = apply_grants(
        pool,
        tenant.id,
        &tenant.owner_key,
        grant_owners,
        &mut stdout,
    )
    .await
    {
        return Outcome {
            code: EXIT_NOT_FOUND,
            stdout: String::new(),
            stderr: failure,
        };
    }
    if !held.is_empty() {
        let _ = writeln!(
            stdout,
            "OK: tenant {tenant_id} already holds {} active '{}' license(s) under other \
             subject(s) -- the consumer has minted; nothing to do.",
            held.len(),
            args.app_key
        );
        for row in &held {
            let _ = writeln!(stdout, "  license={} subject_id={}", row.id, row.subject_id);
        }
    }
    Outcome {
        code: EXIT_OK,
        stdout,
        stderr,
    }
}

/// `--grant-owner`: `put_tenant_grant` per owner, exactly as the PUT route does.
async fn apply_grants(
    pool: &PgPool,
    tenant_id: Uuid,
    tenant_owner: &str,
    grant_owners: &[String],
    stdout: &mut String,
) -> Result<(), String> {
    for owner_key in grant_owners {
        if owner_key == tenant_owner {
            let _ = writeln!(
                stdout,
                "grant {owner_key:<10}: skipped (owns tenant {tenant_id}; needs no grant)"
            );
            continue;
        }
        match db::tenant_offerings::put_tenant_grant(pool, tenant_id, owner_key, GRANTED_BY).await {
            Ok((_grant, created)) => {
                let _ = writeln!(
                    stdout,
                    "grant {owner_key:<10}: {}",
                    if created { "created" } else { "already active" }
                );
            }
            Err(error) => {
                return Err(format!(
                    "ERROR: cannot grant owner {owner_key} on tenant {tenant_id}: {error}\n"
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_tenant_id_is_uuid5_of_the_service_namespace_and_subject() {
        // `uuid.uuid5(UUID("6f0d1e2a-3b4c-5d6e-7f80-91a2b3c4d5e6"), "svc-chat-bridge-laya")`
        // computed by Python's uuid module; the live chat-bridge-laya job minted tenant
        // 148f1713-9e8f-5499-993a-0a071478f606 with the same value.
        let expected = Uuid::parse_str("148f1713-9e8f-5499-993a-0a071478f606").unwrap();
        assert_eq!(default_tenant_id("svc-chat-bridge-laya"), expected);
    }
}
