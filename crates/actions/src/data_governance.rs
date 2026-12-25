#![forbid(unsafe_code)]
//! Data governance: ownership, classification and retention policy rows (conveyor#2782,
//! C2/H1-D1; the served surface #2796 reads).
//!
//! `data.ownership_set|list`, `data.classification_set|list` and `data.retention_set|list`
//! drive the tenant-scoped governance tables `data_asset_ownership`, `data_classification` and
//! `data_retention_policy` over the closed global vocabularies `data_classification_class` and
//! `data_retention_class`. Writes upsert a row carrying the existing approval-state shape
//! (`pending | approved | rejected`; approved requires an approver and timestamp). Reads are
//! granted the same `governance:read` scope as `data.catalog_list`; writes require
//! `governance:write`. List outputs carry `items` (the rows the Data governance screen renders)
//! and the governance coverage read model computed over the embedded catalogue.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use chrono::{DateTime, NaiveDate, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::data_governance::{
    ClassificationRecord, CoverageSubject, CoverageSummary, OwnershipRecord, RetentionPolicyRecord,
};

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

const CATALOGUE_JSON: &str = include_str!("../../../docs/design/architecture/data-entities.json");

fn catalogue() -> Result<&'static Value, ActionError> {
    static PARSED: OnceLock<Result<Value, ()>> = OnceLock::new();
    match PARSED.get_or_init(|| serde_json::from_str(CATALOGUE_JSON).map_err(|_| ())) {
        Ok(value) => Ok(value),
        Err(_) => Err(ActionError::internal()),
    }
}

pub(crate) fn catalogue_subjects() -> Result<Vec<CoverageSubject>, ActionError> {
    let value = catalogue()?;
    let entities = value
        .get("entities")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let field = |entry: &Value, key: &str| {
        entry
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    Ok(entities
        .iter()
        .map(|entry| CoverageSubject {
            table: field(entry, "table"),
            context: field(entry, "context"),
            owner: field(entry, "owner"),
            classification: field(entry, "classification"),
            retention_class: field(entry, "retention_class"),
        })
        .collect())
}

fn catalogue_table(table: &str) -> Option<&'static Value> {
    let value = catalogue().ok()?;
    value
        .get("entities")
        .and_then(Value::as_array)?
        .iter()
        .find(|entry| entry.get("table").and_then(Value::as_str) == Some(table))
}

fn catalogue_has_table(table: &str) -> bool {
    catalogue_table(table).is_some()
}

fn catalogue_has_column(table: &str, column: &str) -> bool {
    catalogue_table(table)
        .and_then(|entry| entry.get("columns"))
        .and_then(Value::as_array)
        .map(|columns| {
            columns
                .iter()
                .any(|item| item.get("name").and_then(Value::as_str) == Some(column))
        })
        .unwrap_or(false)
}

fn catalogue_has_context(context: &str) -> bool {
    catalogue()
        .ok()
        .and_then(|value| value.get("contexts"))
        .and_then(Value::as_object)
        .map(|contexts| contexts.contains_key(context))
        .unwrap_or(false)
}

fn filter(value: &Option<String>) -> Option<&str> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn required<'a>(field: &str, value: &'a str, what: &str) -> Result<&'a str, ActionError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid(
            field,
            "invalid_value",
            format!("{what} must not be empty"),
        ));
    }
    Ok(trimmed)
}

/// `(approval_state, approved_by, approved_at)` as the governance rows carry them.
type ApprovalFields = (String, Option<String>, Option<DateTime<Utc>>);

