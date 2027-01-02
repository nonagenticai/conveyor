#![forbid(unsafe_code)]
//! T1 — the plan spine's pure vocabulary (SPEC_V2 §5.1, §5.3–§5.5, §8.2, §8.3).
//!
//! Everything here is arithmetic or a refusal. The store writes what these functions agreed
//! to; the database's CHECKs are the second lock, never the first (CONTRACT §2).
//!
//! Two rules are worth naming because they are the slice's whole point:
//!
//! * **WSJF is computed on read** from four typed, non-negative integers and `job_size > 0`.
//!   There is no score column; a stored score would become a stale opinion (D-T1-4).
//! * **A benefit profile without a measured baseline and target, a measurement method, an owner,
//!   its capabilities and its operational area is a wish.** [`benefit_profile_missing`] returns
//!   the exact fields that are absent, so the refusal can name them (D-T1-9).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;
use uuid::Uuid;

/// The WBS node kinds (§10.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WbsKind {
    /// A project phase (the ADM phases use this kind).
    Phase,
    /// A deliverable.
    Deliverable,
    /// A work package (the card-bearing unit).
    WorkPackage,
    /// A milestone.
    Milestone,
}

impl WbsKind {
    /// The stored spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Phase => "phase",
            Self::Deliverable => "deliverable",
            Self::WorkPackage => "work_package",
            Self::Milestone => "milestone",
        }
    }

    /// Parse a stored or posted spelling.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "phase" => Some(Self::Phase),
            "deliverable" => Some(Self::Deliverable),
            "work_package" => Some(Self::WorkPackage),
            "milestone" => Some(Self::Milestone),
            _ => None,
        }
    }
}

/// The four WSJF inputs (§8.2). All non-negative; `job_size` must be at least 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WsjfInputs {
    /// `business_value`.
    pub business_value: i32,
    /// `time_criticality`.
    pub time_criticality: i32,
    /// `risk_reduction`.
    pub risk_reduction: i32,
    /// `job_size`; divides the sum.
    pub job_size: i32,
}

impl Default for WsjfInputs {
    fn default() -> Self {
        Self {
            business_value: 0,
            time_criticality: 0,
            risk_reduction: 0,
            job_size: 1,
        }
    }
}

