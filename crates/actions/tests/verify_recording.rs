//! #2935 P4 (DI-4.1) — `media.verify_recording` passes a clean film artifact set, stores a
//! typed JSON verification report with no findings, and refuses each finding class by its typed
//! code without writing a report.
//!
//! `cargo test -p conveyor-actions --test verify_recording`.

use crate::support;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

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

// ── #3444 media hardening: probe scratch cleanup, override and capacity ─────────────────────

/// A test scratch directory made writable again and removed on drop, even on panic.
struct ScratchDir {
    path: PathBuf,
}

impl ScratchDir {
    fn new(path: PathBuf, mode: u32) -> Self {
        std::fs::create_dir_all(&path).expect("create the test scratch directory");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mut permissions = std::fs::metadata(&path)
                .expect("the test scratch directory metadata")
                .permissions();
            permissions.set_mode(mode);
            std::fs::set_permissions(&path, permissions)
                .expect("set the test scratch directory mode");
        }
        #[cfg(not(unix))]
        let _ = mode;
        Self { path }
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            if let Ok(metadata) = std::fs::metadata(&self.path) {
                let mut permissions = metadata.permissions();
                permissions.set_mode(0o755);
                let _ = std::fs::set_permissions(&self.path, permissions);
            }
        }
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// A precondition check for a directory that must deny writes (DFHARDEN-1.1 / DFHARDEN-2.1):
/// under root or on a non-unix host `chmod 0555` does not deny writes, so the test fails loudly
/// with a named precondition instead of passing vacuously.
fn assert_write_denied(dir: &Path, scenario: &str) {
    let probe = dir.join(format!("precondition-{}", Uuid::now_v7().simple()));
    if std::fs::write(&probe, b"precondition").is_ok() {
        let _ = std::fs::remove_file(&probe);
        panic!(
            "{scenario} precondition unmet: chmod 0555 did not deny a write into {} (running \
             as root or on a non-unix host); the read-only scratch behaviour cannot be exercised",
            dir.display()
        );
    }
}

fn write_executable(path: &Path, script: &str) {
    std::fs::write(path, script).expect("write the stub ffprobe script");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mut permissions = std::fs::metadata(path)
            .expect("the stub ffprobe metadata")
            .permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(path, permissions).expect("make the stub ffprobe executable");
    }
}

fn sh_quote(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "'\\''"))
}

/// A stub `ffprobe`: records its last argument (the temporary film) into `snapshot` atomically,
/// optionally sleeps, then emits `stdout_file` (success) or exits non-zero (probe failure).
fn ffprobe_stub(
    dir: &Path,
    name: &str,
    snapshot: &Path,
    sleep_seconds: Option<u64>,
    stdout_file: Option<&Path>,
) -> PathBuf {
    let scratch = snapshot.with_file_name(format!("{name}.tmp"));
    let mut script = format!(
        "#!/bin/sh\nlast=''\nfor arg in \"$@\"; do\n  last=\"$arg\"\ndone\n\
         printf '%s' \"$last\" > {tmp}\nmv {tmp} {snap}\n",
        tmp = sh_quote(&scratch),
        snap = sh_quote(snapshot),
    );
    if let Some(seconds) = sleep_seconds {
        script.push_str(&format!("sleep {seconds}\n"));
    }
    match stdout_file {
        Some(path) => script.push_str(&format!("cat {}\n", sh_quote(path))),
        None => script.push_str("exit 1\n"),
    }
    let path = dir.join(name);
    write_executable(&path, &script);
    path
}

fn probe_candidates_in(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("conveyor-verify-recording-") && name.ends_with(".mp4") {
                found.push(entry.path());
            }
        }
    }
    found
}