fn approval(
    state: Option<&str>,
    approved_by: Option<&str>,
    approved_at: Option<DateTime<Utc>>,
) -> Result<ApprovalFields, ActionError> {
    let state = state
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("pending");
    if !matches!(state, "pending" | "approved" | "rejected") {
        return Err(invalid(
            "approval_state",
            "invalid_value",
            "approval_state must be one of pending, approved or rejected",
        ));
    }
    let approved_by = approved_by
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if state == "approved" {
        if approved_by.is_none() {
            return Err(invalid(
                "approved_by",
                "invalid_value",
                "an approved governance row requires approved_by and approved_at",
            ));
        }
        if approved_at.is_none() {
            return Err(invalid(
                "approved_at",
                "invalid_value",
                "an approved governance row requires approved_at",
            ));
        }
        Ok((state.to_owned(), approved_by, approved_at))
    } else {
        // The approval CHECK requires an approved row to carry approver and timestamp; a
        // pending/rejected row carries neither.
        Ok((state.to_owned(), None, None))
    }
}

/// The assurance-calendar review reference a retention or access (classification) governance
/// row may record (H3-D2). It is stored as the existing `compliance_obligation` row with
/// framework `data-governance`, whose `review_at` date the compliance commitments calendar
/// reads; no second calendar store is added.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DataReviewIn {
    /// Next review date on the assurance calendar (`YYYY-MM-DD`).
    pub review_at: NaiveDate,
    /// Accountable reviewer; defaults to the calling user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewer_user_id: Option<Uuid>,
    /// Optional review note recorded on the obligation statement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

fn classification_review_clause(table: &str, column: &str) -> String {
    let column = column.trim();
    if column.is_empty() {
        format!("classification:{table}")
    } else {
        format!("classification:{table}.{column}")
    }
}

fn retention_review_clause(policy: &str) -> String {
    format!("retention:{policy}")
}

/// Record the assurance-calendar review reference for one governance clause, when supplied.
#[allow(clippy::too_many_arguments)]
async fn record_review_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    review: Option<DataReviewIn>,
    clause: String,
    title: String,
) -> Result<Option<NaiveDate>, ActionError> {
    let Some(review) = review else {
        return Ok(None);
    };
    let owner = review.reviewer_user_id.unwrap_or(ctx.actor_id);
    let member = store::data_governance::member_exists_tx(&mut *tx, ctx.tenant, owner)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    if !member {
        return Err(invalid(
            "review.reviewer_user_id",
            "invalid_value",
            "the review owner is not a member of this tenant",
        ));
    }
    let note = review
        .note
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let statement = match note {
        Some(note) => note.to_owned(),
        None => format!("{title} recorded through data governance (H3-D2)."),
    };
    let record = store::data_governance::upsert_data_review_tx(
        &mut *tx,
        ctx.tenant,
        &clause,
        &title,
        &statement,
        owner,
        review.review_at,
    )
    .await
    .map_err(|error| store_error(error, ctx.action))?;
    Ok(Some(record.review_at))
}

async fn review_dates_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: &'static str,
) -> Result<BTreeMap<String, NaiveDate>, ActionError> {
    let rows = store::data_governance::list_data_reviews_tx(&mut *tx, tenant)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(rows
        .into_iter()
        .map(|row| (row.clause, row.review_at))
        .collect())
}

// ── ownership ──────────────────────────────────────────────────────────────────────────────

/// One ownership row as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OwnershipOut {
    /// Row id.
    pub id: String,
    /// `domain | context | table | column`.
    pub scope_kind: String,
    /// Scoped name.
    pub scope_name: String,
    /// Accountable owner.
    pub owner: String,
    /// Responsible steward.
    pub steward: String,
    /// `pending | approved | rejected`.
    pub approval_state: String,
    /// Who approved the row, when approved.
    pub approved_by: Option<String>,
    /// When the row was approved, when approved.
    pub approved_at: Option<String>,
    /// When the row was created.
    pub created_at: String,
    /// When the row last changed.
    pub updated_at: String,
}

fn ownership_out(row: &OwnershipRecord) -> OwnershipOut {
    OwnershipOut {
        id: row.id.to_string(),
        scope_kind: row.scope_kind.clone(),
        scope_name: row.scope_name.clone(),
        owner: row.owner.clone(),
        steward: row.steward.clone(),
        approval_state: row.approval_state.clone(),
        approved_by: row.approved_by.clone(),
        approved_at: row.approved_at.map(|at| at.to_rfc3339()),
        created_at: row.created_at.to_rfc3339(),
        updated_at: row.updated_at.to_rfc3339(),
    }
}

