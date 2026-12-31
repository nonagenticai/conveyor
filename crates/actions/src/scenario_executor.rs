#![forbid(unsafe_code)]
//! The scenario executors: which actions may prove a `@verify` scenario, and how.
//!
//! SPEC_V2 §5.8 says `executed` evidence is produced by a run. A step's declaration is the
//! workflow author's claim; only the executor's own runner attempt, or the result of a test that
//! CI ran on the default branch (conveyor#4596), turns it into `executed`
//! evidence (conveyor#1589, owner 2026-12-06). The owner amendment of 2026-12-15 (conveyor#2691)
//! admits a bound `internal_agent` step's recorded scenario keys in the automatic `card_done`
//! path as `asserted` evidence, never `executed`; this registry remains the one place that names
//! the executors whose steps yield `executed` evidence, so the close gate and every producer
//! cannot disagree about what counts.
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

/// The registration for `action`, or `None` when it is not a scenario executor.
pub fn for_action(action: &str) -> Option<&'static ScenarioExecutor> {
    SCENARIO_EXECUTORS
        .iter()
        .find(|executor| executor.action == action)
}
