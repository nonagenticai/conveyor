//! Development projects — the self-development path (SPEC_V2 §5.2, §5.4, §6.4, §9.1, §9.3,
//! §12 T6; issue #80).
//!
//! Pure rules only. The store writes what these agree to and the action layer is the transport;
//! the database refuses the vocabulary.
//!
//! Three properties live here in their checkable form:
//!
//! - **no step may be skipped** ([`Step::requires`]): every step names its predecessors, and
//!   closure requires the full ordered set;
//! - **evidence is typed** ([`validate_evidence`]): a branch names its base, a PR carries a
//!   number/url/head, a CI verdict is `green` or `red`, a live check carries the serving digest
//!   and a 200 from `/health`;
//! - **auto-merge is conditions, never a constant** ([`AutoMergeConditions`]): every value is
//!   read from the tenant's policy row and evaluated against the project's recorded evidence.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Timestamp;

/// The gate set a development project is chartered with (§5.2: design conditional, merge,
/// deploy). The project's own actions cannot change it (§9.3).
pub const DEFAULT_GATE_SET: [&str; 3] = ["review", "merge", "deploy"];

/// The surfaces a development project may not change for itself (§9.3). A governance project
/// with a different approver set changes them.
///
/// `proof_policy` is the one surface whose `required` flag may be tightened through the action:
/// the specification pin is never rewritten, and the implementer can never loosen it (#837).
pub const JUDGING_SURFACES: [&str; 4] =
    ["gate_set", "approval_policy", "instrument", "proof_policy"];

/// The approver kind an approval-policy row names (§6.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApproverKind {
    /// A person decides the gate. The default.
    Human,
    /// The tenant's earned auto-merge policy decides, when its conditions hold.
    Auto,
    /// The triage agent decides (the lane's explicit non-governance declaration, §5.4).
    TriageAgent,
    /// A deterministic rule decides.
    Rule,
    /// Another agent decides.
    Agent,
    /// A per-tenant channel service account decides (S06d's connector identity).
    Service,
}

impl ApproverKind {
    /// The stored and wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Auto => "auto",
            Self::TriageAgent => "triage_agent",
            Self::Rule => "rule",
            Self::Agent => "agent",
            Self::Service => "service",
        }
    }
}

impl fmt::Display for ApproverKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a string is not an approver kind.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("unknown approver kind {0:?}")]
pub struct ApproverKindError(pub String);

impl FromStr for ApproverKind {
    type Err = ApproverKindError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "human" => Ok(Self::Human),
            "auto" => Ok(Self::Auto),
            "triage_agent" => Ok(Self::TriageAgent),
            "rule" => Ok(Self::Rule),
            "agent" => Ok(Self::Agent),
            "service" => Ok(Self::Service),
            other => Err(ApproverKindError(other.to_owned())),
        }
    }
}

impl From<crate::approval::DeciderKind> for ApproverKind {
    fn from(kind: crate::approval::DeciderKind) -> Self {
        match kind {
            crate::approval::DeciderKind::Human => Self::Human,
            crate::approval::DeciderKind::TriageAgent => Self::TriageAgent,
            crate::approval::DeciderKind::Rule => Self::Rule,
            crate::approval::DeciderKind::Agent => Self::Agent,
            crate::approval::DeciderKind::Service => Self::Service,
        }
    }
}

// The decision function lives in the dependency-free leaf so a Rust→Lean extractor can translate
// it (#2311). Re-exported here so every `crate::development::Step` path still resolves.
pub use conveyor_proof_core::{Step, StepError};
// The tolerance decision (`tolerated`) and its case type move to the same leaf (#2422); the rule
// table below keeps the reasons and delegates its verdict to that function.
pub use conveyor_proof_core::AppliedVersionCase;

/// Why a step's evidence is not the shape the step writes.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct EvidenceError(pub String);

fn non_empty<'a>(evidence: &'a Value, key: &str) -> Result<&'a str, EvidenceError> {
    match evidence.get(key).and_then(Value::as_str) {
        Some(value) if !value.trim().is_empty() => Ok(value),
        _ => Err(EvidenceError(format!("`{key}` must be a non-empty string"))),
    }
}

