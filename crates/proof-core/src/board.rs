#![forbid(unsafe_code)]
//! The board move decision leaf (conveyor#2665, S1).
//!
//! `decide_move` is the whole legality decision of `cards.move` (AS-10 `svc-10.2`): a stamped
//! card cannot move, the rules must belong to the card's type, the matrix must have a row for
//! the lane being left, and that row must list the destination. Every refusal maps to the one
//! wire refusal `409 card-move-not-allowed`; the caller resolves the matrix and the database is
//! the effect boundary.
//!
//! This crate has no dependencies, so Charon/Aeneas translate the function directly. The
//! runtime `conveyor_domain::board::may_move` calls this function — there is no second copy.

/// One card lane kind. Mirrors `conveyor_domain::board::ListKind` without the serde/error deps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveDecision {
    /// The move is legal and the caller may write the card's new lane and version.
    Allowed,
    /// The card is stamped (archived); restoring it comes first.
    Archived,
    /// The matrix was resolved for a different card type.
    UnknownCardType,
    /// The matrix has no row for the lane being left.
    NoEntry,
    /// The row exists and does not list the destination lane.
    NotAllowed,
}

/// Decide whether a card may move, from the four facts the matrix resolution produced.
///
/// Explicit branches, in the documented order, so the extraction is a finite case split and
/// the order of the refusal reasons is part of the proved semantics.
#[allow(clippy::fn_params_excessive_bools)]
pub fn decide_move(
    archived: bool,
    card_type_matches: bool,
    row_present: bool,
    destination_listed: bool,
) -> MoveDecision {
    if archived {
        return MoveDecision::Archived;
    }
    if !card_type_matches {
        return MoveDecision::UnknownCardType;
    }
    if !row_present {
        return MoveDecision::NoEntry;
    }
    if !destination_listed {
        return MoveDecision::NotAllowed;
    }
    MoveDecision::Allowed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_precedes_the_next_question() {
        assert_eq!(decide_move(true, true, true, true), MoveDecision::Archived);
        assert_eq!(
            decide_move(false, false, true, true),
            MoveDecision::UnknownCardType
        );
        assert_eq!(decide_move(false, true, false, true), MoveDecision::NoEntry);
        assert_eq!(
            decide_move(false, true, true, false),
            MoveDecision::NotAllowed
        );
        assert_eq!(decide_move(false, true, true, true), MoveDecision::Allowed);
    }
}
