//! The Laya routing policy: auditable per-tenant/class thresholds, the pure gate decision and the
//! circuit breaker that protects the synchronous path.
//!
//! Thresholds are derived from shadow observations and judged quality samples by the router-side
//! updater; they are stored in `inference_laya_policy` with a history row for every version. The
//! request path never writes a policy — it reads the cached latest policy and records the decision
//! and its bounded reason.

use std::collections::HashMap;
use std::sync::{Mutex, RwLock};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::laya::{
    CORROBORATING_SAFE_CHOICE, DIFFICULTY_EASY_CHOICE, GateAnswer, LayaAnswer, QuestionAnswer,
    SMALL_CHOICE, TrafficClass, WORK_KIND_ANSWER_CHOICE,
};

/// The mode stored on a policy row. `shadow` observes only, `enforce` permits synchronous gating,
/// `off` is the per-class kill switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyMode {
    Off,
    Shadow,
    Enforce,
}

impl PolicyMode {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "off" => Some(Self::Off),
            "shadow" => Some(Self::Shadow),
            "enforce" => Some(Self::Enforce),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Shadow => "shadow",
            Self::Enforce => "enforce",
        }
    }
}

/// One versioned per-tenant/per-class policy.
#[derive(Clone, Debug, PartialEq)]
pub struct LayaPolicy {
    pub tenant_id: Uuid,
    pub traffic_class: TrafficClass,
    pub mode: PolicyMode,
    pub enabled: bool,
    pub small_safe_min_probability: f64,
    pub corroborating_min_probability: f64,
    pub min_margin: f64,
    pub holdout_percent: f64,
    pub quality_floor: f64,
    pub max_routed_share_percent: f64,
    pub min_net_saving_ms: f64,
    pub allow_truncated: bool,
    /// Deterministic per-class guards (`None` = guard off).
    pub max_prompt_tokens: Option<i64>,
    pub max_completion_tokens: Option<i64>,
    pub max_laya_latency_ms: Option<i64>,
    pub version: i64,
    pub evidence: Value,
}

impl LayaPolicy {
    /// The conservative starting row: shadow only, nothing routed, 2% holdout.
    pub fn shadow_default(tenant_id: Uuid, traffic_class: TrafficClass) -> Self {
        Self {
            tenant_id,
            traffic_class,
            mode: PolicyMode::Shadow,
            enabled: false,
            small_safe_min_probability: 0.5,
            corroborating_min_probability: 0.5,
            min_margin: 0.0,
            holdout_percent: 2.0,
            quality_floor: 0.8,
            max_routed_share_percent: 100.0,
            min_net_saving_ms: 0.0,
            allow_truncated: false,
            max_prompt_tokens: None,
            max_completion_tokens: None,
            max_laya_latency_ms: None,
            version: 1,
            evidence: json!({}),
        }
    }

    /// Whether two policies route identically: every field except `version` and `evidence`.
    /// The policy updater stores a new version only when this is false (hysteresis).
    pub fn same_routing_as(&self, other: &Self) -> bool {
        self.tenant_id == other.tenant_id
            && self.traffic_class == other.traffic_class
            && self.mode == other.mode
            && self.enabled == other.enabled
            && self.small_safe_min_probability == other.small_safe_min_probability
            && self.corroborating_min_probability == other.corroborating_min_probability
            && self.min_margin == other.min_margin
            && self.holdout_percent == other.holdout_percent
            && self.quality_floor == other.quality_floor
            && self.max_routed_share_percent == other.max_routed_share_percent
            && self.min_net_saving_ms == other.min_net_saving_ms
            && self.allow_truncated == other.allow_truncated
            && self.max_prompt_tokens == other.max_prompt_tokens
            && self.max_completion_tokens == other.max_completion_tokens
            && self.max_laya_latency_ms == other.max_laya_latency_ms
    }
}

/// The bounded guard reason when a request exceeds a per-class guard, or `None` when it stays
/// inside all configured guards. Order: prompt, completion, observed Laya latency.
pub fn guard_abstain_reason(
    policy: &LayaPolicy,
    prompt_tokens_estimate: i64,
    request_max_tokens: Option<i64>,
    observed_laya_latency_ms: Option<f64>,
) -> Option<&'static str> {
    if let Some(max) = policy.max_prompt_tokens
        && prompt_tokens_estimate > max
    {
        return Some("prompt_too_large");
    }
    if let Some(max) = policy.max_completion_tokens {
        match request_max_tokens {
            None => return Some("max_tokens_missing"),
            Some(limit) if limit > max => return Some("max_tokens_too_large"),
            Some(_) => {}
        }
    }
    if let (Some(max), Some(observed)) = (policy.max_laya_latency_ms, observed_laya_latency_ms)
        && observed > max as f64
    {
        return Some("laya_latency_outlier");
    }
    None
}

/// Thread-safe cache of the latest Laya policies: tenant overrides plus the tenant-agnostic
/// default policy per traffic class. Lookup returns the tenant override when present (an
/// explicit tenant `mode=off` row is therefore the kill switch), otherwise the default with the
/// requesting tenant substituted into the returned policy value.
#[derive(Default)]
pub struct LayaPolicyCache {
    inner: RwLock<CacheInner>,
}

#[derive(Default)]
struct CacheInner {
    overrides: HashMap<(Uuid, String), LayaPolicy>,
    defaults: HashMap<String, LayaPolicy>,
}

impl LayaPolicyCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, tenant: Uuid, class: TrafficClass) -> Option<LayaPolicy> {
        let guard = self
            .inner
            .read()
            .unwrap_or_else(|poison| poison.into_inner());
        if let Some(policy) = guard.overrides.get(&(tenant, class.as_str().to_owned())) {
            return Some(policy.clone());
        }
        guard
            .defaults
            .get(class.as_str())
            .cloned()
            .map(|mut policy| {
                policy.tenant_id = tenant;
                policy
            })
    }

    /// The raw default policy row for a traffic class, without tenant substitution.
    pub fn get_default(&self, class: TrafficClass) -> Option<LayaPolicy> {
        let guard = self
            .inner
            .read()
            .unwrap_or_else(|poison| poison.into_inner());
        guard.defaults.get(class.as_str()).cloned()
    }

    /// Replace the tenant override rows while keeping any loaded default rows.
    pub fn replace_all(&self, policies: Vec<LayaPolicy>) {
        let mut next = HashMap::with_capacity(policies.len());
        for policy in policies {
            next.insert(
                (policy.tenant_id, policy.traffic_class.as_str().to_owned()),
                policy,
            );
        }
        let mut guard = self
            .inner
            .write()
            .unwrap_or_else(|poison| poison.into_inner());
        guard.overrides = next;
    }

    /// Replace both the tenant overrides and the tenant-agnostic default rows atomically.
    pub fn replace_snapshot(&self, snapshot: PolicySnapshot) {
        let mut overrides = HashMap::with_capacity(snapshot.overrides.len());
        for policy in snapshot.overrides {
            overrides.insert(
                (policy.tenant_id, policy.traffic_class.as_str().to_owned()),
                policy,
            );
        }
        let mut defaults = HashMap::with_capacity(snapshot.defaults.len());
        for policy in snapshot.defaults {
            defaults.insert(policy.traffic_class.as_str().to_owned(), policy);
        }
        let mut guard = self
            .inner
            .write()
            .unwrap_or_else(|poison| poison.into_inner());
        guard.overrides = overrides;
        guard.defaults = defaults;
    }

    pub fn len(&self) -> usize {
        let guard = self
            .inner
            .read()
            .unwrap_or_else(|poison| poison.into_inner());
        guard.overrides.len() + guard.defaults.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Load every policy row and publish its metrics (the same load the updater refreshes from).
    pub async fn refresh(pool: &PgPool) -> Result<Vec<LayaPolicy>, sqlx::Error> {
        load_all_policies(pool).await
    }
}

