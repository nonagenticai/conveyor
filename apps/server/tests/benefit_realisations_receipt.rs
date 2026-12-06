//! The benefit realisations receipt is the acceptance artefact (conveyor#1478), and this test
//! binds every scenario id to it: the receipt must exist, carry each `@verify` id, and name the
//! live rows the scenarios rest on. A receipt that lost a scenario or a row id fails here first.

use std::fs;
use std::path::PathBuf;

fn receipt() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/evidence/benefits/realisations-2026-12-06.md");
    fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "the benefit realisations receipt {} is unreadable: {error}",
            path.display()
        )
    })
}

#[test]
fn every_scenario_id_names_its_live_row() {
    let text = receipt();
    // @verify=BEN.P1.1 — the zero-use toolkits and their justified decision.
    for id in ["BEN.P1.1", "BEN.P2.1", "BEN.P3.1", "BEN.P4.1"] {
        assert!(text.contains(id), "the receipt lost the scenario {id}");
    }
    for row in [
        "01a249cd-0435-7016-ad99-84499813a5f0", // B2's post
        "01a24269-efc6-7a65-b3f4-99f093d53f90", // the B7 sitting
        "01a2426a-dc7c-7ca2-872f-ccf66dd7c86a", // its minutes
        "01a249c4-506f-71ba-bac5-bac6ad64776a", // the dev.* run
        "01a249c6-a1b4-75c2-a5f8-c4aa48904f54", // B3's post
        "01a249c7-404a-7c31-816e-0cb7516f02c1", // B4's interim
    ] {
        assert!(text.contains(row), "the receipt lost the live row {row}");
    }
}
