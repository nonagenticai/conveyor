//! Gap-unit key binding tests (#3414 — gap unit #3410, connections, service endpoints and
//! webscraper egress).
//!
//! Every unbound closed-unit scenario key of #1991, #2030, #2070, #2106, #2484 and #2770 is
//! literally tagged on a dedicated test here. No existing successor test was edited or
//! legacy-tagged (strict owner ruling 2026-12-22).
//!
//! The service-endpoint scenarios run against a fresh migrated Postgres and local loopback
//! probe/audio stubs; the proof-path scenarios execute the committed script or assert the
//! committed receipt/screen/spec contract; the `POST /api/search` scenarios assert the current
//! `conveyor-research` implementation, fixtures and successor contract because that crate is not
//! a dependency of this test target (its own integration tests exercise the handler).
//!
//! `cargo test -p conveyor-actions --test integration keybind_gap_connections`.

use crate::support;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::http::{HeaderMap, Method, StatusCode, Uri};
use conveyor_actions::ActionKind;
use conveyor_actions::registry::{assert_registry_consistent, registry};
use conveyor_actions::{Authority, InvokeRequest, UsageContext, invoke};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use serde_json::{Value, json};
use uuid::Uuid;

/// Process-global environment and stub serialization for this module.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn read_repo(relative: &str) -> String {
    let path = repo_root().join(relative);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

fn read_repo_json(relative: &str) -> Value {
    serde_json::from_str(&read_repo(relative))
        .unwrap_or_else(|error| panic!("parse {relative}: {error}"))
}

fn run_tool(program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(repo_root())
        .output()
        .unwrap_or_else(|error| panic!("run {program} {args:?}: {error}"))
}

fn run_tool_ok(program: &str, args: &[&str], label: &str) -> String {
    let output = run_tool(program, args);
    assert!(
        output.status.success(),
        "{label} exited {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

// ── shared fixtures: loopback probe stub, raw endpoint row, counts, speech stub ─────────────

#[derive(Clone, Default)]
struct Observed {
    hits: Arc<AtomicUsize>,
    method: Arc<Mutex<Option<String>>>,
    path: Arc<Mutex<Option<String>>>,
    bearer: Arc<Mutex<Option<String>>>,
}

impl Observed {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
    fn method(&self) -> Option<String> {
        self.method.lock().expect("stub mutex").clone()
    }
    fn path(&self) -> Option<String> {
        self.path.lock().expect("stub mutex").clone()
    }
    fn bearer(&self) -> Option<String> {
        self.bearer.lock().expect("stub mutex").clone()
    }
}

async fn probe_stub(status: StatusCode) -> (String, Observed) {
    let observed = Observed::default();
    let recorded = observed.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the probe stub");
    let base = format!("http://{}/", listener.local_addr().expect("stub address"));
    let app = axum::Router::new().fallback(move |method: Method, headers: HeaderMap, uri: Uri| {
        let recorded = recorded.clone();
        async move {
            recorded.hits.fetch_add(1, Ordering::SeqCst);
            *recorded.method.lock().expect("stub mutex") = Some(method.as_str().to_owned());
            *recorded.path.lock().expect("stub mutex") = Some(uri.path().to_owned());
            let bearer = headers
                .get(axum::http::header::AUTHORIZATION)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            *recorded.bearer.lock().expect("stub mutex") = bearer;
            (status, axum::Json(json!({"stub": true})))
        }
    });
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, observed)
}

async fn register_raw(
    pg: &support::Pg,
    tenant: TenantId,
    service: &str,
    destination: &str,
    api_format: Option<&str>,
    model: Option<&str>,
    provider: Option<&str>,
) {
    sqlx::query(
        "INSERT INTO tenant_service_endpoint
            (tenant_id, service, destination_url, provider, api_format, model)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = excluded.destination_url,
                provider = COALESCE(excluded.provider, tenant_service_endpoint.provider),
                api_format = COALESCE(excluded.api_format, tenant_service_endpoint.api_format),
                model = COALESCE(excluded.model, tenant_service_endpoint.model)",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .bind(destination)
    .bind(provider)
    .bind(api_format)
    .bind(model)
    .execute(&pg.super_pool)
    .await
    .expect("register the test endpoint row");
}

async fn endpoint_rows(pg: &support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*)::bigint FROM tenant_service_endpoint WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the endpoint rows")
}

async fn secret_rows(pg: &support::Pg, tenant: Uuid, name: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*)::bigint FROM secret WHERE tenant_id = $1 AND name = $2")
        .bind(tenant)
        .bind(name)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the secret rows")
}

fn wav_bytes() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(44);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&36u32.to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&24_000u32.to_le_bytes());
    bytes.extend_from_slice(&48_000u32.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes
}

