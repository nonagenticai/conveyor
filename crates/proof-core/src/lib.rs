#![forbid(unsafe_code)]
//! The dependency-free leaf the Rust→Lean extractor reads (Charon/Aeneas).
//!
//! [`Step::requires`] is the decision function: every step names its predecessors, and closure
//! requires the full ordered set. It is pure and has no dependencies, so the extractor can
//! translate it without pulling in `serde`, `thiserror` or any IO type.

use std::fmt;
use std::str::FromStr;

/// One step of the delivery path, in order (§9.1 3–8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Step {
    /// The lane branch.
    Branch,
    /// The pull request.
    PullRequest,
    /// The CI run's verdict.
    Ci,
    /// The merge commit.
    Merge,
    /// The rollback plan, recorded before the deploy.
    RollbackPlan,
    /// The deployed image digest.
    Deploy,
    /// The live check at the deployed digest.
    LiveVerify,
    /// An exercised rollback: the prior digest serves again.
    RollbackExercise,
}

impl Step {
    /// Every step, in delivery order.
    pub const ALL: [Step; 8] = [
        Step::Branch,
        Step::PullRequest,
        Step::Ci,
        Step::Merge,
        Step::RollbackPlan,
        Step::Deploy,
        Step::LiveVerify,
        Step::RollbackExercise,
    ];

    /// The steps closure requires. An exercised rollback is evidence the closure carries when
    /// it exists; it is not a precondition of an ordinary landing.
    pub const REQUIRED_FOR_CLOSURE: [Step; 7] = [
        Step::Branch,
        Step::PullRequest,
        Step::Ci,
        Step::Merge,
        Step::RollbackPlan,
        Step::Deploy,
        Step::LiveVerify,
    ];

    /// The stored and wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Branch => "branch",
            Self::PullRequest => "pull_request",
            Self::Ci => "ci",
            Self::Merge => "merge",
            Self::RollbackPlan => "rollback_plan",
            Self::Deploy => "deploy",
            Self::LiveVerify => "live_verify",
            Self::RollbackExercise => "rollback_exercise",
        }
    }

    /// The steps that must already be recorded before this one. §9.1's order, with the rollback
    /// plan before the deploy and the live check after it.
    pub fn requires(self) -> &'static [Step] {
        match self {
            Self::Branch => &[],
            Self::PullRequest => &[Self::Branch],
            Self::Ci => &[Self::PullRequest],
            Self::Merge => &[Self::Ci],
            Self::RollbackPlan => &[Self::Merge],
            Self::Deploy => &[Self::Merge, Self::RollbackPlan],
            Self::LiveVerify => &[Self::Deploy],
            Self::RollbackExercise => &[Self::Deploy],
        }
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a string is not a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepError;

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown development step")
    }
}

impl std::error::Error for StepError {}

impl FromStr for Step {
    type Err = StepError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Step::ALL
            .into_iter()
            .find(|step| step.as_str() == raw)
            .ok_or(StepError)
    }
}
