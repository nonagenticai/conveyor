#![forbid(unsafe_code)]
//! The tenant's own YouTube channel: its OAuth client, the consent exchange and the connection
//! state (#182 slice A).
//!
//! The owner ruling of 2026-11-16 put the OAuth client **in this app, per tenant** rather than in
//! a tool-local admin page, so the reference's `/api/admin/*` routes are deliberately not ported.
//! A tenant configures the flow in three steps:
//!
//! 1. `youtube.client_set` — its Google OAuth client id and secret (the secret is write-only);
//! 2. `youtube.connect` — the consent `code` and the `redirect_uri` it was issued for;
//! 3. `youtube.status` / `youtube.disconnect` — what the connection is, and how to drop it.
//!
//! # What is stored, and what can never come back
//!
//! Both values live in `conveyor_store::secret` — the workspace's one sealed store, never a second
//! encryption scheme:
//!
//! | row name | sealed value |
//! |---|---|
//! | [`CLIENT_SECRET`] | `{"client_id": …, "client_secret": …}` |
//! | [`REFRESH_SECRET`] | `{"refresh_token": …, "expires_at": …}` |
//!
//! **No action here can return either value.** `client_get` answers the client id and whether a
//! secret is set; `status` answers the connection state and the access token's expiry. There is no
//! reveal action, and the test suite greps every response body for the value it supplied.
//!
//! # Publishing (slice B)
//!
//! `youtube.upload` validates one upload and enqueues the `youtube.upload` job; it never calls
//! Google itself, because the bytes are read and the video uploaded by the worker. `youtube.privacy`
//! and `youtube.retract` are synchronous: they refresh the tenant's access token and call
//! `videos.update` / `videos.delete` through the same provider.
//!
//! **The upload job's idempotency is honest and bounded.** YouTube has no idempotency key. The job
//! records the provider's `video_id` in its own `payload.result`; before uploading, the worker reads
//! that value and, if it is already there, finishes with it instead of uploading again. A retried
//! attempt of the SAME job therefore cannot double-upload **once the id has been recorded**. Two
//! different jobs for the same document can upload twice, and a crash in the window between
//! YouTube's acceptance and the result write leaves no id to find; both are documented, not hidden.
//!
//! # Consent: the upload scope is declared here
//!
//! The tenant's browser starts the flow at [`consent_url`], built from the tenant's stored client
//! id and the redirect URI registered with Google. [`SCOPES`] is the one declaration of what that
//! consent asks for: `youtube.upload` (the worker's `videos.insert`) **and** the channel scopes
//! `youtube.privacy`/`youtube.retract` need. A grant issued without the upload scope can refresh
//! and change videos, but Google refuses every upload, so the URL must carry it. Both doors that
//! seal a grant — `youtube.connect` and `youtube.token_import` — verify that the token carries
//! every declared scope and refuse with `youtube-insufficient-scopes` before writing anything.
//!
//! # The provider
//!
//! The token exchange is behind [`YouTubeProvider`], so these handlers never speak HTTP and a test
//! can supply a stub. The Google implementation is `integrations::youtube`; production installs
//! nothing and `provider()` falls back to it. [`install_provider`] is the one test seam, and
//! nothing else calls it.
//!
//! # A new client id disconnects
//!
//! A refresh token is issued to the client that performed the consent. When `client_set` stores a
//! **different** client id, the stored grant can no longer be refreshed, so it is deleted in the
//! same transaction and `status` reports `connected: false` until the tenant consents again. A
//! rotation of the same client's secret keeps the grant (Google allows that).

use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;

use chrono::{DateTime, Utc};
use conveyor_domain::{TenantId, Version};
use conveyor_store as store;
use conveyor_store::secret::{SecretError, SecretRecord};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::secret_error;
use crate::integrations::youtube::GoogleTokenProvider;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;
use crate::views::EmptyIn;

/// Store the tenant's Google OAuth client.
pub const CLIENT_SET: &str = "youtube.client_set";
/// Read the configured client id (never the secret).
pub const CLIENT_GET: &str = "youtube.client_get";
/// Import an existing OAuth grant (client id/secret and refresh token) without a consent round-trip.
pub const TOKEN_IMPORT: &str = "youtube.token_import";
/// Build the tenant's Google consent URL from its stored client and a redirect URI.
pub const CONSENT_URL: &str = "youtube.consent_url";
/// Exchange a consent code for a stored refresh token.
pub const CONNECT: &str = "youtube.connect";
/// Report the connection state (never a token).
pub const STATUS: &str = "youtube.status";
/// Drop the stored refresh token. Idempotent.
pub const DISCONNECT: &str = "youtube.disconnect";
/// Validate one upload and enqueue the `youtube.upload` job.
pub const UPLOAD: &str = "youtube.upload";
/// Set an uploaded video's privacy (`videos.update`). Idempotent.
pub const PRIVACY: &str = "youtube.privacy";
/// Delete an uploaded video (`videos.delete`). Idempotent.
pub const RETRACT: &str = "youtube.retract";
/// Upload a custom thumbnail (`videos.thumbnails.set`, multipart PNG/JPEG).
pub const THUMBNAIL: &str = "youtube.thumbnail";
/// Upload a caption track (`captions.insert`, multipart SRT/VTT).
pub const CAPTION: &str = "youtube.caption";
/// Add a video to a playlist (`playlistItems.insert`).
pub const PLAYLIST_ADD: &str = "youtube.playlist_add";
/// Update a video's title, description, tags or category (`videos.update`).
pub const VIDEO_UPDATE: &str = "youtube.video_update";
/// Read a video's provider-reported visibility (`videos.list`).
pub const VIDEO_STATUS: &str = "youtube.video_status";

/// Every action this module publishes, in registration order.
pub const ACTIONS: [&str; 15] = [
    CLIENT_SET,
    CLIENT_GET,
    TOKEN_IMPORT,
    CONSENT_URL,
    CONNECT,
    STATUS,
    DISCONNECT,
    UPLOAD,
    PRIVACY,
    RETRACT,
    THUMBNAIL,
    CAPTION,
    PLAYLIST_ADD,
    VIDEO_UPDATE,
    VIDEO_STATUS,
];

/// The job kind `youtube.upload` enqueues. The action and the worker share this one spelling.
pub const UPLOAD_KIND: &str = UPLOAD;

/// The upload job's attempts: the first dispatch plus one retry. A retry can only double-upload in
/// the crash window between YouTube's acceptance and the `result.video_id` write — a recorded id
/// makes the retry a finish, not a second upload.
pub const UPLOAD_MAX_ATTEMPTS: i32 = 2;

/// The sealed secret holding `{"client_id", "client_secret"}`.
pub const CLIENT_SECRET: &str = "youtube.oauth_client";

/// The sealed secret holding `{"refresh_token", "expires_at"}`.
pub const REFRESH_SECRET: &str = "youtube.refresh_token";

/// A client id is short; this bound only stops an accidental paste of a whole document.
const CLIENT_ID_MAX: usize = 512;
/// A Google client secret is ~35 characters; 2 KiB is generous and bounded.
const CLIENT_SECRET_MAX: usize = 2048;
/// An authorization code is opaque but short-lived; a certificate chain must not fit here.
const CODE_MAX: usize = 4096;
/// A refresh token is opaque; this bound only stops an accidental document paste.
const REFRESH_TOKEN_MAX: usize = 4096;
/// The redirect URI must equal the one registered with Google.
const REDIRECT_URI_MAX: usize = 2048;
/// YouTube's title cap.
const TITLE_MAX: usize = 100;
/// YouTube's description cap.
const DESCRIPTION_MAX: usize = 5_000;
/// The reference's DoS ceiling on the tag list (YouTube's real cap is a byte budget).
const TAGS_MAX: usize = 500;
/// The reference's per-tag cap.
const TAG_MAX: usize = 100;
/// A YouTube video id is 11 base64url characters; this bound only stops a pasted document.
const VIDEO_ID_MAX: usize = 64;
/// A playlist id has the same base64url-ish shape as a video id; bounded for the same reason.
const PLAYLIST_ID_MAX: usize = 64;
/// A caption track language tag (BCP-47-ish), e.g. `en`, `en-US`.
const LANGUAGE_MAX: usize = 35;
/// A caption track display name cap.
const CAPTION_NAME_MAX: usize = 150;
/// Youtube's custom thumbnail ceiling: 2 MiB.
pub const MAX_THUMBNAIL_BYTES: usize = 2 * 1024 * 1024;
/// A caption track is text; 10 MiB is the ordinary document cap and bounds the multipart body.
const MAX_CAPTION_BYTES: usize = crate::documents::MAX_UPLOAD_BYTES;
/// The thumbnail content types YouTube accepts.
pub const THUMBNAIL_CONTENT_TYPES: [&str; 2] = ["image/png", "image/jpeg"];
/// The caption document content types this module accepts (SRT and WebVTT).
pub const CAPTION_CONTENT_TYPES: [&str; 2] = ["application/x-subrip", "text/vtt"];

/// The three visibility values `videos.insert`/`videos.update` accept.
pub const PRIVACIES: [&str; 3] = ["public", "unlisted", "private"];

/// Google's OAuth consent endpoint. `youtube.connect` is only half of the flow: the tenant's
/// browser first visits the URL [`consent_url`] builds, and Google returns the `code` it exchanges.
pub const CONSENT_ENDPOINT: &str = "https://accounts.google.com/o/oauth2/auth";

/// The scopes this app asks the tenant to grant. `youtube.upload` is the publishing capability;
/// `youtube.readonly` and `youtube.force-ssl` are the channel scopes `youtube.privacy`
/// (`videos.update`) and `youtube.retract` (`videos.delete`) need.
pub const SCOPES: [&str; 3] = [
    "https://www.googleapis.com/auth/youtube.upload",
    "https://www.googleapis.com/auth/youtube.readonly",
    "https://www.googleapis.com/auth/youtube.force-ssl",
];

/// Build the tenant's Google consent URL: where its browser goes before `youtube.connect`.
///
/// `redirect_uri` must be the exact one registered with Google for the tenant's client.
/// Offline access and an explicit prompt are requested because `youtube.connect` refuses a grant
/// with no refresh token, and Google only issues one for an offline consent.
pub fn consent_url(client_id: &str, redirect_uri: &str) -> String {
    let scope = SCOPES.join(" ");
    format!(
        "{CONSENT_ENDPOINT}?response_type=code&client_id={}&redirect_uri={}&scope={}&access_type=offline&prompt=consent",
        encode_query_value(client_id),
        encode_query_value(redirect_uri),
        encode_query_value(&scope),
    )
}