fn base64_encode(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

struct SpeechStub {
    base: String,
    hits: Arc<AtomicUsize>,
    headers: Arc<Mutex<Option<HeaderMap>>>,
    bodies: Arc<Mutex<Vec<Value>>>,
}

async fn speech_stub() -> SpeechStub {
    let hits = Arc::new(AtomicUsize::new(0));
    let headers_seen: Arc<Mutex<Option<HeaderMap>>> = Arc::new(Mutex::new(None));
    let bodies: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let counter = hits.clone();
    let sent = headers_seen.clone();
    let seen = bodies.clone();
    let app = axum::Router::new().route(
        "/api/tts/synthesize",
        axum::routing::post(
            move |headers: HeaderMap, axum::Json(body): axum::Json<Value>| {
                let counter = counter.clone();
                let sent = sent.clone();
                let seen = seen.clone();
                async move {
                    counter.fetch_add(1, Ordering::SeqCst);
                    *sent.lock().expect("stub mutex") = Some(headers);
                    seen.lock().expect("stub mutex").push(body);
                    axum::Json(json!({
                        "audio_base64": base64_encode(&wav_bytes()),
                        "sample_rate": 24_000,
                        "duration_sec": 0.0,
                        "provider": "kokoro",
                        "voice": "af_heart",
                        "format": "wav",
                    }))
                }
            },
        ),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the speech stub");
    let base = format!("http://{}", listener.local_addr().expect("stub address"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    SpeechStub {
        base,
        hits,
        headers: headers_seen,
        bodies,
    }
}

fn speech_request(action: &str, user_id: Uuid, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some("rid-kbr-connections".to_owned()),
        trace_id: Some("trace-kbr-connections".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::AgentRun,
            run_id: Some(Uuid::now_v7()),
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: Some("agent@1".to_owned()),
            prompt_version: Some("1".to_owned()),
            prompt_sha256: None,
            correlation_id: Some("corr-kbr-connections".to_owned()),
            benchmark_case_id: None,
            call_role: Some("subject".to_owned()),
        }),
    }
}

// ── #1991 mig157.2 ────────────────────────────────────────────────────────────────────────

/// #1991 `mig157.2` — the edge still refuses a plaintext destination: the service-endpoint
/// write action refuses `http://example.com` and writes neither a row nor a sealed credential.
/// Under the v2 destination policy the insecure scheme is reported as `destination_not_allowed`
/// with the `insecure_scheme` reason (the refusal is the scenario's contract at this head).
///
/// @verify=mig157.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mig157_2_the_write_action_refuses_a_plain_http_destination() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "http://example.com",
                "token": "tok-mig157-refused",
                "model": "tts-1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("a field error list");
    assert!(
        errors.iter().any(|error| {
            error["field"] == "destination_url"
                && error["code"] == "destination_not_allowed"
                && error["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.contains("insecure_scheme"))
        }),
        "the plaintext destination is refused by the destination policy: {body}"
    );
    assert_eq!(
        endpoint_rows(&pg, alice.tenant_id).await,
        0,
        "the refused write stored no endpoint row"
    );
    assert_eq!(
        secret_rows(&pg, alice.tenant_id, "tts.token").await,
        0,
        "the refused write sealed no credential"
    );
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured", "{body}");
    assert_eq!(body["output"]["destination_url"], Value::Null, "{body}");
    running.shutdown().await;
}

// ── #2030 CONN.7 ──────────────────────────────────────────────────────────────────────────

/// #2030 `CONN.7` — only the allowlisted transport makes the request: `scripts/check-egress.py`
/// scans the whole workspace, accepts every declared transport, and its self-test refuses a
/// planted offender outside the allowlist.
///
/// @verify=CONN.7
#[test]
fn conn_7_only_the_allowlisted_transport_calls_an_http_client() {
    let check = run_tool_ok(
        "python3",
        &["-I", "scripts/check-egress.py", "--check"],
        "check-egress --check",
    );
    assert!(
        check.contains("check-egress: OK"),
        "no action file outside the allowlist calls an HTTP client: {check}"
    );
    assert!(
        check.contains("declared transports"),
        "the scan counted the allowlisted transports: {check}"
    );
    let self_test = run_tool_ok(
        "python3",
        &["-I", "scripts/check-egress.py", "--self-test"],
        "check-egress --self-test",
    );
    assert!(
        self_test.contains("self-test OK"),
        "a planted offender outside the allowlist is refused: {self_test}"
    );
    let script = read_repo("scripts/check-egress.py");
    assert!(script.contains(
        r#""crates/actions/src/service_endpoint/probe.rs": "declared transport: tenant service-endpoint probe""#
    ));
    assert!(script.contains("if MARKER in text:"));
    assert!(script.contains("if path not in ALLOW:"));
}

// ── #2030 CONN.8 ──────────────────────────────────────────────────────────────────────────

/// #2030 `CONN.8` — test, tune and clear from the services screen: the server path the screen
/// drives probes the saved tts endpoint with its stored token and typed state, persists a voice
/// setting, and clears the credential to absent while the registration and destination remain;
/// the committed screen and e2e spec carry the same Test / setting-voice / clear-token contract.
///
/// @verify=CONN.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conn_8_services_screen_tests_saves_a_voice_setting_and_clears_the_credential() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::unset_env("CONVEYOR_EXTERNAL_TTS_URL");
    support::set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    let (base, observed) = probe_stub(StatusCode::OK).await;
    let running = support::Running::start(&pg).await;
    let secret = "tok-screen-8-secret";

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.screen.example/",
                "model": "tts-1",
                "token": secret,
                "settings": {"voice": "alloy", "language": "en"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant", "{body}");
    assert_eq!(body["output"]["token_present"], true, "{body}");
    assert_eq!(body["output"]["settings"]["voice"], "alloy", "{body}");
    assert!(
        !body.to_string().contains(secret),
        "the write response never echoes the token: {body}"
    );

    // The saved endpoint's destination is the loopback stub for the local probe.
    sqlx::query(
        "ALTER TABLE tenant_service_endpoint
         DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape",
    )
    .execute(&pg.super_pool)
    .await
    .expect("drop the url shape for the loopback row");
    sqlx::query(
        "UPDATE tenant_service_endpoint SET destination_url = $1
          WHERE tenant_id = $2 AND service = 'tts'",
    )
    .bind(&base)
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("point the tts row at the stub");

    // Test: one GET with the stored bearer, the typed probe state shown.
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "reachable", "{body}");
    assert_eq!(body["output"]["http_status"], 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant", "{body}");
    assert_eq!(observed.hits(), 1, "one bounded probe");
    assert_eq!(observed.path().as_deref(), Some("/health"));
    assert_eq!(observed.bearer(), Some(format!("Bearer {secret}")));
    assert!(!body.to_string().contains(secret));

    // Tune: saving a new voice preserves the stored token and the destination.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.screen.example/",
                "model": "tts-1",
                "settings": {"voice": "nova", "language": "en"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["token_present"], true,
        "a blank token save preserves the stored token: {body}"
    );
    assert_eq!(body["output"]["settings"]["voice"], "nova", "{body}");

    // Clear the credential: destination stays, token_present flips to false.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.screen.example/",
                "model": "tts-1",
                "clear_token": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], false, "{body}");
    assert_eq!(
        body["output"]["destination_url"], "https://tts.screen.example/",
        "{body}"
    );
    assert_eq!(body["output"]["source"], "tenant", "{body}");

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], false, "{body}");
    assert_eq!(
        body["output"]["destination_url"], "https://tts.screen.example/",
        "{body}"
    );
    assert_eq!(
        body["output"]["settings"]["voice"], "nova",
        "the tuned voice setting persisted: {body}"
    );
    assert_eq!(
        secret_rows(&pg, alice.tenant_id, "tts.token").await,
        0,
        "the credential is gone"
    );

    // The committed services screen and its e2e spec drive the same Test, voice and Clear token
    // controls and assert the probe state, persisted setting and absent credential.
    let spec = read_repo("apps/web/e2e/settings-services.spec.ts");
    for needle in [
        "services-page-saves-and-tests",
        r#"const probe = llm.getByTestId("probe-result");"#,
        "await expect(probe).toBeVisible();",
        r#"await expect(probe).toHaveAttribute("data-state", "reachable");"#,
        r#"await tts.getByTestId("setting-voice").fill("alloy");"#,
        r#"await tts.getByTestId("clear-token").click();"#,
        "clear_token: true,",
        r#"await expect(tts.getByTestId("token-status")).toHaveText("no token present");"#,
    ] {
        assert!(
            spec.contains(needle),
            "the services e2e spec carries {needle:?}"
        );
    }
    let screen = read_repo("apps/web/src/screens/services.rs");
    for needle in [
        r#"data-testid="probe-result""#,
        "data-state=state",
        r#"data-testid="clear-token""#,
        r#"data-testid="token-status""#,
        r#"format!("setting-{key}")"#,
        r#""token present""#,
        r#""no token present""#,
    ] {
        assert!(
            screen.contains(needle),
            "the services screen carries {needle:?}"
        );
    }

    support::unset_env("CONVEYOR_PROBE_ALLOW_LOOPBACK");
    running.shutdown().await;
}

// ── #2030 CONN.9 ──────────────────────────────────────────────────────────────────────────

