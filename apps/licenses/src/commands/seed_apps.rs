//! `seed-apps`: declare the app rows a rebuilt licences database needs.
//!
//! The Rust cutover reuses the live database and carries no boot seed, so `migrate` on a fresh
//! database produces the schema with **no rows at all**. The absorbed Python service closed that
//! gap with `scripts/seed_apps.py`, re-run on every release and after a DR restore; this command
//! is its Rust replacement, deliberately narrow: it declares the app rows this service's own
//! consumers need, idempotently, and never overwrites an operator's row.
//!
//! The write path is the authoritative one — the same `db::catalogue_apps::create_app` that
//! `POST /apps` (`catalogue_apps::create_app`) takes — so the seed and the route cannot drift:
//!
//! | row | declared because |
//! |---|---|
//! | `tenant_owner` | `app_issuer.owner_key` is a RESTRICT FK; the issuer must exist |
//! | `app` | the key a mint/check names |
//! | `plan` | `bundle_ensure` refuses an app with no plan (`no_plan`) |
//! | `app_issuer` | an app with no issuer cannot have a licence minted or revoked (migration 050) |
//!
//! NOT declared here: the `api_client` credential of whatever service calls the mint. That is the
//! caller's identity, not the app declaration, and it is a separate (pre-existing) rebuild gap
//! for every app — this unit adds the `conveyor` app, not the whole ownership reference.

use serde_json::json;
use sqlx::PgPool;

use super::RunOutcome;
use crate::db::{self, catalogue_apps, catalogue_plans, catalogue_plans::NewPlan};

/// The event name in every payload (the CronJob commands' contract: one JSON line on stdout).
const EVENT: &str = "seed_apps";
const EXIT_OK: i32 = 0;
const EXIT_FAILURE: i32 = 2;
const DATABASE_URL_REQUIRED: &str =
    "DATABASE_URL is required (it lives in the licenses-env Secret)";
const SEED_FAILED: &str = "the seed could not complete; see the traceback on stderr";

/// A `tenant_owner` row the declared apps' issuers reference. `ON CONFLICT DO NOTHING` only.
const OWNERS: [(&str, &str); 1] = [("agent", "Agent")];

/// One app declaration, in the shape the reference's migrations used for `agent` (070) and the
/// strata apps (067/078): app + standard plan + issuer, all insert-if-absent.
struct AppSpec {
    key: &'static str,
    name: &'static str,
    description: &'static str,
    audience: &'static str,
    /// `tenant_owner` keys allowed to mint/revoke this app's licences.
    issuers: &'static [&'static str],
    plan: PlanSpec,
}

struct PlanSpec {
    code: &'static str,
    name: &'static str,
    description: &'static str,
    rate_limit_rpm: i32,
    rate_limit_burst: i32,
    /// `None` = perpetual, the reference's default.
    duration_days: Option<i32>,
    quota_monthly: i32,
    token_budget_monthly: i32,
}

