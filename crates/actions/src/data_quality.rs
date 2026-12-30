#![forbid(unsafe_code)]
//! Data quality rules, read-time measures and data incidents: `data.quality_rule_set|list|
//! measure` and `data.incident_open|close|list` (conveyor#2782, C2 H1-D2; DA-R10).
//!
//! Every measure is computed at read time from the target table's rows in SQL (SPEC_V2 D37):
//! no stored metric or measure table exists. Thresholds are versioned rows mirroring
//! `metric_threshold`; a breach records a data incident (returned by the measure itself and
//! listed by `data.incident_list`). A systemic breach's incident may close only with a `kata`
//! linked (the improvement path); an incident may also link a `project_register_item`, never a
//! second incident store.

use std::sync::OnceLock;

use chrono::{DateTime, Utc};
use conveyor_store as store;
use conveyor_store::data_quality::{
    DataQualityStoreError, IncidentRecord, NewIncident, NewRule, QualityRuleRecord,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The catalogued table/column inventory a rule targets.
const CATALOGUE_JSON: &str = include_str!("../../../docs/design/architecture/data-entities.json");

const RULE_KINDS: [&str; 3] = ["not_null", "unique", "row_count"];
const COMPARISONS: [&str; 6] = ["lt", "lte", "gt", "gte", "eq", "ne"];
const INCIDENT_KINDS: [&str; 2] = ["quality_breach", "defect"];
const SEVERITIES: [&str; 4] = ["low", "medium", "high", "critical"];
const INCIDENT_STATUSES: [&str; 2] = ["open", "closed"];

fn catalogue() -> Result<&'static Value, ActionError> {
    static PARSED: OnceLock<Result<Value, ()>> = OnceLock::new();
    match PARSED.get_or_init(|| serde_json::from_str(CATALOGUE_JSON).map_err(|_| ())) {
        Ok(value) => Ok(value),
        Err(_) => Err(ActionError::internal()),
    }
}

fn dq_error(error: DataQualityStoreError, action: &str) -> ActionError {
    match error {
        DataQualityStoreError::Conflict => ActionError::new(
            409,
            "threshold_version_conflict",
            "the data quality rule or threshold changed concurrently; re-read and retry",
        ),
        DataQualityStoreError::InvalidTarget(detail) => {
            invalid("target_table", "invalid_value", detail)
        }
        DataQualityStoreError::Database(error) => store_error(error, action),
    }
}

fn valid_rule_key(value: &str) -> bool {
    let bytes = value.as_bytes();
    (2..=80).contains(&bytes.len())
        && bytes[0].is_ascii_lowercase()
        && bytes.iter().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(*b, b'_' | b'.' | b'-')
        })
}

/// Validate a rule's target against the embedded `data-entities/v2` catalogue.
fn validate_target(kind: &str, table: &str, column: Option<&str>) -> Result<(), ActionError> {
    if !RULE_KINDS.contains(&kind) {
        return Err(invalid(
            "kind",
            "invalid_value",
            format!("unknown quality rule kind {kind:?}; expected not_null, unique or row_count"),
        ));
    }
    let catalogue = catalogue()?;
    let entry = catalogue
        .get("entities")
        .and_then(Value::as_array)
        .and_then(|entities| {
            entities
                .iter()
                .find(|entry| entry.get("table").and_then(Value::as_str) == Some(table))
        })
        .ok_or_else(|| {
            invalid(
                "target_table",
                "invalid_value",
                format!("table {table:?} is not in the catalogued table inventory"),
            )
        })?;
    match kind {
        "row_count" => {
            if column.is_some() {
                return Err(invalid(
                    "target_column",
                    "invalid_value",
                    "row_count is a table-level rule; target_column must be omitted",
                ));
            }
        }
        "not_null" | "unique" => {
            let Some(column) = column else {
                return Err(invalid(
                    "target_column",
                    "required",
                    format!("{kind} requires a target_column"),
                ));
            };
            let exists = entry
                .get("columns")
                .and_then(Value::as_array)
                .is_some_and(|columns| {
                    columns
                        .iter()
                        .any(|item| item.get("name").and_then(Value::as_str) == Some(column))
                });
            if !exists {
                return Err(invalid(
                    "target_column",
                    "invalid_value",
                    format!("column {table}.{column} is not in the catalogued column inventory"),
                ));
            }
        }
        _ => unreachable!("RULE_KINDS checked above"),
    }
    Ok(())
}

fn valid_comparison(value: &str) -> bool {
    COMPARISONS.contains(&value)
}

