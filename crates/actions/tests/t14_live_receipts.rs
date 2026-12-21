//! T14's live-gate receipts (finding `v1-w3c-2`; SPEC_V2 §12 T14).
//!
//! The gate's four clauses are live-estate measurements, not unit tests. What this test can do —
//! and what makes the receipts durable — is refuse the repository when a published toolkit lacks
//! its probe or its one recorded live call, or when the scale, zero-use or outage receipts stop
//! travelling with the code. The evidence is checked in under `docs/evidence/t14/live/`; the
//! 2026-11-26 directory holds this gate run, the 2026-11-25 files beside it hold the scale and
//! outage drill.
//!
//! A later gate run is filed under **its own date** and never rewrites an old directory: a toolkit
//! published after 2026-11-26 (webscraper, #1672) is proved by the run that measured it, while the
//! six toolkits published on 2026-11-26 keep their rows there. The gate is per published toolkit,
//! not per date.
//!
//! A toolkit is "published" exactly as the manifest declares it; a draft toolkit is outside the
//! clause (the gate names published toolkits).

use std::path::{Path, PathBuf};

use conveyor_actions::toolkits::manifests;

fn live_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/evidence/t14/live")
}

/// The 2026-11-26 gate run: the scale, zero-use and outage drills live in and beside it.
fn day_dir() -> PathBuf {
    live_dir().join("2026-11-26")
}

/// Every dated gate run, newest first. A new measurement is filed under its own date; an older
/// directory is never rewritten, so the per-toolkit clause is satisfied by the run that measured
/// that toolkit (webscraper 2026-12-06, the first six 2026-11-26).
///
/// A run is either a catalogue probe (`01-probe.json`) or one toolkit's recorded call
/// (`14-call-<key>.json`): an internal toolkit's serve-route receipt (#2312) is filed under its
/// own date and has no catalogue probe beside it.
fn dated_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(live_dir())
        .unwrap_or_else(|error| panic!("{} is not readable: {error}", live_dir().display()))
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_dir()
                && (path.join("01-probe.json").exists()
                    || std::fs::read_dir(path).is_ok_and(|entries| {
                        entries.filter_map(|entry| entry.ok()).any(|entry| {
                            entry.file_name().to_string_lossy().starts_with("14-call-")
                                && entry
                                    .path()
                                    .extension()
                                    .is_some_and(|extension| extension == "json")
                        })
                    }))
        })
        .collect();
    dirs.sort();
    dirs.reverse();
    dirs
}

/// A receipt older runs legitimately lack. Absent is `None`; a file that is present but unreadable
/// or unparseable still panics — a corrupt receipt must never read as a pass.
fn read_json_if_present(path: &Path) -> Option<serde_json::Value> {
    path.exists().then(|| read_json(path))
}

fn read_json(path: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{} is not readable: {error}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("{} is not JSON: {error}", path.display()))
}

/// Clause (a): for every published toolkit, one live probe and one live-call receipt. The probe
/// is one `tools.probe` run over the catalogue; the call is one file per toolkit so its absence
/// names the toolkit that is unproved.
#[test]
fn every_published_toolkit_carries_a_live_probe_and_one_live_call() {
    let days = dated_dirs();
    assert!(
        !days.is_empty(),
        "no dated gate run under {}: a probe receipt is required",
        live_dir().display()
    );
    let mut published = 0;
    for manifest in manifests().expect("the embedded toolkit manifests parse") {
        if manifest.status != "published" {
            continue;
        }
        // T7 (#958): an internal toolkit has no HTTP destination. Its tools are the engine's own
        // cluster actions, dispatched by the broker; "live" for it is the served action route
        // itself, required by `every_internal_published_toolkit_carries_a_serve_route_receipt`
        // below (#2312) — never skipped by the gate.
        if manifest.destination.as_deref() == Some("internal") {
            continue;
        }
        published += 1;
        let live = days.iter().any(|day| {
            read_json_if_present(&day.join("01-probe.json")).is_some_and(|probe| {
                probe
                    .get("toolkits")
                    .and_then(serde_json::Value::as_array)
                    .unwrap_or_else(|| {
                        panic!(
                            "{}/01-probe.json has no toolkits array: {probe}",
                            day.display()
                        )
                    })
                    .iter()
                    .any(|row| {
                        row.get("key").and_then(serde_json::Value::as_str)
                            == Some(manifest.key.as_str())
                            && row.get("probe").and_then(serde_json::Value::as_str) == Some("live")
                    })
            })
        });
        assert!(
            live,
            "published toolkit {:?} has no live probe in any dated gate run under {}",
            manifest.key,
            live_dir().display()
        );

        let called = days.iter().any(|day| {
            read_json_if_present(&day.join(format!("14-call-{}.json", manifest.key)))
                .is_some_and(|call| call.as_object().is_some_and(|object| !object.is_empty()))
        });
        assert!(
            called,
            "published toolkit {:?} has no non-empty live-call receipt in any dated gate run under {}",
            manifest.key,
            live_dir().display()
        );
    }
    assert!(
        published > 0,
        "the manifests declare no published toolkit; the gate would be vacuous"
    );
}