const APPS: [AppSpec; 3] = [
    // conveyor — its own licensed surface, and the key its own session channel mints against.
    // conveyor serves licensed action invocations at `/api/actions/{name}/invocations`
    // (`RequireLicence` in `crates/api/src/extract.rs`), and `APP_KEY` defaults to "conveyor"
    // (`crates/api/src/config.rs`); a rebuilt database had no `app` row for it, so a mint with
    // `app=conveyor` failed. The FR owner was retired (2026-12-17); the surviving `agent` owner
    // already issues the live conveyor app's licences.
    AppSpec {
        key: "conveyor",
        name: "Conveyor",
        description: "Conveyor — per-tenant licence gating its licensed action invocations \
                      (/api/actions/{name}/invocations) and its own session channel.",
        audience: "human",
        issuers: &["agent"],
        plan: PlanSpec {
            code: "standard",
            name: "Standard",
            description: "Default per-tenant plan for Conveyor.",
            rate_limit_rpm: 600,
            rate_limit_burst: 60,
            duration_days: None,
            quota_monthly: 1_000_000,
            token_budget_monthly: 50_000_000,
        },
    },
    // strata-rag — the retrieval app whose bundle tokens conveyor mints for the strata RAG row.
    AppSpec {
        key: "strata-rag",
        name: "Strata RAG",
        description: "Strata RAG — per-tenant retrieval and knowledge licensing for the strata-rag \
                      service.",
        audience: "platform",
        issuers: &["agent"],
        plan: PlanSpec {
            code: "standard",
            name: "Standard",
            description: "Default per-tenant plan for Strata RAG.",
            rate_limit_rpm: 600,
            rate_limit_burst: 60,
            duration_days: None,
            quota_monthly: 1_000_000,
            token_budget_monthly: 50_000_000,
        },
    },
    // strata-ingest — the ingest app whose bundle tokens conveyor mints for the strata_ingest row.
    AppSpec {
        key: "strata-ingest",
        name: "Strata Ingest",
        description: "Strata Ingest — per-tenant document and source ingestion licensing for the \
                      strata-ingest service.",
        audience: "platform",
        issuers: &["agent"],
        plan: PlanSpec {
            code: "standard",
            name: "Standard",
            description: "Default per-tenant plan for Strata Ingest.",
            rate_limit_rpm: 600,
            rate_limit_burst: 60,
            duration_days: None,
            quota_monthly: 1_000_000,
            token_budget_monthly: 50_000_000,
        },
    },
];

/// What one seed run did. Every field is also in the printed JSON line.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    /// Apps this run created (0 on a re-run; the app already existed).
    pub created: usize,
    /// Apps that already existed, left untouched.
    pub existing: usize,
    /// Standard plans created this run.
    pub plans_created: usize,
    /// `app_issuer` rows created this run.
    pub issuers_created: usize,
}

/// The command as an operator runs it: `DATABASE_URL` from the process environment.
pub async fn run(database_url: Option<String>) -> RunOutcome {
    let Some(url) = database_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_owned)
    else {
        eprintln!("seed-apps: refusing to run: {DATABASE_URL_REQUIRED}");
        return failure(DATABASE_URL_REQUIRED);
    };
    let pool = match db::connect(&url, 2).await {
        Ok(pool) => pool,
        Err(error) => {
            eprintln!("seed-apps: cannot connect: {error}");
            return failure(SEED_FAILED);
        }
    };
    let outcome = match seed_pool(&pool).await {
        Ok(summary) => RunOutcome {
            code: EXIT_OK,
            payload: json!({
                "event": EVENT,
                "apps": summary.created + summary.existing,
                "existing": summary.existing,
                "plans_created": summary.plans_created,
                "issuers_created": summary.issuers_created,
            }),
        },
        Err(error) => {
            eprintln!("seed-apps: {SEED_FAILED}: {error}");
            failure(SEED_FAILED)
        }
    };
    pool.close().await;
    outcome
}