async fn wait_for_path_gone(path: &Path, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while path.exists() {
        if Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    true
}

/// DFHARDEN-1.1 — a failed write, an ffprobe error, a success and a cancelled probe all remove
/// the `conveyor-verify-recording-*.mp4` candidate from the scratch directory.
// @verify=DFHARDEN-1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)] // ENV_LOCK spans the invocation to serialise the process env
async fn verify_recording_removes_the_probe_temp_file_on_write_failure_and_cancellation() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let film_id = upload(&running, "film", "video/mp4", &tiny_mp4()).await;
    let base = ScratchDir::new(
        std::env::temp_dir().join(format!(
            "conveyor-verify-cleanup-{}",
            Uuid::now_v7().simple()
        )),
        0o755,
    );

    // A. Write failure: the only candidate directory is read-only, so no partial film may remain.
    {
        let failing = ScratchDir::new(base.path.join("read-only"), 0o555);
        assert_write_denied(&failing.path, "DFHARDEN-1.1");
        let mut env = support::EnvGuard::new();
        env.set(
            "CONVEYOR_PROBE_SCRATCH_DIR",
            &failing.path.to_string_lossy(),
        );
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
        drop(env);
        assert_eq!(
            status, 507,
            "a failed scratch write is a typed refusal: {body}"
        );
        assert_eq!(body["type"], json!("insufficient_scratch_space"), "{body}");
        assert_eq!(body["status"], json!(507), "{body}");
        assert!(
            probe_candidates_in(&failing.path).is_empty(),
            "no partial candidate in {}",
            failing.path.display()
        );
        assert_eq!(report_count(&pg, seeded.tenant_id).await, 0);
    }

    // B. ffprobe error: the temp film it was handed is removed after the failure.
    {
        let scratch = ScratchDir::new(base.path.join("error-scratch"), 0o755);
        let snapshot = base.path.join("error-snapshot");
        let script = ffprobe_stub(&base.path, "ffprobe-error.sh", &snapshot, None, None);
        let mut env = support::EnvGuard::new();
        env.set(
            "CONVEYOR_PROBE_SCRATCH_DIR",
            &scratch.path.to_string_lossy(),
        );
        env.set("CONVEYOR_FFPROBE_BIN", &script.to_string_lossy());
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
        drop(env);
        assert_eq!(
            status, 422,
            "ffprobe failure is judged as malformed_shape: {body}"
        );
        assert_eq!(body["type"], json!("malformed_shape"), "{body}");
        let film_path =
            PathBuf::from(std::fs::read_to_string(&snapshot).expect("stub recorded the film path"));
        assert!(
            film_path.starts_with(&scratch.path),
            "the film was written in the scratch dir: {}",
            film_path.display()
        );
        assert!(
            !film_path.exists(),
            "the ffprobe error path removed the temp film: {}",
            film_path.display()
        );
        assert!(
            probe_candidates_in(&scratch.path).is_empty(),
            "no candidate after an ffprobe error"
        );
    }

    // C. Success: a passing probe also removes the temp film.
    {
        let scratch = ScratchDir::new(base.path.join("success-scratch"), 0o755);
        let snapshot = base.path.join("success-snapshot");
        let probe_json = base.path.join("probe.json");
        std::fs::write(
            &probe_json,
            serde_json::to_string(&clean_probe()).expect("clean probe json"),
        )
        .expect("write the probe json");
        let script = ffprobe_stub(
            &base.path,
            "ffprobe-ok.sh",
            &snapshot,
            None,
            Some(&probe_json),
        );
        let mut env = support::EnvGuard::new();
        env.set(
            "CONVEYOR_PROBE_SCRATCH_DIR",
            &scratch.path.to_string_lossy(),
        );
        env.set("CONVEYOR_FFPROBE_BIN", &script.to_string_lossy());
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
        drop(env);
        assert_eq!(status, 200, "{body}");
        assert_eq!(body["output"]["verdict"], json!("pass"), "{body}");
        let film_path =
            PathBuf::from(std::fs::read_to_string(&snapshot).expect("stub recorded the film path"));
        assert!(
            !film_path.exists(),
            "the success path removed the temp film: {}",
            film_path.display()
        );
        assert!(
            probe_candidates_in(&scratch.path).is_empty(),
            "no candidate after a successful probe"
        );
    }

    // D. Cancellation: dropping the in-flight invocation removes the film the stub was reading.
    {
        let scratch = ScratchDir::new(base.path.join("cancel-scratch"), 0o755);
        let snapshot = base.path.join("cancel-snapshot");
        let script = ffprobe_stub(&base.path, "ffprobe-hang.sh", &snapshot, Some(120), None);
        let mut env = support::EnvGuard::new();
        env.set(
            "CONVEYOR_PROBE_SCRATCH_DIR",
            &scratch.path.to_string_lossy(),
        );
        env.set("CONVEYOR_FFPROBE_BIN", &script.to_string_lossy());
        let invoke_request = conveyor_actions::InvokeRequest {
            action: ACTION.to_owned(),
            input: json!({"film_document": film_id, "expected_duration_seconds": 4.0}),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "service".to_owned(),
            role: conveyor_auth::Role::KataExecutor,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Internal,
            request_id: Some("verify-recording-cancel".to_owned()),
            trace_id: None,
            depth: 0,
            app_key: "conveyor".to_owned(),
            usage: None,
            credential_alias: None,
        };
        let film_path = {
            let request = conveyor_actions::invoke(
                &pg.runtime,
                conveyor_actions::registry(),
                seeded.tenant,
                invoke_request,
            );
            tokio::pin!(request);
            let deadline = Instant::now() + Duration::from_secs(15);
            while !snapshot.exists() {
                assert!(Instant::now() < deadline, "the stub ffprobe did not start");
                tokio::select! {
                    result = &mut request => {
                        panic!("the probe finished before it could be cancelled: {result:?}")
                    }
                    _ = tokio::time::sleep(Duration::from_millis(20)) => {}
                }
            }
            let film_path = PathBuf::from(
                std::fs::read_to_string(&snapshot).expect("stub recorded the film path"),
            );
            assert!(
                film_path.exists(),
                "the temp film exists while ffprobe runs: {}",
                film_path.display()
            );
            film_path
        }; // the invocation future is dropped here: the probe is cancelled.
        let removed = wait_for_path_gone(&film_path, Duration::from_secs(10)).await;
        drop(env);
        assert!(
            removed,
            "the cancelled probe left the temp film {}",
            film_path.display()
        );
        assert!(
            probe_candidates_in(&scratch.path).is_empty(),
            "no candidate after cancellation"
        );
    }
}

