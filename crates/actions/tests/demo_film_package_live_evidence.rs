//! #3483 (DFFULL-1.1, 1.2, 2.1, 2.2, 2.3, 3.2) — offline assertions over the committed live
//! demo-film package proof bundle
//! (`docs/evidence/demo-film/2026-12-23-package/live-proof.json`).
//!
//! The live run drove the deployed operator path:
//! `/version` + `produce.blueprints` + `procedures.get`/`processes.get` -> `produce.film_storyboard`
//! -> `produce.vo_pack` -> `produce.film_timeline` -> `produce.demo_film` -> `media.verify_recording`
//! -> `decks.render` -> `produce.package`. No live transport is used here; each test reads the
//! committed JSON and fails closed when a field is missing or inconsistent.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;
use uuid::Uuid;

const EVIDENCE: &str = "docs/evidence/demo-film/2026-12-23-package/live-proof.json";
const REQUIRED_ACTIONS: [&str; 13] = [
    "produce.film_storyboard",
    "produce.vo_pack",
    "produce.film_timeline",
    "produce.demo_film",
    "media.verify_recording",
    "decks.render",
    "produce.package",
    "produce.blueprints",
    "procedures.get",
    "processes.get",
    "process_runs.start",
    "documents.create",
    "documents.download",
];
const REQUIRED_PHASES: [(&str, &str); 6] = [
    ("film_storyboard", "produce.film_storyboard"),
    ("vo_pack", "produce.vo_pack"),
    ("film_timeline", "produce.film_timeline"),
    ("demo_film", "produce.demo_film"),
    ("verify_recording", "media.verify_recording"),
    ("package", "produce.package"),
];
const EXPECTED_ZIP_ENTRIES: [&str; 11] = [
    "conveyor/README.md",
    "deck/deck.pdf",
    "environment/environment.md",
    "film/captions.srt",
    "film/demo-film.mp4",
    "film/marks.json",
    "film/storyboard.json",
    "film/timeline.json",
    "film/verification.json",
    "scenes/scenes.md",
    "technical/readiness.md",
];

fn evidence_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(EVIDENCE)
}

fn load() -> Value {
    let path = evidence_path();
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

fn raw(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("docs/evidence/demo-film/2026-12-23-package/raw")
        .join(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

fn is_uuid(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| Uuid::parse_str(text).is_ok())
}

fn is_sha256(value: &Value) -> bool {
    value.as_str().is_some_and(|text| {
        text.len() == 64
            && text
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    })
}

fn step<'a>(doc: &'a Value, name: &str) -> &'a Value {
    &doc["steps"][name]
}

/// @verify=DFFULL-1.1
#[test]
fn deployed_evidence_records_actions_and_blueprint() {
    let doc = load();
    assert_eq!(doc["unit"], "conveyor#3483", "{doc}");
    assert_eq!(doc["verify"], "DFFULL-1", "{doc}");
    assert_eq!(doc["tenant"], "nonagentic", "{doc}");
    assert_eq!(doc["passed"], true, "{doc}");

    let deployed = &doc["deployed"];
    let version = &deployed["version"];
    assert!(
        version["git_sha"]
            .as_str()
            .is_some_and(|sha| sha.len() == 40),
        "deployed git_sha: {version}"
    );
    assert!(
        version["action_count"].as_u64().is_some_and(|n| n > 100),
        "deployed action count: {version}"
    );
    let actions = version["actions"].as_object().expect("deployed action map");
    for name in REQUIRED_ACTIONS {
        let entry = actions
            .get(name)
            .unwrap_or_else(|| panic!("deployed /version is missing {name}: {version}"));
        assert_eq!(entry["name"], name, "{entry}");
        assert!(entry["version"].is_u64(), "{entry}");
        assert!(
            entry["kind"].as_str().is_some_and(|kind| !kind.is_empty()),
            "{entry}"
        );
    }

    let blueprint = &deployed["blueprint"];
    assert_eq!(blueprint["key"], "demo_video", "{blueprint}");
    let phases: BTreeMap<&str, &str> = blueprint["phases"]
        .as_array()
        .expect("blueprint phases")
        .iter()
        .map(|phase| {
            (
                phase["id"].as_str().expect("phase id"),
                phase["action"].as_str().expect("phase action"),
            )
        })
        .collect();
    for (id, action) in REQUIRED_PHASES {
        assert_eq!(phases.get(id).copied(), Some(action), "{blueprint}");
    }

    // The raw /version and blueprint records agree with the evidence summary.
    let version_raw = raw("version.json");
    assert_eq!(
        version_raw["git_sha"], version["git_sha"],
        "raw version git_sha matches evidence"
    );
    assert_eq!(
        version_raw["action_count"], version["action_count"],
        "raw version action count matches evidence"
    );
    assert!(
        version_raw["actions"]
            .as_array()
            .is_some_and(|rows| rows.len() == REQUIRED_ACTIONS.len()),
        "raw version records every required action: {version_raw}"
    );
    let blueprints_raw = raw("produce_blueprints.json");
    let demo_blueprint = blueprints_raw["blueprints"]
        .as_array()
        .expect("raw blueprints")
        .iter()
        .find(|row| row["key"] == "demo_video")
        .expect("demo_video blueprint in raw record");
    assert!(
        demo_blueprint["phases"].as_array().is_some_and(
            |rows| rows.len() == blueprint["phase_count"].as_u64().unwrap_or(0) as usize
        ),
        "raw demo_video phase count matches evidence"
    );
}

