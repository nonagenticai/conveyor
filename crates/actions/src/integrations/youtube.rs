#![forbid(unsafe_code)]
//! Google's OAuth 2.0 token endpoint and the three YouTube Data API calls, behind
//! [`YouTubeProvider`] (#182 slices A and B).
//!
//! This is a **transport**: the actions in `crate::youtube` and `apps/server`'s worker depend on
//! the trait, and only this file names `reqwest`. It is carried in
//! `crates/api/tests/externals_declared.rs`'s allowlist by file name, the same way `github.rs` and
//! `strata.rs` are.
//!
//! Six calls:
//!
//! ```text
//! POST /token  grant_type=authorization_code  code, client_id, client_secret, redirect_uri
//! POST /token  grant_type=refresh_token       refresh_token, client_id, client_secret
//! GET  /tokeninfo?access_token=…              scopes, only when a token response omits `scope`
//! POST /upload/youtube/v3/videos?uploadType=resumable&part=snippet,status   -> Location
//! PUT  <Location>                            the video bytes
//! PUT  /youtube/v3/videos?part=status        {"id": …, "status": {"privacyStatus": …}}
//! DELETE /youtube/v3/videos?id=…
//! GET  /youtube/v3/videos?part=status&id=…   the video's visibility, or an empty list when absent
//! ```
//!
//! The three endpoints are [`GoogleTokenProvider::PRODUCTION`]'s by default and overridable with
//! [`GoogleTokenProvider::with_endpoints`], which the transport test uses to record the exact wire
//! against a local stub — no network leaves the box.
//!
//! # What is never done
//!
//! - **No body is read on a non-2xx.** Google's error body is untrusted text, and a problem
//!   document would render it; the status is the whole of what escapes.
//! - **No request or response is logged.** The form carries the client secret and the code; a
//!   `tracing::debug!` of either would put a credential in the log pipeline.
//! - **No retry.** The engine's deadline is the caller's, and an exchange with a single-use code
//!   must never be replayed by a transport.
//!
//! # Retract is idempotent at the transport
//!
//! `videos.delete` answers 404 for a video the account does not have, which is exactly the state
//! the caller asked for. [`YouTubeProvider::retract`] maps that one status to success; every other
//! non-2xx is [`YouTubeError::Refused`]. The resumable upload's Location is a provider-supplied
//! URL and is followed with the same bearer; it is never logged.

use std::sync::OnceLock;
use std::time::Duration;

use chrono::{Duration as ClockDuration, Utc};
use reqwest::Client;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::youtube::{
    CaptionRequest, ProviderFuture, TokenSet, UploadRequest, VideoSnippet, VideoState,
    VideoUpdateRequest, YouTubeError, YouTubeProvider,
};

/// Google's token endpoint.
pub const DEFAULT_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

/// Google's token inspection endpoint, used only when a token response omits `scope`.
pub const DEFAULT_TOKENINFO_URL: &str = "https://oauth2.googleapis.com/tokeninfo";

/// Google's OAuth token revocation endpoint (`youtube.disconnect` best effort).
pub const DEFAULT_REVOKE_URL: &str = "https://oauth2.googleapis.com/revoke";

/// The Data API's video collection.
pub const DEFAULT_VIDEOS_URL: &str = "https://www.googleapis.com/youtube/v3/videos";

/// The Data API's resumable-upload door.
pub const DEFAULT_UPLOAD_URL: &str = "https://www.googleapis.com/upload/youtube/v3/videos";

/// The thumbnail upload endpoint (`videos.thumbnails.set`).
pub const DEFAULT_THUMBNAILS_URL: &str =
    "https://www.googleapis.com/upload/youtube/v3/thumbnails/set";

/// The caption insert upload endpoint (`captions.insert`).
pub const DEFAULT_CAPTIONS_URL: &str = "https://www.googleapis.com/upload/youtube/v3/captions";

/// The playlist items collection (`playlistItems.insert`).
pub const DEFAULT_PLAYLIST_ITEMS_URL: &str = "https://www.googleapis.com/youtube/v3/playlistItems";

/// The per-call timeout for the token and small metadata calls. The endpoints answer in well under
/// a second; a hung Google must not hold the caller's transaction for the action's whole budget.
pub const DEFAULT_TIMEOUT_MS: u64 = 15_000;

/// The upload's own timeout: a 10 MiB document over a slow uplink is still minutes, not seconds.
pub const UPLOAD_TIMEOUT_MS: u64 = 600_000;

/// The access token's lifetime Google falls back to when `expires_in` is absent.
const DEFAULT_EXPIRES_IN_SECONDS: i64 = 3_600;

