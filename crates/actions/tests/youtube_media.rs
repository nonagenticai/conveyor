//! @verify=UNBLOCK.6 @verify=UNBLOCK.7
//!
//! #3059 P4 — YouTube media capabilities, large video uploads and actionable Google errors.
//!
//! Three scenarios:
//!
//! * `youtube_media_actions_and_error_reason` — the action layer reaches the new provider calls
//!   (thumbnail, caption, playlist, scheduling metadata, metadata update, status read-back) and
//!   the real Google transport sends the exact YouTube Data API v3 requests against a local axum
//!   stub; Google error JSON yields the safe reason and the retryable/reconnect/permission
//!   classification without leaking a credential.
//! * `large_video_upload_limits_and_validation` — a >16 MiB `video/mp4` document is stored
//!   through the real `documents.create` route (the route-specific envelope accepts it), the
//!   upload job is queued, non-video documents are refused by name, and `produce.package`'s scan
//!   skips binary MP4 bytes while still scanning JSON/text/captions.
//! * `youtube_video_update_reads_merges_and_writes_snippet` — a partial metadata update reads the
//!   current snippet, merges the supplied fields over it, sends the complete snippet on PUT and
//!   returns the effective values; an absent video is refused before any write.

use crate::support;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, Once, OnceLock};

use axum::Router;
use axum::body::to_bytes;
use axum::extract::{Request, State};
use axum::http::header::LOCATION;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use chrono::{DateTime, Utc};
use conveyor_actions::integrations::youtube::GoogleTokenProvider;
use conveyor_actions::youtube::{
    CaptionRequest, ProviderFuture, SCOPES, TokenSet, UploadRequest, VideoSnippet, VideoState,
    VideoUpdateRequest, YouTubeError, YouTubeProvider, install_provider,
};
use serde_json::{Value, json};

static SERIAL: Mutex<()> = Mutex::new(());

const TOKEN: &str = "dev:alice";
const CLIENT_ID: &str = "media-client.apps.googleusercontent.com";
const CLIENT_SECRET: &str = "media-client-secret-must-not-leak";
const REDIRECT_URI: &str = "https://conveyor.example/oauth/youtube";
const STUB_ACCESS: &str = "media-access-token-must-not-leak";
const STUB_REFRESH: &str = "media-refresh-token-must-not-leak";
const STUB_VIDEO: &str = "dQw4w9WgXcQ";
const WIRE_VIDEO: &str = "wirevideo01";
const WIRE_CAPTION: &str = "wire-cap01";
const WIRE_PLAYLIST_ITEM: &str = "wire-pli01";

fn stub_expiry() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2027-01-01T00:00:00Z")
        .expect("a fixed timestamp")
        .with_timezone(&Utc)
}

fn full_scopes() -> Vec<String> {
    SCOPES.iter().map(|scope| (*scope).to_owned()).collect()
}

/// One provider call the action-layer stub saw.
fn stub_calls() -> &'static Mutex<Vec<Value>> {
    static CALLS: OnceLock<Mutex<Vec<Value>>> = OnceLock::new();
    CALLS.get_or_init(|| Mutex::new(Vec::new()))
}

fn record(call: Value) {
    stub_calls().lock().expect("the stub log").push(call);
}

fn take_calls() -> Vec<Value> {
    std::mem::take(&mut *stub_calls().lock().expect("the stub log"))
}

/// The provider every action in this binary reaches. Quota/rate/auth/permission refusals are
/// keyed by the video id so the action-error mapping is exercised without a network call.
struct MediaStubProvider;

