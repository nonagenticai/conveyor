//! Wikimedia Commons image search — the second credential-free image adapter.
//!
//! Commons (`https://commons.wikimedia.org`) is a licensed image index independent of
//! Openverse, so an image intent is no longer limited to what one provider holds. The
//! adapter asks the MediaWiki API for `generator=search` in namespace 6 (File) with
//! `imageinfo`: the original URL, a 1200 px thumbnail and the licence/artist metadata
//! Commons carries.
//!
//! Only photographic formats at a usable size are accepted (no SVG/GIF icons), because an
//! image the studio stores must be a photograph the page can crop and a "vector" intent must
//! not pick a raster logo out of a search. Every hit carries the licence classification in
//! `tags` (see `media::license`), never a new response field.

use serde::Deserialize;
use serde_json::{Map, Value};

use super::{Adapter, AdapterError, BoxFuture, SearchItem};
use crate::media::Config;
use crate::media::license;

/// The stable wire name. `scoring.rs` carries the same key in its source baseline.
pub const NAME: &str = "commons";
/// The media type a Commons hit carries, and the filter value the adapter answers.
pub const MEDIA_TYPE: &str = "image";
/// The page-size ceiling one Commons search may ask for.
const PAGE_SIZE_CAP: i32 = 20;
/// Smallest usable width: a narrower hit cannot fill a card or a hero at any crop.
const MIN_WIDTH: i64 = 640;
/// A descriptive User-Agent is Wikimedia's API policy, not a nicety.
const USER_AGENT: &str =
    "Mozilla/5.0 (compatible; nonagentic.ai/1.0; +https://nonagentic.ai/agents.md)";

pub struct Commons {
    client: reqwest::Client,
    api_base: String,
}

impl Commons {
    /// `None` when no base is configured: the adapter is then not registered.
    pub fn from_config(config: &Config, client: reqwest::Client) -> Option<Self> {
        let api_base = config
            .commons_api_base
            .as_deref()
            .map(str::trim)
            .filter(|base| !base.is_empty())?
            .trim_end_matches('/')
            .to_string();
        Some(Self { client, api_base })
    }

    /// The MediaWiki image-search URL, with every value form-encoded.
    fn search_url(&self, query: &str, limit: i32) -> String {
        let limit = limit.clamp(1, PAGE_SIZE_CAP).to_string();
        let encoded = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("action", "query")
            .append_pair("generator", "search")
            .append_pair("gsrsearch", query)
            .append_pair("gsrnamespace", "6")
            .append_pair("gsrlimit", &limit)
            .append_pair("prop", "imageinfo")
            .append_pair("iiprop", "url|size|mime|extmetadata")
            .append_pair("iiurlwidth", "1200")
            .append_pair("format", "json")
            .append_pair("formatversion", "2")
            .finish();
        format!("{}?{encoded}", self.api_base)
    }
}

impl Adapter for Commons {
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
            let url = self.search_url(query, limit);
            let response = self
                .client
                .get(url)
                .header(reqwest::header::USER_AGENT, USER_AGENT)
                .send()
                .await
                .map_err(|_| AdapterError::new("commons: the upstream request failed"))?;
            if !response.status().is_success() {
                return Err(AdapterError::new(format!(
                    "commons: search upstream answered {}",
                    response.status()
                )));
            }
            let body: Value = response
                .json()
                .await
                .map_err(|_| AdapterError::new("commons: the search answer was not JSON"))?;
            // A malformed 200 propagates as an error so the registry records the source in
            // `sources_failed`; it is never a quiet empty success.
            parse_search(&body)
        })
    }

    fn health(&self) -> BoxFuture<'_, bool> {
        Box::pin(async move {
            let url = self.search_url("bread", 1);
            match self
                .client
                .get(url)
                .header(reqwest::header::USER_AGENT, USER_AGENT)
                .send()
                .await
            {
                Ok(response) => response.status().is_success(),
                Err(_) => false,
            }
        })
    }
}

fn wants_image(media_types: &[String]) -> bool {
    media_types.is_empty()
        || media_types
            .iter()
            .any(|kind| kind.eq_ignore_ascii_case(MEDIA_TYPE))
}