fn hex(value: &str, key: &str, min: usize, max: usize) -> Result<(), EvidenceError> {
    if (min..=max).contains(&value.len()) && value.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(EvidenceError(format!(
            "`{key}` must be {min}..={max} hexadecimal characters"
        )))
    }
}

fn integer(evidence: &Value, key: &str) -> Result<i64, EvidenceError> {
    evidence
        .get(key)
        .and_then(Value::as_i64)
        .ok_or_else(|| EvidenceError(format!("`{key}` must be an integer")))
}

fn string_array(evidence: &Value, key: &str) -> Result<Vec<String>, EvidenceError> {
    let Some(items) = evidence.get(key).and_then(Value::as_array) else {
        return Err(EvidenceError(format!(
            "`{key}` must be an array of non-empty strings"
        )));
    };
    if items.is_empty() {
        return Err(EvidenceError(format!("`{key}` must not be empty")));
    }
    items
        .iter()
        .map(|item| {
            item.as_str()
                .filter(|value| !value.trim().is_empty())
                .map(str::to_owned)
                .ok_or_else(|| {
                    EvidenceError(format!("`{key}` must be an array of non-empty strings"))
                })
        })
        .collect()
}

/// Whether two recorded shas name one commit; the evidence may carry an abbreviated sha.
fn same_commit(left: &str, right: &str) -> bool {
    let length = left.len().min(right.len());
    left.get(..length)
        .zip(right.get(..length))
        .is_some_and(|(left, right)| left.eq_ignore_ascii_case(right))
}

/// The commit a pull request or CI verdict is about; no other step brings a commit of its own.
#[must_use]
pub fn evidence_commit(step: Step, evidence: &Value) -> Option<&str> {
    let key = match step {
        Step::PullRequest => "head_sha",
        Step::Ci => "sha",
        _ => return None,
    };
    evidence.get(key).and_then(Value::as_str)
}

/// Whether `evidence` may be recorded for a step that already has evidence (conveyor#4713).
///
/// A reworked change is a new commit on the same pull request, so it brings its own pull request
/// head and its own CI verdict. `recorded` holds the project's evidence, oldest first. What was
/// recorded stays true, so the later evidence is refused:
///
/// - after the merge, and for every step other than `pull_request` and `ci`;
/// - for a commit the step already names: a red verdict is never replaced by a green one;
/// - for a CI verdict on a commit that is not the pull request's current head.
#[must_use]
pub fn is_later_evidence(step: Step, evidence: &Value, recorded: &[(&str, &Value)]) -> bool {
    let of = |wanted: Step| {
        recorded
            .iter()
            .filter(move |(name, _)| *name == wanted.as_str())
            .map(move |(_, evidence)| evidence_commit(wanted, evidence))
    };
    let Some(new) = evidence_commit(step, evidence) else {
        return false;
    };
    if recorded
        .iter()
        .any(|(name, _)| *name == Step::Merge.as_str())
        || of(step).any(|old| old.is_none_or(|old| same_commit(old, new)))
    {
        return false;
    }
    step != Step::Ci
        || of(Step::PullRequest)
            .next_back()
            .flatten()
            .is_some_and(|head| head.eq_ignore_ascii_case(new))
}

// ── the rollback boundary (issue #669) ──────────────────────────────────────────────────

// `AppliedVersionCase` is re-exported from `conveyor-proof-core` above. These cases are
// governance facts, not sqlx details: the runtime migrator (`conveyor_store::migrate`) takes
// its tolerance from [`APPLIED_VERSION_RULES`], and the deploy gate and rollback action take
// their boundary from [`RollbackBoundary`]. Keeping both in view means one reviewer reads the
// whole rule instead of finding it restated in three places (issue #669).

/// One row of [`APPLIED_VERSION_RULES`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppliedVersionRule {
    /// The ledger case this row decides.
    pub case: AppliedVersionCase,
    /// What the runtime migrator does when it meets the case.
    pub tolerated: bool,
    /// Why. A row changes only with the reason it records.
    pub reason: &'static str,
}