/// Input for `data.ownership_set`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OwnershipSetIn {
    /// Scope level: domain, context, table or column.
    pub scope_kind: String,
    /// Scoped name (a domain, catalogue context, catalogued table or table.column).
    pub scope_name: String,
    /// Accountable data owner.
    pub owner: String,
    /// Responsible data steward.
    pub steward: String,
    /// `pending | approved | rejected`; defaults to pending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_state: Option<String>,
    /// Who approved the row; required when approval_state is approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_by: Option<String>,
    /// When the row was approved (RFC 3339); required when approval_state is approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_at: Option<DateTime<Utc>>,
}

/// Input for `data.ownership_list`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct OwnershipListIn {
    /// Only this scope kind, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_kind: Option<String>,
    /// Only this scoped name, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_name: Option<String>,
}

/// Output for `data.ownership_list`: the rows and the coverage read model.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OwnershipListOut {
    /// The ownership rows.
    pub items: Vec<OwnershipOut>,
    /// Coverage over the catalogued tables.
    pub coverage: CoverageOut,
}

/// A catalogued table missing one or more governance fields.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MissingGovernanceOut {
    /// The table missing governance.
    pub table: String,
    /// The missing fields.
    pub missing: Vec<String>,
}

/// The governance coverage read model.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageOut {
    /// Every catalogued table.
    pub total: u64,
    /// Tables carrying an owner, classification and retention class.
    pub governed: u64,
    /// Tables carrying an owner.
    pub owned: u64,
    /// Tables carrying a classification.
    pub classified: u64,
    /// Tables carrying a retention class.
    pub retained: u64,
    /// Every table missing governance, with the missing fields.
    pub missing: Vec<MissingGovernanceOut>,
}

fn coverage_out(summary: CoverageSummary) -> CoverageOut {
    CoverageOut {
        total: summary.total as u64,
        governed: summary.governed as u64,
        owned: summary.owned as u64,
        classified: summary.classified as u64,
        retained: summary.retained as u64,
        missing: summary
            .missing
            .into_iter()
            .map(|item| MissingGovernanceOut {
                table: item.table,
                missing: item.missing,
            })
            .collect(),
    }
}

pub(crate) async fn coverage_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: &'static str,
) -> Result<CoverageOut, ActionError> {
    let ownership = store::data_governance::list_ownership_tx(&mut *tx, tenant, None, None)
        .await
        .map_err(|error| store_error(error, action))?;
    let classifications =
        store::data_governance::list_classifications_tx(&mut *tx, tenant, None, None, None)
            .await
            .map_err(|error| store_error(error, action))?;
    let retention =
        store::data_governance::list_retention_policies_tx(&mut *tx, tenant, None, None, None)
            .await
            .map_err(|error| store_error(error, action))?;
    let subjects = catalogue_subjects()?;
    let summary = store::data_governance::compute_coverage(
        &subjects,
        &ownership,
        &classifications,
        &retention,
    );
    Ok(coverage_out(summary))
}

