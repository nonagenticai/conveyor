//! TOOL.2 — the coding and kag-era toolkits publish live with green probes (package B, #2124).
//!
//! The live run is the 2026-11-26 gate: `docs/evidence/t14/live/2026-11-26/01-probe.json` is the
//! deployed build's own `tools.probe` answer for both toolkits, and `14-call-<key>.json` is the
//! one recorded live call. This test refuses the repository when either receipt is missing or
//! stops saying what it measured — the committed receipt is the live proof, exactly as
//! `t14_live_receipts.rs` reads the gate.
//!
//! The kag-era toolkit is `retrieval` (the surviving KAG read path, `strata_rag`;
//! `seed/tool_provenance.json` names the source `strata-retrieval`).
//!
//! @verify=TOOL.2

use std::path::{Path, PathBuf};

use conveyor_actions::toolkits::manifests;

fn live_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/evidence/t14/live")
}

/// Every dated gate run; a run counts only when it carries its probe receipt.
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

#[test]
fn coding_and_kagera_toolkits_publish_with_probes() {
    let embedded = manifests().expect("the embedded toolkit manifests parse");
    for key in ["coding", "retrieval"] {
        let toolkit = embedded
            .iter()
            .find(|toolkit| toolkit.key == key)
            .unwrap_or_else(|| panic!("the {key} toolkit is not embedded"));
        assert_eq!(
            toolkit.status, "published",
            "{key} is not published in the seed"
        );
    }

    let days = dated_dirs();
    assert!(
        !days.is_empty(),
        "no dated live gate run under {}: a probe receipt is required",
        live_dir().display()
    );

    for key in ["coding", "retrieval"] {
        let probed = days.iter().any(|day| {
            read_json(&day.join("01-probe.json"))
                .get("toolkits")
                .and_then(serde_json::Value::as_array)
                .unwrap_or_else(|| panic!("{}/01-probe.json has no toolkits array", day.display()))
                .iter()
                .any(|row| {
                    row.get("key").and_then(serde_json::Value::as_str) == Some(key)
                        && row.get("probe").and_then(serde_json::Value::as_str) == Some("live")
                        && row.get("http_status").and_then(serde_json::Value::as_u64) == Some(200)
                })
        });
        assert!(
            probed,
            "published toolkit {key} has no live 200 probe in any dated gate run under {}",
            live_dir().display()
        );

        let called = days.iter().any(|day| {
            let path = day.join(format!("14-call-{key}.json"));
            path.exists()
                && read_json(&path)
                    .as_object()
                    .is_some_and(|object| !object.is_empty())
        });
        assert!(
            called,
            "published toolkit {key} has no non-empty live-call receipt in any dated gate run"
        );
    }
}