/// DFHARDEN-1.2 — the documented `CONVEYOR_PROBE_SCRATCH_DIR` override carries the temporary
/// film instead of the default (`TMPDIR`, `/dev/shm`, `/var/tmp`) candidates.
// @verify=DFHARDEN-1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)] // ENV_LOCK spans the invocation to serialise the process env
async fn verify_recording_uses_the_configured_scratch_dir_over_the_default_dirs() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let film_id = upload(&running, "film", "video/mp4", &tiny_mp4()).await;
    let base = ScratchDir::new(
        std::env::temp_dir().join(format!(
            "conveyor-verify-override-{}",
            Uuid::now_v7().simple()
        )),
        0o755,
    );
    let configured = ScratchDir::new(base.path.join("configured"), 0o755);
    let default_dir = ScratchDir::new(base.path.join("default-tmpdir"), 0o755);
    let snapshot = base.path.join("snapshot");
    let probe_json = base.path.join("probe.json");
    std::fs::write(
        &probe_json,
        serde_json::to_string(&clean_probe()).expect("clean probe json"),
    )
    .expect("write the probe json");
    let script = ffprobe_stub(
        &base.path,
        "ffprobe-ok.sh",
        &snapshot,
        None,
        Some(&probe_json),
    );

    let mut env = support::EnvGuard::new();
    env.set(
        "CONVEYOR_PROBE_SCRATCH_DIR",
        &configured.path.to_string_lossy(),
    );
    env.set("TMPDIR", &default_dir.path.to_string_lossy());
    env.set("CONVEYOR_FFPROBE_BIN", &script.to_string_lossy());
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
    drop(env);

    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["verdict"], json!("pass"), "{body}");
    assert_eq!(body["output"]["probe_source"], json!("ffprobe"), "{body}");
    let film_path =
        PathBuf::from(std::fs::read_to_string(&snapshot).expect("stub recorded the film path"));
    assert_eq!(
        film_path.parent(),
        Some(configured.path.as_path()),
        "the configured scratch dir carries the film: {}",
        film_path.display()
    );
    assert!(
        !film_path.exists(),
        "the probe temp film is removed: {}",
        film_path.display()
    );
    assert!(
        probe_candidates_in(&configured.path).is_empty(),
        "no candidate remains in the configured scratch dir"
    );
    assert!(
        std::fs::read_dir(&default_dir.path)
            .expect("read the default tmpdir")
            .next()
            .is_none(),
        "the default TMPDIR never received the film"
    );
    assert_eq!(report_count(&pg, seeded.tenant_id).await, 1);
}