/// Set the owner and steward for one domain, context, table or column.
///
/// `data.ownership_set` — upserts the tenant's ownership row; a table resolves to the most
/// specific approved row (column > table > context > domain).
#[crate::action(
    name = "data.ownership_set",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_ownership_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OwnershipSetIn,
) -> Result<HandlerOutput<OwnershipOut>, ActionError> {
    let scope_kind = input.scope_kind.trim();
    if !matches!(scope_kind, "domain" | "context" | "table" | "column") {
        return Err(invalid(
            "scope_kind",
            "invalid_value",
            "scope_kind must be one of domain, context, table or column",
        ));
    }
    let scope_name = required("scope_name", &input.scope_name, "scope_name")?;
    match scope_kind {
        "context" => {
            if !catalogue_has_context(scope_name) {
                return Err(invalid(
                    "scope_name",
                    "invalid_value",
                    format!("context {scope_name:?} is not in the catalogue"),
                ));
            }
        }
        "table" => {
            if !catalogue_has_table(scope_name) {
                return Err(invalid(
                    "scope_name",
                    "invalid_value",
                    format!("table {scope_name:?} is not catalogued"),
                ));
            }
        }
        "column" => {
            let (table, column) = scope_name.split_once('.').ok_or_else(|| {
                invalid(
                    "scope_name",
                    "invalid_value",
                    "a column scope_name must be table.column",
                )
            })?;
            if !catalogue_has_table(table) {
                return Err(invalid(
                    "scope_name",
                    "invalid_value",
                    format!("table {table:?} is not catalogued"),
                ));
            }
            if !catalogue_has_column(table, column) {
                return Err(invalid(
                    "scope_name",
                    "invalid_value",
                    format!("column {scope_name:?} is not catalogued"),
                ));
            }
        }
        _ => {}
    }
    let owner = required("owner", &input.owner, "owner")?;
    let steward = required("steward", &input.steward, "steward")?;
    let (approval_state, approved_by, approved_at) = approval(
        input.approval_state.as_deref(),
        input.approved_by.as_deref(),
        input.approved_at,
    )?;
    let row = store::data_governance::upsert_ownership_tx(
        &mut *tx,
        ctx.tenant,
        scope_kind,
        scope_name,
        owner,
        steward,
        &approval_state,
        approved_by.as_deref(),
        approved_at,
    )
    .await
    .map_err(|error| store_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(ownership_out(&row)))
}

/// List the tenant's ownership rows and the governance coverage read model.
///
/// `data.ownership_list`.
#[crate::action(
    name = "data.ownership_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_ownership_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OwnershipListIn,
) -> Result<HandlerOutput<OwnershipListOut>, ActionError> {
    let scope_kind = filter(&input.scope_kind);
    let scope_name = filter(&input.scope_name);
    let rows =
        store::data_governance::list_ownership_tx(&mut *tx, ctx.tenant, scope_kind, scope_name)
            .await
            .map_err(|error| store_error(error, ctx.action))?;
    let coverage = coverage_tx(&mut *tx, ctx.tenant, ctx.action).await?;
    Ok(HandlerOutput::ok(OwnershipListOut {
        items: rows.iter().map(ownership_out).collect(),
        coverage,
    }))
}

// ── classification ─────────────────────────────────────────────────────────────────────────

/// One classification assignment as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClassificationOut {
    /// Row id.
    pub id: String,
    /// Catalogued table.
    pub table: String,
    /// Catalogued column, when column-level; null for a table-level assignment.
    pub column: Option<String>,
    /// Closed-vocabulary classification code.
    pub classification: String,
    /// Whether the assigned table/column carries personal data.
    pub personal_data: bool,
    /// `pending | approved | rejected`.
    pub approval_state: String,
    /// Who approved the row, when approved.
    pub approved_by: Option<String>,
    /// When the row was approved, when approved.
    pub approved_at: Option<String>,
    /// Next assurance-calendar review date recorded for this access classification, when one
    /// was recorded through the existing `compliance_obligation` review reference (H3-D2).
    pub review_at: Option<NaiveDate>,
    /// When the row was created.
    pub created_at: String,
    /// When the row last changed.
    pub updated_at: String,
}

fn classification_out(
    row: &ClassificationRecord,
    review_at: Option<NaiveDate>,
) -> ClassificationOut {
    ClassificationOut {
        id: row.id.to_string(),
        table: row.table_name.clone(),
        column: if row.column_name.is_empty() {
            None
        } else {
            Some(row.column_name.clone())
        },
        classification: row.classification.clone(),
        personal_data: row.personal_data,
        approval_state: row.approval_state.clone(),
        approved_by: row.approved_by.clone(),
        approved_at: row.approved_at.map(|at| at.to_rfc3339()),
        review_at,
        created_at: row.created_at.to_rfc3339(),
        updated_at: row.updated_at.to_rfc3339(),
    }
}

