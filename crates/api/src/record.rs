#![forbid(unsafe_code)]
//! `GET /design/data/standards.json` and `/design/data/standards.js` — the live standards record
//! (#1022, #1212).
//!
//! **The live path is the snapshot table.** A record-changing mutation advances
//! `record_state.version` and writes a durable `record_refresh` row in its own transaction
//! (`crates/store/src/record.rs`); the record worker regenerates the record from the store and
//! writes `record_snapshot` at that version. This module serves the newest snapshot and reports
//! its provenance: `X-Record-Version` is the snapshot's version, `X-Record-Lag` is the current
//! record version minus the snapshot's — zero is fresh regardless of wall-clock, a positive lag
//! names the pending refresh. `X-Record-Age-Seconds` remains the display age.
//!
//! **The ref and the baked pack are the bootstrap fallback.** When the deployment has no
//! snapshot yet (or the read fails), the publisher's rolling `record-live` ref is served; when
//! that cannot be read either, the committed pack beside the image is served with `stale: true`
//! and its real age. Neither fallback carries a version, so the freshness headers are absent
//! rather than invented. When nothing exists the route answers `503`.
//!
//! **One writer, one ref.** The workflow's concurrency group coalesces two merges inside one
//! interval to the later head, and a force-update of a single ref is atomic: a failed generation
//! leaves the previous ref untouched. The live route never depends on that ref (#1212).

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use chrono::{DateTime, Utc};
use serde_json::Value;
use tokio::sync::Mutex;

use crate::state::AppState;

use conveyor_store as store;

/// How long a served record is reused before the snapshot (or the fallback) is consulted again.
pub const TTL: Duration = Duration::from_secs(30);

/// The publisher's rolling ref — the static/offline export and the bootstrap fallback. The
/// repository is public, so the read needs no credential; a configured token is used when
/// present to stay clear of the anonymous rate limit.
const RAW: &str =
    "https://raw.githubusercontent.com/nonagenticai/conveyor/record-live/docs/design/data";

/// The served standards record, its freshness and its display age (#1212).
#[derive(Clone, Debug)]
pub struct Served {
    /// The body (`js` selects the `window.CONVEYOR_STANDARDS` wrapper).
    pub body: String,
    /// True when the snapshot is behind the record version, or the fallback is in use.
    pub stale: bool,
    /// The record's own age in seconds — a display, never the freshness verdict.
    pub age: u64,
    /// The served snapshot's version; `None` for the ref / baked-pack fallback.
    pub version: Option<i64>,
    /// `record_state.version - snapshot.version`; 0 when fresh or when no snapshot is served.
    pub lag: i64,
}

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
    /// The served snapshot's version; absent for the ref / baked-pack fallback.
    version: Option<i64>,
    /// The state version minus the snapshot version (0 when fresh or no snapshot is served).
    lag: i64,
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

    fn served(&self, js: bool, stale: bool) -> Served {
        let body = if js {
            self.js.as_str()
        } else {
            self.json.as_str()
        };
        Served {
            body: body.to_owned(),
            stale,
            age: self.age_seconds(),
            version: self.version,
            lag: self.lag,
        }
    }
}