#[derive(Deserialize)]
struct SearchAnswer {
    // Required: a 200 without a `query.pages` list is a real error, not an empty success.
    #[serde(default)]
    query: Option<QueryBlock>,
}

#[derive(Deserialize)]
struct QueryBlock {
    // `formatversion=2` answers an array; an older proxy may answer an object keyed by page id.
    #[serde(default)]
    pages: Pages,
}

#[derive(Default)]
struct Pages(Vec<Page>);

impl<'de> Deserialize<'de> for Pages {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        let list = match value {
            Value::Array(items) => items,
            Value::Object(by_id) => by_id.into_values().collect(),
            _ => return Err(serde::de::Error::custom("pages must be an array or object")),
        };
        let pages = list
            .into_iter()
            .map(serde_json::from_value)
            .collect::<Result<Vec<Page>, _>>()
            .map_err(serde::de::Error::custom)?;
        Ok(Self(pages))
    }
}

#[derive(Deserialize)]
struct Page {
    #[serde(default)]
    title: String,
    #[serde(default)]
    imageinfo: Vec<ImageInfo>,
}

#[derive(Default, Deserialize)]
struct ImageInfo {
    #[serde(default)]
    url: String,
    #[serde(default)]
    thumburl: Option<String>,
    #[serde(default)]
    descriptionurl: Option<String>,
    #[serde(default)]
    mime: Option<String>,
    #[serde(default)]
    width: Option<i64>,
    #[serde(default)]
    height: Option<i64>,
    #[serde(default)]
    extmetadata: Option<Map<String, Value>>,
}

/// Map a Commons answer to normalised items. A body without a `query` block is an error.
fn parse_search(body: &Value) -> Result<Vec<SearchItem>, AdapterError> {
    let answer: SearchAnswer = serde_json::from_value(body.clone())
        .map_err(|_| AdapterError::new("commons: the search answer was not a page list"))?;
    let Some(query) = answer.query else {
        return Err(AdapterError::new(
            "commons: the search answer carried no query block",
        ));
    };
    Ok(query.pages.0.into_iter().filter_map(search_item).collect())
}

fn search_item(page: Page) -> Option<SearchItem> {
    let info = page.imageinfo.into_iter().next()?;
    let url = info.url.trim().to_string();
    if !url.starts_with("https://") {
        return None;
    }
    let mime = info
        .mime
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if !matches!(mime.as_str(), "image/jpeg" | "image/png" | "image/webp") {
        return None;
    }
    let width = info.width.unwrap_or(0);
    if width < MIN_WIDTH {
        return None;
    }
    let meta = info.extmetadata.unwrap_or_default();
    let license_label = meta_value(&meta, "LicenseShortName");
    let license_url = meta_value(&meta, "LicenseUrl");
    // `meta_value` already strips the HTML Commons puts in Artist.
    let creator = meta_value(&meta, "Artist");
    let title = strip_html(page.title.trim()).unwrap_or_else(|| "Commons image".to_string());
    let title = title
        .strip_prefix("File:")
        .unwrap_or(&title)
        .trim()
        .to_string();

    let mut tags = Map::new();
    insert_str(&mut tags, "license", license_label.as_deref());
    insert_str(&mut tags, "license_url", license_url.as_deref());
    insert_str(&mut tags, "creator", creator.as_deref());
    insert_str(
        &mut tags,
        "foreign_landing_url",
        info.descriptionurl.as_deref(),
    );
    tags.insert("width".to_string(), Value::from(width));
    if let Some(height) = info.height {
        tags.insert("height".to_string(), Value::from(height));
    }
    license::insert_tags(&mut tags, license_label.as_deref());

    Some(SearchItem {
        title,
        description: None,
        url,
        media_type: MEDIA_TYPE.to_string(),
        source: NAME.to_string(),
        external_ids: {
            let mut ids = Map::new();
            if let Some(landing) = info.descriptionurl.as_deref() {
                ids.insert("commons".to_string(), Value::String(landing.to_string()));
            }
            Value::Object(ids)
        },
        duration_seconds: None,
        thumbnail_url: info.thumburl,
        author_name: creator,
        author_channel_url: None,
        published_at: None,
        language: None,
        tags: Value::Object(tags),
        view_count: None,
        like_count: None,
    })
}