/// Whether the measured value satisfies the threshold: `measured <comparison> threshold`.
fn passes(comparison: &str, measured: f64, threshold: f64) -> bool {
    match comparison {
        "lt" => measured < threshold,
        "lte" => measured <= threshold,
        "gt" => measured > threshold,
        "gte" => measured >= threshold,
        "eq" => measured == threshold,
        "ne" => measured != threshold,
        _ => false,
    }
}

/// Whether a new threshold loosens the current one: it accepts a value the current one rejects.
fn loosens((comparison, value): (&str, f64), (current_comparison, current): (&str, f64)) -> bool {
    let within = match (comparison, current_comparison) {
        // One accepted value: the current threshold must accept it too.
        ("eq", _) => passes(current_comparison, value, current),
        // The current threshold rejects one value: the new one must reject it as well.
        (_, "ne") => !passes(comparison, current, value),
        ("lt" | "lte", "lt" | "lte") => {
            value < current
                || (value == current && (comparison == "lt" || current_comparison == "lte"))
        }
        ("gt" | "gte", "gt" | "gte") => {
            value > current
                || (value == current && (comparison == "gt" || current_comparison == "gte"))
        }
        _ => false,
    };
    !within
}

/// Refuse a looser threshold that has no measured evidence, before anything is written.
///
/// The rule is `metrics.threshold_update`'s: the evidence is measured here, never taken from the
/// caller. The caller names the recorded breach, and the rule must still measure as breached
/// against the threshold in force.
async fn require_loosening_evidence(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    rule: &QualityRuleRecord,
    same_target: bool,
    evidence_incident_id: Option<Uuid>,
) -> Result<(), ActionError> {
    let (Some(version), Some(comparison), Some(threshold_value)) = (
        rule.threshold_version,
        rule.comparison.as_deref(),
        rule.threshold_value,
    ) else {
        return Ok(());
    };
    let unmeasured = |reason: &str| {
        ActionError::new(
            409,
            "threshold_unmeasured",
            format!(
                "{}: the new threshold of {:?} is looser than version {version} \
                 ({comparison} {threshold_value}), and {reason}; loosening a threshold requires \
                 measured evidence",
                ctx.action, rule.key
            ),
        )
    };
    let Some(incident_id) = evidence_incident_id else {
        return Err(unmeasured("threshold.evidence_incident_id names no breach"));
    };
    let incident = store::data_quality::get_incident_tx(&mut *conn, ctx.tenant, incident_id)
        .await
        .map_err(|error| dq_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found(&format!("data incident {incident_id}")))?;
    if incident.rule_id != Some(rule.id) || incident.kind != "quality_breach" {
        return Err(unmeasured(
            "the named incident is not a breach of this rule",
        ));
    }
    if !same_target {
        return Err(unmeasured(
            "the named breach was measured on another target",
        ));
    }
    let measured = store::data_quality::measure_rule_tx(&mut *conn, ctx.tenant, rule)
        .await
        .map_err(|error| dq_error(error, ctx.action))?;
    if passes(comparison, measured, threshold_value) {
        return Err(unmeasured(&format!(
            "the rule now measures {measured}, which passes"
        )));
    }
    Ok(())
}

// ── shapes ──────────────────────────────────────────────────────────────────────────────

/// A rule's latest threshold version as the reads return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QualityThresholdOut {
    /// Monotonic version of the threshold row.
    pub version: i64,
    /// `lt | lte | gt | gte | eq | ne`.
    pub comparison: String,
    /// The threshold bound.
    pub threshold_value: f64,
}

/// One data quality rule as `data.quality_rule_set|list` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QualityRuleOut {
    /// Row id.
    pub id: String,
    /// Tenant-stable rule key.
    pub key: String,
    /// `not_null | unique | row_count`.
    pub kind: String,
    /// Catalogued target table.
    pub target_table: String,
    /// Catalogued target column for not_null/unique, absent for row_count.
    pub target_column: Option<String>,
    /// The accountable owner.
    pub owner: String,
    /// Authored description.
    pub description: String,
    /// Whether a breach is systemic (and its incident must link a kata on close).
    pub systemic: bool,
    /// Whether the rule is active.
    pub active: bool,
    /// Latest threshold version, when one is configured.
    pub threshold_version: Option<i64>,
    /// Latest threshold comparison.
    pub comparison: Option<String>,
    /// Latest threshold value.
    pub threshold_value: Option<f64>,
    /// Who set the rule.
    pub created_by: Option<String>,
    /// When the rule was created.
    pub created_at: DateTime<Utc>,
    /// When the rule was last updated.
    pub updated_at: DateTime<Utc>,
}