/// The longest lifetime this client will believe; a nonsense value must not overflow the clock.
const MAX_EXPIRES_IN_SECONDS: i64 = 86_400;

/// The category `videos.insert` requires and the reference defaults to (People & Blogs).
const DEFAULT_CATEGORY_ID: &str = "22";

/// The production provider.
///
/// The HTTP client is process-wide (one connection pool, built once), so a handler can name a
/// `static` without a lazy-constructor dance. The three endpoint members are the one test seam:
/// `PRODUCTION` leaves them empty (the public Google URLs); `with_endpoints` points every call at
/// a local stub so the transport test can prove the exact wire, the resumable session, the bearer
/// and the 404-retract rule without a network call.
#[derive(Clone, Debug, Default)]
pub struct GoogleTokenProvider {
    token_url: Option<String>,
    tokeninfo_url: Option<String>,
    upload_url: Option<String>,
    videos_url: Option<String>,
    thumbnails_url: Option<String>,
    captions_url: Option<String>,
    playlist_items_url: Option<String>,
    revoke_url: Option<String>,
}

impl GoogleTokenProvider {
    /// The production provider: the public Google endpoints.
    pub const PRODUCTION: Self = Self {
        token_url: None,
        tokeninfo_url: None,
        upload_url: None,
        videos_url: None,
        thumbnails_url: None,
        captions_url: None,
        playlist_items_url: None,
        revoke_url: None,
    };

    /// A production provider handle.
    pub fn new() -> Self {
        Self::default()
    }

    /// Point every call at a stub endpoint (tests). All three are given: a test that stubs one
    /// and reaches Google for another is not a hermetic test.
    pub fn with_endpoints(
        token_url: impl Into<String>,
        upload_url: impl Into<String>,
        videos_url: impl Into<String>,
    ) -> Self {
        Self {
            token_url: Some(token_url.into()),
            tokeninfo_url: None,
            upload_url: Some(upload_url.into()),
            videos_url: Some(videos_url.into()),
            thumbnails_url: None,
            captions_url: None,
            playlist_items_url: None,
            revoke_url: None,
        }
    }

    /// Point the tokeninfo fallback call at a local stub.
    pub fn with_tokeninfo_url(mut self, tokeninfo_url: impl Into<String>) -> Self {
        self.tokeninfo_url = Some(tokeninfo_url.into());
        self
    }

    /// Point the media collection endpoints at a local stub too.
    pub fn with_media_endpoints(
        mut self,
        thumbnails_url: impl Into<String>,
        captions_url: impl Into<String>,
        playlist_items_url: impl Into<String>,
    ) -> Self {
        self.thumbnails_url = Some(thumbnails_url.into());
        self.captions_url = Some(captions_url.into());
        self.playlist_items_url = Some(playlist_items_url.into());
        self
    }

    /// Point the OAuth revoke call at a local stub.
    pub fn with_revoke_url(mut self, revoke_url: impl Into<String>) -> Self {
        self.revoke_url = Some(revoke_url.into());
        self
    }

    fn token_endpoint(&self) -> &str {
        self.token_url.as_deref().unwrap_or(DEFAULT_TOKEN_URL)
    }

    fn tokeninfo_endpoint(&self) -> &str {
        self.tokeninfo_url
            .as_deref()
            .unwrap_or(DEFAULT_TOKENINFO_URL)
    }

    fn upload_endpoint(&self) -> &str {
        self.upload_url.as_deref().unwrap_or(DEFAULT_UPLOAD_URL)
    }

    fn videos_endpoint(&self) -> &str {
        self.videos_url.as_deref().unwrap_or(DEFAULT_VIDEOS_URL)
    }

    fn thumbnails_endpoint(&self) -> &str {
        self.thumbnails_url
            .as_deref()
            .unwrap_or(DEFAULT_THUMBNAILS_URL)
    }

    fn captions_endpoint(&self) -> &str {
        self.captions_url.as_deref().unwrap_or(DEFAULT_CAPTIONS_URL)
    }

    fn playlist_items_endpoint(&self) -> &str {
        self.playlist_items_url
            .as_deref()
            .unwrap_or(DEFAULT_PLAYLIST_ITEMS_URL)
    }

    fn revoke_endpoint(&self) -> &str {
        self.revoke_url.as_deref().unwrap_or(DEFAULT_REVOKE_URL)
    }
}

/// The process's short-timeout HTTP client (token and small metadata calls). A builder failure
/// (no usable TLS backend) is `Unavailable` rather than a panic at first use.
fn http() -> Result<&'static Client, YouTubeError> {
    static CLIENT: OnceLock<Option<Client>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            Client::builder()
                .timeout(Duration::from_millis(DEFAULT_TIMEOUT_MS))
                .build()
                .ok()
        })
        .as_ref()
        .ok_or(YouTubeError::Unavailable)
}

