#![forbid(unsafe_code)]
//! Evidence-checked authoring classification proposals (migration 0241, issue #3353 P3).
//!
//! `authoring_suggestion` stores one validated candidate / proposed field per row: the field
//! path, the proposed value, its source (`platform_default` when the value is a catalogue key
//! with no verbatim evidence, `tenant_evidence` when verbatim evidence supports it), the
//! evidence document, and a confidence clamped to `0..=1`. Accepting a suggestion drafts an
//! asset through [`super::asset_draft_tx`] and stamps `asset_id` on this row; nothing in this
//! module (or the action) publishes.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, FromRow, PgConnection};
use uuid::Uuid;

use super::{AuthoringError, AuthoringStoreError};

const COLUMNS: &str = "id, intake_id, field_path, value, source, evidence, confidence, asset_id, \
    version, created_by, created_at, updated_at";

/// One stored authoring suggestion.
#[derive(Clone, Debug, FromRow)]
pub struct SuggestionRecord {
    /// The row id.
    pub id: Uuid,
    /// The intake this suggestion was classified for.
    pub intake_id: Uuid,
    /// The catalogue field path (`industry`, `department`, `job_catalogue`, …).
    pub field_path: String,
    /// The proposed value (usually the catalogue key/name as JSON text).
    pub value: Value,
    /// `platform_default` or `tenant_evidence`.
    pub source: String,
    /// The verbatim evidence, or NULL when none survived validation.
    pub evidence: Option<Value>,
    /// Confidence in `0..=1`.
    pub confidence: f64,
    /// The draft asset this suggestion was accepted into, when accepted.
    pub asset_id: Option<Uuid>,
    /// The change counter.
    pub version: i64,
    /// Who ran the classification.
    pub created_by: Option<Uuid>,
    /// Insert time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// The tenant catalogue a classification candidate is validated against.
#[derive(Clone, Debug, Default)]
pub struct CatalogueSnapshot {
    /// Active industry keys.
    pub industries: Vec<String>,
    /// Department names.
    pub departments: Vec<String>,
    /// Non-retired job catalogue keys.
    pub jobs: Vec<String>,
    /// Capability domain codes.
    pub capability_domains: Vec<String>,
    /// Published `project_template` authoring asset keys.
    pub project_templates: Vec<String>,
}

/// Read the tenant's catalogue in one scoped transaction.
pub async fn catalogue_snapshot_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<CatalogueSnapshot, AuthoringStoreError> {
    let industries: Vec<String> = sqlx::query_scalar(
        "SELECT key FROM industry
          WHERE tenant_id = $1 AND status = 'active'
          ORDER BY key",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let departments: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM department
          WHERE tenant_id = $1
          ORDER BY name",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let jobs: Vec<String> = sqlx::query_scalar(
        "SELECT job_key FROM job_catalogue
          WHERE tenant_id = $1 AND status <> 'retired'
          ORDER BY job_key",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let capability_domains: Vec<String> = sqlx::query_scalar(
        "SELECT code FROM capability_domain
          WHERE tenant_id = $1
          ORDER BY code",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let project_templates: Vec<String> = sqlx::query_scalar(
        "SELECT key FROM authoring_asset
          WHERE tenant_id = $1 AND kind = 'project_template' AND status = 'published'
          ORDER BY key",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(CatalogueSnapshot {
        industries,
        departments,
        jobs,
        capability_domains,
        project_templates,
    })
}

/// Insert one validated suggestion row.
#[allow(clippy::too_many_arguments)] // one argument per column of the row it writes
pub async fn suggestion_insert_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: Option<Uuid>,
    intake_id: Uuid,
    field_path: &str,
    value: &Value,
    source: &str,
    evidence: Option<&Value>,
    confidence: f64,
) -> Result<SuggestionRecord, AuthoringStoreError> {
    let confidence = confidence.clamp(0.0, 1.0);
    let sql = format!(
        "INSERT INTO authoring_suggestion
             (tenant_id, intake_id, field_path, value, source, evidence, confidence, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(intake_id)
        .bind(field_path)
        .bind(value)
        .bind(source)
        .bind(evidence)
        .bind(confidence)
        .bind(actor)
        .fetch_one(&mut *conn)
        .await?)
}

/// All suggestions of an intake, oldest first.
pub async fn suggestion_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    intake_id: Uuid,
) -> Result<Vec<SuggestionRecord>, AuthoringStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM authoring_suggestion
          WHERE tenant_id = $1 AND intake_id = $2
          ORDER BY created_at ASC, id ASC"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(intake_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// One suggestion by id in the caller's tenant.
pub async fn suggestion_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<SuggestionRecord>, AuthoringStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM authoring_suggestion
          WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Link a suggestion row to the draft asset it was accepted into.
