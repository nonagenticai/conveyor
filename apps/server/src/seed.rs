//! `migrate --dev-seed` / `migrate --seed`: a thin facade over [`conveyor_store::seed`].
//!
//! The statements live in `conveyor_store::seed` because `store` is the only crate that
//! speaks SQL (CONTRACT §1). This module keeps the call site (`seed::dev(&pool)`, and
//! `seed::seed_catalogue(...)` for the full catalogue import) and the fixture constants in the
//! binary, where the CLI and its tests already import them.

pub use conveyor_store::seed::{
    CatalogueExport, DEV_TENANTS, DEV_USERS, SeedError, catalogue_export, seed_catalogue,
};
pub use conveyor_store::seed_benchmark::seed_benchmark;
pub use conveyor_store::seed_organisation::{
    AHTAPOL_HTA_PROFILE_KEY, BUSINESS_RESEARCH_PROFILE_KEY, CS_RESEARCH_PROFILE_KEY,
    LEGAL_RESEARCH_PROFILE_KEY, LegalProfileCounts, OrganisationCounts, RESEARCH_CONSUMERS,
    RESEARCH_PROFILE_KEYS, ResearchActivationCounts, ResearchConsumerSpec, ResearchProfileSeedSpec,
    ahtapol_hta_profile_definition, business_research_profile_definition,
    cs_research_profile_definition, legal_research_profile_definition, research_consumer_spec,
    research_profile_seed_spec, seed_legal_research_profile, seed_organisation,
    seed_research_activation, seed_research_organisation, seed_research_profile,
    seed_research_profiles,
};
pub use conveyor_store::seed_programme::{ProgrammeCounts, seed_programme};
pub use conveyor_store::test_tenant::{
    TestTenantCounts, TestTenantError, register_test_tenant, served_aliases,
};

use conveyor_domain::TenantId;
use sqlx::PgPool;
use uuid::Uuid;

/// Insert the development tenants, users, memberships and licence rows.
///
/// The **full** runtime process catalogue (`seed/processes/**`, S13/D29) hangs off the 17 capabilities,
/// which `migrate --seed` imports (`seed_catalogue`). It is therefore applied by `migrate` AFTER
/// `--seed` (`main.rs`), never here: a `--dev-seed`-only run has one fixture capability
/// (`project_management`, seeded by `seed::catalogue`) and must not try the 280 against it.
///
/// Refused by the caller unless `APP_ENV` is an explicit development/test value.
pub async fn dev(pool: &PgPool) -> Result<(), SeedError> {
    conveyor_store::seed::dev(pool).await
}

/// Apply the **default process catalogue** (`seed/processes/**`) to one tenant or to every
/// active one.
///
/// It runs after `seed_catalogue` because every process agent hangs off a `capability` row that
/// import creates; a tenant with no capabilities gets the loader's typed `MissingCapability`
/// naming the code, never a silent skip. Idempotent: a second run creates nothing.
pub async fn seed_process_catalogue(
    pool: &PgPool,
    tenant_slug: Option<&str>,
) -> Result<Vec<(String, conveyor_store::process_seed::SeedCounts)>, SeedError> {
    let targets: Vec<(Uuid, String)> = match tenant_slug {
        Some(slug) => {
            let id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = $1")
                .bind(slug)
                .fetch_optional(pool)
                .await?;
            let id = id.ok_or_else(|| SeedError::UnknownTenant(slug.to_owned()))?;
            vec![(id, slug.to_owned())]
        }
        None => {
            let mut out = Vec::new();
            for tenant in conveyor_store::tenants::active_ids(pool).await? {
                let slug: Option<String> =
                    sqlx::query_scalar("SELECT slug FROM tenant WHERE id = $1")
                        .bind(tenant.as_uuid())
                        .fetch_optional(pool)
                        .await?;
                let slug = slug.ok_or(SeedError::Missing("tenant", "active tenant re-read"))?;
                out.push((tenant.as_uuid(), slug));
            }
            out
        }
    };
    let mut results = Vec::with_capacity(targets.len());
    for (id, slug) in targets {
        // One store helper installs the vocabulary, the prompt catalogue and the default
        // process catalogue (#2692), so `migrate --process-catalogue`, `admin install` and the
        // HTTP provisioning routes converge on the same tenant facts.
        let tenant = TenantId::from_uuid(id)?;
        let counts = conveyor_store::seed::install_tenant_catalogue(pool, tenant).await?;
        results.push((slug, counts));
    }
    Ok(results)
}

/// Reconcile one named tenant's published seed workflows and processes with the runtime
/// catalogue (`seed/processes/**`, resolved by `conveyor_store::process_seed::catalogue_dir`).
///
/// Explicit operator action (`migrate --reconcile-process-catalogue --tenant <slug>`); never runs
/// automatically. Installs missing rows like [`seed_process_catalogue`], publishes one new version
/// for a workflow or process whose seed-owned definition differs from the published one (retiring
/// the prior version), leaves unchanged keys untouched, and is idempotent on a second run.
///
/// ⚠️ Intentional destructive seed-owned overwrite: a tenant edit to a seed key is
/// indistinguishable from a stale seed, so reconcile replaces it with the seed definition and does
/// not preserve tenant customization of seed keys.
pub async fn reconcile_process_catalogue(
    pool: &PgPool,
    tenant_slug: &str,
) -> Result<conveyor_store::process_seed::SeedCounts, SeedError> {
    let id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = $1")
        .bind(tenant_slug)
        .fetch_optional(pool)
        .await?;
    let id = id.ok_or_else(|| SeedError::UnknownTenant(tenant_slug.to_owned()))?;
    let tenant = TenantId::from_uuid(id)?;
    seed_catalogue(pool, Some(tenant_slug)).await?;
    conveyor_store::process_seed::reconcile_all(pool, tenant)
        .await
        .map_err(|error| SeedError::ProcessReconcile(error.to_string()))
}

/// Rewrite a named tenant's agents that name unserved model aliases to `local-llm`.
///
/// Explicit operator action (`migrate --reconcile-agent-models --tenant <slug>`); never runs
/// automatically. Returns the number of agent rows rewritten.
pub async fn reconcile_agent_models(pool: &PgPool, tenant_slug: &str) -> Result<u64, SeedError> {
    let id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = $1")
        .bind(tenant_slug)
        .fetch_optional(pool)
        .await?;
    let id = id.ok_or_else(|| SeedError::UnknownTenant(tenant_slug.to_owned()))?;
    let tenant = TenantId::from_uuid(id)?;
    let served = served_aliases().map_err(|error| SeedError::Reconcile(error.to_string()))?;
    conveyor_store::process_seed::reconcile_agent_models(pool, tenant, &served, "local-llm")
        .await
        .map_err(|error| SeedError::Reconcile(error.to_string()))
}
