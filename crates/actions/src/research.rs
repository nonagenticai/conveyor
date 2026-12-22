#![forbid(unsafe_code)]
//! R1 of the research capability (`docs/plans/research-capability/README.md` §4.3 item 9;
//! tracking issue #3423): the tenant research profile actions.
//!
//! Five actions over `store::research_profile`:
//!
//! * `research.profile_create` — one tenant-scoped profile identity (key, name, meta);
//! * `research.profile_version` — one new draft version carrying the solution-profile
//!   document; the store pins its canonical content hash;
//! * `research.profile_activate` — make a draft version the profile's one active version
//!   (the prior active version is superseded; a superseded version is never re-activated);
//! * `research.profile_get` — the profile, its active version, the version the caller named
//!   and the version list;
//! * `research.profile_pin` — pin one project to one activated version (a project pins a
//!   version, never a draft), so a newer activation leaves the project reproducible.
//!
//! Every input is closed (`#[serde(deny_unknown_fields)]`). The profile version's content is
//! immutable once written: the database refuses an UPDATE of `definition`/`content_hash` from
//! the runtime role (`scripts/grants-runtime.sql`), so no action here edits a version — a
//! change is a new version.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use store::research_profile::{
    NewResearchProfile, NewResearchProfilePin, NewResearchProfileVersion, ResearchProfilePinRow,
    ResearchProfileRow, ResearchProfileStoreError, ResearchProfileVersionRow,
    ResearchProfileVersionSummary,
};

// ── views ────────────────────────────────────────────────────────────────────────────────

/// One research profile as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProfileOut {
    /// Row id.
    pub id: Uuid,
    /// The tenant-scoped profile key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// One-line description.
    pub description: String,
    /// `active | retired`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One research profile version with its definition document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProfileVersionOut {
    /// Row id.
    pub id: Uuid,
    /// The owning profile.
    pub profile_id: Uuid,
    /// 1-based version number within the profile.
    pub version_no: i32,
    /// The solution profile document.
    pub definition: Value,
    /// SHA-256 of the canonical definition JSON.
    pub content_hash: String,
    /// `draft | active | superseded`.
    pub status: String,
    /// Who activated the version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_by: Option<Uuid>,
    /// When the version was activated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_at: Option<DateTime<Utc>>,
    /// Who created the version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Uuid>,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One version's list entry — no definition body.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProfileVersionSummaryOut {
    /// Row id.
    pub id: Uuid,
    /// 1-based version number within the profile.
    pub version_no: i32,
    /// `draft | active | superseded`.
    pub status: String,
    /// SHA-256 of the canonical definition JSON.
    pub content_hash: String,
    /// Who activated the version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_by: Option<Uuid>,
    /// When the version was activated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_at: Option<DateTime<Utc>>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// `research.profile_get` — the profile with its active, selected and listed versions.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProfileDetailOut {
    /// The profile identity.
    pub profile: ProfileOut,
    /// The profile's active version, when one is activated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_version: Option<ProfileVersionOut>,
    /// The version the caller named (or the active one when none was named).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<ProfileVersionOut>,
    /// Every version, newest first, without the definition body.
    pub versions: Vec<ProfileVersionSummaryOut>,
}

/// The project's pinned profile version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProfilePinOut {
    /// Pin row id.
    pub id: Uuid,
    /// The project the pin belongs to.
    pub project_id: Uuid,
    /// The profile of the pinned version.
    pub profile_id: Uuid,
    /// The pinned version.
    pub profile_version_id: Uuid,
    /// The pinned version's number.
    pub version_no: i32,
    /// The pinned version's lifecycle state (`active | superseded`).
    pub version_status: String,
    /// The pinned version's content hash.
    pub content_hash: String,
    /// Who pinned it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_by: Option<Uuid>,
    /// When it was pinned.
    pub pinned_at: DateTime<Utc>,
    /// Optimistic-concurrency version.
    pub version: i64,
}

// ── inputs ───────────────────────────────────────────────────────────────────────────────

