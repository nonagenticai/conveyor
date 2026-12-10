//! The closure campaigns' recorded evidence (#1875, #1876).
//!
//! GEMBA-WALK, PLATFORM and S18 were closed through the live record chain:
//! `projects.close_request` created each closure asset and gate, the designated human approver
//! decided both the closure gate and the destructive close gate, and each close was read back.
//! The transcript is the record of every act and its verified output; `acts.md` carries the
//! campaign table.
//!
//! `@verify=REMAIN-A.1` — GEMBA-WALK closed with a human decision on its closure gate.
//! `@verify=REMAIN-A.2` — PLATFORM closed with a human decision on its closure gate.
//! `@verify=REMAIN-B.1` — S18 closed with a human decision on its closure gate.

use std::path::PathBuf;

use serde_json::Value;

fn evidence(campaign: &str, name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/evidence/record")
        .join(campaign)
        .join(name)
}

fn transcript(campaign: &str) -> Vec<Value> {
    let path = evidence(campaign, "transcript.jsonl");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("a transcript line is JSON"))
        .collect()
}

/// The one successful act line for `key` and `action`.
fn line<'a>(rows: &'a [Value], key: &str, action: &str) -> &'a Value {
    rows.iter()
        .find(|row| {
            row.get("key").and_then(Value::as_str) == Some(key)
                && row.get("action").and_then(Value::as_str) == Some(action)
                && row.get("output").is_some()
        })
        .unwrap_or_else(|| panic!("{key}: no {action} line with an output"))
}

/// Both decides on the key's gates (closure and destructive) are human approvals.
fn human_decisions(rows: &[Value], key: &str) -> usize {
    rows.iter()
        .filter(|row| row.get("key").and_then(Value::as_str) == Some(key))
        .filter(|row| row.get("action").and_then(Value::as_str) == Some("approvals.decide"))
        .filter(|row| {
            row.get("output")
                .and_then(|out| out.get("decided_by_kind"))
                .and_then(Value::as_str)
                == Some("human")
        })
        .count()
}

fn assert_closed(campaign: &str, key: &str, version: i64) {
    let rows = transcript(campaign);
    let close = line(&rows, key, "projects.close");
    assert_eq!(
        close["output"]["status"].as_str(),
        Some("closed"),
        "{key}: the close read-back is not closed"
    );
    assert_eq!(
        close["output"]["version"].as_i64(),
        Some(version),
        "{key}: a different row version was read back"
    );
    assert_eq!(
        human_decisions(&rows, key),
        2,
        "{key}: the closure gate and the destructive close gate each need a human approve"
    );
    let request = line(&rows, key, "projects.close_request");
    let asset = request["output"]["closure_asset_id"]
        .as_str()
        .expect("the closure asset id");
    let gate = request["output"]["approval_id"]
        .as_str()
        .expect("the closure gate id");
    let acts = std::fs::read_to_string(evidence(campaign, "acts.md")).expect("read acts.md");
    assert!(
        acts.contains(asset),
        "{key}: acts.md does not name the closure asset"
    );
    assert!(
        acts.contains(gate),
        "{key}: acts.md does not name the closure gate"
    );
}

/// @verify=REMAIN-A.1
#[test]
fn gemba_walk_closed_with_a_human_closure_decision() {
    assert_closed("closure-1875", "GEMBA-WALK", 10);
}

/// @verify=REMAIN-A.2
#[test]
fn platform_closed_with_a_human_closure_decision() {
    assert_closed("closure-1875", "PLATFORM", 21);
}

/// @verify=REMAIN-B.1
#[test]
fn s18_closed_with_a_human_closure_decision() {
    assert_closed("closure-1876", "S18", 14);
}
