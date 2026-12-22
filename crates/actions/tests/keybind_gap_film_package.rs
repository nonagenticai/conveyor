//! Dedicated gap-unit tests for closed issue #2741 (conveyor#3413): the demo-film package
//! manifest, artifact verification and export.
//!
//! Issue #2741 was superseded by #2748 (`produce.package`) and #2935 P4
//! (`media.verify_recording`); its `produce.film_package*` actions do not exist at HEAD. These
//! new tests (in a new file — no legacy tags were added to the existing successor tests in
//! `produce_package.rs` or `verify_recording.rs`) exercise the current successor contracts:
//!
//! - PKG-1.1: `conveyor_produce::package::Manifest` carries each film's scenes, the file
//!   references and totals (`produce.package` manifest assembly).
//! - PKG-1.2: `conveyor_produce::scene_plan` refuses duplicate scene ids and a scene total that
//!   disagrees with the film's duration, naming the film/scene, and generates no document
//!   (`produce.scene_plan`, the current scene-list validation contract).
//! - PKG-1.3: `produce.package` refuses an unknown or inactive file-map document by its file label.
//! - PKG-2.1/2.2/2.3: `conveyor_produce::verify_recording::verify` passes a complete film
//!   artifact set, reports a missing mark/screenshot and a wrong video fps by name, and reports
//!   a secret-like string and a malformed JSON document (`media.verify_recording`).
//! - PKG-3.1: `conveyor_produce::deliver` builds the `conveyor.delivery/1` manifest naming every
//!   package document with its hash.
//! - PKG-3.2: `produce.package` refuses a package whose scan finds failures (naming both
//!   findings) and stores no delivery manifest.
//!
// @verify=PKG-1.1
// @verify=PKG-1.2
// @verify=PKG-1.3
// @verify=PKG-2.1
// @verify=PKG-2.2
// @verify=PKG-2.3
// @verify=PKG-3.1
// @verify=PKG-3.2

use crate::support;

use std::collections::BTreeMap;

use base64::Engine as _;
use conveyor_produce::{deliver, package, scene_plan, verify_recording};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const DEPLOYED_SHA: &str = "0123456789abcdef0123456789abcdef01234567";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn first_error(body: &Value) -> &Value {
    body["errors"]
        .as_array()
        .and_then(|rows| rows.first())
        .unwrap_or_else(|| panic!("no field error in {body}"))
}

fn encode_base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

