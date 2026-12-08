//! YouTube Data API v3 — the one registered adapter.
//!
//! Two credential shapes are accepted, because the estate's stored `…_YOUTUBE_API_KEY` is a
//! service-account refresh credential rather than a Google API key:
//!
//! * the OAuth trio (`MEDIA_DISCOVERY_YOUTUBE_OAUTH_CLIENT_ID` / `_SECRET` / `_REFRESH_TOKEN`) is
//!   preferred when all three are set — the refresh token is exchanged for a one-hour access
//!   token, cached in process and refreshed before it expires;
//! * a bare `MEDIA_DISCOVERY_YOUTUBE_API_KEY` is used as the documented `key` parameter when the
//!   OAuth trio is absent. A 32-character service credential is not a Google API key and the Data
//!   API refuses it; that is a real upstream error and it surfaces in `sources_failed`, never as
//!   an empty success.
//!
//! The search maps to `search.list` (`part=snippet`, `type=video`). The captured `MediaItemResponse`
//! fields that `search.list` does not carry — duration, views, likes, tags — stay null; the kind
//! the blog needs (`found`) is a citation card over id, title, url, source, author and thumbnail.

use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use tokio::sync::Mutex;

use super::{Adapter, AdapterError, BoxFuture, SearchItem};
use crate::media::Config;

/// The stable wire name. `scoring.rs` carries the same key in its source baseline.
pub const NAME: &str = "youtube";
/// The media type a YouTube hit carries, and the filter value the adapter answers.
pub const MEDIA_TYPE: &str = "video";
/// `videos.list` with one known id costs one quota unit. A 200 means the credential is valid
/// even if that video has since been removed, which is exactly what a health probe should say.
const HEALTH_PROBE_VIDEO_ID: &str = "dQw4w9WgXcQ";

/// The adapter. One instance per process; the token cache is shared by search and health.
pub struct YouTube {
    client: reqwest::Client,
    api_base: String,
    api_key: Option<String>,
    oauth: Option<OAuth>,
    token: Mutex<Option<CachedToken>>,
}

struct OAuth {
    client_id: String,
    client_secret: String,
    refresh_token: String,
    token_url: String,
}

struct CachedToken {
    value: String,
    expires_at: Instant,
}

impl YouTube {
    /// `None` when no credential is configured: the adapter is then not registered at all.
    pub fn from_config(config: &Config, client: reqwest::Client) -> Option<Self> {
        let api_key = config
            .youtube_api_key
            .clone()
            .filter(|key| !key.trim().is_empty());
        let oauth = match (
            non_empty(config.youtube_oauth_client_id.as_deref()),
            non_empty(config.youtube_oauth_client_secret.as_deref()),
            non_empty(config.youtube_oauth_refresh_token.as_deref()),
        ) {
            (Some(client_id), Some(client_secret), Some(refresh_token)) => Some(OAuth {
                client_id: client_id.to_string(),
                client_secret: client_secret.to_string(),
                refresh_token: refresh_token.to_string(),
                token_url: config.youtube_oauth_token_url.clone(),
            }),
            _ => None,
        };
        if api_key.is_none() && oauth.is_none() {
            return None;
        }
        Some(Self {
            client,
            api_base: config.youtube_api_base.trim_end_matches('/').to_string(),
            api_key,
            oauth,
            token: Mutex::new(None),
        })
    }

    /// A GET with the configured credential applied. The key goes in the query string only in
    /// API-key mode, and no log line ever prints a URL, so a failure cannot leak it.
    async fn get(
        &self,
        path: &str,
        params: &[(&str, String)],
    ) -> Result<reqwest::Response, AdapterError> {
        let url = format!("{}/{}", self.api_base, path.trim_start_matches('/'));
        let mut request = self.client.get(url).query(params);
        if self.oauth.is_some() {
            let token = self.access_token().await?;
            request = request.bearer_auth(token);
        } else if let Some(key) = &self.api_key {
            request = request.query(&[("key", key.as_str())]);
        }
        request
            .send()
            .await
            .map_err(|_| AdapterError::new("youtube: the upstream request failed"))
    }