/// `research.profile_create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileCreateIn {
    /// The tenant-scoped profile key (`^[a-z][a-z0-9_-]{1,63}$`).
    pub key: String,
    /// Display name.
    pub name: String,
    /// One-line description.
    #[serde(default)]
    pub description: Option<String>,
    /// Free metadata (a JSON object).
    #[serde(default)]
    pub meta: Option<Value>,
}

/// `research.profile_version` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileVersionIn {
    /// The owning profile.
    pub profile_id: Uuid,
    /// The solution profile document: vocabulary, schemas, transitions and gates, role
    /// mappings, templates, enabled methods, terminology bindings, interpretation ceiling and
    /// retention/rights policy.
    pub definition: Value,
}

/// `research.profile_activate` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileActivateIn {
    /// The version to activate.
    pub version_id: Uuid,
}

/// `research.profile_get` input — name exactly one of `profile_id` or `key`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileGetIn {
    /// The profile id.
    #[serde(default)]
    pub profile_id: Option<Uuid>,
    /// The tenant-scoped profile key.
    #[serde(default)]
    pub key: Option<String>,
    /// A specific version to return; absent returns the active version.
    #[serde(default)]
    pub version_id: Option<Uuid>,
}

/// `research.profile_pin` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfilePinIn {
    /// The project to pin.
    pub project_id: Uuid,
    /// The activated profile version to pin it to.
    pub version_id: Uuid,
}

// ── mapping ──────────────────────────────────────────────────────────────────────────────

fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

/// A profile key: lowercase letter, then 1–63 of `[a-z0-9_-]` — the migration's CHECK.
fn valid_key(key: &str) -> bool {
    let mut chars = key.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    let rest: Vec<char> = chars.collect();
    (1..=63).contains(&rest.len())
        && rest
            .iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_' || *c == '-')
}

