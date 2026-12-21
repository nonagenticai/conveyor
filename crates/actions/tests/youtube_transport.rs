//! @verify=P9.3.2 — the Google transport's exact wire, recorded by a local stub.
//!
//! The action suites replace the provider, so they prove the contract above the transport. This
//! binary proves the transport itself: the two token forms, the resumable `videos.insert` (initiate
//! then one PUT of the document's bytes), the `videos.update` body, `videos.delete`, and the
//! `videos.list` read-back the live proof uses. A local axum stub records every request; no
//! network leaves the box.
//!
//! The two properties the retraction scenario names are both here: a delete of a video the account
//! no longer holds (HTTP 404) is a success, and a delete the API refuses (403) is the typed
//! `Refused` the caller must see.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::to_bytes;
use axum::extract::{Request, State};
use axum::http::HeaderValue;
use axum::http::StatusCode;
use axum::http::header::LOCATION;
use axum::response::{IntoResponse, Response};
use conveyor_actions::integrations::youtube::GoogleTokenProvider;
use conveyor_actions::youtube::{SCOPES, UploadRequest, VideoState, YouTubeError, YouTubeProvider};
use serde_json::{Value, json};

/// The access token the stub's token endpoint answers.
const ACCESS: &str = "stub-access-token-must-never-escape";
/// The rotated refresh token the stub's exchange answers.
const ROTATED_REFRESH: &str = "stub-rotated-refresh";
/// The client id and secret the test presents.
const CLIENT_ID: &str = "parity-client.apps.googleusercontent.com";
const CLIENT_SECRET: &str = "client-secret-value";
const CONSENT_CODE: &str = "a-consent-code";
const REDIRECT_URI: &str = "https://conveyor.example/oauth/youtube";
/// The refresh token the test presents.
const REFRESH: &str = "an-existing-refresh-token";
/// The video the stub's `videos.insert` answers with.
const UPLOADED_VIDEO: &str = "uploaded-vid1";
/// The video the stub "holds" (a successful delete and a readable state).
const HELD_VIDEO: &str = "held-video01";
/// A video the stub reports absent: the delete answers 404.
const ABSENT_VIDEO: &str = "gone-video01";
/// A video the stub refuses to delete: the delete answers 403.
const FORBIDDEN_VIDEO: &str = "denied-vid01";
/// The document bytes sent as the video.
const VIDEO_BYTES: &[u8] = b"pretend this is an mp4";

/// One request the stub saw.
#[derive(Clone, Debug)]
struct Seen {
    method: String,
    path: String,
    query: HashMap<String, String>,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl Seen {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }

    fn form(&self) -> HashMap<String, String> {
        pairs(&String::from_utf8_lossy(&self.body))
    }

    fn query_value(&self, name: &str) -> Option<&str> {
        self.query.get(name).map(String::as_str)
    }

    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("a JSON request body")
    }
}

#[derive(Clone, Default)]
struct Stub {
    base: String,
    recorded: Arc<Mutex<Vec<Seen>>>,
    /// Whether the token endpoint itself reports `scope`.
    include_scope: bool,
    /// Whether the tokeninfo fallback reports `scope`.
    tokeninfo_has_scope: bool,
}

fn expected_scopes() -> Vec<String> {
    SCOPES.iter().map(|scope| (*scope).to_owned()).collect()
}

/// Split an `application/x-www-form-urlencoded` body or a query string into decoded pairs.
fn pairs(raw: &str) -> HashMap<String, String> {
    raw.split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (decode(key), decode(value))
        })
        .collect()
}

/// Percent-decode one form value; the stub only needs the percent escapes and `+`.
fn decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 3 <= bytes.len() => {
                match u8::from_str_radix(&value[index + 1..index + 3], 16) {
                    Ok(byte) => out.push(char::from(byte)),
                    Err(_) => out.push('%'),
                }
                index += 3;
            }
            b'+' => {
                out.push(' ');
                index += 1;
            }
            byte => {
                out.push(char::from(byte));
                index += 1;
            }
        }
    }
    out
}