/// The threshold supplied by `data.quality_rule_set`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QualityThresholdIn {
    /// `lt | lte | gt | gte | eq | ne`; the rule passes when `measured <comparison> value`.
    pub comparison: String,
    /// The threshold bound.
    pub value: f64,
    /// Optional note on this version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The recorded breach incident of this rule; required when the new threshold accepts a
    /// value the current version rejects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_incident_id: Option<Uuid>,
}

/// `data.quality_rule_set`'s input. An existing rule is updated by key; the threshold, when
/// supplied, is appended as the next version, never edited in place.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QualityRuleSetIn {
    /// Stable rule key.
    pub key: String,
    /// `not_null | unique | row_count`.
    pub kind: String,
    /// Catalogued target table.
    pub target_table: String,
    /// Catalogued target column (required for not_null/unique, omitted for row_count).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_column: Option<String>,
    /// The accountable owner.
    pub owner: String,
    /// Authored description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether a breach is systemic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub systemic: Option<bool>,
    /// Whether the rule is active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// A new threshold version to append, when setting or changing the threshold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold: Option<QualityThresholdIn>,
}

/// `data.quality_rule_list`'s filter.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct QualityRuleListIn {
    /// Only rules of this kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Only rules targeting this table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_table: Option<String>,
    /// Only active or inactive rules.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}

/// `data.quality_rule_list`'s output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QualityRuleListOut {
    /// The matching rules, newest first.
    pub rules: Vec<QualityRuleOut>,
}

/// `data.quality_rule_measure`'s input. Name one rule by id or key; omit both to measure every
/// active rule.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QualityRuleMeasureIn {
    /// One rule by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<Uuid>,
    /// One rule by key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

/// One measure computed read time from the target rows.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QualityMeasureOut {
    /// The measured rule's id.
    pub rule_id: String,
    /// The measured rule's key.
    pub key: String,
    /// `not_null | unique | row_count`.
    pub kind: String,
    /// The measured table.
    pub target_table: String,
    /// The measured column, when the rule is column-level.
    pub target_column: Option<String>,
    /// Whether a breach is systemic.
    pub systemic: bool,
    /// The value computed from the target table's rows at read time.
    pub value: f64,
    /// The threshold comparison evaluated against.
    pub comparison: String,
    /// The threshold bound evaluated against.
    pub threshold_value: f64,
    /// The threshold version evaluated against.
    pub threshold_version: i64,
    /// True when the measured value does not satisfy the threshold.
    pub breached: bool,
    /// When the measure was taken.
    pub measured_at: DateTime<Utc>,
    /// The recorded open incident this breach names, when breached.
    pub incident_id: Option<String>,
    /// The recorded incident, when breached.
    pub incident: Option<IncidentOut>,
}

/// `data.quality_rule_measure`'s output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QualityMeasureListOut {
    /// One measure per evaluated rule.
    pub measures: Vec<QualityMeasureOut>,
    /// True when any evaluated rule breached its threshold.
    pub breached: bool,
}

/// One data incident as the reads and writes return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IncidentOut {
    /// Row id.
    pub id: String,
    /// The breached rule, when the incident came from a rule.
    pub rule_id: Option<String>,
    /// `quality_breach | defect`.
    pub kind: String,
    /// Short title.
    pub title: String,
    /// Detail text.
    pub detail: String,
    /// The accountable owner.
    pub owner: String,
    /// `low | medium | high | critical`.
    pub severity: String,
    /// Whether the incident is systemic.
    pub systemic: bool,
    /// `open | closed`.
    pub status: String,
    /// Recorded breach evidence (observed value, threshold version, target).
    pub evidence: Value,
    /// Linked programme register item, when any.
    pub project_register_item_id: Option<String>,
    /// Linked improvement kata, when any.
    pub kata_id: Option<String>,
    /// Linked C1 improvement baseline (`improvement_baseline.id`), when a systemic incident
    /// joins the improvement loop (H3-D2); recorded in `evidence.improvement_baseline_id`.
    pub improvement_baseline_id: Option<String>,
    /// Resolution text; non-empty when closed.
    pub resolution: String,
    /// Who closed the incident, when closed.
    pub closed_by: Option<String>,
    /// When the incident was closed, when closed.
    pub closed_at: Option<DateTime<Utc>>,
    /// Who opened the incident.
    pub created_by: Option<String>,
    /// When the incident was opened.
    pub created_at: DateTime<Utc>,
    /// When the incident was last updated.
    pub updated_at: DateTime<Utc>,
}

