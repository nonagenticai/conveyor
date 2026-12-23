#![forbid(unsafe_code)]
//! #3354 — deterministic portfolio and catalogue recommendations.
//!
//! Three actions over [`conveyor_store::portfolio_recommend`], the family's only SQL
//! (CONTRACT §1):
//!
//! * `portfolio.recommend` (`portfolio:read`, effect `read`) runs the deterministic signals
//!   (combine, split, unbound_knowledge, low_value_duplicate, catalogue near-duplicates) and
//!   writes only `portfolio_recommendation` rows — an open row per subject set/signal, an
//!   in-place evidence refresh when unchanged inputs are re-run, and a dismissal for open rows
//!   whose evidence disappeared. It never changes a programme, project, deliverable, WBS row
//!   or authoring asset, and it makes no model call: the signals are SQL and sets.
//! * `portfolio.recommendations` (`portfolio:read`, effect `read`) lists the tenant's
//!   recommendations with optional status/kind filters.
//! * `portfolio.recommendation_set_status` (`portfolio:write`, effect `write`) records a
//!   human's acceptance or dismissal — a plain status/link/note write on this one table, with
//!   no approval gate because it changes no other state.
//!
//! `unbound_knowledge` reuses the existing capability readiness derivation
//! ([`crate::capability::readiness::capability_readiness_tx`]) and keeps only its knowledge
//! blockers (`knowledge_not_configured`, `pack_not_published`, `pack_unavailable`); there is
//! no second knowledge rule here. Thresholds are action inputs with defaults.