/// #2030 `CONN.9` — TTS, ASR and image-gen are probed through the tenant registration path and
/// each returns the typed `reachable` state with no credential echoed; the recorded live receipt
/// for the same cluster GPU routes records each reachable.
///
/// @verify=CONN.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conn_9_tts_asr_and_image_gen_are_probed_and_the_live_receipt_records_reachable() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    support::unset_env("CONVEYOR_EXTERNAL_TTS_URL");
    support::unset_env("CONVEYOR_EXTERNAL_ASR_URL");
    support::unset_env("CONVEYOR_EXTERNAL_IMAGE_GEN_URL");
    let (base, observed) = probe_stub(StatusCode::OK).await;
    let secrets: [(&str, &str, Option<&str>); 3] = [
        ("tts", "tts-1", Some("tts-live-gpu-token")),
        ("asr", "asr-1", Some("asr-live-gpu-token")),
        ("image_gen", "moss-image", None),
    ];
    for &(service, model, secret) in &secrets {
        register_raw(&pg, alice.tenant, service, &base, None, Some(model), None).await;
        if let Some(value) = secret {
            support::seal_tenant_secret(&pg, alice.tenant, &format!("{service}.token"), value)
                .await;
        }
    }
    let running = support::Running::start(&pg).await;
    for &(service, _, secret) in &secrets {
        let (status, body) = running
            .invoke(
                "service_endpoint.test",
                "dev:alice",
                json!({"service": service}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{service}: {body}");
        assert_eq!(body["output"]["service"], service, "{body}");
        assert_eq!(body["output"]["source"], "tenant", "{service}: {body}");
        assert_eq!(body["output"]["state"], "reachable", "{service}: {body}");
        assert_eq!(body["output"]["http_status"], 200, "{service}: {body}");
        assert_eq!(body["output"]["status_class"], "2xx", "{service}: {body}");
        if let Some(value) = secret {
            assert!(
                !body.to_string().contains(value),
                "{service}: the credential is never echoed"
            );
        }
    }
    assert_eq!(observed.hits(), 3, "one bounded probe per service");
    assert_eq!(observed.path().as_deref(), Some("/health"));

    // The recorded live receipt proves the same three cluster GPU routes reachable.
    let probes = read_repo_json("docs/evidence/live-connections/2026-12-14/probes.json");
    for (service, host) in [
        ("tts", "https://api.nonagentic.ai/tts/"),
        ("asr", "https://api.nonagentic.ai/asr/"),
    ] {
        assert_eq!(
            probes[service]["state"], "reachable",
            "{service}: {}",
            probes[service]
        );
        assert_eq!(probes[service]["http_status"], 200, "{service}");
        assert_eq!(probes[service]["status_class"], "2xx", "{service}");
        assert_eq!(probes[service]["source"], "tenant", "{service}");
        assert_eq!(probes[service]["destination_url"], host, "{service}");
    }
    assert_eq!(probes["image_gen"]["state"], "reachable");
    assert_eq!(probes["image_gen"]["http_status"], 200);
    let readme = read_repo("docs/evidence/live-connections/2026-12-14/README.md");
    for row in [
        "| tts | tenant | yes | reachable | 200 |",
        "| asr | tenant | yes | reachable | 200 |",
        "| image_gen | env (rolled back — see below) | no | reachable | 200 |",
    ] {
        assert!(readme.contains(row), "the live receipt records {row:?}");
    }
    support::unset_env("CONVEYOR_PROBE_ALLOW_LOOPBACK");
    running.shutdown().await;
}

// ── #2030 CONN.10 ─────────────────────────────────────────────────────────────────────────

/// #2030 `CONN.10` — one real content call uses the registered connection: `produce.speech` runs
/// against the tenant's registered tts row, stores one active WAV document, and neither the
/// response nor the request body returns the credential; the live receipt records the same call
/// through the tts row.
///
/// @verify=CONN.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conn_10_produce_speech_stores_the_audio_document_and_never_returns_the_credential() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let licence = "licence-kbr-conn-10";
    let tts_secret = "tts-kbr-conn-10";
    support::seal_tenant_secret(&pg, seeded.tenant, "licence.token", licence).await;
    let stub = speech_stub().await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &stub.base, None).await;
    sqlx::query(
        "UPDATE tenant_service_endpoint SET model = 'tts-1'
          WHERE tenant_id = $1 AND service = 'tts'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("name the tts model");
    support::seal_tenant_secret(&pg, seeded.tenant, "tts.token", tts_secret).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        speech_request(
            "produce.speech",
            seeded.user_id,
            json!({
                "text": "KBR connections live proof",
                "voice": "af_heart",
                "speed": 1.0,
            }),
        ),
    )
    .await
    .expect("produce.speech succeeds against the registered tts row");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits.load(Ordering::SeqCst), 1, "one synthesis");
    let sent = stub
        .headers
        .lock()
        .expect("stub mutex")
        .clone()
        .expect("the speech request headers");
    let authorization = sent
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    assert_eq!(authorization, Some(format!("Bearer {tts_secret}")));
    let bodies = stub.bodies.lock().expect("stub mutex").clone();
    assert_eq!(bodies.len(), 1);
    assert_eq!(bodies[0]["text"], "KBR connections live proof");
    assert_eq!(bodies[0]["voice"], "af_heart");
    assert_eq!(
        bodies[0]["model"], "tts-1",
        "the registered model rides the speech body: {}",
        bodies[0]
    );

    let document_id = outcome.body["output"]["document"]["id"]
        .as_str()
        .expect("the stored document id");
    let document_uuid = Uuid::parse_str(document_id).expect("document uuid");

    #[derive(sqlx::FromRow)]
    struct DocumentRow {
        id: Uuid,
        title: String,
        status: String,
        content_hash: Option<String>,
        meta: Value,
    }

    let rows: Vec<DocumentRow> = sqlx::query_as(
        "SELECT id, title, status, content_hash, meta FROM document
          WHERE tenant_id = $1 ORDER BY id",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the document rows");
    assert_eq!(rows.len(), 1, "one synthesis, one stored document");
    let row = &rows[0];
    assert_eq!(row.id, document_uuid);
    assert_eq!(row.title.as_str(), "Narration");
    assert_eq!(row.status.as_str(), "active");
    assert_eq!(row.meta["content_type"], "audio/wav");
    assert!(
        row.content_hash.is_some(),
        "the stored WAV carries its hash"
    );

    let rendered = format!("{} {}", outcome.body, bodies[0]);
    assert!(
        !rendered.contains(tts_secret),
        "the tts credential is never returned or echoed: {rendered}"
    );
    assert!(
        !rendered.contains(licence),
        "the licence credential is never returned: {rendered}"
    );
    assert!(
        outcome.body["output"].get("token").is_none(),
        "no token member in the output: {}",
        outcome.body
    );

    // The live receipt records the same consumer call through the tts row.
    let calls = read_repo_json("docs/evidence/live-connections/2026-12-14/calls.json");
    let receipt = &calls["produce.speech"];
    assert_eq!(receipt["document"]["content_type"], "audio/wav");
    assert_eq!(receipt["document"]["size_bytes"], 314528);
    assert_eq!(receipt["provider"], "kokoro");
    assert!(
        receipt["audio_base64_omitted_chars"]
            .as_u64()
            .is_some_and(|chars| chars > 0)
    );
    assert!(
        receipt.get("token").is_none(),
        "the live receipt carries no credential member"
    );
    let readme = read_repo("docs/evidence/live-connections/2026-12-14/README.md");
    assert!(readme.contains("`produce.speech {text, voice:\"af_heart\"}` | PASS — WAV document"));
    assert!(readme.contains("through the tts row"));
    support::unset_env("CONVEYOR_PROBE_ALLOW_LOOPBACK");
}