async fn handler(State(stub): State<Stub>, request: Request) -> Response {
    let method = request.method().as_str().to_owned();
    let uri = request.uri().clone();
    let headers: HashMap<String, String> = request
        .headers()
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str().to_owned(), value.to_owned()))
        })
        .collect();
    let body = to_bytes(request.into_body(), usize::MAX)
        .await
        .unwrap_or_default()
        .to_vec();
    let path = uri.path().to_owned();
    let query = pairs(uri.query().unwrap_or(""));
    stub.recorded.lock().expect("record").push(Seen {
        method: method.clone(),
        path: path.clone(),
        query: query.clone(),
        headers,
        body: body.clone(),
    });

    match (method.as_str(), path.as_str()) {
        ("POST", "/token") => {
            let mut token = json!({
                "access_token": ACCESS,
                "refresh_token": ROTATED_REFRESH,
                "expires_in": 3_600,
            });
            if stub.include_scope {
                token["scope"] = json!(SCOPES.join(" "));
            }
            (StatusCode::OK, axum::Json(token)).into_response()
        }
        ("GET", "/tokeninfo") => {
            let body = if stub.tokeninfo_has_scope {
                json!({"scope": SCOPES.join(" ")})
            } else {
                json!({})
            };
            (StatusCode::OK, axum::Json(body)).into_response()
        }
        // 1. Initiate the resumable session: the answer's Location is where the bytes go.
        ("POST", "/upload/youtube/v3/videos") => {
            let mut response = (StatusCode::OK, axum::Json(json!({}))).into_response();
            let location = format!("{}/upload-session/session-1", stub.base);
            response.headers_mut().insert(
                LOCATION,
                location
                    .parse::<HeaderValue>()
                    .expect("a Location header value"),
            );
            response
        }
        // 2. The one PUT of the document's bytes.
        ("PUT", "/upload-session/session-1") => {
            (StatusCode::OK, axum::Json(json!({"id": UPLOADED_VIDEO}))).into_response()
        }
        ("PUT", "/youtube/v3/videos") => (StatusCode::OK, axum::Json(json!({}))).into_response(),
        ("GET", "/youtube/v3/videos") => {
            if query.get("id").map(String::as_str) == Some(HELD_VIDEO) {
                (
                    StatusCode::OK,
                    axum::Json(json!({
                        "items": [{
                            "id": HELD_VIDEO,
                            "status": {"privacyStatus": "unlisted"},
                        }],
                    })),
                )
                    .into_response()
            } else {
                // An absent video is an empty list, never an error.
                (StatusCode::OK, axum::Json(json!({"items": []}))).into_response()
            }
        }
        ("DELETE", "/youtube/v3/videos") => match query.get("id").map(String::as_str) {
            Some(HELD_VIDEO) => StatusCode::NO_CONTENT.into_response(),
            Some(FORBIDDEN_VIDEO) => StatusCode::FORBIDDEN.into_response(),
            // ABSENT_VIDEO, and anything else: the account does not hold it.
            _ => StatusCode::NOT_FOUND.into_response(),
        },
        _ => (
            StatusCode::NOT_FOUND,
            axum::Json(json!({"message": "no stub"})),
        )
            .into_response(),
    }
}

/// Start a local Google stub and return its base URL plus the stub state.
async fn spawn_stub(include_scope: bool, tokeninfo_has_scope: bool) -> (String, Stub) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the Google stub");
    let base = format!(
        "http://{}",
        listener.local_addr().expect("the stub's address")
    );
    let stub = Stub {
        base: base.clone(),
        include_scope,
        tokeninfo_has_scope,
        ..Stub::default()
    };
    let app = Router::new().fallback(handler).with_state(stub.clone());
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, stub)
}

