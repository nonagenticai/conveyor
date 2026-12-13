//! Openverse image search — the credential-free image adapter.
//!
//! Openverse (`https://api.openverse.org`) indexes openly licensed images across Wikimedia,
//! Flickr, museums and similar sources and needs no API key, so this adapter is not
//! credential-gated the way YouTube is. Its "credential" is simply a configured base URL:
//! `Config::from_env` always sets one (default `https://api.openverse.org`), so a real boot
//! registers the adapter; a hand-built test config may leave it unset to reproduce the reference's
//! zero-adapter baseline.
//!
//! The search maps to `GET /v1/images/?q=…&page_size=…`. Each hit is normalised to the captured
//! item shape with the fields an authoring agent needs to download and attribute the image: the
//! full image `url`, a `thumbnail`, the creator (with their profile URL) and the licence (id,
//! version and URL). The licence fields travel in `tags`, never the whole upstream object, so the
//! JSONB column stays a small, stable set of attribution keys.

use serde::Deserialize;
use serde_json::{Map, Value};

use super::{Adapter, AdapterError, BoxFuture, SearchItem};
use crate::media::Config;
use crate::media::license;

/// The stable wire name. `scoring.rs` carries the same key in its source baseline.
pub const NAME: &str = "openverse";
/// The media type an Openverse hit carries, and the filter value the adapter answers.
pub const MEDIA_TYPE: &str = "image";
/// The page-size ceiling the upstream accepts for one image search.
const PAGE_SIZE_CAP: i32 = 20;
/// The Openverse `license` filter value: the commercial allowlist (NC excluded).
const COMMERCIAL_LICENSES: &str = "cc0,pdm,by,by-sa,by-nd";

/// The adapter. One instance per process; it holds no credential.
pub struct Openverse {
    client: reqwest::Client,
    api_base: String,
}

impl Openverse {
    /// `None` when no base is configured: the adapter is then not registered for this process.
    pub fn from_config(config: &Config, client: reqwest::Client) -> Option<Self> {
        let api_base = config
            .openverse_api_base
            .as_deref()
            .map(str::trim)
            .filter(|base| !base.is_empty())?
            .trim_end_matches('/')
            .to_string();
        Some(Self { client, api_base })
    }

    /// `{base}/v1/images/?q=…&page_size=…`, with the query form-encoded so a query carrying spaces,
    /// `&` or other reserved characters cannot change the request's parameter set.
    fn images_url(&self, query: &str, page_size: i32) -> String {
        let page_size = page_size.to_string();
        let encoded = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("q", query)
            .append_pair("page_size", &page_size)
            // Commercial-safe licences only. NC is never usable on a page that sells;
            // ND is allowed here (the bridge still refuses to trace it). The bridge
            // classifies every hit regardless, because a provider can answer anything.
            .append_pair("license", COMMERCIAL_LICENSES)
            .finish();
        format!("{}/v1/images/?{encoded}", self.api_base)
    }
}

impl Adapter for Openverse {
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
            if !wants_image(media_types) {
                return Ok(Vec::new());
            }
            let url = self.images_url(query, limit.clamp(1, PAGE_SIZE_CAP));
            let response = self
                .client
                .get(url)
                .send()
                .await
                .map_err(|_| AdapterError::new("openverse: the upstream request failed"))?;
            if !response.status().is_success() {
                return Err(AdapterError::new(format!(
                    "openverse: search upstream answered {}",
                    response.status()
                )));
            }
            let body: Value = response
                .json()
                .await
                .map_err(|_| AdapterError::new("openverse: the search answer was not JSON"))?;
            // A malformed `200` propagates as an `AdapterError` so `Registry::search` records the
            // source in `sources_failed`; it is never a quiet empty success.
            parse_search(&body)
        })
    }

    fn health(&self) -> BoxFuture<'_, bool> {
        Box::pin(async move {
            let url = self.images_url("test", 1);
            match self.client.get(url).send().await {
                Ok(response) => response.status().is_success(),
                Err(_) => false,
            }
        })
    }
}

/// An empty filter accepts every kind; a named filter must include `image`.
fn wants_image(media_types: &[String]) -> bool {
    media_types.is_empty()
        || media_types
            .iter()
            .any(|kind| kind.eq_ignore_ascii_case(MEDIA_TYPE))
}

#[derive(Deserialize)]
struct ImageSearch {
    // Required, with no `#[serde(default)]`: a `200` whose body lacks a `results` array (a
    // top-level error object, or any other non-image-search answer) must fail to deserialize, not
    // read as an empty success.
    results: Vec<ImageResult>,
}

/// One `results[]` entry. Every field is optional on the wire; a hit without an id or a full image
/// url is skipped rather than emitted half-empty.
#[derive(Default, Deserialize)]
struct ImageResult {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    url: String,
    #[serde(default)]
    thumbnail: Option<String>,
    #[serde(default)]
    creator: Option<String>,
    #[serde(default)]
    creator_url: Option<String>,
    #[serde(default)]
    foreign_landing_url: Option<String>,
    #[serde(default)]
    license: Option<String>,
    #[serde(default)]
    license_version: Option<String>,
    #[serde(default)]
    license_url: Option<String>,
    #[serde(default)]
    width: Option<i64>,
    #[serde(default)]
    height: Option<i64>,
}

/// Map an image-search answer to the captured item shape.
///
/// A body that is not an image-search answer — `results` absent or not an array, or a top-level
/// error object — is a real adapter error, never an empty success, so the caller records it in
/// `sources_failed`.
fn parse_search(body: &Value) -> Result<Vec<SearchItem>, AdapterError> {
    let list: ImageSearch = serde_json::from_value(body.clone()).map_err(|_| {
        AdapterError::new("openverse: the search answer was not an image result list")
    })?;
    Ok(list.results.into_iter().filter_map(search_item).collect())
}