/// The reasons the plan spine refuses.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum PlanError {
    /// `job_size` is zero or negative; the score divides by it.
    #[error("job_size must be at least 1")]
    JobSizeNotPositive,
    /// One of the four WSJF inputs is negative.
    #[error("{field} must be non-negative")]
    WsjfInputNegative {
        /// The offending field.
        field: &'static str,
    },
    /// A change request is missing its impact analysis or its baseline reference.
    #[error("a change request needs an impact block and the baseline it changes")]
    ChangeImpactMissing,
    /// A benefit profile is missing one of its mandatory measurement fields.
    #[error("a benefit profile is missing: {missing:?}")]
    BenefitProfileIncomplete {
        /// The absent field names, in the §8.3 order.
        missing: Vec<&'static str>,
    },
    /// A benefit profile cannot enter active/realized status without its approval gate.
    #[error(
        "benefit_profile_approval_required: status {status} needs an approved benefit_profile gate"
    )]
    BenefitProfileApprovalRequired {
        /// The requested status.
        status: String,
    },
    /// A refinement names a WBS node outside the cadence's programme.
    #[error("wbs {item_id} does not belong to the cadence's programme")]
    WbsOutsideProgramme {
        /// The offending WBS node.
        item_id: Uuid,
    },
    /// A benefits-map edge is missing one of its five levels.
    #[error("a benefits-map edge is missing: {missing:?}")]
    BenefitMapIncomplete {
        /// The absent level names.
        missing: Vec<&'static str>,
    },
    /// A benefits-map edge's `output_ref` names no WBS node of the edge's programme.
    ///
    /// The dependency-slip read matches `benefit_link.output_ref` to `wbs_node.id`; an edge
    /// whose output is a label can never participate, so it is refused at write time.
    #[error("output_ref {output_ref:?} names no wbs_node of this programme")]
    BenefitOutputUnresolved {
        /// The caller's unchecked string.
        output_ref: String,
    },
    /// A tranche review with no baselines, benefit status, risk or blueprint evidence is
    /// refused.
    #[error(
        "a tranche review needs baselines, benefit status, the risk register and blueprint \
         alignment as evidence"
    )]
    TrancheReviewEvidenceMissing,
    /// A review cites an evidence id that names no row of its programme.
    #[error("tranche_review_evidence_unresolved: {class}")]
    TrancheReviewEvidenceUnresolved {
        /// The evidence class: `baselines`, `benefit_status`, `risk_register` or
        /// `blueprint_alignment`.
        class: &'static str,
    },
    /// A review cites a baseline that is not an approved management/governance/boundary baseline.
    #[error("tranche_baseline_not_approved: {kind}")]
    TrancheBaselineNotApproved {
        /// The kind the baseline row carries.
        kind: String,
    },
    /// Only a `continue` decision authorises the next tranche.
    #[error("only a continue review authorises the next tranche")]
    TrancheReviewNotContinue,
    /// A closed or retired tranche cannot be reviewed.
    #[error("the tranche is {state}; a closed or retired tranche cannot be reviewed")]
    TrancheNotReviewable {
        /// The state the row carries.
        state: String,
    },
    /// A tranche close already has its one review.
    #[error("the tranche close already has a review")]
    TrancheAlreadyReviewed,
    /// A `continue` review needs the next tranche in the plan.
    #[error("the tranche plan has no next tranche to authorise")]
    NextTrancheMissing,
    /// The next tranche is not `planned`, so a `continue` cannot authorise it.
    #[error("the next tranche is {state}; only a planned tranche can be authorised")]
    NextTrancheNotPlanned {
        /// The state the next row carries.
        state: String,
    },
    /// A terminal `close` belongs to the last tranche; a later tranche in the plan makes it
    /// illegal, so a close can never silently end a tranche that still has work behind it.
    #[error(
        "the tranche has a later tranche in the plan; a terminal close is only for the last tranche"
    )]
    TrancheCloseNotTerminal,
    /// Tranches close side by side, but never before what they depend on: a prerequisite recorded
    /// in the plan is unfinished (#4597).
    #[error("tranche {number} depends on unfinished work: {detail}")]
    TrancheDependencyOpen {
        /// The reviewed tranche's number.
        number: i32,
        /// Every unfinished prerequisite and who needs it.
        detail: String,
    },
    /// The stored facts do not let the tranche end: a member project is not done, a fact is not
    /// stored, or the review names a commit or a declaration that does not count (#4597).
    #[error("the tranche exit gate refuses: {detail}")]
    TrancheExitGateRefused {
        /// Every reason, naming the member project it belongs to.
        detail: String,
    },
    /// A standing-project declaration does not match the record it is made on (#4597).
    #[error("the standing-project declaration is refused: {detail}")]
    StandingDeclarationRefused {
        /// The refusal detail.
        detail: String,
    },
    /// A terminal `close` was recorded without every declared exit criterion assessed met.
    #[error("the tranche exit set is unmet: {criterion}")]
    TrancheExitSetUnmet {
        /// The criterion the review did not assess as met.
        criterion: String,
    },
    /// A dependency edge closed a cycle.
    #[error("the dependency {from} -> {to} would close a cycle")]
    DependencyCycle {
        /// The edge's source project.
        from: Uuid,
        /// The edge's target project.
        to: Uuid,
    },
    /// A project cannot depend on itself.
    #[error("a project cannot depend on itself")]
    SelfDependency,
    /// A WBS node cannot depend on itself.
    #[error("a WBS node cannot depend on itself")]
    WbsSelfDependency,
    /// A WBS dependency edge would close a cycle.
    #[error("the WBS dependency {from} -> {to} would close a cycle")]
    WbsDependencyCycle {
        /// The edge's source node.
        from: Uuid,
        /// The edge's target node.
        to: Uuid,
    },
    /// A WBS dependency edge names a node that is not in this tenant's WBS.
    #[error("WBS node {node} is not in this tenant's WBS")]
    WbsDependencyUnresolved {
        /// The missing node.
        node: Uuid,
    },
    /// A WBS dependency edge was named twice in the same set.
    #[error("the WBS dependency {to} ({kind}) is named more than once")]
    WbsDependencyDuplicate {
        /// The repeated prerequisite.
        to: Uuid,
        /// The repeated edge kind.
        kind: String,
    },
    /// A benefit dependency would close a cycle.
    #[error("the benefit dependency {from} -> {to} would close a cycle")]
    BenefitDependencyCycle {
        /// The benefit the edge would add as depending.
        from: Uuid,
        /// The benefit it would depend on.
        to: Uuid,
    },
    /// A benefit named in an edge is not in the programme the edge belongs to.
    #[error("benefit {benefit_id} is not in the programme")]
    BenefitNotInProgramme {
        /// The profile that failed the programme check.
        benefit_id: Uuid,
    },
    /// A benefit cannot depend on itself.
    #[error("a benefit cannot depend on itself")]
    SelfBenefitDependency,
    /// A benefit has no measured baseline, so it cannot claim a realized improvement.
    #[error("benefit_baseline_missing")]
    BenefitBaselineMissing,
    /// A realization record's measurement is not a number with a usable unit.
    #[error("benefit_measurement_invalid")]
    BenefitMeasurementInvalid {
        /// The offending field.
        field: &'static str,
    },
    /// A cited reading carries no evidence behind it.
    #[error("benefit_measurement_evidence_missing")]
    BenefitMeasurementEvidenceMissing,
    /// A benefit has no `post` measurement after the transition was enacted, so a realization
    /// claim or a post-transition timestamp is an assertion without a reading.
    #[error("benefit_post_measurement_missing")]
    BenefitPostMeasurementMissing,
    /// An approved benefit profile's measurement fields change only through an approved change.
    #[error("benefit_change_required")]
    BenefitChangeRequired,
    /// The cited change is not an approved change request of the profile's project.
    #[error("change_not_approved")]
    ChangeNotApproved,
    /// A benefit profile in an open transition cannot be retired.
    #[error("benefit_in_transition")]
    BenefitInTransition,
    /// The benefit profile is already retired.
    #[error("benefit_retired")]
    BenefitRetired,
    /// A tranche under review cannot be retired.
    #[error("tranche_under_review")]
    TrancheUnderReview,
    /// The tranche is already retired.
    #[error("tranche_retired")]
    TrancheRetired,
    /// Only a paused tranche can be resumed.
    #[error("the tranche is {state}; only a paused tranche can be resumed")]
    TrancheNotPaused {
        /// The state the row carries.
        state: String,
    },
    /// The cited gate does not authorise resuming this tranche.
    #[error("approval {approval_id} is not an approved tranche.resume gate naming this tranche")]
    TrancheResumeApprovalMissing {
        /// The approval the caller cited.
        approval_id: Uuid,
    },
    /// Only a closed or authorised tranche, or a planned genesis tranche being authorised, can
    /// be reopened.
    #[error(
        "the tranche is {state}; only a closed or authorised tranche (or a planned genesis tranche being authorised) can be reopened"
    )]
    TrancheNotReopenable {
        /// The state the row carries.
        state: String,
    },
    /// The cited gate does not authorise reopening this tranche.
    #[error("approval {approval_id} is not an approved tranche.reopen gate naming this tranche")]
    TrancheReopenApprovalMissing {
        /// The approval the caller cited.
        approval_id: Uuid,
    },
    /// Only the programme's genesis tranche can be re-authorised by a reopen.
    #[error(
        "tranche {number} cannot be re-authorised; only the programme's genesis tranche can be reopened to authorised"
    )]
    TrancheReopenNotGenesis {
        /// The tranche number that was refused.
        number: i32,
    },
    /// The cited decision document is not an active, published decision in this tenant.
    #[error("decision {decision_ref} is not a published decision document in this tenant")]
    TrancheReopenDecisionInvalid {
        /// The decision document the caller cited.
        decision_ref: Uuid,
    },
    /// The cadence's kind does not match the operation that reads it.
    #[error("the cadence is {actual:?}; this operation needs {expected:?}")]
    CadenceWrongKind {
        /// The kind the operation needs.
        expected: &'static str,
        /// The kind the row carries.
        actual: String,
    },
    /// A cadence state move the state machine does not allow.
    #[error("the cadence is {from}; it cannot move to {to}")]
    CadenceIllegalTransition {
        /// The state the row carries.
        from: String,
        /// The state the caller asked for.
        to: String,
    },
    /// A cadence names no target board in its metadata.
    #[error("the cadence names no target board in meta.board_id")]
    CadenceBoardMissing,
    /// A cadence names no card type in its metadata, or the code is unknown.
    #[error("the cadence names no known card type in meta.card_type_code")]
    CadenceCardTypeMissing,
    /// A demo credit names a deliverable that is not accepted.
    #[error("a demo credit needs a completed (accepted) deliverable")]
    DemoDeliverableNotComplete,
    /// A demo credit names a deliverable with no evidence ref — no demo, no credit.
    #[error("gate_evidence_missing")]
    DemoEvidenceMissing,
    /// A demo credit names evidence that is not a typed reference (a blank string, null or an
    /// empty object is not evidence a demo can exhibit).
    #[error("demo_evidence_untyped")]
    DemoEvidenceUntyped,
    /// A retro closes while one of its findings has no lesson content.
    #[error("the retro finding {0:?} has no lesson content")]
    RetroFindingIncomplete(String),
    /// A retro closes while one of its findings has no lesson.
    #[error("the retro finding {0:?} has no lesson")]
    RetroFindingWithoutLesson(String),
    /// A project in a programme starts before the first tranche is authorised.
    #[error("tranche_not_authorised")]
    TrancheNotAuthorised,
    /// A tranche baseline changes only through a cited, approved change request.
    #[error("rebaseline_requires_change")]
    RebaselineRequiresChange,
    /// The programme has no benefits realization plan.
    #[error("realization_plan_missing")]
    RealizationPlanMissing,
    /// The realization plan does not name who continues measurement after closure.
    #[error("post_closure_owner_missing")]
    PostClosureOwnerMissing,
    /// The programme has no approved closure asset among its projects.
    #[error("closure_asset_missing")]
    ClosureAssetMissing,
    /// A lesson carries no evidence reference at all.
    #[error("lesson_evidence_missing")]
    LessonEvidenceMissing,
}

