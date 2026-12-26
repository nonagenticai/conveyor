#![forbid(unsafe_code)]
//! #3354 — deterministic portfolio and catalogue recommendations; #3770 truthfulness.
//!
//! Three actions over [`conveyor_store::portfolio_recommend`], the family's only SQL
//! (CONTRACT §1):
//!
//! * `portfolio.recommend` (`portfolio:read`, effect `read`) runs the deterministic signals
//!   (combine, split, unbound_knowledge, low_value_duplicate, catalogue near-duplicates) over
//!   live rows only and writes only `portfolio_recommendation` rows — an open row per subject
//!   set/signal with its evidence fingerprint and `computed_at`, an in-place evidence refresh
//!   when inputs changed, and a dismissal for open rows whose evidence disappeared. A signal
//!   whose subject row is not live or whose follow-up action does not resolve to a registered
//!   action (see [`FOLLOW_UPS`]) is suppressed rather than emitted open. It never changes a
//!   programme, project, deliverable, WBS row or authoring asset, and it makes no model call:
//!   the signals are SQL and sets.
//! * `portfolio.recommendations` (`portfolio:read`, effect `read`) lists the tenant's
//!   recommendations with optional status/kind filters, a cursor and the truncation/open-count
//!   truth.
//! * `portfolio.recommendation_set_status` (`portfolio:write`, effect `write`) records a
//!   human's acceptance or dismissal — a status/link/note/attribution write on this one table,
//!   with no approval gate because it changes no other state. Acceptance re-runs the signal in
//!   the same transaction, compares the recomputed evidence fingerprint with the stored one
//!   (refusing `409 recommendation_stale` and dismissing the row when the evidence moved), and
//!   resolves `accepted_ref` against a live record of the recommendation's subject kind
//!   (`422 accepted_ref_unresolvable` otherwise). An accepted row is terminal
//!   (`409 recommendation_already_decided`). A legacy row written before migration 0332 carries
//!   a NULL fingerprint: acceptance recomputes the signal once, stores the verified fingerprint
//!   and accepts in the same guarded update — no row is ever accepted with an unverified NULL
//!   fingerprint.
//!
//! `unbound_knowledge` reuses the existing capability readiness derivation
//! ([`crate::capability::readiness::capability_readiness_tx`]) and keeps only its knowledge
//! blockers (`knowledge_not_configured`, `pack_not_published`, `pack_unavailable`); there is
//! no second knowledge rule here. Thresholds are action inputs with defaults.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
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
use crate::invoke::{ActionError, FailureEvent, HandlerCtx};
use crate::registry::Registry;
use crate::spec::HandlerOutput;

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

// ── follow-up table (P3/P5) ─────────────────────────────────────────────────────────────

/// The registered follow-up action and route hint for one signal kind and subject vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FollowUp {
    /// A name present in [`conveyor_actions::registry()`].
    pub action: &'static str,
    /// The route hint a caller uses to invoke the follow-up.
    pub hint: &'static str,
}

/// The one per-kind follow-up table (#3770 P3/P5). Every action named here is verified
/// against the registry; a signal whose pair has no row (or whose action is absent from the
/// registry) is suppressed, never emitted open.
pub const FOLLOW_UPS: &[(&str, &str, FollowUp)] = &[
    (
        "combine",
        "programme",
        FollowUp {
            action: "programmes.update",
            hint: "/api/actions/programmes.update",
        },
    ),
    (
        "split",
        "project",
        FollowUp {
            action: "projects.update",
            hint: "/api/actions/projects.update",
        },
    ),
    (
        "low_value_duplicate",
        "project",
        FollowUp {
            action: "projects.archive",
            hint: "/api/actions/projects.archive",
        },
    ),
    (
        "unbound_knowledge",
        "capability",
        FollowUp {
            action: "capabilities.bind_knowledge",
            hint: "/api/actions/capabilities.bind_knowledge",
        },
    ),
    (
        "low_value_duplicate",
        "asset",
        FollowUp {
            action: "authoring.review",
            hint: "/api/actions/authoring.review",
        },
    ),
];

/// The follow-up entry for a `(kind, subject_kind)` pair, without touching the registry.
pub fn follow_up_for(kind: &str, subject_kind: &str) -> Option<FollowUp> {
    FOLLOW_UPS
        .iter()
        .find(|(k, s, _)| *k == kind && *s == subject_kind)
        .map(|(_, _, follow_up)| *follow_up)
}

/// The follow-up entry only when its action is present in `registry`.
pub fn resolve_follow_up(kind: &str, subject_kind: &str, registry: &Registry) -> Option<FollowUp> {
    let follow_up = follow_up_for(kind, subject_kind)?;
    registry.get(follow_up.action).map(|_| follow_up)
}