/// Percent-encode one query-string value: the RFC 3986 unreserved characters stay literal and a
/// space becomes `+`, which is the form Google's consent endpoint expects between scopes.
fn encode_query_value(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'~' | b'-' | b'.' | b'_' => {
                encoded.push(char::from(byte));
            }
            b' ' => encoded.push('+'),
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

// ── the provider trait ──────────────────────────────────────────────────────────────────────

/// A boxed provider future. The trait is object-safe, so production can hold one provider for the
/// process and a test can hold a stub.
pub type ProviderFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, YouTubeError>> + Send + 'a>>;

/// What a token exchange or refresh yields.
///
/// The tokens are secrets: [`Debug`] is hand-written to redact them, because a future `?` or a
/// `tracing::debug!` must not be able to print one.
#[derive(Clone, PartialEq, Eq)]
pub struct TokenSet {
    /// The bearer for the Data API. Never returned by an action.
    pub access_token: String,
    /// The durable grant. `None` on a refresh that did not rotate it.
    pub refresh_token: Option<String>,
    /// When [`Self::access_token`] expires.
    pub expires_at: DateTime<Utc>,
    /// The OAuth scopes Google reports as granted for this token. `youtube.connect` and
    /// `youtube.token_import` require every scope in [`SCOPES`] before sealing a grant.
    pub scopes: Vec<String>,
}

impl std::fmt::Debug for TokenSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TokenSet")
            .field("access_token", &"<redacted>")
            .field(
                "refresh_token",
                &self.refresh_token.as_ref().map(|_| "<redacted>"),
            )
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// Why a provider call did not produce a token set.
///
/// The provider's response body is deliberately absent: it is untrusted text that may echo the
/// client secret, and this enum's `Display` reaches a problem document.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum YouTubeError {
    /// The token endpoint could not be reached, or no HTTP client could be built.
    #[error("the YouTube token endpoint could not be reached")]
    Unavailable,
    /// The endpoint answered non-2xx with no parseable Google error envelope.
    #[error("the YouTube token endpoint refused the request with status {status}")]
    Refused {
        /// The upstream HTTP status.
        status: u16,
    },
    /// A non-2xx Google API response whose safe `error.errors[].reason` and `error.message` were
    /// parsed from JSON. The values are sanitized/truncated and never include request credentials.
    #[error("the YouTube API refused the request with status {status}")]
    Google {
        /// The upstream HTTP status.
        status: u16,
        /// The first `error.errors[].reason`, e.g. `quotaExceeded`.
        reason: Option<String>,
        /// The sanitized `error.message`, bounded and control-character-free.
        message: Option<String>,
    },
    /// The provider does not implement this transport call (a stub in tests).
    #[error("the YouTube provider does not support this request")]
    Unsupported,
    /// A 2xx whose body was not the shape this client reads.
    #[error("the YouTube token response could not be read")]
    InvalidResponse,
    /// The token response carried no scope and the tokeninfo fallback could not verify one.
    #[error("the YouTube token response carried no verifiable scopes")]
    ScopeUnverified,
}

/// What a provider error means for retry and reconnect decisions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YouTubeErrorClass {
    /// Worth retrying: transport outage, 5xx, 429, quota/rate limits or transient Google reasons.
    Transient,
    /// The stored grant is invalid or expired; the tenant must reconnect.
    Auth,
    /// The grant is valid but lacks permission for the operation.
    Permission,
    /// The request itself was refused (bad metadata, malformed id, …).
    InvalidRequest,
    /// A provider stub does not implement the call.
    Unsupported,
}

impl YouTubeError {
    /// The safe Google `reason` token, when the response carried one.
    pub fn google_reason(&self) -> Option<&str> {
        match self {
            Self::Google { reason, .. } => reason.as_deref(),
            _ => None,
        }
    }

    /// The safe, bounded Google `message`, when the response carried one.
    pub fn google_message(&self) -> Option<&str> {
        match self {
            Self::Google { message, .. } => message.as_deref(),
            _ => None,
        }
    }

    /// The upstream HTTP status, when there was one.
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Refused { status } | Self::Google { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// Classify the error for retry/reconnect/permission handling.
    pub fn class(&self) -> YouTubeErrorClass {
        match self {
            Self::Unavailable | Self::InvalidResponse => YouTubeErrorClass::Transient,
            Self::ScopeUnverified => YouTubeErrorClass::InvalidRequest,
            Self::Unsupported => YouTubeErrorClass::Unsupported,
            Self::Refused { status } => classify_status(*status, None),
            Self::Google { status, reason, .. } => classify_status(*status, reason.as_deref()),
        }
    }

    /// True when retrying cannot fix the failure (credentials, permission, invalid request).
    pub fn is_retryable(&self) -> bool {
        self.class() == YouTubeErrorClass::Transient
    }

    /// True when the tenant must reconnect (`youtube.connect` / `youtube.token_import`).
    pub fn requires_reconnect(&self) -> bool {
        self.class() == YouTubeErrorClass::Auth
    }

    /// True when the grant works but lacks permission for this operation.
    pub fn is_permission_denied(&self) -> bool {
        self.class() == YouTubeErrorClass::Permission
    }

    /// A stable machine code for problem documents and job errors.
    pub fn code(&self) -> &'static str {
        if matches!(self, Self::ScopeUnverified) {
            return "youtube-scopes-unverified";
        }
        match self.class() {
            YouTubeErrorClass::Transient => match self.google_reason() {
                Some("quotaExceeded") | Some("dailyLimitExceeded") => "youtube-quota-exceeded",
                Some("rateLimitExceeded") | Some("userRateLimitExceeded") => "youtube-rate-limited",
                _ => "youtube-provider-failed",
            },
            YouTubeErrorClass::Auth => "youtube-reconnect-required",
            YouTubeErrorClass::Permission => "youtube-permission-denied",
            YouTubeErrorClass::InvalidRequest => "youtube-invalid-request",
            YouTubeErrorClass::Unsupported => "youtube-unsupported",
        }
    }

    /// A safe human-readable summary: the status, the Google reason and the bounded message.
    /// Never includes request credentials (none are carried by this type).
    pub fn safe_summary(&self) -> String {
        match self {
            Self::Unavailable => "the YouTube API could not be reached".to_owned(),
            Self::InvalidResponse => {
                "the YouTube API answered a body this client could not read".to_owned()
            }
            Self::ScopeUnverified => {
                "the YouTube token response carried no verifiable scopes".to_owned()
            }
            Self::Unsupported => "the YouTube provider does not support this call".to_owned(),
            Self::Refused { status } => {
                format!("the YouTube API refused the request with status {status}")
            }
            Self::Google {
                status,
                reason,
                message,
            } => {
                let mut out = format!("the YouTube API refused the request with status {status}");
                if let Some(reason) = reason {
                    out.push_str(&format!(" ({reason})"));
                }
                if let Some(message) = message {
                    out.push_str(&format!(": {message}"));
                }
                out
            }
        }
    }
}

/// Classify one status and optional Google reason.
fn classify_status(status: u16, reason: Option<&str>) -> YouTubeErrorClass {
    let reason = reason.unwrap_or_default();
    let normalized = reason.to_ascii_lowercase();
    if matches!(
        normalized.as_str(),
        "autherror"
            | "invalidcredentials"
            | "unauthorized"
            | "invalid_grant"
            | "invalid_client"
            | "accountclosed"
    ) || status == 401
    {
        return YouTubeErrorClass::Auth;
    }
    // Quota/rate-limit reasons often arrive with HTTP 403; the reason is more specific than the
    // status, so check transient reasons before the permission fallback.
    if matches!(
        normalized.as_str(),
        "quotaexceeded"
            | "dailylimitexceeded"
            | "ratelimitexceeded"
            | "userratelimitexceeded"
            | "transientfailure"
            | "backenderror"
            | "internalerror"
    ) || status == 429
        || status >= 500
    {
        return YouTubeErrorClass::Transient;
    }
    if matches!(
        normalized.as_str(),
        "insufficientpermissions"
            | "forbidden"
            | "accessnotconfigured"
            | "youtubeheaderpermissiondenied"
            | "ineligibleaccount"
    ) || status == 403
    {
        return YouTubeErrorClass::Permission;
    }
    YouTubeErrorClass::InvalidRequest
}

/// One video to upload: the metadata the Data API takes, plus the document's bytes.
///
/// [`Debug`] is hand-written so a 10 MiB document cannot be printed into a log line by a future
/// `tracing::debug!(?request)`.
#[derive(Clone, PartialEq, Eq)]
pub struct UploadRequest {
    /// The video title (1–100 characters).
    pub title: String,
    /// The optional description (≤ 5000 characters).
    pub description: Option<String>,
    /// One of [`PRIVACIES`].
    pub privacy: String,
    /// Video tags, each ≤ 100 characters.
    pub tags: Vec<String>,
    /// Optional scheduled publication time (RFC 3339 UTC), sent as `status.publishAt`.
    pub publish_at: Option<String>,
    /// Optional YouTube category id; defaults to the transport's `DEFAULT_CATEGORY_ID`.
    pub category_id: Option<String>,
    /// Optional `status.selfDeclaredMadeForKids` value.
    pub made_for_kids: Option<bool>,
    /// Optional `notifySubscribers` query parameter for `videos.insert`.
    pub notify_subscribers: Option<bool>,
    /// The document's content type, e.g. `video/mp4`.
    pub content_type: String,
    /// The video bytes.
    pub bytes: Vec<u8>,
}

impl std::fmt::Debug for UploadRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UploadRequest")
            .field("title", &self.title)
            .field("privacy", &self.privacy)
            .field("tags", &self.tags)
            .field("publish_at", &self.publish_at)
            .field("category_id", &self.category_id)
            .field("made_for_kids", &self.made_for_kids)
            .field("notify_subscribers", &self.notify_subscribers)
            .field("content_type", &self.content_type)
            .field("bytes", &format_args!("{} bytes", self.bytes.len()))
            .finish_non_exhaustive()
    }
}

/// One caption track to insert (`captions.insert` multipart upload).
#[derive(Clone, PartialEq, Eq)]
pub struct CaptionRequest {
    /// The video the caption attaches to.
    pub video_id: String,
    /// The language tag, e.g. `en` or `en-US`.
    pub language: String,
    /// The optional display name.
    pub name: Option<String>,
    /// `application/x-subrip` or `text/vtt`.
    pub content_type: String,
    /// The caption document bytes.
    pub bytes: Vec<u8>,
}

impl std::fmt::Debug for CaptionRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CaptionRequest")
            .field("video_id", &self.video_id)
            .field("language", &self.language)
            .field("name", &self.name)
            .field("content_type", &self.content_type)
            .field("bytes", &format_args!("{} bytes", self.bytes.len()))
            .finish_non_exhaustive()
    }
}

/// A partial metadata update for one video (`videos.update`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoUpdateRequest {
    /// The video to update.
    pub video_id: String,
    /// Optional new title.
    pub title: Option<String>,
    /// Optional new description (empty clears it).
    pub description: Option<String>,
    /// Optional replacement tag list.
    pub tags: Option<Vec<String>>,
    /// Optional new category id.
    pub category_id: Option<String>,
}

/// One video's provider-reported state. The live acceptance proof reads it after a privacy change
/// and after a retraction, so "holds the requested privacy" and "absent" are provider facts and
/// never inferred from a 2xx.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoState {
    /// The visibility the provider reports: `public`, `unlisted` or `private`.
    pub privacy: String,
}