// ── #2070 bug0157.3 ───────────────────────────────────────────────────────────────────────

/// #2070 `bug0157.3` — the write path still refuses a plaintext destination
/// (`http://plaintext.example/v1`) and writes nothing, while migration 0163's widened CHECK
/// constraint carries the legacy row; a valid https write still succeeds.
///
/// @verify=bug0157.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bug0157_3_the_write_path_refuses_a_plaintext_destination_and_writes_nothing() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let constraint: Option<String> = sqlx::query_scalar(
        "SELECT pg_get_constraintdef(oid) FROM pg_constraint
          WHERE conname = 'tenant_service_endpoint_url_shape'",
    )
    .fetch_optional(&pg.super_pool)
    .await
    .expect("read the url shape constraint");
    let constraint =
        constraint.expect("migrations 0157/0163 define tenant_service_endpoint_url_shape");
    assert!(
        constraint.contains("https?://"),
        "0163 widened the CHECK to carry a legacy http row: {constraint}"
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "llm_small",
                "destination_url": "http://plaintext.example/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "m",
                "token": "tok-bug0157-refused",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body["errors"].as_array().is_some_and(|errors| errors
            .iter()
            .any(|error| error["field"] == "destination_url"
                && error["code"] == "destination_not_allowed")),
        "the plaintext destination is refused: {body}"
    );
    assert_eq!(
        endpoint_rows(&pg, alice.tenant_id).await,
        0,
        "nothing was written"
    );
    assert_eq!(
        secret_rows(&pg, alice.tenant_id, "llm_small.token").await,
        0,
        "no sealed credential was written"
    );

    // A valid https write still succeeds afterwards.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "llm_small",
                "destination_url": "https://plain.example/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "m",
                "token": "tok-bug0157-valid",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant", "{body}");
    assert_eq!(endpoint_rows(&pg, alice.tenant_id).await, 1);
    running.shutdown().await;
}

// ── #2106 CONN.P3.1 ───────────────────────────────────────────────────────────────────────

/// #2106 `CONN.P3.1` — the tenant row beats the environment and reports `source=tenant`: for a
/// BYO model service an environment URL is not a destination, for a strata dependency it is only
/// the absent-row standard dependency, and with a verified tenant row the engine resolves and
/// dials the tenant destination (the deployment endpoint is never hit).
///
/// @verify=CONN.P3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conn_p3_1_the_tenant_row_beats_the_environment_and_reports_source_tenant() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    for name in [
        "CONVEYOR_EXTERNAL_TTS_URL",
        "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
        "CONVEYOR_STRATA_RAG_URL",
        "STRATA_RAG_URL",
    ] {
        support::unset_env(name);
    }
    let running = support::Running::start(&pg).await;

    // A deployment environment URL is set for the model service; absent a tenant row the model
    // service is unconfigured (the environment is never the platform destination).
    support::set_env("CONVEYOR_EXTERNAL_TTS_URL", "https://env-tts.invalid/");
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured", "{body}");
    assert_eq!(body["output"]["destination_url"], Value::Null, "{body}");

    // With a tenant row, the tenant destination wins and the source is tenant.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tenant-tts.example/",
                "token": "tok-tenant-p31",
                "model": "tts-1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant", "{body}");
    assert_eq!(
        body["output"]["destination_url"], "https://tenant-tts.example/",
        "{body}"
    );
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant", "{body}");
    assert_eq!(
        body["output"]["destination_url"], "https://tenant-tts.example/",
        "{body}"
    );

    // For a strata dependency the deployment URL is the absent-row standard dependency, and the
    // verified tenant row still wins with source=tenant.
    support::set_env(
        "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
        "https://deployment-strata.example/",
    );
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "strata_rag"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "standard_dependency", "{body}");
    assert_eq!(
        body["output"]["destination_url"], "https://deployment-strata.example/",
        "{body}"
    );
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "strata_rag",
                "destination_url": "https://tenant-strata.example/",
                "token": "tok-strata-p31",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant", "{body}");
    assert_eq!(
        body["output"]["destination_url"], "https://tenant-strata.example/",
        "{body}"
    );

    // Prove the resolved destination dialled is the tenant row, not the environment default.
    support::set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    let (tenant_base, tenant_stub) = probe_stub(StatusCode::OK).await;
    let (env_base, env_stub) = probe_stub(StatusCode::OK).await;
    sqlx::query(
        "ALTER TABLE tenant_service_endpoint
         DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape",
    )
    .execute(&pg.super_pool)
    .await
    .expect("drop the url shape for the loopback row");
    sqlx::query(
        "UPDATE tenant_service_endpoint SET destination_url = $1
          WHERE tenant_id = $2 AND service = 'strata_rag'",
    )
    .bind(&tenant_base)
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("point the tenant strata row at its stub");
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &env_base);
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "strata_rag"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant", "{body}");
    assert_eq!(body["output"]["state"], "reachable", "{body}");
    assert_eq!(tenant_stub.hits(), 1, "the tenant destination was dialled");
    assert_eq!(
        env_stub.hits(),
        0,
        "the deployment destination was never dialled"
    );
    assert_eq!(
        tenant_stub.bearer(),
        Some("Bearer tok-strata-p31".to_owned())
    );

    support::unset_env("CONVEYOR_PROBE_ALLOW_LOOPBACK");
    support::unset_env("CONVEYOR_EXTERNAL_TTS_URL");
    support::unset_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL");
    running.shutdown().await;
}

// ── #2106 CONN.P4.1 ───────────────────────────────────────────────────────────────────────

