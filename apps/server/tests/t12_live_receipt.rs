//! The T12 live receipt is the acceptance artefact (conveyor#1471), and this test binds every
//! scenario id to it: the receipt must exist, carry each `@verify` id, and name the live rows the
//! scenarios rest on. A receipt that lost a scenario or a row id fails here before the PR.

use std::fs;
use std::path::PathBuf;

fn receipt() -> String {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/evidence/t12-live-953ee444.md");
    fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "the T12 live receipt {} is unreadable: {error}",
            path.display()
        )
    })
}

#[test]
fn every_scenario_id_names_its_live_row() {
    let text = receipt();
    // @verify=T12.P1.1 — the failed rollout, the incident, the lesson and their row ids.
    for id in ["T12.P1.1", "T12.P2.1", "T12.P3.1", "T12.P3.2"] {
        assert!(text.contains(id), "the receipt lost the scenario {id}");
    }
    for row in [
        "01a24255-5f16-77b0-babe-502652edd438", // the incident card
        "01a24258-585e-7c3b-b932-a191e31117df", // the promoted lesson
        "01a249bd-34a6-7f6f-aaa6-3ea2aab6ec46", // the postmortem asset
        "01a24254-95b3-7965-a84b-7db46e35d455", // B-LOOP
        "01a24266-9cad-7336-ab8f-e3d0cd70febc", // the accountable seat
        "01a249cc-06f0-7cad-902d-d23ace90d522", // the unbudgeted run
    ] {
        assert!(text.contains(row), "the receipt lost the live row {row}");
    }
    for digest in [
        "sha256:953ee444",
        "sha256:39527fcb",
        "sha256:2e576b8a",
        "sha256:42c1ee91",
    ] {
        assert!(
            text.contains(digest),
            "the receipt lost the digest {digest}"
        );
    }
}