/// One video's current snippet metadata. `videos.update` with `part=snippet` replaces the whole
/// snippet and requires `title` and `categoryId`, so an update reads this first and sends the
/// complete merged result rather than only the fields the caller supplied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoSnippet {
    /// The current title.
    pub title: String,
    /// The current description, when the provider reports one.
    pub description: Option<String>,
    /// The current tags, when the provider reports any.
    pub tags: Option<Vec<String>>,
    /// The current category id.
    pub category_id: String,
}

/// The token endpoint and the Data API calls, behind one trait so actions and the worker depend
/// on the contract and not on the network.
pub trait YouTubeProvider: Send + Sync {
    /// Exchange an authorization code for a token set.
    fn exchange_code<'a>(
        &'a self,
        client_id: &'a str,
        client_secret: &'a str,
        code: &'a str,
        redirect_uri: &'a str,
    ) -> ProviderFuture<'a, TokenSet>;

    /// Refresh an access token. Slice A stores the grant; the upload slice calls this.
    fn refresh<'a>(
        &'a self,
        client_id: &'a str,
        client_secret: &'a str,
        refresh_token: &'a str,
    ) -> ProviderFuture<'a, TokenSet>;

    /// Upload one video and answer its id (`videos.insert`).
    fn upload<'a>(
        &'a self,
        access_token: &'a str,
        request: UploadRequest,
    ) -> ProviderFuture<'a, String>;

    /// Set one video's visibility (`videos.update` with `part=status`).
    fn set_privacy<'a>(
        &'a self,
        access_token: &'a str,
        video_id: &'a str,
        privacy: &'a str,
    ) -> ProviderFuture<'a, ()>;

    /// Delete one video (`videos.delete`). A video the account no longer has is a success: the
    /// caller asked for it to be gone, and it is.
    fn retract<'a>(&'a self, access_token: &'a str, video_id: &'a str) -> ProviderFuture<'a, ()>;

    /// Read one video's visibility (`videos.list` with `part=status`). `None` means the account
    /// does not hold the video — the live proof's evidence that a retraction happened.
    fn video_state<'a>(
        &'a self,
        access_token: &'a str,
        video_id: &'a str,
    ) -> ProviderFuture<'a, Option<VideoState>>;

    /// Read one video's current snippet (`videos.list` with `part=snippet`). `None` means the
    /// account does not hold the video.
    fn video_snippet<'a>(
        &'a self,
        _access_token: &'a str,
        _video_id: &'a str,
    ) -> ProviderFuture<'a, Option<VideoSnippet>> {
        Box::pin(async move { Err(YouTubeError::Unsupported) })
    }

    /// Set a video's custom thumbnail (`videos.thumbnails.set` multipart upload).
    fn set_thumbnail<'a>(
        &'a self,
        _access_token: &'a str,
        _video_id: &'a str,
        _content_type: &'a str,
        _bytes: Vec<u8>,
    ) -> ProviderFuture<'a, ()> {
        Box::pin(async move { Err(YouTubeError::Unsupported) })
    }

    /// Insert a caption track (`captions.insert` multipart upload) and answer its caption id.
    fn insert_caption<'a>(
        &'a self,
        _access_token: &'a str,
        _request: CaptionRequest,
    ) -> ProviderFuture<'a, String> {
        Box::pin(async move { Err(YouTubeError::Unsupported) })
    }

    /// Add a video to a playlist (`playlistItems.insert`) and answer the playlist item id.
    fn add_to_playlist<'a>(
        &'a self,
        _access_token: &'a str,
        _playlist_id: &'a str,
        _video_id: &'a str,
    ) -> ProviderFuture<'a, String> {
        Box::pin(async move { Err(YouTubeError::Unsupported) })
    }

    /// Update one video's snippet metadata (`videos.update` with `part=snippet`). The caller
    /// sends the complete snippet: a whole-part write replaces every omitted snippet field.
    fn update_video<'a>(
        &'a self,
        _access_token: &'a str,
        _request: VideoUpdateRequest,
    ) -> ProviderFuture<'a, ()> {
        Box::pin(async move { Err(YouTubeError::Unsupported) })
    }

    /// Best-effort revoke of a stored refresh token at the OAuth server.
    fn revoke<'a>(&'a self, _refresh_token: &'a str) -> ProviderFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }
}

/// The production provider, a handle over a process-wide HTTP client and the public endpoints.
static GOOGLE: GoogleTokenProvider = GoogleTokenProvider::PRODUCTION;

/// The installed provider, if a test installed one. Set once, before the first invocation.
static INSTALLED: OnceLock<Box<dyn YouTubeProvider>> = OnceLock::new();

/// Install the process's provider. Returns `false` when one is already installed.
///
/// The only caller is a test binary: production leaves this unset and `provider()` answers
/// [`GoogleTokenProvider`]. It exists because `youtube.connect` must be exercisable end to end
/// through the real HTTP/MCP transports without a network call, and threading a provider through
/// `HandlerCtx` would put a test concern on every action.
pub fn install_provider(provider: Box<dyn YouTubeProvider>) -> bool {
    INSTALLED.set(provider).is_ok()
}

/// The provider this process uses.
pub fn installed_provider() -> &'static dyn YouTubeProvider {
    provider()
}

fn provider() -> &'static dyn YouTubeProvider {
    match INSTALLED.get() {
        Some(provider) => provider.as_ref(),
        None => &GOOGLE,
    }
}

/// Map a provider failure to a refusal. The detail is constant: no upstream text and no argument
/// (a client secret or an authorization code) can reach it. The safe reason/message (when Google
/// answered error JSON) is logged and may be included in a bounded safe suffix, never a request
/// credential.
fn provider_error(error: YouTubeError, action: &str) -> ActionError {
    let summary = error.safe_summary();
    tracing::error!(error = %summary, code = error.code(), action, "youtube: the token request failed");
    ActionError::new(
        502,
        "youtube-provider-failed",
        format!("the YouTube token request failed; the connection was not stored ({summary})"),
    )
}

/// Map a Data API failure to a refusal. The upstream body never reaches this document; only the
/// parsed, sanitized Google reason/message and the retry/reconnect classification surface.
fn data_error(error: YouTubeError, action: &str, what: &str) -> ActionError {
    let summary = error.safe_summary();
    let code = error.code();
    tracing::error!(error = %summary, %code, action, "youtube: the {what} request failed");
    let status = match error.class() {
        YouTubeErrorClass::Transient => 502,
        YouTubeErrorClass::Auth => 401,
        YouTubeErrorClass::Permission => 403,
        YouTubeErrorClass::InvalidRequest => 422,
        YouTubeErrorClass::Unsupported => 501,
    };
    ActionError::new(
        status,
        code,
        format!("the YouTube {what} request failed: {summary}"),
    )
}

/// The declared [`SCOPES`] that `granted` does not include, in declaration order.
fn missing_scopes(granted: &[String]) -> Vec<&'static str> {
    SCOPES
        .iter()
        .copied()
        .filter(|required| !granted.iter().any(|scope| scope.trim() == *required))
        .collect()
}

/// Refuse a grant that does not carry every declared scope. No secret may be sealed for such a
/// grant: every publishing action would fail at Google, so the tenant must consent or import again.
fn require_scopes(granted: &[String], action: &str) -> Result<(), ActionError> {
    let missing = missing_scopes(granted);
    if missing.is_empty() {
        return Ok(());
    }
    tracing::warn!(
        action,
        missing = ?missing,
        "youtube: the grant lacks required scopes"
    );
    Err(ActionError::new(
        403,
        "youtube-insufficient-scopes",
        format!(
            "the YouTube grant is missing required scopes: {}; reconnect with youtube.connect or youtube.token_import with all declared scopes",
            missing.join(", ")
        ),
    ))
}

/// The tenant has no stored client or grant: an upload cannot be attempted and a video cannot be
/// changed. Names the actions that fix it rather than surfacing a provider error.
fn not_connected(action: &str) -> ActionError {
    tracing::warn!(action, "youtube: no stored connection");
    ActionError::new(
        422,
        "youtube_not_configured",
        "no YouTube connection is stored for this tenant; call youtube.client_set and youtube.connect or youtube.token_import first",
    )
}

/// The tenant's OAuth client and durable grant, opened from the sealed store. Never serialisable:
/// it exists in a caller's memory for one provider call.
#[derive(Clone)]
pub struct Credentials {
    /// The Google OAuth client id.
    pub client_id: String,
    /// The Google OAuth client secret.
    pub client_secret: String,
    /// The durable refresh token.
    pub refresh_token: String,
}

impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Credentials")
            .field("client_id", &self.client_id)
            .field("client_secret", &"<redacted>")
            .field("refresh_token", &"<redacted>")
            .finish()
    }
}