fn search_item(result: ImageResult) -> Option<SearchItem> {
    let id = result.id.trim().to_string();
    if id.is_empty() || result.url.trim().is_empty() {
        return None;
    }

    // The title falls back to the provider id, so an image with no title still cites something.
    let title = result
        .title
        .map(|title| title.trim().to_string())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| id.clone());

    let mut external_ids = Map::new();
    external_ids.insert("openverse".to_string(), Value::String(id.clone()));

    // The attribution keys an authoring agent needs, and nothing else: never the whole response
    // object. Null fields are omitted so the JSONB column stays compact.
    let mut tags = Map::new();
    tags.insert("openverse_id".to_string(), Value::String(id));
    insert_str(&mut tags, "license", result.license.as_deref());
    insert_str(
        &mut tags,
        "license_version",
        result.license_version.as_deref(),
    );
    insert_str(&mut tags, "license_url", result.license_url.as_deref());
    insert_str(&mut tags, "creator", result.creator.as_deref());
    insert_str(&mut tags, "creator_url", result.creator_url.as_deref());
    insert_str(
        &mut tags,
        "foreign_landing_url",
        result.foreign_landing_url.as_deref(),
    );
    if let Some(width) = result.width {
        tags.insert("width".to_string(), Value::from(width));
    }
    if let Some(height) = result.height {
        tags.insert("height".to_string(), Value::from(height));
    }
    // Commercial/derivative permission, classified once here for every caller.
    license::insert_tags(&mut tags, result.license.as_deref());

    Some(SearchItem {
        title,
        description: result
            .description
            .filter(|description| !description.trim().is_empty()),
        url: result.url,
        media_type: MEDIA_TYPE.to_string(),
        source: NAME.to_string(),
        external_ids: Value::Object(external_ids),
        duration_seconds: None,
        thumbnail_url: result.thumbnail,
        author_name: result.creator,
        author_channel_url: result.creator_url,
        published_at: None,
        language: None,
        tags: Value::Object(tags),
        view_count: None,
        like_count: None,
    })
}

/// Insert a trimmed, non-empty string tag; a null or blank value is omitted.
fn insert_str(tags: &mut Map<String, Value>, key: &str, value: Option<&str>) {
    if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
        tags.insert(key.to_string(), Value::String(value.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_hit_normalises_to_the_attribution_shape() {
        let body = json!({
            "result_count": 1,
            "results": [{
                "id": "abc-123",
                "title": "Rust logo",
                "description": "The Rust logo",
                "url": "https://upload.wikimedia.org/rust.png",
                "thumbnail": "https://api.openverse.org/thumb/",
                "creator": "Mozilla",
                "creator_url": "https://mozilla.org",
                "foreign_landing_url": "https://commons.wikimedia.org/x",
                "license": "by",
                "license_version": "4.0",
                "license_url": "https://creativecommons.org/licenses/by/4.0/",
                "width": 2000,
                "height": 1500
            }]
        });
        let items = parse_search(&body).expect("an image result list");
        assert_eq!(items.len(), 1);
        let item = &items[0];
        assert_eq!(item.title, "Rust logo");
        assert_eq!(item.url, "https://upload.wikimedia.org/rust.png");
        assert_eq!(item.media_type, "image");
        assert_eq!(item.source, "openverse");
        assert_eq!(item.external_ids["openverse"], json!("abc-123"));
        assert_eq!(item.author_name.as_deref(), Some("Mozilla"));
        assert_eq!(
            item.author_channel_url.as_deref(),
            Some("https://mozilla.org")
        );
        assert_eq!(item.tags["license"], json!("by"));
        assert_eq!(item.tags["creator"], json!("Mozilla"));
        assert_eq!(item.tags["width"], json!(2000));
        assert!(item.tags.get("results").is_none());
    }

    #[test]
    fn a_titleless_hit_falls_back_to_its_id_and_omits_null_tags() {
        let body = json!({
            "results": [{
                "id": "def-456",
                "title": null,
                "url": "https://example.org/crab.jpg",
                "license": "cc0",
                "license_version": "1.0",
                "creator_url": null,
                "foreign_landing_url": null
            }]
        });
        let items = parse_search(&body).expect("an image result list");
        assert_eq!(items.len(), 1);
        let item = &items[0];
        assert_eq!(item.title, "def-456");
        assert!(item.tags.get("creator_url").is_none());
        assert!(item.tags.get("foreign_landing_url").is_none());
        assert!(item.tags.get("license_url").is_none());
        assert!(item.tags.get("width").is_none());
    }

    #[test]
    fn a_hit_without_an_id_or_url_is_skipped() {
        let body = json!({
            "results": [
                {"id": "", "url": "https://example.org/a.png"},
                {"id": "no-url"}
            ]
        });
        assert!(
            parse_search(&body)
                .expect("an image result list")
                .is_empty()
        );
    }

    #[test]
    fn a_malformed_body_is_an_error_not_an_empty_success() {
        assert!(parse_search(&json!("not an object")).is_err());
        assert!(parse_search(&json!({"results": "not an array"})).is_err());
        assert!(parse_search(&json!({"error": {"message": "boom"}})).is_err());
        // A real answer with an empty `results` array is a legitimate empty success.
        assert!(
            parse_search(&json!({"results": []}))
                .expect("an empty results array is a valid image search")
                .is_empty()
        );
    }

    #[test]
    fn the_media_type_filter_accepts_image_and_empty_only() {
        assert!(wants_image(&[]));
        assert!(wants_image(&["image".to_string()]));
        assert!(wants_image(&["IMAGE".to_string()]));
        assert!(!wants_image(&["video".to_string()]));
    }
}