/// The registered action that carries out the existing catalogue `archive` suggestion for a
/// subject kind (#3770 P3): `projects.archive`/`cards.archive`/`authoring.retire` rather than
/// suppressing the catalogue-asset recommendation for an unregistered literal `archive`.
fn archive_action_for(subject_kind: &str) -> Option<&'static str> {
    match subject_kind {
        "project" => Some("projects.archive"),
        "card" => Some("cards.archive"),
        "asset" => Some("authoring.retire"),
        _ => None,
    }
}

fn map_suggested_action(subject_kind: &str, action: &str) -> String {
    if action == "archive"
        && let Some(mapped) = archive_action_for(subject_kind)
    {
        return mapped.to_owned();
    }
    action.to_owned()
}

/// Annotate one computed signal with its follow-up action and hint and normalise any
/// `suggested_actions` list (mapping `archive` to the registered per-kind action). Returns
/// `None` when the follow-up cannot be resolved to a registered action.
fn annotate_signal(item: &mut NewRecommendation, registry: &Registry) -> bool {
    let Some(follow_up) = resolve_follow_up(&item.kind, &item.subject_kind, registry) else {
        return false;
    };
    let Some(evidence) = item.evidence.as_object_mut() else {
        return false;
    };
    if let Some(Value::Array(actions)) = evidence.get_mut("suggested_actions") {
        for action in actions.iter_mut() {
            if let Some(name) = action.as_str() {
                let mapped = map_suggested_action(&item.subject_kind, name);
                if mapped != name {
                    *action = Value::String(mapped);
                }
            }
        }
        actions.retain(|action| {
            action
                .as_str()
                .is_some_and(|name| registry.get(name).is_some())
        });
    }
    evidence.insert(
        "follow_up_action".to_owned(),
        Value::String(follow_up.action.to_owned()),
    );
    evidence.insert(
        "follow_up_hint".to_owned(),
        Value::String(follow_up.hint.to_owned()),
    );
    true
}

/// Keep only computed signals whose follow-up resolves to a registered action; annotate the
/// emitted evidence with the follow-up action/hint. Returns `(emittable, suppressed)`.
pub fn annotate_and_filter(
    computed: Vec<NewRecommendation>,
    registry: &Registry,
) -> (Vec<NewRecommendation>, usize) {
    let mut out = Vec::with_capacity(computed.len());
    let mut suppressed = 0usize;
    for mut item in computed {
        if annotate_signal(&mut item, registry) {
            out.push(item);
        } else {
            suppressed += 1;
        }
    }
    (out, suppressed)
}