/// The scale receipts the T14 gate relies on and the direction each proves: a scale-down
/// moves the replicas to zero, a scale-up or restore moves them back above zero.
const SCALE_RECEIPTS: [(&str, &str); 4] = [
    ("23-scale-zero.log", "scale-down"),
    ("24-scale-up.log", "scale-up"),
    ("29-scale-restore.log", "scale-restore"),
    ("34-scale-restore-2.log", "scale-restore"),
];

/// Parse one structured `scientific_processor` scale receipt and validate the fields the T14
/// gate needs: the deployment, the replica count before, the replica count after and the exact
/// command executed. A hollow one-line `deployment.apps/scientific-processor scaled` log is
/// refused and the refusal names the missing replica counts and command.
fn scale_receipt_problems(text: &str, direction: &str) -> Vec<String> {
    let mut fields: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once(':') {
            fields.insert(key.trim().to_ascii_lowercase(), value.trim().to_owned());
        }
    }
    let mut problems = Vec::new();
    let deployment = fields.get("deployment").map(String::as_str).unwrap_or("");
    if deployment.is_empty() {
        problems.push("missing deployment (the deployment name)".to_owned());
    } else if !deployment.contains("scientific-processor") {
        problems.push(format!(
            "deployment {deployment:?} does not name scientific-processor"
        ));
    }
    let before = fields
        .get("replicas_before")
        .and_then(|value| value.parse::<u64>().ok());
    let after = fields
        .get("replicas_after")
        .and_then(|value| value.parse::<u64>().ok());
    if before.is_none() {
        problems.push("missing replicas_before (replica count before)".to_owned());
    }
    if after.is_none() {
        problems.push("missing replicas_after (replica count after)".to_owned());
    }
    let command = fields.get("command").map(String::as_str).unwrap_or("");
    if command.is_empty() {
        problems.push("missing command (the exact command executed)".to_owned());
    } else {
        if !command.contains("scale") || !command.contains("scientific-processor") {
            problems.push(format!(
                "command {command:?} does not name the scientific-processor scale operation"
            ));
        }
        if let Some(after) = after
            && !(command.contains(&format!("--replicas={after}"))
                || command.contains(&format!("--replicas {after}")))
        {
            problems.push(format!(
                "command {command:?} does not carry the recorded replicas_after {after}"
            ));
        }
    }
    if let (Some(before), Some(after)) = (before, after) {
        match direction {
            "scale-down" => {
                if !(before > 0 && after == 0) {
                    problems.push(format!(
                        "scale-down must move replicas to zero (before {before}, after {after})"
                    ));
                }
            }
            "scale-up" | "scale-restore" => {
                if !(before == 0 && after > 0) {
                    problems.push(format!(
                        "{direction} must move replicas back above zero (before {before}, after {after})"
                    ));
                }
            }
            other => problems.push(format!("unknown scale direction {other:?}")),
        }
    }
    problems
}

/// Read one scale receipt and panic naming every problem it carries.
fn assert_scale_receipt(path: &Path, direction: &str) {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("missing receipt {}: {error}", path.display()));
    let problems = scale_receipt_problems(&text, direction);
    assert!(
        problems.is_empty(),
        "scale receipt {} is not valid for {direction}: {}",
        path.display(),
        problems.join("; ")
    );
}