/// Why the stored connection could not be read.
#[derive(Debug, thiserror::Error)]
pub enum ConnectionError {
    /// The sealed store refused the read (a missing KEK, a database failure).
    #[error("the YouTube secret store failed: {0}")]
    Store(#[from] SecretError),
    /// A row exists but is not the envelope this module wrote.
    #[error("the stored YouTube envelope is not readable")]
    Unreadable,
}

/// Why an access token could not be refreshed.
#[derive(Debug, thiserror::Error)]
pub enum AccessTokenError {
    /// No connection is stored, or it could not be read.
    #[error(transparent)]
    Connection(#[from] ConnectionError),
    /// The provider refused the refresh.
    #[error(transparent)]
    Provider(#[from] YouTubeError),
}

/// The tenant's stored client and grant, or `None` when either is missing.
///
/// The worker reads this too: it is the one door to the sealed connection, so a test can install a
/// stub provider without also stubbing the secret store.
pub async fn connection(
    tx: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<Credentials>, ConnectionError> {
    let Some(client_raw) = open_raw(&mut *tx, tenant, CLIENT_SECRET).await? else {
        return Ok(None);
    };
    let Some(token_raw) = open_raw(&mut *tx, tenant, REFRESH_SECRET).await? else {
        return Ok(None);
    };
    let client: StoredClient =
        serde_json::from_slice(&client_raw).map_err(|_| ConnectionError::Unreadable)?;
    let token: StoredToken =
        serde_json::from_slice(&token_raw).map_err(|_| ConnectionError::Unreadable)?;
    Ok(Some(Credentials {
        client_id: client.client_id,
        client_secret: client.client_secret,
        refresh_token: token.refresh_token,
    }))
}

/// Refresh the tenant's access token through `provider`.
///
/// `Ok(None)` means there is no stored connection (a caller answers [`not_connected`]). If the
/// provider returns a rotated refresh token, the sealed grant is updated in the same transaction
/// so a rotation is never lost.
pub async fn access_token(
    tx: &mut PgConnection,
    provider: &dyn YouTubeProvider,
    tenant: TenantId,
) -> Result<Option<String>, AccessTokenError> {
    let Some(credentials) = connection(&mut *tx, tenant).await? else {
        return Ok(None);
    };
    let tokens = provider
        .refresh(
            &credentials.client_id,
            &credentials.client_secret,
            &credentials.refresh_token,
        )
        .await?;
    if let Some(rotated) = tokens
        .refresh_token
        .as_deref()
        .filter(|token| !token.is_empty() && *token != credentials.refresh_token)
        && let Err(error) = persist_refresh_token(tx, tenant, rotated, tokens.expires_at).await
    {
        tracing::error!(%error, "youtube: the rotated refresh token could not be stored");
        return Err(AccessTokenError::Connection(ConnectionError::Store(error)));
    }
    Ok(Some(tokens.access_token))
}

/// Replace the sealed grant envelope with a rotated refresh token in the caller's transaction.
async fn persist_refresh_token(
    tx: &mut PgConnection,
    tenant: TenantId,
    refresh_token: &str,
    expires_at: DateTime<Utc>,
) -> Result<(), SecretError> {
    let encoded = serde_json::to_vec(&StoredToken {
        refresh_token: refresh_token.to_owned(),
        expires_at,
    })
    .map_err(|_| SecretError::Undecryptable)?;
    let records = store::secret::list_secrets_tx(&mut *tx, tenant).await?;
    let Some(record) = records
        .into_iter()
        .find(|record| record.name == REFRESH_SECRET)
    else {
        return Ok(());
    };
    let version = u64::try_from(record.version)
        .ok()
        .and_then(|raw| Version::new(raw).ok())
        .ok_or(SecretError::Undecryptable)?;
    store::secret::rotate_secret_tx(&mut *tx, tenant, record.id, version, &encoded).await?;
    Ok(())
}

// ── stored envelopes (never serialised to a response) ──────────────────────────────────────

/// The sealed client envelope.
#[derive(Clone, Serialize, Deserialize)]
struct StoredClient {
    client_id: String,
    client_secret: String,
}

/// The sealed grant envelope.
#[derive(Clone, Serialize, Deserialize)]
struct StoredToken {
    refresh_token: String,
    expires_at: DateTime<Utc>,
}

// ── input and output documents ─────────────────────────────────────────────────────────────

/// `youtube.client_set` input. The secret is write-only.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClientSetIn {
    /// The Google OAuth client id, e.g. `123-abc.apps.googleusercontent.com`.
    pub client_id: String,
    /// The client secret. Sealed at rest; never returned, logged or put in an error.
    #[schemars(extend("x-secret" = true))]
    pub client_secret: String,
}

/// `youtube.client_set` output — the id, and the fact that a secret is now set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClientSetOut {
    /// The stored client id.
    pub client_id: String,
    /// Always `true` after a successful set; a boolean rather than the value.
    pub secret_set: bool,
}

/// `youtube.client_get` output — the id and whether a secret is set, never the secret.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClientGetOut {
    /// The stored client id, or `null` when the tenant has not configured a client.
    pub client_id: Option<String>,
    /// Whether a client secret is stored.
    pub secret_set: bool,
}

/// `youtube.token_import` input — an existing OAuth grant, carried write-only.
///
/// This is the migration door for a grant obtained elsewhere (the retired w2v platform channel):
/// `youtube.connect` only accepts a fresh consent code, so a tenant moving a working refresh token
/// must be able to present it directly. The handler refreshes the grant once through the provider,
/// so an import that succeeds proves the credential before anything is sealed.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TokenImportIn {
    /// The Google OAuth client id the grant was issued to.
    pub client_id: String,
    /// The client secret for that client id. Sealed at rest; never returned, logged or errored.
    #[schemars(extend("x-secret" = true))]
    pub client_secret: String,
    /// The refresh token. Sealed at rest; never returned, logged or errored.
    #[schemars(extend("x-secret" = true))]
    pub refresh_token: String,
}

impl std::fmt::Debug for TokenImportIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TokenImportIn")
            .field("client_id", &self.client_id)
            .field("client_secret", &"<redacted>")
            .field("refresh_token", &"<redacted>")
            .finish()
    }
}

/// `youtube.token_import` output — booleans and the id, never a credential.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TokenImportOut {
    /// The stored client id.
    pub client_id: String,
    /// Always `true` after a successful import.
    pub secret_set: bool,
    /// Always `true` after a successful import.
    pub refresh_token_set: bool,
}

/// `youtube.consent_url` input — the redirect URI registered with Google for this tenant's client.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConsentUrlIn {
    /// The exact redirect URI registered with Google; `youtube.connect` must be given the same one.
    pub redirect_uri: String,
}

/// `youtube.consent_url` output — where the tenant's browser goes before `youtube.connect`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ConsentUrlOut {
    /// The Google consent URL, carrying the declared [`SCOPES`] and this redirect URI.
    pub url: String,
    /// The scopes the URL asks the tenant to grant, so a caller can show them before redirecting.
    pub scopes: Vec<String>,
}

/// `youtube.connect` input — the consent answer and the URI it was issued for.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConnectIn {
    /// The `code` Google redirected back with. Single-use and short-lived.
    pub code: String,
    /// The exact redirect URI registered with Google for that client.
    pub redirect_uri: String,
}

/// `youtube.connect` output — the connection exists, and when the access token expires.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ConnectOut {
    /// `true` when the refresh token was sealed and stored.
    pub connected: bool,
    /// When the access token obtained in this exchange expires.
    pub expires_at: DateTime<Utc>,
}

/// `youtube.status` output.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StatusOut {
    /// Whether a refresh token is stored for this tenant.
    pub connected: bool,
    /// When the stored access token expires; `null` when disconnected.
    pub expires_at: Option<DateTime<Utc>>,
    /// Whether the tenant has configured its OAuth client.
    pub client_configured: bool,
}

/// `youtube.disconnect` output. Always `connected: false`, including when already disconnected.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DisconnectOut {
    /// Always `false`: the action succeeds by making this so.
    pub connected: bool,
}

/// `youtube.upload` input — the document and the metadata `videos.insert` takes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UploadIn {
    /// The document whose bytes are the video (`video/*`, stored in this tenant's object store).
    pub document_id: Uuid,
    /// The video title (1–100 characters).
    pub title: String,
    /// The optional description (≤ 5000 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `public`, `unlisted` or `private`.
    pub privacy: String,
    /// Optional tags, each ≤ 100 characters, at most 500 of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Optional scheduled publication time, RFC 3339; requires `privacy = "private"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publish_at: Option<String>,
    /// Optional YouTube category id (numeric); defaults to the transport's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category_id: Option<String>,
    /// Optional self-declared made-for-kids flag (`status.selfDeclaredMadeForKids`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made_for_kids: Option<bool>,
    /// Optional notification flag (`notifySubscribers`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify_subscribers: Option<bool>,
}

/// `youtube.upload` output — the job the worker will run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UploadOut {
    /// The `job` row this upload became. A live job with the same parameters is joined, not raced.
    pub job_id: Uuid,
}

/// `youtube.privacy` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PrivacyIn {
    /// The video id `youtube.upload` recorded.
    pub video_id: String,
    /// `public`, `unlisted` or `private`.
    pub privacy: String,
}

/// `youtube.privacy` output — the video id and the visibility it now holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PrivacyOut {
    /// The video id the caller supplied.
    pub video_id: String,
    /// The visibility the provider accepted.
    pub privacy: String,
}

/// `youtube.retract` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RetractIn {
    /// The video id `youtube.upload` recorded.
    pub video_id: String,
}

/// `youtube.retract` output. Always `retracted: true` on success, including when the video was
/// already gone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RetractOut {
    /// Always `true`: the action succeeds by making the video absent.
    pub retracted: bool,
}

/// `youtube.thumbnail` input: the video and the stored PNG/JPEG document (≤ 2 MiB).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ThumbnailIn {
    /// The video id `youtube.upload` recorded.
    pub video_id: String,
    /// The stored thumbnail document (`image/png` or `image/jpeg`, at most 2 MiB).
    pub document_id: Uuid,
}

/// `youtube.thumbnail` output — the provider call's result and the stored document reference.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ThumbnailOut {
    /// The video id the caller supplied.
    pub video_id: String,
    /// The document whose bytes were uploaded.
    pub document_id: Uuid,
    /// The stored document's content type.
    pub content_type: String,
    /// The stored document's content hash.
    pub content_hash: String,
    /// The stored document's byte length.
    pub size_bytes: u64,
    /// Always `true` after a successful upload.
    pub thumbnail_set: bool,
}

/// `youtube.caption` input: the video and the stored SRT/VTT caption document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptionIn {
    /// The video id `youtube.upload` recorded.
    pub video_id: String,
    /// The stored caption document (`application/x-subrip` or `text/vtt`).
    pub document_id: Uuid,
    /// The caption track language tag, e.g. `en` or `en-US`.
    pub language: String,
    /// Optional caption track display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// `youtube.caption` output — the caption id the provider assigned and the document reference.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CaptionOut {
    /// The video id the caption attaches to.
    pub video_id: String,
    /// The provider's caption id.
    pub caption_id: String,
    /// The caption language tag.
    pub language: String,
    /// The optional caption display name.
    pub name: Option<String>,
    /// The stored caption document.
    pub document_id: Uuid,
    /// The stored document's content type.
    pub content_type: String,
    /// The stored document's content hash.
    pub content_hash: String,
    /// The stored document's byte length.
    pub size_bytes: u64,
}

/// `youtube.playlist_add` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlaylistAddIn {
    /// The playlist id (`PL…`, `UU…`, …).
    pub playlist_id: String,
    /// The video id `youtube.upload` recorded.
    pub video_id: String,
}

/// `youtube.playlist_add` output.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PlaylistAddOut {
    /// The playlist id the caller supplied.
    pub playlist_id: String,
    /// The video id the caller supplied.
    pub video_id: String,
    /// The provider's playlist item id.
    pub playlist_item_id: String,
}

/// `youtube.video_update` input — at least one metadata field is required.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VideoUpdateIn {
    /// The video id `youtube.upload` recorded.
    pub video_id: String,
    /// Optional new title (1–100 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional new description (≤ 5000 characters; empty clears it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional replacement tag list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Optional new YouTube category id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category_id: Option<String>,
}

/// `youtube.video_update` output.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VideoUpdateOut {
    /// The video id the caller supplied.
    pub video_id: String,
    /// Always `true` after a successful update.
    pub updated: bool,
    /// The effective title written (the supplied title or the preserved current one).
    pub title: Option<String>,
    /// The effective description written (supplied, preserved, or absent).
    pub description: Option<String>,
    /// The effective tags written (supplied, preserved, or absent).
    pub tags: Option<Vec<String>>,
    /// The effective category id written (supplied or preserved).
    pub category_id: Option<String>,
}

/// `youtube.video_status` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VideoStatusIn {
    /// The video id to read back.
    pub video_id: String,
}

/// `youtube.video_status` output — the provider's read-back, never inferred from a 2xx.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VideoStatusOut {
    /// The video id the caller supplied.
    pub video_id: String,
    /// Whether the account still holds the video.
    pub exists: bool,
    /// The provider-reported visibility, or `null` when the video is absent.
    pub privacy: Option<String>,
}