/// Input for `data.classification_set`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClassificationSetIn {
    /// Catalogued table to classify.
    pub table: String,
    /// Catalogued column to classify; omitted for a table-level assignment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<String>,
    /// Closed-vocabulary classification code (public, internal, confidential, restricted).
    pub classification: String,
    /// Whether the assigned subject carries personal data; defaults false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_data: Option<bool>,
    /// `pending | approved | rejected`; defaults to pending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_state: Option<String>,
    /// Who approved the row; required when approval_state is approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_by: Option<String>,
    /// When the row was approved (RFC 3339); required when approval_state is approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_at: Option<DateTime<Utc>>,
    /// Record or re-date the assurance-calendar review reference for this access evidence
    /// (H3-D2), stored on the existing compliance obligation calendar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<DataReviewIn>,
}

/// Input for `data.classification_list`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct ClassificationListIn {
    /// Only this table, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table: Option<String>,
    /// Only this classification, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classification: Option<String>,
    /// Only rows with this personal-data flag, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_data: Option<bool>,
}

/// Output for `data.classification_list`: the rows and the coverage read model.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClassificationListOut {
    /// The classification assignments.
    pub items: Vec<ClassificationOut>,
    /// Coverage over the catalogued tables.
    pub coverage: CoverageOut,
}

/// Assign a classification and personal-data flag to a table or column.
///
/// `data.classification_set`.
#[crate::action(
    name = "data.classification_set",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_classification_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClassificationSetIn,
) -> Result<HandlerOutput<ClassificationOut>, ActionError> {
    let table = required("table", &input.table, "table")?;
    if !catalogue_has_table(table) {
        return Err(invalid(
            "table",
            "invalid_value",
            format!("table {table:?} is not catalogued"),
        ));
    }
    let column = input
        .column
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(column) = column
        && !catalogue_has_column(table, column)
    {
        return Err(invalid(
            "column",
            "invalid_value",
            format!("column {table}.{column} is not catalogued"),
        ));
    }
    let column = column.unwrap_or("");
    let classification = required("classification", &input.classification, "classification")?;
    if !store::data_governance::classification_class_exists_tx(&mut *tx, classification)
        .await
        .map_err(|error| store_error(error, ctx.action))?
    {
        return Err(invalid(
            "classification",
            "invalid_value",
            format!("classification {classification:?} is not in the closed vocabulary"),
        ));
    }
    let (approval_state, approved_by, approved_at) = approval(
        input.approval_state.as_deref(),
        input.approved_by.as_deref(),
        input.approved_at,
    )?;
    let row = store::data_governance::upsert_classification_tx(
        &mut *tx,
        ctx.tenant,
        table,
        column,
        classification,
        input.personal_data.unwrap_or(false),
        &approval_state,
        approved_by.as_deref(),
        approved_at,
    )
    .await
    .map_err(|error| store_error(error, ctx.action))?;
    let clause = classification_review_clause(table, column);
    let subject = if column.is_empty() {
        table.to_owned()
    } else {
        format!("{table}.{column}")
    };
    let review_at = record_review_tx(
        &mut *tx,
        &ctx,
        input.review,
        clause,
        format!("Data access classification review: {subject}"),
    )
    .await?;
    Ok(HandlerOutput::ok(classification_out(&row, review_at)))
}

/// List the tenant's classification assignments and the governance coverage read model.
///
/// `data.classification_list`.
#[crate::action(
    name = "data.classification_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_classification_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClassificationListIn,
) -> Result<HandlerOutput<ClassificationListOut>, ActionError> {
    let table = filter(&input.table);
    let classification = filter(&input.classification);
    let rows = store::data_governance::list_classifications_tx(
        &mut *tx,
        ctx.tenant,
        table,
        classification,
        input.personal_data,
    )
    .await
    .map_err(|error| store_error(error, ctx.action))?;
    let coverage = coverage_tx(&mut *tx, ctx.tenant, ctx.action).await?;
    let reviews = review_dates_tx(&mut *tx, ctx.tenant, ctx.action).await?;
    Ok(HandlerOutput::ok(ClassificationListOut {
        items: rows
            .iter()
            .map(|row| {
                let clause = classification_review_clause(&row.table_name, &row.column_name);
                let review_at = reviews.get(&clause).copied();
                classification_out(row, review_at)
            })
            .collect(),
        coverage,
    }))
}