/// The served record: body, freshness and display age.
///
/// One lock, one refresh: a caller that finds a fresh snapshot returns it; a stale one refreshes
/// under the same lock, so concurrent readers never fan out.
pub async fn record(state: &AppState, js: bool) -> Option<Served> {
    let mut guard = state.record.inner.lock().await;
    if let Some(cached) = guard.as_ref()
        && cached.last_attempt.elapsed() < TTL
    {
        return Some(cached.served(js, cached.stale));
    }
    match refresh(state).await {
        Some(refreshed) => {
            let answer = refreshed.served(js, refreshed.stale);
            *guard = Some(refreshed);
            Some(answer)
        }
        // A failed refresh never blanks the route: the last good record is served, marked stale.
        None => guard.as_ref().map(|previous| previous.served(js, true)),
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
/// with `stale: true` and its lag until the worker catches up. An empty table is the bootstrap
/// state and falls through to the ref and the baked pack.
async fn snapshot_from_db(state: &AppState) -> Option<Cached> {
    let slug = state.config.public_tenant.as_deref()?;
    let tenant = store::tenants::id_by_slug(&state.pool, slug).await.ok()??;
    let snapshot = store::record::latest_snapshot(&state.pool, tenant)
        .await
        .ok()??;
    let current = store::record::state(&state.pool, tenant)
        .await
        .ok()
        .flatten();
    // The freshness verdict (#1212): the state version the snapshot was written at minus the
    // version the record has now. A zero lag is fresh regardless of wall-clock.
    let lag = current
        .as_ref()
        .map(|row| (row.version - snapshot.version).max(0))
        .unwrap_or(0);
    let js = format!("window.CONVEYOR_STANDARDS = {};", snapshot.json);
    Some(Cached {
        json: Arc::new(snapshot.json),
        js: Arc::new(js),
        generated_at: Some(snapshot.generated_at),
        stale: lag > 0,
        version: Some(snapshot.version),
        lag,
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
    let configured = state
        .config
        .github_read_token
        .as_ref()
        .map(|secret| secret.expose());
    let (json, js) = fetch_pair(client, RAW, configured).await?;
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
        version: None,
        lag: 0,
        last_attempt: Instant::now(),
        file_mtime: None,
    })
}

/// Read both halves of the record under `base`, with the configured GitHub credential.
async fn fetch_pair(
    client: &reqwest::Client,
    base: &str,
    configured: Option<&str>,
) -> Result<(String, String), String> {
    let token = read_token(configured);
    let json = get(client, &format!("{base}/standards.json"), token.as_deref()).await?;
    let js = get(client, &format!("{base}/standards.js"), token.as_deref()).await?;
    Ok((json, js))
}

/// The bearer `GITHUB_READ_TOKEN` carries. The variable may hold the JSON App credential, which must
/// never be sent as a bearer: the public record is then read without a token, and the log says so.
fn read_token(configured: Option<&str>) -> Option<String> {
    let configured = configured.filter(|value| !value.trim().is_empty())?;
    let token = store::repository::credential_token(configured.as_bytes());
    if token.is_none() {
        tracing::warn!(
            "GITHUB_READ_TOKEN is not a raw bearer token; the standards record is read without one"
        );
    }
    token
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
        version: None,
        lag: 0,
        last_attempt: Instant::now(),
        file_mtime,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex as StdMutex;

    use super::*;

    /// The `Authorization` values one [`fetch_pair`] sent for a configured credential.
    async fn sent(configured: Option<&str>) -> Vec<Option<String>> {
        let seen: Arc<StdMutex<Vec<Option<String>>>> = Arc::default();
        let app = axum::Router::new().fallback({
            let seen = seen.clone();
            move |headers: axum::http::HeaderMap| {
                let seen = seen.clone();
                async move {
                    let value = headers
                        .get("authorization")
                        .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned());
                    seen.lock().expect("lock").push(value);
                    "{}"
                }
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the record host");
        let addr = listener.local_addr().expect("record host addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        fetch_pair(
            &reqwest::Client::new(),
            &format!("http://{addr}"),
            configured,
        )
        .await
        .expect("the record is read");
        seen.lock().expect("lock").clone()
    }

    #[tokio::test]
    async fn an_app_credential_reads_the_record_without_a_token() {
        for structured in [
            r#"{"app_id":1,"installation_id":2,"private_key_pem":"KEY_MARKER"}"#,
            "\u{feff}{\"app_id\":1,\"private_key_pem\":\"KEY_MARKER\"}",
            "-----BEGIN KEY_MARKER",
        ] {
            assert_eq!(
                sent(Some(structured)).await,
                [None::<String>, None],
                "{structured:?}"
            );
        }
        let bearer = Some("Bearer ghp_raw".to_owned());
        assert_eq!(sent(Some("ghp_raw")).await, [bearer.clone(), bearer]);
        assert_eq!(sent(None).await, [None::<String>, None]);
    }
}
