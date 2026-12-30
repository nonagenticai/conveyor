#![forbid(unsafe_code)]
//! The scenario executors: which actions may prove a `@verify` scenario, and how.
//!
//! SPEC_V2 §5.8 says `executed` evidence is produced by a run. A step's declaration is the
//! workflow author's claim; only the executor's own runner attempt turns it into `executed`
//! evidence (conveyor#1589, owner 2026-12-06). The owner amendment of 2026-12-15 (conveyor#2691)
//! admits a bound `internal_agent` step's recorded scenario keys in the automatic `card_done`
//! path as `asserted` evidence, never `executed`; this registry remains the one place that names
//! the executors whose runner attempts yield `executed` evidence, so the close gate and every
//! producer cannot disagree about what counts.
//!
//! An entry fixes three things: the action a workflow step must have run, the runner job kind
//! the dispatched attempt must name, and the report artefact a succeeded attempt must carry.
//! The binding to the card's scenario — the attempt's `params.feature` is this card's selected
//! feature and `params.scenario` is the scenario's own name — is applied by
//! [`crate::control::approvals`] for every entry, so a new executor inherits it rather than
//! re-implementing it. A wider list is a decision about what a `@verify` command may be, never
//! a side effect of an action happening to return a job id: several actions do
//! (`publish.status`, `positions.get`) without dispatching anything.

/// One action whose runner attempt can prove a `@verify` scenario.
pub struct ScenarioExecutor {
    /// The action a workflow step must have run (`run_step.action`).
    pub action: &'static str,
    /// The runner job kind the dispatched attempt's instruction must name.
    pub job_kind: &'static str,
    /// The report artefact a succeeded attempt must declare.
    pub report: &'static str,
}

/// The registered executors.
///
/// Deliberately explicit, one entry per executor: the browser executor runs the scenario and
/// writes the `report.json` the attempt must carry; the command executor runs the card's scenario
/// as its argv and writes the same report shape (conveyor#1693).
pub const SCENARIO_EXECUTORS: &[ScenarioExecutor] = &[
    ScenarioExecutor {
        action: crate::media::RUN_GHERKIN,
        job_kind: crate::media::RUN_GHERKIN,
        report: crate::media::GHERKIN_REPORT,
    },
    ScenarioExecutor {
        action: crate::verify::VERIFY_COMMAND,
        job_kind: crate::verify::VERIFY_COMMAND,
        report: crate::verify::VERIFY_REPORT,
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