// ── retention ──────────────────────────────────────────────────────────────────────────────

/// One retention policy as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RetentionOut {
    /// Row id.
    pub id: String,
    /// Stable policy name.
    pub policy: String,
    /// `table | object | knowledge_class`.
    pub subject_kind: String,
    /// Name of the governed subject.
    pub subject_name: String,
    /// Closed-vocabulary retention class.
    pub retention_class: String,
    /// Implementing deletion or prune path.
    pub enforcing_path: String,
    /// Test or artefact evidencing the enforcing path.
    pub evidence: String,
    /// `pending | approved | rejected`.
    pub approval_state: String,
    /// Who approved the row, when approved.
    pub approved_by: Option<String>,
    /// When the row was approved, when approved.
    pub approved_at: Option<String>,
    /// Next assurance-calendar review date recorded for this retention evidence, when one was
    /// recorded through the existing `compliance_obligation` review reference (H3-D2).
    pub review_at: Option<NaiveDate>,
    /// When the row was created.
    pub created_at: String,
    /// When the row last changed.
    pub updated_at: String,
}

fn retention_out(row: &RetentionPolicyRecord, review_at: Option<NaiveDate>) -> RetentionOut {
    RetentionOut {
        id: row.id.to_string(),
        policy: row.policy.clone(),
        subject_kind: row.subject_kind.clone(),
        subject_name: row.subject_name.clone(),
        retention_class: row.retention_class.clone(),
        enforcing_path: row.enforcing_path.clone(),
        evidence: row.evidence.clone(),
        approval_state: row.approval_state.clone(),
        approved_by: row.approved_by.clone(),
        approved_at: row.approved_at.map(|at| at.to_rfc3339()),
        review_at,
        created_at: row.created_at.to_rfc3339(),
        updated_at: row.updated_at.to_rfc3339(),
    }
}

/// Input for `data.retention_set`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RetentionSetIn {
    /// Stable policy name, unique in the tenant.
    pub policy: String,
    /// Subject kind: table, object or knowledge_class.
    pub subject_kind: String,
    /// Name of the governed subject.
    pub subject_name: String,
    /// Closed-vocabulary retention class.
    pub retention_class: String,
    /// Implementing deletion or prune path; required and non-empty.
    pub enforcing_path: String,
    /// Test or artefact evidencing the enforcing path; required and non-empty.
    pub evidence: String,
    /// `pending | approved | rejected`; defaults to pending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_state: Option<String>,
    /// Who approved the row; required when approval_state is approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_by: Option<String>,
    /// When the row was approved (RFC 3339); required when approval_state is approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_at: Option<DateTime<Utc>>,
    /// Record or re-date the assurance-calendar review reference for this retention evidence
    /// (H3-D2), stored on the existing compliance obligation calendar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<DataReviewIn>,
}

/// Input for `data.retention_list`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct RetentionListIn {
    /// Only this subject kind, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_kind: Option<String>,
    /// Only this subject name, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_name: Option<String>,
    /// Only this retention class, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retention_class: Option<String>,
}

/// Output for `data.retention_list`: the rows and the coverage read model.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RetentionListOut {
    /// The retention policies.
    pub items: Vec<RetentionOut>,
    /// Coverage over the catalogued tables.
    pub coverage: CoverageOut,
}