async fn upload_document(
    running: &support::Running,
    title: &str,
    content_type: &str,
    bytes: &[u8],
) -> String {
    let (status, body) = running
        .invoke(
            "documents.create",
            TOKEN,
            json!({
                "title": title,
                "content_type": content_type,
                "content_base64": encode_base64(bytes),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.create {title}: {body}");
    output(&body)["id"]
        .as_str()
        .unwrap_or_else(|| panic!("document id in {body}"))
        .to_owned()
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
    corpus_doc: String,
    env_doc: String,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        conveyor_store::seed::catalogue(&pg.owner)
            .await
            .expect("the catalogue seed");
        let running = support::Running::start(&pg).await;
        let corpus = serde_json::to_vec(&json!({
            "selectors": [{"id": "SEL-1", "status": "proven"}]
        }))
        .expect("selector corpus JSON");
        let corpus_doc =
            upload_document(&running, "Selector corpus", "application/json", &corpus).await;
        let env_doc = upload_document(
            &running,
            "Demo environment",
            "text/markdown",
            b"# Environment\n\nPublic demo URL https://demo.example.com/watch\n",
        )
        .await;
        Fixture {
            pg,
            seeded,
            running,
            corpus_doc,
            env_doc,
        }
    }

    fn package_input(&self) -> Value {
        json!({
            "name": "demo-package",
            "version": "1.0.0",
            "date": "2026-12-15",
            "target_duration_seconds": 60,
            "live_url": "https://demo.example.com/watch",
            "deployed_sha": DEPLOYED_SHA,
            "selector_totals": {"total": 1, "proven": 1, "pending": 0},
            "selector_corpus_document": self.corpus_doc,
            "films": [{
                "key": "ops",
                "persona": "Operations lead",
                "role": "operator",
                "title": "Operations walkthrough",
                "duration_seconds": 60,
                "scenes": [
                    {"id": "ops-1", "title": "Sign in", "status": "proven", "duration_seconds": 60}
                ]
            }],
            "file_map": [
                {"path": "environment/environment.md", "document_id": self.env_doc}
            ],
            "shared_files": [],
            "gaps": [],
            "owner_actions": [],
            "consumer_order": ["environment/environment.md"],
            "readiness": {
                "status": "ready",
                "reasons": ["all selectors proven"],
                "deployed_sha": DEPLOYED_SHA
            },
            "e2e": {
                "status": "passed",
                "checks": ["login flow recorded"],
                "notes": "Demo identities only"
            },
            "next_version": {
                "title": "Next version",
                "items": []
            }
        })
    }

    async fn invoke_package(&self, input: Value) -> (u16, Value) {
        self.running
            .invoke("produce.package", TOKEN, input, None, None, None)
            .await
    }

    async fn document_count(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1")
            .bind(self.seeded.tenant_id)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("count documents")
    }

    async fn package_document_count(&self) -> i64 {
        sqlx::query_scalar(
            "SELECT count(*) FROM document
              WHERE tenant_id = $1
                AND category IN ('package-manifest', 'package-index', 'package-archive', 'delivery-manifest')",
        )
        .bind(self.seeded.tenant_id)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("count package documents")
    }
}

fn package_scene(id: &str, status: &str, seconds: u32) -> package::Scene {
    package::Scene {
        id: id.to_owned(),
        title: Some(format!("Scene {id}")),
        status: status.to_owned(),
        duration_seconds: Some(seconds),
    }
}

fn package_film(
    key: &str,
    persona: &str,
    role: &str,
    title: &str,
    scenes_seconds: &[u32],
) -> package::Film {
    let scenes: Vec<package::Scene> = scenes_seconds
        .iter()
        .enumerate()
        .map(|(index, seconds)| {
            let status = if index % 2 == 0 { "proven" } else { "pending" };
            package_scene(&format!("{key}-{}", index + 1), status, *seconds)
        })
        .collect();
    let duration_seconds = scenes_seconds.iter().sum();
    let statuses: Vec<&str> = scenes.iter().map(|scene| scene.status.as_str()).collect();
    let status_summary = package::derive_status_summary(statuses);
    package::Film {
        key: key.to_owned(),
        persona: persona.to_owned(),
        role: role.to_owned(),
        title: title.to_owned(),
        duration_seconds,
        scenes,
        status_summary,
    }
}

/// @verify=PKG-1.1 — the successor package manifest lists each film's scenes, file references
/// and totals.
#[test]
fn manifest_lists_films_scenes_and_file_references() {
    let films = vec![
        package_film(
            "ops",
            "Operations lead",
            "operator",
            "Operations walkthrough",
            &[4, 4, 4, 4, 4, 4, 3, 3],
        ),
        package_film(
            "finance",
            "Finance lead",
            "reviewer",
            "Finance review",
            &[5, 4, 4, 4, 4, 4],
        ),
        package_film(
            "audit",
            "Audit lead",
            "auditor",
            "Audit walkthrough",
            &[4, 4, 4, 4, 4],
        ),
    ];
    let file_map = vec![
        package::FileEntry {
            path: "storyboard.json".to_owned(),
            document_id: Some("doc-storyboard".to_owned()),
            content_type: "application/json".to_owned(),
            size_bytes: 120,
            content_hash: "a".repeat(64),
            shared: false,
        },
        package::FileEntry {
            path: "speech.wav".to_owned(),
            document_id: Some("doc-speech".to_owned()),
            content_type: "audio/wav".to_owned(),
            size_bytes: 2400,
            content_hash: "b".repeat(64),
            shared: false,
        },
        package::FileEntry {
            path: "shots.md".to_owned(),
            document_id: Some("doc-shots".to_owned()),
            content_type: "text/markdown".to_owned(),
            size_bytes: 340,
            content_hash: "c".repeat(64),
            shared: false,
        },
        package::FileEntry {
            path: "video.mp4".to_owned(),
            document_id: Some("doc-video".to_owned()),
            content_type: "video/mp4".to_owned(),
            size_bytes: 5000,
            content_hash: "d".repeat(64),
            shared: false,
        },
    ];
    let manifest = package::Manifest::new(
        "demo-film".to_owned(),
        "1.0.0".to_owned(),
        "2026-12-15".to_owned(),
        75,
        "https://demo.example.com/watch".to_owned(),
        DEPLOYED_SHA.to_owned(),
        "doc-corpus".to_owned(),
        package::SelectorTotals {
            total: 4,
            proven: 3,
            pending: 1,
        },
        films,
        file_map,
        vec!["conveyor/README.md".to_owned()],
        vec![package::Gap {
            key: "G-1".to_owned(),
            summary: "One caption pending".to_owned(),
            severity: Some("medium".to_owned()),
            owner: Some("content".to_owned()),
            status: Some("open".to_owned()),
        }],
        vec![package::OwnerAction {
            key: "OA-1".to_owned(),
            action: "Approve the readiness narrative".to_owned(),
            owner: Some("owner".to_owned()),
            due: Some("2026-12-20".to_owned()),
            status: Some("open".to_owned()),
        }],
        vec!["storyboard.json".to_owned(), "shots.md".to_owned()],
        package::Readiness {
            status: "ready".to_owned(),
            reasons: vec!["all selectors proven".to_owned()],
            deployed_sha: Some(DEPLOYED_SHA.to_owned()),
        },
        package::E2e {
            status: "passed".to_owned(),
            checks: vec!["film rendered".to_owned()],
            notes: Some("Demo identities only".to_owned()),
        },
        package::NextVersion {
            title: Some("Next version".to_owned()),
            items: vec!["Dutch narration".to_owned()],
        },
        package::ScanReport {
            findings: vec![],
            scanned_entries: 9,
        },
    );
    let body = package::body_json(&manifest);
    let parsed: Value = serde_json::from_str(&body).expect("the manifest body is JSON");

    assert_eq!(parsed["schema"], json!("conveyor.package/1"));
    assert_eq!(parsed["name"], json!("demo-film"));
    assert_eq!(parsed["version"], json!("1.0.0"));
    assert_eq!(parsed["date"], json!("2026-12-15"));
    assert_eq!(parsed["target_duration_seconds"], json!(75));
    assert_eq!(parsed["selector_totals"]["total"], json!(4));
    assert_eq!(parsed["deployed_sha"], json!(DEPLOYED_SHA));

    let parsed_films = parsed["films"].as_array().expect("films");
    assert_eq!(parsed_films.len(), 3);
    let scene_counts: Vec<usize> = parsed_films
        .iter()
        .map(|film| film["scenes"].as_array().expect("scenes").len())
        .collect();
    assert_eq!(scene_counts, vec![8, 6, 5]);
    let total_seconds: u64 = parsed_films
        .iter()
        .flat_map(|film| film["scenes"].as_array().expect("scenes").iter())
        .map(|scene| scene["duration_seconds"].as_u64().expect("scene seconds"))
        .sum();
    assert_eq!(
        total_seconds, 75,
        "the three films' scenes sum to 75 seconds"
    );
    assert_eq!(parsed_films[0]["persona"], json!("Operations lead"));
    assert_eq!(parsed_films[0]["role"], json!("operator"));

    let parsed_files = parsed["file_map"].as_array().expect("file_map");
    for (path, document_id) in [
        ("storyboard.json", "doc-storyboard"),
        ("speech.wav", "doc-speech"),
        ("shots.md", "doc-shots"),
        ("video.mp4", "doc-video"),
    ] {
        let entry = parsed_files
            .iter()
            .find(|entry| entry["path"] == json!(path))
            .unwrap_or_else(|| panic!("file_map lacks {path}"));
        assert_eq!(entry["document_id"], json!(document_id), "{entry}");
        assert_eq!(entry["content_hash"].as_str().expect("hash").len(), 64);
    }
    assert_eq!(parsed["shared_files"], json!(["conveyor/README.md"]));

    let index = package::index_markdown(&manifest);
    assert!(index.contains("demo-film 1.0.0"), "{index}");
    assert!(index.contains("Operations walkthrough"), "{index}");
    assert!(index.contains("storyboard.json"), "{index}");
}

fn scene_plan_scene(id: &str, seconds: u32) -> scene_plan::Scene {
    scene_plan::Scene {
        id: id.to_owned(),
        target_seconds: seconds,
        url: "https://app.example/demo".to_owned(),
        capability: "demo.system".to_owned(),
        actions: vec![],
        selectors: vec![],
        expected_state: "Page rendered".to_owned(),
        status: "system".to_owned(),
        session: None,
        depends_on: None,
        blocking_gap: Some("GAP-1".to_owned()),
    }
}

fn scene_plan_with(scenes: Vec<scene_plan::Scene>) -> scene_plan::Plan {
    scene_plan::Plan {
        films: vec![scene_plan::Film {
            persona: "planner".to_owned(),
            role: "Planner".to_owned(),
            title: "Planner demo".to_owned(),
            target_seconds: 90,
            scenes,
        }],
        selectors: vec![],
        gaps: vec![scene_plan::Gap {
            id: "GAP-1".to_owned(),
            description: "blocked until the system is ready".to_owned(),
        }],
        variables: BTreeMap::new(),
        summary: None,
    }
}

/// @verify=PKG-1.2 — a film whose scenes do not sum to its duration or with duplicate scene ids
/// is refused with a field-scoped code naming the film and scene, and generates no document.
#[test]
fn scene_total_and_duplicate_ids_are_refused() {
    let mut duplicate = scene_plan_scene("P-02", 45);
    duplicate.id = "P-01".to_owned();
    let errors = scene_plan::generate(&scene_plan_with(vec![
        scene_plan_scene("P-01", 45),
        duplicate,
    ]))
    .expect_err("a duplicate scene id is refused");
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].code, scene_plan::code::DUPLICATE_SCENE_ID);
    assert_eq!(errors[0].field, "films.planner.scenes.P-01.id");
    assert!(errors[0].detail.contains("P-01"), "{}", errors[0].detail);

    let errors = scene_plan::generate(&scene_plan_with(vec![
        scene_plan_scene("P-01", 45),
        scene_plan_scene("P-02", 20),
    ]))
    .expect_err("a wrong scene duration total is refused");
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].code, scene_plan::code::DURATION_MISMATCH);
    assert_eq!(errors[0].field, "films.planner.target_seconds");
    assert!(errors[0].detail.contains("planner"), "{}", errors[0].detail);
    assert!(errors[0].detail.contains("65"), "{}", errors[0].detail);
    assert!(errors[0].detail.contains("90"), "{}", errors[0].detail);
}