// ── validation ─────────────────────────────────────────────────────────────────────────────

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// A configuration value: non-empty after trimming, no whitespace inside, bounded.
///
/// Trimming is deliberate: a copied client id or secret commonly arrives with a trailing newline,
/// and no real value contains one. The value stored is the trimmed one.
fn require_value(field: &str, value: &str, max: usize) -> Result<String, ActionError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid(field, "required", "must not be empty"));
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err(invalid(
            field,
            "invalid_value",
            "must not contain whitespace",
        ));
    }
    if trimmed.chars().count() > max {
        return Err(invalid(
            field,
            "invalid_value",
            format!("must be at most {max} characters"),
        ));
    }
    Ok(trimmed.to_owned())
}

/// The redirect URI must be the absolute one Google is configured with. `http` is admitted for a
/// local-development callback; Google itself refuses one that is not registered.
fn require_redirect_uri(value: &str) -> Result<String, ActionError> {
    let trimmed = require_value("redirect_uri", value, REDIRECT_URI_MAX)?;
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err(invalid(
            "redirect_uri",
            "invalid_value",
            "must be an absolute http(s) URI, exactly as registered with Google",
        ));
    }
    Ok(trimmed)
}

/// One of [`PRIVACIES`], trimmed.
fn require_privacy(field: &str, value: &str) -> Result<String, ActionError> {
    let trimmed = value.trim();
    if !PRIVACIES.contains(&trimmed) {
        return Err(invalid(
            field,
            "invalid_value",
            "must be one of public, unlisted, private",
        ));
    }
    Ok(trimmed.to_owned())
}

/// The title `videos.insert` accepts: non-empty after trimming, at most 100 characters.
fn require_title(value: &str) -> Result<String, ActionError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    if trimmed.chars().count() > TITLE_MAX {
        return Err(invalid(
            "title",
            "invalid_value",
            format!("must be at most {TITLE_MAX} characters"),
        ));
    }
    Ok(trimmed.to_owned())
}

/// The description `videos.insert` accepts: optional, at most 5000 characters.
fn require_description(value: &str) -> Result<String, ActionError> {
    let trimmed = value.trim();
    if trimmed.chars().count() > DESCRIPTION_MAX {
        return Err(invalid(
            "description",
            "invalid_value",
            format!("must be at most {DESCRIPTION_MAX} characters"),
        ));
    }
    Ok(trimmed.to_owned())
}

/// The tag list `videos.insert` accepts: at most 500 tags, each non-empty and ≤ 100 characters.
fn require_tags(tags: Vec<String>) -> Result<Vec<String>, ActionError> {
    if tags.len() > TAGS_MAX {
        return Err(invalid(
            "tags",
            "invalid_value",
            format!("must hold at most {TAGS_MAX} tags"),
        ));
    }
    let mut out = Vec::with_capacity(tags.len());
    for tag in tags {
        let trimmed = tag.trim();
        if trimmed.is_empty() {
            return Err(invalid("tags", "invalid_value", "a tag must not be empty"));
        }
        if trimmed.chars().count() > TAG_MAX {
            return Err(invalid(
                "tags",
                "invalid_value",
                format!("each tag must be at most {TAG_MAX} characters"),
            ));
        }
        out.push(trimmed.to_owned());
    }
    Ok(out)
}

/// A video id this module could have recorded: base64url-ish and bounded, so a pasted blob is a
/// validation refusal rather than a request URL.
fn require_video_id(value: &str) -> Result<String, ActionError> {
    require_base64url_id("video_id", value, VIDEO_ID_MAX)
}

/// A base64url-ish id (video or playlist): bounded and restricted so a pasted blob is a validation
/// refusal rather than a request URL.
fn require_base64url_id(field: &str, value: &str, max: usize) -> Result<String, ActionError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid(field, "required", "must not be empty"));
    }
    if trimmed.chars().count() > max
        || !trimmed
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return Err(invalid(
            field,
            "invalid_value",
            format!("must be at most {max} characters of [A-Za-z0-9_-]"),
        ));
    }
    Ok(trimmed.to_owned())
}

/// A playlist id: same shape as a video id.
fn require_playlist_id(value: &str) -> Result<String, ActionError> {
    require_base64url_id("playlist_id", value, PLAYLIST_ID_MAX)
}

/// A YouTube category id: a short decimal string, e.g. `22`.
fn require_category_id(field: &str, value: &str) -> Result<String, ActionError> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > 10 || !trimmed.chars().all(|ch| ch.is_ascii_digit()) {
        return Err(invalid(
            field,
            "invalid_value",
            "must be a short numeric YouTube category id",
        ));
    }
    Ok(trimmed.to_owned())
}

/// A scheduled publication time: RFC 3339, normalized to UTC `Z`.
fn require_publish_at(value: &str) -> Result<String, ActionError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid("publish_at", "required", "must not be empty"));
    }
    let parsed = DateTime::parse_from_rfc3339(trimmed).map_err(|_| {
        invalid(
            "publish_at",
            "invalid_value",
            "must be an RFC 3339 timestamp, e.g. 2027-01-01T12:00:00Z",
        )
    })?;
    Ok(parsed
        .with_timezone(&Utc)
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

/// A caption language tag: bounded `[A-Za-z0-9_-]`, e.g. `en` or `en-US`.
fn require_language(value: &str) -> Result<String, ActionError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid("language", "required", "must not be empty"));
    }
    if trimmed.chars().count() > LANGUAGE_MAX
        || !trimmed
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return Err(invalid(
            "language",
            "invalid_value",
            format!("must be at most {LANGUAGE_MAX} characters of [A-Za-z0-9_-]"),
        ));
    }
    Ok(trimmed.to_owned())
}

/// An optional caption display name, trimmed and bounded.
fn require_caption_name(value: &str) -> Result<String, ActionError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    if trimmed.chars().count() > CAPTION_NAME_MAX {
        return Err(invalid(
            "name",
            "invalid_value",
            format!("must be at most {CAPTION_NAME_MAX} characters"),
        ));
    }
    Ok(trimmed.to_owned())
}

// ── secret row helpers ────────────────────────────────────────────────────────────────────

/// The tenant's secret metadata for `name`, or `None`.
async fn named_record(
    tx: &mut PgConnection,
    tenant: TenantId,
    name: &str,
    action: &str,
) -> Result<Option<SecretRecord>, ActionError> {
    let records = store::secret::list_secrets_tx(&mut *tx, tenant)
        .await
        .map_err(|error| secret_error(error, action))?;
    Ok(records.into_iter().find(|record| record.name == name))
}

/// Open a sealed value by name; a missing row is `None`, not an error.
async fn open_raw(
    tx: &mut PgConnection,
    tenant: TenantId,
    name: &str,
) -> Result<Option<Vec<u8>>, SecretError> {
    match store::secret::open_named_tx(&mut *tx, tenant, name).await {
        Ok(value) => Ok(Some(value)),
        Err(SecretError::NotFound) => Ok(None),
        Err(error) => Err(error),
    }
}

/// [`open_raw`] with an action's error document attached.
async fn open_named(
    tx: &mut PgConnection,
    tenant: TenantId,
    name: &str,
    action: &str,
) -> Result<Option<Vec<u8>>, ActionError> {
    open_raw(&mut *tx, tenant, name)
        .await
        .map_err(|error| secret_error(error, action))
}

fn version_of(record: &SecretRecord) -> Result<Version, ActionError> {
    u64::try_from(record.version)
        .ok()
        .and_then(|raw| Version::new(raw).ok())
        .ok_or_else(ActionError::internal)
}

/// Create the secret, or rotate it when the tenant already has one under this name.
async fn store_named(
    tx: &mut PgConnection,
    tenant: TenantId,
    name: &str,
    value: &[u8],
    action: &str,
) -> Result<SecretRecord, ActionError> {
    if let Some(record) = named_record(&mut *tx, tenant, name, action).await? {
        return store::secret::rotate_secret_tx(
            &mut *tx,
            tenant,
            record.id,
            version_of(&record)?,
            value,
        )
        .await
        .map_err(|error| secret_error(error, action));
    }
    match store::secret::create_secret_tx(&mut *tx, tenant, name, value, "tenant").await {
        Ok(record) => Ok(record),
        // A concurrent writer won the insert between our read and this create. Rotate what is
        // now there rather than surfacing a conflict the caller did not cause.
        Err(SecretError::NameTaken(_)) => {
            let record = named_record(&mut *tx, tenant, name, action)
                .await?
                .ok_or_else(ActionError::internal)?;
            store::secret::rotate_secret_tx(
                &mut *tx,
                tenant,
                record.id,
                version_of(&record)?,
                value,
            )
            .await
            .map_err(|error| secret_error(error, action))
        }
        Err(error) => Err(secret_error(error, action)),
    }
}

/// Delete the secret by name. Returns whether a row existed; a concurrent delete is `Ok(false)`.
///
/// A version mismatch means a connect rotated the grant between our read and the delete. The
/// caller asked to disconnect, so deleting the newest grant is correct: retry once.
async fn delete_named(
    tx: &mut PgConnection,
    tenant: TenantId,
    name: &str,
    action: &str,
) -> Result<bool, ActionError> {
    for _ in 0..2 {
        let Some(record) = named_record(&mut *tx, tenant, name, action).await? else {
            return Ok(false);
        };
        match store::secret::delete_secret_tx(&mut *tx, tenant, record.id, version_of(&record)?)
            .await
        {
            Ok(()) => return Ok(true),
            Err(SecretError::NotFound) => return Ok(false),
            Err(SecretError::VersionMismatch { .. }) => continue,
            Err(error) => return Err(secret_error(error, action)),
        }
    }
    Err(ActionError::internal())
}

/// The client envelope, or `None` when the tenant has not configured a client.
async fn stored_client(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<Option<StoredClient>, ActionError> {
    let Some(raw) = open_named(&mut *tx, tenant, CLIENT_SECRET, action).await? else {
        return Ok(None);
    };
    serde_json::from_slice(&raw).map(Some).map_err(|_| {
        tracing::error!(action, "the stored YouTube client envelope is not readable");
        ActionError::internal()
    })
}

// ── actions ───────────────────────────────────────────────────────────────────────────────

/// Store the tenant's Google OAuth client. The secret is sealed and never echoed.
#[crate::action(
    name = "youtube.client_set",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_client_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClientSetIn,
) -> Result<ClientSetOut, ActionError> {
    let action = CLIENT_SET;
    let client_id = require_value("client_id", &input.client_id, CLIENT_ID_MAX)?;
    let client_secret = require_value("client_secret", &input.client_secret, CLIENT_SECRET_MAX)?;

    // A grant issued to a different client cannot be refreshed by the new one. Drop it in the same
    // transaction so `status` never claims a connection that cannot work.
    if let Some(existing) = stored_client(&mut *tx, ctx.tenant, action).await?
        && existing.client_id != client_id
    {
        delete_named(&mut *tx, ctx.tenant, REFRESH_SECRET, action).await?;
    }

    let encoded = serde_json::to_vec(&StoredClient {
        client_id: client_id.clone(),
        client_secret,
    })
    .map_err(|_| ActionError::internal())?;
    store_named(&mut *tx, ctx.tenant, CLIENT_SECRET, &encoded, action).await?;
    Ok(ClientSetOut {
        client_id,
        secret_set: true,
    })
}

