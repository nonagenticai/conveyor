//! The S18 live receipt is issue #1687's acceptance artefact: one 50-case capability-arm run at a
//! deployed revision carrying #638, compared against baseline `01a23348`, with a decisive
//! keep-or-revert verdict recorded. This test binds `@verify=S18LIVE-P1.1` and
//! `@verify=S18LIVE-P2.1` to the committed receipt, so a receipt that loses its identity, its
//! 50 cases or its decisive verdict fails here first.
//!
//! Field names mirror the real code: `RunView` and `CompareView` in
//! `crates/actions/src/benchmark/mod.rs` (lines 168 and 262) are the shapes of
//! `benchmark_runs.get` and `benchmark_runs.compare`; `verdict.improvement_verdict` is
//! `RunView::improvement_verdict` (`keep | revert | inconclusive`).

use serde_json::Value;

const RECEIPT: &str = include_str!("../../../docs/evidence/s18-live-verified50-2026-12-08.json");

/// The fixed identity of the measured suite — `verified50-v1`.
const SUITE: &str = "01a1d039-0d04-7568-98ab-457e1d84fab0";
/// The committed direct-arm baseline the candidate is compared against.
const BASELINE_RUN_ID: &str = "01a23348-2362-7934-98c8-2f6effe96480";
/// The candidate's predictions label — the capability arm at the tools repair.
const LABEL: &str = "conveyor-verified50-tools-2026-12-08+failing-test";
/// The measured candidate run — the verdict evidence this receipt records.
const RUN_ID: &str = "01a253f0-1212-753b-93f2-4a0f48e6a19f";
/// The deployed revision confirmed live during the run (`CONVEYOR_GIT_SHA` on the serving pod).
const DEPLOYED_SHA: &str = "0e1f1d4c4f4d7020f0a5751dd729c36af34aee95";
/// The suite carries exactly 50 instances.
const N_CASES: i64 = 50;

fn receipt() -> Value {
    serde_json::from_str(RECEIPT)
        .unwrap_or_else(|error| panic!("the S18 live receipt is not valid JSON: {error}"))
}

fn cell<'a>(receipt: &'a Value, pointer: &str) -> &'a Value {
    receipt
        .pointer(pointer)
        .unwrap_or_else(|| panic!("the receipt lost {pointer}"))
}

fn text<'a>(receipt: &'a Value, pointer: &str) -> &'a str {
    let value = cell(receipt, pointer);
    value
        .as_str()
        .unwrap_or_else(|| panic!("{pointer} is not a string: {value}"))
}

fn number(receipt: &Value, pointer: &str) -> f64 {
    let value = cell(receipt, pointer);
    value
        .as_f64()
        .unwrap_or_else(|| panic!("{pointer} is not a number (null = not yet measured): {value}"))
}