/// @verify=PKG-1.3 — an unknown or inactive document id is refused by file label and no
/// package document is stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_or_inactive_document_is_refused_by_label() {
    let fixture = Fixture::new().await;
    let before = fixture.document_count().await;

    let mut input = fixture.package_input();
    input["file_map"][0]["document_id"] = json!(Uuid::now_v7().to_string());
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 422, "{body}");
    let error = first_error(&body);
    assert_eq!(error["field"], json!("file_map[0].document_id"));
    assert_eq!(error["code"], json!("missing_document"));
    assert!(
        error["detail"]
            .as_str()
            .expect("detail")
            .contains("environment/environment.md"),
        "{error}"
    );
    assert_eq!(fixture.package_document_count().await, 0);

    sqlx::query("UPDATE document SET status = 'deleted' WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.seeded.tenant_id)
        .bind(Uuid::parse_str(&fixture.env_doc).expect("env doc uuid"))
        .execute(&fixture.pg.super_pool)
        .await
        .expect("archive the environment document");

    let (status, body) = fixture.invoke_package(fixture.package_input()).await;
    assert_eq!(status, 422, "{body}");
    let error = first_error(&body);
    assert_eq!(error["field"], json!("file_map[0].document_id"));
    assert_eq!(error["code"], json!("not_active"));
    assert!(
        error["detail"]
            .as_str()
            .expect("detail")
            .contains("environment/environment.md"),
        "{error}"
    );
    assert_eq!(fixture.package_document_count().await, 0);
    assert_eq!(
        fixture.document_count().await,
        before,
        "a refused package stores no document"
    );
}