/// The one table the runtime migrator's tolerance is derived from.
///
/// The tolerance is a rollback requirement, not a sqlx convenience: an application-only
/// rollback starts the prior release against the newer schema, so the prior binary must
/// tolerate applied versions it does not embed. That is sound only under the expand/contract
/// obligation every migration carries (`migrations/README.md`).
pub const APPLIED_VERSION_RULES: &[AppliedVersionRule] = &[
    AppliedVersionRule {
        case: AppliedVersionCase::NewerThanEmbedded,
        tolerated: true,
        reason: "an application-only rollback starts the prior release against the newer \
                 schema; safe only because every migration is expand/contract",
    },
    AppliedVersionRule {
        case: AppliedVersionCase::EmbeddedChecksumChanged,
        tolerated: false,
        reason: "an edited applied migration is an integrity failure (VersionMismatch), never \
                 a rollback case",
    },
];

/// Whether the runtime migrator tolerates `case`, delegated to the extracted pure function.
///
/// The verdict is `conveyor_proof_core::tolerated`; the domain test
/// `the_rule_table_agrees_with_the_extracted_tolerance_function` asserts every
/// [`APPLIED_VERSION_RULES`] row's `tolerated` column equals it, so the table (with its
/// reasons) and the proved function cannot drift apart.
#[must_use]
pub fn applied_version_tolerated(case: AppliedVersionCase) -> bool {
    conveyor_proof_core::tolerated(case)
}

/// Which rollback a deploy's recorded plan permits, decided once and read by the deploy gate,
/// the rollback action and their tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RollbackBoundary {
    /// The deploy's migrations are expand/contract: the prior release may serve against the
    /// newer schema, so an application-only rollback is allowed.
    Application,
    /// A non-additive migration: the prior release cannot serve against the newer schema.
    /// Only a restore to the matching schema generation, through the named gated ops path,
    /// rolls the change back.
    SchemaRestore {
        /// The plan's gated restore path.
        restore_path: String,
    },
}

impl RollbackBoundary {
    /// Decide the boundary from a rollback plan's own declaration.
    ///
    /// `backward_compatible` is the plan's statement that every migration the deploy carries
    /// is expand/contract. A `false` plan without a non-empty `restore_path` is invalid
    /// evidence — there is no third, application-shaped answer.
    pub fn decide(
        backward_compatible: bool,
        restore_path: Option<&str>,
    ) -> Result<Self, EvidenceError> {
        if backward_compatible {
            return Ok(Self::Application);
        }
        let restore_path = restore_path
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .ok_or_else(|| {
                EvidenceError(
                    "`restore_path` is required when `backward_compatible` is false: a \
                     non-additive migration requires a restore-based rollback through the \
                     gated ops path, never an application-only rollback"
                        .to_owned(),
                )
            })?;
        Ok(Self::SchemaRestore {
            restore_path: restore_path.to_owned(),
        })
    }

    /// Whether the prior release may serve against the newer schema.
    #[must_use]
    pub fn application_only(&self) -> bool {
        matches!(self, Self::Application)
    }

    /// The gated restore path a schema-incompatible boundary requires.
    #[must_use]
    pub fn restore_path(&self) -> Option<&str> {
        match self {
            Self::Application => None,
            Self::SchemaRestore { restore_path } => Some(restore_path),
        }
    }
}

