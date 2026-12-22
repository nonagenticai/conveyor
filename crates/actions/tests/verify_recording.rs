//! #2935 P4 (DI-4.1) — `media.verify_recording` passes a clean film artifact set, stores a
//! typed JSON verification report with no findings, and refuses each finding class by its typed
//! code without writing a report.
//!
//! `cargo test -p conveyor-actions --test verify_recording`.

use crate::support;

use base64::Engine as _;
use serde_json::{Value, json};
use uuid::Uuid;

const ACTION: &str = "media.verify_recording";
const TOKEN: &str = "dev:alice";
const PPTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.presentation";
const PNG_1X1: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

fn encode(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn png_bytes() -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(PNG_1X1)
        .expect("the 1x1 PNG fixture decodes")
}

fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

async fn upload(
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
                "content_base64": encode(bytes),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.create {title}: {body}");
    body["output"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("document id in {body}"))
        .to_owned()
}

async fn document_row(pg: &support::Pg, id: &str) -> (String, String, Value) {
    let id = Uuid::parse_str(id).expect("a document uuid");
    sqlx::query_as("SELECT kind, status, meta FROM document WHERE id = $1")
        .bind(id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the stored document row")
}

async fn document_bytes(pg: &support::Pg, tenant: conveyor_domain::TenantId, id: Uuid) -> Vec<u8> {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the document read");
    let loaded = conveyor_actions::documents::actions::fetch_bytes(
        &mut tx,
        tenant,
        id,
        "verify_recording_test",
    )
    .await
    .expect("fetch the stored document bytes");
    tx.commit().await.expect("commit the document read");
    loaded.bytes
}

async fn report_count(pg: &support::Pg, tenant_id: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM document
          WHERE tenant_id = $1 AND meta ->> 'action' = $2 AND kind = 'report'",
    )
    .bind(tenant_id)
    .bind(ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the stored verification reports")
}

fn clean_probe() -> Value {
    json!({
        "streams": [
            {
                "index": 0,
                "codec_type": "video",
                "codec_name": "h264",
                "profile": "High",
                "pix_fmt": "yuv420p",
                "width": 1920,
                "height": 1080,
                "display_aspect_ratio": "16:9",
                "avg_frame_rate": "30/1",
                "r_frame_rate": "30/1",
                "duration": "4.000000"
            },
            {
                "index": 1,
                "codec_type": "audio",
                "codec_name": "aac",
                "sample_rate": "48000",
                "channels": 2,
                "duration": "4.000000"
            },
            {
                "index": 2,
                "codec_type": "subtitle",
                "codec_name": "mov_text"
            }
        ],
        "format": {
            "format_name": "mov,mp4,m4a,3gp,3g2,mj2",
            "duration": "4.000000"
        }
    })
}

fn burn_in_probe() -> Value {
    let mut probe = clean_probe();
    probe["streams"]
        .as_array_mut()
        .expect("the clean probe streams")
        .retain(|stream| stream["codec_type"] != json!("subtitle"));
    probe
}

/// A burn-in film carries no `mov_text` subtitle stream; `caption_mode: "burn_in"` accepts it
/// with supplied `probe_evidence`, while the default soft-caption mode still requires the
/// subtitle stream. Supplying the probe avoids any host ffprobe process entirely.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn verify_recording_accepts_burn_in_with_supplied_probe_evidence() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let film_id = upload(&running, "burn-in film", "video/mp4", &tiny_mp4()).await;

    let input = json!({
        "film_document": film_id,
        "expected_duration_seconds": 4.0,
        "probe_evidence": burn_in_probe(),
        "caption_mode": "burn_in"
    });
    let (status, body) = running
        .invoke(ACTION, TOKEN, input.clone(), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    assert_eq!(output["verdict"], json!("pass"), "{body}");
    assert_eq!(output["findings"], json!([]), "{body}");
    assert_eq!(
        output["probe_source"],
        json!("supplied"),
        "the supplied probe evidence is judged without running ffprobe: {body}"
    );
    assert_eq!(
        output["shape"]["subtitle_codec"],
        Value::Null,
        "a burn-in film has no subtitle stream: {body}"
    );
    assert_eq!(report_count(&pg, seeded.tenant_id).await, 1);

    // The same film without a subtitle stream still fails under the default soft-caption mode.
    let mut soft = input;
    soft["caption_mode"] = json!("soft");
    let (status, body) = running.invoke(ACTION, TOKEN, soft, None, None, None).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], json!("malformed_shape"), "{body}");
    assert!(
        body["errors"].as_array().is_some_and(|errors| errors
            .iter()
            .any(|error| error["field"] == json!("shape.subtitle"))),
        "{body}"
    );
    assert_eq!(
        report_count(&pg, seeded.tenant_id).await,
        1,
        "a refused verification writes no report document"
    );
}