fn acceptable_probe() -> Value {
    json!({
        "format": {"duration": "10.0"},
        "streams": [
            {
                "codec_type": "video",
                "codec_name": "h264",
                "profile": "High",
                "pix_fmt": "yuv420p",
                "width": 1920,
                "height": 1080,
                "avg_frame_rate": "30/1",
                "r_frame_rate": "30/1"
            },
            {
                "codec_type": "audio",
                "codec_name": "aac",
                "sample_rate": "48000",
                "channels": 2
            },
            {
                "codec_type": "subtitle",
                "codec_name": "mov_text"
            }
        ]
    })
}

fn film_document() -> verify_recording::Document {
    verify_recording::Document {
        role: "film".to_owned(),
        name: "film.mp4".to_owned(),
        content_type: "video/mp4".to_owned(),
        bytes: b"ftypisom".to_vec(),
    }
}

fn captions_document() -> verify_recording::Document {
    verify_recording::Document {
        role: "captions".to_owned(),
        name: "captions.srt".to_owned(),
        content_type: "application/x-subrip".to_owned(),
        bytes: b"1\n00:00:00,000 --> 00:00:01,000\nHello captions\n".to_vec(),
    }
}

fn marks_document(keys: &[String]) -> verify_recording::Document {
    let marks: Vec<Value> = keys
        .iter()
        .map(|key| json!({"key": key, "at_seconds": 1.0}))
        .collect();
    verify_recording::Document {
        role: "marks".to_owned(),
        name: "marks.json".to_owned(),
        content_type: "application/json".to_owned(),
        bytes: serde_json::to_vec(&json!({"marks": marks})).expect("marks JSON"),
    }
}