/// The process's upload client: same one-pool discipline, one long timeout.
fn upload_http() -> Result<&'static Client, YouTubeError> {
    static CLIENT: OnceLock<Option<Client>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            Client::builder()
                .timeout(Duration::from_millis(UPLOAD_TIMEOUT_MS))
                .build()
                .ok()
        })
        .as_ref()
        .ok_or(YouTubeError::Unavailable)
}

/// The fields this client reads out of a token response.
///
/// `#[serde(deny_unknown_fields)]` is deliberately absent: Google adds fields over time, and an
/// unknown member is not a protocol failure.
#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    expires_in: Option<i64>,
    #[serde(default)]
    scope: Option<String>,
}

/// Split Google's space-separated `scope` string into individual scopes.
fn parse_scopes(raw: &str) -> Vec<String> {
    raw.split_whitespace().map(str::to_owned).collect()
}

impl TokenResponse {
    fn into_token_set(self) -> TokenSet {
        let seconds = self
            .expires_in
            .unwrap_or(DEFAULT_EXPIRES_IN_SECONDS)
            .clamp(1, MAX_EXPIRES_IN_SECONDS);
        let scopes = parse_scopes(self.scope.as_deref().unwrap_or_default());
        TokenSet {
            access_token: self.access_token,
            refresh_token: self.refresh_token,
            expires_at: Utc::now() + ClockDuration::seconds(seconds),
            scopes,
        }
    }
}

/// What `tokeninfo` returns that this client reads. Unknown members are ignored.
#[derive(Deserialize)]
struct TokenInfoResponse {
    #[serde(default)]
    scope: Option<String>,
}

/// The Google error JSON envelope. Only the safe fields are read; unknown members are ignored.
#[derive(Deserialize)]
struct GoogleErrorEnvelope {
    error: Option<GoogleErrorBody>,
}

#[derive(Deserialize)]
struct GoogleErrorBody {
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    errors: Option<Vec<GoogleErrorItem>>,
    #[serde(default)]
    status: Option<String>,
}

#[derive(Deserialize)]
struct GoogleErrorItem {
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    message: Option<String>,
}

/// Sanitize a Google `reason` token: ASCII word-safe, bounded.
fn clean_reason(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
        .take(64)
        .collect();
    (!cleaned.is_empty()).then_some(cleaned)
}

/// Sanitize a Google error message: one bounded line, no control characters.
fn clean_message(raw: &str) -> Option<String> {
    let flattened: String = raw
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    let collapsed = flattened.split_whitespace().collect::<Vec<_>>().join(" ");
    (!collapsed.is_empty()).then(|| collapsed.chars().take(300).collect())
}

/// Parse a safe Google error JSON body into [`YouTubeError::Google`]; a body that is not the JSON
/// envelope (or carries neither reason nor message) stays the status-only [`YouTubeError::Refused`].
/// Request credentials never enter this parser.
fn parse_google_error(status: u16, body: &[u8]) -> YouTubeError {
    let sliced = if body.len() > 64 * 1024 {
        &body[..64 * 1024]
    } else {
        body
    };
    let Ok(envelope) = serde_json::from_slice::<GoogleErrorEnvelope>(sliced) else {
        return YouTubeError::Refused { status };
    };
    let Some(error) = envelope.error else {
        return YouTubeError::Refused { status };
    };
    let first = error.errors.as_ref().and_then(|errors| errors.first());
    let reason = first
        .and_then(|item| item.reason.as_deref())
        .and_then(clean_reason)
        .or_else(|| error.status.as_deref().and_then(clean_reason));
    let message = error
        .message
        .as_deref()
        .and_then(clean_message)
        .or_else(|| {
            first
                .and_then(|item| item.message.as_deref())
                .and_then(clean_message)
        });
    if reason.is_none() && message.is_none() {
        return YouTubeError::Refused { status };
    }
    YouTubeError::Google {
        status,
        reason,
        message,
    }
}

/// Read a non-2xx response's body and classify it from safe Google error JSON.
async fn error_from_response(
    status: reqwest::StatusCode,
    response: reqwest::Response,
) -> YouTubeError {
    let body = response.bytes().await.unwrap_or_default();
    parse_google_error(status.as_u16(), &body)
}

