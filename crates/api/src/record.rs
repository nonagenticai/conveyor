#![forbid(unsafe_code)]
//! `GET /design/data/standards.json` and `/design/data/standards.js` — the live standards record
//! (#1022).
//!
//! The publisher (`.github/workflows/publish-record.yml`) regenerates the record on every merge
//! that can change it and force-updates the rolling `record-live` ref. This module serves that
//! ref behind a 30 s cache, so the public record follows `main` without a generated-data commit
//! or pull request — the failure measured on 2026-11-29 was a record generated on 28 Nov while
//! the page passed it off as current.
//!
//! **One writer, one ref.** The workflow's concurrency group coalesces two merges inside one
//! interval to the later head, and a force-update of a single ref is atomic: a failed generation
//! leaves the previous ref untouched, and a reader sees either the old record or the new one.
//!
//! **Failure is explicit.** When the ref cannot be read, the committed pack is served with
//! `stale: true` and its real age (from the record's own `generated_at`); when neither exists the
//! route answers `503`. The page shows the age, never an invented "current" record.

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use chrono::{DateTime, Utc};
use serde_json::Value;
use tokio::sync::Mutex;

use crate::state::AppState;

use conveyor_store as store;

/// How long a served record is reused before the publisher's ref is consulted again.
pub const TTL: Duration = Duration::from_secs(30);

/// The publisher's rolling ref. The repository is public, so the read needs no credential; a
/// configured token is used when present to stay clear of the anonymous rate limit.
const RAW: &str =
    "https://raw.githubusercontent.com/nonagenticai/conveyor/record-live/docs/design/data";

/// The record cache, one slot per process.
#[derive(Default)]
pub struct RecordCache {
    inner: Mutex<Option<Cached>>,
    client: Option<reqwest::Client>,
}

impl RecordCache {
    /// A cache with no record. The client is built once; a build failure leaves it absent and
    /// the refresh falls back to the committed file (the route still answers).
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(None),
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .ok(),
        }
    }
}

impl std::fmt::Debug for RecordCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RecordCache")
    }
}

#[derive(Clone)]
struct Cached {
    json: Arc<String>,
    js: Arc<String>,
    generated_at: Option<DateTime<Utc>>,
    stale: bool,
    /// When the ref was last consulted. Gates the TTL independently of the record's own age.
    last_attempt: Instant,
    /// The committed file's mtime, when this snapshot came from the pack.
    file_mtime: Option<SystemTime>,
}

impl Cached {
    /// The record's real age, from its own `generated_at`; the file's mtime is the fallback of a
    /// pack without a parseable stamp.
    fn age_seconds(&self) -> u64 {
        if let Some(generated_at) = self.generated_at {
            let age = Utc::now().signed_duration_since(generated_at);
            return u64::try_from(age.num_seconds()).unwrap_or(0);
        }
        match self.file_mtime {
            Some(mtime) => SystemTime::now()
                .duration_since(mtime)
                .map(|age| age.as_secs())
                .unwrap_or(0),
            None => 0,
        }
    }

    fn body(&self, js: bool) -> (String, bool, u64) {
        let body = if js {
            self.js.as_str()
        } else {
            self.json.as_str()
        };
        (body.to_owned(), self.stale, self.age_seconds())
    }
}

/// The served record body (`js` selects the wrapper), its `stale` flag and its age in seconds.
///
/// One lock, one refresh: a caller that finds a fresh snapshot returns it; a stale one refreshes
/// under the same lock, so concurrent readers never fan out.
pub async fn record(state: &AppState, js: bool) -> Option<(String, bool, u64)> {
    let mut guard = state.record.inner.lock().await;
    if let Some(cached) = guard.as_ref()
        && cached.last_attempt.elapsed() < TTL
    {
        return Some(cached.body(js));
    }
    match refresh(state).await {
        Some(refreshed) => {
            let answer = refreshed.body(js);
            *guard = Some(refreshed);
            Some(answer)
        }
        // A failed refresh never blanks the route: the last good record is served, marked stale.
        None => guard.as_ref().map(|previous| {
            let (body, _, age) = previous.body(js);
            (body, true, age)
        }),
    }
}