fn expected_marks(keys: &[String]) -> Vec<verify_recording::ExpectedMark> {
    keys.iter()
        .map(|key| verify_recording::ExpectedMark {
            key: key.clone(),
            at_seconds: Some(1.0),
            tolerance_seconds: None,
        })
        .collect()
}

fn screenshot_document(name: &str) -> verify_recording::Document {
    verify_recording::Document {
        role: format!("screenshot:{name}"),
        name: format!("{name}.png"),
        content_type: "image/png".to_owned(),
        bytes: vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0],
    }
}

fn scenario_keys() -> Vec<String> {
    let mut keys = Vec::new();
    for index in 1..=8 {
        keys.push(format!("B{index}"));
    }
    for index in 0..=6 {
        keys.push(format!("P{index}"));
    }
    for index in 1..=5 {
        keys.push(format!("E{index}"));
    }
    keys
}

fn complete_evidence(keys: &[String]) -> verify_recording::Evidence {
    let mut documents = vec![
        film_document(),
        captions_document(),
        marks_document(keys),
        verify_recording::Document {
            role: "selector_evidence".to_owned(),
            name: "selector-evidence.json".to_owned(),
            content_type: "application/json".to_owned(),
            bytes: br#"{"selectors": {"SEL-1": "proven"}}"#.to_vec(),
        },
    ];
    for key in keys {
        documents.push(screenshot_document(key));
    }
    verify_recording::Evidence {
        documents,
        missing: vec![],
        expected_duration_seconds: Some(10.0),
        expected_marks: expected_marks(keys),
        expected_screenshots: keys.to_vec(),
        probe: Some(acceptable_probe()),
        probe_error: None,
        cleanup: None,
        caption_mode: verify_recording::CaptionMode::Soft,
    }
}

/// @verify=PKG-2.1 — a complete package passes every verification check with zero findings.
#[test]
fn complete_package_passes_verification() {
    let keys = scenario_keys();
    let report = verify_recording::verify(&complete_evidence(&keys));
    assert!(report.findings.is_empty(), "{:?}", report.findings);
    assert_eq!(report.scan.findings, 0, "{:?}", report.scan);
    assert!(report.shape.is_some(), "the shape was judged");
    for expected in ["film", "captions", "marks"] {
        assert!(
            report.checked_documents.iter().any(|name| name == expected),
            "{expected} was checked: {:?}",
            report.checked_documents
        );
    }
}