/// The `value` member of one `extmetadata` entry.
fn meta_value(meta: &Map<String, Value>, key: &str) -> Option<String> {
    meta.get(key)
        .and_then(|entry| entry.get("value"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .map(|value| strip_html(&value).unwrap_or_default())
        .filter(|value| !value.is_empty())
}

/// Commons puts HTML in `Artist`/`LicenseShortName` values; the page needs text.
fn strip_html(raw: &str) -> Option<String> {
    let mut text = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    let text = text
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#0_39;", "'")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&nbsp;", " ");
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        None
    } else {
        Some(collapsed)
    }
}

fn insert_str(tags: &mut Map<String, Value>, key: &str, value: Option<&str>) {
    if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
        tags.insert(key.to_string(), Value::String(value.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn answer(pages: Value) -> Value {
        json!({ "query": { "pages": pages } })
    }

    #[test]
    fn a_photo_normalises_to_the_attribution_shape() {
        let body = answer(json!([{
            "title": "File:Sourdough loaves.jpg",
            "imageinfo": [{
                "url": "https://upload.wikimedia.org/sourdough.jpg",
                "thumburl": "https://upload.wikimedia.org/thumb/sourdough.jpg",
                "descriptionurl": "https://commons.wikimedia.org/wiki/File:Sourdough_loaves.jpg",
                "mime": "image/jpeg",
                "width": 2400,
                "height": 1600,
                "extmetadata": {
                    "LicenseShortName": { "value": "CC BY-SA 4.0" },
                    "LicenseUrl": { "value": "https://creativecommons.org/licenses/by-sa/4.0" },
                    "Artist": { "value": "<a href=\"#\">Noor</a>" }
                }
            }]
        }]));
        let items = parse_search(&body).expect("a page list");
        assert_eq!(items.len(), 1);
        let item = &items[0];
        assert_eq!(item.source, "commons");
        assert_eq!(item.title, "Sourdough loaves.jpg");
        assert_eq!(item.tags["license"], json!("CC BY-SA 4.0"));
        assert_eq!(item.tags["license_class"], json!("by-sa"));
        assert_eq!(item.tags["commercial_ok"], json!(true));
        assert_eq!(item.tags["derivative_ok"], json!(true));
        assert_eq!(item.author_name.as_deref(), Some("Noor"));
        assert_eq!(item.tags["width"], json!(2400));
    }

    #[test]
    fn non_photo_formats_and_small_images_are_skipped() {
        let body = answer(json!([
            { "title": "File:icon.svg", "imageinfo": [{ "url": "https://upload.wikimedia.org/i.svg", "mime": "image/svg+xml", "width": 1200 }] },
            { "title": "File:small.jpg", "imageinfo": [{ "url": "https://upload.wikimedia.org/s.jpg", "mime": "image/jpeg", "width": 320 }] },
            { "title": "File:noinfo.jpg", "imageinfo": [] }
        ]));
        assert!(parse_search(&body).expect("a page list").is_empty());
    }

    #[test]
    fn an_object_keyed_pages_answer_is_accepted() {
        let body = answer(json!({
            "123": { "title": "File:Lighthouse.jpg", "imageinfo": [{ "url": "https://upload.wikimedia.org/l.jpg", "mime": "image/jpeg", "width": 900, "extmetadata": { "LicenseShortName": { "value": "CC0" } } }] }
        }));
        assert_eq!(parse_search(&body).expect("a page list").len(), 1);
    }

    #[test]
    fn a_malformed_body_is_an_error_not_an_empty_success() {
        assert!(parse_search(&json!("not an object")).is_err());
        assert!(parse_search(&json!({ "query": { "pages": "nope" } })).is_err());
        assert!(parse_search(&json!({ "error": { "code": "bad" } })).is_err());
        // An empty page list is a legitimate empty success.
        assert!(
            parse_search(&answer(json!([])))
                .expect("an empty page list")
                .is_empty()
        );
    }

    #[test]
    fn the_media_type_filter_accepts_image_and_empty_only() {
        assert!(wants_image(&[]));
        assert!(wants_image(&["image".to_string()]));
        assert!(!wants_image(&["video".to_string()]));
    }
}