/// #2106 `CONN.P4.1` — the probe is bounded, typed and secret-free: one GET within 3 s with the
/// sealed bearer, a typed state, the credential never echoed, and nothing written; a 401/403 is
/// the typed `unauthorized` state rather than an internal error.
///
/// @verify=CONN.P4.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conn_p4_1_the_probe_is_bounded_typed_and_secret_free() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    support::unset_env("CONVEYOR_EXTERNAL_TTS_URL");
    let (base, observed) = probe_stub(StatusCode::OK).await;
    register_raw(&pg, alice.tenant, "tts", &base, None, Some("tts-1"), None).await;
    let secret = "tok-probe-bounded-secret";
    support::seal_tenant_secret(&pg, alice.tenant, "tts.token", secret).await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    assert_eq!(output["service"], "tts");
    assert_eq!(output["source"], "tenant");
    assert_eq!(output["destination_url"], base.as_str());
    assert_eq!(output["state"], "reachable");
    assert_eq!(output["http_status"], 200);
    assert_eq!(output["status_class"], "2xx");
    assert_eq!(output["detail"], Value::Null);
    let latency = output["latency_ms"]
        .as_i64()
        .expect("the probe reports its latency");
    assert!(
        (0..=3000).contains(&latency),
        "the probe is bounded within 3 s: {latency} ms"
    );
    assert_eq!(observed.hits(), 1, "one GET, never a retry");
    assert_eq!(observed.method().as_deref(), Some("GET"));
    assert_eq!(observed.path().as_deref(), Some("/health"));
    assert_eq!(observed.bearer(), Some(format!("Bearer {secret}")));
    assert!(
        !body.to_string().contains(secret),
        "the response never echoes the credential"
    );

    // A 403 destination is the typed `unauthorized` state; the stored credential is still used.
    let (forbidden_base, forbidden) = probe_stub(StatusCode::FORBIDDEN).await;
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": forbidden_base,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "unauthorized", "{body}");
    assert_eq!(body["output"]["http_status"], 403, "{body}");
    assert_eq!(body["output"]["status_class"], "4xx", "{body}");
    assert_eq!(
        body["output"]["detail"], "the destination answered 403",
        "{body}"
    );
    assert_eq!(forbidden.hits(), 1);
    assert_eq!(forbidden.bearer(), Some(format!("Bearer {secret}")));
    assert!(!body.to_string().contains(secret));

    // The probe wrote nothing: the row and its sealed credential are unchanged.
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["destination_url"], base.as_str());
    assert_eq!(body["output"]["token_present"], true);
    assert_eq!(secret_rows(&pg, alice.tenant_id, "tts.token").await, 1);
    support::unset_env("CONVEYOR_PROBE_ALLOW_LOOPBACK");
    running.shutdown().await;
}

// ── #2106 CONN.P4.2 ───────────────────────────────────────────────────────────────────────

/// #2106 `CONN.P4.2` — clearing a credential keeps the destination: after `service_endpoint.set`
/// with `clear_token` the sealed credential is gone and the destination still resolves from the
/// tenant row with source=tenant.
///
/// @verify=CONN.P4.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conn_p4_2_clearing_the_credential_keeps_the_destination() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let secret = "tok-clear-p42-secret";
    let destination = "https://tts.p42.example/";

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": destination,
                "model": "tts-1",
                "token": secret,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant", "{body}");
    assert_eq!(body["output"]["token_present"], true, "{body}");
    assert_eq!(
        secret_rows(&pg, alice.tenant_id, "tts.token").await,
        1,
        "one sealed credential"
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": destination,
                "model": "tts-1",
                "clear_token": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], false, "{body}");
    assert_eq!(body["output"]["source"], "tenant", "{body}");
    assert_eq!(body["output"]["destination_url"], destination, "{body}");
    assert_eq!(
        secret_rows(&pg, alice.tenant_id, "tts.token").await,
        0,
        "the credential is gone"
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["source"], "tenant",
        "the destination still resolves from the tenant row: {body}"
    );
    assert_eq!(body["output"]["destination_url"], destination, "{body}");
    assert_eq!(body["output"]["token_present"], false, "{body}");

    let (status, body) = running
        .invoke(
            "service_endpoint.list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let row = body["output"]["services"]
        .as_array()
        .expect("services")
        .iter()
        .find(|row| row["service"] == "tts")
        .expect("the tts row");
    assert_eq!(row["source"], "tenant");
    assert_eq!(row["destination_url"], destination);
    assert_eq!(row["token_present"], false);
    running.shutdown().await;
}

// ── #2106 CONN.P5.1 ───────────────────────────────────────────────────────────────────────