/// @verify=PKG-2.2 — a missing mark key, a missing screenshot and a wrong video fps are reported
/// by name.
#[test]
fn missing_mark_screenshot_and_bad_video_shape_are_reported() {
    let keys = scenario_keys();
    let mut evidence = complete_evidence(&keys);
    // Drop the E5 mark from the marks document (the expected list still names it).
    let present: Vec<String> = keys
        .iter()
        .filter(|key| key.as_str() != "E5")
        .cloned()
        .collect();
    evidence
        .documents
        .retain(|document| document.role != "marks" && document.role != "screenshot:B6");
    evidence.documents.push(marks_document(&present));
    // Drop the B6 screenshot but keep it in expected_screenshots.
    assert!(keys.iter().any(|key| key.as_str() == "B6"));
    // Report the film at 25 fps instead of the required 30.
    let mut probe = acceptable_probe();
    probe["streams"][0]["avg_frame_rate"] = json!("25/1");
    probe["streams"][0]["r_frame_rate"] = json!("25/1");
    evidence.probe = Some(probe);

    let report = verify_recording::verify(&evidence);
    assert_eq!(report.findings.len(), 3, "{:?}", report.findings);
    assert!(
        report.findings.iter().any(|finding| {
            finding.code == verify_recording::code::MISSING_MARK && finding.field == "marks.E5"
        }),
        "{:?}",
        report.findings
    );
    assert!(
        report.findings.iter().any(|finding| {
            finding.code == verify_recording::code::MISSING_SCREENSHOT
                && finding.field == "screenshots.B6"
        }),
        "{:?}",
        report.findings
    );
    assert!(
        report.findings.iter().any(|finding| {
            finding.code == verify_recording::code::MALFORMED_SHAPE
                && finding.field == "shape.fps"
                && finding.detail.contains("25")
                && finding.detail.contains("30")
        }),
        "{:?}",
        report.findings
    );
}

/// @verify=PKG-2.3 — a secret-like string and a malformed JSON document are reported by name.
#[test]
fn secret_and_malformed_json_findings_are_reported() {
    let evidence = verify_recording::Evidence {
        documents: vec![
            film_document(),
            verify_recording::Document {
                role: "file:technical/notes.md".to_owned(),
                name: "technical/notes.md".to_owned(),
                content_type: "text/markdown".to_owned(),
                bytes: b"The admin password: hunter2 is for the demo\n".to_vec(),
            },
            verify_recording::Document {
                role: "selector_evidence".to_owned(),
                name: "selector-evidence.json".to_owned(),
                content_type: "application/json".to_owned(),
                bytes: b"{not-json".to_vec(),
            },
        ],
        missing: vec![],
        expected_duration_seconds: None,
        expected_marks: vec![],
        expected_screenshots: vec![],
        probe: Some(acceptable_probe()),
        probe_error: None,
        cleanup: None,
        caption_mode: verify_recording::CaptionMode::Soft,
    };
    let report = verify_recording::verify(&evidence);
    assert_eq!(report.findings.len(), 2, "{:?}", report.findings);
    let secret = report
        .findings
        .iter()
        .find(|finding| {
            finding.code == verify_recording::code::SECRET
                && finding.field == "scan.technical/notes.md"
        })
        .unwrap_or_else(|| panic!("no secret finding naming the entry: {:?}", report.findings));
    assert!(secret.detail.contains("password_literal"), "{secret:?}");
    assert!(
        !secret.detail.contains("hunter2"),
        "the secret value is never echoed: {secret:?}"
    );
    assert!(
        report.findings.iter().any(|finding| {
            finding.code == verify_recording::code::INVALID_FILE
                && finding.field == "selector_evidence_document"
                && finding.detail.contains("not valid JSON")
        }),
        "{:?}",
        report.findings
    );
    assert_eq!(report.scan.findings, 1, "{:?}", report.scan);
}

fn delivery_entry(
    document_id: &str,
    title: &str,
    category: &str,
    content_type: &str,
    content_hash: &str,
) -> deliver::Entry {
    deliver::Entry {
        document_id: document_id.to_owned(),
        title: title.to_owned(),
        kind: "export".to_owned(),
        category: Some(category.to_owned()),
        content_type: Some(content_type.to_owned()),
        size_bytes: Some(1024),
        content_hash: Some(content_hash.to_owned()),
        status: "active".to_owned(),
    }
}