// @verify=DI-4.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn verify_recording_passes_clean_film_and_refuses_each_finding() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let film_id = upload(&running, "film", "video/mp4", &tiny_mp4()).await;
    let captions_id = upload(
        &running,
        "captions",
        "application/x-subrip",
        b"1\n00:00:00,000 --> 00:00:02,000\nWelcome to the demo\n\
          2\n00:00:02,000 --> 00:00:04,000\nThe screen walkthrough\n",
    )
    .await;
    let clean_marks = json!([
        {"chapter": 0, "key": "intro", "at_seconds": 1.0},
        {"chapter": 1, "key": "screen", "at_seconds": 3.0}
    ]);
    let marks_id = upload(
        &running,
        "marks",
        "application/json",
        clean_marks.to_string().as_bytes(),
    )
    .await;
    let deck_id = upload(&running, "deck", PPTX, b"PK\x03\x04deck-package-bytes").await;
    let screenshot_id = upload(&running, "home screenshot", "image/png", &png_bytes()).await;
    let selector_id = upload(
        &running,
        "selector evidence",
        "application/json",
        json!({
            "pages": [{"id": "home", "url": "https://demo.example.com", "title": "Home"}],
            "rows": [{"id": "heading", "status": "proven_live", "match_count": 1}]
        })
        .to_string()
        .as_bytes(),
    )
    .await;
    let readme_id = upload(
        &running,
        "README.md",
        "text/markdown",
        b"Role: operator. Demo URL https://demo.example.com/watch",
    )
    .await;

    let clean_input = json!({
        "film_document": film_id,
        "captions_document": captions_id,
        "marks_document": marks_id,
        "deck_document": deck_id,
        "screenshots": [{"name": "home", "document": screenshot_id}],
        "selector_evidence_document": selector_id,
        "expected_files": {"README.md": readme_id},
        "expected_marks": [
            {"key": "intro", "at_seconds": 1.0},
            {"key": "screen", "at_seconds": 3.0}
        ],
        "expected_screenshots": ["home"],
        "expected_duration_seconds": 4.0,
        "chapters_seconds": [2.0, 2.0],
        "probe_evidence": clean_probe(),
        "cleanup": {"residual_artifacts": [], "restored": true}
    });

    // The clean set passes and stores one typed JSON verification report with no findings.
    let (status, body) = running
        .invoke(ACTION, TOKEN, clean_input.clone(), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    assert_eq!(output["verdict"], json!("pass"), "{body}");
    assert_eq!(output["findings"], json!([]), "{body}");
    assert_eq!(output["probe_source"], json!("supplied"), "{body}");
    assert_eq!(output["scan_findings"], json!(0), "{body}");
    assert_eq!(output["duration_seconds"], json!(4.0), "{body}");
    let report_document_id = output["report_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .unwrap_or_else(|| panic!("report document id in {body}"));
    assert_eq!(report_count(&pg, seeded.tenant_id).await, 1);

    let report_bytes = document_bytes(&pg, seeded.tenant, report_document_id).await;
    let report: Value = serde_json::from_slice(&report_bytes).expect("the stored report is JSON");
    assert_eq!(report["schema"], json!("conveyor.verify_recording/1"));
    assert_eq!(report["verdict"], json!("pass"));
    assert_eq!(report["findings"], json!([]), "{report}");
    assert_eq!(report["scan"]["findings"], json!(0), "{report}");
    assert_eq!(report["shape"]["width"], json!(1920), "{report}");
    assert_eq!(report["shape"]["height"], json!(1080), "{report}");
    assert_eq!(report["shape"]["fps"], json!(30.0), "{report}");
    assert_eq!(report["shape"]["video_codec"], json!("h264"), "{report}");
    assert_eq!(report["shape"]["video_profile"], json!("High"), "{report}");
    assert_eq!(report["shape"]["pix_fmt"], json!("yuv420p"), "{report}");
    assert_eq!(report["shape"]["audio_codec"], json!("aac"), "{report}");
    assert_eq!(
        report["shape"]["audio_sample_rate"],
        json!(48000),
        "{report}"
    );
    assert_eq!(report["shape"]["audio_channels"], json!(2), "{report}");
    assert_eq!(
        report["shape"]["subtitle_codec"],
        json!("mov_text"),
        "{report}"
    );
    let checked = report["checked_documents"]
        .as_array()
        .expect("checked documents");
    for expected in [
        "film",
        "captions",
        "marks",
        "deck",
        "selector_evidence",
        "screenshot:home",
        "file:README.md",
    ] {
        assert!(
            checked.iter().any(|row| row == &json!(expected)),
            "the report names {expected}: {checked:?}"
        );
    }
    let (kind, doc_status, meta) = document_row(&pg, &report_document_id.to_string()).await;
    assert_eq!(kind, "report");
    assert_eq!(doc_status, "active");
    assert_eq!(meta["content_type"], json!("application/json"));
    assert_eq!(meta["action"], json!(ACTION));

    // One refusal case per typed finding code.
    let secret_marks_id = upload(
        &running,
        "marks with a secret",
        "application/json",
        json!([
            {"chapter": 0, "key": "intro", "at_seconds": 1.0, "note": "admin password: hunter2"},
            {"chapter": 1, "key": "screen", "at_seconds": 3.0}
        ])
        .to_string()
        .as_bytes(),
    )
    .await;
    let private_selector_id = upload(
        &running,
        "selector evidence with a private host",
        "application/json",
        json!({"pages": [{"id": "home", "url": "http://localhost:5432"}]})
            .to_string()
            .as_bytes(),
    )
    .await;
    // documents.create refuses bytes that are not a ZIP container for the pptx type, so the
    // invalid_file arm is exercised with a stored document of the wrong declared type.
    let bad_deck_id = upload(
        &running,
        "not a pptx deck",
        "text/plain",
        b"not-a-zip-package",
    )
    .await;

    let mut cases: Vec<(String, Value)> = Vec::new();
    let mut input = clean_input.clone();
    input["probe_evidence"]["streams"][0]["width"] = json!(1280);
    input["probe_evidence"]["streams"][0]["height"] = json!(720);
    cases.push(("malformed_shape".to_owned(), input));

    let mut input = clean_input.clone();
    input["expected_marks"]
        .as_array_mut()
        .expect("expected marks")
        .push(json!({"key": "ghost", "at_seconds": 1.0}));
    cases.push(("missing_mark".to_owned(), input));

    let mut input = clean_input.clone();
    input["expected_marks"][0]["at_seconds"] = json!(2.5);
    cases.push(("wrong_mark_time".to_owned(), input));

    let mut input = clean_input.clone();
    input["deck_document"] = json!(Uuid::now_v7().to_string());
    cases.push(("missing_file".to_owned(), input));

    let mut input = clean_input.clone();
    input["deck_document"] = json!(bad_deck_id);
    cases.push(("invalid_file".to_owned(), input));

    let mut input = clean_input.clone();
    input["expected_duration_seconds"] = json!(9.0);
    input["chapters_seconds"] = json!([]);
    cases.push(("wrong_duration".to_owned(), input));

    let mut input = clean_input.clone();
    input["marks_document"] = json!(secret_marks_id);
    cases.push(("secret".to_owned(), input));

    let mut input = clean_input.clone();
    input["selector_evidence_document"] = json!(private_selector_id);
    cases.push(("private_reference".to_owned(), input));

    let mut input = clean_input.clone();
    input["expected_screenshots"] = json!(["ghost"]);
    cases.push(("missing_screenshot".to_owned(), input));

    let mut input = clean_input.clone();
    input["cleanup"] = json!({"residual_artifacts": ["/tmp/leftover.wav"], "restored": true});
    cases.push(("cleanup_residual".to_owned(), input));

    let mut input = clean_input.clone();
    input["cleanup"] = json!({"residual_artifacts": [], "restored": false});
    cases.push(("restore_failed".to_owned(), input));

    for (expected_code, input) in cases {
        let (status, body) = running.invoke(ACTION, TOKEN, input, None, None, None).await;
        assert_eq!(status, 422, "{expected_code}: {body}");
        assert_eq!(
            body["type"],
            json!(expected_code.as_str()),
            "{expected_code}: the refusal code is typed: {body}"
        );
        let errors = body["errors"].as_array().expect("field errors");
        assert!(
            errors
                .iter()
                .any(|error| error["code"] == json!(expected_code.as_str())),
            "{expected_code}: errors[] carries the finding code: {body}"
        );
        if expected_code == "secret" {
            assert!(
                !body.to_string().contains("hunter2"),
                "the secret value is never echoed: {body}"
            );
        }
        assert_eq!(
            report_count(&pg, seeded.tenant_id).await,
            1,
            "{expected_code}: a refused verification writes no report document"
        );
    }
}

/// #3286 — the deployed serve pod has a read-only root filesystem, so `/tmp` cannot hold the
/// film ffprobe probes. With `TMPDIR` pointing at a read-only directory the action falls back to
/// a writable temp directory (`/dev/shm` in the pod, `/var/tmp` on the dev host) instead of
/// refusing `500 ffprobe_unavailable`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn verify_recording_probes_when_the_temp_dir_is_read_only() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let film_id = upload(&running, "film", "video/mp4", &tiny_mp4()).await;

    let read_only =
        std::env::temp_dir().join(format!("conveyor-ro-tmp-{}", Uuid::now_v7().simple()));
    std::fs::create_dir_all(&read_only).expect("create the read-only temp dir");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mut permissions = std::fs::metadata(&read_only)
            .expect("the read-only temp dir metadata")
            .permissions();
        permissions.set_mode(0o555);
        std::fs::set_permissions(&read_only, permissions).expect("make the temp dir read-only");
    }
    let previous = std::env::var_os("TMPDIR");
    support::set_env("TMPDIR", &read_only.to_string_lossy());

    let (status, body) = running
        .invoke(
            ACTION,
            TOKEN,
            json!({"film_document": film_id, "expected_duration_seconds": 4.0}),
            None,
            None,
            None,
        )
        .await;

    match previous {
        Some(value) => support::set_env("TMPDIR", &value.to_string_lossy()),
        None => support::unset_env("TMPDIR"),
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mut permissions = std::fs::metadata(&read_only)
            .expect("the read-only temp dir metadata")
            .permissions();
        permissions.set_mode(0o755);
        let _ = std::fs::set_permissions(&read_only, permissions);
    }
    let _ = std::fs::remove_dir_all(&read_only);

    assert_ne!(
        body.get("type"),
        Some(&json!("ffprobe_unavailable")),
        "the probe must fall back to a writable temp directory: {body}"
    );
    assert_eq!(
        status, 422,
        "ffprobe ran and judged the broken fixture: {body}"
    );
    assert_eq!(body["type"], json!("malformed_shape"), "{body}");
    assert!(
        !body
            .to_string()
            .contains("cannot write the film for probing"),
        "{body}"
    );
    assert_eq!(
        report_count(&pg, seeded.tenant_id).await,
        0,
        "a refused verification writes no report document"
    );
}