/// The candidate run measured the full `verified50-v1` suite at a recorded status, against the
/// named baseline — the fixed identity the issue's P1 rests on.
///
/// @verify=S18LIVE-P1.1
/// @verify=RECEIPT-PIN.1
#[test]
fn the_fifty_case_receipt_is_the_measured_run() {
    let receipt = receipt();

    assert_eq!(
        text(&receipt, "/suite"),
        SUITE,
        "the receipt names the wrong suite"
    );
    assert_eq!(
        text(&receipt, "/baseline_run_id"),
        BASELINE_RUN_ID,
        "the receipt names the wrong baseline run"
    );
    assert_eq!(
        text(&receipt, "/run/label"),
        LABEL,
        "the receipt names the wrong candidate label"
    );

    let n_cases = number(&receipt, "/run/n_cases");
    assert_eq!(
        n_cases, N_CASES as f64,
        "the candidate run does not cover all {N_CASES} instances"
    );

    assert_eq!(
        text(&receipt, "/run/id"),
        RUN_ID,
        "the receipt names the wrong candidate run"
    );
    assert_eq!(
        text(&receipt, "/run/deployed_sha"),
        DEPLOYED_SHA,
        "the receipt names the wrong deployed revision"
    );

    let status = cell(&receipt, "/run/status");
    assert!(
        status.as_str().is_some_and(|status| !status.is_empty()),
        "/run/status is null — the receipt records no terminal run status: {status}"
    );

    let counts = cell(&receipt, "/run/counts");
    let histogram = counts.as_object().unwrap_or_else(|| {
        panic!(
            "/run/counts is null or not an object — the receipt has not been filled in: {counts}"
        )
    });
    let mut total = 0_i64;
    for (verdict, count) in histogram {
        let count = count.as_i64().unwrap_or_else(|| {
            panic!("/run/counts/{verdict} is not an integer (null = not yet measured): {count}")
        });
        total += count;
    }
    assert_eq!(
        total, N_CASES,
        "the run's case counts do not sum to the {N_CASES}-case suite: {histogram:?}"
    );
    // The exact histogram, not just its sum: a 0/0/50 receipt must not pass.
    for (cell_name, expected) in [("resolved", 15_i64), ("unresolved", 1), ("withheld", 34)] {
        assert_eq!(
            histogram.get(cell_name).and_then(|value| value.as_i64()),
            Some(expected),
            "/run/counts/{cell_name} is not the measured {expected}: {histogram:?}"
        );
    }
}

/// The recorded comparison is decisive and its direction agrees with the verdict: a = the
/// candidate run, b = the baseline. `keep` requires the candidate to resolve more cases the
/// baseline missed (`a_only > b_only`); `revert` requires the opposite.
///
/// @verify=S18LIVE-P2.1
#[test]
fn the_recorded_verdict_is_decisive_and_consistent() {
    let receipt = receipt();

    let comparable = cell(&receipt, "/compare/comparable");
    assert_eq!(
        comparable,
        &Value::Bool(true),
        "the comparison is not recorded as comparable: {comparable}"
    );

    let p_value = number(&receipt, "/compare/p_value");
    assert!(
        p_value < 0.05,
        "p_value {p_value} is not below 0.05 — the verdict is not decisive"
    );

    let verdict = text(&receipt, "/verdict/improvement_verdict");
    assert!(
        matches!(verdict, "keep" | "revert"),
        "the improvement verdict is {verdict:?}, not keep or revert"
    );

    let a_only = number(&receipt, "/compare/a_only");
    let b_only = number(&receipt, "/compare/b_only");
    match verdict {
        "keep" => assert!(
            a_only > b_only,
            "keep is claimed but a_only ({a_only}) is not above b_only ({b_only}) \
             (a = candidate, b = baseline)"
        ),
        "revert" => assert!(
            b_only > a_only,
            "revert is claimed but b_only ({b_only}) is not above a_only ({a_only}) \
             (a = candidate, b = baseline)"
        ),
        other => unreachable!("the verdict {other:?} was checked above"),
    }
}

/// The record beside the receipt states the full-pairing sensitivity, so the headline's direction
/// is not hidden: seven baseline-resolved cases are candidate `no_attempt` under CONTRACT §19's
/// both-graded pairing.
///
/// @verify=RECEIPT-PIN.2
#[test]
fn the_record_names_the_full_pairing_sensitivity() {
    const RECORD: &str =
        include_str!("../../../docs/evidence/2026-12-08-s18-verified50-verdict.md");
    assert!(
        RECORD.contains("sensitivity view"),
        "the record carries no sensitivity paragraph"
    );
    assert!(
        RECORD.contains("12 candidate") && RECORD.contains("7 baseline"),
        "the full-pairing counts are not stated"
    );
    assert!(
        RECORD.contains("0.36"),
        "the full-pairing p-value is not stated"
    );
    assert!(
        RECORD.contains("a_only"),
        "the contract's both-graded comparison is not stated beside it"
    );
}