/// @verify=DFFULL-1.2
#[test]
fn deployed_evidence_records_published_assembly_procedure() {
    let doc = load();
    let procedure = &doc["deployed"]["procedure"];
    assert_eq!(
        procedure["key"], "merqi.demo_package.assemble",
        "{procedure}"
    );
    assert_eq!(procedure["status"], "published", "{procedure}");
    assert!(is_uuid(&procedure["id"]), "procedure id: {procedure}");

    let process = &doc["deployed"]["process"];
    assert_eq!(
        process["key"], "merqi.demo_package.assemble.process",
        "{process}"
    );
    assert_eq!(process["status"], "published", "{process}");
    assert!(is_uuid(&process["id"]), "process id: {process}");
    assert!(
        process["step_count"]
            .as_u64()
            .is_some_and(|steps| steps >= 1),
        "process steps: {process}"
    );

    let procedure_raw = raw("procedures_get.json");
    assert_eq!(procedure_raw["id"], procedure["id"], "{procedure_raw}");
    assert_eq!(procedure_raw["status"], "published", "{procedure_raw}");
    let process_raw = raw("processes_get.json");
    assert_eq!(process_raw["id"], process["id"], "{process_raw}");
    assert_eq!(process_raw["status"], "published", "{process_raw}");
    assert!(
        process_raw["steps"]
            .as_array()
            .is_some_and(|steps| steps.len() >= 1),
        "{process_raw}"
    );
}

/// @verify=DFFULL-2.1
#[test]
fn live_storyboard_action_document_is_threaded_into_vo_pack_and_timeline() {
    let doc = load();
    let storyboard = &doc["storyboard"];
    assert!(is_uuid(&storyboard["document_id"]), "{storyboard}");
    assert!(is_sha256(&storyboard["content_hash"]), "{storyboard}");
    assert!(
        storyboard["byte_len"]
            .as_u64()
            .is_some_and(|bytes| bytes > 0),
        "{storyboard}"
    );
    assert_eq!(storyboard["schema"], "film.storyboard/1", "{storyboard}");
    assert_eq!(storyboard["scene_count"], 2, "{storyboard}");
    assert_eq!(
        storyboard["scene_ids"],
        serde_json::json!(["S01", "S02"]),
        "{storyboard}"
    );

    assert_eq!(
        step(&doc, "produce_film_storyboard")["output"]["document_id"],
        storyboard["document_id"],
        "the storyboard action stored the evidence storyboard document"
    );
    assert_eq!(
        step(&doc, "produce_vo_pack")["input"]["storyboard"],
        storyboard["document_id"],
        "produce.vo_pack was called with the stored storyboard document"
    );
    assert_eq!(
        step(&doc, "produce_film_timeline")["input"]["storyboard_document"],
        storyboard["document_id"],
        "produce.film_timeline was called with the stored storyboard document"
    );
    assert_eq!(
        doc["fixture"]["storyboard"]["document_id"], storyboard["document_id"],
        "the fixture storyboard is the action-stored document"
    );

    let stored = raw("storyboard_document.json");
    assert_eq!(stored["schema"], "film.storyboard/1", "{stored}");
    let scenes = stored["scenes"]
        .as_array()
        .expect("stored storyboard scenes");
    assert_eq!(scenes.len(), 2, "{stored}");
    assert_eq!(scenes[0]["id"], "S01", "{stored}");
    assert_eq!(scenes[1]["id"], "S02", "{stored}");
}