/// The follow-up guard plus the live-subject guard: a signal whose subject row is missing or
/// non-live is suppressed as well.
async fn filter_live_subjects_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    computed: Vec<NewRecommendation>,
    registry: &Registry,
    action: &str,
) -> Result<(Vec<NewRecommendation>, usize), ActionError> {
    let (annotated, mut suppressed) = annotate_and_filter(computed, registry);
    let mut emitted = Vec::with_capacity(annotated.len());
    for item in annotated {
        let live = store::portfolio_recommend::all_subjects_live_tx(
            &mut *conn,
            tenant,
            &item.subject_kind,
            &item.subject_ids,
        )
        .await
        .map_err(|error| recommend_error(error, action))?;
        if live {
            emitted.push(item);
        } else {
            suppressed += 1;
        }
    }
    Ok((emitted, suppressed))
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
    /// The evidence document behind the signal (carries `follow_up_action`/`follow_up_hint`).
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
    /// The registered follow-up action that carries this recommendation out.
    pub follow_up_action: Option<String>,
    /// The route hint for the follow-up action.
    pub follow_up_hint: Option<String>,
    /// The evidence fingerprint stored at emission.
    pub evidence_fingerprint: Option<String>,
    /// When the evidence fingerprint was computed.
    pub computed_at: Option<DateTime<Utc>>,
    /// The principal that accepted the recommendation.
    pub accepted_by: Option<String>,
    /// When the recommendation was accepted.
    pub accepted_at: Option<DateTime<Utc>>,
    /// When the recommendation was first written.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

fn recommendation_out(record: &RecommendationRecord) -> PortfolioRecommendationOut {
    let follow_up = follow_up_for(&record.kind, &record.subject_kind);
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
        follow_up_action: follow_up.map(|f| f.action.to_owned()),
        follow_up_hint: follow_up.map(|f| f.hint.to_owned()),
        evidence_fingerprint: record.evidence_fingerprint.clone(),
        computed_at: record.computed_at,
        accepted_by: record.accepted_by.map(|id| id.to_string()),
        accepted_at: record.accepted_at,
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

/// `portfolio.recommendations` — optional status/kind filters, a cursor and a bounded page size.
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
    /// Opaque cursor from the previous page's `next_cursor`; absent for the first page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// `portfolio.recommendations` — one page with its truncation and open-count truth.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioRecommendationsOut {
    /// The page's rows, newest first.
    pub items: Vec<PortfolioRecommendationOut>,
    /// The cursor for the next page when `truncated`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// Whether more rows exist beyond this page.
    pub truncated: bool,
    /// How many open recommendations the tenant has under the kind filter.
    pub open_count: usize,
}

/// `portfolio.recommendation_set_status` — accept or dismiss by id.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioRecommendationSetStatusIn {
    /// The recommendation id, resolved under the caller's tenant.
    pub id: Uuid,
    /// `accepted` or `dismissed`.
    pub status: String,
    /// The link to the human action performed, recorded on acceptance only. For a programme,
    /// project or capability recommendation it must name a live record of the subject kind
    /// (e.g. a live programme id for a combine); the asset kind keeps its action/note string
    /// form (`authoring.review`, `authoring.publish`, `authoring.retire`, or a note reference).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_ref: Option<String>,
    /// An optional owner note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// `portfolio.recommend` — the pass's summary and the open set after the refresh.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioRecommendOut {
    /// Distinct computed signals emitted as open rows or refreshed in this pass.
    pub evaluated: usize,
    /// New open rows inserted.
    pub created: usize,
    /// Open rows whose evidence changed in place.
    pub updated: usize,
    /// Rows left untouched (unchanged open or previously decided).
    pub unchanged: usize,
    /// All rows dismissed this pass (stale evidence or an unactionable open row).
    pub dismissed: usize,
    /// Open rows dismissed because their evidence disappeared (the stale subset).
    pub stale_dismissed: usize,
    /// Signals or open rows suppressed because they cannot be carried out.
    pub suppressed: usize,
    /// Open rows remaining after the pass.
    pub open: usize,
    /// The open recommendations after the pass.
    pub items: Vec<PortfolioRecommendationOut>,
}

// ── shared compute helpers ──────────────────────────────────────────────────────────────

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