    /// The cached access token, refreshed through the OAuth refresh token when it is near expiry.
    /// The lock is held across the exchange on purpose: concurrent searches share one refresh.
    async fn access_token(&self) -> Result<String, AdapterError> {
        let Some(oauth) = &self.oauth else {
            return Err(AdapterError::new(
                "youtube: no OAuth credential is configured",
            ));
        };
        let mut cached = self.token.lock().await;
        if let Some(token) = cached.as_ref()
            && token.expires_at > Instant::now() + Duration::from_secs(30)
        {
            return Ok(token.value.clone());
        }

        let response = self
            .client
            .post(&oauth.token_url)
            .form(&[
                ("client_id", oauth.client_id.as_str()),
                ("client_secret", oauth.client_secret.as_str()),
                ("refresh_token", oauth.refresh_token.as_str()),
                ("grant_type", "refresh_token"),
            ])
            .send()
            .await
            .map_err(|_| AdapterError::new("youtube: the OAuth token request failed"))?;
        if !response.status().is_success() {
            return Err(AdapterError::new(format!(
                "youtube: the OAuth token endpoint answered {}",
                response.status()
            )));
        }
        let token: TokenResponse = response
            .json()
            .await
            .map_err(|_| AdapterError::new("youtube: the OAuth token answer was not JSON"))?;
        let ttl = token.expires_in.unwrap_or(3600).max(120);
        *cached = Some(CachedToken {
            value: token.access_token.clone(),
            // Refresh 30 s early; the floor keeps a small `expires_in` from making every call
            // refresh.
            expires_at: Instant::now() + Duration::from_secs(ttl.saturating_sub(30)),
        });
        Ok(token.access_token)
    }
}

impl Adapter for YouTube {
    fn name(&self) -> &'static str {
        NAME
    }

    fn search<'a>(
        &'a self,
        query: &'a str,
        media_types: &'a [String],
        limit: i32,
    ) -> BoxFuture<'a, Result<Vec<SearchItem>, AdapterError>> {
        Box::pin(async move {
            if !wants_video(media_types) {
                return Ok(Vec::new());
            }
            let params = [
                ("part", "snippet".to_string()),
                ("type", "video".to_string()),
                ("maxResults", limit.clamp(1, 50).to_string()),
                ("q", query.to_string()),
            ];
            let response = self.get("youtube/v3/search", &params).await?;
            if !response.status().is_success() {
                return Err(AdapterError::new(format!(
                    "youtube: search upstream answered {}",
                    response.status()
                )));
            }
            let body: Value = response
                .json()
                .await
                .map_err(|_| AdapterError::new("youtube: the search answer was not JSON"))?;
            // A malformed `200` propagates as an `AdapterError` so `Registry::search` records the
            // source in `sources_failed`; it is never a quiet empty success.
            parse_search(&body)
        })
    }

    fn health(&self) -> BoxFuture<'_, bool> {
        Box::pin(async move {
            let params = [
                ("part", "id".to_string()),
                ("id", HEALTH_PROBE_VIDEO_ID.to_string()),
                ("maxResults", "1".to_string()),
            ];
            match self.get("youtube/v3/videos", &params).await {
                Ok(response) => response.status().is_success(),
                Err(_) => false,
            }
        })
    }
}

/// An empty filter accepts every kind; a named filter must include `video`.
fn wants_video(media_types: &[String]) -> bool {
    media_types.is_empty()
        || media_types
            .iter()
            .any(|kind| kind.eq_ignore_ascii_case(MEDIA_TYPE))
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    expires_in: Option<u64>,
}

#[derive(Deserialize)]
struct SearchList {
    // Required, with no `#[serde(default)]`: a `200` whose body lacks an `items` array (a
    // top-level error object, or any other non-`searchListResponse`) must fail to deserialize,
    // not read as an empty success.
    items: Vec<SearchResult>,
}

#[derive(Default, Deserialize)]
struct SearchResult {
    #[serde(default)]
    id: ResultId,
    #[serde(default)]
    snippet: Snippet,
}

#[derive(Default, Deserialize)]
struct ResultId {
    #[serde(default, rename = "videoId")]
    video_id: Option<String>,
}

#[derive(Default, Deserialize)]
struct Snippet {
    #[serde(default, rename = "publishedAt")]
    published_at: Option<String>,
    #[serde(default, rename = "channelId")]
    channel_id: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    thumbnails: Option<Thumbnails>,
    #[serde(default, rename = "channelTitle")]
    channel_title: Option<String>,
}

#[derive(Default, Deserialize)]
struct Thumbnails {
    #[serde(default)]
    high: Option<Thumb>,
    #[serde(default)]
    medium: Option<Thumb>,
    #[serde(default)]
    standard: Option<Thumb>,
    #[serde(default)]
    maxres: Option<Thumb>,
    #[serde(default, rename = "default")]
    default_thumb: Option<Thumb>,
}

#[derive(Deserialize)]
struct Thumb {
    url: String,
}