/// Clauses (b), (c) and (d): the scientific scale receipt, the zero-use report, and the outage
/// unbind that refuses a call before any network dispatch.
#[test]
fn the_scale_zero_use_and_outage_receipts_exist() {
    let live = live_dir();
    for (name, direction) in SCALE_RECEIPTS {
        assert_scale_receipt(&live.join(name), direction);
    }
    for name in ["32-probe-outage-2.json", "33-call-outage-2.json"] {
        let path = live.join(name);
        let bytes = std::fs::metadata(&path)
            .unwrap_or_else(|error| panic!("missing receipt {}: {error}", path.display()))
            .len();
        assert!(
            bytes > 0,
            "receipt {} is empty; an absence is not a pass",
            path.display()
        );
    }

    let usage = read_json(&day_dir().join("02b-zero-use-after.json"));
    let rows = usage
        .get("rows")
        .and_then(serde_json::Value::as_array)
        .unwrap_or_else(|| panic!("the zero-use report has no rows: {usage}"));
    assert!(
        !rows.is_empty(),
        "the zero-use report must name every published tool version"
    );
}

/// The lean4 toolkit (#1729): the 2026-12-07 gate run proves the tenant credential answers
/// through the engine and the toolkit declares published.
///
/// The measured cause of the 2026-12-06 refusal (the sealed token had aged past its 60-minute
/// mint; a fresh licences mint answers 200) is recorded on the issue, and these receipts are the
/// same call path after that mint — a committed receipt cannot silently age out the way a live
/// probe can.
///
/// @verify=t14-lean4-entitlement-diagnosed
/// @verify=t14-lean4-live-call
/// @verify=t14-lean4-published
#[test]
fn the_lean4_toolkit_carries_its_2026_12_07_receipts() {
    let dir = live_dir().join("2026-12-07");
    let probe = read_json(&dir.join("01-probe.json"));
    let row = probe
        .get("toolkits")
        .and_then(serde_json::Value::as_array)
        .unwrap_or_else(|| panic!("{} has no toolkits array: {probe}", dir.display()))
        .iter()
        .find(|row| row.get("key").and_then(serde_json::Value::as_str) == Some("lean4"))
        .unwrap_or_else(|| panic!("the 2026-12-07 probe receipt names no lean4 row: {probe}"));
    assert_eq!(
        row.get("probe").and_then(serde_json::Value::as_str),
        Some("live"),
        "the lean4 probe is not live: {row}"
    );
    assert_eq!(
        row.get("http_status").and_then(serde_json::Value::as_u64),
        Some(200),
        "the lean4 probe did not answer 200: {row}"
    );

    let call = read_json(&dir.join("14-call-lean4.json"));
    assert_eq!(
        call.get("valid").and_then(serde_json::Value::as_bool),
        Some(true),
        "the live call did not return the prover's valid document: {call}"
    );
    assert!(
        call.get("stdout")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|text| text.contains("Nat")),
        "the prover's answer does not carry the elaborated type: {call}"
    );
    let envelope = read_json(&dir.join("14-call-lean4-envelope.json"));
    assert!(
        envelope
            .get("request_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the live call carries no engine request id: {envelope}"
    );

    let lean4 = manifests()
        .expect("the embedded toolkit manifests parse")
        .iter()
        .find(|manifest| manifest.key.as_str() == "lean4")
        .expect("the lean4 manifest is embedded");
    assert_eq!(
        lean4.status.as_str(),
        "published",
        "the lean4 manifest is not published"
    );
}