impl YouTubeProvider for MediaStubProvider {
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
                scopes: full_scopes(),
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
                scopes: full_scopes(),
            })
        })
    }

    fn upload<'a>(
        &'a self,
        _access_token: &'a str,
        request: UploadRequest,
    ) -> ProviderFuture<'a, String> {
        Box::pin(async move {
            record(json!({
                "kind": "upload",
                "title": request.title,
                "privacy": request.privacy,
                "publish_at": request.publish_at,
                "category_id": request.category_id,
                "made_for_kids": request.made_for_kids,
                "notify_subscribers": request.notify_subscribers,
                "content_type": request.content_type,
                "bytes_len": request.bytes.len(),
            }));
            Ok(STUB_VIDEO.into())
        })
    }

    fn set_privacy<'a>(
        &'a self,
        _access_token: &'a str,
        video_id: &'a str,
        privacy: &'a str,
    ) -> ProviderFuture<'a, ()> {
        let video_id = video_id.to_owned();
        let privacy = privacy.to_owned();
        Box::pin(async move {
            match video_id.as_str() {
                "quota-video" => {
                    return Err(YouTubeError::Google {
                        status: 403,
                        reason: Some("quotaExceeded".into()),
                        message: Some(
                            "The request cannot be completed because you have exceeded your quota."
                                .into(),
                        ),
                    });
                }
                "auth-video" => {
                    return Err(YouTubeError::Google {
                        status: 401,
                        reason: Some("authError".into()),
                        message: Some("Invalid Credentials".into()),
                    });
                }
                "perm-video" => {
                    return Err(YouTubeError::Google {
                        status: 403,
                        reason: Some("insufficientPermissions".into()),
                        message: Some("Insufficient Permission".into()),
                    });
                }
                _ => {}
            }
            record(json!({"kind": "privacy", "video_id": video_id, "privacy": privacy}));
            Ok(())
        })
    }

    fn retract<'a>(&'a self, _access_token: &'a str, video_id: &'a str) -> ProviderFuture<'a, ()> {
        let video_id = video_id.to_owned();
        Box::pin(async move {
            record(json!({"kind": "retract", "video_id": video_id}));
            Ok(())
        })
    }

    fn video_state<'a>(
        &'a self,
        _access_token: &'a str,
        video_id: &'a str,
    ) -> ProviderFuture<'a, Option<VideoState>> {
        let state = (video_id == STUB_VIDEO).then(|| VideoState {
            privacy: "private".into(),
        });
        Box::pin(async move { Ok(state) })
    }

    fn video_snippet<'a>(
        &'a self,
        _access_token: &'a str,
        video_id: &'a str,
    ) -> ProviderFuture<'a, Option<VideoSnippet>> {
        let video_id = video_id.to_owned();
        Box::pin(async move {
            if video_id == STUB_VIDEO {
                record(json!({"kind": "snippet_read", "video_id": video_id}));
                return Ok(Some(VideoSnippet {
                    title: "Original title".into(),
                    description: Some("Original description".into()),
                    tags: Some(vec!["original".into()]),
                    category_id: "22".into(),
                }));
            }
            if video_id == "quota-video" {
                return Err(YouTubeError::Google {
                    status: 403,
                    reason: Some("quotaExceeded".into()),
                    message: Some(
                        "The request cannot be completed because you have exceeded your quota."
                            .into(),
                    ),
                });
            }
            Ok(None)
        })
    }

    fn set_thumbnail<'a>(
        &'a self,
        _access_token: &'a str,
        video_id: &'a str,
        content_type: &'a str,
        bytes: Vec<u8>,
    ) -> ProviderFuture<'a, ()> {
        record(json!({
            "kind": "thumbnail",
            "video_id": video_id,
            "content_type": content_type,
            "bytes_len": bytes.len(),
        }));
        Box::pin(async move { Ok(()) })
    }

    fn insert_caption<'a>(
        &'a self,
        _access_token: &'a str,
        request: CaptionRequest,
    ) -> ProviderFuture<'a, String> {
        record(json!({
            "kind": "caption",
            "video_id": request.video_id,
            "language": request.language,
            "name": request.name,
            "content_type": request.content_type,
            "bytes_len": request.bytes.len(),
        }));
        Box::pin(async move { Ok("cap-0001".into()) })
    }

    fn add_to_playlist<'a>(
        &'a self,
        _access_token: &'a str,
        playlist_id: &'a str,
        video_id: &'a str,
    ) -> ProviderFuture<'a, String> {
        record(json!({
            "kind": "playlist",
            "playlist_id": playlist_id,
            "video_id": video_id,
        }));
        Box::pin(async move { Ok("pli-0001".into()) })
    }

    fn update_video<'a>(
        &'a self,
        _access_token: &'a str,
        request: VideoUpdateRequest,
    ) -> ProviderFuture<'a, ()> {
        record(json!({
            "kind": "update",
            "video_id": request.video_id,
            "title": request.title,
            "description": request.description,
            "tags": request.tags,
            "category_id": request.category_id,
        }));
        Box::pin(async move { Ok(()) })
    }

    fn revoke<'a>(&'a self, _refresh_token: &'a str) -> ProviderFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }
}

fn install_stub() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        assert!(
            install_provider(Box::new(MediaStubProvider)),
            "the media stub provider is installed once per test binary"
        );
    });
}

// ── local Google transport stub ─────────────────────────────────────────────────────────────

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

    fn query_value(&self, name: &str) -> Option<&str> {
        self.query.get(name).map(String::as_str)
    }

    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

#[derive(Clone, Default)]
struct WireStub {
    base: String,
    recorded: Arc<Mutex<Vec<Seen>>>,
}

fn decode_query(value: &str) -> String {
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

fn pairs(raw: &str) -> HashMap<String, String> {
    raw.split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (decode_query(key), decode_query(value))
        })
        .collect()
}

async fn wire_handler(State(stub): State<WireStub>, request: Request) -> Response {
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

    let json_body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let body_id = json_body.get("id").and_then(Value::as_str).unwrap_or("");
    match (method.as_str(), path.as_str()) {
        ("POST", "/token") => (
            StatusCode::OK,
            axum::Json(json!({
                "access_token": STUB_ACCESS,
                "refresh_token": STUB_REFRESH,
                "expires_in": 3600,
                "scope": SCOPES.join(" "),
            })),
        )
            .into_response(),
        ("POST", "/upload/youtube/v3/videos") => {
            let mut response = (StatusCode::OK, axum::Json(json!({}))).into_response();
            let location = format!("{}/upload-session/session-1", stub.base);
            response.headers_mut().insert(
                LOCATION,
                location.parse::<HeaderValue>().expect("Location header"),
            );
            response
        }
        ("PUT", "/upload-session/session-1") => (
            StatusCode::OK,
            axum::Json(json!({"id": WIRE_VIDEO})),
        )
            .into_response(),
        ("POST", "/upload/youtube/v3/thumbnails/set") => {
            (StatusCode::OK, axum::Json(json!({}))).into_response()
        }
        ("POST", "/upload/youtube/v3/captions") => (
            StatusCode::OK,
            axum::Json(json!({"id": WIRE_CAPTION})),
        )
            .into_response(),
        ("POST", "/youtube/v3/playlistItems") => (
            StatusCode::OK,
            axum::Json(json!({"id": WIRE_PLAYLIST_ITEM})),
        )
            .into_response(),
        ("PUT", "/youtube/v3/videos") => match body_id {
            "quota-video" => (
                StatusCode::FORBIDDEN,
                axum::Json(json!({
                    "error": {
                        "code": 403,
                        "message": "The request cannot be completed because you have exceeded your quota.",
                        "errors": [{"reason": "quotaExceeded", "message": "Quota exceeded"}]
                    }
                })),
            )
                .into_response(),
            "auth-video" => (
                StatusCode::UNAUTHORIZED,
                axum::Json(json!({
                    "error": {
                        "code": 401,
                        "message": "Invalid Credentials",
                        "errors": [{"reason": "authError", "message": "Invalid Credentials"}]
                    }
                })),
            )
                .into_response(),
            "perm-video" => (
                StatusCode::FORBIDDEN,
                axum::Json(json!({
                    "error": {
                        "code": 403,
                        "message": "The request is not authorized",
                        "errors": [{"reason": "insufficientPermissions", "message": "Insufficient Permission"}]
                    }
                })),
            )
                .into_response(),
            _ => (StatusCode::OK, axum::Json(json!({}))).into_response(),
        },
        ("GET", "/youtube/v3/videos") => {
            let part = query.get("part").map(String::as_str);
            let id = query.get("id").map(String::as_str);
            match (part, id) {
                (Some("status"), Some("status-video")) => (
                    StatusCode::OK,
                    axum::Json(json!({
                        "items": [{"id": "status-video", "status": {"privacyStatus": "unlisted"}}],
                    })),
                )
                    .into_response(),
                (Some("snippet"), Some(STUB_VIDEO)) => (
                    StatusCode::OK,
                    axum::Json(json!({
                        "items": [{
                            "id": STUB_VIDEO,
                            "snippet": {
                                "title": "Original title",
                                "description": "Original description",
                                "tags": ["original"],
                                "categoryId": "22"
                            }
                        }],
                    })),
                )
                    .into_response(),
                _ => (StatusCode::OK, axum::Json(json!({"items": []}))).into_response(),
            }
        }
        ("POST", "/revoke") => (StatusCode::OK, axum::Json(json!({}))).into_response(),
        _ => (
            StatusCode::NOT_FOUND,
            axum::Json(json!({"message": "no stub route"})),
        )
            .into_response(),
    }
}