#[tokio::test]
async fn the_google_transport_speaks_the_data_api_wire() {
    let (base, stub) = spawn_stub(true, false).await;

    let provider = GoogleTokenProvider::with_endpoints(
        format!("{base}/token"),
        format!("{base}/upload/youtube/v3/videos"),
        format!("{base}/youtube/v3/videos"),
    );

    // ── the two token forms ────────────────────────────────────────────────────────────────
    let exchanged = provider
        .exchange_code(CLIENT_ID, CLIENT_SECRET, CONSENT_CODE, REDIRECT_URI)
        .await
        .expect("the code exchange");
    assert_eq!(exchanged.access_token, ACCESS);
    assert_eq!(exchanged.refresh_token.as_deref(), Some(ROTATED_REFRESH));
    assert_eq!(exchanged.scopes, expected_scopes());

    let refreshed = provider
        .refresh(CLIENT_ID, CLIENT_SECRET, REFRESH)
        .await
        .expect("the refresh");
    assert_eq!(refreshed.access_token, ACCESS);
    assert_eq!(refreshed.scopes, expected_scopes());

    // ── one resumable upload: initiate, then one PUT of the exact bytes ─────────────────────
    let video_id = provider
        .upload(
            &exchanged.access_token,
            UploadRequest {
                title: "A parity video".into(),
                description: Some("what it shows".into()),
                privacy: "unlisted".into(),
                tags: vec!["parity".into(), "video".into()],
                publish_at: None,
                category_id: None,
                made_for_kids: None,
                notify_subscribers: None,
                content_type: "video/mp4".into(),
                bytes: VIDEO_BYTES.to_vec(),
            },
        )
        .await
        .expect("the upload");
    assert_eq!(video_id, UPLOADED_VIDEO);

    // ── the synchronous legs ──────────────────────────────────────────────────────────────
    provider
        .set_privacy(&exchanged.access_token, HELD_VIDEO, "unlisted")
        .await
        .expect("the privacy update");
    assert_eq!(
        provider
            .video_state(&exchanged.access_token, HELD_VIDEO)
            .await
            .expect("the state read"),
        Some(VideoState {
            privacy: "unlisted".into(),
        })
    );
    assert_eq!(
        provider
            .video_state(&exchanged.access_token, ABSENT_VIDEO)
            .await
            .expect("the absent read"),
        None,
        "an empty list is the absent video"
    );

    // A held video deletes; an absent video's 404 is still a retraction; a refused delete is the
    // typed refusal, never a false success.
    provider
        .retract(&exchanged.access_token, HELD_VIDEO)
        .await
        .expect("the delete");
    provider
        .retract(&exchanged.access_token, ABSENT_VIDEO)
        .await
        .expect("404 is the idempotent retraction");
    assert_eq!(
        provider
            .retract(&exchanged.access_token, FORBIDDEN_VIDEO)
            .await
            .expect_err("403 is a refusal"),
        YouTubeError::Refused { status: 403 }
    );

    // ── the recorded wire ──────────────────────────────────────────────────────────────────
    let recorded = stub.recorded.lock().expect("recorded").clone();

    let tokens: Vec<&Seen> = recorded.iter().filter(|see| see.path == "/token").collect();
    assert_eq!(tokens.len(), 2, "the exchange and the refresh");
    let exchange = tokens[0].form();
    assert_eq!(
        exchange.get("grant_type").map(String::as_str),
        Some("authorization_code")
    );
    assert_eq!(exchange.get("code").map(String::as_str), Some(CONSENT_CODE));
    assert_eq!(
        exchange.get("redirect_uri").map(String::as_str),
        Some(REDIRECT_URI)
    );
    assert_eq!(
        exchange.get("client_id").map(String::as_str),
        Some(CLIENT_ID)
    );
    assert_eq!(
        exchange.get("client_secret").map(String::as_str),
        Some(CLIENT_SECRET)
    );
    let refresh = tokens[1].form();
    assert_eq!(
        refresh.get("grant_type").map(String::as_str),
        Some("refresh_token")
    );
    assert_eq!(
        refresh.get("refresh_token").map(String::as_str),
        Some(REFRESH)
    );

    let initiated = recorded
        .iter()
        .find(|see| see.method == "POST" && see.path == "/upload/youtube/v3/videos")
        .expect("the resumable initiate");
    assert_eq!(
        initiated.query_value("uploadType"),
        Some("resumable"),
        "{:?}",
        initiated.query
    );
    assert_eq!(
        initiated.query_value("part"),
        Some("snippet,status"),
        "{:?}",
        initiated.query
    );
    let bearer = format!("Bearer {ACCESS}");
    let content_length = VIDEO_BYTES.len().to_string();
    assert_eq!(initiated.header("authorization"), Some(bearer.as_str()));
    assert_eq!(initiated.header("x-upload-content-type"), Some("video/mp4"));
    assert_eq!(
        initiated.header("x-upload-content-length"),
        Some(content_length.as_str())
    );
    let metadata = initiated.json();
    assert_eq!(metadata.as_object().expect("an object").len(), 2);
    assert_eq!(metadata["snippet"]["title"], "A parity video");
    assert_eq!(metadata["snippet"]["categoryId"], "22");
    assert_eq!(metadata["snippet"]["description"], "what it shows");
    assert_eq!(metadata["snippet"]["tags"], json!(["parity", "video"]));
    assert_eq!(metadata["status"]["privacyStatus"], "unlisted");

    let put = recorded
        .iter()
        .find(|see| see.method == "PUT" && see.path == "/upload-session/session-1")
        .expect("the byte PUT");
    assert_eq!(put.header("authorization"), Some(bearer.as_str()));
    assert_eq!(put.header("content-type"), Some("video/mp4"));
    assert_eq!(put.body, VIDEO_BYTES, "the document's exact bytes are sent");

    let privacy = recorded
        .iter()
        .find(|see| see.method == "PUT" && see.path == "/youtube/v3/videos")
        .expect("the privacy update");
    assert_eq!(privacy.query_value("part"), Some("status"));
    assert_eq!(privacy.header("authorization"), Some(bearer.as_str()));
    assert_eq!(
        privacy.json(),
        json!({"id": HELD_VIDEO, "status": {"privacyStatus": "unlisted"}})
    );

    let deletes: Vec<&Seen> = recorded
        .iter()
        .filter(|see| see.method == "DELETE")
        .collect();
    assert_eq!(deletes.len(), 3, "held, absent and refused");
    for (see, id) in deletes
        .iter()
        .zip([HELD_VIDEO, ABSENT_VIDEO, FORBIDDEN_VIDEO])
    {
        assert_eq!(see.query_value("id"), Some(id));
        assert_eq!(see.header("authorization"), Some(bearer.as_str()));
    }

    let reads: Vec<&Seen> = recorded
        .iter()
        .filter(|see| see.method == "GET" && see.path == "/youtube/v3/videos")
        .collect();
    assert_eq!(reads.len(), 2, "the held read and the absent read");
    assert_eq!(reads[0].query_value("part"), Some("status"));
    assert_eq!(reads[0].query_value("id"), Some(HELD_VIDEO));
    assert_eq!(reads[1].query_value("id"), Some(ABSENT_VIDEO));
}