/// `data.incident_open`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IncidentOpenIn {
    /// Short title.
    pub title: String,
    /// The accountable owner.
    pub owner: String,
    /// Detail text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// `quality_breach` (default) or `defect`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// `low | medium | high | critical`; default `medium`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    /// Systemic flag; defaults to the rule's own flag when a rule is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub systemic: Option<bool>,
    /// The quality rule this incident belongs to, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<Uuid>,
    /// Link an existing project register item, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_register_item_id: Option<Uuid>,
    /// Link an existing kata, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kata_id: Option<Uuid>,
    /// Link an existing C1 improvement baseline (`improvement_baseline`), when a systemic
    /// incident joins the improvement loop. Refused for a non-systemic incident.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub improvement_baseline_id: Option<Uuid>,
    /// Breach context as a JSON object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<Value>,
}

/// `data.incident_close`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IncidentCloseIn {
    /// The incident to resolve.
    pub incident_id: Uuid,
    /// How the incident was resolved.
    pub resolution: String,
    /// The improvement kata to link (required to close a systemic incident).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kata_id: Option<Uuid>,
    /// A project register item to link, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_register_item_id: Option<Uuid>,
    /// The C1 improvement baseline to link, when the systemic incident joins the improvement
    /// loop (H3-D2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub improvement_baseline_id: Option<Uuid>,
}

/// `data.incident_list`'s filter.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct IncidentListIn {
    /// Only `open` or `closed` incidents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Only systemic or non-systemic incidents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub systemic: Option<bool>,
    /// Only incidents for this rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<Uuid>,
}

/// `data.incident_list`'s output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IncidentListOut {
    /// The matching incidents, newest first.
    pub incidents: Vec<IncidentOut>,
}

fn rule_out(rule: &QualityRuleRecord) -> QualityRuleOut {
    QualityRuleOut {
        id: rule.id.to_string(),
        key: rule.key.clone(),
        kind: rule.kind.clone(),
        target_table: rule.target_table.clone(),
        target_column: rule.target_column.clone(),
        owner: rule.owner.clone(),
        description: rule.description.clone(),
        systemic: rule.systemic,
        active: rule.active,
        threshold_version: rule.threshold_version,
        comparison: rule.comparison.clone(),
        threshold_value: rule.threshold_value,
        created_by: rule.created_by.map(|id| id.to_string()),
        created_at: rule.created_at,
        updated_at: rule.updated_at,
    }
}

