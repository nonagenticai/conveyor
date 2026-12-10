//! T14 — the four estate draft toolkits' disposition (issue #2092 P4.2; TOOL.19).
//!
//! The decision data was prepared by the earlier T14 slice in
//! `docs/evidence/t14/estate-toolkit-drafts.json`. Every draft toolkit must carry exactly one
//! classification — `promoted`, or `draft_by_design` with a stated reason — so none sits
//! unclassified and the 2026-12-15 closure review reads a decision rather than an open item.

use serde_json::Value;

const DRAFTS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/evidence/t14/estate-toolkit-drafts.json"
));

/// @verify=TOOL.19
#[test]
fn the_four_drafts_are_recorded_as_unpublished_by_design() {
    let doc: Value = serde_json::from_str(DRAFTS).expect("the T14 draft decision evidence parses");
    assert_eq!(
        doc["@verify"], "TOOL.19",
        "the evidence names this scenario: {doc}"
    );

    let rows = doc["drafts"].as_array().expect("drafts is an array");
    let mut seen: Vec<&str> = Vec::with_capacity(rows.len());
    for row in rows {
        let toolkit = row["toolkit"]
            .as_str()
            .unwrap_or_else(|| panic!("a draft row names no toolkit: {row}"));
        let decision = row["decision"]
            .as_str()
            .unwrap_or_else(|| panic!("{toolkit} sits unclassified: {row}"));
        match decision {
            "promoted" => assert!(
                row.get("promoted_version").is_some(),
                "{toolkit} is promoted without the version it was promoted to: {row}"
            ),
            "draft_by_design" => {
                let reason = row["reason"].as_str().unwrap_or("");
                assert!(
                    !reason.trim().is_empty(),
                    "{toolkit} is kept a draft without a stated reason: {row}"
                );
            }
            other => panic!("{toolkit} carries an unknown decision {other:?}: {row}"),
        }
        seen.push(toolkit);
    }

    // Exactly the four drafts, each once: the sorted set is the classification's whole subject.
    seen.sort_unstable();
    assert_eq!(
        seen,
        ["artifacts", "billing", "retrieval", "worker_management"],
        "the four T14 draft toolkits, each classified exactly once: {doc}"
    );
}