use chrono::{DateTime, Utc};
use conveyor_domain::capability::ReadinessBlocker;
use conveyor_store as store;
use conveyor_store::portfolio_recommend::{
    CapabilityRequirement, NewRecommendation, RecommendStoreError, RecommendThresholds,
    RecommendationRecord,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{etag_of, invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::Page;

/// Default Jaccard similarity floor (open question 1, owner default).
const DEFAULT_MIN_JACCARD: f64 = 0.6;
/// Default shared-deliverable-kind floor.
const DEFAULT_MIN_SHARED_KINDS: i64 = 3;
/// Default completed/total deliverable ratio still counted as near-zero progress.
const DEFAULT_MAX_PROGRESS_RATIO: f64 = 0.1;
/// Default page size for `portfolio.recommendations`.
const DEFAULT_LIMIT: i64 = 100;
/// Largest accepted page size.
const MAX_LIMIT: i64 = 500;

const KINDS: [&str; 4] = [
    "combine",
    "split",
    "unbound_knowledge",
    "low_value_duplicate",
];
const STATUSES: [&str; 3] = ["open", "dismissed", "accepted"];

fn recommend_error(error: RecommendStoreError, action: &str) -> ActionError {
    match error {
        RecommendStoreError::NotFound => ActionError::resource_not_found("such recommendation"),
        RecommendStoreError::Database(error) => store_error(error, action),
    }
}

// ── views ───────────────────────────────────────────────────────────────────────────────

/// One recommendation as every action of this family returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioRecommendationOut {
    /// The row id.
    pub id: String,
    /// `combine | split | unbound_knowledge | low_value_duplicate`.
    pub kind: String,
    /// `programme | project | capability | asset`.
    pub subject_kind: String,
    /// The sorted subject ids.
    pub subject_ids: Vec<String>,
    /// The evidence document behind the signal.
    pub evidence: Value,
    /// `open | dismissed | accepted`.
    pub status: String,
    /// The link/note a human recorded on acceptance.
    pub accepted_ref: Option<String>,
    /// The owner's note.
    pub note: Option<String>,
    /// Extra fields.
    pub extra: Value,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the recommendation was first written.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

fn recommendation_out(record: &RecommendationRecord) -> PortfolioRecommendationOut {
    PortfolioRecommendationOut {
        id: record.id.to_string(),
        kind: record.kind.clone(),
        subject_kind: record.subject_kind.clone(),
        subject_ids: record.subject_ids.iter().map(Uuid::to_string).collect(),
        evidence: record.evidence.clone(),
        status: record.status.clone(),
        accepted_ref: record.accepted_ref.clone(),
        note: record.note.clone(),
        extra: record.extra.clone(),
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

// ── inputs ──────────────────────────────────────────────────────────────────────────────

/// `portfolio.recommend` — thresholds are inputs with defaults, never hard-coded policy.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioRecommendIn {
    /// Minimum Jaccard similarity for overlap signals (default 0.6, range 0..=1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_jaccard: Option<f64>,
    /// Minimum shared deliverable kinds for overlap signals (default 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_shared_kinds: Option<i64>,
    /// Largest completed/total deliverable ratio counted as near-zero progress
    /// (default 0.1, range 0..=1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_progress_ratio: Option<f64>,
}

/// `portfolio.recommendations` — optional status/kind filters and a bounded page size.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioRecommendationsIn {
    /// Exact-match status filter: `open`, `dismissed` or `accepted`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Exact-match kind filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Page size (default 100, max 500).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

/// `portfolio.recommendation_set_status` — accept or dismiss by id.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioRecommendationSetStatusIn {
    /// The recommendation id, resolved under the caller's tenant.
    pub id: Uuid,
    /// `accepted` or `dismissed`.
    pub status: String,
    /// The link to the human action performed (`authoring.review`, `authoring.publish`,
    /// archive, or a note reference), recorded on acceptance only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_ref: Option<String>,
    /// An optional owner note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// `portfolio.recommend` — the pass's summary and the open set after the refresh.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioRecommendOut {
    /// Distinct computed signals evaluated in this pass.
    pub evaluated: usize,
    /// New open rows inserted.
    pub created: usize,
    /// Open rows whose evidence changed in place.
    pub updated: usize,
    /// Rows left untouched (unchanged open or previously decided).
    pub unchanged: usize,
    /// Stale open rows dismissed because their evidence disappeared.
    pub dismissed: usize,
    /// Open rows remaining after the pass.
    pub open: usize,
    /// The open recommendations after the pass.
    pub items: Vec<PortfolioRecommendationOut>,
}

// ── handlers ────────────────────────────────────────────────────────────────────────────

fn thresholds_from(input: &PortfolioRecommendIn) -> Result<RecommendThresholds, ActionError> {
    let min_jaccard = input.min_jaccard.unwrap_or(DEFAULT_MIN_JACCARD);
    if !min_jaccard.is_finite() || !(0.0..=1.0).contains(&min_jaccard) {
        return Err(invalid(
            "min_jaccard",
            "invalid_value",
            "min_jaccard must be a finite number between 0 and 1",
        ));
    }
    let min_shared_kinds = input.min_shared_kinds.unwrap_or(DEFAULT_MIN_SHARED_KINDS);
    if min_shared_kinds < 1 {
        return Err(invalid(
            "min_shared_kinds",
            "invalid_value",
            "min_shared_kinds must be at least 1",
        ));
    }
    let max_progress_ratio = input
        .max_progress_ratio
        .unwrap_or(DEFAULT_MAX_PROGRESS_RATIO);
    if !max_progress_ratio.is_finite() || !(0.0..=1.0).contains(&max_progress_ratio) {
        return Err(invalid(
            "max_progress_ratio",
            "invalid_value",
            "max_progress_ratio must be a finite number between 0 and 1",
        ));
    }
    Ok(RecommendThresholds {
        min_jaccard,
        min_shared_kinds: usize::try_from(min_shared_kinds).unwrap_or(1),
        max_progress_ratio,
    })
}

/// Whether a readiness blocker is a knowledge-binding blocker. Reuses the readiness
/// vocabulary's own `code()`; no second knowledge rule is implemented here.
fn is_knowledge_blocker(blocker: &ReadinessBlocker) -> bool {
    matches!(
        blocker.code(),
        "knowledge_not_configured" | "pack_not_published" | "pack_unavailable"
    )
}

/// Build the `unbound_knowledge` evidence from the existing readiness outcome.
fn unbound_evidence(
    requirement: &CapabilityRequirement,
    readiness: &conveyor_domain::capability::Readiness,
) -> Option<Value> {
    let knowledge_blockers: Vec<&ReadinessBlocker> = readiness
        .blocking
        .iter()
        .filter(|blocker| is_knowledge_blocker(blocker))
        .collect();
    if knowledge_blockers.is_empty() {
        return None;
    }
    let mut knowledge_codes: Vec<String> = Vec::new();
    let mut blocking_values: Vec<Value> = Vec::new();
    for blocker in knowledge_blockers {
        let code = blocker.code();
        if !knowledge_codes.iter().any(|existing| existing == code) {
            knowledge_codes.push(code.to_owned());
        }
        let mut value = serde_json::to_value(blocker).unwrap_or(Value::Null);
        if let Some(object) = value.as_object_mut() {
            object.insert("code".to_owned(), Value::String(code.to_owned()));
        }
        blocking_values.push(value);
    }
    let readiness_codes: Vec<String> = readiness
        .blocking
        .iter()
        .map(|blocker| blocker.code().to_owned())
        .collect();
    let packs: Vec<Value> = requirement
        .packs
        .iter()
        .map(|pack| {
            json!({
                "pack_key": pack.pack_key.clone(),
                "pack_version": pack.pack_version,
            })
        })
        .collect();
    Some(json!({
        "capability_id": requirement.capability_id.to_string(),
        "capability_code": requirement.capability_code.clone(),
        "required_packs": packs,
        "knowledge_codes": knowledge_codes,
        "readiness_blocking": blocking_values,
        "readiness_codes": readiness_codes,
        "source": "capability_readiness",
    }))
}

/// Run the deterministic recommendation pass and upsert/dismiss `portfolio_recommendation`
/// rows; no programme, project, deliverable, WBS or asset row is written.
#[crate::action(
    name = "portfolio.recommend",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn portfolio_recommend(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PortfolioRecommendIn,
) -> Result<HandlerOutput<PortfolioRecommendOut>, ActionError> {
    let thresholds = thresholds_from(&input)?;
    let mut computed = store::portfolio_recommend::compute_project_recommendations_tx(
        &mut *tx,
        ctx.tenant,
        &thresholds,
    )
    .await
    .map_err(|error| recommend_error(error, ctx.action))?;
    let catalogue = store::portfolio_recommend::compute_catalogue_recommendations_tx(
        &mut *tx,
        ctx.tenant,
        thresholds.min_jaccard,
    )
    .await
    .map_err(|error| recommend_error(error, ctx.action))?;
    computed.extend(catalogue);

    let requirements =
        store::portfolio_recommend::capabilities_with_required_knowledge_tx(&mut *tx, ctx.tenant)
            .await
            .map_err(|error| recommend_error(error, ctx.action))?;
    for requirement in &requirements {
        let readiness = crate::capability::readiness::capability_readiness_tx(
            &mut *tx,
            ctx.tenant,
            requirement.capability_id,
            &[],
        )
        .await?;
        if let Some(evidence) = unbound_evidence(requirement, &readiness) {
            computed.push(NewRecommendation::new(
                "unbound_knowledge",
                "capability",
                vec![requirement.capability_id],
                evidence,
                json!({}),
            ));
        }
    }

    let summary =
        store::portfolio_recommend::refresh_recommendations_tx(&mut *tx, ctx.tenant, &computed)
            .await
            .map_err(|error| recommend_error(error, ctx.action))?;
    let open_records = store::portfolio_recommend::list_recommendations_tx(
        &mut *tx,
        ctx.tenant,
        Some("open"),
        None,
        MAX_LIMIT,
    )
    .await
    .map_err(|error| recommend_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(PortfolioRecommendOut {
        evaluated: summary.evaluated,
        created: summary.created,
        updated: summary.updated,
        unchanged: summary.unchanged,
        dismissed: summary.dismissed,
        open: summary.open,
        items: open_records.iter().map(recommendation_out).collect(),
    }))
}

/// List the tenant's recommendations, newest first, with optional status and kind filters.
#[crate::action(
    name = "portfolio.recommendations",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn portfolio_recommendations(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PortfolioRecommendationsIn,
) -> Result<Page<PortfolioRecommendationOut>, ActionError> {
    if let Some(status) = input.status.as_deref()
        && !STATUSES.contains(&status)
    {
        return Err(invalid(
            "status",
            "invalid_value",
            "status must be open, dismissed or accepted",
        ));
    }
    if let Some(kind) = input.kind.as_deref()
        && !KINDS.contains(&kind)
    {
        return Err(invalid(
            "kind",
            "invalid_value",
            "kind must be combine, split, unbound_knowledge or low_value_duplicate",
        ));
    }
    let limit = input.limit.unwrap_or(DEFAULT_LIMIT);
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            format!("limit must be between 1 and {MAX_LIMIT}"),
        ));
    }
    let records = store::portfolio_recommend::list_recommendations_tx(
        &mut *tx,
        ctx.tenant,
        input.status.as_deref(),
        input.kind.as_deref(),
        limit,
    )
    .await
    .map_err(|error| recommend_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(recommendation_out).collect(),
        next_cursor: None,
    })
}

/// Accept or dismiss one recommendation by id. This is a plain status/link/note write on
/// `portfolio_recommendation` only; no other row changes and no approval is required.
#[crate::action(
    name = "portfolio.recommendation_set_status",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn portfolio_recommendation_set_status(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PortfolioRecommendationSetStatusIn,
) -> Result<HandlerOutput<PortfolioRecommendationOut>, ActionError> {
    if input.status != "accepted" && input.status != "dismissed" {
        return Err(invalid(
            "status",
            "invalid_value",
            "status must be accepted or dismissed",
        ));
    }
    let accepted_ref = input
        .accepted_ref
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let note = input
        .note
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let record = store::portfolio_recommend::set_recommendation_status_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        &input.status,
        accepted_ref,
        note,
    )
    .await
    .map_err(|error| recommend_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(recommendation_out(&record)).with_etag(etag_of(record.version)))
}