fn incident_out(incident: &IncidentRecord) -> IncidentOut {
    IncidentOut {
        id: incident.id.to_string(),
        rule_id: incident.rule_id.map(|id| id.to_string()),
        kind: incident.kind.clone(),
        title: incident.title.clone(),
        detail: incident.detail.clone(),
        owner: incident.owner.clone(),
        severity: incident.severity.clone(),
        systemic: incident.systemic,
        status: incident.status.clone(),
        evidence: incident.evidence.clone(),
        project_register_item_id: incident.project_register_item_id.map(|id| id.to_string()),
        kata_id: incident.kata_id.map(|id| id.to_string()),
        improvement_baseline_id: incident
            .evidence
            .get("improvement_baseline_id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
        resolution: incident.resolution.clone(),
        closed_by: incident.closed_by.map(|id| id.to_string()),
        closed_at: incident.closed_at,
        created_by: incident.created_by.map(|id| id.to_string()),
        created_at: incident.created_at,
        updated_at: incident.updated_at,
    }
}

// ── quality rules ───────────────────────────────────────────────────────────────────────

/// Create or update a data quality rule and optionally append a new threshold version.
#[crate::action(
    name = "data.quality_rule_set",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_quality_rule_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QualityRuleSetIn,
) -> Result<HandlerOutput<QualityRuleOut>, ActionError> {
    let action = "data.quality_rule_set";
    let key = input.key.trim().to_owned();
    if !valid_rule_key(&key) {
        return Err(invalid(
            "key",
            "invalid_value",
            "key must match ^[a-z][a-z0-9_.-]{1,79}$",
        ));
    }
    let kind = input.kind.trim().to_owned();
    let target_table = input.target_table.trim().to_owned();
    let target_column = input
        .target_column
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    validate_target(&kind, &target_table, target_column.as_deref())?;

    let owner = input.owner.trim().to_owned();
    if owner.is_empty() {
        return Err(invalid("owner", "required", "must not be empty"));
    }
    let description = input
        .description
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();

    let threshold = match input.threshold {
        Some(threshold) => {
            let comparison = threshold.comparison.trim().to_owned();
            if !valid_comparison(&comparison) {
                return Err(invalid(
                    "threshold.comparison",
                    "invalid_value",
                    "expected one of lt, lte, gt, gte, eq, ne",
                ));
            }
            if !threshold.value.is_finite() {
                return Err(invalid(
                    "threshold.value",
                    "invalid_value",
                    "threshold value must be finite",
                ));
            }
            let note = threshold
                .note
                .as_deref()
                .map(str::trim)
                .unwrap_or_default()
                .to_owned();
            Some((
                comparison,
                threshold.value,
                note,
                threshold.evidence_incident_id,
            ))
        }
        None => None,
    };

    // RQ-09: the check runs before the upsert, so a refusal leaves the rule and its threshold as
    // they were. Only a version that really loosened keeps the evidence reference.
    let mut loosening_evidence = None;
    if let Some((comparison, value, _, evidence_incident_id)) = &threshold
        && let Some(current) = store::data_quality::lock_rule_by_key_tx(&mut *tx, ctx.tenant, &key)
            .await
            .map_err(|error| dq_error(error, action))?
        && let (Some(current_comparison), Some(current_value)) =
            (current.comparison.as_deref(), current.threshold_value)
        && loosens(
            (comparison.as_str(), *value),
            (current_comparison, current_value),
        )
    {
        let same_target = current.kind == kind
            && current.target_table == target_table
            && current.target_column == target_column;
        require_loosening_evidence(&mut *tx, &ctx, &current, same_target, *evidence_incident_id)
            .await?;
        loosening_evidence = *evidence_incident_id;
    }

    let rule = store::data_quality::upsert_rule_tx(
        &mut *tx,
        ctx.tenant,
        NewRule {
            key: &key,
            kind: &kind,
            target_table: &target_table,
            target_column: target_column.as_deref(),
            owner: &owner,
            description: &description,
            systemic: input.systemic.unwrap_or(false),
            active: input.active.unwrap_or(true),
            created_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| dq_error(error, action))?;

    if let Some((comparison, value, note, _)) = threshold {
        store::data_quality::insert_threshold_tx(
            &mut *tx,
            ctx.tenant,
            rule.id,
            &comparison,
            value,
            &note,
            loosening_evidence,
            Some(ctx.actor_id),
        )
        .await
        .map_err(|error| dq_error(error, action))?;
    }

    let updated = store::data_quality::get_rule_tx(&mut *tx, ctx.tenant, rule.id)
        .await
        .map_err(|error| dq_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found(&format!("data quality rule {key}")))?;
    Ok(HandlerOutput::ok(rule_out(&updated)))
}

/// List the tenant's data quality rules with their latest threshold version.
#[crate::action(
    name = "data.quality_rule_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_quality_rule_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QualityRuleListIn,
) -> Result<HandlerOutput<QualityRuleListOut>, ActionError> {
    let kind = input
        .kind
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(kind) = kind
        && !RULE_KINDS.contains(&kind)
    {
        return Err(invalid(
            "kind",
            "invalid_value",
            "expected one of not_null, unique, row_count",
        ));
    }
    let target_table = input
        .target_table
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let rows =
        store::data_quality::list_rules_tx(&mut *tx, ctx.tenant, kind, target_table, input.active)
            .await
            .map_err(|error| dq_error(error, "data.quality_rule_list"))?;
    Ok(HandlerOutput::ok(QualityRuleListOut {
        rules: rows.iter().map(rule_out).collect(),
    }))
}

