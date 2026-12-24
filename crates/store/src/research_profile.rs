//! R1 of the research capability (`docs/plans/research-capability/README.md` §4.3 item 9;
//! tracking issue #3423): the tenant research profile — the field-neutral kernel's versioned
//! solution profile and the project pin.
//!
//! A profile is a tenant-scoped identity (`research_profile`) whose content is its versions
//! (`research_profile_version`). A version is written once: its `definition` and `content_hash`
//! (canonical JSON, [`conveyor_domain::compare::content_hash`]) never change. The only in-place
//! transition is the lifecycle — `draft -> active -> superseded` — and `scripts/grants-runtime.sql`
//! withdraws UPDATE on the content columns from the runtime role so the database upholds that.
//!
//! Activating a version supersedes the profile's prior active version in the same transaction,
//! so the partial unique index (`research_profile_version_one_active`) admits exactly one active
//! row per profile. A superseded version is immutable history and cannot be re-activated; a
//! change is a new version. A project pins one activated version (`research_profile_pin`); the
//! pin names the version row, never a copy, so a newer activation leaves the pin — and the
//! definition and hash it resolves to — untouched.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a research profile read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchProfileStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the profile model refuses (`profile_invalid`).
    #[error("profile_invalid: {0}")]
    Invalid(&'static str),
    /// A superseded version is immutable history; a change is a new version.
    #[error("profile_version_superseded: a superseded version cannot be re-activated")]
    VersionSuperseded,
    /// A project pins an activated profile version, never a draft.
    #[error("profile_version_not_activated: a project pins an activated profile version")]
    VersionNotActivated,
}

/// One `research_profile` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchProfileRow {
    /// Row id.
    pub id: Uuid,
    /// The tenant-scoped profile key (e.g. `ahtapol-hta`).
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

/// One `research_profile_version` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchProfileVersionRow {
    /// Row id.
    pub id: Uuid,
    /// The owning profile.
    pub profile_id: Uuid,
    /// 1-based version number within the profile.
    pub version_no: i32,
    /// The solution profile document (vocabulary, schemas, gates, policies).
    pub definition: Value,
    /// SHA-256 of the canonical `definition` JSON.
    pub content_hash: String,
    /// `draft | active | superseded`.
    pub status: String,
    /// Who activated the version.
    pub activated_by: Option<Uuid>,
    /// When the version was activated.
    pub activated_at: Option<DateTime<Utc>>,
    /// Who created the version.
    pub created_by: Option<Uuid>,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// The list view of a version — no `definition` body.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchProfileVersionSummary {
    /// Row id.
    pub id: Uuid,
    /// The owning profile.
    pub profile_id: Uuid,
    /// 1-based version number within the profile.
    pub version_no: i32,
    /// `draft | active | superseded`.
    pub status: String,
    /// SHA-256 of the canonical `definition` JSON.
    pub content_hash: String,
    /// Who activated the version.
    pub activated_by: Option<Uuid>,
    /// When the version was activated.
    pub activated_at: Option<DateTime<Utc>>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One pinned project's profile version, joined to the version row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchProfilePinRow {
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
    pub pinned_by: Option<Uuid>,
    /// When it was pinned.
    pub pinned_at: DateTime<Utc>,
    /// Optimistic-concurrency version.
    pub version: i64,
}

/// One profile to create.
#[derive(Clone, Debug)]
pub struct NewResearchProfile {
    /// The tenant-scoped profile key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// One-line description.
    pub description: String,
    /// Free metadata (a JSON object).
    pub meta: Value,
    /// The creating actor.
    pub created_by: Option<Uuid>,
}

/// One profile version to create.
#[derive(Clone, Debug)]
pub struct NewResearchProfileVersion {
    /// The owning profile.
    pub profile_id: Uuid,
    /// The solution profile document (a JSON object).
    pub definition: Value,
    /// The creating actor.
    pub created_by: Option<Uuid>,
}

/// One pin to set (or replace).
#[derive(Clone, Debug)]
pub struct NewResearchProfilePin {
    /// The project the pin belongs to.
    pub project_id: Uuid,
    /// The profile version to pin.
    pub profile_version_id: Uuid,
    /// The pinning actor.
    pub pinned_by: Option<Uuid>,
}

const PROFILE_COLUMNS: &str = "id, key, name, description, status, meta, version, created_at, \
                               updated_at";

const VERSION_COLUMNS: &str = "id, profile_id, version_no, definition, content_hash, status, \
                               activated_by, activated_at, created_by, version, created_at, \
                               updated_at";