/// Thresholds recovered from a stored recommendation's evidence for the accept-time recompute
/// (defaults when the evidence carries none, as for `split` and `unbound_knowledge`).
fn thresholds_from_evidence(evidence: &Value) -> RecommendThresholds {
    let thresholds = evidence.get("thresholds");
    let number = |key: &str| {
        thresholds
            .and_then(|value| value.get(key))
            .and_then(Value::as_f64)
    };
    let min_jaccard = number("min_jaccard")
        .filter(|value| value.is_finite() && (0.0..=1.0).contains(value))
        .unwrap_or(DEFAULT_MIN_JACCARD);
    let min_shared_kinds = thresholds
        .and_then(|value| value.get("min_shared_kinds"))
        .and_then(Value::as_i64)
        .filter(|value| *value >= 1)
        .unwrap_or(DEFAULT_MIN_SHARED_KINDS);
    let max_progress_ratio = number("max_progress_ratio")
        .filter(|value| value.is_finite() && (0.0..=1.0).contains(value))
        .unwrap_or(DEFAULT_MAX_PROGRESS_RATIO);
    RecommendThresholds {
        min_jaccard,
        min_shared_kinds: usize::try_from(min_shared_kinds).unwrap_or(3),
        max_progress_ratio,
    }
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

/// Run every deterministic signal for the tenant and return the raw computed recommendations.
async fn compute_signals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    thresholds: RecommendThresholds,
    action: &str,
) -> Result<Vec<NewRecommendation>, ActionError> {
    let mut computed = store::portfolio_recommend::compute_project_recommendations_tx(
        &mut *conn,
        tenant,
        &thresholds,
    )
    .await
    .map_err(|error| recommend_error(error, action))?;
    let catalogue = store::portfolio_recommend::compute_catalogue_recommendations_tx(
        &mut *conn,
        tenant,
        thresholds.min_jaccard,
    )
    .await
    .map_err(|error| recommend_error(error, action))?;
    computed.extend(catalogue);

    let requirements =
        store::portfolio_recommend::capabilities_with_required_knowledge_tx(&mut *conn, tenant)
            .await
            .map_err(|error| recommend_error(error, action))?;
    for requirement in &requirements {
        let readiness = crate::capability::readiness::capability_readiness_tx(
            &mut *conn,
            tenant,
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
    Ok(computed)
}

/// Validate a supplied `accepted_ref` against the recommendation's subject kind (#3770 P2/P5).
///
/// A programme/project/capability recommendation must name a live record of that kind (and
/// combine/split/non-asset low_value_duplicate require a ref); the asset kind keeps its
/// action/note string form and may omit the ref.
async fn validate_accepted_ref_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    current: &RecommendationRecord,
    accepted_ref: Option<&str>,
    action: &str,
) -> Result<(), ActionError> {
    let subject_kind = current.subject_kind.as_str();
    if subject_kind == "asset" {
        // The asset kind records an action/note string (e.g. `authoring.review`), never a record id.
        return Ok(());
    }
    let required = matches!(
        (current.kind.as_str(), subject_kind),
        ("combine", "programme") | ("split", "project") | ("low_value_duplicate", "project")
    );
    let Some(raw) = accepted_ref else {
        if required {
            return Err(ActionError::new(
                422,
                "accepted_ref_unresolvable",
                format!(
                    "a {} recommendation requires accepted_ref naming a live {subject_kind} record",
                    current.kind
                ),
            ));
        }
        return Ok(());
    };
    let Ok(record_id) = Uuid::parse_str(raw) else {
        return Err(ActionError::new(
            422,
            "accepted_ref_unresolvable",
            format!("accepted_ref {raw:?} does not name a live {subject_kind} record"),
        ));
    };
    let live = store::portfolio_recommend::all_subjects_live_tx(
        &mut *conn,
        tenant,
        subject_kind,
        &[record_id],
    )
    .await
    .map_err(|error| recommend_error(error, action))?;
    if !live {
        return Err(ActionError::new(
            422,
            "accepted_ref_unresolvable",
            format!("accepted_ref {raw:?} does not name a live {subject_kind} record"),
        ));
    }
    Ok(())
}

/// Refuse a stale acceptance: dismiss the open row in its own short transaction (the
/// invocation transaction rolls back with the error) and emit the family's
/// `portfolio_recommendation.stale_refused` event carrying only the recommendation id.
async fn refuse_stale(ctx: &HandlerCtx, current: &RecommendationRecord) -> ActionError {
    if let Some(pool) = ctx.pool.clone() {
        let dismissed = async {
            let mut short = store::begin_scoped(&pool, ctx.tenant).await?;
            let changed = store::portfolio_recommend::dismiss_stale_recommendation_tx(
                &mut short,
                ctx.tenant,
                current.id,
                current.version,
            )
            .await
            .map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
            short.commit().await?;
            Ok::<bool, sqlx::Error>(changed)
        }
        .await;
        match dismissed {
            Ok(_) => {}
            Err(error) => {
                tracing::error!(%error, recommendation = %current.id, "dismiss stale recommendation")
            }
        }
    }
    ActionError::new(
        409,
        "recommendation_stale",
        format!(
            "recommendation {} evidence no longer matches the live signal; the row was dismissed",
            current.id
        ),
    )
    .with_failure_event(FailureEvent {
        topic: format!("portfolio_recommendation:{}", current.id),
        event_type: "portfolio_recommendation.stale_refused".to_owned(),
        aggregate_type: "portfolio_recommendation".to_owned(),
        aggregate_id: current.id,
        payload: json!({ "recommendation_id": current.id.to_string() }),
    })
}

// ── handlers ────────────────────────────────────────────────────────────────────────────

/// Run the deterministic recommendation pass over live rows and upsert/dismiss
/// `portfolio_recommendation` rows; no programme, project, deliverable, WBS or asset row is
/// written.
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
    let computed = compute_signals_tx(&mut *tx, ctx.tenant, thresholds, ctx.action).await?;
    let registry = crate::registry::registry();

    // Open rows whose follow-up cannot resolve are unactionable and count as suppressed.
    let open_before = store::portfolio_recommend::list_recommendations_tx(
        &mut *tx,
        ctx.tenant,
        Some("open"),
        None,
        MAX_LIMIT,
    )
    .await
    .map_err(|error| recommend_error(error, ctx.action))?;
    let unactionable_open = open_before
        .iter()
        .filter(|row| resolve_follow_up(&row.kind, &row.subject_kind, registry).is_none())
        .count();

    let (emitted, dropped) =
        filter_live_subjects_tx(&mut *tx, ctx.tenant, computed, registry, ctx.action).await?;
    let suppressed = dropped + unactionable_open;
    let summary =
        store::portfolio_recommend::refresh_recommendations_tx(&mut *tx, ctx.tenant, &emitted)
            .await
            .map_err(|error| recommend_error(error, ctx.action))?;
    let stale_dismissed = summary.dismissed.saturating_sub(unactionable_open);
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
        stale_dismissed,
        suppressed,
        open: summary.open,
        items: open_records.iter().map(recommendation_out).collect(),
    }))
}