/// Measure one rule (by id or key) or every active rule, computing each value read time from
/// the target rows in SQL. A breach returns the recorded open data incident, opening it once
/// when none is open.
#[crate::action(
    name = "data.quality_rule_measure",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_quality_rule_measure(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QualityRuleMeasureIn,
) -> Result<HandlerOutput<QualityMeasureListOut>, ActionError> {
    let action = "data.quality_rule_measure";
    let key = input
        .key
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if input.rule_id.is_some() && key.is_some() {
        return Err(invalid(
            "rule_id",
            "invalid_value",
            "name either rule_id or key, not both",
        ));
    }
    let single = input.rule_id.is_some() || key.is_some();
    let rules = if let Some(rule_id) = input.rule_id {
        vec![
            store::data_quality::get_rule_tx(&mut *tx, ctx.tenant, rule_id)
                .await
                .map_err(|error| dq_error(error, action))?
                .ok_or_else(|| {
                    ActionError::resource_not_found(&format!("data quality rule {rule_id}"))
                })?,
        ]
    } else if let Some(key) = key {
        vec![
            store::data_quality::get_rule_by_key_tx(&mut *tx, ctx.tenant, &key)
                .await
                .map_err(|error| dq_error(error, action))?
                .ok_or_else(|| {
                    ActionError::resource_not_found(&format!("data quality rule {key:?}"))
                })?,
        ]
    } else {
        store::data_quality::list_rules_tx(&mut *tx, ctx.tenant, None, None, Some(true))
            .await
            .map_err(|error| dq_error(error, action))?
    };

    let mut measures = Vec::with_capacity(rules.len());
    let mut any_breach = false;
    for rule in rules {
        let (Some(version), Some(comparison), Some(threshold_value)) = (
            rule.threshold_version,
            rule.comparison.clone(),
            rule.threshold_value,
        ) else {
            if single {
                return Err(ActionError::new(
                    422,
                    "quality_rule_no_threshold",
                    format!(
                        "data quality rule {:?} has no threshold version; set one with \
                         data.quality_rule_set",
                        rule.key
                    ),
                ));
            }
            continue;
        };
        let value = store::data_quality::measure_rule_tx(&mut *tx, ctx.tenant, &rule)
            .await
            .map_err(|error| dq_error(error, action))?;
        let breached = !passes(&comparison, value, threshold_value);
        let measured_at = Utc::now();
        let mut incident_id = None;
        let mut incident = None;
        if breached {
            any_breach = true;
            let recorded = match store::data_quality::find_open_incident_for_rule_tx(
                &mut *tx, ctx.tenant, rule.id,
            )
            .await
            .map_err(|error| dq_error(error, action))?
            {
                Some(existing) => existing,
                None => {
                    let evidence = json!({
                        "value": value,
                        "comparison": comparison,
                        "threshold_value": threshold_value,
                        "threshold_version": version,
                        "target_table": rule.target_table,
                        "target_column": rule.target_column,
                        "measured_at": measured_at.to_rfc3339(),
                    });
                    let title = format!("data quality breach: {}", rule.key);
                    let detail = match rule.target_column.as_deref() {
                        Some(column) => format!(
                            "{} measured {value} on {}.{column}; threshold v{version} \
                                 requires {comparison} {threshold_value}",
                            rule.kind, rule.target_table
                        ),
                        None => format!(
                            "{} measured {value} on {}; threshold v{version} requires \
                                 {comparison} {threshold_value}",
                            rule.kind, rule.target_table
                        ),
                    };
                    store::data_quality::insert_incident_tx(
                        &mut *tx,
                        ctx.tenant,
                        NewIncident {
                            rule_id: Some(rule.id),
                            kind: "quality_breach",
                            title: &title,
                            detail: &detail,
                            owner: &rule.owner,
                            severity: if rule.systemic { "high" } else { "medium" },
                            systemic: rule.systemic,
                            evidence: &evidence,
                            project_register_item_id: None,
                            kata_id: None,
                            created_by: Some(ctx.actor_id),
                        },
                    )
                    .await
                    .map_err(|error| dq_error(error, action))?
                }
            };
            incident_id = Some(recorded.id.to_string());
            incident = Some(incident_out(&recorded));
        }
        measures.push(QualityMeasureOut {
            rule_id: rule.id.to_string(),
            key: rule.key,
            kind: rule.kind,
            target_table: rule.target_table,
            target_column: rule.target_column,
            systemic: rule.systemic,
            value,
            comparison,
            threshold_value,
            threshold_version: version,
            breached,
            measured_at,
            incident_id,
            incident,
        });
    }
    Ok(HandlerOutput::ok(QualityMeasureListOut {
        measures,
        breached: any_breach,
    }))
}

// ── data incidents ──────────────────────────────────────────────────────────────────────