// ── shared test helpers ─────────────────────────────────────────────────────────────────────

fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0u8; 64];
    bytes[0..4].copy_from_slice(&[0, 0, 0, 24]);
    bytes[4..8].copy_from_slice(b"ftyp");
    bytes[8..12].copy_from_slice(b"isom");
    bytes
}

fn png_bytes() -> Vec<u8> {
    vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13]
}

fn encode_base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

async fn upload_document(
    running: &support::Running,
    title: &str,
    content_type: &str,
    bytes: &[u8],
) -> (String, Value) {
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
    let id = body["output"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("document id in {body}"))
        .to_owned();
    (id, body)
}

async fn connect_channel(running: &support::Running) {
    let (status, body) = running
        .invoke(
            "youtube.client_set",
            TOKEN,
            json!({"client_id": CLIENT_ID, "client_secret": CLIENT_SECRET}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "youtube.connect",
            TOKEN,
            json!({"code": "a-consent-code", "redirect_uri": REDIRECT_URI}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

// ── UNBLOCK.6 ───────────────────────────────────────────────────────────────────────────────

// @verify=UNBLOCK.6
#[test]
fn youtube_media_actions_and_error_reason() {
    let _serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("a test runtime");
    runtime.block_on(async {
        install_stub();
        take_calls();
        let pg = support::Pg::fresh().await;
        support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        connect_channel(&running).await;

        let (video_doc, _) = upload_document(&running, "Film", "video/mp4", &tiny_mp4()).await;
        let (thumb_doc, _) =
            upload_document(&running, "Thumbnail", "image/png", &png_bytes()).await;
        let caption_bytes = b"WEBVTT\n\n00:00.000 --> 00:01.000\nHello\n";
        let (caption_doc, _) =
            upload_document(&running, "Captions", "text/vtt", caption_bytes).await;

        // ── scheduling metadata on upload ────────────────────────────────────────────────
        let (status, body) = running
            .invoke(
                "youtube.upload",
                TOKEN,
                json!({
                    "document_id": video_doc,
                    "title": "Scheduled film",
                    "description": "with schedule metadata",
                    "privacy": "private",
                    "tags": ["film", "schedule"],
                    "publish_at": "2027-01-01T12:00:00+00:00",
                    "category_id": "27",
                    "made_for_kids": false,
                    "notify_subscribers": true,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
        let job_id = body["output"]["job_id"]
            .as_str()
            .expect("upload job id")
            .to_owned();
        let (kind, payload): (String, Value) =
            sqlx::query_as("SELECT kind, payload FROM job WHERE id = $1")
                .bind(uuid::Uuid::parse_str(&job_id).expect("job uuid"))
                .fetch_one(&pg.super_pool)
                .await
                .expect("the upload job");
        assert_eq!(kind, "youtube.upload");
        assert_eq!(payload["params"]["publish_at"], "2027-01-01T12:00:00Z");
        assert_eq!(payload["params"]["category_id"], "27");
        assert_eq!(payload["params"]["made_for_kids"], false);
        assert_eq!(payload["params"]["notify_subscribers"], true);

        // A scheduled upload must be private; the refusal is field-scoped.
        let (status, body) = running
            .invoke(
                "youtube.upload",
                TOKEN,
                json!({
                    "document_id": video_doc,
                    "title": "Not private",
                    "privacy": "unlisted",
                    "publish_at": "2027-01-01T12:00:00Z",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{body}");
        assert_eq!(body["errors"][0]["field"], "publish_at", "{body}");

        // ── thumbnail, caption, playlist, metadata update, status read-back ──────────────
        let (status, body) = running
            .invoke(
                "youtube.thumbnail",
                TOKEN,
                json!({"video_id": STUB_VIDEO, "document_id": thumb_doc}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "thumbnail: {body}");
        assert_eq!(body["output"]["thumbnail_set"], true);
        assert_eq!(body["output"]["video_id"], STUB_VIDEO);
        assert_eq!(body["output"]["content_type"], "image/png");
        assert_eq!(body["output"]["document_id"], thumb_doc.as_str());

        let (status, body) = running
            .invoke(
                "youtube.caption",
                TOKEN,
                json!({
                    "video_id": STUB_VIDEO,
                    "document_id": caption_doc,
                    "language": "en",
                    "name": "English",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "caption: {body}");
        assert_eq!(body["output"]["caption_id"], "cap-0001");
        assert_eq!(body["output"]["language"], "en");
        assert_eq!(body["output"]["name"], "English");
        assert_eq!(body["output"]["content_type"], "text/vtt");

        let (status, body) = running
            .invoke(
                "youtube.playlist_add",
                TOKEN,
                json!({"playlist_id": "PL1234567890", "video_id": STUB_VIDEO}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "playlist_add: {body}");
        assert_eq!(body["output"]["playlist_id"], "PL1234567890");
        assert_eq!(body["output"]["playlist_item_id"], "pli-0001");

        let (status, body) = running
            .invoke(
                "youtube.video_update",
                TOKEN,
                json!({
                    "video_id": STUB_VIDEO,
                    "title": "Updated title",
                    "description": "Updated description",
                    "tags": ["updated"],
                    "category_id": "22",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "video_update: {body}");
        assert_eq!(body["output"]["updated"], true);
        assert_eq!(body["output"]["title"], "Updated title");
        assert_eq!(body["output"]["tags"], json!(["updated"]));

        let (status, body) = running
            .invoke(
                "youtube.video_status",
                TOKEN,
                json!({"video_id": STUB_VIDEO}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "video_status: {body}");
        assert_eq!(body["output"]["exists"], true);
        assert_eq!(body["output"]["privacy"], "private");

        // ── the provider calls the action layer made ─────────────────────────────────────
        let calls = take_calls();
        assert!(
            calls.iter().any(|call| call["kind"] == "thumbnail"
                && call["video_id"] == STUB_VIDEO
                && call["content_type"] == "image/png"),
            "{calls:?}"
        );
        assert!(
            calls.iter().any(|call| call["kind"] == "caption"
                && call["language"] == "en"
                && call["name"] == "English"
                && call["content_type"] == "text/vtt"),
            "{calls:?}"
        );
        assert!(
            calls.iter().any(|call| call["kind"] == "playlist"
                && call["playlist_id"] == "PL1234567890"
                && call["video_id"] == STUB_VIDEO),
            "{calls:?}"
        );
        assert!(
            calls.iter().any(|call| call["kind"] == "update"
                && call["title"] == "Updated title"
                && call["category_id"] == "22"),
            "{calls:?}"
        );

        // ── action error mapping: safe reason, retryable classification, no secret ───────
        let (status, body) = running
            .invoke(
                "youtube.privacy",
                TOKEN,
                json!({"video_id": "quota-video", "privacy": "private"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 502, "quota refusal: {body}");
        assert_eq!(body["type"], "youtube-quota-exceeded", "{body}");
        let text = body.to_string();
        assert!(text.contains("quotaExceeded"), "{text}");
        assert!(text.contains("exceeded your quota"), "{text}");
        assert!(
            !text.contains(STUB_ACCESS),
            "the access token leaked: {text}"
        );
        assert!(
            !text.contains(STUB_REFRESH),
            "the refresh token leaked: {text}"
        );
        assert!(
            !text.contains(CLIENT_SECRET),
            "the client secret leaked: {text}"
        );

        let (status, body) = running
            .invoke(
                "youtube.privacy",
                TOKEN,
                json!({"video_id": "auth-video", "privacy": "private"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 401, "auth refusal: {body}");
        assert_eq!(body["type"], "youtube-reconnect-required", "{body}");

        let (status, body) = running
            .invoke(
                "youtube.privacy",
                TOKEN,
                json!({"video_id": "perm-video", "privacy": "private"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 403, "permission refusal: {body}");
        assert_eq!(body["type"], "youtube-permission-denied", "{body}");

        // ── the real Google transport against a local axum stub ──────────────────────────
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the Google stub");
        let wire_base = format!(
            "http://{}",
            listener.local_addr().expect("the stub's address")
        );
        let wire_stub = WireStub {
            base: wire_base.clone(),
            ..WireStub::default()
        };
        let app = Router::new()
            .fallback(wire_handler)
            .with_state(wire_stub.clone());
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        let provider = GoogleTokenProvider::with_endpoints(
            format!("{wire_base}/token"),
            format!("{wire_base}/upload/youtube/v3/videos"),
            format!("{wire_base}/youtube/v3/videos"),
        )
        .with_media_endpoints(
            format!("{wire_base}/upload/youtube/v3/thumbnails/set"),
            format!("{wire_base}/upload/youtube/v3/captions"),
            format!("{wire_base}/youtube/v3/playlistItems"),
        )
        .with_revoke_url(format!("{wire_base}/revoke"));

        // Scheduling metadata over the wire.
        let uploaded = provider
            .upload(
                STUB_ACCESS,
                UploadRequest {
                    title: "Wire scheduled".into(),
                    description: Some("wire description".into()),
                    privacy: "private".into(),
                    tags: vec!["wire".into()],
                    publish_at: Some("2027-01-01T12:00:00Z".into()),
                    category_id: Some("27".into()),
                    made_for_kids: Some(false),
                    notify_subscribers: Some(true),
                    content_type: "video/mp4".into(),
                    bytes: tiny_mp4(),
                },
            )
            .await
            .expect("wire upload");
        assert_eq!(uploaded, WIRE_VIDEO);

        provider
            .set_thumbnail(STUB_ACCESS, STUB_VIDEO, "image/png", png_bytes())
            .await
            .expect("wire thumbnail");
        let caption_id = provider
            .insert_caption(
                STUB_ACCESS,
                CaptionRequest {
                    video_id: STUB_VIDEO.into(),
                    language: "en".into(),
                    name: Some("English".into()),
                    content_type: "text/vtt".into(),
                    bytes: caption_bytes.to_vec(),
                },
            )
            .await
            .expect("wire caption");
        assert_eq!(caption_id, WIRE_CAPTION);
        let playlist_item = provider
            .add_to_playlist(STUB_ACCESS, "PL1234567890", STUB_VIDEO)
            .await
            .expect("wire playlist insert");
        assert_eq!(playlist_item, WIRE_PLAYLIST_ITEM);
        provider
            .update_video(
                STUB_ACCESS,
                VideoUpdateRequest {
                    video_id: STUB_VIDEO.into(),
                    title: Some("Wire updated".into()),
                    description: Some("wire desc".into()),
                    tags: Some(vec!["wire".into()]),
                    category_id: Some("24".into()),
                },
            )
            .await
            .expect("wire video update");
        assert_eq!(
            provider
                .video_state(STUB_ACCESS, "status-video")
                .await
                .expect("wire state"),
            Some(VideoState {
                privacy: "unlisted".into(),
            })
        );
        provider.revoke(STUB_ACCESS).await.expect("wire revoke");

        // Google error JSON: quota/rate/transient retryable; auth/permission distinct.
        let quota = provider
            .update_video(
                STUB_ACCESS,
                VideoUpdateRequest {
                    video_id: "quota-video".into(),
                    title: Some("quota".into()),
                    description: None,
                    tags: None,
                    category_id: None,
                },
            )
            .await
            .expect_err("quota refusal");
        assert_eq!(quota.google_reason(), Some("quotaExceeded"));
        assert!(
            quota
                .google_message()
                .is_some_and(|message| message.contains("exceeded your quota")),
            "{quota:?}"
        );
        assert!(quota.is_retryable(), "{quota:?}");
        assert_eq!(quota.code(), "youtube-quota-exceeded");

        let auth = provider
            .set_privacy(STUB_ACCESS, "auth-video", "private")
            .await
            .expect_err("auth refusal");
        assert_eq!(auth.google_reason(), Some("authError"));
        assert!(auth.requires_reconnect(), "{auth:?}");
        assert!(!auth.is_retryable());

        let permission = provider
            .update_video(
                STUB_ACCESS,
                VideoUpdateRequest {
                    video_id: "perm-video".into(),
                    title: Some("perm".into()),
                    description: None,
                    tags: None,
                    category_id: None,
                },
            )
            .await
            .expect_err("permission refusal");
        assert_eq!(permission.google_reason(), Some("insufficientPermissions"));
        assert!(permission.is_permission_denied(), "{permission:?}");
        assert!(!permission.is_retryable());

        // ── the recorded wire ────────────────────────────────────────────────────────────
        let recorded = wire_stub.recorded.lock().expect("recorded").clone();
        let bearer = format!("Bearer {STUB_ACCESS}");
        let initiation = recorded
            .iter()
            .find(|see| see.method == "POST" && see.path == "/upload/youtube/v3/videos")
            .expect("the resumable initiate");
        assert_eq!(initiation.query_value("uploadType"), Some("resumable"));
        assert_eq!(initiation.query_value("part"), Some("snippet,status"));
        assert_eq!(initiation.query_value("notifySubscribers"), Some("true"));
        assert_eq!(initiation.header("authorization"), Some(bearer.as_str()));
        let metadata = initiation.json();
        assert_eq!(metadata["snippet"]["title"], "Wire scheduled");
        assert_eq!(metadata["snippet"]["categoryId"], "27");
        assert_eq!(metadata["status"]["privacyStatus"], "private");
        assert_eq!(metadata["status"]["publishAt"], "2027-01-01T12:00:00Z");
        assert_eq!(metadata["status"]["selfDeclaredMadeForKids"], false);

        let thumbnail = recorded
            .iter()
            .find(|see| see.method == "POST" && see.path == "/upload/youtube/v3/thumbnails/set")
            .expect("the thumbnail upload");
        assert_eq!(thumbnail.query_value("videoId"), Some(STUB_VIDEO));
        assert_eq!(thumbnail.query_value("uploadType"), Some("multipart"));
        assert_eq!(thumbnail.header("authorization"), Some(bearer.as_str()));
        assert!(
            thumbnail
                .header("content-type")
                .is_some_and(|value| value.starts_with("multipart/related; boundary=")),
            "{:?}",
            thumbnail.headers
        );
        let thumbnail_body = thumbnail.text();
        assert!(
            thumbnail_body.contains("\"videoId\":\"dQw4w9WgXcQ\""),
            "{thumbnail_body}"
        );
        assert!(
            thumbnail_body.contains("Content-Type: image/png"),
            "{thumbnail_body}"
        );

        let caption = recorded
            .iter()
            .find(|see| see.method == "POST" && see.path == "/upload/youtube/v3/captions")
            .expect("the caption insert");
        assert_eq!(caption.query_value("part"), Some("snippet"));
        assert_eq!(caption.query_value("uploadType"), Some("multipart"));
        assert_eq!(caption.header("authorization"), Some(bearer.as_str()));
        let caption_body = caption.text();
        assert!(
            caption_body.contains("\"videoId\":\"dQw4w9WgXcQ\""),
            "{caption_body}"
        );
        assert!(
            caption_body.contains("\"language\":\"en\""),
            "{caption_body}"
        );
        assert!(
            caption_body.contains("\"name\":\"English\""),
            "{caption_body}"
        );
        assert!(
            caption_body.contains("Content-Type: text/vtt"),
            "{caption_body}"
        );
        assert!(caption_body.contains("WEBVTT"), "{caption_body}");

        let playlist = recorded
            .iter()
            .find(|see| see.method == "POST" && see.path == "/youtube/v3/playlistItems")
            .expect("the playlist insert");
        assert_eq!(playlist.query_value("part"), Some("snippet"));
        assert_eq!(playlist.header("authorization"), Some(bearer.as_str()));
        assert_eq!(
            playlist.json()["snippet"]["playlistId"],
            "PL1234567890",
            "{}",
            playlist.json()
        );
        assert_eq!(
            playlist.json()["snippet"]["resourceId"]["videoId"],
            STUB_VIDEO,
            "{}",
            playlist.json()
        );
        assert_eq!(
            playlist.json()["snippet"]["resourceId"]["kind"],
            "youtube#video"
        );

        let update = recorded
            .iter()
            .find(|see| {
                see.method == "PUT"
                    && see.path == "/youtube/v3/videos"
                    && see.json()["id"] == STUB_VIDEO
            })
            .expect("the metadata update");
        assert_eq!(update.query_value("part"), Some("snippet"));
        assert_eq!(update.header("authorization"), Some(bearer.as_str()));
        assert_eq!(update.json()["snippet"]["title"], "Wire updated");
        assert_eq!(update.json()["snippet"]["description"], "wire desc");
        assert_eq!(update.json()["snippet"]["tags"], json!(["wire"]));
        assert_eq!(update.json()["snippet"]["categoryId"], "24");

        let state = recorded
            .iter()
            .find(|see| see.method == "GET" && see.path == "/youtube/v3/videos")
            .expect("the status read");
        assert_eq!(state.query_value("part"), Some("status"));
        assert_eq!(state.query_value("id"), Some("status-video"));
        assert_eq!(state.header("authorization"), Some(bearer.as_str()));

        let revoke = recorded
            .iter()
            .find(|see| see.method == "POST" && see.path == "/revoke")
            .expect("the revoke call");
        assert!(revoke.text().contains("token_type_hint=refresh_token"));

        running.shutdown().await;
    });
}

// ── UNBLOCK.7 ───────────────────────────────────────────────────────────────────────────────

// @verify=UNBLOCK.7
#[test]
fn large_video_upload_limits_and_validation() {
    let _serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("a test runtime");
    runtime.block_on(async {
        install_stub();
        take_calls();
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        connect_channel(&running).await;

        // A 17 MiB MP4 with bytes that would trip the secret/private-reference scan if they were
        // decoded as text: the content is valid video/mp4 (the ISO-BMFF ftyp box is intact).
        let video_len = 17 * 1024 * 1024;
        let mut video_bytes = vec![0u8; video_len];
        video_bytes[0..4].copy_from_slice(&[0, 0, 0, 24]);
        video_bytes[4..8].copy_from_slice(b"ftyp");
        video_bytes[8..12].copy_from_slice(b"isom");
        let hidden = b"password=hunter2 /Users/alice http://user:pass@host.example/x";
        video_bytes[1024..1024 + hidden.len()].copy_from_slice(hidden);

        // Accepted through the real route: the route-specific body envelope allows the base64
        // JSON (about 22.7 MB) and the content-type cap is the aligned 256 MiB video cap.
        let encoded = encode_base64(&video_bytes);
        let (status, body) = running
            .invoke(
                "documents.create",
                TOKEN,
                json!({
                    "title": "HD film",
                    "content_type": "video/mp4",
                    "content_base64": encoded,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "a >16 MiB video is accepted: {body}");
        let video_doc = body["output"]["id"]
            .as_str()
            .expect("video document id")
            .to_owned();
        assert_eq!(
            body["output"]["size_bytes"].as_u64(),
            Some(video_len as u64)
        );

        // The upload job is queued for the large video.
        let (status, body) = running
            .invoke(
                "youtube.upload",
                TOKEN,
                json!({
                    "document_id": video_doc,
                    "title": "A large HD film",
                    "privacy": "private",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "the large video upload enqueues: {body}");
        let job_id = body["output"]["job_id"].as_str().expect("job id");
        let (kind, payload): (String, Value) =
            sqlx::query_as("SELECT kind, payload FROM job WHERE id = $1")
                .bind(uuid::Uuid::parse_str(job_id).expect("job uuid"))
                .fetch_one(&pg.super_pool)
                .await
                .expect("the queued upload job");
        assert_eq!(kind, "youtube.upload");
        assert_eq!(payload["params"]["document_id"], video_doc.as_str());

        // Content-type validation refuses a non-video document at enqueue, with nothing queued.
        let (text_doc, _) =
            upload_document(&running, "Notes", "text/plain", b"this is not a video").await;
        let before: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'youtube.upload'",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count upload jobs");
        let (status, body) = running
            .invoke(
                "youtube.upload",
                TOKEN,
                json!({
                    "document_id": text_doc,
                    "title": "Not a video",
                    "privacy": "private",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "a text document is refused: {body}");
        assert_eq!(body["errors"][0]["field"], "document_id", "{body}");
        assert_eq!(body["errors"][0]["code"], "invalid_content_type", "{body}");
        let after: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'youtube.upload'",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count upload jobs");
        assert_eq!(after, before, "a refused upload enqueues nothing");

        // A non-video document larger than 10 MiB is still refused by the ordinary document cap.
        let big_text = vec![b'a'; 10 * 1024 * 1024 + 1];
        let (status, body) = running
            .invoke(
                "documents.create",
                TOKEN,
                json!({
                    "title": "Big text",
                    "content_type": "text/plain",
                    "content_base64": encode_base64(&big_text),
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 413, "non-video keeps the 10 MiB cap: {body}");
        assert!(!conveyor_actions::documents::is_video_content_type(
            "text/plain"
        ));
        for video_type in ["video/mp4", "video/webm", "video/quicktime"] {
            assert!(
                conveyor_actions::documents::is_video_content_type(video_type),
                "{video_type} is a supported video type"
            );
        }

        // The media timeline's GIF still and WebM/QuickTime containers are accepted documents
        // with their own magic-byte validation.
        let (gif_document, body) = upload_document(
            &running,
            "Animated still",
            "image/gif",
            b"GIF89a\x01\x00\x01\x00\x00\x00\x00;",
        )
        .await;
        assert!(!gif_document.is_empty(), "GIF still accepted: {body}");
        let mut webm = vec![0x1a, 0x45, 0xdf, 0xa3, 0x9f, 0x42, 0x86, 0x81, 0x01];
        webm.extend_from_slice(&[0u8; 16]);
        let (webm_document, body) =
            upload_document(&running, "WebM clip", "video/webm", &webm).await;
        assert!(!webm_document.is_empty(), "WebM clip accepted: {body}");
        let mut quicktime = vec![0u8; 16];
        quicktime[0..4].copy_from_slice(&[0, 0, 0, 20]);
        quicktime[4..8].copy_from_slice(b"ftyp");
        quicktime[8..12].copy_from_slice(b"qt  ");
        let (quicktime_document, body) =
            upload_document(&running, "QuickTime clip", "video/quicktime", &quicktime).await;
        assert!(
            !quicktime_document.is_empty(),
            "QuickTime clip accepted: {body}"
        );
        let (status, body) = running
            .invoke(
                "documents.create",
                TOKEN,
                json!({
                    "title": "Not a GIF",
                    "content_type": "image/gif",
                    "content_base64": encode_base64(b"not a gif"),
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 415, "mismatched GIF magic is refused: {body}");

        // The package scan skips binary video bytes, and still scans JSON/text/captions.
        let findings = conveyor_produce::package::scan_bytes(
            "assets/film.mp4",
            "video/mp4",
            &video_bytes[..2048],
        );
        assert!(
            findings.is_empty(),
            "MP4 bytes must not false-positive: {findings:?}"
        );
        let json_findings = conveyor_produce::package::scan_bytes(
            "corpus/corpus.json",
            "application/json",
            br#"{"note":"password=hunter2 /Users/alice"}"#,
        );
        assert!(
            !json_findings.is_empty(),
            "JSON text is still scanned: {json_findings:?}"
        );
        let vtt_findings = conveyor_produce::package::scan_bytes(
            "captions/en.vtt",
            "text/vtt",
            b"WEBVTT\n\n00:00.000 --> 00:01.000\npassword=hunter2\n",
        );
        assert!(
            !vtt_findings.is_empty(),
            "caption text is still scanned: {vtt_findings:?}"
        );

        // End-to-end: produce.package includes the large MP4 containing secret-looking bytes
        // without a scan refusal, and writes its archive under the aligned 256 MiB cap.
        let corpus = serde_json::to_vec(&json!({
            "selectors": [{"id": "SEL-1", "status": "proven"}]
        }))
        .expect("selector corpus");
        let (corpus_doc, _) =
            upload_document(&running, "Selector corpus", "application/json", &corpus).await;
        let deployed_sha = "0123456789abcdef0123456789abcdef01234567";
        let (status, body) = running
            .invoke(
                "produce.package",
                TOKEN,
                json!({
                    "name": "film-package",
                    "version": "1.0.0",
                    "date": "2026-12-18",
                    "target_duration_seconds": 60,
                    "live_url": "https://demo.example.com/watch",
                    "deployed_sha": deployed_sha,
                    "selector_totals": {"total": 1, "proven": 1, "pending": 0},
                    "selector_corpus_document": corpus_doc,
                    "films": [{
                        "key": "demo",
                        "persona": "Owner",
                        "role": "owner",
                        "title": "Large film",
                        "duration_seconds": 60,
                        "scenes": [{
                            "id": "s1",
                            "title": "Opening",
                            "status": "proven",
                            "duration_seconds": 60
                        }]
                    }],
                    "file_map": [{
                        "path": "assets/film.mp4",
                        "document_id": video_doc
                    }],
                    "shared_files": [],
                    "gaps": [],
                    "owner_actions": [],
                    "consumer_order": ["assets/film.mp4"],
                    "readiness": {
                        "status": "ready",
                        "reasons": ["1 of 1 selectors proven"],
                        "deployed_sha": deployed_sha
                    },
                    "e2e": {
                        "status": "passed",
                        "checks": ["large film packaged"],
                        "notes": "binary scan skips the MP4 bytes"
                    },
                    "next_version": {
                        "title": "Next version",
                        "items": ["more"]
                    }
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "produce.package accepts the MP4: {body}");
        assert_eq!(body["output"]["scan_findings"], json!(0));
        assert!(
            body["output"]["zip_size_bytes"]
                .as_i64()
                .is_some_and(|size| size >= video_len as i64),
            "the deterministic stored ZIP carries the film: {body}"
        );

        // The Google error JSON still names a safe reason in the action refusal.
        let (status, body) = running
            .invoke(
                "youtube.privacy",
                TOKEN,
                json!({"video_id": "quota-video", "privacy": "private"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 502, "{body}");
        assert_eq!(body["type"], "youtube-quota-exceeded", "{body}");
        assert!(body.to_string().contains("quotaExceeded"), "{body}");
        assert!(!body.to_string().contains(STUB_ACCESS), "{body}");

        running.shutdown().await;
    });
}

// ── YouTube metadata update regression ──────────────────────────────────────────────────────

#[test]
fn youtube_video_update_reads_merges_and_writes_snippet() {
    let _serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("a test runtime");
    runtime.block_on(async {
        install_stub();
        take_calls();
        let pg = support::Pg::fresh().await;
        support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        connect_channel(&running).await;

        // Partial update: only tags supplied. `videos.update?part=snippet` is a whole-part write,
        // so the handler must read the current snippet and send title, description and categoryId
        // back unchanged along with the new tags.
        let (status, body) = running
            .invoke(
                "youtube.video_update",
                TOKEN,
                json!({"video_id": STUB_VIDEO, "tags": ["updated-tag"]}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "partial video_update: {body}");
        assert_eq!(body["output"]["updated"], true);
        assert_eq!(body["output"]["title"], "Original title");
        assert_eq!(body["output"]["description"], "Original description");
        assert_eq!(body["output"]["tags"], json!(["updated-tag"]));
        assert_eq!(body["output"]["category_id"], "22");

        let calls = take_calls();
        assert!(
            calls
                .iter()
                .any(|call| call["kind"] == "snippet_read" && call["video_id"] == STUB_VIDEO),
            "the handler reads the current snippet first: {calls:?}"
        );
        let update = calls
            .iter()
            .find(|call| call["kind"] == "update")
            .unwrap_or_else(|| panic!("no update call: {calls:?}"));
        assert_eq!(update["video_id"], STUB_VIDEO);
        assert_eq!(update["title"], "Original title");
        assert_eq!(update["description"], "Original description");
        assert_eq!(update["tags"], json!(["updated-tag"]));
        assert_eq!(update["category_id"], "22");

        // A provider read failure is a safe refusal and sends no update.
        let (status, body) = running
            .invoke(
                "youtube.video_update",
                TOKEN,
                json!({"video_id": "quota-video", "title": "Blocked"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 502, "quota read refusal: {body}");
        assert_eq!(body["type"], "youtube-quota-exceeded", "{body}");
        let calls = take_calls();
        assert!(
            !calls.iter().any(|call| call["kind"] == "update"),
            "a failed snippet read must not write: {calls:?}"
        );

        // An absent video is refused before any write is attempted.
        let (status, body) = running
            .invoke(
                "youtube.video_update",
                TOKEN,
                json!({"video_id": "missing-video", "title": "Gone"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 404, "absent video: {body}");
        assert_eq!(body["type"], "youtube-video-not-found", "{body}");
        let calls = take_calls();
        assert!(
            !calls.iter().any(|call| call["kind"] == "update"),
            "an absent video must not write: {calls:?}"
        );

        // ── the real Google transport: snippet GET and complete-snippet PUT ────────────────
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the Google stub");
        let wire_base = format!(
            "http://{}",
            listener.local_addr().expect("the stub's address")
        );
        let wire_stub = WireStub {
            base: wire_base.clone(),
            ..WireStub::default()
        };
        let app = Router::new()
            .fallback(wire_handler)
            .with_state(wire_stub.clone());
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        let provider = GoogleTokenProvider::with_endpoints(
            format!("{wire_base}/token"),
            format!("{wire_base}/upload/youtube/v3/videos"),
            format!("{wire_base}/youtube/v3/videos"),
        );
        let snippet = provider
            .video_snippet(STUB_ACCESS, STUB_VIDEO)
            .await
            .expect("wire snippet read")
            .expect("the stub holds the video");
        assert_eq!(
            snippet,
            VideoSnippet {
                title: "Original title".into(),
                description: Some("Original description".into()),
                tags: Some(vec!["original".into()]),
                category_id: "22".into(),
            }
        );
        assert_eq!(
            provider
                .video_snippet(STUB_ACCESS, "missing-video")
                .await
                .expect("absent snippet read"),
            None,
            "an empty list is the absent video"
        );
        provider
            .update_video(
                STUB_ACCESS,
                VideoUpdateRequest {
                    video_id: STUB_VIDEO.into(),
                    title: Some(snippet.title),
                    description: Some("Updated description".into()),
                    tags: snippet.tags,
                    category_id: Some(snippet.category_id),
                },
            )
            .await
            .expect("wire complete-snippet update");

        let recorded = wire_stub.recorded.lock().expect("recorded").clone();
        let bearer = format!("Bearer {STUB_ACCESS}");
        let read = recorded
            .iter()
            .find(|see| {
                see.method == "GET"
                    && see.path == "/youtube/v3/videos"
                    && see.query_value("id") == Some(STUB_VIDEO)
            })
            .expect("the snippet read");
        assert_eq!(read.query_value("part"), Some("snippet"));
        assert_eq!(read.header("authorization"), Some(bearer.as_str()));
        let write = recorded
            .iter()
            .find(|see| {
                see.method == "PUT"
                    && see.path == "/youtube/v3/videos"
                    && see.json()["id"] == STUB_VIDEO
            })
            .expect("the snippet update");
        assert_eq!(write.query_value("part"), Some("snippet"));
        assert_eq!(write.header("authorization"), Some(bearer.as_str()));
        assert_eq!(write.json()["snippet"]["title"], "Original title");
        assert_eq!(
            write.json()["snippet"]["description"],
            "Updated description"
        );
        assert_eq!(write.json()["snippet"]["tags"], json!(["original"]));
        assert_eq!(write.json()["snippet"]["categoryId"], "22");

        running.shutdown().await;
    });
}