/// The two classifier answers the gate decides on: how hard the work is (`difficulty`) and
/// what kind of work it is (`work_kind`). The gate's own [`GateAnswer`] carries those questions
/// directly; the legacy binary observation answer maps `small_safe` -> difficulty and `task_fit`
/// -> work_kind so the same decision function governs both.
pub trait GateAnswers {
    fn difficulty(&self) -> &QuestionAnswer;
    fn work_kind(&self) -> &QuestionAnswer;
    fn difficulty_is_easy(&self) -> bool;
    fn work_kind_is_answer(&self) -> bool;
}

impl GateAnswers for GateAnswer {
    fn difficulty(&self) -> &QuestionAnswer {
        &self.difficulty
    }

    fn work_kind(&self) -> &QuestionAnswer {
        &self.work_kind
    }

    fn difficulty_is_easy(&self) -> bool {
        self.difficulty.choice == DIFFICULTY_EASY_CHOICE
    }

    fn work_kind_is_answer(&self) -> bool {
        self.work_kind.choice == WORK_KIND_ANSWER_CHOICE
    }
}

impl GateAnswers for LayaAnswer {
    fn difficulty(&self) -> &QuestionAnswer {
        &self.small_safe
    }

    fn work_kind(&self) -> &QuestionAnswer {
        &self.corroborating
    }

    fn difficulty_is_easy(&self) -> bool {
        self.small_safe.choice == SMALL_CHOICE
    }

    fn work_kind_is_answer(&self) -> bool {
        self.corroborating.choice == CORROBORATING_SAFE_CHOICE
    }
}

/// The pure input to one routing decision.
pub struct GateInput<'a, A: GateAnswers + ?Sized = LayaAnswer> {
    pub policy: &'a LayaPolicy,
    pub answer: Option<&'a A>,
    pub truncated: bool,
    /// Projected provider-time saving if the small route serves instead of the normal route.
    pub expected_saving_ms: f64,
    /// The measured/estimated synchronous Laya call cost.
    pub laya_latency_ms: f64,
    pub breaker_open: bool,
    pub holdout: bool,
    pub pinned: bool,
    pub policy_refused: bool,
}

impl<A: GateAnswers + ?Sized> Clone for GateInput<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<A: GateAnswers + ?Sized> Copy for GateInput<'_, A> {}

/// The bounded decision and its reason. Reasons are a closed vocabulary suitable for metric labels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateDecision {
    pub route_small: bool,
    pub reason: &'static str,
    pub policy_version: i64,
}

impl GateDecision {
    fn stay(policy_version: i64, reason: &'static str) -> Self {
        Self {
            route_small: false,
            reason,
            policy_version,
        }
    }

    fn route(policy_version: i64) -> Self {
        Self {
            route_small: true,
            reason: "both_agree_above_threshold",
            policy_version,
        }
    }
}

/// Decide whether one request may use the small route on the classifier's two answers: work
/// that is clearly easy (`difficulty` easy) and clearly a direct answer (`work_kind` answer),
/// both above their thresholds and margins. Anything unclear stays on the normal route. Pure
/// and side-effect free so the decision is identical on the request path and in tests.
pub fn decide_gate<A: GateAnswers + ?Sized>(input: &GateInput<'_, A>) -> GateDecision {
    let version = input.policy.version;
    if input.policy.mode != PolicyMode::Enforce || !input.policy.enabled {
        return GateDecision::stay(version, "mode_not_enforce");
    }
    if input.pinned {
        return GateDecision::stay(version, "pinned");
    }
    if input.policy_refused {
        return GateDecision::stay(version, "policy_refused");
    }
    if input.breaker_open {
        return GateDecision::stay(version, "breaker_open");
    }
    if input.holdout {
        return GateDecision::stay(version, "holdout");
    }
    let Some(answer) = input.answer else {
        return GateDecision::stay(version, "no_answer");
    };
    if !answer.difficulty_is_easy() {
        return GateDecision::stay(version, "small_safe_not_small");
    }
    if !answer.work_kind_is_answer() {
        return GateDecision::stay(version, "corroborating_not_safe");
    }
    let difficulty = answer.difficulty();
    let work_kind = answer.work_kind();
    if difficulty.probability < input.policy.small_safe_min_probability {
        return GateDecision::stay(version, "small_safe_below_threshold");
    }
    if work_kind.probability < input.policy.corroborating_min_probability {
        return GateDecision::stay(version, "corroborating_below_threshold");
    }
    if difficulty.margin < input.policy.min_margin || work_kind.margin < input.policy.min_margin {
        return GateDecision::stay(version, "margin_below_threshold");
    }
    if input.truncated && !input.policy.allow_truncated {
        return GateDecision::stay(version, "truncated_not_allowed");
    }
    let net_saving_ms = input.expected_saving_ms - input.laya_latency_ms;
    if !net_saving_ms.is_finite() || net_saving_ms < input.policy.min_net_saving_ms {
        return GateDecision::stay(version, "negative_net_benefit");
    }
    GateDecision::route(version)
}

/// Minimum judged candidate samples required before the quality floor is evaluated.
pub const MIN_QUALITY_SAMPLES: usize = 20;
/// Minimum judged control samples required before the relative control comparison is evaluated.
pub const MIN_CONTROL_SAMPLES: usize = 20;
/// Candidate quality may be at most this far below control before the floor is breached.
pub const QUALITY_FLOOR_EPSILON: f64 = 0.05;

/// One observation in the evidence passed to the policy updater. Shadow observations are kept
/// for calibration/reporting; automatic policy derivation no longer rewrites thresholds from
/// them (see [`derive_policy`]).
#[derive(Clone, Debug, PartialEq)]
pub struct EvidenceSample {
    pub small_safe_probability: f64,
    pub corroborating_probability: f64,
    pub margin: f64,
    pub agrees: bool,
    pub truncated: bool,
    pub expected_saving_ms: f64,
    pub laya_latency_ms: f64,
}

