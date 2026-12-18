//! `conveyor admin install` — a fresh tenant, installed by one command (S14 P5).
//!
//! The platform wizard creates tenants through the HTTP provisioning route, authenticated as a
//! super-admin. This command is the operator's repeatable path: it creates (or converges) the
//! same local rows through `store::platform::create`, installs the tenant's `DEFAULT_SCHEDULES`,
//! imports the catalogue and the default process catalogue, and installs the tenant-scoped
//! bindings and schedules named by a manifest — through the **same action engine** a caller
//! gets, never raw SQL for content.
//!
//! Idempotent: the tenant id is resolved by slug first, `platform::create` converges on the id,
//! default schedule seeding and `seed_catalogue`/`process_seed::apply_all` create nothing on a
//! second run, and a schedule is upserted by `(kind, name)`. A second `install` is therefore a
//! no-op that reports what exists; every run verifies that each `DEFAULT_SCHEDULES` row is
//! present and fails naming the missing kind otherwise (#2608), and verifies the tenant's
//! published process catalogue and active prompts are present (#2692).

use std::path::{Path, PathBuf};

use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::schedule::DEFAULT_SCHEDULES;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;

use super::action::{ActionCaller, CallError};

/// The default manifest, relative to the working directory (the repository root in CI and on
/// the pod).
pub const DEFAULT_MANIFEST: &str = "seed/tenant-install.json";

/// What the command needs.
#[derive(Clone, Debug)]
pub struct InstallArgs<'a> {
    /// The canonical tenant slug.
    pub slug: &'a str,
    /// The tenant's display name.
    pub name: &'a str,
    /// The first admin's verified email — the identity the person signs in with.
    pub admin_email: &'a str,
    /// The first admin's display name.
    pub admin_name: &'a str,
    /// Adopt this tenant id instead of resolving by slug or minting one.
    pub tenant_id: Option<Uuid>,
    /// The install manifest; [`DEFAULT_MANIFEST`] when omitted.
    pub manifest: Option<PathBuf>,
}

/// What one run did.
#[derive(Debug)]
pub struct InstallReport {
    /// The tenant's id.
    pub tenant_id: Uuid,
    /// The slug, as installed.
    pub slug: String,
    /// The first admin's `app_user.id`.
    pub admin_user_id: Uuid,
    /// Whether the admin person row was created by this run.
    pub created_admin: bool,
    /// Card types created.
    pub card_types: usize,
    /// Capability agents created.
    pub agents: usize,
    /// Procedure (SOP) rows created.
    pub sops: usize,
    /// Processes created.
    pub processes: usize,
    /// Process maps created.
    pub maps: usize,
    /// Capabilities whose knowledge binding the manifest installed (or converged).
    pub knowledge: Vec<String>,
    /// Default schedule kinds installed and verified for the tenant (`DEFAULT_SCHEDULES`).
    pub default_schedules: Vec<String>,
    /// Schedule kinds upserted from the manifest.
    pub schedules: Vec<String>,
}

impl InstallReport {
    /// The CLI's machine-readable line.
    pub fn json(&self) -> Value {
        json!({
            "tenant_id": self.tenant_id,
            "slug": self.slug,
            "admin_user_id": self.admin_user_id,
            "created_admin": self.created_admin,
            "seed": {
                "card_types": self.card_types,
                "agents": self.agents,
                "sops": self.sops,
                "processes": self.processes,
                "maps": self.maps,
            },
            "knowledge": self.knowledge,
            "default_schedules": self.default_schedules,
            "schedules": self.schedules,
        })
    }
}