/// Open a data incident for a breach or defect, optionally linked to a rule, a project
/// register item and/or a kata.
#[crate::action(
    name = "data.incident_open",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_incident_open(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IncidentOpenIn,
) -> Result<HandlerOutput<IncidentOut>, ActionError> {
    let action = "data.incident_open";
    let title = input.title.trim().to_owned();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    let owner = input.owner.trim().to_owned();
    if owner.is_empty() {
        return Err(invalid("owner", "required", "must not be empty"));
    }
    let kind = input
        .kind
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("quality_breach")
        .to_owned();
    if !INCIDENT_KINDS.contains(&kind.as_str()) {
        return Err(invalid(
            "kind",
            "invalid_value",
            "expected quality_breach or defect",
        ));
    }
    let severity = input
        .severity
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("medium")
        .to_owned();
    if !SEVERITIES.contains(&severity.as_str()) {
        return Err(invalid(
            "severity",
            "invalid_value",
            "expected low, medium, high or critical",
        ));
    }
    let detail = input
        .detail
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    let mut evidence = match input.evidence {
        Some(value) if value.is_object() => value,
        Some(_) => {
            return Err(invalid(
                "evidence",
                "invalid_value",
                "evidence must be a JSON object",
            ));
        }
        None => json!({}),
    };

    let rule = match input.rule_id {
        Some(rule_id) => Some(
            store::data_quality::get_rule_tx(&mut *tx, ctx.tenant, rule_id)
                .await
                .map_err(|error| dq_error(error, action))?
                .ok_or_else(|| {
                    ActionError::resource_not_found(&format!("data quality rule {rule_id}"))
                })?,
        ),
        None => None,
    };
    let systemic = input
        .systemic
        .unwrap_or_else(|| rule.as_ref().is_some_and(|rule| rule.systemic));

    if let Some(kata_id) = input.kata_id {
        let exists = store::data_quality::kata_exists_tx(&mut *tx, ctx.tenant, kata_id)
            .await
            .map_err(|error| dq_error(error, action))?;
        if !exists {
            return Err(ActionError::resource_not_found(&format!("kata {kata_id}")));
        }
    }
    if let Some(item_id) = input.project_register_item_id {
        let exists =
            store::data_quality::project_register_item_exists_tx(&mut *tx, ctx.tenant, item_id)
                .await
                .map_err(|error| dq_error(error, action))?;
        if !exists {
            return Err(ActionError::resource_not_found(&format!(
                "project register item {item_id}"
            )));
        }
    }
    if let Some(baseline_id) = input.improvement_baseline_id {
        if !systemic {
            return Err(ActionError::new(
                422,
                "improvement_baseline_requires_systemic",
                "improvement_baseline_id links a systemic breach into the C1 improvement loop; \
                 mark the incident systemic",
            ));
        }
        let exists =
            store::data_quality::improvement_baseline_exists_tx(&mut *tx, ctx.tenant, baseline_id)
                .await
                .map_err(|error| dq_error(error, action))?;
        if !exists {
            return Err(ActionError::resource_not_found(&format!(
                "improvement baseline {baseline_id}"
            )));
        }
        evidence["improvement_baseline_id"] = json!(baseline_id.to_string());
    }

    let incident = store::data_quality::insert_incident_tx(
        &mut *tx,
        ctx.tenant,
        NewIncident {
            rule_id: rule.as_ref().map(|rule| rule.id),
            kind: &kind,
            title: &title,
            detail: &detail,
            owner: &owner,
            severity: &severity,
            systemic,
            evidence: &evidence,
            project_register_item_id: input.project_register_item_id,
            kata_id: input.kata_id,
            created_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| dq_error(error, action))?;
    Ok(HandlerOutput::created(incident_out(&incident)))
}

/// Resolve and close a data incident. A systemic incident must link its improvement kata;
/// the close records who closed it, when and how.
#[crate::action(
    name = "data.incident_close",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_incident_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IncidentCloseIn,
) -> Result<HandlerOutput<IncidentOut>, ActionError> {
    let action = "data.incident_close";
    let resolution = input.resolution.trim().to_owned();
    if resolution.is_empty() {
        return Err(invalid("resolution", "required", "must not be empty"));
    }
    let incident = store::data_quality::get_incident_tx(&mut *tx, ctx.tenant, input.incident_id)
        .await
        .map_err(|error| dq_error(error, action))?
        .ok_or_else(|| {
            ActionError::resource_not_found(&format!("data incident {}", input.incident_id))
        })?;
    if incident.status == "closed" {
        return Err(ActionError::new(
            409,
            "data_incident_already_closed",
            format!("data incident {} is already closed", incident.id),
        ));
    }
    let effective_kata = input.kata_id.or(incident.kata_id);
    if incident.systemic && effective_kata.is_none() {
        return Err(ActionError::new(
            422,
            "systemic_incident_requires_kata",
            format!(
                "data incident {} is systemic; closing it must link the improvement kata \
                 (kata_id)",
                incident.id
            ),
        ));
    }
    if let Some(kata_id) = input.kata_id {
        let exists = store::data_quality::kata_exists_tx(&mut *tx, ctx.tenant, kata_id)
            .await
            .map_err(|error| dq_error(error, action))?;
        if !exists {
            return Err(ActionError::resource_not_found(&format!("kata {kata_id}")));
        }
    }
    if let Some(item_id) = input.project_register_item_id {
        let exists =
            store::data_quality::project_register_item_exists_tx(&mut *tx, ctx.tenant, item_id)
                .await
                .map_err(|error| dq_error(error, action))?;
        if !exists {
            return Err(ActionError::resource_not_found(&format!(
                "project register item {item_id}"
            )));
        }
    }
    if let Some(baseline_id) = input.improvement_baseline_id {
        if !incident.systemic {
            return Err(ActionError::new(
                422,
                "improvement_baseline_requires_systemic",
                "improvement_baseline_id links a systemic breach into the C1 improvement loop; \
                 this incident is not systemic",
            ));
        }
        let exists =
            store::data_quality::improvement_baseline_exists_tx(&mut *tx, ctx.tenant, baseline_id)
                .await
                .map_err(|error| dq_error(error, action))?;
        if !exists {
            return Err(ActionError::resource_not_found(&format!(
                "improvement baseline {baseline_id}"
            )));
        }
    }

    let closed = store::data_quality::close_incident_tx(
        &mut *tx,
        ctx.tenant,
        incident.id,
        &resolution,
        ctx.actor_id,
        input.kata_id,
        input.project_register_item_id,
        input.improvement_baseline_id,
    )
    .await
    .map_err(|error| dq_error(error, action))?
    .ok_or_else(|| {
        ActionError::resource_not_found(&format!("data incident {}", input.incident_id))
    })?;
    Ok(HandlerOutput::ok(incident_out(&closed)))
}