const SUMMARY_COLUMNS: &str = "id, profile_id, version_no, status, content_hash, activated_by, \
                               activated_at, created_at";

/// Create one profile identity in the caller's tenant.
///
/// The unique `(tenant_id, key)` constraint is the duplicate guard; a second create with the
/// same key is a unique violation the action layer maps to `409 conflict`.
pub async fn profile_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchProfile,
) -> Result<ResearchProfileRow, ResearchProfileStoreError> {
    let sql = format!(
        "INSERT INTO research_profile
             (tenant_id, key, name, description, meta, created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $6)
         RETURNING {PROFILE_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.key)
        .bind(&input.name)
        .bind(&input.description)
        .bind(&input.meta)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one profile by id, in the caller's tenant.
pub async fn profile_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    profile_id: Uuid,
) -> Result<ResearchProfileRow, ResearchProfileStoreError> {
    let sql = format!(
        "SELECT {PROFILE_COLUMNS} FROM research_profile
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(profile_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchProfileStoreError::NotFound("research profile"))
}

/// Read one profile by its tenant-scoped key.
pub async fn profile_get_by_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<ResearchProfileRow, ResearchProfileStoreError> {
    let sql = format!(
        "SELECT {PROFILE_COLUMNS} FROM research_profile
          WHERE tenant_id = $1 AND key = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchProfileStoreError::NotFound("research profile"))
}

/// Read one version by id, in the caller's tenant.
pub async fn profile_version_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    version_id: Uuid,
) -> Result<ResearchProfileVersionRow, ResearchProfileStoreError> {
    let sql = format!(
        "SELECT {VERSION_COLUMNS} FROM research_profile_version
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(version_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchProfileStoreError::NotFound(
            "research profile version",
        ))
}

/// Every version of one profile, newest first, without the `definition` body.
pub async fn profile_version_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    profile_id: Uuid,
) -> Result<Vec<ResearchProfileVersionSummary>, ResearchProfileStoreError> {
    let sql = format!(
        "SELECT {SUMMARY_COLUMNS} FROM research_profile_version
          WHERE tenant_id = $1 AND profile_id = $2
          ORDER BY version_no DESC, id DESC"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(profile_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// The profile's active version, when one is activated.
pub async fn profile_active_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    profile_id: Uuid,
) -> Result<Option<ResearchProfileVersionRow>, ResearchProfileStoreError> {
    let sql = format!(
        "SELECT {VERSION_COLUMNS} FROM research_profile_version
          WHERE tenant_id = $1 AND profile_id = $2 AND status = 'active'"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(profile_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Read the `publication` policy block of a profile definition (R19-A).
///
/// A present block is validated strictly — a non-object `publication`, a non-boolean
/// `dual_control`, a non-array `signoff` (or an empty/non-string entry) and a non-object
/// `role_authorities` (or an empty/non-string role or action) are refused rather than silently
/// read as "no dual control, no sign-off roles". An absent block is `(false, [])`.
pub fn publication_policy(definition: &Value) -> Result<(bool, Vec<String>), &'static str> {
    let Some(publication) = definition.get("publication") else {
        return Ok((false, Vec::new()));
    };
    let Some(publication) = publication.as_object() else {
        return Err("definition.publication must be a JSON object");
    };
    let dual_control = match publication.get("dual_control") {
        None => false,
        Some(Value::Bool(value)) => *value,
        Some(_) => return Err("definition.publication.dual_control must be a boolean"),
    };
    let mut signoff_roles: Vec<String> = Vec::new();
    if let Some(signoff) = publication.get("signoff") {
        let Some(roles) = signoff.as_array() else {
            return Err("definition.publication.signoff must be an array of role names");
        };
        for role in roles {
            let Some(role) = role.as_str().map(str::trim).filter(|role| !role.is_empty()) else {
                return Err("definition.publication.signoff entries must be non-empty strings");
            };
            if !signoff_roles.iter().any(|existing| existing == role) {
                signoff_roles.push(role.to_owned());
            }
        }
    }
    if let Some(authorities) = publication.get("role_authorities") {
        let Some(authorities) = authorities.as_object() else {
            return Err("definition.publication.role_authorities must be a JSON object");
        };
        for (role, action) in authorities {
            if role.trim().is_empty()
                || action
                    .as_str()
                    .map(str::trim)
                    .filter(|action| !action.is_empty())
                    .is_none()
            {
                return Err(
                    "definition.publication.role_authorities maps non-empty role names to \
                     non-empty action names",
                );
            }
        }
    }
    Ok((dual_control, signoff_roles))
}

/// Validate the policy blocks of a research profile definition (R19-A).
///
/// The `publication` block is the only policy block read with defaulting semantics at publish
/// time, so a malformed block is refused at write time here.
pub fn validate_profile_definition(definition: &Value) -> Result<(), &'static str> {
    let Some(map) = definition.as_object() else {
        return Err("the profile definition is a JSON object");
    };
    publication_policy(definition)?;
    // R20 adversarial audit fix: every policy block the runtime reads is validated here —
    // a malformed block is refused, never silently read as unrestricted or not required.
    if let Some(rights) = map.get("rights")
        && !rights.is_object()
    {
        return Err("definition.rights must be a JSON object");
    }
    if let Some(economic_model) = map.get("economic_model") {
        let Some(model) = economic_model.as_object() else {
            return Err("definition.economic_model must be a JSON object");
        };
        match model.get("required") {
            None | Some(Value::Bool(_)) => {}
            Some(_) => return Err("definition.economic_model.required must be a boolean"),
        }
        if let Some(inputs) = model.get("inputs") {
            let Some(items) = inputs.as_array() else {
                return Err("definition.economic_model.inputs must be an array of input names");
            };
            for item in items {
                if !item.as_str().is_some_and(|name| !name.trim().is_empty()) {
                    return Err("definition.economic_model.inputs names non-empty strings");
                }
            }
        }
    }
    Ok(())
}

/// Write one new draft version of a profile.
///
/// The version number is the profile's next integer and the content hash is the canonical
/// SHA-256 of the definition. A concurrent create on the same number is a unique violation on
/// `research_profile_version_number` (`409 conflict` at the action layer).
pub async fn profile_version_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchProfileVersion,
) -> Result<ResearchProfileVersionRow, ResearchProfileStoreError> {
    validate_profile_definition(&input.definition).map_err(ResearchProfileStoreError::Invalid)?;
    let profile = profile_get_tx(&mut *conn, tenant, input.profile_id).await?;
    if profile.status != "active" {
        return Err(ResearchProfileStoreError::Invalid(
            "a retired profile takes no new version",
        ));
    }
    let next: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version_no), 0) + 1 FROM research_profile_version
          WHERE tenant_id = $1 AND profile_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(input.profile_id)
    .fetch_one(&mut *conn)
    .await?;
    let hash = content_hash(&input.definition);
    let sql = format!(
        "INSERT INTO research_profile_version
             (tenant_id, profile_id, version_no, definition, content_hash, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {VERSION_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.profile_id)
        .bind(next)
        .bind(&input.definition)
        .bind(&hash)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Activate one version: the profile's prior active version is superseded in the same
/// transaction and the target becomes the one active version.
///
/// Activating the already-active version is a no-op that returns the row. A superseded version
/// is refused — it is immutable history; a change is a new version.
pub async fn profile_activate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    version_id: Uuid,
    actor: Option<Uuid>,
) -> Result<ResearchProfileVersionRow, ResearchProfileStoreError> {
    let target = profile_version_get_tx(&mut *conn, tenant, version_id).await?;
    // Serialise activations per profile on the profile row, so two concurrent activations
    // cannot both supersede the same prior row and collide on the one-active index.
    sqlx::query("SELECT id FROM research_profile WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(target.profile_id)
        .fetch_one(&mut *conn)
        .await?;
    let target = profile_version_get_tx(&mut *conn, tenant, version_id).await?;
    match target.status.as_str() {
        "active" => return Ok(target),
        "superseded" => return Err(ResearchProfileStoreError::VersionSuperseded),
        _ => {}
    }
    if actor.is_none() {
        return Err(ResearchProfileStoreError::Invalid(
            "an activation names the activating member",
        ));
    }
    sqlx::query(
        "UPDATE research_profile_version
            SET status = 'superseded',
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND profile_id = $2 AND status = 'active'",
    )
    .bind(tenant.as_uuid())
    .bind(target.profile_id)
    .execute(&mut *conn)
    .await?;
    let sql = format!(
        "UPDATE research_profile_version
            SET status = 'active',
                activated_by = $3,
                activated_at = now(),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {VERSION_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(version_id)
        .bind(actor)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Pin one project to one activated profile version (replacing its prior pin).
///
/// The project must exist in this tenant and the version must be activated (active or
/// superseded), never a draft.
pub async fn profile_pin_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchProfilePin,
) -> Result<ResearchProfilePinRow, ResearchProfileStoreError> {
    if crate::project::get_project_tx(&mut *conn, tenant, input.project_id)
        .await?
        .is_none()
    {
        return Err(ResearchProfileStoreError::NotFound("project"));
    }
    let version = profile_version_get_tx(&mut *conn, tenant, input.profile_version_id).await?;
    if version.status == "draft" {
        return Err(ResearchProfileStoreError::VersionNotActivated);
    }
    sqlx::query(
        "INSERT INTO research_profile_pin
             (tenant_id, project_id, profile_version_id, pinned_by)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (tenant_id, project_id) DO UPDATE
            SET profile_version_id = EXCLUDED.profile_version_id,
                pinned_by = EXCLUDED.pinned_by,
                pinned_at = now(),
                version = research_profile_pin.version + 1,
                updated_at = now()",
    )
    .bind(tenant.as_uuid())
    .bind(input.project_id)
    .bind(input.profile_version_id)
    .bind(input.pinned_by)
    .execute(&mut *conn)
    .await?;
    profile_pin_get_tx(&mut *conn, tenant, input.project_id)
        .await?
        .ok_or(ResearchProfileStoreError::NotFound("research profile pin"))
}

/// The project's pinned profile version, joined to the version row; `None` when unpinned.
pub async fn profile_pin_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<ResearchProfilePinRow>, ResearchProfileStoreError> {
    let row = sqlx::query_as(
        "SELECT p.id, p.project_id, v.profile_id, p.profile_version_id, v.version_no,
                v.status AS version_status, v.content_hash, p.pinned_by, p.pinned_at, p.version
           FROM research_profile_pin p
           JOIN research_profile_version v
             ON v.tenant_id = p.tenant_id AND v.id = p.profile_version_id
          WHERE p.tenant_id = $1 AND p.project_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row)
}

// ── R13-D: the profile's declared schemas (extraction, appraisal) ─────────────────────────

/// The closed profile field-type vocabulary of a schema field declaration.
pub const PROFILE_FIELD_TYPES: [&str; 5] = ["string", "number", "boolean", "array", "object"];

/// Validate one object of fields against a declared schema
/// (`{"fields": {name: {"type": "...", "required": bool}}, "additional": bool}`).
///
/// Every declared field's type is validated even when the field is absent, a missing `fields`
/// map is treated as declaring no fields (so `additional: false` refuses every field), and a
/// malformed schema is refused rather than trusted.
fn validate_schema_fields(schema: &Value, fields: &Value, context: &str) -> Result<(), String> {
    let Some(schema) = schema.as_object() else {
        return Err(format!("{context}: schema is not a JSON object"));
    };
    let empty = serde_json::Map::new();
    let field_map = match schema.get("fields") {
        Some(Value::Object(map)) => map,
        Some(_) => return Err(format!("{context}: schema fields is not an object")),
        None => &empty,
    };
    match schema.get("additional") {
        None | Some(Value::Null) | Some(Value::Bool(_)) => {}
        Some(_) => return Err(format!("{context}: schema additional is not a boolean")),
    }
    let Some(fields) = fields.as_object() else {
        return Err(format!("{context}: fields must be a JSON object"));
    };
    for (name, spec) in field_map {
        let Some(spec) = spec.as_object() else {
            return Err(format!("{context}: field {name:?} spec is not an object"));
        };
        let required = match spec.get("required") {
            None => false,
            Some(Value::Bool(required)) => *required,
            Some(_) => {
                return Err(format!(
                    "{context}: field {name:?} required is not a boolean"
                ));
            }
        };
        let expected_type = match spec.get("type") {
            Some(Value::String(expected_type)) => Some(expected_type.as_str()),
            Some(_) => {
                return Err(format!(
                    "{context}: field {name:?} declares a non-string type"
                ));
            }
            None => None,
        };
        if let Some(expected_type) = expected_type
            && !PROFILE_FIELD_TYPES.contains(&expected_type)
        {
            return Err(format!(
                "{context}: field {name:?} declares unknown type {expected_type:?}"
            ));
        }
        match fields.get(name) {
            None | Some(Value::Null) => {
                if required {
                    return Err(format!("{context}: field {name:?} is required"));
                }
            }
            Some(value) => {
                if let Some(expected_type) = expected_type {
                    let matches = match expected_type {
                        "string" => value.is_string(),
                        "number" => value.is_number(),
                        "boolean" => value.is_boolean(),
                        "array" => value.is_array(),
                        "object" => value.is_object(),
                        _ => false,
                    };
                    if !matches {
                        return Err(format!(
                            "{context}: field {name:?} must be a {expected_type}, got {value}"
                        ));
                    }
                }
            }
        }
    }
    if schema.get("additional").and_then(Value::as_bool) == Some(false) {
        for name in fields.keys() {
            if !field_map.contains_key(name) {
                return Err(format!("{context}: field {name:?} is not declared"));
            }
        }
    }
    Ok(())
}

/// A short human/model-readable description of one declared schema (`name (type, required)`).
fn schema_summary(schema: &Value) -> Option<String> {
    let field_map = schema.get("fields").and_then(Value::as_object)?;
    let mut parts = Vec::with_capacity(field_map.len());
    for (name, spec) in field_map {
        let expected_type = spec.get("type").and_then(Value::as_str).unwrap_or("any");
        let required = spec
            .get("required")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        parts.push(format!(
            "{name} ({expected_type}, {})",
            if required { "required" } else { "optional" }
        ));
    }
    let mut summary = parts.join(", ");
    if schema.get("additional").and_then(Value::as_bool) == Some(false) {
        summary.push_str("; no other fields");
    }
    Some(summary)
}

/// The summary of the extraction schema a pinned profile declares for `schema_key`, when one
/// exists (used to tell a drafting model the fields it must answer).
pub fn extraction_schema_summary(definition: &Value, schema_key: &str) -> Option<String> {
    let schema = definition
        .get("extraction")?
        .get("schemas")?
        .get(schema_key)?;
    schema_summary(schema)
}

/// The summary of the appraisal schema a pinned profile declares for `framework`, when one
/// exists.
pub fn appraisal_schema_summary(definition: &Value, framework: &str) -> Option<String> {
    let schema = definition
        .get("appraisal")?
        .get("schemas")?
        .get(framework)?;
    schema_summary(schema)
}

/// Validate extracted fields against the extraction schema a pinned profile version declares.
///
/// A definition without `extraction.schemas` accepts every field set (unconstrained); a
/// definition that declares schemas requires `schema_key` to be one of them and the fields to
/// satisfy that schema. Returns the refusal message on failure.
pub fn validate_extraction_fields(
    definition: &Value,
    schema_key: &str,
    fields: &Value,
) -> Result<(), String> {
    let Some(extraction) = definition.get("extraction") else {
        return Ok(());
    };
    if extraction.is_null() {
        return Ok(());
    }
    let Some(extraction) = extraction.as_object() else {
        return Err("the pinned research profile's extraction is not an object".to_owned());
    };
    let Some(schemas) = extraction.get("schemas") else {
        return Ok(());
    };
    let Some(schemas) = schemas.as_object() else {
        return Err("the pinned research profile's extraction schemas is not an object".to_owned());
    };
    let Some(schema) = schemas.get(schema_key) else {
        return Err(format!(
            "the pinned research profile declares no extraction schema named {schema_key:?}"
        ));
    };
    validate_schema_fields(schema, fields, &format!("extraction schema {schema_key:?}"))
}

/// Validate appraisal judgements against the appraisal schema a pinned profile version declares
/// for `framework`. A definition that declares no appraisal schemas (or none for this framework)
/// accepts every judgements object.
pub fn validate_appraisal_judgements(
    definition: &Value,
    framework: &str,
    judgements: &Value,
) -> Result<(), String> {
    let Some(appraisal) = definition.get("appraisal") else {
        return Ok(());
    };
    if appraisal.is_null() {
        return Ok(());
    }
    let Some(appraisal) = appraisal.as_object() else {
        return Err("the pinned research profile's appraisal is not an object".to_owned());
    };
    let Some(schemas) = appraisal.get("schemas") else {
        return Ok(());
    };
    let Some(schemas) = schemas.as_object() else {
        return Err("the pinned research profile's appraisal schemas is not an object".to_owned());
    };
    let Some(schema) = schemas.get(framework) else {
        return Ok(());
    };
    validate_schema_fields(
        schema,
        judgements,
        &format!("appraisal schema {framework:?}"),
    )
}

/// Check an appraisal framework against the frameworks the pinned profile version declares.
///
/// A definition without `appraisal_frameworks` accepts every framework; a definition that
/// declares the list refuses a framework outside it (an empty list refuses every framework).
pub fn check_appraisal_framework(definition: &Value, framework: &str) -> Result<(), String> {
    let frameworks = match definition.get("appraisal_frameworks") {
        None | Some(Value::Null) => return Ok(()),
        Some(Value::Array(frameworks)) => frameworks,
        Some(_) => {
            return Err(
                "the pinned research profile's appraisal_frameworks is not a list".to_owned(),
            );
        }
    };
    let allowed: Vec<&str> = frameworks.iter().filter_map(Value::as_str).collect();
    if allowed.contains(&framework) {
        return Ok(());
    }
    Err(format!(
        "the pinned research profile allows appraisal frameworks {allowed:?}, not {framework:?}"
    ))
}

/// Check an analysis method against the methods the pinned profile version enables.
///
/// A definition without `enabled_methods` accepts every method; a declared list refuses a
/// method outside it (an empty list refuses every method).
pub fn check_enabled_method(definition: &Value, method: &str) -> Result<(), String> {
    let methods = match definition.get("enabled_methods") {
        None | Some(Value::Null) => return Ok(()),
        Some(Value::Array(methods)) => methods,
        Some(_) => {
            return Err("the pinned research profile's enabled_methods is not a list".to_owned());
        }
    };
    let allowed: Vec<&str> = methods.iter().filter_map(Value::as_str).collect();
    if allowed.contains(&method) {
        return Ok(());
    }
    Err(format!(
        "the pinned research profile enables analysis methods {allowed:?}, not {method:?}"
    ))
}

// ── R16-A: profile vocabulary, schema and policy validators (pure) ───────────────────────

/// A profile schema may be the wrapped `{"fields": {...}, "additional": bool}` shape or a
/// direct field map (the seeded profiles declare `question`, `eligibility` and `outcome` as a
/// direct map). Normalise a direct map to the wrapped shape for [`validate_schema_fields`].
fn normalize_profile_schema(schema: &Value) -> Value {
    if schema.get("fields").is_some() {
        return schema.clone();
    }
    let mut wrapper = serde_json::Map::new();
    wrapper.insert("fields".to_owned(), schema.clone());
    Value::Object(wrapper)
}

/// Validate one object of fields against the named profile schema (`question`, `eligibility`
/// or `outcome`). An absent or null schema accepts every field set.
fn validate_profile_schema(definition: &Value, key: &str, fields: &Value) -> Result<(), String> {
    let schema = match definition.get(key) {
        None | Some(Value::Null) => return Ok(()),
        Some(schema) => schema,
    };
    if !schema.is_object() {
        return Err(format!(
            "the pinned research profile's {key} schema is not an object"
        ));
    }
    let normalized = normalize_profile_schema(schema);
    validate_schema_fields(&normalized, fields, &format!("{key} schema"))
}

/// Check one value against a closed top-level profile list (`source_kinds`, `claim_kinds`,
/// `interpretation_states`). An absent or null list accepts every value; a malformed list is
/// refused rather than trusted.
fn check_profile_list(
    definition: &Value,
    field: &str,
    value: &str,
    what: &str,
) -> Result<(), String> {
    let list = match definition.get(field) {
        None | Some(Value::Null) => return Ok(()),
        Some(Value::Array(list)) => list,
        Some(_) => {
            return Err(format!(
                "the pinned research profile's {field} is not a list"
            ));
        }
    };
    let allowed: Vec<&str> = list.iter().filter_map(Value::as_str).collect();
    if allowed.contains(&value) {
        return Ok(());
    }
    Err(format!(
        "the pinned research profile allows {what} {allowed:?}, not {value:?}"
    ))
}

/// The list value at `definition[block][field]`, or `None` when the block or field is absent
/// (or null). A block that is present but not an object is refused.
fn nested_profile_list<'a>(
    definition: &'a Value,
    block: &str,
    field: &str,
) -> Result<Option<&'a Value>, String> {
    let container = match definition.get(block) {
        None | Some(Value::Null) => return Ok(None),
        Some(container) => container,
    };
    let Some(map) = container.as_object() else {
        return Err(format!(
            "the pinned research profile's {block} is not an object"
        ));
    };
    match map.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => Ok(Some(value)),
    }
}

/// Check one value against a closed nested profile list (`definition[block][field]`). An absent
/// list accepts every value; a malformed list is refused rather than trusted.
fn check_nested_profile_list(
    definition: &Value,
    block: &str,
    field: &str,
    value: &str,
    what: &str,
) -> Result<(), String> {
    let Some(list) = nested_profile_list(definition, block, field)? else {
        return Ok(());
    };
    let Some(list) = list.as_array() else {
        return Err(format!(
            "the pinned research profile's {block}.{field} is not a list"
        ));
    };
    let allowed: Vec<&str> = list.iter().filter_map(Value::as_str).collect();
    if allowed.contains(&value) {
        return Ok(());
    }
    Err(format!(
        "the pinned research profile allows {what} {allowed:?}, not {value:?}"
    ))
}

/// Check a source kind against the pinned profile's `source_kinds` (absent accepts any).
pub fn check_source_kind(definition: &Value, kind: &str) -> Result<(), String> {
    check_profile_list(definition, "source_kinds", kind, "source kinds")
}

/// Check a claim kind against the pinned profile's `claim_kinds` (absent accepts any).
pub fn check_claim_kind(definition: &Value, kind: &str) -> Result<(), String> {
    check_profile_list(definition, "claim_kinds", kind, "claim kinds")
}

/// Check an interpretation state against the pinned profile's `interpretation_states` (absent
/// accepts any).
pub fn check_interpretation_state(definition: &Value, state: &str) -> Result<(), String> {
    check_profile_list(
        definition,
        "interpretation_states",
        state,
        "interpretation states",
    )
}

/// Validate question fields against the pinned profile's `question` schema.
pub fn validate_question_fields(definition: &Value, fields: &Value) -> Result<(), String> {
    validate_profile_schema(definition, "question", fields)
}

/// Validate eligibility fields against the pinned profile's `eligibility` schema.
pub fn validate_eligibility_fields(definition: &Value, fields: &Value) -> Result<(), String> {
    validate_profile_schema(definition, "eligibility", fields)
}

/// Validate outcome fields against the pinned profile's `outcome` schema.
pub fn validate_outcome_fields(definition: &Value, fields: &Value) -> Result<(), String> {
    validate_profile_schema(definition, "outcome", fields)
}

/// Check a mapping relation against the pinned profile's `terminology_bindings.relations`
/// (absent accepts any).
pub fn check_mapping_relation(definition: &Value, relation: &str) -> Result<(), String> {
    check_nested_profile_list(
        definition,
        "terminology_bindings",
        "relations",
        relation,
        "mapping relations",
    )
}

/// Check a mapping vocabulary against the pinned profile's `terminology_bindings.vocabularies`
/// (absent accepts any).
pub fn check_mapping_vocabulary(definition: &Value, vocabulary: &str) -> Result<(), String> {
    check_nested_profile_list(
        definition,
        "terminology_bindings",
        "vocabularies",
        vocabulary,
        "mapping vocabularies",
    )
}

/// Check a screening decision against the pinned profile's `screening.decisions` (absent accepts
/// any).
pub fn check_screening_decision(definition: &Value, decision: &str) -> Result<(), String> {
    check_nested_profile_list(
        definition,
        "screening",
        "decisions",
        decision,
        "screening decisions",
    )
}

/// Validate economic-model inputs against the pinned profile's `economic_model` block: when
/// `required` is true, every named input must be present and non-null in `parameters`. An absent
/// `economic_model` block (or `required` not true) accepts any parameters.
pub fn check_economic_model_inputs(definition: &Value, parameters: &Value) -> Result<(), String> {
    let economic_model = match definition.get("economic_model") {
        None | Some(Value::Null) => return Ok(()),
        Some(economic_model) => economic_model,
    };
    let Some(model) = economic_model.as_object() else {
        return Err("the pinned research profile's economic_model is not an object".to_owned());
    };
    if model.get("required").and_then(Value::as_bool) != Some(true) {
        return Ok(());
    }
    let inputs = match model.get("inputs") {
        None | Some(Value::Null) => return Ok(()),
        Some(Value::Array(inputs)) => inputs,
        Some(_) => {
            return Err(
                "the pinned research profile's economic_model.inputs is not a list".to_owned(),
            );
        }
    };
    let Some(parameters) = parameters.as_object() else {
        return Err("economic_model.inputs: parameters must be a JSON object".to_owned());
    };
    for name in inputs {
        let Some(name) = name.as_str() else {
            return Err(
                "the pinned research profile's economic_model.inputs names strings".to_owned(),
            );
        };
        if parameters.get(name).is_none_or(Value::is_null) {
            return Err(format!(
                "economic_model.inputs: required economic-model input {name:?} is missing"
            ));
        }
    }
    Ok(())
}

/// The pinned profile's rights policy object (`definition.rights`), or an empty object when the
/// definition declares none (or declares a non-object).
pub fn profile_rights_snapshot(definition: &Value) -> Value {
    definition
        .get("rights")
        .filter(|rights| rights.is_object())
        .cloned()
        .unwrap_or_else(|| Value::Object(serde_json::Map::new()))
}

/// Validate a proposal bundle (classification, calibrated confidence, alternatives and
/// validation issues) against the pinned profile's optional `proposal_bundle` schema (`R20-O`).
///
/// Structural shape is always enforced: classification non-empty and at most 128 characters,
/// confidence a finite number in [0, 1], alternatives a JSON array of objects (at most 50),
/// validation issues a JSON array of strings or objects (at most 200). A definition that
/// declares `proposal_bundle` narrows it: `classifications` is the closed classification
/// vocabulary (a classification outside it is refused); `confidence_range` is `[min, max]`;
/// `max_alternatives` and `max_validation_issues` cap the two arrays. A definition that declares
/// none (or a non-object) accepts every structurally valid bundle.
pub fn validate_proposal_bundle(
    definition: &Value,
    classification: Option<&str>,
    calibrated_confidence: Option<f64>,
    alternatives: &Value,
    validation_issues: &Value,
) -> Result<(), String> {
    let alternatives = if alternatives.is_null() {
        Value::Array(Vec::new())
    } else {
        alternatives.clone()
    };
    let validation_issues = if validation_issues.is_null() {
        Value::Array(Vec::new())
    } else {
        validation_issues.clone()
    };
    if let Some(classification) = classification {
        let trimmed = classification.trim();
        if trimmed.is_empty() {
            return Err("classification must not be empty".to_owned());
        }
        if trimmed.chars().count() > 128 {
            return Err("classification is at most 128 characters".to_owned());
        }
    }
    if let Some(confidence) = calibrated_confidence
        && (!confidence.is_finite() || !(0.0..=1.0).contains(&confidence))
    {
        return Err("calibrated_confidence is a number between 0 and 1".to_owned());
    }
    let alternative_items = alternatives
        .as_array()
        .ok_or_else(|| "alternatives must be a JSON array".to_owned())?;
    if alternative_items.len() > 50 {
        return Err("alternatives carries at most 50 items".to_owned());
    }
    if alternative_items.iter().any(|item| !item.is_object()) {
        return Err("every alternative is a JSON object".to_owned());
    }
    let issue_items = validation_issues
        .as_array()
        .ok_or_else(|| "validation_issues must be a JSON array".to_owned())?;
    if issue_items.len() > 200 {
        return Err("validation_issues carries at most 200 items".to_owned());
    }
    if issue_items
        .iter()
        .any(|item| !item.is_string() && !item.is_object())
    {
        return Err("every validation issue is a string or a JSON object".to_owned());
    }

    let Some(declared) = definition.get("proposal_bundle") else {
        return Ok(());
    };
    if declared.is_null() {
        return Ok(());
    }
    let Some(declared) = declared.as_object() else {
        return Err("the pinned research profile's proposal_bundle is not an object".to_owned());
    };
    if let Some(classifications) = declared.get("classifications") {
        let Some(classifications) = classifications.as_array() else {
            return Err(
                "the pinned research profile's proposal_bundle.classifications is not a list"
                    .to_owned(),
            );
        };
        let allowed: Vec<&str> = classifications.iter().filter_map(Value::as_str).collect();
        if let Some(classification) = classification {
            let trimmed = classification.trim();
            if !allowed.contains(&trimmed) {
                return Err(format!(
                    "classification is one of the pinned profile's proposal_bundle.classifications {allowed:?}, not {trimmed:?}"
                ));
            }
        }
    }
    if let Some(range) = declared.get("confidence_range") {
        let Some(range) = range.as_array().filter(|range| range.len() == 2) else {
            return Err(
                "the pinned research profile's proposal_bundle.confidence_range is not [min, max]"
                    .to_owned(),
            );
        };
        let (Some(min), Some(max)) = (range[0].as_f64(), range[1].as_f64()) else {
            return Err(
                "the pinned research profile's proposal_bundle.confidence_range is not numeric"
                    .to_owned(),
            );
        };
        if min > max || !min.is_finite() || !max.is_finite() {
            return Err(
                "the pinned research profile's proposal_bundle.confidence_range is not an ordered finite interval"
                    .to_owned(),
            );
        }
        if let Some(confidence) = calibrated_confidence
            && (confidence < min || confidence > max)
        {
            return Err(format!(
                "calibrated_confidence must be between the pinned profile's confidence_range {min} and {max}"
            ));
        }
    }
    if let Some(max) = declared.get("max_alternatives").and_then(Value::as_u64)
        && alternative_items.len() as u64 > max
    {
        return Err(format!(
            "alternatives is capped at {max} by the pinned profile's proposal_bundle"
        ));
    }
    if let Some(max) = declared
        .get("max_validation_issues")
        .and_then(Value::as_u64)
        && issue_items.len() as u64 > max
    {
        return Err(format!(
            "validation_issues is capped at {max} by the pinned profile's proposal_bundle"
        ));
    }
    Ok(())
}