/// Validate one step's evidence document. The action calls this before any write; the store
/// never sees a shape the step's own reader cannot use.
pub fn validate_evidence(step: Step, evidence: &Value) -> Result<(), EvidenceError> {
    if !evidence.is_object() {
        return Err(EvidenceError("evidence must be a JSON object".to_owned()));
    }
    match step {
        Step::Branch => {
            non_empty(evidence, "name")?;
            non_empty(evidence, "base")?;
        }
        Step::PullRequest => {
            let number = integer(evidence, "number")?;
            if number <= 0 {
                return Err(EvidenceError(
                    "`number` must be a positive PR number".to_owned(),
                ));
            }
            let url = non_empty(evidence, "url")?;
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return Err(EvidenceError("`url` must be an http(s) URL".to_owned()));
            }
            let head = non_empty(evidence, "head_sha")?;
            hex(head, "head_sha", 7, 64)?;
            if let Some(paths) = evidence.get("paths") {
                let paths = paths.as_array().ok_or_else(|| {
                    EvidenceError("`paths` must be an array of non-empty strings".to_owned())
                })?;
                for path in paths {
                    if path.as_str().is_none_or(|value| value.trim().is_empty()) {
                        return Err(EvidenceError(
                            "`paths` must be an array of non-empty strings".to_owned(),
                        ));
                    }
                }
            }
        }
        Step::Ci => {
            non_empty(evidence, "run_id")?;
            let sha = non_empty(evidence, "sha")?;
            hex(sha, "sha", 7, 64)?;
            non_empty(evidence, "verdict")?;
            CiVerdict::from_str(non_empty(evidence, "verdict")?)?;
        }
        Step::Merge => {
            let sha = non_empty(evidence, "merge_sha")?;
            hex(sha, "merge_sha", 40, 40)?;
        }
        Step::RollbackPlan => {
            non_empty(evidence, "prior_digest")?;
            non_empty(evidence, "method")?;
            if evidence.get("tested").and_then(Value::as_bool).is_none() {
                return Err(EvidenceError("`tested` must be a boolean".to_owned()));
            }
            string_array(evidence, "evidence")?;
            // Every migration must be expand/contract (backward-compatible with the
            // immediately prior release), because the runtime migrator lets the prior release
            // start against the newer schema. A deploy whose migrations are *not* additive
            // forbids an application-only rollback: the plan must name the restore path
            // instead (issue #669; `migrations/README.md`). `RollbackBoundary::decide` is the
            // one decision the deploy gate, the rollback action and their tests read.
            let backward_compatible = evidence
                .get("backward_compatible")
                .and_then(Value::as_bool)
                .ok_or_else(|| {
                    EvidenceError("`backward_compatible` must be a boolean".to_owned())
                })?;
            RollbackBoundary::decide(
                backward_compatible,
                evidence.get("restore_path").and_then(Value::as_str),
            )?;
        }
        Step::Deploy => {
            non_empty(evidence, "digest")?;
            let generation = integer(evidence, "migration_generation")?;
            if generation < 1 {
                return Err(EvidenceError(
                    "`migration_generation` must be the positive max applied migration version \
                     at deploy time"
                        .to_owned(),
                ));
            }
        }
        Step::LiveVerify => {
            // A live check records its observation whether it passed or failed: AS-29 svc-29.3's
            // Given is a release whose live probe fails, and that failure must be recordable.
            let status = integer(evidence, "health_status")?;
            if !(100..=599).contains(&status) {
                return Err(EvidenceError(format!(
                    "`health_status` must be an HTTP status, got {status}"
                )));
            }
            non_empty(evidence, "serving_digest")?;
            // #2310 Design A: the closure re-observes the public digest route recorded here. A
            // live_verify row without a usable check_url can never close, so the step refuses it
            // at record time rather than producing the uncloseable shape the issue measured.
            let check_url = non_empty(evidence, "check_url")?;
            if !(check_url.starts_with("http://") || check_url.starts_with("https://")) {
                return Err(EvidenceError(
                    "`check_url` must be an http(s) URL".to_owned(),
                ));
            }
            non_empty(evidence, "acceptance_command")?;
            integer(evidence, "acceptance_exit")?;
        }
        Step::RollbackExercise => {
            let deployed = non_empty(evidence, "deployed_digest")?;
            let restored = non_empty(evidence, "restored_digest")?;
            if deployed == restored {
                return Err(EvidenceError(
                    "the rollback must restore a different digest than the deployed change it \
                     rolled back from"
                        .to_owned(),
                ));
            }
            let status = integer(evidence, "health_status")?;
            if status != 200 {
                return Err(EvidenceError(format!(
                    "`health_status` must be 200, got {status}"
                )));
            }
            let generation = integer(evidence, "migration_generation")?;
            if generation < 1 {
                return Err(EvidenceError(
                    "`migration_generation` must be the positive max applied migration version \
                     at deploy time"
                        .to_owned(),
                ));
            }
            string_array(evidence, "evidence")?;
        }
    }
    Ok(())
}

/// Whether a recorded live check passed: `/health` answered 200 and the acceptance command
/// exited 0. `false` is a release whose live probe failed (AS-29 svc-29.3's rollback Given).
#[must_use]
pub fn live_check_passed(evidence: &Value) -> bool {
    evidence.get("health_status").and_then(Value::as_i64) == Some(200)
        && evidence.get("acceptance_exit").and_then(Value::as_i64) == Some(0)
}