/// @verify=PKG-3.1 — a verified package exports a delivery manifest naming every package
/// document with its hash, including the package manifest and the verification report.
#[test]
fn verified_package_exports_delivery_manifest() {
    let entries = vec![
        delivery_entry(
            "manifest-doc",
            "demo-package package manifest",
            "package-manifest",
            "application/json",
            &"1".repeat(64),
        ),
        delivery_entry(
            "verification-report-doc",
            "demo-package verification report",
            "verification-report",
            "application/json",
            &"2".repeat(64),
        ),
        delivery_entry(
            "index-doc",
            "demo-package package index",
            "package-index",
            "text/markdown",
            &"3".repeat(64),
        ),
        delivery_entry(
            "zip-doc",
            "demo-package package archive",
            "package-archive",
            "application/zip",
            &"4".repeat(64),
        ),
        delivery_entry(
            "film-doc",
            "demo film",
            "film",
            "video/mp4",
            &"5".repeat(64),
        ),
    ];
    let manifest = deliver::build(
        Some("demo-package delivery manifest".to_owned()),
        Some("Package demo-package version 1.0.0".to_owned()),
        "2026-12-15T00:00:00Z".to_owned(),
        entries,
    );
    let body = deliver::body_json(&manifest);
    let parsed: Value = serde_json::from_str(&body).expect("the delivery manifest body is JSON");
    assert_eq!(parsed["schema"], json!("conveyor.delivery/1"));
    assert_eq!(parsed["source_hash"], json!(manifest.source_hash));
    let source_hash = parsed["source_hash"].as_str().expect("source_hash");
    assert_eq!(source_hash.len(), 64, "source_hash is a sha256 hex digest");
    let listed = parsed["entries"].as_array().expect("entries");
    for (document_id, hash) in [
        ("manifest-doc", "1".repeat(64)),
        ("verification-report-doc", "2".repeat(64)),
        ("index-doc", "3".repeat(64)),
        ("zip-doc", "4".repeat(64)),
        ("film-doc", "5".repeat(64)),
    ] {
        let entry = listed
            .iter()
            .find(|entry| entry["document_id"] == json!(document_id))
            .unwrap_or_else(|| panic!("delivery manifest lacks {document_id}"));
        assert_eq!(entry["content_hash"], json!(hash), "{entry}");
        assert_eq!(entry["status"], json!("active"), "{entry}");
    }
}

/// @verify=PKG-3.2 — export of a package whose verification failed is refused, naming both
/// failures, and no delivery manifest is stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failed_verification_blocks_export() {
    let fixture = Fixture::new().await;
    let password_doc = upload_document(
        &fixture.running,
        "Password notes",
        "text/markdown",
        b"The admin password: hunter2 is for the demo\n",
    )
    .await;
    let cookie_doc = upload_document(
        &fixture.running,
        "Cookie notes",
        "text/markdown",
        b"Cookie: sessionid=abc123def456 for the demo session\n",
    )
    .await;
    let before = fixture.document_count().await;

    let mut input = fixture.package_input();
    input["file_map"] = json!([
        {"path": "technical/password.md", "document_id": password_doc},
        {"path": "technical/cookie.md", "document_id": cookie_doc}
    ]);
    input["shared_files"] = json!([]);
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], json!("package_scan_failed"), "{body}");
    let errors = body["errors"].as_array().expect("errors");
    assert_eq!(errors.len(), 2, "both findings are named: {body}");
    for path in ["technical/password.md", "technical/cookie.md"] {
        let finding = errors
            .iter()
            .find(|row| row["field"] == json!(path))
            .unwrap_or_else(|| panic!("no finding names {path}: {body}"));
        assert_eq!(finding["code"], json!("secret"), "{finding}");
    }
    assert!(
        body["detail"]
            .as_str()
            .expect("detail")
            .contains("2 secret or private-reference finding(s)"),
        "{body}"
    );
    assert_eq!(
        fixture.package_document_count().await,
        0,
        "no delivery manifest or package document is stored"
    );
    assert_eq!(
        fixture.document_count().await,
        before,
        "a refused package writes no document"
    );
}
