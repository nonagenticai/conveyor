//! conveyor#2030 — the registered connection is provable (M5T CR-M5T-008).
//!
//! CONN.1/2 probe a live stub and assert the typed result, the bearer, the one bounded request
//! and that nothing is written; CONN.3 proves the closed settings round-trip; CONN.5 proves a
//! credential clear keeps the destination; CONN.6 proves the SSRF address classes and that a
//! redirect is not followed; the gated live test proves P2.2/P3.2/P5.2 for the cluster GPU
//! services (vlm/ocr only where their route is verified).
//!
//! The stub is a loopback server, so the tests set the transport's test-only
//! `CONVEYOR_PROBE_ALLOW_LOOPBACK` hatch; the refusal itself is proved with the hatch unset and
//! the hatch is never set by a deployed process. Every test in this binary holds [`SERIAL`]
//! because those variables are process-global (`video_contract.rs` precedent).

#[path = "support/mod.rs"]
mod support;

use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use conveyor_store::begin_scoped;
use serde_json::json;

/// One test at a time: the probe destination and the loopback hatch are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const TTS_URL: &str = "CONVEYOR_EXTERNAL_TTS_URL";
const LAYA_URL: &str = "CONVEYOR_EXTERNAL_LAYA_URL";
const ALLOW_LOOPBACK: &str = "CONVEYOR_PROBE_ALLOW_LOOPBACK";

/// A stub's observed traffic.
#[derive(Clone, Default)]
struct Observed {
    hits: Arc<AtomicUsize>,
    bearer: Arc<StdMutex<Option<String>>>,
}

impl Observed {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    fn bearer(&self) -> Option<String> {
        self.bearer.lock().expect("the stub mutex").clone()
    }
}

/// Start one loopback HTTP stub that answers `status` and records the bearer it received.
async fn stub(status: StatusCode) -> (String, Observed) {
    let observed = Observed::default();
    let recorded = observed.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the probe stub");
    let base = format!(
        "http://{}/",
        listener.local_addr().expect("the stub address")
    );
    let app = axum::Router::new().fallback(move |headers: HeaderMap| {
        let recorded = recorded.clone();
        async move {
            recorded.hits.fetch_add(1, Ordering::SeqCst);
            if let Some(value) = headers
                .get(axum::http::header::AUTHORIZATION)
                .and_then(|value| value.to_str().ok())
            {
                *recorded.bearer.lock().expect("the stub mutex") = Some(value.to_owned());
            }
            (status, axum::Json(json!({"stub": true})))
        }
    });
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, observed)
}

/// @verify=CONN.1 — a registered service is probed once with the credential as the bearer, and the
/// credential is never echoed.
/// @verify=CONN.P4.1 — the probe is one bounded GET and its typed result never carries the
/// credential.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_registered_service_is_probed_and_the_credential_is_never_echoed() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "probe-a", "alice", "Alice").await;
    support::set_env(ALLOW_LOOPBACK, "1");
    let (base, observed) = stub(StatusCode::OK).await;
    support::set_env(TTS_URL, &base);

    // A sealed credential with no tenant destination: the env leg resolves, the token seals.
    let mut tx = begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the credential seal");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        alice.tenant,
        "tts.token",
        b"tok-probe-secret",
        "tenant",
    )
    .await
    .expect("seal the probe credential");
    tx.commit().await.expect("commit the seal");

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
    let out = &body["output"];
    assert_eq!(out["service"], "tts");
    assert_eq!(out["source"], "env");
    assert_eq!(out["state"], "reachable");
    assert_eq!(out["http_status"], 200);
    assert_eq!(out["status_class"], "2xx");
    assert!(
        out["latency_ms"].is_number(),
        "the answer carries a latency: {body}"
    );
    assert_eq!(
        observed.bearer().as_deref(),
        Some("Bearer tok-probe-secret"),
        "the sealed credential is the bearer"
    );
    assert_eq!(observed.hits(), 1, "one bounded request");
    assert!(
        !body.to_string().contains("tok-probe-secret"),
        "no response field contains the credential: {body}"
    );

    support::unset_env(ALLOW_LOOPBACK);
    support::unset_env(TTS_URL);
}

/// @verify=CONN.2 — an unreachable or unauthorised destination is a typed refusal and writes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unreachable_or_unauthorised_destination_is_typed_and_writes_nothing() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "probe-b", "alice", "Alice").await;
    support::set_env(ALLOW_LOOPBACK, "1");
    let (base, observed) = stub(StatusCode::UNAUTHORIZED).await;
    support::set_env(TTS_URL, &base);
    let running = support::Running::start(&pg).await;

    // A destination and credential that the probe must not touch.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "asr",
                "destination_url": "https://asr.registered.example/",
                "credential": "tok-asr-keep",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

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
    assert_eq!(body["output"]["state"], "unauthorized");
    assert_eq!(body["output"]["http_status"], 401);
    assert_eq!(observed.hits(), 1);

    // A closed loopback port is unreachable, never an internal error.
    support::set_env(TTS_URL, "http://127.0.0.1:1/");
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
    assert_eq!(body["output"]["state"], "unreachable");
    assert!(body["output"]["http_status"].is_null());

    // Nothing was written to the endpoint row or the secret store by either probe.
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "asr"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["resolved_url"],
        "https://asr.registered.example/"
    );
    assert_eq!(body["output"]["credential_present"], true);

    support::unset_env(ALLOW_LOOPBACK);
    support::unset_env(TTS_URL);
}