/// DFHARDEN-1.3 — when every candidate scratch directory cannot hold the film the action refuses
/// with a typed space refusal naming the film bytes and each failed directory, leaving no
/// partial `conveyor-verify-recording-*.mp4` behind (no bare `ffprobe_unavailable`).
// @verify=DFHARDEN-1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)] // ENV_LOCK spans the invocation to serialise the process env
async fn verify_recording_reports_insufficient_scratch_space_without_leaking() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let film_id = upload(&running, "film", "video/mp4", &tiny_mp4()).await;
    let base = ScratchDir::new(
        std::env::temp_dir().join(format!("conveyor-verify-space-{}", Uuid::now_v7().simple())),
        0o755,
    );
    let read_only = ScratchDir::new(base.path.join("read-only"), 0o555);
    assert_write_denied(&read_only.path, "DFHARDEN-1.3");
    let not_a_dir = base.path.join("not-a-directory");
    std::fs::write(&not_a_dir, b"not a directory").expect("write the not-a-directory fixture");
    let configured = std::env::join_paths([&read_only.path, &not_a_dir])
        .expect("join the failing candidate directories")
        .to_string_lossy()
        .into_owned();

    let mut env = support::EnvGuard::new();
    env.set("CONVEYOR_PROBE_SCRATCH_DIR", &configured);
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
    drop(env);

    assert_eq!(
        status, 507,
        "the refusal is a typed capacity refusal: {body}"
    );
    assert_eq!(
        body["type"],
        json!("insufficient_scratch_space"),
        "not a bare ffprobe_unavailable: {body}"
    );
    assert_ne!(body["type"], json!("ffprobe_unavailable"), "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&format!("{}-byte film", tiny_mp4().len())),
        "the refusal names the film bytes: {detail}"
    );
    assert!(
        detail.contains(&read_only.path.display().to_string()),
        "the refusal names the read-only candidate: {detail}"
    );
    assert!(
        detail.contains(&not_a_dir.display().to_string()),
        "the refusal names the non-directory candidate: {detail}"
    );
    assert!(
        probe_candidates_in(&read_only.path).is_empty(),
        "no partial candidate in the read-only dir"
    );
    assert!(
        probe_candidates_in(&base.path).is_empty(),
        "no leaked conveyor-verify-recording-*.mp4 in the scratch root"
    );
    assert_eq!(
        std::fs::read(&not_a_dir).expect("the not-a-directory fixture survives"),
        b"not a directory"
    );
    assert_eq!(
        report_count(&pg, seeded.tenant_id).await,
        0,
        "a refused verification writes no report document"
    );
}

/// #3286 — the deployed serve pod has a read-only root filesystem, so `/tmp` cannot hold the
/// film ffprobe probes. With `TMPDIR` pointing at a read-only directory the action falls back to
/// a writable temp directory (`/dev/shm` in the pod, `/var/tmp` on the dev host) instead of
/// refusing `500 ffprobe_unavailable`.
///
/// #3444 (DFHARDEN-2.1) — isolates the process-global `TMPDIR` mutation behind `ENV_LOCK` (and
/// the nextest `serial-env` group), restores env and permissions from `Drop` guards even on
/// panic, asserts the read-only write precondition (a root or non-unix host fails loudly with a
/// named precondition), and proves the advertised fallback received the film.
// @verify=DFHARDEN-2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)] // ENV_LOCK spans the invocation to serialise TMPDIR
async fn verify_recording_probes_when_the_temp_dir_is_read_only() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let film_id = upload(&running, "film", "video/mp4", &tiny_mp4()).await;

    let base = ScratchDir::new(
        std::env::temp_dir().join(format!("conveyor-ro-tmp-test-{}", Uuid::now_v7().simple())),
        0o755,
    );
    let read_only = ScratchDir::new(base.path.join("read-only"), 0o555);
    assert_write_denied(&read_only.path, "DFHARDEN-2.1");
    let snapshot = base.path.join("snapshot");
    let script = ffprobe_stub(&base.path, "ffprobe-error.sh", &snapshot, None, None);

    let mut env = support::EnvGuard::new();
    env.unset("CONVEYOR_PROBE_SCRATCH_DIR");
    env.set("TMPDIR", &read_only.path.to_string_lossy());
    env.set("CONVEYOR_FFPROBE_BIN", &script.to_string_lossy());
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
    drop(env);

    assert!(
        snapshot.exists(),
        "the fallback path reached ffprobe: {body}"
    );
    let film_path =
        PathBuf::from(std::fs::read_to_string(&snapshot).expect("stub recorded the film path"));
    let parent = film_path.parent().map(Path::to_path_buf);
    assert_ne!(
        parent.as_deref(),
        Some(read_only.path.as_path()),
        "the film was never written in the read-only TMPDIR: {}",
        film_path.display()
    );
    assert!(
        parent.as_deref() == Some(Path::new("/dev/shm"))
            || parent.as_deref() == Some(Path::new("/var/tmp")),
        "the advertised fallback directory carries the film: {}",
        film_path.display()
    );
    assert!(
        !film_path.exists(),
        "the fallback probe removed the temp film: {}",
        film_path.display()
    );
    assert!(
        probe_candidates_in(&read_only.path).is_empty(),
        "no candidate in the read-only TMPDIR"
    );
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
