//! The DB-registered test tenant (`conveyor-test`) loader (conveyor#2970).
//!
//! The fixture is a runtime JSON document (`fixtures/conveyor-test.json`), read with
//! [`std::fs::read_to_string`] — not compiled in with `include_dir!` or `include_str!`. Every
//! declared catalogue entry, capability, prompt, agent, SOP, process, endpoint and membership
//! becomes an ordinary database row for the fixture's tenant. After the fixture rows commit,
//! [`register_test_tenant`] installs the full runtime catalogue through
//! [`crate::seed::install_tenant_catalogue`] (the catalogue vocabulary, built-in prompts,
//! decision policies and the runtime `seed/processes` catalogue) so the test tenant carries the
//! same full set of rows a seeded tenant does. A second run is idempotent: it creates no new rows
//! and changes no existing ids.
//!
//! The tenant is keyed by the deterministic test-only id declared as `tenant.id` in the fixture.
//! If `tenant.slug` is already owned by a tenant whose id differs, registration refuses with
//! [`TestTenantError::SlugCollision`] without writing any row — it never attaches fixture rows or
//! membership to an unrelated existing tenant. If `tenant.id` is already owned by a tenant with
//! a different slug, registration refuses with [`TestTenantError::TenantIdCollision`].
//!
//! The served-model policy is the repository data document `seed/model-aliases.json`. The
//! fixture's declared `model_refs` and every agent's `model_ref` must be a subset of it, so a
//! test tenant cannot silently pin an unserved alias.
//!
//! Service endpoint entries are canonical v2 registrations (`llm_medium`, `decision_model`, ...)
//! with `provider`, `api_format` and `model`; the legacy aliases `inference` / `llm` / `laya` are
//! refused so the fixture cannot drift back to the pre-registry row shape.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use conveyor_domain::TenantId;
use serde::Deserialize;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::begin_scoped;
use crate::licence::DEFAULT_APP_KEY;
use crate::parent::{Parent, ensure_parent_tx};

/// Offline mirror of the estate router's served model aliases.
const MODEL_ALIASES: &str = include_str!("../../../seed/model-aliases.json");

/// Failures while loading or validating the test-tenant fixture.
#[derive(Debug, thiserror::Error)]
pub enum TestTenantError {
    /// The fixture file could not be read.
    #[error("test-tenant fixture io: {0}")]
    Io(#[from] std::io::Error),
    /// The fixture document is not valid JSON.
    #[error("test-tenant fixture json: {0}")]
    Json(#[from] serde_json::Error),
    /// The fixture document is valid JSON but fails a structural or policy rule.
    #[error("test-tenant fixture: {0}")]
    Invalid(String),
    /// The database refused a write.
    #[error("test-tenant database: {0}")]
    Database(#[from] sqlx::Error),
    /// A tenant id could not be constructed.
    #[error("test-tenant id: {0}")]
    Id(#[from] conveyor_domain::IdError),
    /// The fixture's slug is already owned by a tenant with a different id.
    #[error(
        "test-tenant slug collision: tenant {slug:?} exists with id {existing_id}, \
         expected fixture id {expected_id}"
    )]
    SlugCollision {
        /// The fixture's declared slug.
        slug: String,
        /// The id of the tenant that already owns the slug.
        existing_id: Uuid,
        /// The deterministic test-only id declared by the fixture.
        expected_id: Uuid,
    },
    /// The fixture's declared id is already owned by a tenant with a different slug.
    #[error(
        "test-tenant id collision: tenant id {expected_id} exists with slug {existing_slug:?}, \
         expected slug {expected_slug:?}"
    )]
    TenantIdCollision {
        /// The deterministic test-only id declared by the fixture.
        expected_id: Uuid,
        /// The slug declared by the fixture.
        expected_slug: String,
        /// The slug of the tenant that already owns the id.
        existing_slug: String,
    },
    /// A parent row was not visible in the tenant scope.
    #[error("test-tenant parent: {0}")]
    Parent(#[from] crate::parent::ParentError),
    /// The embedded model-alias policy document is malformed.
    #[error("model-aliases: {0}")]
    ModelAliases(String),
    /// The full runtime catalogue could not be installed for the test tenant.
    #[error("test-tenant catalogue: {0}")]
    Catalogue(String),
}

/// What one registration did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TestTenantCounts {
    /// Rows inserted by this run.
    pub created: u64,
    /// Rows already present and left untouched.
    pub existing: u64,
    /// Rows refreshed in place (licence freshness / endpoint settings).
    pub updated: u64,
    /// The fixture tenant's id.
    pub tenant_id: Uuid,
}