/// Set a retention policy for a table, object class or knowledge class.
///
/// `data.retention_set` — refuses a policy with no enforcing path, naming the policy and the
/// missing `enforcing_path`.
#[crate::action(
    name = "data.retention_set",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_retention_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RetentionSetIn,
) -> Result<HandlerOutput<RetentionOut>, ActionError> {
    let policy = required("policy", &input.policy, "policy")?;
    let subject_kind = input.subject_kind.trim();
    if !matches!(subject_kind, "table" | "object" | "knowledge_class") {
        return Err(invalid(
            "subject_kind",
            "invalid_value",
            "subject_kind must be one of table, object or knowledge_class",
        ));
    }
    let subject_name = required("subject_name", &input.subject_name, "subject_name")?;
    if subject_kind == "table" && subject_name != "*" && !catalogue_has_table(subject_name) {
        return Err(invalid(
            "subject_name",
            "invalid_value",
            format!("table {subject_name:?} is not catalogued"),
        ));
    }
    let retention_class = required("retention_class", &input.retention_class, "retention_class")?;
    if !store::data_governance::retention_class_exists_tx(&mut *tx, retention_class)
        .await
        .map_err(|error| store_error(error, ctx.action))?
    {
        return Err(invalid(
            "retention_class",
            "invalid_value",
            format!("retention_class {retention_class:?} is not in the closed vocabulary"),
        ));
    }
    let enforcing_path = input.enforcing_path.trim();
    if enforcing_path.is_empty() {
        return Err(invalid(
            "enforcing_path",
            "invalid_value",
            format!(
                "retention policy {policy:?} has no enforcing_path: a retention class/policy \
                 without an implementing deletion or prune path is refused"
            ),
        ));
    }
    let evidence = input.evidence.trim();
    if evidence.is_empty() {
        return Err(invalid(
            "evidence",
            "invalid_value",
            format!("retention policy {policy:?} has no evidence for its enforcing path"),
        ));
    }
    let (approval_state, approved_by, approved_at) = approval(
        input.approval_state.as_deref(),
        input.approved_by.as_deref(),
        input.approved_at,
    )?;
    let row = store::data_governance::upsert_retention_policy_tx(
        &mut *tx,
        ctx.tenant,
        policy,
        subject_kind,
        subject_name,
        retention_class,
        enforcing_path,
        evidence,
        &approval_state,
        approved_by.as_deref(),
        approved_at,
    )
    .await
    .map_err(|error| store_error(error, ctx.action))?;
    let clause = retention_review_clause(policy);
    let title = format!("Data retention review: {policy}");
    let review_at = record_review_tx(&mut *tx, &ctx, input.review, clause, title).await?;
    Ok(HandlerOutput::ok(retention_out(&row, review_at)))
}

/// List the tenant's retention policies and the governance coverage read model.
///
/// `data.retention_list`.
#[crate::action(
    name = "data.retention_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_retention_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RetentionListIn,
) -> Result<HandlerOutput<RetentionListOut>, ActionError> {
    let subject_kind = filter(&input.subject_kind);
    let subject_name = filter(&input.subject_name);
    let retention_class = filter(&input.retention_class);
    let rows = store::data_governance::list_retention_policies_tx(
        &mut *tx,
        ctx.tenant,
        subject_kind,
        subject_name,
        retention_class,
    )
    .await
    .map_err(|error| store_error(error, ctx.action))?;
    let coverage = coverage_tx(&mut *tx, ctx.tenant, ctx.action).await?;
    let reviews = review_dates_tx(&mut *tx, ctx.tenant, ctx.action).await?;
    Ok(HandlerOutput::ok(RetentionListOut {
        items: rows
            .iter()
            .map(|row| {
                let review_at = reviews.get(&retention_review_clause(&row.policy)).copied();
                retention_out(row, review_at)
            })
            .collect(),
        coverage,
    }))
}

/// The governance coverage read model over the embedded catalogue and the tenant's approved
/// governance rows — exposed for the integration test and the future maturity read model.
pub fn coverage_summary(
    subjects: &[CoverageSubject],
    ownership: &[OwnershipRecord],
    classifications: &[ClassificationRecord],
    retention: &[RetentionPolicyRecord],
) -> CoverageSummary {
    store::data_governance::compute_coverage(subjects, ownership, classifications, retention)
}
