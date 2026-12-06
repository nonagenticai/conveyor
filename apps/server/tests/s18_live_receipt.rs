//! The S18 live verdict receipt is the acceptance artefact (conveyor#1687): it must exist, carry
//! each `@verify` id, the two run ids, the deployed revision, the counts and a decisive (keep or
//! revert) verdict. A receipt that lost a field fails here before the PR.

use std::fs;
use std::path::PathBuf;

fn receipt() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/evidence/2026-12-06-s18-verified50-verdict.md");
    fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "the S18 live receipt {} is unreadable: {error}",
            path.display()
        )
    })
}

#[test]
fn every_scenario_id_names_its_live_row() {
    let text = receipt();
    for id in ["S18LIVE-P1.1", "S18LIVE-P2.1"] {
        assert!(text.contains(id), "the receipt lost the scenario {id}");
    }
    for needle in [
        "01a24c72-4c5b-754a-87ba-93a581003b2d", // the candidate run
        "01a23348-2362-7934-98c8-2f6effe96480", // the committed baseline
        "336d20e5",                             // the deployed git revision
        "verified50-v1",                        // the suite
        "n_graded",                             // the counts the verdict rests on
    ] {
        assert!(text.contains(needle), "the receipt lost {needle}");
    }
    // The verdict is decisive: keep or revert, never inconclusive.
    assert!(
        text.contains("verdict: keep") || text.contains("verdict: revert"),
        "the receipt does not record a decisive verdict"
    );
    assert!(
        !text.contains("verdict: inconclusive"),
        "the receipt records an inconclusive verdict"
    );
}
