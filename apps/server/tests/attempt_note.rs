//! `@verify=ATTNOTE.1` (conveyor#2184): the note written when a case exhausts the producer
//! attempt budget keeps the last attempt's retryable cause, so a withheld case names why its
//! last producer attempt failed instead of only the budget.
//!
//! Measured on run `01a2616f`: 11 of 14 withheld cases carried the fixed sentence while their
//! producer jobs' `last_error` named a 300 s session-ready timeout.

use conveyor_server::benchmark_worker::attempt_cap_note;

/// An exhausted budget with a recorded producer error keeps both the budget statement and the
/// cause; an absent or blank error keeps the base sentence alone (never a dangling
/// `last attempt: `).
///
/// @verify=ATTNOTE.1
#[test]
fn the_attempt_cap_note_keeps_the_last_retryable_cause() {
    let cause = "the case session is not ready: the sandbox did not become ready within 300s";
    let note = attempt_cap_note(Some(cause));
    assert!(note.contains("attempt budget"), "{note}");
    assert!(note.contains(cause), "{note}");

    for absent in [None, Some(""), Some("   \n")] {
        assert_eq!(
            attempt_cap_note(absent),
            "the producer attempt budget is spent",
            "unexpected note for {absent:?}"
        );
    }
}