/// Compute the WSJF score from the four stored inputs.
///
/// `(business_value + time_criticality + risk_reduction) / job_size`. The result is a
/// `f64` because the spec's arithmetic is a ratio; it is never persisted.
pub fn wsjf(inputs: WsjfInputs) -> Result<f64, PlanError> {
    if inputs.business_value < 0 {
        return Err(PlanError::WsjfInputNegative {
            field: "business_value",
        });
    }
    if inputs.time_criticality < 0 {
        return Err(PlanError::WsjfInputNegative {
            field: "time_criticality",
        });
    }
    if inputs.risk_reduction < 0 {
        return Err(PlanError::WsjfInputNegative {
            field: "risk_reduction",
        });
    }
    if inputs.job_size <= 0 {
        return Err(PlanError::JobSizeNotPositive);
    }
    let sum = i64::from(inputs.business_value)
        + i64::from(inputs.time_criticality)
        + i64::from(inputs.risk_reduction);
    Ok(sum as f64 / f64::from(inputs.job_size))
}

/// The top-level keys a change's §5.5 impact block may carry.
const CHANGE_IMPACT_KEYS: [&str; 4] = ["scope", "schedule", "cost", "risk"];

/// The guide's risk response categories (2016 workshop guide, "Risks and issues"; #1590).
///
/// The migration's CHECK is the second lock; this is the first.
pub const RESPONSE_CATEGORIES: [&str; 7] = [
    "avoid", "reduce", "transfer", "accept", "exploit", "enhance", "share",
];