#[derive(Debug, Deserialize)]
struct AliasDocument {
    served: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Fixture {
    version: u32,
    tenant: TenantSpec,
    principal: PrincipalSpec,
    licence: LicenceSpec,
    #[serde(default)]
    model_refs: Vec<String>,
    #[serde(default)]
    service_endpoints: Vec<EndpointSpec>,
    #[serde(default)]
    capabilities: Vec<CapabilitySpec>,
    #[serde(default)]
    catalogue_entries: Vec<CatalogueEntrySpec>,
    #[serde(default)]
    card_types: Vec<CardTypeSpec>,
    #[serde(default)]
    prompts: Vec<PromptSpec>,
    #[serde(default)]
    agents: Vec<AgentSpec>,
    #[serde(default)]
    sops: Vec<SopSpec>,
    #[serde(default)]
    processes: Vec<ProcessSpec>,
}

#[derive(Debug, Deserialize)]
struct TenantSpec {
    id: String,
    slug: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct PrincipalSpec {
    subject: String,
    email: String,
    display_name: String,
    #[serde(default = "default_role")]
    role: String,
}

fn default_role() -> String {
    "admin".to_owned()
}

#[derive(Debug, Deserialize)]
struct LicenceSpec {
    #[serde(default = "default_app_key")]
    app_key: String,
    status: String,
}

fn default_app_key() -> String {
    DEFAULT_APP_KEY.to_owned()
}

#[derive(Debug, Deserialize)]
struct EndpointSpec {
    service: String,
    destination_url: String,
    #[serde(default)]
    provider: Option<String>,
    #[serde(default)]
    api_format: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    settings: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct CapabilitySpec {
    code: String,
    label: String,
    #[serde(default)]
    description: String,
    #[serde(default = "default_active")]
    status: String,
    #[serde(default = "empty_object")]
    meta: Value,
}

fn default_active() -> String {
    "active".to_owned()
}

fn empty_object() -> Value {
    serde_json::json!({})
}

#[derive(Debug, Deserialize)]
struct CatalogueEntrySpec {
    kind: String,
    code: String,
    label: String,
    #[serde(default = "empty_object")]
    meta: Value,
    #[serde(default)]
    sort: i32,
    #[serde(default = "default_true")]
    is_active: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
struct CardTypeSpec {
    code: String,
    label: String,
}

#[derive(Debug, Deserialize)]
struct PromptSpec {
    key: String,
    #[serde(default = "default_version")]
    version: i32,
    title: String,
    #[serde(default)]
    sections: Vec<PromptSectionSpec>,
}

fn default_version() -> i32 {
    1
}

#[derive(Debug, Deserialize)]
struct PromptSectionSpec {
    position: i32,
    source_kind: String,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    template: String,
}

#[derive(Debug, Deserialize)]
struct AgentSpec {
    key: String,
    capability: String,
    #[serde(default = "default_active")]
    status: String,
    model_ref: String,
    #[serde(default)]
    prompt_ref: Option<String>,
    #[serde(default = "default_process_agent")]
    role: String,
    #[serde(default)]
    process_key: Option<String>,
    #[serde(default)]
    allowed_actions: Vec<String>,
    #[serde(default = "default_max_iterations")]
    max_iterations: i32,
    #[serde(default = "default_timeout_secs")]
    timeout_secs: i32,
    #[serde(default = "empty_object")]
    params: Value,
}

fn default_process_agent() -> String {
    "process_agent".to_owned()
}

fn default_max_iterations() -> i32 {
    8
}

fn default_timeout_secs() -> i32 {
    300
}

#[derive(Debug, Deserialize)]
struct SopSpec {
    key: String,
    title: String,
    #[serde(default = "default_published")]
    status: String,
    #[serde(default = "empty_object")]
    definition_of_ready: Value,
    #[serde(default = "empty_object")]
    definition_of_done: Value,
    #[serde(default = "empty_array")]
    acceptance_criteria: Value,
    #[serde(default = "empty_object")]
    inspection: Value,
    #[serde(default = "empty_array")]
    outputs: Value,
}

fn default_published() -> String {
    "published".to_owned()
}

fn empty_array() -> Value {
    serde_json::json!([])
}

#[derive(Debug, Deserialize)]
struct ProcessSpec {
    key: String,
    title: String,
    #[serde(default = "default_published")]
    status: String,
    capability: String,
    #[serde(default)]
    steps: Vec<StepSpec>,
}

#[derive(Debug, Deserialize)]
struct StepSpec {
    position: i32,
    kind: String,
    actor: String,
    #[serde(default)]
    action: Option<String>,
    #[serde(default)]
    procedure: Option<String>,
    #[serde(default)]
    agent: Option<String>,
    #[serde(default)]
    capability: Option<String>,
    #[serde(default)]
    child_process_key: Option<String>,
}

/// The served aliases from `seed/model-aliases.json`.
pub fn served_aliases() -> Result<Vec<String>, TestTenantError> {
    let document: AliasDocument = serde_json::from_str(MODEL_ALIASES)
        .map_err(|error| TestTenantError::ModelAliases(error.to_string()))?;
    let mut aliases: Vec<String> = document
        .served
        .into_iter()
        .map(|alias| alias.trim().to_owned())
        .filter(|alias| !alias.is_empty())
        .collect();
    aliases.sort();
    aliases.dedup();
    if aliases.is_empty() {
        return Err(TestTenantError::ModelAliases(
            "seed/model-aliases.json names no served aliases".to_owned(),
        ));
    }
    Ok(aliases)
}

fn validate(fixture: &Fixture) -> Result<(), TestTenantError> {
    if fixture.version != 1 {
        return Err(TestTenantError::Invalid(format!(
            "unsupported fixture version {}",
            fixture.version
        )));
    }
    TenantId::parse(&fixture.tenant.id)?;
    if fixture.tenant.slug.trim().is_empty() {
        return Err(TestTenantError::Invalid("tenant.slug is empty".to_owned()));
    }
    let served = served_aliases()?;
    for model in &fixture.model_refs {
        if !served.contains(model) {
            return Err(TestTenantError::Invalid(format!(
                "model_refs names {model:?}, which is not a served alias"
            )));
        }
    }
    validate_service_endpoints(&fixture.service_endpoints)?;
    let mut capabilities = HashMap::new();
    for capability in &fixture.capabilities {
        capabilities.insert(capability.code.as_str(), true);
    }
    let mut agents = HashMap::new();
    for agent in &fixture.agents {
        if !served.contains(&agent.model_ref) {
            return Err(TestTenantError::Invalid(format!(
                "agent {:?} names unserved model_ref {:?}",
                agent.key, agent.model_ref
            )));
        }
        if !capabilities.contains_key(agent.capability.as_str()) {
            return Err(TestTenantError::Invalid(format!(
                "agent {:?} names unknown capability {:?}",
                agent.key, agent.capability
            )));
        }
        agents.insert(agent.key.as_str(), true);
    }
    let mut sops = HashMap::new();
    for sop in &fixture.sops {
        sops.insert(sop.key.as_str(), true);
    }
    for process in &fixture.processes {
        if !capabilities.contains_key(process.capability.as_str()) {
            return Err(TestTenantError::Invalid(format!(
                "process {:?} names unknown capability {:?}",
                process.key, process.capability
            )));
        }
        for step in &process.steps {
            if let Some(procedure) = &step.procedure
                && !sops.contains_key(procedure.as_str())
            {
                return Err(TestTenantError::Invalid(format!(
                    "process {:?} step {} names unknown SOP {:?}",
                    process.key, step.position, procedure
                )));
            }
            if let Some(agent) = &step.agent
                && !agents.contains_key(agent.as_str())
            {
                return Err(TestTenantError::Invalid(format!(
                    "process {:?} step {} names unknown agent {:?}",
                    process.key, step.position, agent
                )));
            }
            if let Some(capability) = &step.capability
                && !capabilities.contains_key(capability.as_str())
            {
                return Err(TestTenantError::Invalid(format!(
                    "process {:?} step {} names unknown capability {:?}",
                    process.key, step.position, capability
                )));
            }
        }
    }
    Ok(())
}

fn validate_service_endpoints(endpoints: &[EndpointSpec]) -> Result<(), TestTenantError> {
    let mut seen = HashSet::new();
    for endpoint in endpoints {
        let service = endpoint.service.trim();
        if service.is_empty() || service != endpoint.service.as_str() {
            return Err(TestTenantError::Invalid(format!(
                "service_endpoints names {:?}, which is not a service key",
                endpoint.service
            )));
        }
        let canonical = match service {
            "inference" | "llm" => "llm_medium",
            "laya" => "decision_model",
            other => other,
        };
        if canonical != service {
            return Err(TestTenantError::Invalid(format!(
                "service_endpoints names legacy alias {:?}; use the canonical v2 key {canonical:?}",
                endpoint.service
            )));
        }
        if !seen.insert(service) {
            return Err(TestTenantError::Invalid(format!(
                "service_endpoints repeats the service key {service:?}"
            )));
        }
        if endpoint.destination_url.trim().is_empty() {
            return Err(TestTenantError::Invalid(format!(
                "service_endpoints {service:?} has an empty destination_url"
            )));
        }
        let model_service = matches!(
            service,
            "llm_small" | "llm_medium" | "llm_large" | "decision_model"
        );
        for (field, value) in [
            ("provider", endpoint.provider.as_deref()),
            ("api_format", endpoint.api_format.as_deref()),
            ("model", endpoint.model.as_deref()),
        ] {
            let non_empty = value.is_some_and(|text| !text.trim().is_empty());
            if value.is_some() && !non_empty {
                return Err(TestTenantError::Invalid(format!(
                    "service_endpoints {service:?} has a blank {field}"
                )));
            }
            if model_service && !non_empty {
                return Err(TestTenantError::Invalid(format!(
                    "service_endpoints {service:?} requires a non-empty {field}"
                )));
            }
        }
    }
    Ok(())
}

/// Read, validate and register the fixture at `fixture_path` as ordinary database rows.
///
/// Idempotent: a second run inserts nothing and returns `created == 0`; the existing rows keep
/// their ids. The tenant is resolved by the deterministic test-only `tenant.id` declared in the
/// fixture, never by slug alone: a slug owned by a tenant with a different id is refused with
/// [`TestTenantError::SlugCollision`] before any row is written. The caller enforces the
/// development/test `APP_ENV` gate (the CLI does).
pub async fn register_test_tenant(
    pool: &PgPool,
    fixture_path: &Path,
) -> Result<TestTenantCounts, TestTenantError> {
    let text = std::fs::read_to_string(fixture_path)?;
    let fixture: Fixture = serde_json::from_str(&text)?;
    validate(&fixture)?;

    let expected_tenant_id = TenantId::parse(&fixture.tenant.id)?.as_uuid();
    let mut counts = TestTenantCounts::default();

    let existing_by_slug: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM tenant WHERE slug = $1")
            .bind(&fixture.tenant.slug)
            .fetch_optional(pool)
            .await?;
    let tenant_id: Uuid = match existing_by_slug {
        Some(existing_id) if existing_id == expected_tenant_id => {
            counts.existing += 1;
            existing_id
        }
        Some(existing_id) => {
            return Err(TestTenantError::SlugCollision {
                slug: fixture.tenant.slug.clone(),
                existing_id,
                expected_id: expected_tenant_id,
            });
        }
        None => {
            let inserted: Option<Uuid> = sqlx::query_scalar(
                "INSERT INTO tenant (id, slug, name) VALUES ($1, $2, $3)
                 ON CONFLICT DO NOTHING RETURNING id",
            )
            .bind(expected_tenant_id)
            .bind(&fixture.tenant.slug)
            .bind(&fixture.tenant.name)
            .fetch_optional(pool)
            .await?;
            match inserted {
                Some(id) => {
                    counts.created += 1;
                    id
                }
                None => {
                    // A concurrent registration or an id owner won the insert. Classify the
                    // existing row without mutating anything.
                    let by_slug: Option<Uuid> =
                        sqlx::query_scalar("SELECT id FROM tenant WHERE slug = $1")
                            .bind(&fixture.tenant.slug)
                            .fetch_optional(pool)
                            .await?;
                    match by_slug {
                        Some(existing_id) if existing_id != expected_tenant_id => {
                            return Err(TestTenantError::SlugCollision {
                                slug: fixture.tenant.slug.clone(),
                                existing_id,
                                expected_id: expected_tenant_id,
                            });
                        }
                        Some(existing_id) => {
                            counts.existing += 1;
                            existing_id
                        }
                        None => {
                            let existing_slug: Option<String> =
                                sqlx::query_scalar("SELECT slug FROM tenant WHERE id = $1")
                                    .bind(expected_tenant_id)
                                    .fetch_optional(pool)
                                    .await?;
                            match existing_slug {
                                Some(existing_slug) => {
                                    return Err(TestTenantError::TenantIdCollision {
                                        expected_id: expected_tenant_id,
                                        expected_slug: fixture.tenant.slug.clone(),
                                        existing_slug,
                                    });
                                }
                                None => {
                                    return Err(TestTenantError::Invalid(format!(
                                        "tenant insert conflicted with no visible tenant row for \
                                         id {expected_tenant_id}"
                                    )));
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    counts.tenant_id = tenant_id;
    let tenant = TenantId::from_uuid(tenant_id)?;

    let user_id: Uuid = match sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ($1, $2, $3)
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL DO NOTHING
         RETURNING id",
    )
    .bind(&fixture.principal.subject)
    .bind(&fixture.principal.email)
    .bind(&fixture.principal.display_name)
    .fetch_optional(pool)
    .await?
    {
        Some(id) => {
            counts.created += 1;
            id
        }
        None => {
            counts.existing += 1;
            sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = $1")
                .bind(&fixture.principal.subject)
                .fetch_one(pool)
                .await?
        }
    };

    let mut tx = begin_scoped(pool, tenant).await?;

    // The default portfolio the capability trigger also ensures; make it explicit.
    if sqlx::query(
        "INSERT INTO portfolio (tenant_id, key, name)
         VALUES ($1, 'default', 'Default portfolio')
         ON CONFLICT (tenant_id, key) DO NOTHING",
    )
    .bind(tenant_id)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        > 0
    {
        counts.created += 1;
    } else {
        counts.existing += 1;
    }

    ensure_parent_tx(&mut tx, tenant, Parent::AppUser, user_id).await?;
    if sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role)
         VALUES ($1, $2, $3)
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(tenant_id)
    .bind(user_id)
    .bind(&fixture.principal.role)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        > 0
    {
        counts.created += 1;
    } else {
        counts.existing += 1;
    }

    if sqlx::query(
        "INSERT INTO app_licence (tenant_id, app_key, status, checked_at)
         VALUES ($1, $2, $3, now())
         ON CONFLICT (tenant_id, app_key) DO UPDATE
             SET status = EXCLUDED.status, checked_at = now(),
                 version = app_licence.version + 1, updated_at = now()",
    )
    .bind(tenant_id)
    .bind(&fixture.licence.app_key)
    .bind(&fixture.licence.status)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        > 0
    {
        // The upsert always affects one row; distinguish insert from refresh on the second run.
        counts.updated += 1;
    }

    for endpoint in &fixture.service_endpoints {
        let inserted = sqlx::query_scalar::<_, Uuid>(
            "INSERT INTO tenant_service_endpoint
                 (tenant_id, service, destination_url, provider, api_format, model,
                  updated_by, settings)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             ON CONFLICT (tenant_id, service) DO UPDATE
                 SET destination_url = EXCLUDED.destination_url,
                     provider = EXCLUDED.provider,
                     api_format = EXCLUDED.api_format,
                     model = EXCLUDED.model,
                     updated_by = EXCLUDED.updated_by,
                     settings = EXCLUDED.settings
             RETURNING tenant_id",
        )
        .bind(tenant_id)
        .bind(&endpoint.service)
        .bind(&endpoint.destination_url)
        .bind(&endpoint.provider)
        .bind(&endpoint.api_format)
        .bind(&endpoint.model)
        .bind(user_id)
        .bind(&endpoint.settings)
        .fetch_one(&mut *tx)
        .await?;
        let _ = inserted;
        counts.updated += 1;
    }

    let mut capability_ids: HashMap<String, Uuid> = HashMap::new();
    for capability in &fixture.capabilities {
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO capability
                 (tenant_id, code, label, description, status, meta)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (tenant_id, code) DO NOTHING
             RETURNING id",
        )
        .bind(tenant_id)
        .bind(&capability.code)
        .bind(&capability.label)
        .bind(&capability.description)
        .bind(&capability.status)
        .bind(&capability.meta)
        .fetch_optional(&mut *tx)
        .await?;
        let id = match inserted {
            Some(id) => {
                counts.created += 1;
                id
            }
            None => {
                counts.existing += 1;
                sqlx::query_scalar("SELECT id FROM capability WHERE tenant_id = $1 AND code = $2")
                    .bind(tenant_id)
                    .bind(&capability.code)
                    .fetch_one(&mut *tx)
                    .await?
            }
        };
        capability_ids.insert(capability.code.clone(), id);
    }

    for entry in &fixture.catalogue_entries {
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO catalogue_entry
                 (tenant_id, kind, code, label, meta, sort, is_active)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (tenant_id, kind, code) DO NOTHING
             RETURNING id",
        )
        .bind(tenant_id)
        .bind(&entry.kind)
        .bind(&entry.code)
        .bind(&entry.label)
        .bind(&entry.meta)
        .bind(entry.sort)
        .bind(entry.is_active)
        .fetch_optional(&mut *tx)
        .await?;
        if inserted.is_some() {
            counts.created += 1;
        } else {
            counts.existing += 1;
        }
    }

    for card_type in &fixture.card_types {
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO card_type (tenant_id, code, label)
             VALUES ($1, $2, $3)
             ON CONFLICT (tenant_id, code) DO NOTHING
             RETURNING id",
        )
        .bind(tenant_id)
        .bind(&card_type.code)
        .bind(&card_type.label)
        .fetch_optional(&mut *tx)
        .await?;
        if inserted.is_some() {
            counts.created += 1;
        } else {
            counts.existing += 1;
        }
    }

    for prompt in &fixture.prompts {
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO prompt (tenant_id, key, version, status, title)
             VALUES ($1, $2, $3, 'active', $4)
             ON CONFLICT (tenant_id, key, version) DO NOTHING
             RETURNING id",
        )
        .bind(tenant_id)
        .bind(&prompt.key)
        .bind(prompt.version)
        .bind(&prompt.title)
        .fetch_optional(&mut *tx)
        .await?;
        let prompt_id = match inserted {
            Some(id) => {
                counts.created += 1;
                Some(id)
            }
            None => {
                counts.existing += 1;
                sqlx::query_scalar(
                    "SELECT id FROM prompt WHERE tenant_id = $1 AND key = $2 AND version = $3",
                )
                .bind(tenant_id)
                .bind(&prompt.key)
                .bind(prompt.version)
                .fetch_optional(&mut *tx)
                .await?
            }
        };
        if let Some(prompt_id) = prompt_id {
            for section in &prompt.sections {
                let inserted_section: Option<Uuid> = sqlx::query_scalar(
                    "INSERT INTO prompt_section
                         (tenant_id, prompt_id, position, source_kind, required, template)
                     VALUES ($1, $2, $3, $4, $5, $6)
                     ON CONFLICT (prompt_id, position) DO NOTHING
                     RETURNING id",
                )
                .bind(tenant_id)
                .bind(prompt_id)
                .bind(section.position)
                .bind(&section.source_kind)
                .bind(section.required)
                .bind(&section.template)
                .fetch_optional(&mut *tx)
                .await?;
                if inserted_section.is_some() {
                    counts.created += 1;
                } else {
                    counts.existing += 1;
                }
            }
        }
    }

    let mut agent_ids: HashMap<String, Uuid> = HashMap::new();
    for agent in &fixture.agents {
        let capability_id = *capability_ids.get(&agent.capability).ok_or_else(|| {
            TestTenantError::Invalid(format!(
                "agent {:?} names unknown capability {:?}",
                agent.key, agent.capability
            ))
        })?;
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO capability_agent
                 (tenant_id, capability_id, key, status, model_ref, prompt_ref, params,
                  allowed_actions, max_iterations, timeout_secs, role, process_key)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
             ON CONFLICT (tenant_id, key) DO NOTHING
             RETURNING id",
        )
        .bind(tenant_id)
        .bind(capability_id)
        .bind(&agent.key)
        .bind(&agent.status)
        .bind(&agent.model_ref)
        .bind(&agent.prompt_ref)
        .bind(&agent.params)
        .bind(&agent.allowed_actions)
        .bind(agent.max_iterations)
        .bind(agent.timeout_secs)
        .bind(&agent.role)
        .bind(&agent.process_key)
        .fetch_optional(&mut *tx)
        .await?;
        let id = match inserted {
            Some(id) => {
                counts.created += 1;
                id
            }
            None => {
                counts.existing += 1;
                sqlx::query_scalar(
                    "SELECT id FROM capability_agent WHERE tenant_id = $1 AND key = $2",
                )
                .bind(tenant_id)
                .bind(&agent.key)
                .fetch_one(&mut *tx)
                .await?
            }
        };
        agent_ids.insert(agent.key.clone(), id);
    }

    let mut sop_ids: HashMap<String, Uuid> = HashMap::new();
    for sop in &fixture.sops {
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO procedure
                 (tenant_id, key, title, status, version, definition_of_ready,
                  definition_of_done, acceptance_criteria, inspection, outputs)
             VALUES ($1, $2, $3, $4, 1, $5, $6, $7, $8, $9)
             ON CONFLICT (tenant_id, key, version) DO NOTHING
             RETURNING id",
        )
        .bind(tenant_id)
        .bind(&sop.key)
        .bind(&sop.title)
        .bind(&sop.status)
        .bind(&sop.definition_of_ready)
        .bind(&sop.definition_of_done)
        .bind(&sop.acceptance_criteria)
        .bind(&sop.inspection)
        .bind(&sop.outputs)
        .fetch_optional(&mut *tx)
        .await?;
        let id = match inserted {
            Some(id) => {
                counts.created += 1;
                id
            }
            None => {
                counts.existing += 1;
                sqlx::query_scalar(
                    "SELECT id FROM procedure WHERE tenant_id = $1 AND key = $2 AND version = 1",
                )
                .bind(tenant_id)
                .bind(&sop.key)
                .fetch_one(&mut *tx)
                .await?
            }
        };
        sop_ids.insert(sop.key.clone(), id);
    }

    for process in &fixture.processes {
        let capability_id = *capability_ids.get(&process.capability).ok_or_else(|| {
            TestTenantError::Invalid(format!(
                "process {:?} names unknown capability {:?}",
                process.key, process.capability
            ))
        })?;
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO process
                 (tenant_id, key, title, status, version, capability_id, owner_user_id)
             VALUES ($1, $2, $3, $4, 1, $5, $6)
             ON CONFLICT (tenant_id, key, version) DO NOTHING
             RETURNING id",
        )
        .bind(tenant_id)
        .bind(&process.key)
        .bind(&process.title)
        .bind(&process.status)
        .bind(capability_id)
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await?;
        let process_id = match inserted {
            Some(id) => {
                counts.created += 1;
                id
            }
            None => {
                counts.existing += 1;
                sqlx::query_scalar(
                    "SELECT id FROM process WHERE tenant_id = $1 AND key = $2 AND version = 1",
                )
                .bind(tenant_id)
                .bind(&process.key)
                .fetch_one(&mut *tx)
                .await?
            }
        };
        for step in &process.steps {
            let procedure_id = match &step.procedure {
                Some(key) => Some(*sop_ids.get(key).ok_or_else(|| {
                    TestTenantError::Invalid(format!(
                        "process {:?} step {} names unknown SOP {:?}",
                        process.key, step.position, key
                    ))
                })?),
                None => None,
            };
            let process_agent_id = match &step.agent {
                Some(key) => Some(*agent_ids.get(key).ok_or_else(|| {
                    TestTenantError::Invalid(format!(
                        "process {:?} step {} names unknown agent {:?}",
                        process.key, step.position, key
                    ))
                })?),
                None => None,
            };
            let step_capability_id = match &step.capability {
                Some(code) => Some(*capability_ids.get(code).ok_or_else(|| {
                    TestTenantError::Invalid(format!(
                        "process {:?} step {} names unknown capability {:?}",
                        process.key, step.position, code
                    ))
                })?),
                None => None,
            };
            let inserted_step: Option<Uuid> = sqlx::query_scalar(
                "INSERT INTO process_step
                     (tenant_id, process_id, position, kind, actor, action, procedure_id,
                      process_agent_id, capability_id, child_process_key, on_result,
                      max_attempts)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'fail', 1)
                 ON CONFLICT (process_id, position) DO NOTHING
                 RETURNING id",
            )
            .bind(tenant_id)
            .bind(process_id)
            .bind(step.position)
            .bind(&step.kind)
            .bind(&step.actor)
            .bind(&step.action)
            .bind(procedure_id)
            .bind(process_agent_id)
            .bind(step_capability_id)
            .bind(&step.child_process_key)
            .fetch_optional(&mut *tx)
            .await?;
            if inserted_step.is_some() {
                counts.created += 1;
            } else {
                counts.existing += 1;
            }
        }
    }

    tx.commit().await?;

    // The full runtime catalogue, as ordinary rows: the seed vocabulary (card types, catalogue
    // entries, capabilities, built-in prompts), decision policies and the runtime
    // `seed/processes` catalogue (types, named processes, maps, workflows, content procedures).
    // Idempotent, so a second registration returns zero created rows here too.
    let installed = crate::seed::install_tenant_catalogue(pool, tenant)
        .await
        .map_err(|error| TestTenantError::Catalogue(error.to_string()))?;
    counts.created += (installed.card_types
        + installed.agents
        + installed.sops
        + installed.processes
        + installed.maps
        + installed.workflows) as u64;

    Ok(counts)
}