/// Judged quality evidence for one tenant and traffic class, read directly from
/// `inference_quality_sample` grouped by arm (never joined to shadow rows by request hash).
#[derive(Clone, Debug, PartialEq)]
pub struct QualitySummary {
    pub candidate_samples: usize,
    pub control_samples: usize,
    pub candidate_avg: Option<f64>,
    pub control_avg: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct FloorEvaluation {
    outcome: &'static str,
    quality_floor: f64,
    absolute_floor_active: bool,
    absolute_floor_breach: bool,
    relative_control_evaluated: bool,
    relative_control_breach: bool,
}

impl QualitySummary {
    /// Evaluate the relative control rule over the judged candidate and control summaries.
    ///
    /// The small model is judged against the normal route on the same kind of request, not
    /// against a fixed floor: at least [`MIN_QUALITY_SAMPLES`] judged candidate samples and at
    /// least [`MIN_CONTROL_SAMPLES`] judged control samples are required, and a breach is
    /// `candidate_avg < control_avg - QUALITY_FLOOR_EPSILON`. Scoring below the configured
    /// absolute floor is reported for audit (`absolute_floor_breach`) but never breaches on its
    /// own.
    fn evaluate(&self, quality_floor: f64) -> FloorEvaluation {
        let floor = quality_floor.clamp(0.0, 1.0);
        let absolute_floor_active = floor > 0.0;
        let candidate = self.candidate_avg;
        let candidate_evaluable =
            self.candidate_samples >= MIN_QUALITY_SAMPLES && candidate.is_some();
        let absolute_floor_breach = candidate_evaluable
            && absolute_floor_active
            && candidate.is_some_and(|value| value < floor);
        let control_evaluable =
            self.control_samples >= MIN_CONTROL_SAMPLES && self.control_avg.is_some();
        let relative_control_evaluated = candidate_evaluable && control_evaluable;
        let relative_control_breach = relative_control_evaluated
            && self.control_avg.is_some_and(|control| {
                candidate.is_some_and(|value| value < control - QUALITY_FLOOR_EPSILON)
            });
        let outcome = if self.candidate_samples < MIN_QUALITY_SAMPLES {
            "insufficient_candidate_samples"
        } else if candidate.is_none() {
            "no_candidate_average"
        } else if self.control_samples < MIN_CONTROL_SAMPLES {
            "insufficient_control_samples"
        } else if self.control_avg.is_none() {
            "no_control_average"
        } else if relative_control_breach {
            "quality_floor_breach"
        } else {
            "floor_ok"
        };
        FloorEvaluation {
            outcome,
            quality_floor: floor,
            absolute_floor_active,
            absolute_floor_breach,
            relative_control_evaluated,
            relative_control_breach,
        }
    }

    pub fn outcome(&self, quality_floor: f64) -> &'static str {
        self.evaluate(quality_floor).outcome
    }

    /// The recorded evidence for this quality summary: the outcome, configured floor, the
    /// absolute-floor observation, the relative control verdict and the sample counts/averages.
    pub fn evidence_json(&self, quality_floor: f64) -> Value {
        let evaluation = self.evaluate(quality_floor);
        let breached_by = (evaluation.outcome == "quality_floor_breach"
            && evaluation.relative_control_breach)
            .then_some("relative_control");
        json!({
            "evaluated": matches!(evaluation.outcome, "quality_floor_breach" | "floor_ok"),
            "outcome": evaluation.outcome,
            "quality_floor": evaluation.quality_floor,
            "candidate_samples": self.candidate_samples,
            "control_samples": self.control_samples,
            "candidate_avg": self.candidate_avg,
            "control_avg": self.control_avg,
            "min_samples": MIN_QUALITY_SAMPLES,
            "min_control_samples": MIN_CONTROL_SAMPLES,
            "epsilon": QUALITY_FLOOR_EPSILON,
            "absolute_floor_active": evaluation.absolute_floor_active,
            "absolute_floor_breach": evaluation.absolute_floor_breach,
            "relative_control_evaluated": evaluation.relative_control_evaluated,
            "relative_control_breach": evaluation.relative_control_breach,
            "breached_by": breached_by,
        })
    }
}

/// Build the backed-off policy for a quality-floor breach, or `None` when the summary does not
/// breach the control comparison. The caller decides whether the base policy is eligible to back
/// off (an enabled `enforce` tenant override or default policy). The policy returns to `shadow`
/// so it keeps recording decisions without routing, the version is bumped and the recorded
/// evidence carries the reason, counts/averages, floor, epsilon and breached rule.
pub fn quality_floor_backoff(
    base: &LayaPolicy,
    summary: &QualitySummary,
    quality_floor: f64,
) -> Option<LayaPolicy> {
    if summary.outcome(quality_floor) != "quality_floor_breach" {
        return None;
    }
    let mut evidence = summary.evidence_json(quality_floor);
    if let Some(object) = evidence.as_object_mut() {
        object.insert("backoff".to_owned(), Value::Bool(true));
        object.insert(
            "reason".to_owned(),
            Value::String("quality_floor_breach".to_owned()),
        );
    }
    let mut backed_off = base.clone();
    backed_off.mode = PolicyMode::Shadow;
    backed_off.enabled = false;
    backed_off.version = base.version.saturating_add(1);
    backed_off.evidence = evidence;
    Some(backed_off)
}

/// The evidence set for one tenant/class. `previous` is the currently live policy, when present.
#[derive(Clone, Debug)]
pub struct PolicyEvidence {
    pub samples: Vec<EvidenceSample>,
    pub previous: Option<LayaPolicy>,
    pub holdout_percent: f64,
    pub quality_floor: f64,
    pub max_routed_share_percent: f64,
    pub min_net_saving_ms: f64,
    /// Directly-observed judged quality summary for this tenant/class, when available.
    pub quality: Option<QualitySummary>,
}

/// Derive the next policy version from judged quality evidence.
///
/// Automatic derivation only ever performs a quality-floor backoff: an enabled `enforce` policy
/// with at least [`MIN_QUALITY_SAMPLES`] judged candidate samples and at least
/// [`MIN_CONTROL_SAMPLES`] judged control samples whose summary loses to the control arm (see
/// [`QualitySummary::outcome`]) is written as `shadow`/disabled with recorded evidence so it
/// keeps recording without routing. In every other case the previous policy is returned exactly
/// as stored: automatic updates never rewrite thresholds, and in particular never lower or zero
/// an admin-calibrated threshold from shadow observations (the former sweep maximised projected
/// saving with no false-positive penalty and could choose a `0/0/0` grid point).
pub fn derive_policy(
    tenant_id: Uuid,
    traffic_class: TrafficClass,
    evidence: &PolicyEvidence,
) -> LayaPolicy {
    let base = evidence
        .previous
        .clone()
        .unwrap_or_else(|| LayaPolicy::shadow_default(tenant_id, traffic_class));
    let eligible_previous = evidence.previous.as_ref().is_some_and(|p| {
        p.mode == PolicyMode::Enforce
            && p.enabled
            && p.tenant_id == tenant_id
            && p.traffic_class == traffic_class
    });
    if eligible_previous
        && let Some(summary) = evidence.quality.as_ref()
        && let Some(backed_off) = quality_floor_backoff(&base, summary, evidence.quality_floor)
    {
        return backed_off;
    }
    base
}