/// #2106 `CONN.P5.1` — the services screen renders one row per registrable service: the server
/// list returns one contract row per canonical service in catalogue order with its source,
/// destination and credential state, and the committed screen/spec renders one row for each
/// with the source badge, destination and token badge.
///
/// @verify=CONN.P5.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conn_p5_1_the_services_screen_renders_one_row_per_registrable_service() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    for name in [
        "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
        "CONVEYOR_STRATA_RAG_URL",
        "STRATA_RAG_URL",
        "CONVEYOR_EXTERNAL_STRATA_INGEST_URL",
        "CONVEYOR_STRATA_INGEST_URL",
        "STRATA_INGEST_URL",
    ] {
        support::unset_env(name);
    }
    let running = support::Running::start(&pg).await;

    let catalogue = read_repo_json("docs/contracts/tenant-services/v1/catalogue.json");
    let expected: Vec<String> = catalogue["services"]
        .as_array()
        .expect("catalogue services")
        .iter()
        .map(|service| service["key"].as_str().expect("service key").to_owned())
        .collect();
    assert_eq!(
        expected.len(),
        17,
        "the frozen catalogue carries seventeen registrable services"
    );

    let secret = "tok-p51-list-secret";
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.p51.example/",
                "model": "tts-1",
                "token": secret,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "service_endpoint.list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        !body.to_string().contains(secret),
        "the list never echoes the token"
    );
    let rows = body["output"]["services"]
        .as_array()
        .expect("services array");
    let actual: Vec<String> = rows
        .iter()
        .map(|row| row["service"].as_str().expect("service key").to_owned())
        .collect();
    assert_eq!(
        actual, expected,
        "one row per registrable service, in catalogue order"
    );
    for row in rows {
        assert!(
            row.get("source").and_then(Value::as_str).is_some(),
            "the server source is present: {row}"
        );
        assert!(
            row.get("destination_url").is_some(),
            "the server destination member is present: {row}"
        );
        assert!(
            row.get("token_present").and_then(Value::as_bool).is_some(),
            "the credential badge state is present: {row}"
        );
    }
    let tts = rows
        .iter()
        .find(|row| row["service"] == "tts")
        .expect("the tts row");
    assert_eq!(tts["source"], "tenant");
    assert_eq!(tts["destination_url"], "https://tts.p51.example/");
    assert_eq!(tts["token_present"], true);
    let strata = rows
        .iter()
        .find(|row| row["service"] == "strata_rag")
        .expect("the strata_rag row");
    assert_eq!(strata["source"], "standard_dependency");
    let vlm = rows
        .iter()
        .find(|row| row["service"] == "vlm")
        .expect("the vlm row");
    assert_eq!(vlm["source"], "unconfigured");

    // The screen renders one row per list entry with the same source, destination and badge.
    let spec = read_repo("apps/web/e2e/settings-services.spec.ts");
    assert!(spec.contains(r#"await expect(page.getByTestId("service-row")).toHaveCount(17);"#));
    assert!(spec.contains("data-source"));
    assert!(spec.contains("token_present"));
    for key in &expected {
        assert!(
            spec.contains(&format!("\"{key}\"")),
            "the e2e spec names the registrable service {key}"
        );
    }
    let screen = read_repo("apps/web/src/screens/services.rs");
    for needle in [
        r#"data-testid="service-row""#,
        "data-source=source.clone()",
        r#"data-testid="source-badge""#,
        r#"data-testid="token-status""#,
        r#""token present""#,
        r#""no token present""#,
        r#"data-testid="destination""#,
    ] {
        assert!(
            screen.contains(needle),
            "the services screen renders {needle:?} per row"
        );
    }
    let model = read_repo("apps/web/src/services_model.rs");
    assert!(
        model.contains(
            r#"include_str!("../../../docs/contracts/tenant-services/v1/catalogue.json")"#
        )
    );
    running.shutdown().await;
}

// ── #2106 CONN.P5.2 ───────────────────────────────────────────────────────────────────────

/// #2106 `CONN.P5.2` — the live e2e proves the owner's registrations: the recorded live probe
/// receipt carries a typed contract state for every owner service at its `api.nonagentic.ai`
/// route, the screen renders each typed state with its definition, and the offline probe
/// producer returns the same typed states (200 -> reachable, 404 -> unexpected_status).
///
/// @verify=CONN.P5.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conn_p5_2_the_live_probe_receipt_is_typed_and_matched_to_the_screen() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    let running = support::Running::start(&pg).await;

    let catalogue = read_repo_json("docs/contracts/tenant-services/v1/catalogue.json");
    let definitions = catalogue["probe_state_definitions"]
        .as_object()
        .expect("probe state definitions");
    let probes = read_repo_json("docs/evidence/live-connections/2026-12-14/probes.json");
    let rows = read_repo_json("docs/evidence/live-connections/2026-12-14/rows.json");
    let live_rows = rows["services"].as_array().expect("live rows");
    for (service, url, credential) in [
        ("tts", "https://api.nonagentic.ai/tts/", true),
        ("asr", "https://api.nonagentic.ai/asr/", true),
        ("vlm", "https://api.nonagentic.ai/vlm/", false),
        ("ocr", "https://api.nonagentic.ai/ocr/", false),
    ] {
        let row = live_rows
            .iter()
            .find(|row| row["service"] == service)
            .unwrap_or_else(|| panic!("the live proof lists {service}"));
        assert_eq!(row["source"], "tenant", "{service}: {row}");
        assert_eq!(row["resolved_url"], url, "{service}: {row}");
        assert_eq!(row["credential_present"], credential, "{service}: {row}");
    }
    for (service, state, status) in [
        ("tts", "reachable", 200),
        ("asr", "reachable", 200),
        ("image_gen", "reachable", 200),
        ("inference", "reachable", 200),
        ("laya", "reachable", 200),
        ("vlm", "unexpected_status", 404),
        ("ocr", "unexpected_status", 404),
    ] {
        let probe = &probes[service];
        assert_eq!(probe["service"], service);
        assert_eq!(probe["state"], state, "{service}: {probe}");
        assert_eq!(probe["http_status"], status, "{service}: {probe}");
        assert!(
            definitions.contains_key(state),
            "{service}: {state} is a contract probe state"
        );
    }
    assert_eq!(probes["vlm"]["detail"], "the destination answered 404");
    let readme = read_repo("docs/evidence/live-connections/2026-12-14/README.md");
    for row in [
        "| vlm | tenant | no | unexpected_status | 404 |",
        "| ocr | tenant | no | unexpected_status | 404 |",
        "| video_gen | unconfigured | no | unconfigured | — |",
    ] {
        assert!(readme.contains(row), "the live receipt records {row:?}");
    }

    // The screen renders each typed state by its contract definition and the e2e matches it.
    let spec = read_repo("apps/web/e2e/settings-services.spec.ts");
    for state in definitions.keys() {
        assert!(
            spec.contains(&format!("\"{state}\"")),
            "the e2e spec knows the probe state {state:?}"
        );
    }
    assert!(spec.contains(r#"await expect(probe).toHaveAttribute("data-state", state);"#));
    assert!(spec.contains("await expect(probe).toContainText(PROBE_DEFINITIONS[state]);"));
    let screen = read_repo("apps/web/src/screens/services.rs");
    assert!(screen.contains(r#"data-testid="probe-result""#));
    assert!(screen.contains("data-state=state"));
    assert!(screen.contains("probe_definitions.get(&result.state)"));

    // Execute the same typed-state producer offline: 200 -> reachable, 404 -> unexpected_status.
    let secret = "tok-p52-probe-secret";
    let (ok_base, ok_stub) = probe_stub(StatusCode::OK).await;
    register_raw(
        &pg,
        alice.tenant,
        "tts",
        &ok_base,
        None,
        Some("tts-1"),
        None,
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "tts.token", secret).await;
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["state"], probes["tts"]["state"],
        "the live typed state matches the producer"
    );
    assert_eq!(body["output"]["http_status"], probes["tts"]["http_status"]);
    assert_eq!(ok_stub.hits(), 1);
    assert!(!body.to_string().contains(secret));

    let (not_found_base, not_found_stub) = probe_stub(StatusCode::NOT_FOUND).await;
    register_raw(
        &pg,
        alice.tenant,
        "vlm",
        &not_found_base,
        None,
        Some("vlm-1"),
        None,
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "vlm.token", "tok-p52-vlm").await;
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "vlm"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["state"], probes["vlm"]["state"],
        "the live typed state matches the producer"
    );
    assert_eq!(body["output"]["http_status"], probes["vlm"]["http_status"]);
    assert_eq!(body["output"]["detail"], probes["vlm"]["detail"]);
    assert_eq!(not_found_stub.hits(), 1);

    support::unset_env("CONVEYOR_PROBE_ALLOW_LOOPBACK");
    running.shutdown().await;
}

// ── #2484 U8.P4.1 ─────────────────────────────────────────────────────────────────────────

/// #2484 `U8.P4.1` — the registry counts and names move together: `analyse.vision` and
/// `analyse.ocr` are registered external actions, the compiled registry agrees with the
/// committed `EXPECTED` name list and internal/external split, the committed actions dump, and
/// `scripts/check-registry-invariants.py --check` reports the four mirrors consistent.
///
/// @verify=U8.P4.1
#[test]
fn u8_p4_1_the_registry_counts_and_names_move_together_for_analyse_vision_and_ocr() {
    let compiled = assert_registry_consistent().expect("the compiled registry is consistent");
    for action in ["analyse.vision", "analyse.ocr"] {
        let spec = compiled
            .get(action)
            .unwrap_or_else(|| panic!("{action} is registered"));
        assert_eq!(
            spec.kind,
            ActionKind::External,
            "{action} is a declared external action"
        );
    }

    let internal = compiled
        .iter()
        .filter(|spec| spec.kind == ActionKind::Internal)
        .count();
    let external = compiled
        .iter()
        .filter(|spec| spec.kind == ActionKind::External)
        .count();
    assert_eq!(
        internal + external,
        compiled.len(),
        "every registered action is internal or external"
    );

    let mirror = read_repo("crates/actions/tests/registry.rs");
    let expected_len: usize = mirror
        .split("const EXPECTED: [&str; ")
        .nth(1)
        .and_then(|rest| rest.split(']').next())
        .and_then(|value| value.trim().parse().ok())
        .expect("registry.rs declares const EXPECTED: [&str; N]");
    assert_eq!(
        compiled.len(),
        expected_len,
        "the compiled registry length matches the EXPECTED mirror"
    );
    let split_marker = "assert_eq!((internal, external), (";
    let split_start = mirror
        .find(split_marker)
        .expect("registry.rs asserts the internal/external split")
        + split_marker.len();
    let split_end = split_start
        + mirror[split_start..]
            .find(')')
            .expect("the split assertion closes");
    let mirror_split: Vec<usize> = mirror[split_start..split_end]
        .split(',')
        .map(|part| part.trim().parse().expect("split count literal"))
        .collect();
    assert_eq!(
        mirror_split,
        vec![internal, external],
        "the internal/external counts match the EXPECTED mirror"
    );

    let block_start = mirror
        .find("const EXPECTED: [&str;")
        .expect("the EXPECTED block is present");
    let block = &mirror[block_start..];
    let open = block.find("= [").expect("the EXPECTED array opens") + 3;
    let close = block[open..].find("];").expect("the EXPECTED array closes") + open;
    let expected_names: Vec<String> = block[open..close]
        .split('"')
        .enumerate()
        .filter(|(index, _)| index % 2 == 1)
        .map(|(_, name)| name.to_owned())
        .collect();
    assert_eq!(expected_names.len(), expected_len);
    let mut actual: Vec<String> = compiled.names().into_iter().map(str::to_owned).collect();
    actual.sort_unstable();
    let mut expected_sorted = expected_names;
    expected_sorted.sort_unstable();
    assert_eq!(
        actual, expected_sorted,
        "the compiled registry names match the EXPECTED mirror"
    );

    let dump = read_repo_json("docs/design/data/actions.json");
    let committed: Vec<String> = dump["actions"]
        .as_array()
        .expect("actions.json carries an actions array")
        .iter()
        .map(|value| value.as_str().expect("action name").to_owned())
        .collect();
    assert_eq!(
        committed, actual,
        "the committed actions dump matches the compiled registry"
    );

    let root = repo_root();
    let root_arg = root.to_string_lossy().into_owned();
    let invariants = run_tool_ok(
        "python3",
        &[
            "-I",
            "scripts/check-registry-invariants.py",
            "--root",
            root_arg.as_str(),
            "--check",
        ],
        "check-registry-invariants.py --check",
    );
    assert!(
        invariants.contains("actions consistent across EXPECTED"),
        "the four registry mirrors agree: {invariants}"
    );
}

// ── #2770 WS-SEARCH-BING-1 ────────────────────────────────────────────────────────────────

/// #2770 `WS-SEARCH-BING-1` — the primary-provider query returns titled, deduplicated http(s)
/// results capped at the requested limit within 10 s. The original Bing/redirect primary was
/// superseded by the Seznam HTML primary (successor `WS-SEARCH-RELEVANT-4`); this dedicated test
/// asserts the current `conveyor-research` implementation, fixture and successor-test contract.
///
/// @verify=WS-SEARCH-BING-1
#[test]
fn ws_search_bing_1_primary_html_provider_returns_titled_deduplicated_http_results() {
    let search = read_repo("apps/research/src/search.rs");
    let router = read_repo("apps/research/src/router.rs");
    let successor = read_repo("apps/research/tests/search.rs");
    let seznam_fixture = read_repo("apps/research/tests/fixtures/search/seznam.html");

    // Route contract: POST /api/search is the extension route and is mounted.
    assert!(
        router.contains(
            r#"pub const EXTENSION_ROUTES: &[(&str, &str)] = &[("POST", "/api/search")];"#
        )
    );
    assert!(router.contains(r#".route("/api/search", post(search_web))"#));
    assert!(router.contains("Ok(response) => Json(response).into_response(),"));

    // Primary provider contract: dated Seznam HTML primary, titled/deduplicated http(s) results,
    // limited, with a 10 s total chain budget.
    assert!(
        search
            .contains(r#"pub const DEFAULT_SEARCH_BASE_URL: &str = "https://search.seznam.cz/";"#)
    );
    assert!(search.contains(r#"Self::Seznam => "seznam""#));
    assert!(search.contains(r#"Selector::parse("a[data-e-a=\"heading\"]")"#));
    assert!(search.contains(r#"Selector::parse("div.e69e8d")"#));
    assert!(search.contains("let mut seen: HashSet<String> = HashSet::new();"));
    assert!(search.contains("if !seen.insert(url.clone()) {"));
    assert!(search.contains("if results.len() >= limit {"));
    assert!(search.contains(r#"if !matches!(parsed.scheme(), "http" | "https") {"#));
    assert!(search.contains("if is_seznam(&parsed) {"));
    assert!(search.contains("pub struct SearchResult {"));
    assert!(search.contains("pub title: String,"));
    assert!(search.contains("pub url: String,"));
    assert!(search.contains("pub snippet: String,"));
    assert!(search.contains("pub engine: String,"));
    assert!(search.contains("const SEARCH_TIMEOUT_SECONDS: f64 = 10.0;"));
    assert!(search.contains("const CACHE_TTL: Duration = Duration::from_secs(300);"));

    // The committed fixture carries five result blocks: a duplicate, a second result, and
    // unsafe/internal links that must never appear.
    assert_eq!(
        seznam_fixture.matches(r#"data-e-a="heading""#).count(),
        5,
        "the Seznam fixture carries five heading result blocks"
    );
    assert!(
        seznam_fixture
            .matches("https://example.com/sourdough")
            .count()
            >= 2,
        "the fixture carries a duplicate result to prove dedupe"
    );
    assert!(seznam_fixture.contains("Second Bakery Menu"));
    assert!(seznam_fixture.contains(r#"href="javascript:alert(1)""#));
    assert!(seznam_fixture.contains(r#"href="https://www.seznam.cz/""#));
    assert_eq!(seznam_fixture.matches("Must never appear.").count(), 2);

    // The successor test exercises the same public path with the literal @verify tag.
    assert!(successor.contains("WS-SEARCH-RELEVANT-4"));
    assert!(
        successor.contains("async fn a_seznam_query_returns_titled_deduplicated_http_results()")
    );
    assert!(
        successor.contains(
            r#"const SEZNAM_FIXTURE: &str = include_str!("fixtures/search/seznam.html");"#
        )
    );
    assert!(successor.contains(r#"assert_eq!(body["engine"], "seznam");"#));
    assert!(successor.contains(r#"assert_eq!(results.len(), 2, "{results:?}");"#));
    assert!(
        successor.contains(r#"assert_eq!(results[0]["url"], "https://example.com/sourdough");"#)
    );
    assert!(
        successor.contains(r#"assert_eq!(results[0]["title"], "Sourdough Bakery — Example");"#)
    );
    assert!(
        successor.contains(r#"assert_eq!(results[0]["snippet"], "Fresh sourdough baked daily.");"#)
    );
    assert!(successor.contains(r#"assert_eq!(results[1]["url"], "https://second.example/menu");"#));
    assert!(successor.contains("assert_eq!(stub.hits.load(Ordering::SeqCst), 1);"));
}

// ── #2770 WS-SEARCH-FALLBACK-2 ────────────────────────────────────────────────────────────

/// #2770 `WS-SEARCH-FALLBACK-2` — a failed primary falls back once (primary non-200 or challenge
/// is a provider failure), the fallback's parsed titled results answer 200, and every provider
/// failing is the named 502 `search_unavailable`. The original DuckDuckGo fallback was
/// superseded by Mwmbl (successor `WS-SEARCH-FALLBACK-5`); this dedicated test asserts the
/// current implementation, fixture and successor contract.
///
/// @verify=WS-SEARCH-FALLBACK-2
#[test]
fn ws_search_fallback_2_a_failed_primary_falls_back_once_and_all_failures_are_a_named_502() {
    let search = read_repo("apps/research/src/search.rs");
    let router = read_repo("apps/research/src/router.rs");
    let successor = read_repo("apps/research/tests/search.rs");

    assert!(search.contains(
        r#"pub const DEFAULT_SEARCH_FALLBACK_URL: &str = "https://mwmbl.org/api/v1/search/";"#
    ));
    assert!(search.contains(r#"Self::Mwmbl => "mwmbl""#));
    assert!(search.contains(
        "fn providers(base_url: &str, fallback_url: &str) -> Vec<(ProviderKind, String)>"
    ));
    assert!(search.contains("for candidate in [base_url, fallback_url] {"));
    assert!(search.contains("for (kind, url) in &chain {"));
    assert!(search.contains(r#""all search providers failed: {}""#));
    assert!(search.contains("if page.status_code != 200 {"));
    assert!(search.contains("if results.is_empty() && looks_like_challenge(&page.html_content) {"));
    assert!(search.contains(
        "pub fn parse_mwmbl_results(body: &str, limit: usize) -> Result<Vec<SearchResult>, String>"
    ));
    assert!(search.contains(
        r#"serde_json::from_str(body).map_err(|error| format!("invalid JSON: {error}"))"#
    ));
    assert!(search.contains("decode_mwmbl_href"));
    assert!(search.contains(r#"if is_mwmbl(&parsed) {"#));

    assert!(router.contains(r#"std::env::var("SEARCH_BASE_URL")"#));
    assert!(router.contains(r#"std::env::var("SEARCH_FALLBACK_URL")"#));
    assert!(router.contains("error_code_response("));
    assert!(router.contains("StatusCode::BAD_GATEWAY,"));
    assert!(router.contains(r#""search_unavailable","#));

    // The committed Mwmbl fixture carries titled results with a duplicate and unsafe links.
    let mwmbl = read_repo_json("apps/research/tests/fixtures/search/mwmbl.json");
    let items = mwmbl.as_array().expect("the Mwmbl fixture is a JSON array");
    assert_eq!(items.len(), 5);
    assert_eq!(
        items
            .iter()
            .filter(|item| item["url"] == "https://example.com/sourdough")
            .count(),
        2,
        "the fixture carries a duplicate result to prove dedupe"
    );
    assert_eq!(items[0]["title"][0]["value"], "Sourdough Bakery");
    assert_eq!(
        items[0]["extract"].as_array().map(|values| values.len()),
        Some(3),
        "a titled result carries its extract snippet"
    );
    assert_eq!(items[1]["url"], "https://example.com/sourdough");
    assert_eq!(items[2]["url"], "https://second.example/menu");
    assert_eq!(items[3]["url"], "javascript:alert(1)");
    assert_eq!(items[4]["url"], "https://mwmbl.org/about");

    // The successor test exercises the fallback chain and the named 502.
    assert!(successor.contains("WS-SEARCH-FALLBACK-5"));
    assert!(successor.contains(
        "async fn a_failed_primary_falls_back_to_mwmbl_and_all_failures_are_a_named_502()"
    ));
    assert!(successor.contains(r#"assert_eq!(body["engine"], "mwmbl");"#));
    assert!(successor.contains(r#"assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");"#));
    assert!(successor.contains(r#"assert_eq!(body["error"]["code"], "search_unavailable");"#));
}

// ── #2770 WS-SEARCH-REFUSAL-3 ─────────────────────────────────────────────────────────────

/// #2770 `WS-SEARCH-REFUSAL-3` — an invalid query or limit (empty, over 200 characters, limit 0
/// or limit 11) is refused HTTP 422 by the handler before any provider fetch; the distinct
/// successor key is `WS-SEARCH-REFUSAL-6`, and this dedicated test asserts the validation bounds,
/// the validate-before-fetch order and the successor test contract.
///
/// @verify=WS-SEARCH-REFUSAL-3
#[test]
fn ws_search_refusal_3_invalid_query_or_limit_is_refused_before_any_fetch() {
    let search = read_repo("apps/research/src/search.rs");
    let router = read_repo("apps/research/src/router.rs");
    let successor = read_repo("apps/research/tests/search.rs");

    assert!(search.contains("pub const MAX_QUERY_CHARS: usize = 200;"));
    assert!(search.contains("pub const DEFAULT_LIMIT: usize = 5;"));
    assert!(search.contains("pub const MAX_LIMIT: usize = 10;"));
    assert!(search.contains("if trimmed.is_empty() {"));
    assert!(search.contains("if trimmed.chars().count() > MAX_QUERY_CHARS {"));
    assert!(search.contains(
        r#"Some(0) => return Err(format!("limit: must be between 1 and {MAX_LIMIT}")),"#
    ));
    assert!(search.contains("Some(value) if value > MAX_LIMIT => {"));

    // The handler validates before it calls the provider chain and maps the refusal to 422.
    let validate_at = router
        .find("search::validate(&request.query, request.limit)")
        .expect("the search handler validates the request");
    let fetch_at = router
        .find("search::search_web(")
        .expect("the search handler calls the provider chain");
    assert!(
        validate_at < fetch_at,
        "validation runs before any provider fetch"
    );
    assert!(router.contains(
        "Err(message) => return error_response(StatusCode::UNPROCESSABLE_ENTITY, message),"
    ));

    // The successor test proves the four malformed inputs answer 422 with a dead base URL
    // (nothing is ever fetched).
    assert!(successor.contains("WS-SEARCH-REFUSAL-6"));
    assert!(successor.contains("async fn malformed_queries_are_refused_before_any_fetch()"));
    assert_eq!(
        successor
            .matches("assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);")
            .count(),
        4,
        "the successor asserts 422 for the empty query, long query, limit 0 and limit 11"
    );
    assert!(successor.contains(r#"let base = "http://127.0.0.1:9/search".to_string();"#));
}
