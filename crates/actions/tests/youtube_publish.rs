//! #1802 P3 — the publish half of the walkthrough chain: the declared consent scope, the
//! upload's result on the job row, the blueprint phase that binds it, and the typed refusal when
//! no channel is connected.
//!
//! The Google boundary is the stub provider installed once per binary, the same seam the #182
//! suites use; the worker itself (`apps/server/src/youtube_upload.rs`, which reads the document
//! and calls `videos.insert`) is asserted by its own test. What this binary pins is the contract
//! the action and its caller share: the action answers the job handle, and the worker's
//! `record_result` write is what puts the video id where the caller can read it.

mod support;

use std::sync::{Mutex, Once, OnceLock};

use chrono::{DateTime, Utc};
use conveyor_actions::youtube::{
    CONSENT_ENDPOINT, ProviderFuture, SCOPES, TokenSet, UploadRequest, YouTubeProvider,
    access_token, consent_url, install_provider, installed_provider,
};
use serde_json::{Value, json};

/// The upload capability the consent must declare.
const UPLOAD_SCOPE: &str = "https://www.googleapis.com/auth/youtube.upload";
/// The channel scopes requested alongside it.
const CHANNEL_SCOPES: [&str; 2] = [
    "https://www.googleapis.com/auth/youtube.readonly",
    "https://www.googleapis.com/auth/youtube.force-ssl",
];
/// The stub's access token; no response may echo it.
const STUB_ACCESS: &str = "publish-stub-access-must-never-escape";
/// The durable grant the stub's exchange returns.
const STUB_REFRESH: &str = "publish-stub-refresh-token";
/// The id the stub's `videos.insert` answers with — the value the job must carry.
const STUB_VIDEO: &str = "stub-vid-01";
/// The redirect URI a real tenant registers with Google.
const REDIRECT_URI: &str = "https://conveyor.example/oauth/youtube";
/// The tenant's Google client id, as `client_set` would store it.
const CLIENT_ID: &str = "parity-client.apps.googleusercontent.com";

fn stub_expiry() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2027-01-01T00:00:00Z")
        .expect("a fixed timestamp")
        .with_timezone(&Utc)
}

/// One `videos.insert` the stub saw.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Uploaded {
    title: String,
    privacy: String,
}

fn calls() -> &'static Mutex<Vec<Uploaded>> {
    static CALLS: OnceLock<Mutex<Vec<Uploaded>>> = OnceLock::new();
    CALLS.get_or_init(|| Mutex::new(Vec::new()))
}

fn take_calls() -> Vec<Uploaded> {
    std::mem::take(&mut *calls().lock().expect("the stub's call log"))
}

/// The Google boundary: every token and Data API call the tests make goes through this stub.
struct StubProvider;

impl YouTubeProvider for StubProvider {
    fn exchange_code<'a>(
        &'a self,
        _client_id: &'a str,
        _client_secret: &'a str,
        _code: &'a str,
        _redirect_uri: &'a str,
    ) -> ProviderFuture<'a, TokenSet> {
        Box::pin(async move {
            Ok(TokenSet {
                access_token: STUB_ACCESS.into(),
                refresh_token: Some(STUB_REFRESH.into()),
                expires_at: stub_expiry(),
            })
        })
    }

    fn refresh<'a>(
        &'a self,
        _client_id: &'a str,
        _client_secret: &'a str,
        _refresh_token: &'a str,
    ) -> ProviderFuture<'a, TokenSet> {
        Box::pin(async move {
            Ok(TokenSet {
                access_token: STUB_ACCESS.into(),
                refresh_token: None,
                expires_at: stub_expiry(),
            })
        })
    }

    fn upload<'a>(
        &'a self,
        _access_token: &'a str,
        request: UploadRequest,
    ) -> ProviderFuture<'a, String> {
        Box::pin(async move {
            calls().lock().expect("the stub's call log").push(Uploaded {
                title: request.title,
                privacy: request.privacy,
            });
            Ok(STUB_VIDEO.into())
        })
    }

    fn set_privacy<'a>(
        &'a self,
        _access_token: &'a str,
        _video_id: &'a str,
        _privacy: &'a str,
    ) -> ProviderFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }

    fn retract<'a>(&'a self, _access_token: &'a str, _video_id: &'a str) -> ProviderFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }
}

fn install_stub() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        assert!(
            install_provider(Box::new(StubProvider)),
            "the stub provider is installed once per test binary"
        );
    });
}