fn policy_from_row(row: &sqlx::postgres::PgRow) -> Result<LayaPolicy, sqlx::Error> {
    let mode_raw: String = row.try_get("mode")?;
    let class_raw: String = row.try_get("traffic_class")?;
    let mode = PolicyMode::parse(&mode_raw).unwrap_or(PolicyMode::Off);
    let traffic_class = TrafficClass::parse(&class_raw).unwrap_or(TrafficClass::ToolFreeLong);
    Ok(LayaPolicy {
        tenant_id: row.try_get("tenant_id")?,
        traffic_class,
        mode,
        enabled: row.try_get("enabled")?,
        small_safe_min_probability: row.try_get("small_safe_min_probability")?,
        corroborating_min_probability: row.try_get("corroborating_min_probability")?,
        min_margin: row.try_get("min_margin")?,
        holdout_percent: row.try_get("holdout_percent")?,
        quality_floor: row.try_get("quality_floor")?,
        max_routed_share_percent: row.try_get("max_routed_share_percent")?,
        min_net_saving_ms: row.try_get("min_net_saving_ms")?,
        allow_truncated: row.try_get("allow_truncated")?,
        max_prompt_tokens: row.try_get("max_prompt_tokens")?,
        max_completion_tokens: row.try_get("max_completion_tokens")?,
        max_laya_latency_ms: row.try_get("max_laya_latency_ms")?,
        version: row.try_get("version")?,
        evidence: row.try_get("evidence")?,
    })
}

/// Load the latest policy for one tenant/class.
pub async fn load_policy(
    pool: &PgPool,
    tenant_id: Uuid,
    traffic_class: TrafficClass,
) -> Result<Option<LayaPolicy>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT tenant_id, traffic_class, mode, enabled,
                small_safe_min_probability, corroborating_min_probability, min_margin,
                holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
                allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
                version, evidence
           FROM inference_laya_policy
          WHERE tenant_id = $1 AND traffic_class = $2",
    )
    .bind(tenant_id)
    .bind(traffic_class.as_str())
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(policy_from_row).transpose()
}

/// One load of the policy tables: tenant overrides and tenant-agnostic defaults.
#[derive(Clone, Debug, Default)]
pub struct PolicySnapshot {
    pub overrides: Vec<LayaPolicy>,
    pub defaults: Vec<LayaPolicy>,
}

fn policy_from_default_row(row: &sqlx::postgres::PgRow) -> Result<LayaPolicy, sqlx::Error> {
    let mode_raw: String = row.try_get("mode")?;
    let class_raw: String = row.try_get("traffic_class")?;
    let mode = PolicyMode::parse(&mode_raw).unwrap_or(PolicyMode::Off);
    let traffic_class = TrafficClass::parse(&class_raw).unwrap_or(TrafficClass::ToolFreeLong);
    Ok(LayaPolicy {
        tenant_id: Uuid::nil(),
        traffic_class,
        mode,
        enabled: row.try_get("enabled")?,
        small_safe_min_probability: row.try_get("small_safe_min_probability")?,
        corroborating_min_probability: row.try_get("corroborating_min_probability")?,
        min_margin: row.try_get("min_margin")?,
        holdout_percent: row.try_get("holdout_percent")?,
        quality_floor: row.try_get("quality_floor")?,
        max_routed_share_percent: row.try_get("max_routed_share_percent")?,
        min_net_saving_ms: row.try_get("min_net_saving_ms")?,
        allow_truncated: row.try_get("allow_truncated")?,
        max_prompt_tokens: row.try_get("max_prompt_tokens")?,
        max_completion_tokens: row.try_get("max_completion_tokens")?,
        max_laya_latency_ms: row.try_get("max_laya_latency_ms")?,
        version: row.try_get("version")?,
        evidence: row.try_get("evidence")?,
    })
}

/// Load every tenant-agnostic default policy row.
pub async fn load_default_policies(pool: &PgPool) -> Result<Vec<LayaPolicy>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT traffic_class, mode, enabled,
                small_safe_min_probability, corroborating_min_probability, min_margin,
                holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
                allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
                version, evidence
           FROM inference_laya_policy_default
          ORDER BY traffic_class",
    )
    .fetch_all(pool)
    .await?;
    let mut policies = Vec::with_capacity(rows.len());
    for row in &rows {
        policies.push(policy_from_default_row(row)?);
    }
    Ok(policies)
}

/// Load the latest default policy for one traffic class.
pub async fn load_default_policy(
    pool: &PgPool,
    traffic_class: TrafficClass,
) -> Result<Option<LayaPolicy>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT traffic_class, mode, enabled,
                small_safe_min_probability, corroborating_min_probability, min_margin,
                holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
                allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
                version, evidence
           FROM inference_laya_policy_default
          WHERE traffic_class = $1",
    )
    .bind(traffic_class.as_str())
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(policy_from_default_row).transpose()
}

/// Publish one deterministic tenant-agnostic metrics snapshot for all three traffic classes.
/// `policy_version` is the highest version across defaults and overrides; thresholds come from
/// the default row when present, else the highest-version tenant override. Default version and
/// enabled gauges are published separately so a global default is visible without guessing which
/// tenant wrote last.
fn publish_policy_metrics(overrides: &[LayaPolicy], defaults: &[LayaPolicy]) {
    const CLASSES: [TrafficClass; 3] = [
        TrafficClass::ToolFreeShort,
        TrafficClass::ToolFreeLong,
        TrafficClass::ToolBearing,
    ];
    for class in CLASSES {
        let default = defaults.iter().find(|policy| policy.traffic_class == class);
        let mut version = default.map_or(0, |policy| policy.version);
        let mut best_override: Option<&LayaPolicy> = None;
        for policy in overrides
            .iter()
            .filter(|policy| policy.traffic_class == class)
        {
            version = version.max(policy.version);
            let better = match best_override {
                None => true,
                Some(current) => {
                    policy.version > current.version
                        || (policy.version == current.version
                            && policy.tenant_id < current.tenant_id)
                }
            };
            if better {
                best_override = Some(policy);
            }
        }
        let representative = default.or(best_override);
        crate::metrics::publish_laya_policy_snapshot(
            class.as_str(),
            version,
            default.map_or(0, |policy| policy.version),
            default.is_some_and(|policy| policy.enabled),
            representative.map_or(0.0, |policy| policy.small_safe_min_probability),
            representative.map_or(0.0, |policy| policy.corroborating_min_probability),
        );
    }
}