/// #1767: the discovery toolkit is published in the seed, and the 2026-12-07 run
/// proves both halves — the probe answered the destination and one recorded
/// `discovery.search` carried the engine's request id.
///
/// @verify=discovery-toolkit-published
/// @verify=discovery-publish-receipt-read
/// @verify=discovery-publish-receipt-is-raw
#[test]
fn the_discovery_toolkit_is_published_with_its_dated_receipts() {
    let day = live_dir().join("2026-12-07");
    let probe = read_json(&day.join("01-probe.json"));
    let row = probe
        .get("toolkits")
        .and_then(serde_json::Value::as_array)
        .expect("the probe file has a toolkits array")
        .iter()
        .find(|row| row.get("key").and_then(serde_json::Value::as_str) == Some("discovery"))
        .expect("the dated run names the discovery toolkit");
    assert_eq!(
        row.get("probe").and_then(serde_json::Value::as_str),
        Some("live"),
        "the discovery probe is not live: {row}"
    );
    assert_eq!(
        row.get("http_status").and_then(serde_json::Value::as_u64),
        Some(200),
        "the discovery probe did not answer 200: {row}"
    );

    let call = read_json(&day.join("14-call-discovery.json"));
    assert!(
        call.get("request_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the recorded search carries no engine request id: {call}"
    );
    assert!(
        call.get("output")
            .and_then(|output| output.get("results"))
            .and_then(serde_json::Value::as_array)
            .is_some_and(|results| !results.is_empty()),
        "the recorded search returned no works: {call}"
    );

    // The publication is proved by the receipt, not by the seed's own claim: the
    // pre-merge publish recorded `draft`, and the post-merge one (2026-12-07, the
    // deployed image carrying the published seed) records the row as published.
    // The receipt is the engine's own `toolkits.publish` response, unmodified.
    let publish = read_json(&day.join("14-publish-discovery.json"));
    assert!(
        publish
            .get("request_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the publish receipt carries no engine request id: {publish}"
    );
    let row = publish
        .get("output")
        .and_then(|output| output.get("toolkits"))
        .and_then(serde_json::Value::as_array)
        .expect("the publish receipt carries the toolkit rows")
        .iter()
        .find(|row| row.get("key").and_then(serde_json::Value::as_str) == Some("discovery"))
        .expect("the publish receipt names the discovery toolkit");
    assert_eq!(
        row.get("status").and_then(serde_json::Value::as_str),
        Some("published"),
        "the publish receipt does not show the toolkit published: {row}"
    );

    let discovery = manifests()
        .expect("the embedded toolkit manifests parse")
        .iter()
        .find(|manifest| manifest.key.as_str() == "discovery")
        .expect("the discovery manifest is embedded");
    assert_eq!(
        discovery.status.as_str(),
        "published",
        "the discovery manifest is not published"
    );
}

/// #2312 P1.1 — an internal toolkit is proved by the serve route's own answer, never skipped.
///
/// T7 (#958) gave an internal toolkit no HTTP destination: the engine dispatches its tools, so
/// "live" for it is the served action route itself. Its receipt is the `tools.call` response
/// envelope (`request_id`, `duration_ms`, `output`) checked in beside the external toolkits'
/// receipts, with the request that produced it. A published internal toolkit without one fails
/// here — the clause is not vacuous.
///
/// @verify=t14-ops-serve-receipt-required
#[test]
fn every_internal_published_toolkit_carries_a_serve_route_receipt() {
    let days = dated_dirs();
    assert!(
        !days.is_empty(),
        "no dated gate run under {}: a serve-route receipt is required",
        live_dir().display()
    );
    let mut internal = 0;
    for manifest in manifests().expect("the embedded toolkit manifests parse") {
        if manifest.status != "published" {
            continue;
        }
        if manifest.destination.as_deref() != Some("internal") {
            continue;
        }
        internal += 1;
        let proved = days.iter().any(|day| {
            let Some(receipt) =
                read_json_if_present(&day.join(format!("14-call-{}.json", manifest.key)))
            else {
                return false;
            };
            let Some(object) = receipt.as_object() else {
                panic!(
                    "{}/14-call-{}.json is not a JSON object: {receipt}",
                    day.display(),
                    manifest.key
                );
            };
            if object.is_empty() {
                return false;
            }
            let serve_route = receipt.get("route").and_then(serde_json::Value::as_str)
                == Some("serve")
                && receipt.get("action").and_then(serde_json::Value::as_str) == Some("tools.call");
            let envelope = receipt
                .get("request_id")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|id| !id.is_empty())
                && receipt
                    .get("duration_ms")
                    .and_then(serde_json::Value::as_u64)
                    .is_some()
                && receipt
                    .get("output")
                    .and_then(serde_json::Value::as_object)
                    .is_some_and(|output| !output.is_empty());
            let request =
                read_json_if_present(&day.join(format!("14-call-{}-input.json", manifest.key)))
                    .is_some_and(|input| {
                        let tool = input
                            .pointer("/input/tool")
                            .and_then(serde_json::Value::as_str);
                        let run = input
                            .pointer("/input/run_id")
                            .and_then(serde_json::Value::as_str)
                            .is_some_and(|id| !id.is_empty());
                        run && manifest.tools.iter().any(|candidate| {
                            let canonical = format!("{}.{}", manifest.key, candidate.key);
                            tool == Some(canonical.as_str())
                        })
                    });
            serve_route && envelope && request
        });
        assert!(
            proved,
            "published internal toolkit {:?} has no serve-route receipt (14-call-{}.json and \
             -input.json) in any dated gate run under {}",
            manifest.key,
            manifest.key,
            live_dir().display()
        );
    }
    assert!(
        internal > 0,
        "the manifests declare no published internal toolkit; the clause would be vacuous"
    );
}

/// #2312 P1.2 — the recorded `ops` receipt is the serve route's own `ops.pods` tool answer
/// (the broker dispatches it to the `ops.k8s_pods` action).
///
/// The receipt is not a hand-written claim: it carries the engine's `request_id` and
/// `duration_ms`, and its output is the pods answer the served `tools.call` returned for the
/// request checked in beside it.
///
/// @verify=t14-ops-receipt-is-engine-answer
#[test]
fn the_recorded_ops_receipt_is_the_serve_routes_own_answer() {
    let days = dated_dirs();
    let receipt = days
        .iter()
        .find_map(|day| read_json_if_present(&day.join("14-call-ops.json")))
        .expect("the recorded ops serve-route receipt exists");
    assert_eq!(
        receipt.get("route").and_then(serde_json::Value::as_str),
        Some("serve"),
        "the ops receipt is not a serve-route receipt: {receipt}"
    );
    assert_eq!(
        receipt.get("action").and_then(serde_json::Value::as_str),
        Some("tools.call"),
        "the ops receipt was not produced through the broker: {receipt}"
    );
    assert!(
        receipt
            .get("request_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the ops receipt carries no engine request id: {receipt}"
    );
    assert!(
        receipt
            .get("duration_ms")
            .and_then(serde_json::Value::as_u64)
            .is_some(),
        "the ops receipt carries no engine duration: {receipt}"
    );
    assert_eq!(
        receipt
            .pointer("/output/namespace")
            .and_then(serde_json::Value::as_str),
        Some("conveyor"),
        "the ops receipt did not answer the bound namespace: {receipt}"
    );
    assert_eq!(
        receipt
            .pointer("/output/resource")
            .and_then(serde_json::Value::as_str),
        Some("pods"),
        "the ops receipt is not the pods answer: {receipt}"
    );
    assert!(
        receipt
            .pointer("/output/count")
            .and_then(serde_json::Value::as_u64)
            .is_some(),
        "the ops receipt carries no pods count: {receipt}"
    );

    let input = days
        .iter()
        .find_map(|day| read_json_if_present(&day.join("14-call-ops-input.json")))
        .expect("the recorded ops request exists");
    assert_eq!(
        input
            .pointer("/input/tool")
            .and_then(serde_json::Value::as_str),
        Some("ops.pods"),
        "the recorded request did not call the ops.pods tool: {input}"
    );
    assert_eq!(
        input
            .pointer("/input/input/label_selector")
            .and_then(serde_json::Value::as_str),
        Some("app=conveyor"),
        "the recorded request lost its input: {input}"
    );
    assert!(
        input
            .pointer("/input/run_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the recorded request names no run: {input}"
    );
}

/// The `unlimited_svg` toolkit (#1746's follow-on, #2530): the 2026-12-13 run proves the
/// destination answers its health path and one render was made, and the manifest declares
/// published.
///
/// The named probe reads `latest_toolkit` whatever its status, so it was measurable while the row
/// was still draft; the render went through the deployed action route because the admin CLI
/// refuses external actions. Both receipts are the engine's own output. The post-merge
/// `toolkits.publish` + probe is the row's proof, exactly as for webscraper on 2026-12-06.
///
/// @verify=svg-toolkit-published
/// @verify=svg-toolkit-probe-live
/// @verify=svg-live-call
#[test]
fn the_unlimited_svg_toolkit_carries_its_2026_12_13_receipts() {
    let dir = live_dir().join("2026-12-13");
    let probe = read_json(&dir.join("01-probe.json"));
    let row = probe
        .get("toolkits")
        .and_then(serde_json::Value::as_array)
        .unwrap_or_else(|| panic!("{} has no toolkits array: {probe}", dir.display()))
        .iter()
        .find(|row| row.get("key").and_then(serde_json::Value::as_str) == Some("unlimited_svg"))
        .unwrap_or_else(|| panic!("the 2026-12-13 probe names no unlimited_svg row: {probe}"));
    assert_eq!(
        row.get("probe").and_then(serde_json::Value::as_str),
        Some("live"),
        "the unlimited_svg probe is not live: {row}"
    );
    assert_eq!(
        row.get("http_status").and_then(serde_json::Value::as_u64),
        Some(200),
        "the unlimited_svg probe did not answer 200: {row}"
    );

    let call = read_json(&dir.join("14-call-unlimited_svg.json"));
    assert!(
        call.get("svg")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|svg| svg.starts_with("<svg")),
        "the recorded render is not an SVG document: {call}"
    );
    assert!(
        call.get("bytes")
            .and_then(serde_json::Value::as_u64)
            .is_some_and(|bytes| bytes > 0),
        "the recorded render carries no byte count: {call}"
    );
    assert!(
        call.get("seconds")
            .and_then(serde_json::Value::as_f64)
            .is_some_and(|seconds| seconds > 0.0),
        "the recorded render carries no host duration: {call}"
    );
    assert_eq!(
        call.pointer("/document/content_type")
            .and_then(serde_json::Value::as_str),
        Some("image/svg+xml"),
        "the stored document is not an SVG: {call}"
    );

    let envelope = read_json(&dir.join("14-call-unlimited_svg-envelope.json"));
    assert!(
        envelope
            .get("request_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the live call carries no engine request id: {envelope}"
    );
    assert!(
        envelope
            .get("duration_ms")
            .and_then(serde_json::Value::as_u64)
            .is_some(),
        "the live call carries no engine duration: {envelope}"
    );

    let input = read_json(&dir.join("14-call-unlimited_svg-input.json"));
    assert!(
        input
            .pointer("/input/document")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|document| !document.is_empty()),
        "the recorded request names no source document: {input}"
    );

    let manifest = manifests()
        .expect("the embedded toolkit manifests parse")
        .iter()
        .find(|manifest| manifest.key.as_str() == "unlimited_svg")
        .expect("the unlimited_svg manifest is embedded");
    assert_eq!(
        manifest.status.as_str(),
        "published",
        "the unlimited_svg manifest is not published"
    );
    assert!(
        manifest
            .tools
            .iter()
            .any(|tool| tool.key == "generate" && tool.action == "media.generate_svg"),
        "the published toolkit no longer binds generate to media.generate_svg: {manifest:?}"
    );
}

/// #3136 OPSP1.2 — the T14 receipt check refuses a hollow scale receipt and names the missing
/// replica counts and command; a structured receipt with the fields passes.
///
/// @verify=OPSP1.2
#[test]
fn the_scale_receipt_checker_refuses_a_hollow_one_line_receipt() {
    let hollow = "deployment.apps/scientific-processor scaled\n";
    let problems = scale_receipt_problems(hollow, "scale-down");
    let joined = problems.join("; ");
    assert!(
        joined.contains("missing replicas_before")
            && joined.contains("missing replicas_after")
            && joined.contains("missing command"),
        "the refusal names the missing replica counts and command: {joined}"
    );
    assert!(
        scale_receipt_problems("", "scale-down")
            .join("; ")
            .contains("missing replicas_before"),
        "an empty receipt is refused"
    );

    let good = "deployment: deployment.apps/scientific-processor\n\
namespace: scientific-processor\n\
replicas_before: 1\n\
replicas_after: 0\n\
command: kubectl -n scientific-processor scale deployment/scientific-processor --replicas=0\n";
    assert_eq!(
        scale_receipt_problems(good, "scale-down"),
        Vec::<String>::new(),
        "a structured scale-down receipt passes"
    );
    assert!(
        !scale_receipt_problems(good, "scale-up").is_empty(),
        "a scale-down receipt is refused as a scale-up"
    );
    let restore = "deployment: deployment.apps/scientific-processor\n\
replicas_before: 0\n\
replicas_after: 1\n\
command: kubectl -n scientific-processor scale deployment/scientific-processor --replicas=1\n";
    assert_eq!(
        scale_receipt_problems(restore, "scale-restore"),
        Vec::<String>::new(),
        "a structured restore receipt passes"
    );
}

/// conveyor#3178 — the `github` toolkit is published with its 2026-12-21 dated receipts: the
/// named probe answered live at HTTP 200 (toolkit v1) and one live `github.issues_get` read
/// returned issue 3178 through the deployed action route; the coding toolkit's probe also
/// answered live at v8.
///
/// @verify=t14-github-toolkit-published
#[test]
fn the_github_toolkit_is_published_with_its_2026_12_21_receipts() {
    let dir = live_dir().join("2026-12-21");
    let probe = read_json(&dir.join("01-probe.json"));
    let row = probe
        .get("toolkits")
        .and_then(serde_json::Value::as_array)
        .unwrap_or_else(|| panic!("{} has no toolkits array: {probe}", dir.display()))
        .iter()
        .find(|row| row.get("key").and_then(serde_json::Value::as_str) == Some("github"))
        .unwrap_or_else(|| panic!("the 2026-12-21 probe names no github row: {probe}"));
    assert_eq!(
        row.get("probe").and_then(serde_json::Value::as_str),
        Some("live"),
        "the github probe is not live: {row}"
    );
    assert_eq!(
        row.get("http_status").and_then(serde_json::Value::as_u64),
        Some(200),
        "the github probe did not answer 200: {row}"
    );
    assert_eq!(
        row.get("toolkit_version")
            .and_then(serde_json::Value::as_u64),
        Some(1),
        "the github probe did not name the pinned version: {row}"
    );
    assert_eq!(
        row.get("service").and_then(serde_json::Value::as_str),
        Some("coding"),
        "the github toolkit dispatches to the coding gateway: {row}"
    );

    let coding_probe = read_json(&dir.join("02-probe-coding.json"));
    let coding_row = coding_probe
        .get("toolkits")
        .and_then(serde_json::Value::as_array)
        .unwrap_or_else(|| panic!("{} has no toolkits array: {coding_probe}", dir.display()))
        .iter()
        .find(|row| row.get("key").and_then(serde_json::Value::as_str) == Some("coding"))
        .unwrap_or_else(|| {
            panic!("the 2026-12-21 coding probe names no coding row: {coding_probe}")
        });
    assert_eq!(
        coding_row.get("probe").and_then(serde_json::Value::as_str),
        Some("live"),
        "the coding probe is not live: {coding_row}"
    );
    assert_eq!(
        coding_row
            .get("http_status")
            .and_then(serde_json::Value::as_u64),
        Some(200),
        "the coding probe did not answer 200: {coding_row}"
    );

    let call = read_json(&dir.join("14-call-github.json"));
    assert_eq!(
        call.pointer("/output/number")
            .and_then(serde_json::Value::as_u64),
        Some(3178),
        "the live call did not return issue 3178: {call}"
    );
    assert!(
        call.pointer("/output/title")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|title| title.contains("GitHub gateway")),
        "the live call returned the wrong issue: {call}"
    );
    assert_eq!(
        call.pointer("/output/state")
            .and_then(serde_json::Value::as_str),
        Some("open"),
        "the live read did not return the open issue: {call}"
    );
    assert!(
        call.get("duration_ms")
            .and_then(serde_json::Value::as_u64)
            .is_some(),
        "the live call carries no engine duration: {call}"
    );

    let input = read_json(&dir.join("14-call-github-input.json"));
    assert_eq!(
        input
            .pointer("/input/op")
            .and_then(serde_json::Value::as_str),
        Some("issues_get"),
        "the recorded request is not a least-privilege read: {input}"
    );
    assert_eq!(
        input
            .pointer("/input/repo")
            .and_then(serde_json::Value::as_str),
        Some("nonagenticai/conveyor"),
        "the recorded request names the registered repository: {input}"
    );
    assert_eq!(
        input
            .pointer("/input/issue_number")
            .and_then(serde_json::Value::as_u64),
        Some(3178),
        "the recorded request lost its issue number: {input}"
    );

    let envelope = read_json(&dir.join("14-call-github-envelope.json"));
    assert!(
        envelope
            .get("request_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the live call carries no engine request id: {envelope}"
    );

    let manifest = manifests()
        .expect("the embedded toolkit manifests parse")
        .iter()
        .find(|manifest| manifest.key.as_str() == "github")
        .expect("the github manifest is embedded");
    assert_eq!(
        manifest.status.as_str(),
        "published",
        "the github manifest is not published"
    );
    assert!(
        manifest
            .tools
            .iter()
            .any(|tool| tool.key == "issues_get" && tool.action == "github.issues_get"),
        "the published toolkit no longer binds issues_get to github.issues_get: {manifest:?}"
    );
}
