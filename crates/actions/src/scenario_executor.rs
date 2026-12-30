#![forbid(unsafe_code)]
//! The scenario executors: which actions may prove a `@verify` scenario, and how.
//!
//! SPEC_V2 §5.8 says `executed` evidence is produced by a run. A step's declaration is the
//! workflow author's claim; only the executor's own runner attempt, or the result of a test that
//! CI ran on the default branch (conveyor#4596), turns it into `executed`
//! evidence (conveyor#1589, owner 2026-12-06). An agent step that only states that a scenario
//! passed never counts (owner ruling 2026-12-30, conveyor#4591; it replaces the amendment of
//! 2026-12-15, conveyor#2691). This registry is the one place that names the executors whose
//! runner attempts count, so the close gate and every producer cannot disagree.
//!
//! An entry fixes two things: the action a workflow step must have run, and what its step must
//! show. For a runner attempt that is the job kind it must name and the report artefact it must
//! carry. The binding to the card's scenario — the attempt's `params.feature` is this card's
//! selected feature and `params.scenario` is the scenario's own name — is applied by
//! [`crate::control::approvals`] for every runner entry, so a new executor inherits it rather than
//! re-implementing it. A CI record is judged by [`crate::ci_evidence`].
//!
//! A wider list is a decision about what a `@verify` command may be, never a side effect of an
//! action happening to return a job id: several actions do (`publish.status`, `positions.get`)
//! without dispatching anything.

/// What a step of an executor must show before it proves its scenario.
#[derive(Clone, Copy, Debug)]
pub enum Proof {
    /// A runner attempt: the job kind its instruction must name, and the report artefact it must
    /// carry when it succeeded.
    RunnerJob(&'static str, &'static str),
    /// The result of a test CI ran on the default branch, stored as the step's own output
    /// (conveyor#4596).
    CiRecord,
}

/// One action whose step can prove a `@verify` scenario.
pub struct ScenarioExecutor {
    /// The action a workflow step must have run (`run_step.action`).
    pub action: &'static str,
    /// What its step must show.
    pub proof: Proof,
}

/// The registered executors.
///
/// Deliberately explicit, one entry per executor: the browser executor runs the scenario and
/// writes the `report.json` the attempt must carry; the command executor runs the card's scenario
/// as its argv and writes the same report shape (conveyor#1693).
///
/// The nine-gate evaluator (`scripts/ci/nine_gate_evaluator.py`, G3) reads this list from the
/// source: keep each `action` a path to a `pub const NAME: &str` literal.
pub const SCENARIO_EXECUTORS: &[ScenarioExecutor] = &[
    ScenarioExecutor {
        action: crate::media::RUN_GHERKIN,
        proof: Proof::RunnerJob(crate::media::RUN_GHERKIN, crate::media::GHERKIN_REPORT),
    },
    ScenarioExecutor {
        action: crate::verify::VERIFY_COMMAND,
        proof: Proof::RunnerJob(crate::verify::VERIFY_COMMAND, crate::verify::VERIFY_REPORT),
    },
    ScenarioExecutor {
        action: crate::ci_evidence::SCENARIO_ATTESTATION,
        proof: Proof::CiRecord,
    },
];

/// The registered actions as one readable list, for a refusal that says what would count.
pub fn action_names() -> String {
    let names: Vec<&str> = SCENARIO_EXECUTORS
        .iter()
        .map(|executor| executor.action)
        .collect();
    names.join(", ")
}

/// The registration for `action`, or `None` when it is not a scenario executor.
pub fn for_action(action: &str) -> Option<&'static ScenarioExecutor> {
    SCENARIO_EXECUTORS
        .iter()
        .find(|executor| executor.action == action)
}