/// The guide's issue categories (2016 workshop guide, "Risks and issues"; #1590).
pub const ISSUE_CATEGORIES: [&str; 3] = ["change_request", "issue", "question"];

/// The guide's issue severity levels (2016 workshop guide, "Risks and issues"; #1590).
///
/// Legacy rows keep free text: the action checks a supplied value, the column has no CHECK.
pub const ISSUE_SEVERITIES: [&str; 4] = ["critical", "major", "significant", "minor"];

/// Refuse a change request that has no impact analysis or no baseline.
///
/// SPEC_V2 §5.5's impact block is a real scope/schedule/cost/risk analysis, not a placeholder:
/// a JSON object carrying at least one of those top-level keys with a non-null value. `{}`, a
/// bare number, a string, an array and `null` are all "no analysis" — an approver reading them
/// sees no delta to weigh.
pub fn validate_change(
    impact: Option<&Value>,
    baseline_ref: Option<Uuid>,
) -> Result<(), PlanError> {
    let has_analysis = impact.is_some_and(|value| {
        value.as_object().is_some_and(|block| {
            CHANGE_IMPACT_KEYS
                .iter()
                .any(|key| block.get(*key).is_some_and(|delta| !delta.is_null()))
        })
    });
    if !has_analysis || baseline_ref.is_none() {
        return Err(PlanError::ChangeImpactMissing);
    }
    Ok(())
}

