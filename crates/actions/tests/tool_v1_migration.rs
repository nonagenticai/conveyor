//! TOOL.5 — a V1 external action migrates onto a toolkit operation and runs live (package B,
//! #2124).
//!
//! `retrieval.query` is the V1 external action: `seed/tool_provenance.json` records the
//! `strata-retrieval` source's `query` operation as ALREADY-PRESENT at `tool:retrieval.query`,
//! and the `retrieval` manifest publishes that exact tool. The live half is the dated
//! `14-call-retrieval.json` receipt: one call through the broker to the deployed service.
//!
//! @verify=TOOL.5

use std::path::{Path, PathBuf};

use conveyor_actions::toolkits::manifests;

const PROVENANCE: &str = include_str!("../../../seed/tool_provenance.json");

fn live_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/evidence/t14/live")
}

fn dated_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(live_dir())
        .unwrap_or_else(|error| panic!("{} is not readable: {error}", live_dir().display()))
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && path.join("01-probe.json").exists())
        .collect();
    dirs.sort();
    dirs
}

fn read_json(path: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{} is not readable: {error}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("{} is not JSON: {error}", path.display()))
}

/// The answer shape `retrieval.query` actually returned, field by field, from the
/// committed 2026-11-26 receipt — not merely "some object is non-empty".
fn answer_shape_matches(receipt: &serde_json::Value) -> bool {
    receipt["providers"].is_object()
        && receipt["timings_by_model"].is_array()
        && receipt["results"]
            .as_array()
            .is_some_and(|results| results.is_empty())
        && receipt["routing"]["mode_used"].as_str() == Some("hybrid")
        && receipt["routing"]["laya_consulted"].as_bool() == Some(false)
        && receipt["routing"]["leaves"]
            .as_array()
            .is_some_and(|leaves| leaves.is_empty())
        && receipt["timings_ms"]["total"].as_u64() == Some(20)
}

#[test]
fn a_v1_external_action_migrates_and_runs_live() {
    let provenance: serde_json::Value =
        serde_json::from_str(PROVENANCE).expect("seed/tool_provenance.json parses");
    let migrated = provenance["rows"]
        .as_array()
        .expect("the provenance seed carries a rows array")
        .iter()
        .any(|row| {
            row["source"].as_str() == Some("strata-retrieval")
                && row["operation"].as_str() == Some("query")
                && row["target"].as_str() == Some("tool:retrieval.query")
                && row["disposition"].as_str() == Some("ALREADY-PRESENT")
        });
    assert!(
        migrated,
        "retrieval.query is not recorded as a V1 action migrated onto the toolkit operation"
    );

    let embedded = manifests().expect("the embedded toolkit manifests parse");
    let retrieval = embedded
        .iter()
        .find(|toolkit| toolkit.key == "retrieval")
        .expect("the retrieval toolkit is embedded");
    assert_eq!(
        retrieval.status, "published",
        "the retrieval toolkit is not published"
    );
    let query = retrieval
        .tools
        .iter()
        .find(|tool| tool.key == "query")
        .expect("the retrieval toolkit publishes its query operation");
    assert_eq!(
        query.action, "retrieval.query",
        "the toolkit operation does not dispatch the migrated action"
    );

    let days = dated_dirs();
    assert!(
        !days.is_empty(),
        "no dated live gate run under {}: a live-call receipt is required",
        live_dir().display()
    );
    let called = days.iter().any(|day| {
        let path = day.join("14-call-retrieval.json");
        path.exists() && answer_shape_matches(&read_json(&path))
    });
    assert!(
        called,
        "the migrated retrieval.query carries no live-call receipt with the returned answer \
         shape (empty results, routing.mode_used=hybrid, timings_ms.total=20)"
    );
}