/// A token response that omits `scope` is verified through the bounded tokeninfo call.
#[tokio::test]
async fn a_scope_less_token_response_is_verified_through_tokeninfo() {
    let (base, stub) = spawn_stub(false, true).await;
    let provider = GoogleTokenProvider::with_endpoints(
        format!("{base}/token"),
        format!("{base}/upload/youtube/v3/videos"),
        format!("{base}/youtube/v3/videos"),
    )
    .with_tokeninfo_url(format!("{base}/tokeninfo"));

    let refreshed = provider
        .refresh(CLIENT_ID, CLIENT_SECRET, REFRESH)
        .await
        .expect("the refresh through tokeninfo");
    assert_eq!(refreshed.scopes, expected_scopes());

    let recorded = stub.recorded.lock().expect("recorded").clone();
    let tokeninfo = recorded
        .iter()
        .find(|see| see.method == "GET" && see.path == "/tokeninfo")
        .expect("the tokeninfo fallback");
    assert_eq!(tokeninfo.query_value("access_token"), Some(ACCESS));
}

/// Without a scope in either response the transport refuses instead of accepting an unverified
/// grant.
#[tokio::test]
async fn a_scope_less_token_response_without_tokeninfo_scopes_is_refused() {
    let (base, _stub) = spawn_stub(false, false).await;
    let provider = GoogleTokenProvider::with_endpoints(
        format!("{base}/token"),
        format!("{base}/upload/youtube/v3/videos"),
        format!("{base}/youtube/v3/videos"),
    )
    .with_tokeninfo_url(format!("{base}/tokeninfo"));

    let refused = provider
        .refresh(CLIENT_ID, CLIENT_SECRET, REFRESH)
        .await
        .expect_err("an unverified grant must be refused");
    assert_eq!(refused, YouTubeError::ScopeUnverified);
}