/// The failures this command distinguishes.
#[derive(Debug, Error)]
pub enum InstallError {
    /// The database refused a read or a write.
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    /// The platform create path refused (a slug held by another id, a non-human email).
    #[error("platform: {0}")]
    Platform(#[from] store::platform::PlatformError),
    /// The catalogue/process seed refused.
    #[error("seed: {0}")]
    Seed(#[from] crate::seed::SeedError),
    /// The action path refused.
    #[error(transparent)]
    Call(#[from] CallError),
    /// The manifest could not be read or parsed.
    #[error("manifest {path}: {detail}")]
    Manifest {
        /// The manifest path.
        path: String,
        /// The parse error.
        detail: String,
    },
    /// The manifest names a capability this tenant does not have.
    #[error("manifest: capability {code:?} does not exist in the installed tenant")]
    UnknownCapability {
        /// The code the manifest named.
        code: String,
    },
    /// The tenant id is not a valid non-nil id.
    #[error("tenant id: {0}")]
    Tenant(String),
    /// One or more `DEFAULT_SCHEDULES` rows are absent after install.
    #[error("missing default schedule(s): {kinds:?}")]
    MissingSchedules {
        /// The missing kinds, in `DEFAULT_SCHEDULES` order.
        kinds: Vec<&'static str>,
    },
    /// The tenant's catalogue is incomplete: it cannot schedule its first job.
    #[error("missing tenant catalogue gap(s): {gaps:?}")]
    MissingCatalogue {
        /// The missing catalogue gaps (`process_catalogue`, `prompt_catalogue`).
        gaps: Vec<String>,
    },
}

/// The manifest: what a fresh tenant is born with beyond the catalogue and the process
/// catalogue. Both arrays may be empty — a tenant with no knowledge packs exists.
#[derive(Debug, Default, Deserialize)]
pub struct InstallManifest {
    /// Capability knowledge bindings to install.
    #[serde(default)]
    pub knowledge: Vec<KnowledgeBinding>,
    /// Schedules to arm.
    #[serde(default)]
    pub schedules: Vec<ScheduleSpec>,
}

/// One `capabilities.bind_knowledge` call.
#[derive(Debug, Deserialize)]
pub struct KnowledgeBinding {
    /// The capability's stable code (`architecture`, `pm`, …).
    pub capability: String,
    /// The knowledge pack's key.
    pub pack_key: String,
    /// The pack version (positive).
    pub pack_version: i32,
    /// Whether a run must have the pack before it starts.
    #[serde(default)]
    pub required: bool,
    /// The minimum retrieval score, when the pack is scored.
    #[serde(default)]
    pub min_score: Option<f64>,
}

/// One `schedules.upsert` call. A schedule is identified by `(tenant, kind, name)`; `name`
/// distinguishes several schedules of the same kind and defaults to `kind` when omitted.
#[derive(Debug, Deserialize)]
pub struct ScheduleSpec {
    /// The job kind.
    pub kind: String,
    /// The schedule name within `kind` (defaults to `kind` when omitted).
    #[serde(default)]
    pub name: Option<String>,
    /// A five-field cron expression.
    pub cron: String,
    /// Whether to arm it.
    #[serde(default = "armed")]
    pub enabled: bool,
    /// The payload every enqueued job carries.
    #[serde(default)]
    pub payload: Value,
}

fn armed() -> bool {
    true
}

/// Install (or converge) one tenant.
pub async fn run(
    pool: &PgPool,
    args: &InstallArgs<'_>,
    app_key: &str,
) -> Result<InstallReport, InstallError> {
    let slug = args.slug.trim();
    // Resolve by slug first: a second run adopts the id the first run created, so the command
    // converges instead of colliding on the unique slug.
    let tenant = match args.tenant_id {
        Some(id) => {
            TenantId::from_uuid(id).map_err(|error| InstallError::Tenant(error.to_string()))?
        }
        None => store::tenants::id_by_slug(pool, slug)
            .await?
            .unwrap_or_else(|| {
                TenantId::from_uuid(Uuid::now_v7()).expect("a v7 uuid is a non-nil tenant")
            }),
    };
    let tenant_id = tenant.as_uuid();

    // The audit row of a CLI-created tenant names a real person: the first admin's row is
    // converged first and used as the actor.
    let mut tx = store::begin_scoped(pool, tenant).await?;
    let (admin_user_id, created_admin) =
        store::platform::ensure_human(&mut tx, args.admin_email, args.admin_name).await?;
    tx.commit().await?;

    store::platform::create(
        pool,
        store::platform::NewTenant {
            tenant,
            slug,
            name: args.name,
            email: args.admin_email,
            display_name: args.admin_name,
            actor: Some(admin_user_id),
            request_id: Some("admin.install"),
        },
    )
    .await?;

    // Install the tenant's default recovery schedules (#2608). Idempotent: a fresh tenant
    // receives them here (and during `platform::create`), a converging run fills any gap.
    store::schedule::seed_defaults_for_tenant(pool, tenant).await?;

    // Catalogue + the default process catalogue: card types, capabilities, agents, SOPs,
    // processes and maps. The same store helper the HTTP provisioning routes call (#2692), and
    // idempotent on a second run (`apply_all` creates nothing).
    let counts = store::seed::install_tenant_catalogue(pool, tenant).await?;
    verify_tenant_catalogue(pool, tenant).await?;

    let manifest = read_manifest(
        args.manifest
            .as_deref()
            .unwrap_or(Path::new(DEFAULT_MANIFEST)),
    )?;
    let caller = ActionCaller::new(pool, tenant, app_key).await?;

    let mut knowledge = Vec::new();
    for binding in &manifest.knowledge {
        let capability_id = capability_id_by_code(&caller, &binding.capability).await?;
        let mut input = json!({
            "capability_id": capability_id,
            "pack_key": binding.pack_key,
            "pack_version": binding.pack_version,
            "required": binding.required,
        });
        if let Some(score) = binding.min_score {
            input["min_score"] = json!(score);
        }
        caller
            .call("capabilities.bind_knowledge", input, None)
            .await?;
        knowledge.push(binding.capability.clone());
    }

    let mut schedules = Vec::new();
    for schedule in &manifest.schedules {
        let mut input = json!({
            "kind": schedule.kind,
            "cron": schedule.cron,
            "enabled": schedule.enabled,
            "payload": schedule.payload,
        });
        if let Some(name) = schedule.name.as_deref() {
            input["name"] = json!(name);
        }
        caller.call("schedules.upsert", input, None).await?;
        schedules.push(schedule.kind.clone());
    }

    // Every default schedule must exist after install; a gap fails naming the missing kind.
    verify_default_schedules(pool, tenant).await?;

    let default_schedules: Vec<String> = DEFAULT_SCHEDULES
        .iter()
        .map(|(kind, _)| (*kind).to_owned())
        .collect();

    Ok(InstallReport {
        tenant_id,
        slug: slug.to_owned(),
        admin_user_id,
        created_admin,
        card_types: counts.card_types,
        agents: counts.agents,
        sops: counts.sops,
        processes: counts.processes,
        maps: counts.maps,
        knowledge,
        default_schedules,
        schedules,
    })
}

/// Verify that `tenant` owns every `DEFAULT_SCHEDULES` row.
///
/// Returns [`InstallError::MissingSchedules`] naming every missing kind. `run` calls this
/// after seeding and upserting; a test or operator can also run it on an existing tenant.
pub async fn verify_default_schedules(pool: &PgPool, tenant: TenantId) -> Result<(), InstallError> {
    let missing = store::schedule::missing_default_schedules(pool, tenant).await?;
    if missing.is_empty() {
        Ok(())
    } else {
        Err(InstallError::MissingSchedules { kinds: missing })
    }
}

/// Verify that `tenant` has the catalogue its first job needs: a published process catalogue
/// and the active prompt catalogue the process agents pin.
///
/// Returns [`InstallError::MissingCatalogue`] naming every missing catalogue gap; default
/// schedules are verified separately by [`verify_default_schedules`]. The same facts back the
/// `/api/platform/tenants/{id}/readiness` read (`store::tenant_readiness`).
pub async fn verify_tenant_catalogue(pool: &PgPool, tenant: TenantId) -> Result<(), InstallError> {
    let readiness = store::tenant_readiness::read(pool, tenant)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
    let gaps: Vec<String> = readiness
        .gaps
        .into_iter()
        .filter(|gap| {
            *gap == store::tenant_readiness::GAP_PROCESS_CATALOGUE
                || *gap == store::tenant_readiness::GAP_PROMPT_CATALOGUE
        })
        .map(str::to_owned)
        .collect();
    if gaps.is_empty() {
        Ok(())
    } else {
        Err(InstallError::MissingCatalogue { gaps })
    }
}

fn read_manifest(path: &Path) -> Result<InstallManifest, InstallError> {
    let text = std::fs::read_to_string(path).map_err(|error| InstallError::Manifest {
        path: path.display().to_string(),
        detail: error.to_string(),
    })?;
    serde_json::from_str(&text).map_err(|error| InstallError::Manifest {
        path: path.display().to_string(),
        detail: error.to_string(),
    })
}

/// Resolve a capability's stable code to its row id through the registered read action.
async fn capability_id_by_code(
    caller: &ActionCaller<'_>,
    code: &str,
) -> Result<Uuid, InstallError> {
    let detail = caller
        .call("capabilities.get", json!({"code": code}), None)
        .await?;
    detail
        .get("id")
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or_else(|| InstallError::UnknownCapability {
            code: code.to_owned(),
        })
}