/// Load both policy tables and publish one metrics snapshot for the whole class set.
pub async fn load_policy_snapshot(pool: &PgPool) -> Result<PolicySnapshot, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT tenant_id, traffic_class, mode, enabled,
                small_safe_min_probability, corroborating_min_probability, min_margin,
                holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
                allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
                version, evidence
           FROM inference_laya_policy
          ORDER BY tenant_id, traffic_class",
    )
    .fetch_all(pool)
    .await?;
    let mut overrides = Vec::with_capacity(rows.len());
    for row in &rows {
        overrides.push(policy_from_row(row)?);
    }
    let defaults = load_default_policies(pool).await?;
    publish_policy_metrics(&overrides, &defaults);
    Ok(PolicySnapshot {
        overrides,
        defaults,
    })
}

/// Load every tenant override policy row and publish the policy metrics snapshot.
pub async fn load_all_policies(pool: &PgPool) -> Result<Vec<LayaPolicy>, sqlx::Error> {
    Ok(load_policy_snapshot(pool).await?.overrides)
}

/// The actor recorded on a Laya policy history row: the background updater or an admin call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyActor {
    pub kind: String,
    pub ref_hash: Option<String>,
}

impl PolicyActor {
    pub fn updater() -> Self {
        Self {
            kind: "policy_updater".to_owned(),
            ref_hash: None,
        }
    }

    pub fn admin(kind: &str, ref_hash: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            ref_hash: Some(ref_hash.to_owned()),
        }
    }
}

/// A validated admin policy update with the optimistic-concurrency precondition.
#[derive(Clone, Debug, PartialEq)]
pub struct PolicyUpdate {
    pub mode: PolicyMode,
    pub enabled: bool,
    pub small_safe_min_probability: f64,
    pub corroborating_min_probability: f64,
    pub min_margin: f64,
    pub holdout_percent: f64,
    pub quality_floor: f64,
    pub max_routed_share_percent: f64,
    pub min_net_saving_ms: f64,
    pub allow_truncated: bool,
    pub max_prompt_tokens: Option<i64>,
    pub max_completion_tokens: Option<i64>,
    pub max_laya_latency_ms: Option<i64>,
    pub expected_version: i64,
    pub note: Option<String>,
}

/// The bounded errors an admin policy write can return.
#[derive(Debug)]
pub enum PolicyWriteError {
    /// The stored version does not match `expected_version`; carries the current version (0 when
    /// no row exists yet).
    Conflict {
        current: i64,
    },
    Database(sqlx::Error),
}

impl From<sqlx::Error> for PolicyWriteError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

pub fn policy_json(policy: &LayaPolicy, updated_at: Option<DateTime<Utc>>) -> Value {
    json!({
        "tenant_id": policy.tenant_id,
        "traffic_class": policy.traffic_class.as_str(),
        "mode": policy.mode.as_str(),
        "enabled": policy.enabled,
        "small_safe_min_probability": policy.small_safe_min_probability,
        "corroborating_min_probability": policy.corroborating_min_probability,
        "min_margin": policy.min_margin,
        "holdout_percent": policy.holdout_percent,
        "quality_floor": policy.quality_floor,
        "max_routed_share_percent": policy.max_routed_share_percent,
        "min_net_saving_ms": policy.min_net_saving_ms,
        "allow_truncated": policy.allow_truncated,
        "max_prompt_tokens": policy.max_prompt_tokens,
        "max_completion_tokens": policy.max_completion_tokens,
        "max_laya_latency_ms": policy.max_laya_latency_ms,
        "version": policy.version,
        "evidence": policy.evidence,
        "updated_at": updated_at,
    })
}

/// List policy rows with `updated_at`, optionally scoped to one tenant.
pub async fn list_policy_rows(
    pool: &PgPool,
    tenant: Option<Uuid>,
) -> Result<Vec<Value>, sqlx::Error> {
    let sql = match tenant {
        Some(_) => "SELECT tenant_id, traffic_class, mode, enabled,
                           small_safe_min_probability, corroborating_min_probability, min_margin,
                           holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
                           allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
                           version, evidence, updated_at
                      FROM inference_laya_policy
                     WHERE tenant_id = $1
                     ORDER BY tenant_id, traffic_class",
        None => "SELECT tenant_id, traffic_class, mode, enabled,
                        small_safe_min_probability, corroborating_min_probability, min_margin,
                        holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
                        allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
                        version, evidence, updated_at
                   FROM inference_laya_policy
                  ORDER BY tenant_id, traffic_class",
    };
    let mut query = sqlx::query(sql);
    if let Some(tenant) = tenant {
        query = query.bind(tenant);
    }
    let rows = query.fetch_all(pool).await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        let policy = policy_from_row(row)?;
        let updated_at: DateTime<Utc> = row.try_get("updated_at")?;
        out.push(policy_json(&policy, Some(updated_at)));
    }
    Ok(out)
}

/// The recorded history versions for one tenant and traffic class, newest first.
pub async fn load_policy_history(
    pool: &PgPool,
    tenant_id: Uuid,
    traffic_class: TrafficClass,
) -> Result<Vec<Value>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT version, mode, enabled,
                small_safe_min_probability, corroborating_min_probability, min_margin,
                holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
                allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
                evidence, actor_kind, actor_ref_hash, recorded_at
           FROM inference_laya_policy_history
          WHERE tenant_id = $1 AND traffic_class = $2
          ORDER BY version DESC
          LIMIT 100",
    )
    .bind(tenant_id)
    .bind(traffic_class.as_str())
    .fetch_all(pool)
    .await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        let mode: String = row.try_get("mode")?;
        let mode_label = PolicyMode::parse(&mode)
            .map(PolicyMode::as_str)
            .unwrap_or(mode.as_str())
            .to_owned();
        let recorded_at: DateTime<Utc> = row.try_get("recorded_at")?;
        out.push(json!({
            "version": row.try_get::<i64, _>("version")?,
            "mode": mode_label,
            "enabled": row.try_get::<bool, _>("enabled")?,
            "small_safe_min_probability": row.try_get::<f64, _>("small_safe_min_probability")?,
            "corroborating_min_probability": row.try_get::<f64, _>("corroborating_min_probability")?,
            "min_margin": row.try_get::<f64, _>("min_margin")?,
            "holdout_percent": row.try_get::<f64, _>("holdout_percent")?,
            "quality_floor": row.try_get::<f64, _>("quality_floor")?,
            "max_routed_share_percent": row.try_get::<f64, _>("max_routed_share_percent")?,
            "min_net_saving_ms": row.try_get::<f64, _>("min_net_saving_ms")?,
            "allow_truncated": row.try_get::<bool, _>("allow_truncated")?,
            "max_prompt_tokens": row.try_get::<Option<i64>, _>("max_prompt_tokens")?,
            "max_completion_tokens": row.try_get::<Option<i64>, _>("max_completion_tokens")?,
            "max_laya_latency_ms": row.try_get::<Option<i64>, _>("max_laya_latency_ms")?,
            "evidence": row.try_get::<Value, _>("evidence")?,
            "actor_kind": row.try_get::<String, _>("actor_kind")?,
            "actor_ref_hash": row.try_get::<Option<String>, _>("actor_ref_hash")?,
            "recorded_at": recorded_at,
        }));
    }
    Ok(out)
}