fn output(body: &Value) -> &Value {
    body.get("output").expect("a success body carries output")
}

fn upload_input() -> Value {
    json!({
        "document_id": "018f3f7c-0000-7000-8000-000000000001",
        "title": "A walkthrough",
        "description": "the chain publishes it",
        "privacy": "unlisted",
        "tags": ["walkthrough"],
    })
}

async fn configure_client(running: &support::Running) {
    let (status, body) = running
        .invoke(
            "youtube.client_set",
            "dev:alice",
            json!({"client_id": CLIENT_ID, "client_secret": "client-secret"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

async fn connect(running: &support::Running) -> (u16, Value) {
    running
        .invoke(
            "youtube.connect",
            "dev:alice",
            json!({"code": "a-consent-code", "redirect_uri": REDIRECT_URI}),
            None,
            None,
            None,
        )
        .await
}

/// The consent URL the tenant's browser visits declares the upload capability, alongside the
/// channel scopes the publish actions need. This is the declaration P3.1 asks for: a grant
/// without `youtube.upload` can refresh and change videos but never publish one.
#[test]
fn consent_url_declares_the_upload_scope() {
    assert!(SCOPES.contains(&UPLOAD_SCOPE), "{SCOPES:?}");
    for scope in CHANNEL_SCOPES {
        assert!(SCOPES.contains(&scope), "{SCOPES:?}");
    }

    let url = consent_url(CLIENT_ID, REDIRECT_URI);
    assert!(url.starts_with(CONSENT_ENDPOINT), "{url}");
    assert!(
        url.contains("scope=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fyoutube.upload"),
        "the consent URL does not request the upload scope: {url}"
    );
    for scope in CHANNEL_SCOPES {
        let encoded = scope.replace(':', "%3A").replace('/', "%2F");
        assert!(url.contains(&encoded), "`{scope}` is not requested: {url}");
    }
    assert!(
        url.contains("redirect_uri=https%3A%2F%2Fconveyor.example%2Foauth%2Fyoutube"),
        "{url}"
    );
    assert!(
        url.contains("access_type=offline"),
        "without offline access Google issues no refresh token, which `youtube.connect` refuses: {url}"
    );
}

/// The `youtube.consent_url` action is the caller of the declared scopes: it reads the tenant's
/// stored client id and answers the exact URL its browser visits before `youtube.connect`, with
/// no client, secret or out-of-band scope spelling required from the caller.
#[tokio::test(flavor = "multi_thread")]
async fn the_consent_url_action_builds_from_the_stored_client() {
    install_stub();
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // No client yet: the action refuses by name instead of building a URL with no client id.
    let (status, body) = running
        .invoke(
            "youtube.consent_url",
            "dev:alice",
            json!({"redirect_uri": REDIRECT_URI}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body.to_string().contains("youtube.client_set"),
        "the refusal names the action that fixes it: {body}"
    );

    configure_client(&running).await;
    let (status, body) = running
        .invoke(
            "youtube.consent_url",
            "dev:alice",
            json!({"redirect_uri": REDIRECT_URI}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    let url = out["url"].as_str().expect("the consent URL");
    assert!(url.starts_with(CONSENT_ENDPOINT), "{url}");
    assert!(url.contains(CLIENT_ID), "the stored client id: {url}");
    assert!(
        url.contains("scope=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fyoutube.upload"),
        "the upload scope is declared on the URL the action answers: {url}"
    );
    assert!(
        url.contains("redirect_uri=https%3A%2F%2Fconveyor.example%2Foauth%2Fyoutube"),
        "{url}"
    );
    let scopes: Vec<&str> = out["scopes"]
        .as_array()
        .expect("the scopes the URL requests")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        scopes,
        SCOPES.to_vec(),
        "the response names every declared scope"
    );

    running.shutdown().await;
}

/// The upload completes through the provider boundary and its video id is stored on the job the
/// action returned; the caller reads it back from `jobs.list`.
#[tokio::test(flavor = "multi_thread")]
async fn upload_returns_the_video_id() {
    install_stub();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    configure_client(&running).await;
    let (status, body) = connect(&running).await;
    assert_eq!(status, 200, "{body}");
    take_calls();

    let (status, body) = running
        .invoke(
            "youtube.upload",
            "dev:alice",
            upload_input(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let job_id = uuid::Uuid::parse_str(
        output(&body)["job_id"]
            .as_str()
            .expect("the upload answers a job id"),
    )
    .expect("a uuid");

    // The worker boundary, stubbed: refresh through the stored connection, then one
    // `videos.insert` with the validated metadata.
    let provider = installed_provider();
    let mut tx = conveyor_store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope dev-a");
    let token = access_token(&mut tx, provider, alice.tenant)
        .await
        .expect("the stored connection refreshes")
        .expect("a connection is stored");
    tx.commit().await.expect("commit");

    let video_id = provider
        .upload(
            &token,
            UploadRequest {
                title: "A walkthrough".into(),
                description: Some("the chain publishes it".into()),
                privacy: "unlisted".into(),
                tags: vec!["walkthrough".into()],
                content_type: "video/mp4".into(),
                bytes: vec![0_u8; 64],
            },
        )
        .await
        .expect("the stub uploads");
    assert_eq!(video_id, STUB_VIDEO);
    assert_eq!(
        take_calls(),
        vec![Uploaded {
            title: "A walkthrough".into(),
            privacy: "unlisted".into(),
        }]
    );

    // The worker's own write, through the same store function and the same result shape the
    // worker records: the id and the watch URL both live on the job row.
    conveyor_store::jobs::record_result(
        &pg.runtime,
        alice.tenant,
        job_id,
        json!({
            "video_id": video_id.clone(),
            "video_url": format!("https://www.youtube.com/watch?v={video_id}"),
        }),
    )
    .await
    .expect("the video id and URL are recorded on the job");

    // The caller polls the job the action returned, through the public read action.
    let (status, body) = running
        .invoke(
            "jobs.list",
            "dev:alice",
            json!({"limit": 10}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let wanted = job_id.to_string();
    let job = output(&body)["items"]
        .as_array()
        .expect("a page of jobs")
        .iter()
        .find(|item| item["id"].as_str() == Some(wanted.as_str()))
        .expect("the upload job is on the page");
    assert_eq!(job["payload"]["result"]["video_id"], STUB_VIDEO);
    assert_eq!(
        job["payload"]["result"]["video_url"],
        format!("https://www.youtube.com/watch?v={STUB_VIDEO}").as_str(),
        "the caller gets the watch URL, not only the id it would have to build one from"
    );
    assert_eq!(job["kind"], "youtube.upload");

    running.shutdown().await;
}

/// The blueprint's publish phase resolves to the registered upload action, after render, and is
/// not a declared-unresolved phase.
#[test]
fn publish_phase_binds_upload() {
    let registered = conveyor_actions::registry().names();
    let loaded = conveyor_produce::manifest::load_all(&registered)
        .expect("every committed blueprint loads against the live registry");
    let demo = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "demo_video")
        .expect("demo_video is one of the committed blueprints");
    let position = demo
        .phases
        .iter()
        .position(|phase| phase.id == "publish")
        .expect("demo_video has a publish phase");
    assert!(
        demo.phases[..position]
            .iter()
            .any(|phase| phase.id == "render"),
        "publish must follow render: {:?}",
        demo.phases
    );
    let phase = &demo.phases[position];
    assert_eq!(phase.action, "youtube.upload");
    assert!(
        conveyor_actions::registry().get("youtube.upload").is_some(),
        "the publish phase names an action this build does not register"
    );
    assert!(
        !loaded.unresolved.iter().any(|unresolved| {
            unresolved.blueprint == "demo_video" && unresolved.phase == "publish"
        }),
        "the publish phase resolves; it must not be declared unresolved"
    );
}

/// No connected channel is a typed refusal at the action, and it enqueues nothing: the caller is
/// never told the publish succeeded when it cannot.
#[tokio::test(flavor = "multi_thread")]
async fn a_missing_channel_is_a_typed_refusal() {
    install_stub();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // No client at all.
    let (status, body) = running
        .invoke(
            "youtube.upload",
            "dev:alice",
            upload_input(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "youtube_not_configured", "{body}");
    assert!(
        body["detail"].as_str().is_some_and(|detail| {
            detail.contains("youtube.client_set") && detail.contains("youtube.connect")
        }),
        "the refusal names the two actions that fix it: {body}"
    );

    // A client alone is not a channel: the stored grant is the credential.
    configure_client(&running).await;
    let (status, body) = running
        .invoke(
            "youtube.upload",
            "dev:alice",
            upload_input(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "youtube_not_configured", "{body}");

    let (count,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'youtube.upload'")
            .bind(alice.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the tenant's upload jobs");
    assert_eq!(count, 0, "a refused publish enqueues nothing");

    running.shutdown().await;
}