/// List the tenant's data incidents, optionally narrowed by status, systemic flag and rule.
#[crate::action(
    name = "data.incident_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_incident_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IncidentListIn,
) -> Result<HandlerOutput<IncidentListOut>, ActionError> {
    let status = input
        .status
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(status) = status
        && !INCIDENT_STATUSES.contains(&status)
    {
        return Err(invalid(
            "status",
            "invalid_value",
            "expected open or closed",
        ));
    }
    let rows = store::data_quality::list_incidents_tx(
        &mut *tx,
        ctx.tenant,
        status,
        input.systemic,
        input.rule_id,
    )
    .await
    .map_err(|error| dq_error(error, "data.incident_list"))?;
    Ok(HandlerOutput::ok(IncidentListOut {
        incidents: rows.iter().map(incident_out).collect(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_comparisons_and_key_validation() {
        assert!(passes("lte", 0.0, 0.0));
        assert!(!passes("lte", 1.0, 0.0));
        assert!(passes("gte", 5.0, 5.0));
        assert!(!passes("gte", 1.0, 5.0));
        assert!(passes("lt", 1.0, 2.0));
        assert!(passes("ne", 1.0, 2.0));
        assert!(valid_rule_key("project_repo_url_not_null"));
        assert!(!valid_rule_key("Bad Key"));
        assert!(!valid_rule_key(""));
    }

    #[test]
    fn a_threshold_loosens_when_it_accepts_a_value_the_current_one_rejects() {
        for (new, current) in [
            (("lte", 5.0), ("lte", 0.0)),
            (("lte", 1.0), ("lt", 1.0)),
            (("gte", 1.0), ("gte", 5.0)),
            (("gte", 5.0), ("gt", 5.0)),
            (("gte", 0.0), ("lte", 0.0)),
            (("eq", 3.0), ("lte", 0.0)),
            (("lte", 0.0), ("eq", 0.0)),
            (("ne", 1.0), ("lte", 0.0)),
            (("lte", 5.0), ("ne", 3.0)),
            (("ne", 2.0), ("ne", 3.0)),
        ] {
            assert!(loosens(new, current), "{new:?} loosens {current:?}");
        }
        for (new, current) in [
            (("lte", 0.0), ("lte", 0.0)),
            (("lte", 0.0), ("lte", 5.0)),
            (("lt", 1.0), ("lte", 1.0)),
            (("gte", 6.0), ("gte", 5.0)),
            (("eq", 0.0), ("lte", 0.0)),
            (("lt", 3.0), ("ne", 3.0)),
            (("ne", 3.0), ("ne", 3.0)),
        ] {
            assert!(
                !loosens(new, current),
                "{new:?} does not loosen {current:?}"
            );
        }
    }
}