async fn refresh(state: &AppState) -> Option<Cached> {
    if let Some(cached) = snapshot_from_db(state).await {
        return Some(cached);
    }
    match fetch_live(state).await {
        Ok(cached) => Some(cached),
        Err(error) => {
            tracing::warn!(%error, "the live standards record could not be refreshed");
            file_cached()
        }
    }
}

/// The snapshot table's newest row, when the deployment has one.
///
/// This is the live path: a record-changing mutation advances the version, the worker writes the
/// snapshot, and this read never consults GitHub. A snapshot behind the state's version is served
/// with `stale: true` until the worker catches up. An empty table is the bootstrap state and
/// falls through to the ref and the baked pack.
async fn snapshot_from_db(state: &AppState) -> Option<Cached> {
    let slug = state.config.public_tenant.as_deref()?;
    let tenant = store::tenants::id_by_slug(&state.pool, slug).await.ok()??;
    let snapshot = store::record::latest_snapshot(&state.pool, tenant)
        .await
        .ok()??;
    let lagging = store::record::state(&state.pool, tenant)
        .await
        .ok()
        .flatten()
        .map(|row| row.version > snapshot.version)
        .unwrap_or(false);
    let js = format!("window.CONVEYOR_STANDARDS = {};", snapshot.json);
    Some(Cached {
        json: Arc::new(snapshot.json),
        js: Arc::new(js),
        generated_at: Some(snapshot.generated_at),
        stale: lagging,
        last_attempt: Instant::now(),
        file_mtime: None,
    })
}

async fn fetch_live(state: &AppState) -> Result<Cached, String> {
    let client = state
        .record
        .client
        .as_ref()
        .ok_or_else(|| "no http client".to_owned())?;
    let token = state
        .config
        .github_read_token
        .as_ref()
        .map(|secret| secret.expose().trim().to_owned())
        .filter(|token| !token.is_empty());
    let json = get(client, &format!("{RAW}/standards.json"), token.as_deref()).await?;
    let js = get(client, &format!("{RAW}/standards.js"), token.as_deref()).await?;
    let document: Value =
        serde_json::from_str(&json).map_err(|error| format!("the served record: {error}"))?;
    if !document.get("artefacts").is_some_and(Value::is_array) {
        return Err("the served record carries no artefacts".to_owned());
    }
    let generated_at = document
        .get("generated_at")
        .and_then(Value::as_str)
        .and_then(|raw| raw.parse().ok());
    Ok(Cached {
        json: Arc::new(json),
        js: Arc::new(js),
        generated_at,
        stale: false,
        last_attempt: Instant::now(),
        file_mtime: None,
    })
}

async fn get(client: &reqwest::Client, url: &str, token: Option<&str>) -> Result<String, String> {
    let mut request = client.get(url);
    if let Some(token) = token {
        request = request.bearer_auth(token);
    }
    let response = request.send().await.map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err(format!("{url} answered {}", response.status()));
    }
    response.text().await.map_err(|error| error.to_string())
}

/// The committed pack beside the image, which is the signed-out fallback and the state before
/// the first publication. It is always `stale: true` — it is a snapshot, not a live read.
fn file_cached() -> Option<Cached> {
    let root = crate::web::web_root()?;
    let json_path = root.join("design/data/standards.json");
    let js_path = root.join("design/data/standards.js");
    let json = std::fs::read_to_string(&json_path).ok()?;
    let js = std::fs::read_to_string(&js_path).ok()?;
    let generated_at = serde_json::from_str::<Value>(&json)
        .ok()
        .and_then(|document| {
            document
                .get("generated_at")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .and_then(|raw| raw.parse().ok());
    let file_mtime = std::fs::metadata(&json_path)
        .ok()
        .and_then(|metadata| metadata.modified().ok());
    Some(Cached {
        json: Arc::new(json),
        js: Arc::new(js),
        generated_at,
        stale: true,
        last_attempt: Instant::now(),
        file_mtime,
    })
}