fn profile_view(row: &ResearchProfileRow) -> ProfileOut {
    ProfileOut {
        id: row.id,
        key: row.key.clone(),
        name: row.name.clone(),
        description: row.description.clone(),
        status: row.status.clone(),
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn version_view(row: &ResearchProfileVersionRow) -> ProfileVersionOut {
    ProfileVersionOut {
        id: row.id,
        profile_id: row.profile_id,
        version_no: row.version_no,
        definition: row.definition.clone(),
        content_hash: row.content_hash.clone(),
        status: row.status.clone(),
        activated_by: row.activated_by,
        activated_at: row.activated_at,
        created_by: row.created_by,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn summary_view(row: &ResearchProfileVersionSummary) -> ProfileVersionSummaryOut {
    ProfileVersionSummaryOut {
        id: row.id,
        version_no: row.version_no,
        status: row.status.clone(),
        content_hash: row.content_hash.clone(),
        activated_by: row.activated_by,
        activated_at: row.activated_at,
        created_at: row.created_at,
    }
}

fn pin_view(row: &ResearchProfilePinRow) -> ProfilePinOut {
    ProfilePinOut {
        id: row.id,
        project_id: row.project_id,
        profile_id: row.profile_id,
        profile_version_id: row.profile_version_id,
        version_no: row.version_no,
        version_status: row.version_status.clone(),
        content_hash: row.content_hash.clone(),
        pinned_by: row.pinned_by,
        pinned_at: row.pinned_at,
        version: row.version,
    }
}

/// Map every store refusal to its code.
fn profile_error(error: ResearchProfileStoreError, action: &str) -> ActionError {
    match error {
        ResearchProfileStoreError::Database(error) => store_error(error, action),
        ResearchProfileStoreError::NotFound(what) => {
            ActionError::resource_not_found(&format!("such {what}"))
        }
        ResearchProfileStoreError::Invalid(detail) => invalid("profile", "invalid_value", detail),
        ResearchProfileStoreError::VersionSuperseded => ActionError::new(
            409,
            "profile_version_superseded",
            "a superseded profile version is immutable history; create a new version",
        ),
        ResearchProfileStoreError::VersionNotActivated => ActionError::new(
            422,
            "profile_version_not_activated",
            "a project pins an activated profile version, never a draft",
        ),
    }
}

// ── actions ──────────────────────────────────────────────────────────────────────────────

/// Create one tenant research profile identity.
#[crate::action(
    name = "research.profile_create",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_profile_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProfileCreateIn,
) -> Result<HandlerOutput<ProfileOut>, ActionError> {
    let action = "research.profile_create";
    let key = input.key.trim();
    if !valid_key(key) {
        return Err(invalid(
            "key",
            "invalid_value",
            "a profile key matches ^[a-z][a-z0-9_-]{1,63}$",
        ));
    }
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let meta = input.meta.unwrap_or_else(|| json!({}));
    if !meta.is_object() {
        return Err(invalid("meta", "invalid_value", "must be a JSON object"));
    }
    let row = store::research_profile::profile_create_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchProfile {
            key: key.to_owned(),
            name: name.to_owned(),
            description: input.description.unwrap_or_default().trim().to_owned(),
            meta,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| profile_error(error, action))?;
    Ok(HandlerOutput::created(profile_view(&row)))
}

/// Write one new draft version of a research profile.
#[crate::action(
    name = "research.profile_version",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_profile_version(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProfileVersionIn,
) -> Result<HandlerOutput<ProfileVersionOut>, ActionError> {
    let action = "research.profile_version";
    if !input.definition.is_object() {
        return Err(invalid(
            "definition",
            "invalid_value",
            "the profile definition is a JSON object",
        ));
    }
    let row = store::research_profile::profile_version_create_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchProfileVersion {
            profile_id: input.profile_id,
            definition: input.definition,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| profile_error(error, action))?;
    Ok(HandlerOutput::created(version_view(&row)))
}

/// Activate one profile version (superseding the profile's prior active version).
#[crate::action(
    name = "research.profile_activate",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_profile_activate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProfileActivateIn,
) -> Result<ProfileVersionOut, ActionError> {
    let action = "research.profile_activate";
    let row = store::research_profile::profile_activate_tx(
        &mut *tx,
        ctx.tenant,
        input.version_id,
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| profile_error(error, action))?;
    Ok(version_view(&row))
}

/// Read one profile with its active version, a named version and the version list.
#[crate::action(
    name = "research.profile_get",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_profile_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProfileGetIn,
) -> Result<ProfileDetailOut, ActionError> {
    let action = "research.profile_get";
    let profile = match (input.profile_id, input.key.as_deref()) {
        (Some(profile_id), None) => {
            store::research_profile::profile_get_tx(&mut *tx, ctx.tenant, profile_id)
                .await
                .map_err(|error| profile_error(error, action))?
        }
        (None, Some(key)) => {
            let key = key.trim();
            store::research_profile::profile_get_by_key_tx(&mut *tx, ctx.tenant, key)
                .await
                .map_err(|error| profile_error(error, action))?
        }
        _ => {
            return Err(invalid(
                "profile_id",
                "required",
                "name exactly one of profile_id or key",
            ));
        }
    };
    let active_version =
        store::research_profile::profile_active_version_tx(&mut *tx, ctx.tenant, profile.id)
            .await
            .map_err(|error| profile_error(error, action))?;
    let version = match input.version_id {
        Some(version_id) => {
            let row =
                store::research_profile::profile_version_get_tx(&mut *tx, ctx.tenant, version_id)
                    .await
                    .map_err(|error| profile_error(error, action))?;
            if row.profile_id != profile.id {
                return Err(ActionError::resource_not_found(
                    "such research profile version",
                ));
            }
            Some(row)
        }
        None => active_version.clone(),
    };
    let versions =
        store::research_profile::profile_version_list_tx(&mut *tx, ctx.tenant, profile.id)
            .await
            .map_err(|error| profile_error(error, action))?;
    Ok(ProfileDetailOut {
        profile: profile_view(&profile),
        active_version: active_version.as_ref().map(version_view),
        version: version.as_ref().map(version_view),
        versions: versions.iter().map(summary_view).collect(),
    })
}

/// Pin one project to one activated profile version.
#[crate::action(
    name = "research.profile_pin",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_profile_pin(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProfilePinIn,
) -> Result<ProfilePinOut, ActionError> {
    let action = "research.profile_pin";
    let row = store::research_profile::profile_pin_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchProfilePin {
            project_id: input.project_id,
            profile_version_id: input.version_id,
            pinned_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| profile_error(error, action))?;
    Ok(pin_view(&row))
}