/// @verify=CONN.3 — the closed settings round-trip, and an unknown key is refused by name.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn presets_round_trip_and_unknown_keys_are_refused() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "probe-c", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.presets.example/",
                "settings": {"voice": "alloy", "model": "tts-1"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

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
        body["output"]["settings"],
        json!({"voice": "alloy", "model": "tts-1"}),
        "the stored settings are returned unchanged"
    );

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
    let tts = body["output"]["services"]
        .as_array()
        .expect("the list carries the services")
        .iter()
        .find(|row| row["service"] == "tts")
        .expect("tts is listed");
    assert_eq!(tts["settings"], json!({"voice": "alloy", "model": "tts-1"}));

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.presets.example/",
                "settings": {"verbosity": "high"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("a field error list");
    assert!(
        errors
            .iter()
            .any(|error| error["field"] == "settings.verbosity"
                && error["code"] == "unknown_setting"
                && error["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.contains("verbosity"))),
        "the unknown key is refused by name: {body}"
    );
}

/// @verify=CONN.5 — clearing the credential keeps the destination; a conflicting write is a 422.
/// @verify=CONN.P4.2 — the credential is gone and the destination still resolves from the tenant
/// row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clearing_the_credential_keeps_the_endpoint() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "probe-d", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.clear.example/",
                "credential": "tok-to-clear",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["credential_present"], true);

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.clear.example/",
                "clear_credential": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["credential_present"], false);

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
        body["output"]["resolved_url"], "https://tts.clear.example/",
        "the destination is unchanged"
    );
    assert_eq!(body["output"]["credential_present"], false);

    // The sealed row is gone, not merely hidden.
    let mut tx = begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the secret read");
    assert!(
        !conveyor_store::secret::exists_named_tx(&mut tx, alice.tenant, "tts.token")
            .await
            .expect("check the credential row"),
        "clear removes the sealed <service>.token"
    );
    tx.rollback().await.expect("roll back the secret read");

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.clear.example/",
                "credential": "tok-new",
                "clear_credential": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "clear_credential");
}

/// @verify=CONN.6 — loopback, link-local and metadata targets are refused, and a redirect is not
/// followed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn loopback_link_local_and_metadata_targets_are_refused_and_redirects_are_not_followed() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "probe-e", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    support::unset_env(ALLOW_LOOPBACK);

    for (service, destination) in [
        ("tts", "https://127.0.0.1/"),
        ("asr", "https://[::1]/"),
        ("image_gen", "https://169.254.169.254/"),
    ] {
        let (status, body) = running
            .invoke(
                "service_endpoint.set",
                "dev:alice",
                json!({"service": service, "destination_url": destination}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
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
        assert_eq!(status, 200, "{body}");
        assert_eq!(
            body["output"]["state"], "destination_not_allowed",
            "{destination} must be refused before any request: {body}"
        );
        assert!(body["output"]["http_status"].is_null());
    }

    // A 3xx is not followed: the stub answers a redirect and the redirect target is never hit.
    support::set_env(ALLOW_LOOPBACK, "1");
    let (target_base, target) = stub(StatusCode::OK).await;
    let redirect_target = target_base.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the redirect stub");
    let redirect_base = format!(
        "http://{}/",
        listener.local_addr().expect("the stub address")
    );
    let app = axum::Router::new().fallback(move || {
        let redirect_target = redirect_target.clone();
        async move {
            (
                StatusCode::FOUND,
                [(axum::http::header::LOCATION, redirect_target)],
            )
                .into_response()
        }
    });
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    // laya has no tenant row, so the env leg resolves and the redirect stub is called.
    support::set_env(LAYA_URL, &redirect_base);
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "laya"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["state"], "unexpected_status",
        "a redirect is a typed unexpected status, not a followed request: {body}"
    );
    assert_eq!(body["output"]["status_class"], "3xx");
    assert_eq!(target.hits(), 0, "the redirect target is never requested");

    support::unset_env(ALLOW_LOOPBACK);
    support::unset_env(LAYA_URL);
}

/// Register one service on the platform route with the live token and probe it once.
async fn register_and_probe(running: &support::Running, service: &str, url: &str, token: &str) {
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({"service": service, "destination_url": url, "credential": token}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "registering {service}: {body}");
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
    assert_eq!(status, 200, "probing {service}: {body}");
    eprintln!("CONN.P3.2 live {service}: {}", body["output"]);
    assert!(
        body["output"]["http_status"].is_number(),
        "the registered {service} route answered: {body}"
    );
    assert!(
        body["output"]["state"] != "destination_not_allowed"
            && body["output"]["state"] != "unreachable",
        "the registered {service} route is live: {body}"
    );
    assert!(
        !body.to_string().contains(token),
        "the probe never echoes the credential: {body}"
    );
}