/// Import an existing OAuth grant: store the client and the refresh token, after one provider
/// refresh proves the grant works.
///
/// `youtube.connect` is the consent door; this is the migration door for a grant obtained
/// elsewhere (conveyor#1802: the retired w2v platform channel). The refresh is what makes the
/// import honest — a revoked token, or one missing any declared [`SCOPES`], is refused before
/// anything is sealed.
#[crate::action(
    name = "youtube.token_import",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_token_import(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TokenImportIn,
) -> Result<TokenImportOut, ActionError> {
    token_import_with(&mut *tx, ctx, input, provider()).await
}

/// The handler body, separated from [`provider`] so the test seam is one line.
async fn token_import_with(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TokenImportIn,
    provider: &dyn YouTubeProvider,
) -> Result<TokenImportOut, ActionError> {
    let action = TOKEN_IMPORT;
    let client_id = require_value("client_id", &input.client_id, CLIENT_ID_MAX)?;
    let client_secret = require_value("client_secret", &input.client_secret, CLIENT_SECRET_MAX)?;
    let refresh_token = require_value("refresh_token", &input.refresh_token, REFRESH_TOKEN_MAX)?;

    // Prove the grant before sealing anything: a refresh that the provider refuses writes nothing.
    let tokens = provider
        .refresh(&client_id, &client_secret, &refresh_token)
        .await
        .map_err(|error| {
            let mut error = provider_error(error, action);
            error.detail =
                "the imported refresh token was refused by the provider; nothing was stored".into();
            error
        })?;

    // The grant must carry every declared scope before anything is sealed: a scope-less import
    // would only fail later at Google with a permission error.
    require_scopes(&tokens.scopes, action)?;

    // A grant issued to a different client cannot be refreshed by the new one. Drop it in the same
    // transaction so `status` never claims a connection that cannot work.
    if let Some(existing) = stored_client(&mut *tx, ctx.tenant, action).await?
        && existing.client_id != client_id
    {
        delete_named(&mut *tx, ctx.tenant, REFRESH_SECRET, action).await?;
    }

    let encoded = serde_json::to_vec(&StoredClient {
        client_id: client_id.clone(),
        client_secret,
    })
    .map_err(|_| ActionError::internal())?;
    store_named(&mut *tx, ctx.tenant, CLIENT_SECRET, &encoded, action).await?;

    // Keep the provider's granted expiry when it answers one; a refresh usually returns none, so
    // the stored token reads as ready to refresh on first use. A provider that rotated the
    // refresh token on this first refresh supplies the durable one to store.
    let expires_at = tokens.expires_at;
    let refresh_token = tokens.refresh_token.unwrap_or(refresh_token);
    let encoded = serde_json::to_vec(&StoredToken {
        refresh_token,
        expires_at,
    })
    .map_err(|_| ActionError::internal())?;
    store_named(&mut *tx, ctx.tenant, REFRESH_SECRET, &encoded, action).await?;

    Ok(TokenImportOut {
        client_id,
        secret_set: true,
        refresh_token_set: true,
    })
}

/// Read the configured client id. Never the secret.
#[crate::action(
    name = "youtube.client_get",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_client_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: EmptyIn,
) -> Result<ClientGetOut, ActionError> {
    let client = stored_client(&mut *tx, ctx.tenant, CLIENT_GET).await?;
    Ok(ClientGetOut {
        client_id: client.as_ref().map(|stored| stored.client_id.clone()),
        secret_set: client.is_some(),
    })
}

/// Build the consent URL a tenant's browser visits before `youtube.connect`.
///
/// This is the caller P3.1's "declares the required upload scope and consent URL" needs: the
/// scopes live in this crate, so no client should have to re-spell them. The client id comes from
/// the tenant's sealed client envelope; the URI is the caller's, validated exactly as `connect`
/// validates it, so the two halves of the flow cannot disagree.
#[crate::action(
    name = "youtube.consent_url",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_consent_url(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ConsentUrlIn,
) -> Result<ConsentUrlOut, ActionError> {
    let action = CONSENT_URL;
    let redirect_uri = require_redirect_uri(&input.redirect_uri)?;
    let Some(client) = stored_client(&mut *tx, ctx.tenant, action).await? else {
        return Err(invalid(
            "client_id",
            "not_configured",
            "no YouTube OAuth client is configured for this tenant; call youtube.client_set first",
        ));
    };
    Ok(ConsentUrlOut {
        url: consent_url(&client.client_id, &redirect_uri),
        scopes: SCOPES.iter().map(|scope| (*scope).to_owned()).collect(),
    })
}

/// Exchange a consent code through the provider and seal the refresh token.
#[crate::action(
    name = "youtube.connect",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_connect(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ConnectIn,
) -> Result<ConnectOut, ActionError> {
    connect_with(&mut *tx, ctx, input, provider()).await
}

/// The handler body, separated from [`provider`] so the test seam is one line.
async fn connect_with(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ConnectIn,
    provider: &dyn YouTubeProvider,
) -> Result<ConnectOut, ActionError> {
    let action = CONNECT;
    let code = require_value("code", &input.code, CODE_MAX)?;
    let redirect_uri = require_redirect_uri(&input.redirect_uri)?;

    let Some(client) = stored_client(&mut *tx, ctx.tenant, action).await? else {
        return Err(invalid(
            "client_id",
            "not_configured",
            "no YouTube OAuth client is configured for this tenant; call youtube.client_set first",
        ));
    };

    let tokens = provider
        .exchange_code(
            &client.client_id,
            &client.client_secret,
            &code,
            &redirect_uri,
        )
        .await
        .map_err(|error| provider_error(error, action))?;

    // Refuse a grant missing any declared scope before a secret exists.
    require_scopes(&tokens.scopes, action)?;

    // Without a refresh token the connection would die with the access token, and a later
    // reconnect would need another consent. Refuse instead of storing a half-connection.
    let Some(refresh_token) = tokens.refresh_token.clone() else {
        return Err(ActionError::new(
            422,
            "youtube-refresh-token-missing",
            "Google returned no refresh token; remove this app's access in the Google account and connect again",
        ));
    };

    let encoded = serde_json::to_vec(&StoredToken {
        refresh_token,
        expires_at: tokens.expires_at,
    })
    .map_err(|_| ActionError::internal())?;
    store_named(&mut *tx, ctx.tenant, REFRESH_SECRET, &encoded, action).await?;

    Ok(ConnectOut {
        connected: true,
        expires_at: tokens.expires_at,
    })
}

/// Report the connection state. Never a token.
#[crate::action(
    name = "youtube.status",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_status(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: EmptyIn,
) -> Result<StatusOut, ActionError> {
    let action = STATUS;
    let client_configured = named_record(&mut *tx, ctx.tenant, CLIENT_SECRET, action)
        .await?
        .is_some();
    let token = open_named(&mut *tx, ctx.tenant, REFRESH_SECRET, action).await?;
    let (connected, expires_at) = match token {
        Some(raw) => {
            let stored: StoredToken = serde_json::from_slice(&raw).map_err(|_| {
                tracing::error!(action, "the stored YouTube token envelope is not readable");
                ActionError::internal()
            })?;
            (true, Some(stored.expires_at))
        }
        None => (false, None),
    };
    Ok(StatusOut {
        connected,
        expires_at,
        client_configured,
    })
}

/// Delete the sealed refresh token. Disconnecting twice is a success, not a 404.
#[crate::action(
    name = "youtube.disconnect",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_disconnect(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: EmptyIn,
) -> Result<DisconnectOut, ActionError> {
    // Best effort upstream revoke: the local grant is removed regardless, and a provider that
    // cannot revoke (a stub, an outage) never prevents a disconnect.
    if let Ok(Some(credentials)) = connection(&mut *tx, ctx.tenant).await
        && let Err(error) = provider().revoke(&credentials.refresh_token).await
    {
        tracing::warn!(error = %error.safe_summary(), "youtube.disconnect: revoke failed; deleting local grant");
    }
    delete_named(&mut *tx, ctx.tenant, REFRESH_SECRET, DISCONNECT).await?;
    Ok(DisconnectOut { connected: false })
}

// ── slice B: publishing ─────────────────────────────────────────────────────────────────

/// The job payload: the upload's parameters only. The worker reads `payload.params`, and the
/// dedupe key is the SHA-256 of exactly these bytes, so two identical calls made while the first
/// job is live join that job instead of racing it.
#[allow(clippy::too_many_arguments)]
fn upload_payload(
    input: &UploadIn,
    title: &str,
    description: Option<&str>,
    privacy: &str,
    tags: Option<&[String]>,
    publish_at: Option<&str>,
    category_id: Option<&str>,
    made_for_kids: Option<bool>,
    notify_subscribers: Option<bool>,
) -> Result<(Value, String), ActionError> {
    let mut params = serde_json::Map::new();
    params.insert(
        "document_id".to_owned(),
        serde_json::json!(input.document_id),
    );
    params.insert("title".to_owned(), serde_json::json!(title));
    params.insert("privacy".to_owned(), serde_json::json!(privacy));
    if let Some(description) = description {
        params.insert("description".to_owned(), serde_json::json!(description));
    }
    if let Some(tags) = tags {
        params.insert("tags".to_owned(), serde_json::json!(tags));
    }
    if let Some(publish_at) = publish_at {
        params.insert("publish_at".to_owned(), serde_json::json!(publish_at));
    }
    if let Some(category_id) = category_id {
        params.insert("category_id".to_owned(), serde_json::json!(category_id));
    }
    if let Some(made_for_kids) = made_for_kids {
        params.insert("made_for_kids".to_owned(), serde_json::json!(made_for_kids));
    }
    if let Some(notify_subscribers) = notify_subscribers {
        params.insert(
            "notify_subscribers".to_owned(),
            serde_json::json!(notify_subscribers),
        );
    }
    let payload = serde_json::json!({ "params": params });
    let encoded = serde_json::to_vec(&payload).map_err(|error| {
        tracing::error!(%error, "youtube.upload: the job payload does not serialise");
        ActionError::internal()
    })?;
    Ok((payload, crate::spec::sha256_hex(&encoded)))
}