/// Build a `multipart/related` body with one JSON metadata part and one binary media part.
fn multipart_related(
    boundary: &str,
    metadata: &Value,
    content_type: &str,
    bytes: &[u8],
) -> Vec<u8> {
    let metadata_bytes = serde_json::to_vec(metadata).unwrap_or_else(|_| b"{}".to_vec());
    let mut body =
        Vec::with_capacity(metadata_bytes.len() + bytes.len() + 256 + content_type.len());
    body.extend_from_slice(b"--");
    body.extend_from_slice(boundary.as_bytes());
    body.extend_from_slice(b"\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n");
    body.extend_from_slice(&metadata_bytes);
    body.extend_from_slice(b"\r\n--");
    body.extend_from_slice(boundary.as_bytes());
    body.extend_from_slice(b"\r\nContent-Type: ");
    body.extend_from_slice(content_type.as_bytes());
    body.extend_from_slice(b"\r\n\r\n");
    body.extend_from_slice(bytes);
    body.extend_from_slice(b"\r\n--");
    body.extend_from_slice(boundary.as_bytes());
    body.extend_from_slice(b"--\r\n");
    body
}

/// The multipart boundary used for thumbnail and caption uploads.
const MULTIPART_BOUNDARY: &str = "conveyor-youtube-multipart-boundary-7f3c9a";

/// Ask Google's tokeninfo endpoint for the scopes granted to one access token. Used only when a
/// token response omits `scope`; a failure or an empty answer refuses rather than accepting an
/// unverified grant. The request carries the access token as a query value and is never logged.
async fn tokeninfo_scopes(
    tokeninfo_url: &str,
    access_token: &str,
) -> Result<Vec<String>, YouTubeError> {
    let response = http()?
        .get(tokeninfo_url)
        .query(&[("access_token", access_token)])
        .send()
        .await
        .map_err(|_| YouTubeError::Unavailable)?;
    let status = response.status();
    if !status.is_success() {
        return Err(error_from_response(status, response).await);
    }
    let body: TokenInfoResponse = response
        .json()
        .await
        .map_err(|_| YouTubeError::InvalidResponse)?;
    let scopes = parse_scopes(body.scope.as_deref().unwrap_or_default());
    if scopes.is_empty() {
        return Err(YouTubeError::ScopeUnverified);
    }
    Ok(scopes)
}

/// Post one form to the token endpoint.
async fn post(
    url: &str,
    tokeninfo_url: &str,
    form: &[(&str, &str)],
) -> Result<TokenSet, YouTubeError> {
    let response = http()?
        .post(url)
        .form(form)
        .send()
        .await
        .map_err(|_| YouTubeError::Unavailable)?;
    let status = response.status();
    if !status.is_success() {
        return Err(error_from_response(status, response).await);
    }
    let body: TokenResponse = response
        .json()
        .await
        .map_err(|_| YouTubeError::InvalidResponse)?;
    let mut tokens = body.into_token_set();
    if tokens.scopes.is_empty() {
        tokens.scopes = tokeninfo_scopes(tokeninfo_url, &tokens.access_token).await?;
    }
    Ok(tokens)
}