/// @verify=CONN.P2.2 @verify=CONN.P3.2 @verify=CONN.P5.2 — the cluster GPU services are probed
/// live through the registered path, `vlm`/`ocr` included where their route is verified.
///
/// Gated: runs only with `CONVEYOR_LIVE_GPU=1` and a platform credential in
/// `CONVEYOR_GPU_PROBE_TOKEN`; otherwise it records NOT-RUN with the exact command. The
/// baseline measures no verified public `vlm`/`ocr` route (the gateway answers its catch-all
/// 401 and `/vlm/health`/`/ocr/health` are 404), so their leg is gated again by
/// `CONVEYOR_LIVE_GPU_VLM_OCR=1` and records NOT-RUN until they answer. `video_gen` has no
/// designated external provider: its leg records NOT-RUN with the measured `unconfigured`
/// state. It never writes to a cluster service: only a bounded `GET` is made.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn live_probe_of_the_cluster_gpu_services() {
    if std::env::var("CONVEYOR_LIVE_GPU").as_deref() != Ok("1") {
        eprintln!(
            "CONN.P2.2/CONN.P3.2/CONN.P5.2 NOT-RUN: CONVEYOR_LIVE_GPU is not 1. Run: \
             CONVEYOR_LIVE_GPU=1 CONVEYOR_GPU_PROBE_TOKEN=<platform token> \
             ~/.claude/scripts/cargo-guard.py test -p conveyor-actions --test service_endpoint_probe \
             live_probe_of_the_cluster_gpu_services"
        );
        return;
    }
    let token = match std::env::var("CONVEYOR_GPU_PROBE_TOKEN") {
        Ok(token) if !token.trim().is_empty() => token,
        _ => {
            eprintln!(
                "CONN.P2.2/CONN.P3.2/CONN.P5.2 NOT-RUN: CONVEYOR_GPU_PROBE_TOKEN is not set; the \
                 platform routes answer 401 without a credential. Run: \
                 CONVEYOR_LIVE_GPU=1 CONVEYOR_GPU_PROBE_TOKEN=<platform token> \
                 ~/.claude/scripts/cargo-guard.py test -p conveyor-actions --test service_endpoint_probe \
                 live_probe_of_the_cluster_gpu_services"
            );
            return;
        }
    };
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "probe-live", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    for (service, url) in [
        ("tts", "https://api.nonagentic.ai/tts/"),
        ("asr", "https://api.nonagentic.ai/asr/"),
        ("image_gen", "https://api.nonagentic.ai/image-gen/"),
    ] {
        register_and_probe(&running, service, url, &token).await;
    }

    // vlm and ocr have no verified public route at the baseline: the gateway answers its
    // catch-all 401 and `/vlm/health` + `/ocr/health` are 404. Record NOT-RUN with the exact
    // command rather than claim a route that does not answer.
    if std::env::var("CONVEYOR_LIVE_GPU_VLM_OCR").as_deref() == Ok("1") {
        for (service, url) in [
            ("vlm", "https://api.nonagentic.ai/vlm/"),
            ("ocr", "https://api.nonagentic.ai/ocr/"),
        ] {
            register_and_probe(&running, service, url, &token).await;
        }
    } else {
        eprintln!(
            "CONN.P3.2 NOT-RUN: api.nonagentic.ai/vlm and /ocr carry no verified public route at \
             the baseline (catch-all 401; /vlm/health and /ocr/health are 404). Run: \
             CONVEYOR_LIVE_GPU=1 CONVEYOR_GPU_PROBE_TOKEN=<platform token> \
             CONVEYOR_LIVE_GPU_VLM_OCR=1 ~/.claude/scripts/cargo-guard.py test -p \
             conveyor-actions --test service_endpoint_probe live_probe_of_the_cluster_gpu_services"
        );
    }

    // video_gen has no local service and no designated external provider: the live leg stays
    // blocked with evidence, and the measured state is `unconfigured`, never a fake pass.
    support::unset_env("CONVEYOR_EXTERNAL_VIDEO_GEN_URL");
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "video_gen"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured");
    assert_eq!(
        body["output"]["platform_default_url"],
        json!(null),
        "video_gen records no platform hint: {body}"
    );
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "video_gen"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["state"], "unconfigured",
        "video_gen is blocked with the measured reason: {body}"
    );
    eprintln!(
        "CONN.P2.2 NOT-RUN: no external video provider is designated; the measured state is \
         `unconfigured`. Run: CONVEYOR_LIVE_GPU=1 CONVEYOR_GPU_PROBE_TOKEN=<platform token> \
         ~/.claude/scripts/cargo-guard.py test -p conveyor-actions --test service_endpoint_probe \
         live_probe_of_the_cluster_gpu_services"
    );
}