pub async fn suggestion_link_asset_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    asset_id: Uuid,
) -> Result<SuggestionRecord, AuthoringStoreError> {
    let sql = format!(
        "UPDATE authoring_suggestion
            SET asset_id = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND asset_id IS NULL
          RETURNING {COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(asset_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AuthoringStoreError::NotFound(
            "unaccepted authoring suggestion",
        ))
}

/// The draft an accepted suggestion produces (`kind`, `key`, `payload`).
#[derive(Clone, Debug)]
pub struct DraftSpec {
    /// One of [`super::ASSET_KINDS`].
    pub kind: &'static str,
    /// The asset key.
    pub key: String,
    /// The asset payload object.
    pub payload: Value,
}

/// The canonical field path for a suggestion's model-supplied field name, or `None` when the
/// field names no tenant asset family.
pub fn canonical_field_path(raw: &str) -> Option<&'static str> {
    let normalized = raw
        .trim()
        .to_ascii_lowercase()
        .replace(['-', '.', ' ', '/'], "_");
    let stripped = normalized
        .strip_prefix("catalogue_")
        .or_else(|| normalized.strip_prefix("catalog_"))
        .or_else(|| normalized.strip_prefix("asset_"))
        .or_else(|| normalized.strip_prefix("organisation_"))
        .or_else(|| normalized.strip_prefix("org_"))
        .unwrap_or(normalized.as_str());
    let base = ["_key", "_code", "_name", "_id"]
        .into_iter()
        .find_map(|suffix| stripped.strip_suffix(suffix))
        .unwrap_or(stripped);
    match base {
        "industry" | "industries" => Some("industry"),
        "department" | "departments" => Some("department"),
        "job" | "jobs" | "job_catalogue" | "position" | "positions" => Some("job_catalogue"),
        "capability" | "capabilities" | "capability_domain" | "capability_domains" | "domain"
        | "domains" => Some("capability_domain"),
        "project_template" | "project_templates" | "template" | "templates" => {
            Some("project_template")
        }
        _ => None,
    }
}

/// The catalogue member `kind` validates, from the snapshot.
pub fn catalogue_member<'a>(snapshot: &'a CatalogueSnapshot, field_path: &str) -> &'a [String] {
    match field_path {
        "industry" => &snapshot.industries,
        "department" => &snapshot.departments,
        "job_catalogue" => &snapshot.jobs,
        "capability_domain" => &snapshot.capability_domains,
        "project_template" => &snapshot.project_templates,
        _ => &[],
    }
}

/// Extract the catalogue key/name a candidate value names, as a trimmed string.
pub fn suggestion_key(value: &Value) -> Option<String> {
    let raw = match value {
        Value::String(text) => text.as_str(),
        Value::Object(map) => ["key", "code", "job_key", "name", "title", "value"]
            .into_iter()
            .find_map(|field| map.get(field).and_then(Value::as_str))?,
        _ => return None,
    };
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// Map a stored suggestion into the draft `asset_draft_tx` writes. Never publishes.
pub fn suggestion_draft_spec(suggestion: &SuggestionRecord) -> Result<DraftSpec, AuthoringError> {
    let Some(field_path) = canonical_field_path(&suggestion.field_path) else {
        return Err(AuthoringError::SuggestionUndraftable {
            field_path: suggestion.field_path.clone(),
        });
    };
    let Some(key_text) = suggestion_key(&suggestion.value) else {
        return Err(AuthoringError::SuggestionUndraftable {
            field_path: suggestion.field_path.clone(),
        });
    };
    let str_field = |name: &str| -> Option<String> {
        suggestion
            .value
            .as_object()
            .and_then(|map| map.get(name))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    let object_payload = || -> Value {
        suggestion
            .value
            .as_object()
            .map(|map| Value::Object(map.clone()))
            .unwrap_or_else(|| json!({}))
    };
    let (kind, key, payload) = match field_path {
        "industry" => {
            let mut payload = object_payload();
            if payload.get("name").is_none() {
                payload["name"] = json!(key_text);
            }
            ("industry", key_text, payload)
        }
        "department" => {
            let mut payload = object_payload();
            if payload.get("name").is_none() {
                payload["name"] = json!(key_text);
            }
            let key = super::slug_key(&key_text, "department");
            ("department", key, payload)
        }
        "job_catalogue" => {
            let mut payload = object_payload();
            if payload.get("title").is_none() {
                payload["title"] = json!(str_field("name").unwrap_or_else(|| key_text.clone()));
            }
            if payload.get("family").is_none() {
                payload["family"] = json!("operations");
            }
            ("job", key_text, payload)
        }
        "capability_domain" => {
            let mut payload = object_payload();
            if payload.get("code").is_none() {
                payload["code"] = json!(key_text);
            }
            if payload.get("label").is_none() {
                payload["label"] = json!(str_field("name").unwrap_or_else(|| key_text.clone()));
            }
            ("capability", key_text, payload)
        }
        "project_template" => {
            let mut payload = object_payload();
            if payload.get("title").is_none() {
                payload["title"] = json!(str_field("name").unwrap_or_else(|| key_text.clone()));
            }
            if payload.get("project_type_code").is_none() {
                payload["project_type_code"] = json!(key_text);
            }
            ("project_template", key_text, payload)
        }
        _ => {
            return Err(AuthoringError::SuggestionUndraftable {
                field_path: suggestion.field_path.clone(),
            });
        }
    };
    Ok(DraftSpec { kind, key, payload })
}