/// A CI run's verdict. Red is a refusal, never a retry (§9.1 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CiVerdict {
    Green,
    Red,
}

impl CiVerdict {
    /// The stored and wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Green => "green",
            Self::Red => "red",
        }
    }
}

impl fmt::Display for CiVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CiVerdict {
    type Err = EvidenceError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "green" => Ok(Self::Green),
            "red" => Ok(Self::Red),
            other => Err(EvidenceError(format!(
                "`verdict` must be `green` or `red`, got {other:?}"
            ))),
        }
    }
}

/// The typed conditions an auto-merge policy carries (§6.4). Every field is read from the
/// tenant's `approval_policy` row; none of it is a constant in code.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AutoMergeConditions {
    /// The track record: at least this many consecutive green CI runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consecutive_green_runs: Option<u32>,
    /// The revert count: the policy is revoked above this many reverts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_reverts: Option<u32>,
    /// The path scope: every changed path must start with one of these prefixes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub path_scope: Vec<String>,
    /// The independent-reviewer requirement: the review gate must be decided by a principal
    /// other than the implementer.
    #[serde(default)]
    pub independent_reviewer: bool,
}

impl AutoMergeConditions {
    /// Parse and type-check a policy row's `conditions` document.
    pub fn parse(value: &Value) -> Result<Self, EvidenceError> {
        if !value.is_object() {
            return Err(EvidenceError(
                "auto-merge conditions must be a JSON object".to_owned(),
            ));
        }
        let conditions: Self = serde_json::from_value(value.clone()).map_err(|error| {
            EvidenceError(format!("auto-merge conditions are not typed: {error}"))
        })?;
        if let Some(scope) = conditions.path_scope.iter().find(|p| p.trim().is_empty()) {
            return Err(EvidenceError(format!(
                "path_scope contains a blank prefix {scope:?}"
            )));
        }
        if value.as_object().is_some_and(serde_json::Map::is_empty) {
            return Err(EvidenceError(
                "an auto-merge policy must carry at least one condition".to_owned(),
            ));
        }
        Ok(conditions)
    }
}

/// The recorded evidence an auto-merge evaluation reads.
#[derive(Clone, Debug)]
pub struct AutoMergeInputs<'a> {
    /// Consecutive green CI runs on this project.
    pub green_runs: u32,
    /// Reverts attributed to this project.
    pub reverts: u32,
    /// The paths the PR changed, when the PR step recorded them.
    pub changed_paths: Option<&'a [String]>,
    /// Whether the review gate was decided by a principal other than the implementer.
    pub independent_reviewer: bool,
}

/// The outcome of evaluating a policy row against the project's evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutoMergeEvaluation {
    /// Every condition holds.
    pub satisfied: bool,
    /// Why a condition did not hold, in row order.
    pub reasons: Vec<String>,
}

impl AutoMergeConditions {
    /// Evaluate the conditions against the evidence. A condition that cannot be checked (for
    /// example a path scope with no recorded paths) fails closed.
    pub fn evaluate(&self, inputs: &AutoMergeInputs<'_>) -> AutoMergeEvaluation {
        let mut reasons = Vec::new();
        if let Some(required) = self.consecutive_green_runs
            && inputs.green_runs < required
        {
            reasons.push(format!(
                "the project has {} consecutive green CI run(s); the policy requires {required}",
                inputs.green_runs
            ));
        }
        if let Some(max) = self.max_reverts
            && inputs.reverts > max
        {
            reasons.push(format!(
                "the project has {} revert(s); the policy allows at most {max}",
                inputs.reverts
            ));
        }
        if !self.path_scope.is_empty() {
            match inputs.changed_paths {
                Some(paths) if !paths.is_empty() => {
                    if let Some(path) = paths
                        .iter()
                        .find(|path| !self.path_scope.iter().any(|scope| path.starts_with(scope)))
                    {
                        reasons.push(format!(
                            "the change touches {path:?}, which is outside the policy's path scope"
                        ));
                    }
                }
                _ => reasons.push(
                    "the PR records no changed paths, so the policy's path scope cannot be checked"
                        .to_owned(),
                ),
            }
        }
        if self.independent_reviewer && !inputs.independent_reviewer {
            reasons.push(
                "the review gate was not decided by a principal other than the implementer"
                    .to_owned(),
            );
        }
        AutoMergeEvaluation {
            satisfied: reasons.is_empty(),
            reasons,
        }
    }
}

