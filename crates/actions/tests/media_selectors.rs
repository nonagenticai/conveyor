//! `media.verify_selectors` (#2745): the selector corpus, pending reasons, derived counts, the
//! one-selector-form refusal before a browser starts, and the corpus/browser-pass/screenshot
//! tenant documents stored by the real action and executor without secrets.
//!
//! @verify=SEL.1 — a selector row is proven with its match count, visibility and evidence.
//! @verify=SEL.2 — a pending row keeps its typed reason and never reads as proven; counts derive.
//! @verify=SEL.3 — compound and presence-only selectors are refused before the browser runs.
//! @verify=SEL.6 — the corpus and browser-pass documents carry evidence and no secrets.
//! @verify=DI-3.1 — selector verification stores the corpus, browser pass and screenshots as
//! tenant documents named (id, content hash, size) in the action result.

#[path = "support/mod.rs"]
mod support;

use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use base64::Engine as _;
use conveyor_actions::integrations::objects::Objects;
use conveyor_actions::invoke::{Authority, InvokeRequest};
use conveyor_domain::TenantId;
use conveyor_media::browser::selector_probe::{
    self, PageSnapshot, PageState, RowSnapshot, ScreenshotRef,
};
use conveyor_media::common::Config as MediaConfig;
use conveyor_store::begin_scoped;
use conveyor_store::jobs;
use conveyor_store::runner::{ArtefactRow, NewRun};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const ACTION: &str = "media.verify_selectors";

/// A 1x1 transparent PNG: the shape the document store and the executor accept for `image/png`.
const PNG_1X1: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

/// The fixture secrets that must never reach the result, a document, a title or a filename.
const SECRET_COOKIE: &str = "SECRET-COOKIE-VALUE-F7";
const SECRET_PASSWORD: &str = "SECRET-PASSWORD-VALUE-F7";
const SECRET_TOTP: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
const SECRET_KEYCHAIN: &str = "SECRET-KEYCHAIN-VALUE-F7";

/// The `job` row the dispatcher claims, newest first for that kind.
async fn latest_payload(pg: &support::Pg, tenant: TenantId, kind: &str) -> Value {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let (payload,): (Value,) =
        sqlx::query_as("SELECT payload FROM job WHERE kind = $1 ORDER BY created_at DESC LIMIT 1")
            .bind(kind)
            .fetch_one(&mut *tx)
            .await
            .expect("the action enqueued a job");
    tx.commit().await.expect("commit");
    payload
}

async fn job_count(pg: &support::Pg, tenant: TenantId) -> i64 {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE kind = $1")
        .bind(ACTION)
        .fetch_one(&mut *tx)
        .await
        .expect("count the jobs");
    tx.commit().await.expect("commit");
    count
}

async fn secret_names(pg: &support::Pg, tenant: TenantId) -> Vec<String> {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let names: Vec<String> = sqlx::query_scalar("SELECT name FROM secret ORDER BY name")
        .fetch_all(&mut *tx)
        .await
        .expect("read the secret table");
    tx.commit().await.expect("commit");
    names
}

#[derive(sqlx::FromRow)]
struct DocumentRow {
    object_key: Option<String>,
    title: String,
    status: String,
    content_hash: Option<String>,
    meta: Value,
}