/// A measurement is a real reading, not a placeholder: a number or a non-empty structured
/// document, never null/blank/an empty container and never the literal "not measured".
fn is_measurement(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => {
            !text.trim().is_empty() && !text.eq_ignore_ascii_case("not measured")
        }
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        _ => true,
    }
}

/// Whether a benefit profile field value is present: a non-empty string, array, object or a
/// number/bool. A placeholder string is absent.
fn profile_value_present(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => {
            !text.trim().is_empty() && !text.eq_ignore_ascii_case("not measured")
        }
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        _ => true,
    }
}

/// The mandatory fields a benefit profile must carry, in the §8.3 six field-group order.
///
/// The return entries name the group and the absent field (`group: field`) so a refusal makes
/// both the missing group and the concrete field visible.
pub fn benefit_profile_missing(profile: &BenefitProfileFields) -> Vec<&'static str> {
    let mut missing = Vec::new();
    // Identification and purpose.
    if profile.reference.trim().is_empty() {
        missing.push("identification_and_purpose: reference");
    }
    if profile.description.trim().is_empty() {
        missing.push("identification_and_purpose: description");
    }
    if profile.category.trim().is_empty() {
        missing.push("identification_and_purpose: category");
    }
    if !profile
        .objectives
        .as_array()
        .is_some_and(|items| !items.is_empty())
    {
        missing.push("identification_and_purpose: objectives");
    }
    if profile.observable_outcome.trim().is_empty() {
        missing.push("identification_and_purpose: observable_outcome");
    }
    // Performance.
    if !profile
        .kpis
        .as_array()
        .is_some_and(|items| !items.is_empty())
    {
        missing.push("performance: kpis");
    }
    if !profile.baseline.as_ref().is_some_and(is_measurement) {
        missing.push("performance: baseline");
    }
    if !profile.target.as_ref().is_some_and(is_measurement) {
        missing.push("performance: target");
    }
    if profile.measurement_method.trim().is_empty() {
        missing.push("performance: measurement_method");
    }
    // Cost.
    if !profile_value_present(&profile.cost) {
        missing.push("cost: cost");
    }
    // Conditions.
    if !profile
        .capabilities
        .as_array()
        .is_some_and(|items| !items.is_empty())
    {
        missing.push("conditions: capabilities");
    }
    if !profile
        .preconditions
        .as_array()
        .is_some_and(|items| !items.is_empty())
    {
        missing.push("conditions: preconditions");
    }
    // Uncertainty and dependencies.
    if !profile
        .risks
        .as_array()
        .is_some_and(|items| !items.is_empty())
    {
        missing.push("uncertainty_and_dependencies: risks");
    }
    // Responsibility and attribution.
    if profile.owner_job_id.is_none() {
        missing.push("responsibility_and_attribution: owner_job_id");
    }
    if profile.benefit_owner_job_id.is_none() {
        missing.push("responsibility_and_attribution: benefit_owner_job_id");
    }
    if profile.operational_area.trim().is_empty() {
        missing.push("responsibility_and_attribution: operational_area");
    }
    missing
}

/// The unit texts that describe an absent measurement, never a measurement.
const PLACEHOLDER_UNITS: [&str; 11] = [
    "not measured",
    "unmeasured",
    "not applicable",
    "n/a",
    "na",
    "none",
    "unknown",
    "tbd",
    "tbc",
    "placeholder",
    "-",
];

/// A baseline or post reading is a number and a unit; an interim reading may be qualitative.
///
/// `kind` is the stored vocabulary (`baseline | interim | post`). A missing value, a blank unit
/// or a placeholder unit is not a measurement, so a realized claim built on it would be an
/// opinion. The `benefit_measurement` CHECK is the second lock.
pub fn validate_benefit_reading(
    kind: &str,
    actual_value: Option<f64>,
    unit: &str,
) -> Result<(), PlanError> {
    if !matches!(kind, "baseline" | "post") {
        return Ok(());
    }
    if actual_value.is_none_or(|value| !value.is_finite()) {
        return Err(PlanError::BenefitMeasurementInvalid {
            field: "actual_value",
        });
    }
    let unit = unit.trim();
    if unit.is_empty() || PLACEHOLDER_UNITS.contains(&unit.to_ascii_lowercase().as_str()) {
        return Err(PlanError::BenefitMeasurementInvalid { field: "unit" });
    }
    Ok(())
}