/// @verify=DFFULL-2.2
#[test]
fn live_package_export_hashes_and_zip_entries_are_recorded() {
    let doc = load();
    let package = &doc["package"];
    for field in [
        "manifest_document_id",
        "index_document_id",
        "zip_document_id",
        "delivery_manifest_document_id",
    ] {
        assert!(is_uuid(&package[field]), "{field}: {package}");
    }
    for field in [
        "manifest_content_hash",
        "index_content_hash",
        "zip_content_hash",
        "delivery_source_hash",
    ] {
        assert!(is_sha256(&package[field]), "{field}: {package}");
    }
    assert_eq!(package["scan_findings"], 0, "{package}");
    assert!(
        package["zip_size_bytes"]
            .as_u64()
            .is_some_and(|size| size > 0),
        "{package}"
    );
    assert_eq!(
        package["manifest_schema"], "conveyor.package/1",
        "{package}"
    );
    assert_eq!(
        package["delivery_schema"], "conveyor.delivery/1",
        "{package}"
    );
    let entries: BTreeSet<&str> = package["zip_entries"]
        .as_array()
        .expect("package zip entries")
        .iter()
        .map(|entry| entry.as_str().expect("zip entry"))
        .collect();
    let expected: BTreeSet<&str> = EXPECTED_ZIP_ENTRIES.into_iter().collect();
    assert_eq!(entries, expected, "{package}");

    let package_raw = raw("produce_package.json");
    let out = &package_raw;
    assert_eq!(out["manifest_document_id"], package["manifest_document_id"]);
    assert_eq!(
        out["manifest_content_hash"],
        package["manifest_content_hash"]
    );
    assert_eq!(out["index_document_id"], package["index_document_id"]);
    assert_eq!(out["index_content_hash"], package["index_content_hash"]);
    assert_eq!(out["zip_document_id"], package["zip_document_id"]);
    assert_eq!(out["zip_content_hash"], package["zip_content_hash"]);
    assert_eq!(
        out["delivery_manifest_document_id"],
        package["delivery_manifest_document_id"]
    );
    assert_eq!(out["delivery_source_hash"], package["delivery_source_hash"]);
    assert_eq!(out["scan_findings"], 0, "{out}");

    let manifest = raw("package_manifest.json");
    assert_eq!(manifest["schema"], "conveyor.package/1", "{manifest}");
    assert_eq!(
        manifest["file_map"]
            .as_array()
            .map(|rows| rows.len())
            .unwrap_or(0),
        11,
        "the manifest records eleven file-map entries (ten files plus the shared file): {manifest}"
    );
    let delivery = raw("package_delivery_manifest.json");
    assert_eq!(delivery["schema"], "conveyor.delivery/1", "{delivery}");
    assert_eq!(delivery["source_hash"], package["delivery_source_hash"]);
    let raw_entries = raw("package_zip_entries.json");
    assert_eq!(
        raw_entries["entries"].as_array().map(|rows| rows
            .iter()
            .filter_map(Value::as_str)
            .collect::<BTreeSet<_>>()),
        Some(expected.clone()),
        "raw ZIP entry list matches the evidence"
    );
}

