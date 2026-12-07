//! The adapter seam and the deployed adapter set.
//!
//! The contract this module serves is fixed by `contract/media/openapi.lock.json`; the adapter
//! seam is internal and adds no route and no schema. An adapter is registered only when its
//! credential is configured — a source with no credential is not listed at all, which is what
//! tells `GET /api/search/sources` the truth instead of offering a source that can only fail.
//!
//! One adapter ships: YouTube Data API v3 (`youtube`). `scoring.rs` already carries the name and
//! the media type it returns, so the scoring path needed no change.

use std::future::Future;
use std::pin::Pin;

use chrono::{DateTime, Utc};
use serde_json::Value;

use super::Config;
use super::models::SourceStatus;

pub mod youtube;

/// A boxed future. The trait is used behind `Box<dyn Adapter>`, and an `async fn` in a trait is
/// not dyn-compatible, so each method returns one of these instead.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// One adapter's failure. The message is safe to log: it never carries a credential or a URL.
#[derive(Debug, Clone)]
pub struct AdapterError {
    pub message: String,
}

impl AdapterError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for AdapterError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for AdapterError {}

/// One normalised item, before the database mints its row id.
///
/// The field set is the captured `MediaItemResponse` minus the columns the database owns (id,
/// tenant, timestamps, score). `external_ids` carries the provider id so a caller can resolve the
/// item at the source; `tags` is always an array because the column is `jsonb NOT NULL`.
#[derive(Debug, Clone)]
pub struct SearchItem {
    pub title: String,
    pub description: Option<String>,
    pub url: String,
    pub media_type: String,
    pub source: String,
    pub external_ids: Value,
    pub duration_seconds: Option<i32>,
    pub thumbnail_url: Option<String>,
    pub author_name: Option<String>,
    pub author_channel_url: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub language: Option<String>,
    pub tags: Value,
    pub view_count: Option<i32>,
    pub like_count: Option<i32>,
}

/// The seam: a name, a search, and a health probe.
pub trait Adapter: Send + Sync {
    /// The stable wire name (`SourceStatus.name` and `MediaItem.source`).
    fn name(&self) -> &'static str;

    /// Search the upstream and return normalised items.
    ///
    /// `media_types` is the request's filter; an adapter whose media type is not named returns an
    /// empty list without calling upstream. The caller still records the adapter in
    /// `sources_queried`, because it ran and found nothing.
    fn search<'a>(
        &'a self,
        query: &'a str,
        media_types: &'a [String],
        limit: i32,
    ) -> BoxFuture<'a, Result<Vec<SearchItem>, AdapterError>>;

    /// True when the configured credential can reach the upstream.
    fn health(&self) -> BoxFuture<'_, bool>;
}

/// The enabled adapter set, built once from configuration at boot.
pub struct Registry {
    adapters: Vec<Box<dyn Adapter>>,
}

impl Registry {
    /// Every adapter whose credential is configured. No credential means not registered, and a
    /// source that is not registered is not listed and not searched.
    pub fn from_config(config: &Config, http: reqwest::Client) -> Self {
        let mut adapters: Vec<Box<dyn Adapter>> = Vec::new();
        if let Some(adapter) = youtube::YouTube::from_config(config, http) {
            adapters.push(Box::new(adapter));
        }
        Self { adapters }
    }

    /// The registered adapters, in registration order.
    pub fn iter(&self) -> impl Iterator<Item = &dyn Adapter> + '_ {
        self.adapters.iter().map(|adapter| &**adapter)
    }

    /// The adapter with this wire name, if it is registered.
    pub fn find(&self, name: &str) -> Option<&dyn Adapter> {
        self.iter().find(|adapter| adapter.name() == name)
    }

    /// One status per registered adapter, probed now.
    pub async fn statuses(&self) -> Vec<SourceStatus> {
        let mut statuses = Vec::with_capacity(self.adapters.len());
        for adapter in self.iter() {
            statuses.push(SourceStatus {
                name: adapter.name().to_string(),
                enabled: true,
                healthy: Some(adapter.health().await),
            });
        }
        statuses
    }
}