/// List the tenant's recommendations, newest first, with optional status/kind filters, a
/// cursor and the truncation/open-count truth.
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
) -> Result<PortfolioRecommendationsOut, ActionError> {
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
    let offset = match input.cursor.as_deref() {
        None => 0i64,
        Some(raw) => raw
            .trim()
            .parse::<i64>()
            .ok()
            .filter(|value| *value >= 0)
            .ok_or_else(|| {
                invalid(
                    "cursor",
                    "invalid_value",
                    "cursor must be a non-negative page offset",
                )
            })?,
    };
    let page = store::portfolio_recommend::list_recommendations_page_tx(
        &mut *tx,
        ctx.tenant,
        input.status.as_deref(),
        input.kind.as_deref(),
        limit,
        offset,
    )
    .await
    .map_err(|error| recommend_error(error, ctx.action))?;
    Ok(PortfolioRecommendationsOut {
        items: page.rows.iter().map(recommendation_out).collect(),
        next_cursor: page.next_offset.map(|next| next.to_string()),
        truncated: page.truncated,
        open_count: page.open_count,
    })
}

/// Accept or dismiss one recommendation by id. Only this table's status/link/note/attribution
/// changes; no other row changes and no approval is required.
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
    let current = store::portfolio_recommend::get_recommendation_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| recommend_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such recommendation"))?;

    // An accepted decision is terminal (#3770 P7).
    if current.status == "accepted" {
        return Err(ActionError::new(
            409,
            "recommendation_already_decided",
            format!("recommendation {} is already accepted", current.id),
        ));
    }

    if input.status == "dismissed" {
        if current.status == "dismissed" && current.note.as_deref() == note {
            return Ok(
                HandlerOutput::ok(recommendation_out(&current)).with_etag(etag_of(current.version))
            );
        }
        let updated = store::portfolio_recommend::dismiss_recommendation_tx(
            &mut *tx,
            ctx.tenant,
            current.id,
            current.version,
            note,
        )
        .await
        .map_err(|error| recommend_error(error, ctx.action))?;
        let Some(record) = updated else {
            return Err(ActionError::new(
                409,
                "recommendation_stale",
                format!(
                    "recommendation {} moved while it was being dismissed",
                    current.id
                ),
            ));
        };
        return Ok(
            HandlerOutput::ok(recommendation_out(&record)).with_etag(etag_of(record.version))
        );
    }

    // Acceptance: the ref must name a live record of the expected kind, then the signal is
    // re-run and its evidence fingerprint compared with the stored one.
    validate_accepted_ref_tx(&mut *tx, ctx.tenant, &current, accepted_ref, ctx.action).await?;
    let thresholds = thresholds_from_evidence(&current.evidence);
    let computed = compute_signals_tx(&mut *tx, ctx.tenant, thresholds, ctx.action).await?;
    let registry = crate::registry::registry();
    let (emitted, _dropped) =
        filter_live_subjects_tx(&mut *tx, ctx.tenant, computed, registry, ctx.action).await?;
    let mut subject_ids = current.subject_ids.clone();
    subject_ids.sort();
    subject_ids.dedup();
    let matched = emitted.into_iter().find(|item| {
        item.kind == current.kind
            && item.subject_kind == current.subject_kind
            && item.subject_ids == subject_ids
    });
    let Some(item) = matched else {
        return Err(refuse_stale(&ctx, &current).await);
    };
    let recomputed =
        store::portfolio_recommend::recommendation_fingerprint_tx(&mut *tx, ctx.tenant, &item)
            .await
            .map_err(|error| recommend_error(error, ctx.action))?;
    if let Some(stored) = current.evidence_fingerprint.as_deref()
        && stored != recomputed
    {
        return Err(refuse_stale(&ctx, &current).await);
    }
    let updated = store::portfolio_recommend::accept_recommendation_tx(
        &mut *tx,
        ctx.tenant,
        current.id,
        current.version,
        accepted_ref,
        note,
        ctx.actor_id,
        &recomputed,
        &item.evidence,
        &item.extra,
    )
    .await
    .map_err(|error| recommend_error(error, ctx.action))?;
    match updated {
        Some(record) => {
            Ok(HandlerOutput::ok(recommendation_out(&record)).with_etag(etag_of(record.version)))
        }
        None => Err(ActionError::new(
            409,
            "recommendation_stale",
            format!(
                "recommendation {} moved while it was being accepted; nothing was accepted",
                current.id
            ),
        )),
    }
}