/// JSON shape of one default policy row: identical to a tenant policy row except `tenant_id` is
/// null because the default is tenant-agnostic.
pub fn default_policy_json(policy: &LayaPolicy, updated_at: Option<DateTime<Utc>>) -> Value {
    let mut value = policy_json(policy, updated_at);
    if let Some(object) = value.as_object_mut() {
        object.insert("tenant_id".to_owned(), Value::Null);
    }
    value
}

/// List every tenant-agnostic default policy row with `updated_at`.
pub async fn list_default_policy_rows(pool: &PgPool) -> Result<Vec<Value>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT traffic_class, mode, enabled,
                small_safe_min_probability, corroborating_min_probability, min_margin,
                holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
                allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
                version, evidence, updated_at
           FROM inference_laya_policy_default
          ORDER BY traffic_class",
    )
    .fetch_all(pool)
    .await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        let policy = policy_from_default_row(row)?;
        let updated_at: DateTime<Utc> = row.try_get("updated_at")?;
        out.push(default_policy_json(&policy, Some(updated_at)));
    }
    Ok(out)
}

/// The recorded default-policy history versions for one traffic class, newest first.
pub async fn load_default_policy_history(
    pool: &PgPool,
    traffic_class: TrafficClass,
) -> Result<Vec<Value>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT version, mode, enabled,
                small_safe_min_probability, corroborating_min_probability, min_margin,
                holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
                allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
                evidence, actor_kind, actor_ref_hash, recorded_at
           FROM inference_laya_policy_default_history
          WHERE traffic_class = $1
          ORDER BY version DESC
          LIMIT 100",
    )
    .bind(traffic_class.as_str())
    .fetch_all(pool)
    .await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        let mode: String = row.try_get("mode")?;
        let mode_label = PolicyMode::parse(&mode)
            .map(PolicyMode::as_str)
            .unwrap_or(mode.as_str())
            .to_owned();
        let recorded_at: DateTime<Utc> = row.try_get("recorded_at")?;
        out.push(json!({
            "version": row.try_get::<i64, _>("version")?,
            "mode": mode_label,
            "enabled": row.try_get::<bool, _>("enabled")?,
            "small_safe_min_probability": row.try_get::<f64, _>("small_safe_min_probability")?,
            "corroborating_min_probability": row.try_get::<f64, _>("corroborating_min_probability")?,
            "min_margin": row.try_get::<f64, _>("min_margin")?,
            "holdout_percent": row.try_get::<f64, _>("holdout_percent")?,
            "quality_floor": row.try_get::<f64, _>("quality_floor")?,
            "max_routed_share_percent": row.try_get::<f64, _>("max_routed_share_percent")?,
            "min_net_saving_ms": row.try_get::<f64, _>("min_net_saving_ms")?,
            "allow_truncated": row.try_get::<bool, _>("allow_truncated")?,
            "max_prompt_tokens": row.try_get::<Option<i64>, _>("max_prompt_tokens")?,
            "max_completion_tokens": row.try_get::<Option<i64>, _>("max_completion_tokens")?,
            "max_laya_latency_ms": row.try_get::<Option<i64>, _>("max_laya_latency_ms")?,
            "evidence": row.try_get::<Value, _>("evidence")?,
            "actor_kind": row.try_get::<String, _>("actor_kind")?,
            "actor_ref_hash": row.try_get::<Option<String>, _>("actor_ref_hash")?,
            "recorded_at": recorded_at,
        }));
    }
    Ok(out)
}