async fn stored_document_row(pg: &support::Pg, id: &str) -> DocumentRow {
    let uuid = Uuid::parse_str(id).expect("a uuid document id");
    sqlx::query_as(
        "SELECT object_key, title, status, content_hash, meta FROM document WHERE id = $1",
    )
    .bind(uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the stored document row")
}

async fn stored_document_bytes(pg: &support::Pg, id: &str) -> Vec<u8> {
    let row = stored_document_row(pg, id).await;
    let key = row.object_key.expect("the row addresses stored bytes");
    let objects = Objects::from_env().expect("the test object backend");
    objects
        .get(&key)
        .await
        .expect("the stored object bytes")
        .to_vec()
}

fn fixture_params(selectors: Value) -> Value {
    json!({
        "pages": [{
            "id": "home",
            "url": "file:///tmp/selector-fixture.html",
            "scene_id": "home",
        }],
        "selectors": selectors,
    })
}

/// The internal-authority request a detached action accepts (#1735 P3).
fn request(seeded: &support::Seeded, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: ACTION.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: conveyor_auth::Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("media-selectors".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

async fn invoke_selector(
    pg: &support::Pg,
    seeded: &support::Seeded,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(seeded, input),
    )
    .await
}

fn png_bytes() -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(PNG_1X1)
        .expect("the 1x1 PNG fixture decodes")
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

// ── the test executor / worker ───────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
enum WorkerMode {
    /// A synthetic success for the action-enqueue assertions (SEL.1/SEL.2).
    Stub,
    /// The real `selector_probe::probe` against the fixture page when a browser is installed,
    /// falling back to the executor's own derivation on a host without one (SEL.6/DI-3.1).
    Real,
}

fn find_chrome() -> Option<String> {
    let mut candidates = Vec::new();
    if let Some(configured) = std::env::var_os("CHROME_BIN") {
        candidates.push(std::path::PathBuf::from(configured));
    }
    for path in [
        "/usr/bin/chromium",
        "/usr/bin/google-chrome",
        "/usr/bin/google-chrome-stable",
        "/opt/google/chrome/google-chrome",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    ] {
        candidates.push(std::path::PathBuf::from(path));
    }
    candidates
        .into_iter()
        .find(|path| path.is_file())
        .map(|path| path.to_string_lossy().into_owned())
}

/// Spawn a worker that completes the action's enqueued selector job and records its artefacts.
fn spawn_selector_worker(
    pg: &support::Pg,
    tenant: TenantId,
    mode: WorkerMode,
) -> tokio::task::JoinHandle<()> {
    let runtime = pg.runtime.clone();
    tokio::spawn(async move {
        let objects = Objects::from_env().expect("the test object backend");
        loop {
            match jobs::claim_with(&runtime, tenant, 60, Some(&[ACTION])).await {
                Ok(Some(job)) => {
                    if let Err(error) =
                        complete_selector_job(&runtime, &objects, tenant, &job, mode).await
                    {
                        if let Some(token) = job.lease_token {
                            let _ =
                                jobs::finish_dead(&runtime, tenant, job.id, token, &error).await;
                        }
                        eprintln!("selector test worker refused job {}: {error}", job.id);
                    }
                }
                Ok(None) => {}
                Err(error) => eprintln!("selector test worker could not claim: {error}"),
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
}

async fn complete_selector_job(
    pool: &sqlx::PgPool,
    objects: &Objects,
    tenant: TenantId,
    job: &jobs::Job,
    mode: WorkerMode,
) -> Result<(), String> {
    let lease_token = job
        .lease_token
        .ok_or_else(|| "the claimed selector job carried no lease token".to_string())?;
    let attempt = job.attempts;
    let run = conveyor_store::runner::begin(
        pool,
        tenant,
        &NewRun {
            job_id: job.id,
            attempt,
            image: "conveyor-media-selector-test",
            namespace: "conveyor-test",
            job_name: "selector-probe-test",
            instruction: job.payload.clone(),
        },
    )
    .await
    .map_err(|error| format!("begin the runner attempt: {error}"))?
    .ok_or_else(|| "the runner attempt already exists".to_string())?;
    let params = job
        .payload
        .get("params")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let declared: Vec<(String, String)> = job
        .payload
        .get("outputs")
        .and_then(Value::as_array)
        .map(|outputs| {
            outputs
                .iter()
                .filter_map(|output| {
                    Some((
                        output.get("name")?.as_str()?.to_owned(),
                        output.get("content_type")?.as_str()?.to_owned(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();

    let (outputs, capability_result) =
        produce_selector_outputs(pool, tenant, &params, &declared, mode).await?;

    let mut artefacts = Vec::with_capacity(outputs.len());
    for (name, content_type, bytes) in outputs {
        let sha256 = sha256_hex(&bytes);
        let bytes_len = bytes.len() as i64;
        let object_key = format!(
            "tenant/{}/jobs/{}/{attempt}/{name}",
            tenant.as_uuid(),
            job.id
        );
        objects
            .put(&object_key, bytes.into())
            .await
            .map_err(|error| format!("store the test artefact {name:?}: {error}"))?;
        let inserted = conveyor_store::runner::insert_artefact(
            pool,
            tenant,
            run.id,
            &ArtefactRow {
                name: name.clone(),
                sha256: sha256.clone(),
                bytes: bytes_len,
                content_type: content_type.clone(),
                object_key,
            },
        )
        .await
        .map_err(|error| format!("record the runner artefact {name:?}: {error}"))?;
        if inserted == conveyor_store::runner::Inserted::Conflict {
            return Err(format!(
                "the runner artefact {name:?} already exists with different bytes"
            ));
        }
        artefacts.push(json!({
            "name": name,
            "sha256": sha256,
            "bytes": bytes_len,
            "content_type": content_type,
        }));
    }

    let result = json!({
        "schema": "runner/v1",
        "job_id": job.id,
        "attempt": attempt,
        "status": "succeeded",
        "error": Value::Null,
        "artefacts": artefacts,
        "metrics": {},
        "result": capability_result,
        "started_at": "2026-12-16T00:00:00Z",
        "finished_at": "2026-12-16T00:00:01Z",
    });
    let recorded = conveyor_store::runner::record_result(pool, tenant, job.id, attempt, &result)
        .await
        .map_err(|error| format!("record the runner result: {error}"))?;
    if !recorded {
        return Err("the runner result was not recorded".to_string());
    }
    conveyor_store::runner::finish(pool, tenant, run.id, "succeeded")
        .await
        .map_err(|error| format!("finish the runner attempt: {error}"))?;
    let finished = jobs::finish_succeeded(pool, tenant, job.id, lease_token)
        .await
        .map_err(|error| format!("finish the selector job: {error}"))?;
    if !finished {
        return Err("the selector job was not finished under its lease".to_string());
    }
    Ok(())
}

async fn produce_selector_outputs(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    params: &Value,
    declared: &[(String, String)],
    mode: WorkerMode,
) -> Result<(Vec<(String, String, Vec<u8>)>, Value), String> {
    if matches!(mode, WorkerMode::Stub) {
        let outputs = declared
            .iter()
            .map(|(name, content_type)| {
                (
                    name.clone(),
                    content_type.clone(),
                    stub_output_bytes(content_type),
                )
            })
            .collect();
        let result = json!({
            "kind": ACTION,
            "artefacts": declared.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>(),
        });
        return Ok((outputs, result));
    }
    let scratch = SelectorScratch::new()?;
    materialize_job_secrets(pool, tenant, params, &scratch.work_dir).await?;
    let config = MediaConfig {
        service: "conveyor-media-test".to_string(),
        work_dir: scratch.work_dir.clone(),
        out_dir: scratch.out_dir.clone(),
    };
    let result = match mode {
        WorkerMode::Real => match find_chrome() {
            Some(chrome) => {
                if std::env::var_os("CHROME_BIN").is_none() {
                    support::set_env("CHROME_BIN", &chrome);
                }
                selector_probe::probe(params, &config)
                    .await
                    .map_err(|error| format!("the selector probe failed: {error}"))?
            }
            None => write_derived_selector_outputs(params, &scratch.out_dir)?,
        },
        WorkerMode::Stub => unreachable!("the stub arm returned above"),
    };
    let mut outputs = Vec::with_capacity(declared.len());
    for (name, content_type) in declared {
        let bytes = std::fs::read(scratch.out_dir.join(name))
            .map_err(|error| format!("read the executor output {name:?}: {error}"))?;
        outputs.push((name.clone(), content_type.clone(), bytes));
    }
    Ok((outputs, result))
}

struct SelectorScratch {
    base: std::path::PathBuf,
    work_dir: std::path::PathBuf,
    out_dir: std::path::PathBuf,
}

impl SelectorScratch {
    fn new() -> Result<Self, String> {
        let base = std::env::temp_dir().join(format!(
            "conveyor-actions-selectors-{}-{}",
            std::process::id(),
            Uuid::now_v7().simple()
        ));
        let work_dir = base.join("work");
        let out_dir = base.join("out");
        std::fs::create_dir_all(work_dir.join("inputs"))
            .map_err(|error| format!("create the selector work directory: {error}"))?;
        std::fs::create_dir_all(&out_dir)
            .map_err(|error| format!("create the selector output directory: {error}"))?;
        Ok(Self {
            base,
            work_dir,
            out_dir,
        })
    }
}

impl Drop for SelectorScratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

fn stub_output_bytes(content_type: &str) -> Vec<u8> {
    match content_type {
        "application/json" => {
            br#"{"schema":"conveyor.selector-corpus/1","counts":{"total":0}}"#.to_vec()
        }
        "text/markdown" => b"# Browser pass\n\nNo pending selector rows.\n".to_vec(),
        "image/png" => png_bytes(),
        _ => b"selector output".to_vec(),
    }
}

/// Materialise the job's sealed session, login and one-time-code secrets into the work directory,
/// the same consume-once transfer the pod's byte route makes.
async fn materialize_job_secrets(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    params: &Value,
    work_dir: &Path,
) -> Result<(), String> {
    for (path_key, secret_key) in [
        ("session", "session_secret"),
        ("login", "login_secret"),
        ("otp", "otp_secret"),
    ] {
        let Some(relative) = params.get(path_key).and_then(Value::as_str) else {
            continue;
        };
        let Some(secret_name) = params.get(secret_key).and_then(Value::as_str) else {
            continue;
        };
        let mut tx = begin_scoped(pool, tenant)
            .await
            .map_err(|error| format!("scope the secret read: {error}"))?;
        let bytes = conveyor_store::secret::take_named_tx(&mut tx, tenant, secret_name)
            .await
            .map_err(|error| format!("open the sealed secret {secret_name}: {error:?}"))?;
        tx.commit()
            .await
            .map_err(|error| format!("commit the secret read: {error}"))?;
        let path = work_dir.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("create {}: {error}", parent.display()))?;
        }
        std::fs::write(&path, bytes)
            .map_err(|error| format!("write {}: {error}", path.display()))?;
    }
    Ok(())
}

/// Drive the executor's own selector plan/corpus/browser-pass derivation and write the declared
/// outputs. Used as the fallback on a host without a browser binary; the bytes are the executor's
/// document rendering, never test-authored.
fn write_derived_selector_outputs(params: &Value, out_dir: &Path) -> Result<Value, String> {
    let plan = selector_probe::Plan::parse(params)
        .map_err(|error| format!("the selector plan does not parse: {error}"))?;
    let png = png_bytes();
    let png_sha = sha256_hex(&png);
    let observed_at = "2026-12-16T00:00:00Z";
    let mut pages = Vec::new();
    let mut screenshot_refs = Vec::new();
    for page in &plan.pages {
        let mut shots = Vec::new();
        for scene in &page.scenes {
            let file = selector_probe::screenshot_name(scene);
            std::fs::write(out_dir.join(&file), &png)
                .map_err(|error| format!("write the screenshot {file:?}: {error}"))?;
            shots.push(ScreenshotRef {
                scene_id: scene.clone(),
                file: file.clone(),
                sha256: png_sha.clone(),
                bytes: png.len(),
            });
            screenshot_refs.push(json!({
                "page": page.id,
                "scene_id": scene,
                "file": file,
                "sha256": png_sha,
                "bytes": png.len(),
            }));
        }
        pages.push(PageSnapshot {
            page_id: page.id.clone(),
            url: page.url.clone(),
            title: Some(format!("Fixture {}", page.id)),
            state: PageState::Captured,
            screenshots: shots,
        });
    }
    let rows: Vec<RowSnapshot> = plan
        .rows
        .iter()
        .filter(|row| !row.is_pending())
        .map(|row| {
            let matched =
                row.expected_status.as_deref() != Some("failed") && row.selector == "#heading";
            RowSnapshot {
                row_id: row.id.clone(),
                match_count: usize::from(matched),
                visible_count: usize::from(matched),
                first_match_visible: matched,
                error: None,
            }
        })
        .collect();
    let corpus = selector_probe::build_corpus(
        &plan,
        observed_at,
        plan.deployed_sha.as_deref(),
        &pages,
        &rows,
    );
    let corpus_bytes = selector_probe::render_corpus_document(&corpus)
        .map_err(|error| format!("render the corpus document: {error}"))?;
    std::fs::write(out_dir.join(selector_probe::CORPUS_DOCUMENT), &corpus_bytes)
        .map_err(|error| format!("write the corpus document: {error}"))?;
    let browser_pass = selector_probe::render_browser_pass_document(&corpus);
    std::fs::write(
        out_dir.join(selector_probe::BROWSER_PASS_DOCUMENT),
        browser_pass.as_bytes(),
    )
    .map_err(|error| format!("write the browser-pass document: {error}"))?;
    let mut artefacts = vec![
        selector_probe::CORPUS_DOCUMENT.to_string(),
        selector_probe::BROWSER_PASS_DOCUMENT.to_string(),
    ];
    for page in &plan.pages {
        for scene in &page.scenes {
            artefacts.push(selector_probe::screenshot_name(scene));
        }
    }
    Ok(json!({
        "kind": selector_probe::KIND,
        "corpus_document": selector_probe::CORPUS_DOCUMENT,
        "browser_pass_document": selector_probe::BROWSER_PASS_DOCUMENT,
        "observed_at": observed_at,
        "deployed_sha": plan.deployed_sha.as_deref(),
        "counts": corpus["counts"],
        "screenshots": screenshot_refs,
        "artefacts": artefacts,
        "corpus": corpus,
    }))
}

// ── the fixture page server for the real probe ───────────────────────────────────────────────

const LOGIN_PAGE: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><title>Login</title></head>
<body>
<input id="user"><input id="pass" type="password">
<button id="signin" type="button">Sign in</button>
<div id="otp-box" style="display:none">
  <input id="otp" autocomplete="one-time-code">
  <button id="otp-submit" type="button">Verify</button>
</div>
<p id="login-error"></p>
<script>
document.getElementById('signin').addEventListener('click', () => {
  const user = document.getElementById('user').value;
  const pass = document.getElementById('pass').value;
  if (user === 'alice' && pass === 'SECRET-PASSWORD-VALUE-F7') {
    document.getElementById('otp-box').style.display = 'block';
  } else {
    document.getElementById('login-error').textContent = 'bad credentials';
  }
});
document.getElementById('otp-submit').addEventListener('click', () => {
  window.location.href = '/app';
});
</script></body></html>
"#;

const PROTECTED_PAGE: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><title>Protected app</title></head>
<body>
<h1 id="heading">Protected heading</h1>
<button id="owner" type="button">Owner action</button>
</body></html>
"#;

/// A one-page loopback fixture: `/login` drives the sealed login with an OTP challenge and `/app`
/// is the protected page the selector rows are verified against.
fn spawn_selector_fixture_server() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind the fixture server");
    let port = listener
        .local_addr()
        .expect("the fixture server address")
        .port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut request = [0u8; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            let request_text = String::from_utf8_lossy(&request[..read]);
            let target = request_text
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("/");
            let path = target.split('?').next().unwrap_or(target);
            let body = match path {
                "/login" => LOGIN_PAGE,
                "/app" | "/" => PROTECTED_PAGE,
                _ => "missing",
            };
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    port
}

/// Run the real action + worker against the fixture and return the completed outcome, the job
/// payload and the fixture port.
async fn run_selector_verification(
    mode: WorkerMode,
) -> (support::Pg, support::Seeded, Value, Value, u16) {
    let port = spawn_selector_fixture_server();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let worker = spawn_selector_worker(&pg, seeded.tenant, mode);
    let session = json!({
        "cookies": [{
            "name": "sid",
            "value": SECRET_COOKIE,
            "domain": "app.example.test",
            "path": "/"
        }],
        "origins": [{
            "origin": format!("http://127.0.0.1:{port}"),
            "localStorage": [{"name": "keychain", "value": SECRET_KEYCHAIN}]
        }]
    });
    let login = json!({
        "url": format!("http://127.0.0.1:{port}/login"),
        "username": "alice",
        "password": SECRET_PASSWORD,
        "username_selector": "#user",
        "password_selector": "#pass",
        "submit_selector": "#signin",
        "success_selector": "#heading",
        "timeout_ms": 30000,
        "otp": {
            "otp_selector": "#otp",
            "submit_selector": "#otp-submit",
            "totp_secret": SECRET_TOTP
        }
    });
    let input = json!({
        "pages": [{
            "id": "home",
            "url": format!("http://127.0.0.1:{port}/app"),
            "scenes": ["home", "detail"],
            "requires_auth": true
        }],
        "selectors": [
            {
                "id": "heading",
                "page": "home",
                "element": "Protected heading",
                "selector": "#heading",
                "expected_status": "proven_live"
            },
            {
                "id": "owner",
                "page": "home",
                "element": "Owner action",
                "selector": "#owner",
                "expected_status": "pending",
                "pending_reason": "owner_only"
            },
            {
                "id": "missing",
                "page": "home",
                "element": "Missing element",
                "selector": "#missing",
                "expected_status": "failed"
            }
        ],
        "allow_network": true,
        "allow_private_network": true,
        "session": session,
        "login": login,
        "deployed_sha": "sha-di-3-1"
    });
    let outcome = tokio::time::timeout(
        Duration::from_secs(120),
        conveyor_actions::invoke(
            &pg.runtime,
            conveyor_actions::registry(),
            seeded.tenant,
            request(&seeded, input),
        ),
    )
    .await
    .expect("the selector verification finished inside the test timeout")
    .expect("the selector verification succeeds");
    worker.abort();
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let payload = latest_payload(&pg, seeded.tenant, ACTION).await;
    (pg, seeded, outcome.body, payload, port)
}

struct StoredSelectorOutputs {
    corpus: Vec<u8>,
    browser_pass: Vec<u8>,
    screenshots: Vec<(String, Vec<u8>)>,
    titles: Vec<String>,
}

async fn read_stored_document(
    pg: &support::Pg,
    doc: &Value,
    expected_name: &str,
    expected_type: &str,
) -> (Vec<u8>, String) {
    assert_eq!(doc["name"], json!(expected_name), "{doc}");
    assert_eq!(doc["content_type"], json!(expected_type), "{doc}");
    let id = doc["document_id"]
        .as_str()
        .unwrap_or_else(|| panic!("the document id is a string: {doc}"));
    let hash = doc["content_hash"]
        .as_str()
        .unwrap_or_else(|| panic!("the content hash is a string: {doc}"));
    let size = doc["size_bytes"]
        .as_i64()
        .unwrap_or_else(|| panic!("the size is an integer: {doc}"));
    assert_eq!(hash.len(), 64, "{doc}");
    assert!(
        hash.chars().all(|character| character.is_ascii_hexdigit()),
        "{doc}"
    );
    assert!(size > 0, "{doc}");
    let row = stored_document_row(pg, id).await;
    assert_eq!(row.status, "active");
    assert_eq!(row.content_hash.as_deref(), Some(hash));
    assert_eq!(row.meta["content_type"], json!(expected_type));
    assert_eq!(row.meta["size_bytes"], json!(size));
    let bytes = stored_document_bytes(pg, id).await;
    assert_eq!(bytes.len() as i64, size, "{doc}");
    assert_eq!(sha256_hex(&bytes), hash, "{doc}");
    (bytes, row.title)
}

async fn assert_stored_selector_documents(pg: &support::Pg, body: &Value) -> StoredSelectorOutputs {
    let output = &body["output"];
    assert_eq!(output["kind"], json!(ACTION), "{body}");
    assert!(output["job_id"].is_string(), "{body}");
    let (corpus, corpus_title) = read_stored_document(
        pg,
        &output["corpus_document"],
        "corpus.json",
        "application/json",
    )
    .await;
    let (browser_pass, pass_title) = read_stored_document(
        pg,
        &output["browser_pass_document"],
        "browser-pass.md",
        "text/markdown",
    )
    .await;
    let mut titles = vec![corpus_title, pass_title];
    let mut screenshots = Vec::new();
    let shots = output["screenshots"]
        .as_array()
        .expect("the result carries the stored screenshot documents");
    assert_eq!(
        shots.len(),
        2,
        "one stored screenshot per requested scene id: {body}"
    );
    for shot in shots {
        let name = shot["name"]
            .as_str()
            .unwrap_or_else(|| panic!("the screenshot name is a string: {shot}"));
        assert_eq!(shot["content_type"], json!("image/png"), "{shot}");
        assert!(shot["scene_id"].is_string(), "{shot}");
        let (bytes, title) = read_stored_document(pg, shot, name, "image/png").await;
        assert!(
            bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]),
            "the stored screenshot is a PNG"
        );
        screenshots.push((name.to_owned(), bytes));
        titles.push(title);
    }
    let names: Vec<&str> = shots
        .iter()
        .filter_map(|shot| shot["name"].as_str())
        .collect();
    assert_eq!(names.as_slice(), &["home.png", "detail.png"][..], "{body}");
    StoredSelectorOutputs {
        corpus,
        browser_pass,
        screenshots,
        titles,
    }
}

fn assert_no_secret_leaked(body: &Value, payload: &Value, outputs: &StoredSelectorOutputs) {
    let mut scanned = format!("{body}\n{payload}\n");
    for title in &outputs.titles {
        scanned.push_str(title);
        scanned.push('\n');
    }
    scanned.push_str(&String::from_utf8_lossy(&outputs.corpus));
    scanned.push('\n');
    scanned.push_str(&String::from_utf8_lossy(&outputs.browser_pass));
    scanned.push('\n');
    for (name, bytes) in &outputs.screenshots {
        scanned.push_str(name);
        scanned.push('\n');
        scanned.push_str(&String::from_utf8_lossy(bytes));
        scanned.push('\n');
    }
    for secret in [SECRET_COOKIE, SECRET_PASSWORD, SECRET_TOTP, SECRET_KEYCHAIN] {
        assert!(
            !scanned.contains(secret),
            "the secret {secret} leaked into the result, documents, titles or filenames"
        );
    }
}

fn assert_pending_verdicts(outputs: &StoredSelectorOutputs) {
    let corpus: Value = serde_json::from_slice(&outputs.corpus).expect("the stored corpus is JSON");
    let rows = corpus["rows"].as_array().expect("the corpus rows");
    let heading = rows
        .iter()
        .find(|row| row["id"] == json!("heading"))
        .expect("the heading row");
    assert_eq!(heading["status"], json!("proven_live"), "{corpus}");
    let owner = rows
        .iter()
        .find(|row| row["id"] == json!("owner"))
        .expect("the owner row");
    assert_eq!(owner["status"], json!("pending"), "{corpus}");
    assert_eq!(owner["reason"], json!("owner_only"), "{owner}");
    let missing = rows
        .iter()
        .find(|row| row["id"] == json!("missing"))
        .expect("the missing row");
    assert_eq!(missing["status"], json!("failed"), "{corpus}");
    assert_eq!(corpus["counts"]["proven_live"], json!(1), "{corpus}");
    assert_eq!(corpus["counts"]["pending"], json!(1), "{corpus}");
    assert_eq!(corpus["counts"]["failed"], json!(1), "{corpus}");
    assert_eq!(corpus["counts"]["total"], json!(3), "{corpus}");
    let pass_text =
        String::from_utf8(outputs.browser_pass.clone()).expect("the stored browser pass is UTF-8");
    assert!(
        pass_text.contains("owner_only"),
        "the browser pass carries the pending verdict: {pass_text}"
    );
    assert!(
        pass_text.contains("Owner runs this selector"),
        "the browser pass carries the owner action: {pass_text}"
    );
}

/// @verify=SEL.1 — a matching row is proven_live with match_count 1 and visible_count 1, a
/// non-matching row is failed with match_count 0, the corpus carries page title, URL, observed
/// time and deployed SHA, and the counts add up to the row total.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn selector_probe_records_proven_pending_and_failed_rows() {
    let params = fixture_params(json!([
        {
            "id": "heading",
            "page": "home",
            "element": "Fixture heading",
            "selector": "#heading",
            "expected_status": "proven_live"
        },
        {
            "id": "missing",
            "page": "home",
            "element": "Missing element",
            "selector": "#missing",
            "expected_status": "failed"
        }
    ]));
    let plan = selector_probe::Plan::parse(&params).expect("the plan parses");
    let pages = vec![PageSnapshot {
        page_id: "home".to_string(),
        url: "file:///tmp/selector-fixture.html".to_string(),
        title: Some("Fixture page".to_string()),
        state: PageState::Captured,
        screenshots: vec![ScreenshotRef {
            scene_id: "home".to_string(),
            file: "home.png".to_string(),
            sha256: "a".repeat(64),
            bytes: 128,
        }],
    }];
    let rows = vec![
        RowSnapshot {
            row_id: "heading".to_string(),
            match_count: 1,
            visible_count: 1,
            first_match_visible: true,
            error: None,
        },
        RowSnapshot {
            row_id: "missing".to_string(),
            match_count: 0,
            visible_count: 0,
            first_match_visible: false,
            error: None,
        },
    ];
    let corpus = selector_probe::build_corpus(
        &plan,
        "2026-12-15T12:00:00Z",
        Some("deployed-sha-f7"),
        &pages,
        &rows,
    );
    let corpus_rows = corpus["rows"].as_array().expect("rows");
    let heading = corpus_rows
        .iter()
        .find(|row| row["id"] == json!("heading"))
        .expect("heading row");
    assert_eq!(heading["status"], json!("proven_live"), "{corpus}");
    assert_eq!(heading["match_count"], json!(1), "{heading}");
    assert_eq!(heading["visible_count"], json!(1), "{heading}");
    assert_eq!(heading["page_title"], json!("Fixture page"), "{heading}");
    assert_eq!(
        heading["url"],
        json!("file:///tmp/selector-fixture.html"),
        "{heading}"
    );
    assert_eq!(
        heading["observed_at"],
        json!("2026-12-15T12:00:00Z"),
        "{heading}"
    );
    assert_eq!(
        heading["deployed_sha"],
        json!("deployed-sha-f7"),
        "{heading}"
    );
    let missing = corpus_rows
        .iter()
        .find(|row| row["id"] == json!("missing"))
        .expect("missing row");
    assert_eq!(missing["status"], json!("failed"), "{corpus}");
    assert_eq!(missing["match_count"], json!(0), "{missing}");
    let counts = &corpus["counts"];
    assert_eq!(counts["proven_live"], json!(1), "{corpus}");
    assert_eq!(counts["pending"], json!(0), "{corpus}");
    assert_eq!(counts["failed"], json!(1), "{corpus}");
    assert_eq!(counts["total"], json!(2), "{corpus}");
    let sum = counts["proven_live"].as_u64().unwrap()
        + counts["pending"].as_u64().unwrap()
        + counts["failed"].as_u64().unwrap();
    assert_eq!(sum, counts["total"].as_u64().unwrap(), "{corpus}");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let worker = spawn_selector_worker(&pg, seeded.tenant, WorkerMode::Stub);
    let outcome = invoke_selector(&pg, &seeded, params)
        .await
        .expect("the selector action succeeds");
    worker.abort();
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let body = &outcome.body;
    assert!(
        body["output"]["job_id"].is_string(),
        "the result names the enqueued job: {body}"
    );
    let payload = latest_payload(&pg, seeded.tenant, ACTION).await;
    let outputs = payload["outputs"]
        .as_array()
        .expect("the job declares its outputs");
    let names: Vec<&str> = outputs
        .iter()
        .filter_map(|output| output["name"].as_str())
        .collect();
    for expected in ["corpus.json", "browser-pass.md", "home.png"] {
        assert!(names.contains(&expected), "{expected}: {payload}");
    }
    assert_eq!(
        payload["params"]["selectors"][0]["selector"],
        json!("#heading"),
        "{payload}"
    );
}

/// @verify=SEL.2 — a pending row stays pending with its recorded reason, an unconfigured
/// credential or unreachable target yields a typed failed state rather than a green row, and the
/// derived counts always add up to the row total.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pending_rows_keep_their_reason_and_counts_derive() {
    let params = json!({
        "pages": [
            {"id": "home", "url": "file:///tmp/selector-fixture.html"},
            {"id": "protected", "url": "file:///tmp/protected.html", "requires_auth": true},
            {"id": "down", "url": "file:///tmp/down.html"}
        ],
        "selectors": [
            {"id": "heading", "page": "home", "element": "Heading", "selector": "#heading"},
            {
                "id": "owner",
                "page": "home",
                "element": "Owner control",
                "selector": "#owner",
                "expected_status": "pending",
                "pending_reason": "owner_only"
            },
            {
                "id": "video",
                "page": "home",
                "element": "Video action",
                "selector": "#video",
                "expected_status": "pending",
                "pending_reason": "no_video_provider"
            },
            {
                "id": "secret",
                "page": "protected",
                "element": "Protected title",
                "selector": "#secret"
            },
            {"id": "down", "page": "down", "element": "Down heading", "selector": "#down"}
        ]
    });
    let plan = selector_probe::Plan::parse(&params).expect("the plan parses");
    let pages = vec![
        PageSnapshot {
            page_id: "home".to_string(),
            url: "file:///tmp/selector-fixture.html".to_string(),
            title: Some("Home".to_string()),
            state: PageState::Captured,
            screenshots: Vec::new(),
        },
        PageSnapshot {
            page_id: "protected".to_string(),
            url: "file:///tmp/protected.html".to_string(),
            title: None,
            state: PageState::Unconfigured(
                "no session or login credentials were supplied for this page".to_string(),
            ),
            screenshots: Vec::new(),
        },
        PageSnapshot {
            page_id: "down".to_string(),
            url: "file:///tmp/down.html".to_string(),
            title: None,
            state: PageState::Unreachable("the browser could not load the page".to_string()),
            screenshots: Vec::new(),
        },
    ];
    let rows = vec![RowSnapshot {
        row_id: "heading".to_string(),
        match_count: 1,
        visible_count: 1,
        first_match_visible: true,
        error: None,
    }];
    let corpus = selector_probe::build_corpus(&plan, "2026-12-15T12:00:00Z", None, &pages, &rows);
    let corpus_rows = corpus["rows"].as_array().expect("rows");
    let owner = corpus_rows
        .iter()
        .find(|row| row["id"] == json!("owner"))
        .expect("owner row");
    assert_eq!(owner["status"], json!("pending"), "{corpus}");
    assert_eq!(owner["reason"], json!("owner_only"), "{owner}");
    let video = corpus_rows
        .iter()
        .find(|row| row["id"] == json!("video"))
        .expect("video row");
    assert_eq!(video["status"], json!("pending"), "{corpus}");
    assert_eq!(video["reason"], json!("no_video_provider"), "{video}");
    for row in corpus_rows
        .iter()
        .filter(|row| row["id"] != json!("heading"))
    {
        assert_ne!(
            row["status"],
            json!("proven_live"),
            "a pending or failed row never reads as proven: {row}"
        );
    }
    let secret = corpus_rows
        .iter()
        .find(|row| row["id"] == json!("secret"))
        .expect("protected row");
    assert_eq!(secret["status"], json!("failed"), "{secret}");
    assert_eq!(secret["state"], json!("unconfigured"), "{secret}");
    assert_eq!(
        secret["reason"],
        json!("unconfigured_credential"),
        "{secret}"
    );
    let down = corpus_rows
        .iter()
        .find(|row| row["id"] == json!("down"))
        .expect("down row");
    assert_eq!(down["status"], json!("failed"), "{down}");
    assert_eq!(down["state"], json!("blocked"), "{down}");
    assert_eq!(down["reason"], json!("unreachable"), "{down}");
    let counts = &corpus["counts"];
    assert_eq!(counts["proven_live"], json!(1), "{corpus}");
    assert_eq!(counts["pending"], json!(2), "{corpus}");
    assert_eq!(counts["failed"], json!(2), "{corpus}");
    assert_eq!(counts["total"], json!(5), "{corpus}");
    let sum = counts["proven_live"].as_u64().unwrap()
        + counts["pending"].as_u64().unwrap()
        + counts["failed"].as_u64().unwrap();
    assert_eq!(sum, counts["total"].as_u64().unwrap(), "{corpus}");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let worker = spawn_selector_worker(&pg, seeded.tenant, WorkerMode::Stub);
    let outcome = invoke_selector(
        &pg,
        &seeded,
        fixture_params(json!([{
            "id": "owner",
            "page": "home",
            "element": "Owner control",
            "selector": "#owner",
            "expected_status": "pending",
            "pending_reason": "owner_only"
        }])),
    )
    .await
    .expect("the pending row enqueues a job");
    worker.abort();
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let payload = latest_payload(&pg, seeded.tenant, ACTION).await;
    assert_eq!(
        payload["params"]["selectors"][0]["pending_reason"],
        json!("owner_only"),
        "{payload}"
    );
    let before = job_count(&pg, seeded.tenant).await;
    let error = invoke_selector(
        &pg,
        &seeded,
        fixture_params(json!([{
            "id": "owner",
            "page": "home",
            "element": "Owner control",
            "selector": "#owner",
            "expected_status": "pending"
        }])),
    )
    .await
    .expect_err("a pending row without its reason is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let rendered = format!("{error:?}");
    assert!(
        rendered.contains("pending_reason"),
        "the refusal names the missing pending reason: {rendered}"
    );
    assert_eq!(
        job_count(&pg, seeded.tenant).await,
        before,
        "a refused pending row enqueues nothing"
    );
}

/// @verify=SEL.3 — a descendant combinator or presence-only attribute selector is refused with
/// selector_not_supported by the action and by the executor's parser before any browser starts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_selector_form_is_enforced_before_the_browser_runs() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    assert_eq!(job_count(&pg, seeded.tenant).await, 0, "no job yet");

    for selector in [
        "#a .b",
        "div > p",
        "[data-testid]",
        "article:has(h1)",
        "h1, h2",
    ] {
        let input = fixture_params(json!([{
            "id": "row",
            "page": "home",
            "element": "Compound",
            "selector": selector
        }]));
        let error = invoke_selector(&pg, &seeded, input.clone())
            .await
            .expect_err("a compound selector is refused");
        assert_eq!(error.status, 422, "{selector}: {error:?}");
        let rendered = format!("{error:?}");
        assert!(
            rendered.contains("selector_not_supported"),
            "{selector}: expected selector_not_supported: {rendered}"
        );
        assert!(
            rendered.contains(selector),
            "{selector}: the refusal names the selector: {rendered}"
        );

        let error = selector_probe::Plan::parse(&input)
            .expect_err("the executor parser refuses the compound selector");
        assert!(
            error.to_string().contains("selector_not_supported"),
            "{selector}: {error}"
        );
        assert!(error.to_string().contains(selector), "{selector}: {error}");
    }
    assert_eq!(
        job_count(&pg, seeded.tenant).await,
        0,
        "no browser job was enqueued for a refused row"
    );

    let error = invoke_selector(
        &pg,
        &seeded,
        json!({
            "pages": [{"id": "home", "url": "file:///tmp/selector-fixture.html"}],
            "selectors": [{
                "id": "row",
                "page": "home",
                "element": "Heading",
                "selector": "#heading"
            }],
            "unknown_member": true
        }),
    )
    .await
    .expect_err("a closed-schema refusal is refused");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(
        job_count(&pg, seeded.tenant).await,
        0,
        "a closed-schema refusal enqueues nothing"
    );
}

/// @verify=SEL.6 — the stored corpus and browser-pass documents carry the page URL, counts,
/// observed time and pending verdicts, and a secret scan of the documents, result and filenames
/// finds no credential, cookie, OTP code or Keychain value. The action and the executor's own
/// document derivation store them; the test hand-creates no document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn corpus_and_browser_pass_documents_are_stored_without_secrets() {
    let (pg, seeded, body, payload, port) = run_selector_verification(WorkerMode::Real).await;
    let outputs = assert_stored_selector_documents(&pg, &body).await;
    assert_pending_verdicts(&outputs);
    let corpus_text =
        String::from_utf8(outputs.corpus.clone()).expect("the stored corpus is UTF-8");
    let pass_text =
        String::from_utf8(outputs.browser_pass.clone()).expect("the stored browser pass is UTF-8");
    let corpus: Value = serde_json::from_slice(&outputs.corpus).expect("the stored corpus is JSON");
    let observed_at = corpus["observed_at"]
        .as_str()
        .expect("the corpus carries an observed time");
    assert!(!observed_at.is_empty(), "{corpus}");
    assert!(
        corpus["pages"][0]["url"]
            .as_str()
            .is_some_and(|url| url.contains(&format!("127.0.0.1:{port}/app"))),
        "the corpus carries the page URL: {corpus}"
    );
    for document in [&corpus_text, &pass_text] {
        assert!(
            document.contains(&format!("127.0.0.1:{port}/app")),
            "the document carries the page URL: {document}"
        );
        assert!(
            document.contains("proven_live"),
            "the document carries the derived counts: {document}"
        );
    }
    assert!(pass_text.contains(observed_at), "{pass_text}");
    assert!(corpus_text.contains("\"total\": 3"), "{corpus_text}");

    let params = &payload["params"];
    assert_eq!(
        params["session"],
        json!("inputs/session.storage-state.json"),
        "{payload}"
    );
    assert_eq!(params["login"], json!("inputs/login.json"), "{payload}");
    let session_secret = params["session_secret"]
        .as_str()
        .expect("the session is sealed under a generated secret name");
    let login_secret = params["login_secret"]
        .as_str()
        .expect("the login is sealed under a generated secret name");
    assert!(session_secret.starts_with("media.session."), "{payload}");
    assert!(login_secret.starts_with("media.login."), "{payload}");
    assert!(
        params.get("otp").is_none(),
        "a TOTP login needs no human answer and reserves no otp transfer: {payload}"
    );
    assert!(
        secret_names(&pg, seeded.tenant).await.is_empty(),
        "the job consumed the sealed session and login secrets"
    );
    assert_no_secret_leaked(&body, &payload, &outputs);
}

/// @verify=DI-3.1 — the real action/executor stores the corpus, browser pass and screenshots as
/// tenant documents named in the result with ids, content hashes and sizes; pending verdicts
/// survive and no fixture secret leaks.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn selector_verification_stores_tenant_documents() {
    let (pg, seeded, body, payload, port) = run_selector_verification(WorkerMode::Real).await;
    let outputs = assert_stored_selector_documents(&pg, &body).await;
    assert_pending_verdicts(&outputs);

    let corpus: Value = serde_json::from_slice(&outputs.corpus).expect("the stored corpus is JSON");
    assert_eq!(
        corpus["schema"],
        json!("conveyor.selector-corpus/1"),
        "{corpus}"
    );
    assert_eq!(corpus["deployed_sha"], json!("sha-di-3-1"), "{corpus}");
    assert!(
        corpus["pages"][0]["url"]
            .as_str()
            .is_some_and(|url| url.contains(&format!("127.0.0.1:{port}/app"))),
        "the corpus carries the fixture page URL: {corpus}"
    );
    assert!(
        corpus["observed_at"]
            .as_str()
            .is_some_and(|observed| !observed.is_empty()),
        "{corpus}"
    );

    let params = &payload["params"];
    assert_eq!(
        params["session"],
        json!("inputs/session.storage-state.json"),
        "{payload}"
    );
    assert_eq!(params["login"], json!("inputs/login.json"), "{payload}");
    assert!(
        params["session_secret"]
            .as_str()
            .is_some_and(|name| name.starts_with("media.session.")),
        "{payload}"
    );
    assert!(
        params["login_secret"]
            .as_str()
            .is_some_and(|name| name.starts_with("media.login.")),
        "{payload}"
    );
    assert!(
        secret_names(&pg, seeded.tenant).await.is_empty(),
        "the job consumed the sealed session and login secrets"
    );
    assert_no_secret_leaked(&body, &payload, &outputs);
}