/// Whether an auto-merge policy is still in force at `at`. An expired policy fails closed: the
/// gate falls back to a human.
pub fn auto_merge_in_force(expires_at: Option<Timestamp>, at: Timestamp) -> bool {
    expires_at.is_some_and(|expires_at| expires_at > at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_step_names_its_predecessors_and_closure_needs_the_ordered_set() {
        assert!(Step::Branch.requires().is_empty());
        assert_eq!(Step::PullRequest.requires(), &[Step::Branch]);
        assert_eq!(Step::Ci.requires(), &[Step::PullRequest]);
        assert_eq!(Step::Merge.requires(), &[Step::Ci]);
        assert_eq!(Step::RollbackPlan.requires(), &[Step::Merge]);
        assert_eq!(Step::Deploy.requires(), &[Step::Merge, Step::RollbackPlan]);
        assert_eq!(Step::LiveVerify.requires(), &[Step::Deploy]);
        assert_eq!(Step::RollbackExercise.requires(), &[Step::Deploy]);
        assert_eq!(Step::REQUIRED_FOR_CLOSURE.len(), 7);
        assert!(!Step::REQUIRED_FOR_CLOSURE.contains(&Step::RollbackExercise));
    }

    #[test]
    fn the_step_evidence_shapes_are_typed() {
        assert!(
            validate_evidence(
                Step::Branch,
                &json!({"name": "issue/80-t6", "base": "main"})
            )
            .is_ok()
        );
        assert!(
            validate_evidence(Step::Branch, &json!({"name": "issue/80-t6"})).is_err(),
            "a branch without its base is not evidence"
        );
        assert!(
            validate_evidence(
                Step::Ci,
                &json!({"run_id": "1", "sha": "abcdef1", "verdict": "green"})
            )
            .is_ok()
        );
        assert!(
            validate_evidence(
                Step::Ci,
                &json!({"run_id": "1", "sha": "abcdef1", "verdict": "yellow"})
            )
            .is_err(),
            "a verdict outside green/red is not a CI verdict"
        );
        assert!(
            validate_evidence(
                Step::Merge,
                &json!({"merge_sha": "0123456789abcdef0123456789abcdef01234567"})
            )
            .is_ok()
        );
        assert!(
            validate_evidence(Step::Merge, &json!({"merge_sha": "abc"})).is_err(),
            "a merge SHA is 40 hexadecimal characters"
        );
        assert!(
            validate_evidence(
                Step::LiveVerify,
                &json!({
                    "health_status": 200,
                    "serving_digest": "sha256:abc",
                    "check_url": "https://conveyor.example/health",
                    "acceptance_command": "curl -fsS $BASE/health",
                    "acceptance_exit": 0,
                })
            )
            .is_ok()
        );
        assert!(
            validate_evidence(
                Step::LiveVerify,
                &json!({
                    "health_status": 200,
                    "serving_digest": "sha256:abc",
                    "acceptance_command": "curl -fsS $BASE/health",
                    "acceptance_exit": 0,
                })
            )
            .is_err(),
            "a live check with no check_url cannot be re-observed (#2310 Design A)"
        );
        assert!(
            validate_evidence(
                Step::LiveVerify,
                &json!({
                    "health_status": 503,
                    "serving_digest": "sha256:abc",
                    "check_url": "https://conveyor.example/health",
                    "acceptance_command": "curl -fsS $BASE/health",
                    "acceptance_exit": 0,
                })
            )
            .is_ok(),
            "a failed live probe is recorded evidence (AS-29 svc-29.3)"
        );
        assert!(!live_check_passed(&json!({
            "health_status": 503,
            "serving_digest": "sha256:abc",
            "acceptance_command": "curl -fsS $BASE/health",
            "acceptance_exit": 0,
        })));
        assert!(live_check_passed(&json!({
            "health_status": 200,
            "serving_digest": "sha256:abc",
            "acceptance_command": "curl -fsS $BASE/health",
            "acceptance_exit": 0,
        })));
        assert!(
            validate_evidence(
                Step::RollbackPlan,
                &json!({
                    "prior_digest": "sha256:old",
                    "method": "flux rollback",
                    "tested": true,
                    "backward_compatible": true,
                    "evidence": ["staging rollback 2026-11-24"],
                })
            )
            .is_ok()
        );
        assert!(
            validate_evidence(
                Step::RollbackPlan,
                &json!({
                    "prior_digest": "sha256:old",
                    "method": "flux rollback",
                    "tested": true,
                    "evidence": ["staging rollback 2026-11-24"],
                })
            )
            .is_err(),
            "a rollback plan must declare whether the deploy's migrations are expand/contract"
        );
        assert!(
            validate_evidence(
                Step::RollbackPlan,
                &json!({
                    "prior_digest": "sha256:old",
                    "method": "restore the database",
                    "tested": true,
                    "backward_compatible": false,
                    "evidence": ["staging restore exercised 2026-11-24"],
                })
            )
            .is_err(),
            "a non-additive deploy must name the restore path, not an application rollback"
        );
        assert!(
            validate_evidence(
                Step::RollbackPlan,
                &json!({
                    "prior_digest": "sha256:old",
                    "method": "restore the database",
                    "tested": true,
                    "backward_compatible": false,
                    "restore_path": "ops: restore the nightly dump to generation 69",
                    "evidence": ["staging restore exercised 2026-11-24"],
                })
            )
            .is_ok()
        );
        // The typed decision is the one both the deploy gate and the rollback action read.
        assert_eq!(
            RollbackBoundary::decide(true, None).expect("an additive plan is application-only"),
            RollbackBoundary::Application
        );
        let restore = RollbackBoundary::decide(false, Some("ops: restore the nightly dump"))
            .expect("a non-additive plan names its restore path");
        assert_eq!(
            restore,
            RollbackBoundary::SchemaRestore {
                restore_path: "ops: restore the nightly dump".to_owned()
            }
        );
        assert_eq!(
            restore.restore_path(),
            Some("ops: restore the nightly dump")
        );
        assert_eq!(RollbackBoundary::Application.restore_path(), None);
        assert!(
            RollbackBoundary::decide(false, None).is_err(),
            "a non-additive plan with no restore path has no application-shaped answer"
        );
        assert!(
            applied_version_tolerated(AppliedVersionCase::NewerThanEmbedded),
            "an application-only rollback depends on the prior binary tolerating a newer \
             applied version"
        );
        assert!(
            !applied_version_tolerated(AppliedVersionCase::EmbeddedChecksumChanged),
            "the tolerance must never mask an edited applied migration (VersionMismatch)"
        );
        assert!(
            validate_evidence(
                Step::Deploy,
                &json!({"digest": "sha256:new", "migration_generation": 70})
            )
            .is_ok()
        );
        assert!(
            validate_evidence(Step::Deploy, &json!({"digest": "sha256:new"})).is_err(),
            "a deploy records the max applied migration version (the schema generation)"
        );
        assert!(
            validate_evidence(
                Step::RollbackExercise,
                &json!({
                    "deployed_digest": "sha256:new",
                    "restored_digest": "sha256:new",
                    "migration_generation": 70,
                    "health_status": 200,
                    "evidence": ["health 200"],
                })
            )
            .is_err(),
            "a rollback that restored the same digest did not roll back"
        );
        assert!(
            validate_evidence(
                Step::RollbackExercise,
                &json!({
                    "deployed_digest": "sha256:new",
                    "restored_digest": "sha256:old",
                    "migration_generation": 70,
                    "health_status": 200,
                    "evidence": ["health 200 at the prior digest"],
                })
            )
            .is_ok()
        );
        assert!(
            validate_evidence(
                Step::RollbackExercise,
                &json!({
                    "deployed_digest": "sha256:new",
                    "restored_digest": "sha256:old",
                    "health_status": 200,
                    "evidence": ["health 200 at the prior digest"],
                })
            )
            .is_err(),
            "a rollback names the schema generation it exercised against"
        );
    }

    /// Every declared rule row's `tolerated` column must equal the extracted pure function
    /// (`conveyor_proof_core::tolerated`) that the Lean theorem is stated over. If a row and the
    /// function disagree, one of them is wrong: the table carries the reason, the function is
    /// what the runtime migrator actually reads.
    #[test]
    fn the_rule_table_agrees_with_the_extracted_tolerance_function() {
        for rule in APPLIED_VERSION_RULES {
            assert_eq!(
                conveyor_proof_core::tolerated(rule.case),
                rule.tolerated,
                "rule row {:?} disagrees with the extracted tolerated()",
                rule.case
            );
        }
    }

    #[test]
    fn later_evidence_names_a_new_commit_and_never_follows_the_merge() {
        let (one, two) = ("1".repeat(40), "2".repeat(40));
        let pull = |sha: &str| json!({"number": 1, "url": "https://x/1", "head_sha": sha});
        let ci = |sha: &str, verdict: &str| json!({"run_id": "r", "sha": sha, "verdict": verdict});
        let branch = json!({"name": "wp/a", "base": "project/A"});
        let (pull_one, pull_two, red) = (pull(&one), pull(&two), ci(&one, "red"));
        let first = [
            ("branch", &branch),
            ("pull_request", &pull_one),
            ("ci", &red),
        ];
        assert!(is_later_evidence(Step::PullRequest, &pull_two, &first));
        assert!(!is_later_evidence(Step::PullRequest, &pull_one, &first));
        assert!(!is_later_evidence(
            Step::PullRequest,
            &pull(&one[..8]),
            &first
        ));
        assert!(!is_later_evidence(Step::Ci, &ci(&one, "green"), &first));
        assert!(
            !is_later_evidence(Step::Ci, &ci(&two, "green"), &first),
            "the pull request does not name that commit yet"
        );
        assert!(!is_later_evidence(
            Step::Branch,
            &json!({"name": "wp/b", "base": "project/A"}),
            &first
        ));

        let mut second = first.to_vec();
        second.push(("pull_request", &pull_two));
        assert!(is_later_evidence(Step::Ci, &ci(&two, "green"), &second));
        assert!(!is_later_evidence(Step::PullRequest, &pull_one, &second));

        let merge = json!({"merge_sha": two});
        second.push(("merge", &merge));
        assert!(!is_later_evidence(Step::Ci, &ci(&two, "green"), &second));
        assert!(!is_later_evidence(
            Step::PullRequest,
            &pull(&"3".repeat(40)),
            &second
        ));
    }

    #[test]
    fn auto_merge_conditions_are_typed_and_fail_closed() {
        let conditions = AutoMergeConditions::parse(&json!({
            "consecutive_green_runs": 2,
            "max_reverts": 0,
            "path_scope": ["crates/"],
            "independent_reviewer": true,
        }))
        .expect("typed conditions");

        let satisfied = conditions.evaluate(&AutoMergeInputs {
            green_runs: 2,
            reverts: 0,
            changed_paths: Some(&["crates/actions/src/development.rs".to_owned()]),
            independent_reviewer: true,
        });
        assert!(satisfied.satisfied, "{satisfied:?}");

        let failed = conditions.evaluate(&AutoMergeInputs {
            green_runs: 1,
            reverts: 1,
            changed_paths: Some(&["docs/readme.md".to_owned()]),
            independent_reviewer: false,
        });
        assert!(!failed.satisfied);
        assert_eq!(failed.reasons.len(), 4, "{failed:?}");

        assert!(
            AutoMergeConditions::parse(&json!({})).is_err(),
            "an empty condition set is not an earned policy"
        );
        assert!(
            AutoMergeConditions::parse(&json!({"revert_limit": 1})).is_err(),
            "an unknown key is refused, never ignored"
        );
    }

    #[test]
    fn an_expired_policy_fails_closed() {
        let at = chrono::DateTime::from_timestamp(1_000, 0).expect("instant");
        assert!(auto_merge_in_force(
            Some(chrono::DateTime::from_timestamp(1_001, 0).expect("instant")),
            at
        ));
        assert!(!auto_merge_in_force(None, at));
        assert!(!auto_merge_in_force(
            Some(chrono::DateTime::from_timestamp(999, 0).expect("instant")),
            at
        ));
    }
}