/// Map a `search.list` answer to the captured item shape.
///
/// A body that is not a `searchListResponse` — `items` absent or not an array, or a top-level
/// error object — is a real adapter error, never an empty success: the caller records it in
/// `sources_failed` instead of reading it as "the search found nothing". A hit without a video id
/// or a title is not an item and is still skipped rather than emitted half-empty.
fn parse_search(body: &Value) -> Result<Vec<SearchItem>, AdapterError> {
    let list: SearchList = serde_json::from_value(body.clone()).map_err(|_| {
        AdapterError::new("youtube: the search answer was not a searchListResponse")
    })?;
    Ok(list.items.into_iter().filter_map(search_item).collect())
}

fn search_item(result: SearchResult) -> Option<SearchItem> {
    let video_id = result.id.video_id?;
    let snippet = result.snippet;
    let title = snippet.title.unwrap_or_default();
    if title.is_empty() {
        return None;
    }

    let channel_id = snippet.channel_id;
    let author_channel_url = channel_id
        .as_deref()
        .map(|id| format!("https://www.youtube.com/channel/{id}"));
    let thumbnail_url = snippet
        .thumbnails
        .and_then(|thumbs| {
            thumbs
                .high
                .or(thumbs.medium)
                .or(thumbs.standard)
                .or(thumbs.maxres)
                .or(thumbs.default_thumb)
        })
        .map(|thumb| thumb.url);
    let published_at = snippet
        .published_at
        .as_deref()
        .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
        .map(|value| value.with_timezone(&Utc));

    let url = format!("https://www.youtube.com/watch?v={video_id}");
    let mut external_ids = Map::new();
    external_ids.insert("youtube".to_string(), Value::String(video_id));
    if let Some(channel_id) = channel_id {
        external_ids.insert("youtube_channel_id".to_string(), Value::String(channel_id));
    }

    Some(SearchItem {
        title,
        description: snippet.description,
        url,
        media_type: MEDIA_TYPE.to_string(),
        source: NAME.to_string(),
        external_ids: Value::Object(external_ids),
        duration_seconds: None,
        thumbnail_url,
        author_name: snippet.channel_title,
        author_channel_url,
        published_at,
        language: None,
        tags: json!([]),
        view_count: None,
        like_count: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../../tests/fixtures/youtube/search.json");

    #[test]
    fn the_recorded_fixture_normalises_to_youtube_items() {
        let body: Value = serde_json::from_str(FIXTURE).expect("the recorded fixture is JSON");
        let items = parse_search(&body).expect("the recorded fixture is a searchListResponse");

        assert_eq!(items.len(), 5);
        assert_eq!(
            items[0].title,
            "Stanford Seminar - The Rust Programming Language"
        );
        assert_eq!(items[0].url, "https://www.youtube.com/watch?v=O5vzLKg7y-k");
        assert_eq!(items[0].source, "youtube");
        assert_eq!(items[0].media_type, "video");
        assert_eq!(items[0].author_name.as_deref(), Some("Stanford Online"));
        assert_eq!(items[0].external_ids["youtube"], json!("O5vzLKg7y-k"));
        assert_eq!(
            items[0].external_ids["youtube_channel_id"],
            json!("UCBa5G_ESCn8Yd4vw5U-gIcg")
        );
        assert!(
            items[0]
                .thumbnail_url
                .as_deref()
                .is_some_and(|url| url.starts_with("https://i.ytimg.com/vi/O5vzLKg7y-k/"))
        );
        assert_eq!(
            items[0]
                .published_at
                .as_ref()
                .map(|value| value.to_rfc3339()),
            Some("2015-03-12T19:40:55+00:00".to_string())
        );
    }

    #[test]
    fn the_media_type_filter_accepts_video_and_empty_only() {
        assert!(wants_video(&[]));
        assert!(wants_video(&["video".to_string()]));
        assert!(wants_video(&["VIDEO".to_string()]));
        assert!(!wants_video(&["podcast".to_string()]));
    }

    #[test]
    fn a_hit_without_a_video_id_is_skipped() {
        let body = json!({
            "items": [
                {"id": {"kind": "youtube#video"}, "snippet": {"title": "no id"}},
                {"id": {"videoId": "abc"}, "snippet": {"title": ""}}
            ]
        });
        assert!(
            parse_search(&body)
                .expect("the body is a searchListResponse")
                .is_empty()
        );
    }

    #[test]
    fn a_malformed_body_is_an_error_not_an_empty_success() {
        // A `200` whose body is not a `searchListResponse` must be an error, never `results: []`.
        assert!(parse_search(&json!("not an object")).is_err());
        assert!(parse_search(&json!({"items": "not an array"})).is_err());
        assert!(parse_search(&json!({"error": {"code": 403, "message": "quota"}})).is_err());
        // A real answer with an empty `items` array is still a legitimate empty success.
        assert!(
            parse_search(&json!({"items": []}))
                .expect("an empty items array is a valid searchListResponse")
                .is_empty()
        );
    }
}