/// Evidence behind a reading or a realization: a non-empty object, list or text. A blank
/// string, `{}` or an empty list is a slot, not evidence.
pub fn evidence_present(evidence: &Value) -> bool {
    match evidence {
        Value::Null => false,
        Value::String(text) => !text.trim().is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        _ => true,
    }
}

/// The profile fields the §8.3 six-group completeness rule reads.
#[derive(Clone, Debug, Default)]
pub struct BenefitProfileFields {
    /// The reference (identity).
    pub reference: String,
    /// The description.
    pub description: String,
    /// The category.
    pub category: String,
    /// The objectives.
    pub objectives: Value,
    /// The observable outcome.
    pub observable_outcome: String,
    /// The affected KPIs.
    pub kpis: Value,
    /// The measured baseline; `None` is a gap, never a default.
    pub baseline: Option<Value>,
    /// The target.
    pub target: Option<Value>,
    /// How the KPI is measured.
    pub measurement_method: String,
    /// The financial value, where expressible.
    pub financial_value: String,
    /// The cost of realizing the benefit.
    pub cost: Value,
    /// The capabilities the benefit depends on (§8.3); an empty array is a gap.
    pub capabilities: Value,
    /// The outcomes that must already exist / changes to operating practice.
    pub preconditions: Value,
    /// Related risks and issues / external dependencies.
    pub risks: Value,
    /// The job that realizes the benefit.
    pub owner_job_id: Option<Uuid>,
    /// The BCM job that owns the benefit.
    pub benefit_owner_job_id: Option<Uuid>,
    /// The operational area that must change (§8.3); blank is a gap.
    pub operational_area: String,
}

/// Whether a benefit profile status agrees with its derived realisation state.
///
/// `realized` requires the realisation row to be `realised`; a `realised` row requires the
/// profile to claim `realized` or be active under measurement. Draft profiles cannot carry a
/// realised row; retired rows align with retired or closed profiles.
pub fn benefit_status_agrees(status: &str, state: &str) -> bool {
    match state {
        "realised" => matches!(status, "realized" | "active"),
        "retired" => matches!(status, "retired" | "closed"),
        _ => !matches!(status, "realized" | "retired"),
    }
}

/// The five levels a benefits-map edge must name (§8.3).
pub fn benefit_map_missing(edge: &BenefitMapFields) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if edge.output_ref.trim().is_empty() {
        missing.push("output");
    }
    if edge.capability_ref.trim().is_empty() {
        missing.push("capability");
    }
    if edge.operational_outcome.trim().is_empty() {
        missing.push("operational_outcome");
    }
    if edge.strategic_objective.trim().is_empty() {
        missing.push("strategic_objective");
    }
    missing
}

/// The four text levels of a benefits-map edge (the benefit is its FK).
#[derive(Clone, Debug, Default)]
pub struct BenefitMapFields {
    /// The project output.
    pub output_ref: String,
    /// The capability the output enables.
    pub capability_ref: String,
    /// The operational outcome the capability changes.
    pub operational_outcome: String,
    /// The strategic objective the benefit serves.
    pub strategic_objective: String,
}

/// Whether a tranche review carries the four evidence classes §8.3 requires.
///
/// The classes are `baselines`, `benefit_status`, `risk_register` and `blueprint_alignment` —
/// the tranche-review BPMN's "assemble baselines, benefit status, risks and blueprint
/// alignment". Each class is a non-empty array of UUID strings: the review cites rows, never a
/// prose summary of them. Whether the ids resolve is a store question; this predicate is
/// DB-free.
pub fn tranche_review_has_evidence(evidence: &Value) -> bool {
    [
        "baselines",
        "benefit_status",
        "risk_register",
        "blueprint_alignment",
    ]
    .iter()
    .all(|key| {
        evidence
            .get(*key)
            .and_then(Value::as_array)
            .is_some_and(|ids| {
                !ids.is_empty()
                    && ids.iter().all(|id| {
                        id.as_str()
                            .is_some_and(|text| Uuid::parse_str(text).is_ok())
                    })
            })
    })
}