impl YouTubeProvider for GoogleTokenProvider {
    fn exchange_code<'a>(
        &'a self,
        client_id: &'a str,
        client_secret: &'a str,
        code: &'a str,
        redirect_uri: &'a str,
    ) -> ProviderFuture<'a, TokenSet> {
        Box::pin(async move {
            post(
                self.token_endpoint(),
                self.tokeninfo_endpoint(),
                &[
                    ("grant_type", "authorization_code"),
                    ("code", code),
                    ("client_id", client_id),
                    ("client_secret", client_secret),
                    ("redirect_uri", redirect_uri),
                ],
            )
            .await
        })
    }

    fn refresh<'a>(
        &'a self,
        client_id: &'a str,
        client_secret: &'a str,
        refresh_token: &'a str,
    ) -> ProviderFuture<'a, TokenSet> {
        Box::pin(async move {
            post(
                self.token_endpoint(),
                self.tokeninfo_endpoint(),
                &[
                    ("grant_type", "refresh_token"),
                    ("refresh_token", refresh_token),
                    ("client_id", client_id),
                    ("client_secret", client_secret),
                ],
            )
            .await
        })
    }

    fn upload<'a>(
        &'a self,
        access_token: &'a str,
        request: UploadRequest,
    ) -> ProviderFuture<'a, String> {
        Box::pin(async move {
            let content_length = request.bytes.len().to_string();
            let metadata = insert_metadata(&request);
            let mut query = vec![("uploadType", "resumable"), ("part", "snippet,status")];
            if let Some(notify) = request.notify_subscribers {
                query.push(("notifySubscribers", if notify { "true" } else { "false" }));
            }

            // 1. Initiate a resumable session. Its answer carries the URL to PUT the bytes to.
            let initiated = upload_http()?
                .post(self.upload_endpoint())
                .query(&query)
                .bearer_auth(access_token)
                .header("X-Upload-Content-Type", &request.content_type)
                .header("X-Upload-Content-Length", &content_length)
                .json(&metadata)
                .send()
                .await
                .map_err(|_| YouTubeError::Unavailable)?;
            let status = initiated.status();
            if !status.is_success() {
                return Err(error_from_response(status, initiated).await);
            }
            let location = initiated
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned)
                .ok_or(YouTubeError::InvalidResponse)?;

            // 2. One PUT for the whole document. No retry: a replay is the caller's decision.
            let uploaded = upload_http()?
                .put(&location)
                .bearer_auth(access_token)
                .header(reqwest::header::CONTENT_TYPE, &request.content_type)
                .body(request.bytes)
                .send()
                .await
                .map_err(|_| YouTubeError::Unavailable)?;
            let status = uploaded.status();
            if !status.is_success() {
                return Err(error_from_response(status, uploaded).await);
            }
            let body: VideoResponse = uploaded
                .json()
                .await
                .map_err(|_| YouTubeError::InvalidResponse)?;
            if body.id.is_empty() {
                return Err(YouTubeError::InvalidResponse);
            }
            Ok(body.id)
        })
    }

    fn set_privacy<'a>(
        &'a self,
        access_token: &'a str,
        video_id: &'a str,
        privacy: &'a str,
    ) -> ProviderFuture<'a, ()> {
        Box::pin(async move {
            let response = http()?
                .put(self.videos_endpoint())
                .query(&[("part", "status")])
                .bearer_auth(access_token)
                .json(&json!({"id": video_id, "status": {"privacyStatus": privacy}}))
                .send()
                .await
                .map_err(|_| YouTubeError::Unavailable)?;
            let status = response.status();
            if !status.is_success() {
                return Err(error_from_response(status, response).await);
            }
            Ok(())
        })
    }

    fn retract<'a>(&'a self, access_token: &'a str, video_id: &'a str) -> ProviderFuture<'a, ()> {
        Box::pin(async move {
            let response = http()?
                .delete(self.videos_endpoint())
                .query(&[("id", video_id)])
                .bearer_auth(access_token)
                .send()
                .await
                .map_err(|_| YouTubeError::Unavailable)?;
            let status = response.status();
            // 404 is the idempotent case: the video is already absent, which is the requested end
            // state. Everything else non-2xx is a refusal the caller must see.
            if status == reqwest::StatusCode::NOT_FOUND || status.is_success() {
                return Ok(());
            }
            Err(error_from_response(status, response).await)
        })
    }

    fn video_state<'a>(
        &'a self,
        access_token: &'a str,
        video_id: &'a str,
    ) -> ProviderFuture<'a, Option<VideoState>> {
        Box::pin(async move {
            let response = http()?
                .get(self.videos_endpoint())
                .query(&[("part", "status"), ("id", video_id)])
                .bearer_auth(access_token)
                .send()
                .await
                .map_err(|_| YouTubeError::Unavailable)?;
            let status = response.status();
            if status == reqwest::StatusCode::NOT_FOUND {
                return Ok(None);
            }
            if !status.is_success() {
                return Err(error_from_response(status, response).await);
            }
            let body: VideoListResponse = response
                .json()
                .await
                .map_err(|_| YouTubeError::InvalidResponse)?;
            // `videos.list` answers 200 with an empty list for a video the account cannot see
            // (retracted, deleted or never owned), which is exactly the absence a retraction
            // proves. The first item's visibility is the state the caller asked about.
            Ok(body.items.into_iter().next().map(|item| VideoState {
                privacy: item.status.privacy_status,
            }))
        })
    }

    fn video_snippet<'a>(
        &'a self,
        access_token: &'a str,
        video_id: &'a str,
    ) -> ProviderFuture<'a, Option<VideoSnippet>> {
        Box::pin(async move {
            let response = http()?
                .get(self.videos_endpoint())
                .query(&[("part", "snippet"), ("id", video_id)])
                .bearer_auth(access_token)
                .send()
                .await
                .map_err(|_| YouTubeError::Unavailable)?;
            let status = response.status();
            if status == reqwest::StatusCode::NOT_FOUND {
                return Ok(None);
            }
            if !status.is_success() {
                return Err(error_from_response(status, response).await);
            }
            let body: VideoSnippetListResponse = response
                .json()
                .await
                .map_err(|_| YouTubeError::InvalidResponse)?;
            // An absent video is an empty list, exactly as for `videos.list?part=status`.
            Ok(body.items.into_iter().next().map(|item| VideoSnippet {
                title: item.snippet.title,
                description: item.snippet.description,
                tags: item.snippet.tags,
                category_id: item.snippet.category_id,
            }))
        })
    }

    fn set_thumbnail<'a>(
        &'a self,
        access_token: &'a str,
        video_id: &'a str,
        content_type: &'a str,
        bytes: Vec<u8>,
    ) -> ProviderFuture<'a, ()> {
        Box::pin(async move {
            let metadata = json!({ "videoId": video_id });
            let body = multipart_related(MULTIPART_BOUNDARY, &metadata, content_type, &bytes);
            let response = upload_http()?
                .post(self.thumbnails_endpoint())
                .query(&[("videoId", video_id), ("uploadType", "multipart")])
                .bearer_auth(access_token)
                .header(
                    reqwest::header::CONTENT_TYPE,
                    format!("multipart/related; boundary={MULTIPART_BOUNDARY}"),
                )
                .body(body)
                .send()
                .await
                .map_err(|_| YouTubeError::Unavailable)?;
            let status = response.status();
            if !status.is_success() {
                return Err(error_from_response(status, response).await);
            }
            Ok(())
        })
    }

    fn insert_caption<'a>(
        &'a self,
        access_token: &'a str,
        request: CaptionRequest,
    ) -> ProviderFuture<'a, String> {
        Box::pin(async move {
            let mut snippet = json!({
                "videoId": request.video_id,
                "language": request.language,
            });
            if let Some(name) = &request.name {
                snippet["name"] = json!(name);
            }
            let metadata = json!({ "snippet": snippet });
            let body = multipart_related(
                MULTIPART_BOUNDARY,
                &metadata,
                &request.content_type,
                &request.bytes,
            );
            let response = upload_http()?
                .post(self.captions_endpoint())
                .query(&[("part", "snippet"), ("uploadType", "multipart")])
                .bearer_auth(access_token)
                .header(
                    reqwest::header::CONTENT_TYPE,
                    format!("multipart/related; boundary={MULTIPART_BOUNDARY}"),
                )
                .body(body)
                .send()
                .await
                .map_err(|_| YouTubeError::Unavailable)?;
            let status = response.status();
            if !status.is_success() {
                return Err(error_from_response(status, response).await);
            }
            let body: IdResponse = response
                .json()
                .await
                .map_err(|_| YouTubeError::InvalidResponse)?;
            if body.id.is_empty() {
                return Err(YouTubeError::InvalidResponse);
            }
            Ok(body.id)
        })
    }

    fn add_to_playlist<'a>(
        &'a self,
        access_token: &'a str,
        playlist_id: &'a str,
        video_id: &'a str,
    ) -> ProviderFuture<'a, String> {
        Box::pin(async move {
            let response = http()?
                .post(self.playlist_items_endpoint())
                .query(&[("part", "snippet")])
                .bearer_auth(access_token)
                .json(&json!({
                    "snippet": {
                        "playlistId": playlist_id,
                        "resourceId": {
                            "kind": "youtube#video",
                            "videoId": video_id,
                        },
                    },
                }))
                .send()
                .await
                .map_err(|_| YouTubeError::Unavailable)?;
            let status = response.status();
            if !status.is_success() {
                return Err(error_from_response(status, response).await);
            }
            let body: IdResponse = response
                .json()
                .await
                .map_err(|_| YouTubeError::InvalidResponse)?;
            if body.id.is_empty() {
                return Err(YouTubeError::InvalidResponse);
            }
            Ok(body.id)
        })
    }

    fn update_video<'a>(
        &'a self,
        access_token: &'a str,
        request: VideoUpdateRequest,
    ) -> ProviderFuture<'a, ()> {
        Box::pin(async move {
            let mut snippet = serde_json::Map::new();
            if let Some(title) = request.title {
                snippet.insert("title".to_owned(), json!(title));
            }
            if let Some(description) = request.description {
                snippet.insert("description".to_owned(), json!(description));
            }
            if let Some(tags) = request.tags {
                snippet.insert("tags".to_owned(), json!(tags));
            }
            if let Some(category_id) = request.category_id {
                snippet.insert("categoryId".to_owned(), json!(category_id));
            }
            let response = http()?
                .put(self.videos_endpoint())
                .query(&[("part", "snippet")])
                .bearer_auth(access_token)
                .json(&json!({
                    "id": request.video_id,
                    "snippet": Value::Object(snippet),
                }))
                .send()
                .await
                .map_err(|_| YouTubeError::Unavailable)?;
            let status = response.status();
            if !status.is_success() {
                return Err(error_from_response(status, response).await);
            }
            Ok(())
        })
    }

    fn revoke<'a>(&'a self, refresh_token: &'a str) -> ProviderFuture<'a, ()> {
        Box::pin(async move {
            let response = http()?
                .post(self.revoke_endpoint())
                .form(&[
                    ("token", refresh_token),
                    ("token_type_hint", "refresh_token"),
                ])
                .send()
                .await
                .map_err(|_| YouTubeError::Unavailable)?;
            let status = response.status();
            if !status.is_success() {
                return Err(error_from_response(status, response).await);
            }
            Ok(())
        })
    }
}