/// The testable core: seed the declared apps through an existing pool.
///
/// Idempotent by SELECT-then-INSERT / `ON CONFLICT DO NOTHING`, exactly like the reference's
/// `seed_apps.py`: a second run reports `created: 0` and writes nothing.
pub async fn seed_pool(pool: &PgPool) -> Result<Summary, sqlx::Error> {
    let mut summary = Summary::default();

    // The issuer FK is RESTRICT, so the owner must exist before `app_issuer` can name it.
    for (key, display_name) in OWNERS {
        sqlx::query(
            "INSERT INTO tenant_owner (key, display_name) VALUES ($1, $2)
             ON CONFLICT (key) DO NOTHING",
        )
        .bind(key)
        .bind(display_name)
        .execute(pool)
        .await?;
    }

    for spec in &APPS {
        // `create_app` writes the app AND its `app_issuer` rows in one transaction (the same
        // function `POST /apps` takes), so the reconciliation loop below runs only for an app
        // that already existed and may predate an issuer (live `conveyor` was one: migration 090).
        let (app_id, just_created) = match catalogue_apps::get_app_by_key(pool, spec.key).await? {
            Some(existing) => (existing.id, false),
            None => {
                let issuers: Vec<String> =
                    spec.issuers.iter().map(|key| (*key).to_owned()).collect();
                let created = catalogue_apps::create_app(
                    pool,
                    spec.key,
                    spec.name,
                    Some(spec.description),
                    spec.audience,
                    &issuers,
                )
                .await?;
                (created.id, true)
            }
        };
        if just_created {
            summary.created += 1;
            summary.issuers_created += spec.issuers.len();
        } else {
            summary.existing += 1;
        }

        // `plan` is unique on (app_id, code, region) with region NULL normalised; a perpetual
        // global plan is the only one this seed ever declares.
        let plan_exists: Option<uuid::Uuid> = sqlx::query_scalar(
            "SELECT id FROM plan WHERE app_id = $1 AND code = $2 AND region_id IS NULL",
        )
        .bind(app_id)
        .bind(spec.plan.code)
        .fetch_optional(pool)
        .await?;
        if plan_exists.is_none() {
            catalogue_plans::create_plan(
                pool,
                &NewPlan {
                    app_id,
                    code: spec.plan.code.to_owned(),
                    name: spec.plan.name.to_owned(),
                    description: Some(spec.plan.description.to_owned()),
                    region_id: None,
                    duration_days: spec.plan.duration_days,
                    rate_limit_rpm: Some(spec.plan.rate_limit_rpm),
                    rate_limit_burst: Some(spec.plan.rate_limit_burst),
                    quota_monthly: Some(spec.plan.quota_monthly),
                    token_budget_monthly: Some(spec.plan.token_budget_monthly),
                    entitlements: Vec::new(),
                },
            )
            .await?;
            summary.plans_created += 1;
        }

        if !just_created {
            for issuer in spec.issuers {
                let inserted = sqlx::query(
                    "INSERT INTO app_issuer (app_id, owner_key) VALUES ($1, $2)
                     ON CONFLICT (app_id, owner_key) DO NOTHING",
                )
                .bind(app_id)
                .bind(issuer)
                .execute(pool)
                .await?
                .rows_affected();
                summary.issuers_created += usize::try_from(inserted).unwrap_or(0);
            }
        }
    }

    Ok(summary)
}

fn failure(error: &str) -> RunOutcome {
    RunOutcome {
        code: EXIT_FAILURE,
        payload: json!({ "event": EVENT, "error": error }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conveyor_is_declared_with_an_issuer_whose_owner_row_is_declared() {
        let conveyor = APPS
            .iter()
            .find(|app| app.key == "conveyor")
            .expect("the conveyor app is declared");
        assert!(
            !conveyor.issuers.is_empty(),
            "an app needs an issuer (migration 050)"
        );
        // The `app_issuer.owner_key` RESTRICT FK needs a `tenant_owner` row for every issuer.
        for issuer in conveyor.issuers {
            assert!(
                OWNERS.iter().any(|(key, _)| key == issuer),
                "issuer {issuer} has no declared tenant_owner row"
            );
        }
        assert_eq!(conveyor.audience, "human");
        assert_eq!(conveyor.plan.code, "standard");
    }

    /// @verify=TSF2.6.1 — the seed declares `strata-rag` and `strata-ingest` beside `conveyor`.
    #[test]
    fn seed_declares_the_strata_apps() {
        for key in ["conveyor", "strata-rag", "strata-ingest"] {
            let app = APPS
                .iter()
                .find(|app| app.key == key)
                .unwrap_or_else(|| panic!("the seed declares {key}"));
            assert!(
                !app.issuers.is_empty(),
                "{key} needs an issuer (migration 050)"
            );
            for issuer in app.issuers {
                assert!(
                    OWNERS.iter().any(|(owner, _)| owner == issuer),
                    "{key} issuer {issuer} has no declared tenant_owner row"
                );
            }
            assert_eq!(app.plan.code, "standard");
        }
    }
}
