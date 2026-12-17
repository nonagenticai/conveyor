#![forbid(unsafe_code)]
//! The approval decision-separation leaf (conveyor#2912, P4).
//!
//! `decide_separation` is the separation-of-duties decision of `approvals.decide` (AS-08
//! `svc-08.2`): a development project's implementing principal cannot decide the gate that
//! judges its own work, and the requester cannot decide the gate that judges their own work.
//! Either refusal is waived only for the tenant's sole human holder deciding personally under
//! the stored gate policy (D77, `human_decision && sole_holder_is_approver`). The implementer
//! check comes first, so a decision that is both by the implementer and by the requester is
//! refused as `ImplementerCannotDecide`; the caller maps the refusal onto its typed errors and
//! writes no row.
//!
//! This crate has no dependencies, so Charon/Aeneas translate the function directly. The
//! runtime `conveyor_store::approval::record_decision_tx` calls this function — there is no
//! second copy.

/// How one decision fares under the separation-of-duties rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Separation {
    /// No separation rule refuses this decision; the caller may record it.
    Allowed,
    /// The implementing principal tried to decide the gate that judges its work.
    ImplementerCannotDecide,
    /// The requester tried to decide the gate that judges their own work.
    RequesterCannotDecide,
}

/// Decide whether one approver may decide a gate, from the four facts the store resolved.
///
/// Explicit branches, in the documented order, so the extraction is a finite case split and
/// the order of the refusal reasons is part of the proved semantics. The D77 waiver admits a
/// decision only when the decider is human and is the tenant's sole holder for this gate.
#[allow(clippy::fn_params_excessive_bools)]
pub fn decide_separation(
    implementer_is_approver: bool,
    requester_is_approver: bool,
    human_decision: bool,
    sole_holder_is_approver: bool,
) -> Separation {
    let waiver = human_decision && sole_holder_is_approver;
    if implementer_is_approver && !waiver {
        return Separation::ImplementerCannotDecide;
    }
    if requester_is_approver && !waiver {
        return Separation::RequesterCannotDecide;
    }
    Separation::Allowed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn implementer_refusal_precedes_the_requester_refusal() {
        assert_eq!(
            decide_separation(true, true, false, false),
            Separation::ImplementerCannotDecide
        );
        assert_eq!(
            decide_separation(true, false, false, false),
            Separation::ImplementerCannotDecide
        );
        assert_eq!(
            decide_separation(false, true, false, false),
            Separation::RequesterCannotDecide
        );
        assert_eq!(
            decide_separation(false, false, false, false),
            Separation::Allowed
        );
    }

    #[test]
    fn the_sole_holder_waiver_needs_a_human_decision_by_the_sole_holder() {
        // Both separations are waived only when the decider is human and the sole holder.
        assert_eq!(
            decide_separation(true, true, true, true),
            Separation::Allowed
        );
        assert_eq!(
            decide_separation(true, false, true, true),
            Separation::Allowed
        );
        assert_eq!(
            decide_separation(false, true, true, true),
            Separation::Allowed
        );
        // A machine decision is never waived, even by the sole holder.
        assert_eq!(
            decide_separation(true, true, false, true),
            Separation::ImplementerCannotDecide
        );
        assert_eq!(
            decide_separation(false, true, false, true),
            Separation::RequesterCannotDecide
        );
        // A human who is not the sole holder is not waived.
        assert_eq!(
            decide_separation(true, true, true, false),
            Separation::ImplementerCannotDecide
        );
        assert_eq!(
            decide_separation(false, true, true, false),
            Separation::RequesterCannotDecide
        );
    }
}