/// What `videos.insert` returns that this client reads. The resource carries many more fields;
/// `deny_unknown_fields` is deliberately absent.
#[derive(Deserialize)]
struct VideoResponse {
    id: String,
}

/// The id-bearing response shared by `captions.insert` and `playlistItems.insert`.
#[derive(Deserialize)]
struct IdResponse {
    #[serde(default)]
    id: String,
}

/// What `videos.list?part=status` returns that this client reads. An absent video is an empty
/// list, not an error; `deny_unknown_fields` is deliberately absent for the same reason as above.
#[derive(Deserialize)]
struct VideoListResponse {
    #[serde(default)]
    items: Vec<VideoItem>,
}

#[derive(Deserialize)]
struct VideoItem {
    status: VideoItemStatus,
}

#[derive(Deserialize)]
struct VideoItemStatus {
    #[serde(rename = "privacyStatus")]
    privacy_status: String,
}

/// What `videos.list?part=snippet` returns that this client reads. Unknown fields are ignored, as
/// for the status read.
#[derive(Deserialize)]
struct VideoSnippetListResponse {
    #[serde(default)]
    items: Vec<VideoSnippetItem>,
}

#[derive(Deserialize)]
struct VideoSnippetItem {
    snippet: VideoSnippetFields,
}

#[derive(Deserialize)]
struct VideoSnippetFields {
    title: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    tags: Option<Vec<String>>,
    #[serde(rename = "categoryId")]
    category_id: String,
}