async fn upsert_default_policy_rows(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    policy: &LayaPolicy,
    actor: &PolicyActor,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO inference_laya_policy_default (
            traffic_class, mode, enabled,
            small_safe_min_probability, corroborating_min_probability, min_margin,
            holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
            allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
            version, evidence, updated_at
         ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,now())
         ON CONFLICT (traffic_class) DO UPDATE SET
            mode = EXCLUDED.mode,
            enabled = EXCLUDED.enabled,
            small_safe_min_probability = EXCLUDED.small_safe_min_probability,
            corroborating_min_probability = EXCLUDED.corroborating_min_probability,
            min_margin = EXCLUDED.min_margin,
            holdout_percent = EXCLUDED.holdout_percent,
            quality_floor = EXCLUDED.quality_floor,
            max_routed_share_percent = EXCLUDED.max_routed_share_percent,
            min_net_saving_ms = EXCLUDED.min_net_saving_ms,
            allow_truncated = EXCLUDED.allow_truncated,
            max_prompt_tokens = EXCLUDED.max_prompt_tokens,
            max_completion_tokens = EXCLUDED.max_completion_tokens,
            max_laya_latency_ms = EXCLUDED.max_laya_latency_ms,
            version = EXCLUDED.version,
            evidence = EXCLUDED.evidence,
            updated_at = now()",
    )
    .bind(policy.traffic_class.as_str())
    .bind(policy.mode.as_str())
    .bind(policy.enabled)
    .bind(policy.small_safe_min_probability)
    .bind(policy.corroborating_min_probability)
    .bind(policy.min_margin)
    .bind(policy.holdout_percent)
    .bind(policy.quality_floor)
    .bind(policy.max_routed_share_percent)
    .bind(policy.min_net_saving_ms)
    .bind(policy.allow_truncated)
    .bind(policy.max_prompt_tokens)
    .bind(policy.max_completion_tokens)
    .bind(policy.max_laya_latency_ms)
    .bind(policy.version)
    .bind(&policy.evidence)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "INSERT INTO inference_laya_policy_default_history (
            traffic_class, version, mode, enabled,
            small_safe_min_probability, corroborating_min_probability, min_margin,
            holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
            allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
            evidence, actor_kind, actor_ref_hash
         ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18)
         ON CONFLICT (traffic_class, version) DO NOTHING",
    )
    .bind(policy.traffic_class.as_str())
    .bind(policy.version)
    .bind(policy.mode.as_str())
    .bind(policy.enabled)
    .bind(policy.small_safe_min_probability)
    .bind(policy.corroborating_min_probability)
    .bind(policy.min_margin)
    .bind(policy.holdout_percent)
    .bind(policy.quality_floor)
    .bind(policy.max_routed_share_percent)
    .bind(policy.min_net_saving_ms)
    .bind(policy.allow_truncated)
    .bind(policy.max_prompt_tokens)
    .bind(policy.max_completion_tokens)
    .bind(policy.max_laya_latency_ms)
    .bind(&policy.evidence)
    .bind(&actor.kind)
    .bind(&actor.ref_hash)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn lock_default_policy_key(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    traffic_class: TrafficClass,
) -> Result<(), sqlx::Error> {
    let key = format!("laya_policy_default:{}", traffic_class.as_str());
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(key)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Store a new default policy version and its history row in one transaction (updater path),
/// bumping `policy_epoch` so every replica refreshes its cache on its next poll.
pub async fn store_default_policy(pool: &PgPool, policy: &LayaPolicy) -> Result<(), sqlx::Error> {
    store_default_policy_with_actor(pool, policy, &PolicyActor::updater()).await
}

/// Store a new default policy version with the acting principal recorded. A stale write whose
/// version is not newer than the stored row is skipped (`Ok(())`), mirroring the tenant override
/// store so an updater pass cannot overwrite a newer admin default row.
pub async fn store_default_policy_with_actor(
    pool: &PgPool,
    policy: &LayaPolicy,
    actor: &PolicyActor,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    lock_default_policy_key(&mut tx, policy.traffic_class).await?;
    let current: Option<i64> = sqlx::query_scalar(
        "SELECT version
           FROM inference_laya_policy_default
          WHERE traffic_class = $1",
    )
    .bind(policy.traffic_class.as_str())
    .fetch_optional(&mut *tx)
    .await?;
    if current.is_some_and(|version| version >= policy.version) {
        tx.rollback().await?;
        return Ok(());
    }
    upsert_default_policy_rows(&mut tx, policy, actor).await?;
    sqlx::query("UPDATE policy_epoch SET epoch = epoch + 1 WHERE id = 1")
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// Atomically version and store a set of default-policy updates (one per traffic class) with
/// per-class optimistic concurrency, actor audit history and a single `policy_epoch` bump. Any
/// stale expected_version rolls the whole transaction back and returns its current version.
pub async fn admin_put_default_policies(
    pool: &PgPool,
    updates: &[(TrafficClass, PolicyUpdate)],
    actor: &PolicyActor,
) -> Result<Vec<LayaPolicy>, PolicyWriteError> {
    let mut tx = pool.begin().await?;
    let mut order: Vec<usize> = (0..updates.len()).collect();
    order.sort_by_key(|&index| updates[index].0.as_str());
    for &index in &order {
        lock_default_policy_key(&mut tx, updates[index].0).await?;
    }
    let mut policies: Vec<Option<LayaPolicy>> = vec![None; updates.len()];
    for &index in &order {
        let (class, update) = &updates[index];
        let current: Option<i64> = sqlx::query_scalar(
            "SELECT version
               FROM inference_laya_policy_default
              WHERE traffic_class = $1
                FOR UPDATE",
        )
        .bind(class.as_str())
        .fetch_optional(&mut *tx)
        .await?;
        let current_version = current.unwrap_or(0);
        if update.expected_version != current_version {
            tx.rollback().await?;
            return Err(PolicyWriteError::Conflict {
                current: current_version,
            });
        }
        let evidence = json!({
            "source": "admin",
            "scope": "default",
            "note": update.note,
            "previous_version": current,
        });
        policies[index] = Some(LayaPolicy {
            tenant_id: Uuid::nil(),
            traffic_class: *class,
            mode: update.mode,
            enabled: update.enabled,
            small_safe_min_probability: update.small_safe_min_probability,
            corroborating_min_probability: update.corroborating_min_probability,
            min_margin: update.min_margin,
            holdout_percent: update.holdout_percent,
            quality_floor: update.quality_floor,
            max_routed_share_percent: update.max_routed_share_percent,
            min_net_saving_ms: update.min_net_saving_ms,
            allow_truncated: update.allow_truncated,
            max_prompt_tokens: update.max_prompt_tokens,
            max_completion_tokens: update.max_completion_tokens,
            max_laya_latency_ms: update.max_laya_latency_ms,
            version: current_version + 1,
            evidence,
        });
    }
    for policy in policies.iter().flatten() {
        upsert_default_policy_rows(&mut tx, policy, actor).await?;
    }
    sqlx::query("UPDATE policy_epoch SET epoch = epoch + 1 WHERE id = 1")
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(policies.into_iter().flatten().collect())
}

/// Admin write for one tenant-agnostic default policy class.
pub async fn admin_put_default_policy(
    pool: &PgPool,
    traffic_class: TrafficClass,
    update: &PolicyUpdate,
    actor: &PolicyActor,
) -> Result<LayaPolicy, PolicyWriteError> {
    let policies =
        admin_put_default_policies(pool, &[(traffic_class, update.clone())], actor).await?;
    policies
        .into_iter()
        .next()
        .ok_or_else(|| PolicyWriteError::Database(sqlx::Error::RowNotFound))
}

async fn upsert_policy_rows(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    policy: &LayaPolicy,
    actor: &PolicyActor,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO inference_laya_policy (
            tenant_id, traffic_class, mode, enabled,
            small_safe_min_probability, corroborating_min_probability, min_margin,
            holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
            allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
            version, evidence, updated_at
         ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,now())
         ON CONFLICT (tenant_id, traffic_class) DO UPDATE SET
            mode = EXCLUDED.mode,
            enabled = EXCLUDED.enabled,
            small_safe_min_probability = EXCLUDED.small_safe_min_probability,
            corroborating_min_probability = EXCLUDED.corroborating_min_probability,
            min_margin = EXCLUDED.min_margin,
            holdout_percent = EXCLUDED.holdout_percent,
            quality_floor = EXCLUDED.quality_floor,
            max_routed_share_percent = EXCLUDED.max_routed_share_percent,
            min_net_saving_ms = EXCLUDED.min_net_saving_ms,
            allow_truncated = EXCLUDED.allow_truncated,
            max_prompt_tokens = EXCLUDED.max_prompt_tokens,
            max_completion_tokens = EXCLUDED.max_completion_tokens,
            max_laya_latency_ms = EXCLUDED.max_laya_latency_ms,
            version = EXCLUDED.version,
            evidence = EXCLUDED.evidence,
            updated_at = now()",
    )
    .bind(policy.tenant_id)
    .bind(policy.traffic_class.as_str())
    .bind(policy.mode.as_str())
    .bind(policy.enabled)
    .bind(policy.small_safe_min_probability)
    .bind(policy.corroborating_min_probability)
    .bind(policy.min_margin)
    .bind(policy.holdout_percent)
    .bind(policy.quality_floor)
    .bind(policy.max_routed_share_percent)
    .bind(policy.min_net_saving_ms)
    .bind(policy.allow_truncated)
    .bind(policy.max_prompt_tokens)
    .bind(policy.max_completion_tokens)
    .bind(policy.max_laya_latency_ms)
    .bind(policy.version)
    .bind(&policy.evidence)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "INSERT INTO inference_laya_policy_history (
            tenant_id, traffic_class, version, mode, enabled,
            small_safe_min_probability, corroborating_min_probability, min_margin,
            holdout_percent, quality_floor, max_routed_share_percent, min_net_saving_ms,
            allow_truncated, max_prompt_tokens, max_completion_tokens, max_laya_latency_ms,
            evidence, actor_kind, actor_ref_hash
         ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19)
         ON CONFLICT (tenant_id, traffic_class, version) DO NOTHING",
    )
    .bind(policy.tenant_id)
    .bind(policy.traffic_class.as_str())
    .bind(policy.version)
    .bind(policy.mode.as_str())
    .bind(policy.enabled)
    .bind(policy.small_safe_min_probability)
    .bind(policy.corroborating_min_probability)
    .bind(policy.min_margin)
    .bind(policy.holdout_percent)
    .bind(policy.quality_floor)
    .bind(policy.max_routed_share_percent)
    .bind(policy.min_net_saving_ms)
    .bind(policy.allow_truncated)
    .bind(policy.max_prompt_tokens)
    .bind(policy.max_completion_tokens)
    .bind(policy.max_laya_latency_ms)
    .bind(&policy.evidence)
    .bind(&actor.kind)
    .bind(&actor.ref_hash)
    .execute(&mut **tx)
    .await?;
    // Every policy write moves the epoch so replicas refresh their cached policies promptly.
    sqlx::query("UPDATE policy_epoch SET epoch = epoch + 1 WHERE id = 1")
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Serialize every writer of one `(tenant, traffic_class)` policy row for the rest of the
/// transaction. Uses a Postgres transaction-scoped advisory lock so a missing row (concurrent
/// create) is serialized too, unlike `SELECT ... FOR UPDATE` on a row that does not exist yet.
async fn lock_policy_key(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    tenant_id: Uuid,
    traffic_class: TrafficClass,
) -> Result<(), sqlx::Error> {
    let key = format!("laya_policy:{tenant_id}:{}", traffic_class.as_str());
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(key)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Store a new policy version and its history row in one transaction (updater path).
pub async fn store_policy(pool: &PgPool, policy: &LayaPolicy) -> Result<(), sqlx::Error> {
    store_policy_with_actor(pool, policy, &PolicyActor::updater()).await
}

/// Store a new policy version and its history row with the acting principal recorded. A stale
/// write whose version is not newer than the stored row is skipped (`Ok(())`) so a background
/// updater that derived its version before an admin PUT cannot overwrite the newer admin row
/// or diverge from the audited history.
pub async fn store_policy_with_actor(
    pool: &PgPool,
    policy: &LayaPolicy,
    actor: &PolicyActor,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    lock_policy_key(&mut tx, policy.tenant_id, policy.traffic_class).await?;
    let current: Option<i64> = sqlx::query_scalar(
        "SELECT version
           FROM inference_laya_policy
          WHERE tenant_id = $1 AND traffic_class = $2",
    )
    .bind(policy.tenant_id)
    .bind(policy.traffic_class.as_str())
    .fetch_optional(&mut *tx)
    .await?;
    if current.is_some_and(|version| version >= policy.version) {
        tx.rollback().await?;
        return Ok(());
    }
    upsert_policy_rows(&mut tx, policy, actor).await?;
    tx.commit().await?;
    Ok(())
}

/// Admin write: optimistically version a policy update, store it with its actor and bump
/// `policy_epoch` so every replica refreshes its cache on its next poll.
pub async fn admin_put_policy(
    pool: &PgPool,
    tenant_id: Uuid,
    traffic_class: TrafficClass,
    update: &PolicyUpdate,
    actor: &PolicyActor,
) -> Result<LayaPolicy, PolicyWriteError> {
    let mut tx = pool.begin().await?;
    lock_policy_key(&mut tx, tenant_id, traffic_class).await?;
    let current: Option<i64> = sqlx::query_scalar(
        "SELECT version
           FROM inference_laya_policy
          WHERE tenant_id = $1 AND traffic_class = $2
            FOR UPDATE",
    )
    .bind(tenant_id)
    .bind(traffic_class.as_str())
    .fetch_optional(&mut *tx)
    .await?;
    let current_version = current.unwrap_or(0);
    if update.expected_version != current_version {
        return Err(PolicyWriteError::Conflict {
            current: current_version,
        });
    }
    let evidence = json!({
        "source": "admin",
        "note": update.note,
        "previous_version": current,
    });
    let policy = LayaPolicy {
        tenant_id,
        traffic_class,
        mode: update.mode,
        enabled: update.enabled,
        small_safe_min_probability: update.small_safe_min_probability,
        corroborating_min_probability: update.corroborating_min_probability,
        min_margin: update.min_margin,
        holdout_percent: update.holdout_percent,
        quality_floor: update.quality_floor,
        max_routed_share_percent: update.max_routed_share_percent,
        min_net_saving_ms: update.min_net_saving_ms,
        allow_truncated: update.allow_truncated,
        max_prompt_tokens: update.max_prompt_tokens,
        max_completion_tokens: update.max_completion_tokens,
        max_laya_latency_ms: update.max_laya_latency_ms,
        version: current_version + 1,
        evidence,
    };
    upsert_policy_rows(&mut tx, &policy, actor).await?;
    tx.commit().await?;
    Ok(policy)
}

/// The Laya circuit breaker: closed until consecutive failures cross the threshold, then open for
/// the cooldown, then half-open for one probe. Any error on the synchronous path falls back to the
/// normal provider; the breaker only avoids dialling a known-bad Laya on every request.
#[derive(Debug)]
pub struct CircuitBreaker {
    failure_threshold: u32,
    cooldown: Duration,
    state: Mutex<BreakerState>,
}

#[derive(Debug)]
enum BreakerState {
    Closed { failures: u32 },
    Open { until: Instant },
    HalfOpen,
}

impl CircuitBreaker {
    pub fn new(failure_threshold: u32, cooldown: Duration) -> Self {
        Self {
            failure_threshold: failure_threshold.max(1),
            cooldown,
            state: Mutex::new(BreakerState::Closed { failures: 0 }),
        }
    }

    /// Whether a call may be attempted now. An expired open breaker permits one half-open probe.
    pub fn allow(&self) -> bool {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let probe = match &*state {
            BreakerState::Closed { .. } => return true,
            BreakerState::Open { until } => Instant::now() >= *until,
            BreakerState::HalfOpen => return false,
        };
        if probe {
            *state = BreakerState::HalfOpen;
            crate::metrics::record_laya_breaker("half_open");
            crate::metrics::set_laya_breaker_open(false);
            true
        } else {
            false
        }
    }

    /// Whether the breaker is currently blocking calls. A half-open probe is allowed, so it is not
    /// reported as open for gate decisions.
    pub fn is_open(&self) -> bool {
        let state = self
            .state
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        match &*state {
            BreakerState::Closed { .. } | BreakerState::HalfOpen => false,
            BreakerState::Open { until } => Instant::now() < *until,
        }
    }

    pub fn record_success(&self) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let was_open = !matches!(*state, BreakerState::Closed { .. });
        *state = BreakerState::Closed { failures: 0 };
        if was_open {
            crate::metrics::record_laya_breaker("closed");
            crate::metrics::set_laya_breaker_open(false);
        }
    }

    pub fn record_failure(&self) {
        let now = Instant::now();
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let should_open = match &mut *state {
            BreakerState::Closed { failures } => {
                *failures = failures.saturating_add(1);
                *failures >= self.failure_threshold
            }
            BreakerState::Open { .. } | BreakerState::HalfOpen => true,
        };
        if should_open {
            *state = BreakerState::Open {
                until: now + self.cooldown,
            };
            crate::metrics::record_laya_breaker("open");
            crate::metrics::set_laya_breaker_open(true);
        }
    }
}