/// Validate one upload and enqueue the `youtube.upload` job. The upload itself is the worker's.
#[crate::action(
    name = "youtube.upload",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_upload(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: UploadIn,
) -> Result<UploadOut, ActionError> {
    let title = require_title(&input.title)?;
    let privacy = require_privacy("privacy", &input.privacy)?;
    let description = match input.description.as_deref() {
        Some(description) => Some(require_description(description)?),
        None => None,
    };
    let tags = match input.tags.clone() {
        Some(tags) => Some(require_tags(tags)?),
        None => None,
    };
    let publish_at = match input.publish_at.as_deref() {
        Some(raw) => {
            let normalized = require_publish_at(raw)?;
            if privacy != "private" {
                return Err(invalid(
                    "publish_at",
                    "privacy_must_be_private",
                    "a scheduled upload (publish_at) requires privacy \"private\"",
                ));
            }
            Some(normalized)
        }
        None => None,
    };
    let category_id = match input.category_id.as_deref() {
        Some(raw) => Some(require_category_id("category_id", raw)?),
        None => None,
    };

    // A tenant with no stored channel cannot publish. Enqueueing anyway would answer a success
    // whose only outcome is a dead job, so the action refuses by name before the job exists; the
    // worker's own permanent failure stays as the second line if the grant dies mid-flight.
    match connection(&mut *tx, ctx.tenant).await {
        Ok(Some(_)) => {}
        Ok(None) => return Err(not_connected(UPLOAD)),
        Err(error) => {
            tracing::error!(%error, "youtube.upload: the stored connection is unusable");
            return Err(ActionError::internal());
        }
    }

    // Validate the document exists/active and is a supported video type before enqueueing: a
    // job that can only fail should never be enqueued as a success.
    let record = store::document::get_document_tx(&mut *tx, ctx.tenant, input.document_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "youtube.upload: read the document");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            invalid(
                "document_id",
                "not_found",
                format!("no document {} in this tenant", input.document_id),
            )
        })?;
    if record.status != "active" {
        return Err(invalid(
            "document_id",
            "not_active",
            format!(
                "document {} has status {}; only an active document can be uploaded",
                input.document_id, record.status
            ),
        ));
    }
    if record.object_key.is_none() || record.content_hash.is_none() {
        return Err(invalid(
            "document_id",
            "no_bytes",
            format!(
                "document {} has no stored bytes to upload",
                input.document_id
            ),
        ));
    }
    let content_type = record
        .meta
        .get("content_type")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !crate::documents::is_video_content_type(content_type) {
        return Err(invalid(
            "document_id",
            "invalid_content_type",
            format!(
                "document {} is {:?}, not a supported video type ({})",
                input.document_id,
                content_type,
                crate::documents::VIDEO_CONTENT_TYPES.join(", ")
            ),
        ));
    }
    let max_video_bytes = crate::documents::MAX_VIDEO_UPLOAD_BYTES;
    if let Some(size_bytes) = record.meta.get("size_bytes").and_then(Value::as_i64)
        && size_bytes > max_video_bytes as i64
    {
        return Err(ActionError::new(
            413,
            "payload_too_large",
            format!(
                "document {} is {size_bytes} bytes; the video upload cap is {max_video_bytes}",
                input.document_id
            ),
        ));
    }

    let (payload, dedupe) = upload_payload(
        &input,
        &title,
        description.as_deref(),
        &privacy,
        tags.as_deref(),
        publish_at.as_deref(),
        category_id.as_deref(),
        input.made_for_kids,
        input.notify_subscribers,
    )?;
    let enqueued = store::jobs::enqueue_tx(
        &mut *tx,
        ctx.tenant,
        UPLOAD_KIND,
        &dedupe,
        payload,
        None,
        UPLOAD_MAX_ATTEMPTS,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "youtube.upload: enqueue");
        ActionError::internal()
    })?;
    let job_id = match enqueued {
        Some(job_id) => job_id,
        // A live job already holds this key: the newest row is the live one, and the store's
        // partial unique index is what makes this a read rather than a race.
        None => store::jobs::by_dedupe(&mut *tx, ctx.tenant, UPLOAD_KIND, &dedupe)
            .await
            .map_err(|error| {
                tracing::error!(%error, "youtube.upload: read the live job");
                ActionError::internal()
            })?
            .into_iter()
            .next()
            .map(|job| job.id)
            .ok_or_else(ActionError::internal)?,
    };
    Ok(UploadOut { job_id })
}

/// `produce.publish_youtube` — §10.4's name for the production family's publish stage (#2331),
/// over `youtube.upload`'s one upload path.
///
/// The M5T tool-estate spec (§3, owner 2026-12-07) maps the stage to `youtube.*`: the metadata
/// validation, the stored-connection gate, the job kind and the dedupe are `youtube.upload`'s;
/// this action adds §10.4's name, never a second upload path.
#[crate::action(
    name = "produce.publish_youtube",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_publish_youtube(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: UploadIn,
) -> Result<UploadOut, ActionError> {
    youtube_upload(tx, ctx, input).await
}

/// The access token both synchronous publishing actions use, or a named refusal.
async fn publishing_token(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
) -> Result<String, ActionError> {
    match access_token(&mut *tx, provider(), ctx.tenant).await {
        Ok(Some(token)) => Ok(token),
        Ok(None) => Err(not_connected(action)),
        Err(AccessTokenError::Connection(error)) => {
            tracing::error!(%error, action, "youtube: the stored connection is unusable");
            Err(ActionError::internal())
        }
        Err(AccessTokenError::Provider(error)) => Err(provider_error(error, action)),
    }
}

/// Set an uploaded video's visibility. Re-sending the same visibility is a success.
#[crate::action(
    name = "youtube.privacy",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_privacy(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PrivacyIn,
) -> Result<PrivacyOut, ActionError> {
    let action = PRIVACY;
    let video_id = require_video_id(&input.video_id)?;
    let privacy = require_privacy("privacy", &input.privacy)?;
    let token = publishing_token(&mut *tx, &ctx, action).await?;
    provider()
        .set_privacy(&token, &video_id, &privacy)
        .await
        .map_err(|error| data_error(error, action, "privacy update"))?;
    Ok(PrivacyOut { video_id, privacy })
}

/// Delete an uploaded video. A video the account no longer has is still a retraction: the caller
/// asked for it to be gone, and it is.
#[crate::action(
    name = "youtube.retract",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_retract(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RetractIn,
) -> Result<RetractOut, ActionError> {
    let action = RETRACT;
    let video_id = require_video_id(&input.video_id)?;
    let token = publishing_token(&mut *tx, &ctx, action).await?;
    provider()
        .retract(&token, &video_id)
        .await
        .map_err(|error| data_error(error, action, "retraction"))?;
    Ok(RetractOut { retracted: true })
}

/// Upload a custom thumbnail for an uploaded video (`videos.thumbnails.set` multipart).
#[crate::action(
    name = "youtube.thumbnail",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_thumbnail(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ThumbnailIn,
) -> Result<ThumbnailOut, ActionError> {
    let action = THUMBNAIL;
    let video_id = require_video_id(&input.video_id)?;
    let loaded =
        crate::documents::actions::fetch_bytes(&mut *tx, ctx.tenant, input.document_id, action)
            .await?;
    let content_type = loaded.content_type.trim().to_ascii_lowercase();
    if !THUMBNAIL_CONTENT_TYPES.contains(&content_type.as_str()) {
        return Err(invalid(
            "document_id",
            "invalid_content_type",
            format!(
                "the thumbnail must be one of {}, not {:?}",
                THUMBNAIL_CONTENT_TYPES.join(", "),
                loaded.content_type
            ),
        ));
    }
    if loaded.bytes.len() > MAX_THUMBNAIL_BYTES {
        return Err(ActionError::new(
            413,
            "payload_too_large",
            format!(
                "the thumbnail is {} bytes; the YouTube cap is {MAX_THUMBNAIL_BYTES}",
                loaded.bytes.len()
            ),
        ));
    }
    let size_bytes = loaded.bytes.len() as u64;
    let content_hash = loaded.content_hash;
    let token = publishing_token(&mut *tx, &ctx, action).await?;
    provider()
        .set_thumbnail(&token, &video_id, &content_type, loaded.bytes)
        .await
        .map_err(|error| data_error(error, action, "thumbnail upload"))?;
    Ok(ThumbnailOut {
        video_id,
        document_id: input.document_id,
        content_type,
        content_hash,
        size_bytes,
        thumbnail_set: true,
    })
}

/// Upload a caption track for an uploaded video (`captions.insert` multipart).
#[crate::action(
    name = "youtube.caption",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_caption(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CaptionIn,
) -> Result<CaptionOut, ActionError> {
    let action = CAPTION;
    let video_id = require_video_id(&input.video_id)?;
    let language = require_language(&input.language)?;
    let name = match input.name.as_deref() {
        Some(name) => Some(require_caption_name(name)?),
        None => None,
    };
    let loaded =
        crate::documents::actions::fetch_bytes(&mut *tx, ctx.tenant, input.document_id, action)
            .await?;
    let content_type = loaded.content_type.trim().to_ascii_lowercase();
    if !CAPTION_CONTENT_TYPES.contains(&content_type.as_str()) {
        return Err(invalid(
            "document_id",
            "invalid_content_type",
            format!(
                "the caption document must be one of {}, not {:?}",
                CAPTION_CONTENT_TYPES.join(", "),
                loaded.content_type
            ),
        ));
    }
    if loaded.bytes.is_empty() {
        return Err(invalid(
            "document_id",
            "empty_content",
            "the caption document is empty",
        ));
    }
    if loaded.bytes.len() > MAX_CAPTION_BYTES {
        return Err(ActionError::new(
            413,
            "payload_too_large",
            format!(
                "the caption document is {} bytes; the cap is {MAX_CAPTION_BYTES}",
                loaded.bytes.len()
            ),
        ));
    }
    let size_bytes = loaded.bytes.len() as u64;
    let content_hash = loaded.content_hash;
    let token = publishing_token(&mut *tx, &ctx, action).await?;
    let request = CaptionRequest {
        video_id: video_id.clone(),
        language: language.clone(),
        name: name.clone(),
        content_type: content_type.clone(),
        bytes: loaded.bytes,
    };
    let caption_id = provider()
        .insert_caption(&token, request)
        .await
        .map_err(|error| data_error(error, action, "caption upload"))?;
    Ok(CaptionOut {
        video_id,
        caption_id,
        language,
        name,
        document_id: input.document_id,
        content_type,
        content_hash,
        size_bytes,
    })
}

/// Add an uploaded video to a playlist (`playlistItems.insert`).
#[crate::action(
    name = "youtube.playlist_add",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_playlist_add(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PlaylistAddIn,
) -> Result<PlaylistAddOut, ActionError> {
    let action = PLAYLIST_ADD;
    let playlist_id = require_playlist_id(&input.playlist_id)?;
    let video_id = require_video_id(&input.video_id)?;
    let token = publishing_token(&mut *tx, &ctx, action).await?;
    let playlist_item_id = provider()
        .add_to_playlist(&token, &playlist_id, &video_id)
        .await
        .map_err(|error| data_error(error, action, "playlist insertion"))?;
    Ok(PlaylistAddOut {
        playlist_id,
        video_id,
        playlist_item_id,
    })
}