/// The `videos.insert` metadata body. `part=snippet,status` is the only pair sent, so the body
/// carries exactly those two sections. `categoryId` is required by the API and is the reference's
/// default.
fn insert_metadata(request: &UploadRequest) -> Value {
    let mut snippet = json!({
        "title": request.title,
        "categoryId": request.category_id.as_deref().unwrap_or(DEFAULT_CATEGORY_ID),
    });
    if let Some(description) = &request.description
        && !description.is_empty()
    {
        snippet["description"] = json!(description);
    }
    if !request.tags.is_empty() {
        snippet["tags"] = json!(request.tags);
    }
    let mut status = json!({ "privacyStatus": request.privacy });
    if let Some(publish_at) = &request.publish_at {
        status["publishAt"] = json!(publish_at);
    }
    if let Some(made_for_kids) = request.made_for_kids {
        status["selfDeclaredMadeForKids"] = json!(made_for_kids);
    }
    json!({
        "snippet": snippet,
        "status": status,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::SCOPES;

    #[test]
    fn a_token_response_becomes_a_token_set_with_a_bounded_expiry() {
        let now = Utc::now();
        let scope = format!("{}  {}", SCOPES[0], SCOPES[2]);
        let set = TokenResponse {
            access_token: "access".into(),
            refresh_token: Some("refresh".into()),
            expires_in: Some(10),
            scope: Some(scope),
        }
        .into_token_set();
        assert_eq!(set.access_token, "access");
        assert_eq!(set.refresh_token.as_deref(), Some("refresh"));
        assert_eq!(set.scopes, vec![SCOPES[0].to_owned(), SCOPES[2].to_owned()]);
        let seconds = (set.expires_at - now).num_seconds();
        assert!((9..=11).contains(&seconds), "{seconds}");

        // Absent and nonsense lifetimes still yield a future expiry inside the ceiling.
        for expires_in in [None, Some(-5), Some(i64::MAX)] {
            let set = TokenResponse {
                access_token: "access".into(),
                refresh_token: None,
                expires_in,
                scope: None,
            }
            .into_token_set();
            assert!(set.scopes.is_empty());
            let seconds = (set.expires_at - now).num_seconds();
            assert!(
                (1..=MAX_EXPIRES_IN_SECONDS + 1).contains(&seconds),
                "{expires_in:?} produced {seconds}"
            );
        }
    }

    #[test]
    fn a_scope_string_splits_on_whitespace() {
        assert_eq!(
            parse_scopes(" https://a/one\thttps://a/two  "),
            vec!["https://a/one".to_owned(), "https://a/two".to_owned()]
        );
        assert!(parse_scopes("   ").is_empty());
    }

    #[test]
    fn the_provider_is_the_actions_contract_and_is_send_sync() {
        fn assert_send_sync<T: Send + Sync + ?Sized>() {}
        assert_send_sync::<dyn YouTubeProvider>();
        assert_send_sync::<GoogleTokenProvider>();
    }

    fn request() -> UploadRequest {
        UploadRequest {
            title: "A parity video".into(),
            description: None,
            privacy: "private".into(),
            tags: Vec::new(),
            publish_at: None,
            category_id: None,
            made_for_kids: None,
            notify_subscribers: None,
            content_type: "video/mp4".into(),
            bytes: vec![0_u8; 1024],
        }
    }

    #[test]
    fn the_insert_metadata_names_only_snippet_and_status() {
        let metadata = insert_metadata(&request());
        assert_eq!(metadata["snippet"]["title"], "A parity video");
        assert_eq!(metadata["snippet"]["categoryId"], "22");
        assert!(metadata["snippet"].get("description").is_none());
        assert!(metadata["snippet"].get("tags").is_none());
        assert_eq!(metadata["status"]["privacyStatus"], "private");
        assert_eq!(metadata.as_object().expect("an object").len(), 2);

        let full = UploadRequest {
            description: Some("What it shows".into()),
            tags: vec!["parity".into()],
            publish_at: Some("2027-01-01T12:00:00Z".into()),
            category_id: Some("27".into()),
            made_for_kids: Some(false),
            ..request()
        };
        let metadata = insert_metadata(&full);
        assert_eq!(metadata["snippet"]["description"], "What it shows");
        assert_eq!(metadata["snippet"]["tags"][0], "parity");
        assert_eq!(metadata["snippet"]["categoryId"], "27");
        assert_eq!(metadata["status"]["publishAt"], "2027-01-01T12:00:00Z");
        assert_eq!(metadata["status"]["selfDeclaredMadeForKids"], false);
    }

    #[test]
    fn google_error_json_is_parsed_safely_and_classified() {
        let quota = parse_google_error(
            403,
            br#"{"error":{"code":403,"message":"The request cannot be completed because you have exceeded your quota.","errors":[{"reason":"quotaExceeded","message":"Quota exceeded"}]}}"#,
        );
        match quota {
            YouTubeError::Google {
                status,
                reason,
                message,
            } => {
                assert_eq!(status, 403);
                assert_eq!(reason.as_deref(), Some("quotaExceeded"));
                assert_eq!(
                    message.as_deref(),
                    Some("The request cannot be completed because you have exceeded your quota.")
                );
            }
            other => panic!("expected Google error, got {other:?}"),
        }
        let quota =
            parse_google_error(403, br#"{"error":{"errors":[{"reason":"quotaExceeded"}]}}"#);
        assert!(quota.is_retryable());
        assert_eq!(quota.google_reason(), Some("quotaExceeded"));

        let rate = parse_google_error(
            403,
            br#"{"error":{"errors":[{"reason":"rateLimitExceeded"}]}}"#,
        );
        assert!(rate.is_retryable());

        let auth = parse_google_error(
            401,
            br#"{"error":{"message":"Invalid Credentials","errors":[{"reason":"authError"}]}}"#,
        );
        assert!(auth.requires_reconnect());
        assert!(!auth.is_retryable());

        let permission = parse_google_error(
            403,
            br#"{"error":{"message":"Forbidden","errors":[{"reason":"insufficientPermissions"}]}}"#,
        );
        assert!(permission.is_permission_denied());
        assert!(!permission.is_retryable());

        // A non-JSON or envelope-less body stays the status-only refusal, never echoing it.
        assert_eq!(
            parse_google_error(403, b"secret-looking upstream text"),
            YouTubeError::Refused { status: 403 }
        );
        assert_eq!(
            parse_google_error(500, b"<html>oops</html>"),
            YouTubeError::Refused { status: 500 }
        );
    }

    #[test]
    fn a_multipart_body_carries_json_and_media_parts() {
        let body = multipart_related(
            "BOUNDARY",
            &json!({"videoId": "vid12345678"}),
            "image/png",
            b"png-bytes",
        );
        let text = String::from_utf8_lossy(&body);
        assert!(
            text.starts_with("--BOUNDARY\r\nContent-Type: application/json"),
            "{text}"
        );
        assert!(text.contains("\"videoId\":\"vid12345678\""));
        assert!(text.contains("Content-Type: image/png\r\n\r\npng-bytes"));
        assert!(text.ends_with("--BOUNDARY--\r\n"));
    }

    #[test]
    fn an_upload_request_does_not_print_its_bytes() {
        let text = format!("{:?}", request());
        assert!(text.contains("1024 bytes"), "{text}");
        assert!(!text.contains("0, 0, 0"), "the bytes reached Debug: {text}");
    }
}