/// @verify=DFFULL-2.3
#[test]
fn live_film_verification_and_deck_are_recorded_in_the_package_bundle() {
    let doc = load();
    let report = &doc["verification_report"];
    assert!(is_uuid(&report["document_id"]), "{report}");
    assert!(is_sha256(&report["content_hash"]), "{report}");
    assert_eq!(report["verdict"], "pass", "{report}");
    assert_eq!(report["findings"], serde_json::json!([]), "{report}");
    assert_eq!(report["scan_findings"], 0, "{report}");
    assert_eq!(report["probe_source"], "ffprobe", "{report}");
    let shape = &report["shape"];
    assert_eq!(shape["width"], 1920, "{shape}");
    assert_eq!(shape["height"], 1080, "{shape}");
    assert_eq!(shape["aspect"], "16:9", "{shape}");
    assert_eq!(shape["fps"], 30.0, "{shape}");
    assert_eq!(shape["video_codec"], "h264", "{shape}");
    assert_eq!(shape["video_profile"], "High", "{shape}");
    assert_eq!(shape["pix_fmt"], "yuv420p", "{shape}");
    assert_eq!(shape["audio_codec"], "aac", "{shape}");
    assert_eq!(shape["audio_sample_rate"], 48000, "{shape}");
    assert_eq!(shape["audio_channels"], 2, "{shape}");
    assert_eq!(shape["subtitle_codec"], "mov_text", "{shape}");
    let duration = report["duration_seconds"].as_f64().expect("duration");
    let expected = report["expected_duration_seconds"]
        .as_f64()
        .expect("expected duration");
    assert!(
        (duration - expected).abs() <= 1.0 / 30.0 + 1e-6,
        "duration {duration} vs expected {expected}"
    );
    assert_eq!(
        report["checked_documents"]
            .as_array()
            .map(|rows| rows.len()),
        Some(4),
        "{report}"
    );

    let film = &doc["film"];
    assert!(is_uuid(&film["document_id"]), "{film}");
    assert!(is_sha256(&film["content_hash"]), "{film}");
    assert!(
        film["byte_len"].as_u64().is_some_and(|bytes| bytes > 0),
        "{film}"
    );
    assert_eq!(
        step(&doc, "produce_demo_film")["output"]["film_document_id"],
        film["document_id"]
    );
    assert_eq!(
        step(&doc, "media_verify_recording")["output"]["report_document_id"],
        report["document_id"]
    );
    assert_eq!(film["local_ffprobe"]["width"], 1920, "{film}");
    assert_eq!(film["local_ffprobe"]["height"], 1080, "{film}");
    assert_eq!(film["local_ffprobe"]["audio_sample_rate"], 48000, "{film}");

    let deck = &doc["deck"];
    assert!(is_uuid(&deck["document_id"]), "{deck}");
    assert!(is_sha256(&deck["content_hash"]), "{deck}");
    assert_eq!(deck["format"], "pdf", "{deck}");
    assert_eq!(deck["media_type"], "application/pdf", "{deck}");
    assert!(
        deck["pages"].as_u64().is_some_and(|pages| pages >= 1),
        "{deck}"
    );
    assert_eq!(deck["content_hash"], deck["sha256"], "{deck}");
    assert_eq!(
        step(&doc, "decks_render")["output"]["document_id"],
        deck["document_id"]
    );
}

/// @verify=DFFULL-3.2
#[test]
fn committed_package_bundle_is_accepted() {
    let doc = load();
    assert_eq!(doc["passed"], true, "{doc}");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let status = std::fs::read_to_string(root.join("docs/plans/demo-film/STATUS.md"))
        .expect("read docs/plans/demo-film/STATUS.md");
    assert!(
        status.contains("2026-12-23-package"),
        "STATUS.md records the full-chain live proof bundle: {status}"
    );
    assert!(
        status.contains("DFFULL") || status.contains("full-chain"),
        "STATUS.md records the completed package proof: {status}"
    );
    assert!(
        status.contains("U9 Dutch TTS companion"),
        "STATUS.md keeps the separate U9 companion visible: {status}"
    );

    let package = &doc["package"];
    let manifest = raw("package_manifest.json");
    let paths: BTreeSet<&str> = manifest["file_map"]
        .as_array()
        .expect("manifest file_map")
        .iter()
        .map(|entry| entry["path"].as_str().expect("manifest path"))
        .collect();
    for path in EXPECTED_ZIP_ENTRIES {
        assert!(
            paths.contains(path),
            "manifest file_map misses {path}: {manifest}"
        );
    }
    assert_eq!(manifest["schema"], "conveyor.package/1");
    assert_eq!(doc["storyboard"]["schema"], "film.storyboard/1");
    assert_eq!(package["manifest_schema"], "conveyor.package/1");
    assert_eq!(package["delivery_schema"], "conveyor.delivery/1");
    assert_eq!(package["scan_findings"], 0);
}