/// Update an uploaded video's snippet metadata (`videos.update`).
#[crate::action(
    name = "youtube.video_update",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_video_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: VideoUpdateIn,
) -> Result<VideoUpdateOut, ActionError> {
    let action = VIDEO_UPDATE;
    let video_id = require_video_id(&input.video_id)?;
    let title = match input.title.as_deref() {
        Some(title) => Some(require_title(title)?),
        None => None,
    };
    let description = match input.description.as_deref() {
        Some(description) => Some(require_description(description)?),
        None => None,
    };
    let tags = match input.tags.clone() {
        Some(tags) => Some(require_tags(tags)?),
        None => None,
    };
    let category_id = match input.category_id.as_deref() {
        Some(raw) => Some(require_category_id("category_id", raw)?),
        None => None,
    };
    if title.is_none() && description.is_none() && tags.is_none() && category_id.is_none() {
        return Err(invalid(
            "title",
            "required",
            "provide at least one of title, description, tags or category_id",
        ));
    }
    let token = publishing_token(&mut *tx, &ctx, action).await?;
    // `videos.update?part=snippet` is a whole-part write: it requires `title` and `categoryId`
    // and replaces every omitted snippet field. Read the current snippet and merge the supplied
    // fields over it so a partial update neither fails 400 nor wipes existing metadata.
    let current = provider()
        .video_snippet(&token, &video_id)
        .await
        .map_err(|error| data_error(error, action, "video metadata read"))?
        .ok_or_else(|| {
            ActionError::new(
                404,
                "youtube-video-not-found",
                "the YouTube connection does not hold the requested video",
            )
        })?;
    let title = title.unwrap_or(current.title);
    let description = description.or(current.description);
    let tags = tags.or(current.tags);
    let category_id = category_id.unwrap_or(current.category_id);
    let request = VideoUpdateRequest {
        video_id: video_id.clone(),
        title: Some(title.clone()),
        description: description.clone(),
        tags: tags.clone(),
        category_id: Some(category_id.clone()),
    };
    provider()
        .update_video(&token, request)
        .await
        .map_err(|error| data_error(error, action, "video update"))?;
    Ok(VideoUpdateOut {
        video_id,
        updated: true,
        title: Some(title),
        description,
        tags,
        category_id: Some(category_id),
    })
}

/// Read an uploaded video's provider-reported visibility (`videos.list`).
#[crate::action(
    name = "youtube.video_status",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn youtube_video_status(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: VideoStatusIn,
) -> Result<VideoStatusOut, ActionError> {
    let action = VIDEO_STATUS;
    let video_id = require_video_id(&input.video_id)?;
    let token = publishing_token(&mut *tx, &ctx, action).await?;
    let state = provider()
        .video_state(&token, &video_id)
        .await
        .map_err(|error| data_error(error, action, "video status read"))?;
    Ok(match state {
        Some(state) => VideoStatusOut {
            video_id,
            exists: true,
            privacy: Some(state.privacy),
        },
        None => VideoStatusOut {
            video_id,
            exists: false,
            privacy: None,
        },
    })
}

#[cfg(test)]
mod tests {
    //! The pure half of the module's contract. The behavioural suite — a connect through the real
    //! HTTP transport with a stub provider, tenant isolation and every response body grepped for
    //! the sealed values — is `crates/actions/tests/youtube.rs`, where the shared Postgres
    //! harness lives.

    use super::*;

    #[test]
    fn a_token_set_never_prints_its_tokens() {
        let tokens = TokenSet {
            access_token: "access-value-must-not-print".into(),
            refresh_token: Some("refresh-value-must-not-print".into()),
            expires_at: DateTime::parse_from_rfc3339("2027-01-01T00:00:00Z")
                .expect("a fixed timestamp")
                .with_timezone(&Utc),
            scopes: SCOPES.iter().map(|scope| (*scope).to_owned()).collect(),
        };
        let text = format!("{tokens:?}");
        assert!(!text.contains("access-value-must-not-print"), "{text}");
        assert!(!text.contains("refresh-value-must-not-print"), "{text}");
        assert!(text.contains("<redacted>"), "{text}");
    }

    #[test]
    fn a_grant_must_carry_every_declared_scope() {
        let full: Vec<String> = SCOPES.iter().map(|scope| (*scope).to_owned()).collect();
        assert!(missing_scopes(&full).is_empty());
        let without_upload: Vec<String> = full
            .iter()
            .filter(|scope| scope.as_str() != SCOPES[0])
            .cloned()
            .collect();
        assert_eq!(missing_scopes(&without_upload), vec![SCOPES[0]]);
        assert_eq!(missing_scopes(&[]), SCOPES.to_vec());
        assert!(require_scopes(&without_upload, "test").is_err());
    }

    #[test]
    fn a_client_id_and_secret_are_bounded_and_whitespace_free() {
        assert_eq!(
            require_value(
                "client_id",
                " 123-abc.apps.googleusercontent.com\n",
                CLIENT_ID_MAX
            )
            .expect("trimmed"),
            "123-abc.apps.googleusercontent.com"
        );
        assert!(require_value("client_id", "   ", CLIENT_ID_MAX).is_err());
        assert!(require_value("client_secret", "a b", CLIENT_SECRET_MAX).is_err());
        assert!(require_value("client_id", &"x".repeat(CLIENT_ID_MAX + 1), CLIENT_ID_MAX).is_err());
    }

    #[test]
    fn a_redirect_uri_must_be_absolute_http() {
        assert!(require_redirect_uri("https://conveyor.example/oauth/youtube").is_ok());
        assert!(require_redirect_uri("http://localhost:3000/callback").is_ok());
        assert!(require_redirect_uri("/relative/callback").is_err());
        assert!(require_redirect_uri("conveyor.example/callback").is_err());
    }

    #[test]
    fn a_privacy_is_one_of_three_values() {
        for allowed in PRIVACIES {
            assert_eq!(
                require_privacy("privacy", allowed).expect("an allowed value"),
                allowed
            );
        }
        assert_eq!(
            require_privacy("privacy", " public ").expect("trimmed"),
            "public"
        );
        assert!(require_privacy("privacy", "world").is_err());
        assert!(require_privacy("privacy", "").is_err());
    }

    #[test]
    fn a_video_id_is_base64url_and_bounded() {
        assert_eq!(
            require_video_id(" dQw4w9WgXcQ ").expect("trimmed"),
            "dQw4w9WgXcQ"
        );
        assert!(require_video_id("").is_err());
        assert!(require_video_id("has space").is_err());
        assert!(require_video_id(&"x".repeat(VIDEO_ID_MAX + 1)).is_err());
    }

    #[test]
    fn a_publish_at_category_language_and_playlist_id_are_bounded() {
        assert_eq!(
            require_publish_at("2027-01-01T12:00:00+02:00").expect("normalized"),
            "2027-01-01T10:00:00Z"
        );
        assert!(require_publish_at("tomorrow").is_err());
        assert!(require_publish_at("").is_err());

        assert_eq!(
            require_category_id("category_id", " 22 ").expect("trimmed"),
            "22"
        );
        assert!(require_category_id("category_id", "abc").is_err());
        assert!(require_category_id("category_id", "").is_err());

        assert_eq!(require_language(" en-US ").expect("trimmed"), "en-US");
        assert!(require_language("en US").is_err());
        assert!(require_language("").is_err());

        assert_eq!(
            require_playlist_id(" PL123_ab-c ").expect("trimmed"),
            "PL123_ab-c"
        );
        assert!(require_playlist_id("bad playlist").is_err());
        assert!(require_caption_name(" English ").expect("trimmed") == "English");
        assert!(require_caption_name("  ").is_err());
    }

    #[test]
    fn google_errors_classify_quota_rate_auth_and_permission() {
        let quota = YouTubeError::Google {
            status: 403,
            reason: Some("quotaExceeded".into()),
            message: Some("quota exhausted".into()),
        };
        assert!(quota.is_retryable());
        assert!(!quota.requires_reconnect());
        assert_eq!(quota.google_reason(), Some("quotaExceeded"));
        assert_eq!(quota.code(), "youtube-quota-exceeded");
        assert!(quota.safe_summary().contains("quotaExceeded"));
        assert!(quota.safe_summary().contains("quota exhausted"));

        let rate = YouTubeError::Google {
            status: 403,
            reason: Some("rateLimitExceeded".into()),
            message: None,
        };
        assert!(rate.is_retryable());
        assert_eq!(rate.code(), "youtube-rate-limited");

        let auth = YouTubeError::Google {
            status: 401,
            reason: Some("authError".into()),
            message: Some("Invalid Credentials".into()),
        };
        assert!(!auth.is_retryable());
        assert!(auth.requires_reconnect());
        assert_eq!(auth.code(), "youtube-reconnect-required");

        let permission = YouTubeError::Google {
            status: 403,
            reason: Some("insufficientPermissions".into()),
            message: Some("Insufficient Permission".into()),
        };
        assert!(!permission.is_retryable());
        assert!(permission.is_permission_denied());
        assert_eq!(permission.code(), "youtube-permission-denied");
    }

    #[test]
    fn an_upload_title_description_and_tags_are_bounded() {
        assert_eq!(require_title("  A video  ").expect("trimmed"), "A video");
        assert!(require_title("   ").is_err());
        assert!(require_title(&"x".repeat(TITLE_MAX)).is_ok());
        assert!(require_title(&"x".repeat(TITLE_MAX + 1)).is_err());

        assert!(require_description(&"x".repeat(DESCRIPTION_MAX)).is_ok());
        assert!(require_description(&"x".repeat(DESCRIPTION_MAX + 1)).is_err());

        assert_eq!(
            require_tags(vec![" a ".into(), "b".into()]).expect("trimmed"),
            vec!["a".to_owned(), "b".to_owned()]
        );
        assert!(require_tags(vec!["".into()]).is_err());
        assert!(require_tags(vec!["x".repeat(TAG_MAX + 1)]).is_err());
        assert!(require_tags(vec!["x".to_owned(); TAGS_MAX + 1]).is_err());
    }

    #[test]
    fn every_input_schema_is_closed() {
        for name in [
            CLIENT_SET,
            CONNECT,
            UPLOAD,
            PRIVACY,
            RETRACT,
            THUMBNAIL,
            CAPTION,
            PLAYLIST_ADD,
            VIDEO_UPDATE,
            VIDEO_STATUS,
        ] {
            let spec = crate::registry::registry()
                .get(name)
                .unwrap_or_else(|| panic!("{name} is not registered"));
            let schema = spec.input_schema();
            assert_eq!(
                schema["additionalProperties"],
                serde_json::json!(false),
                "{name}: the input schema must refuse unknown fields"
            );
        }
    }

    #[test]
    fn the_write_actions_require_capabilities_write() {
        for name in [
            CLIENT_SET,
            CONNECT,
            DISCONNECT,
            UPLOAD,
            PRIVACY,
            RETRACT,
            THUMBNAIL,
            CAPTION,
            PLAYLIST_ADD,
            VIDEO_UPDATE,
        ] {
            let spec = crate::registry::registry()
                .get(name)
                .unwrap_or_else(|| panic!("{name} is not registered"));
            assert_eq!(spec.scope_names(), vec!["capabilities:write"], "{name}");
            assert!(!spec.permits(conveyor_auth::Role::Viewer), "{name}");
        }
        for name in [CLIENT_GET, STATUS, VIDEO_STATUS] {
            let spec = crate::registry::registry()
                .get(name)
                .unwrap_or_else(|| panic!("{name} is not registered"));
            assert_eq!(spec.scope_names(), vec!["capabilities:read"], "{name}");
            assert!(spec.permits(conveyor_auth::Role::Viewer), "{name}");
        }
    }
}
