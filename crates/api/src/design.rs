#![forbid(unsafe_code)]
//! The live, unauthenticated `/design` window.
//!
//! Three paths answer from Postgres for the configured public tenant
//! (`CONVEYOR_PUBLIC_TENANT`); every other `/design` path stays the static pack:
//!
//! ```text
//! /design/data/snapshot.js          window.CONVEYOR_SNAPSHOT = {…}
//! /design/docs/outputs.js           window.CONVEYOR_OUTPUTS = {…}
//! /design/docs/output-<uuid>.html   one rendered published output
//! /design/docs/standards/<id>.html  one standards artefact page from the record version
//! ```
//!
//! **Record before static (#1567).** A standards artefact page is served from the
//! `record_page` table at the newest record version — the same version `standards.json`
//! reports — so a record publish, not an image deploy, changes the page body. A page the
//! record does not carry at that version is `None` from [`serve`], which is what lets the
//! static pack beside the image answer exactly as it did before.
//!
//! **Publication is the filter.** Only rows with `published_at IS NOT NULL AND status='active'`
//! and a body are served, in one read-only transaction built by
//! [`conveyor_pack::live::site_view`]. `publishable` alone is not publication.
//!
//! **Cache correctness.** A missing asset must never be cached as a 404: Cloudflare held a
//! static 404 for four hours on 2026-11-14. Every miss is `Cache-Control: no-store`; a hit
//! carries a content `ETag` and `private, no-cache`, which tells a browser to ask before every
//! reuse.
//!
//! **One background refresh (#4600, #4729).** The snapshot, the programme download, the outputs
//! index and the output pages are one built view, refreshed by one task per process
//! (`design/refresh.rs`); a request never builds. Every request first asks the database whether a
//! published document, attachment, project or card in the view was withdrawn, or a card text
//! withheld. If so the whole view is dropped, because one row can stand in several sections of
//! one file. Until a new build has succeeded, and when a view cannot be checked, the answer is a
//! `503`. A failed refresh alone serves the last good view with `Warning: 110` until its data is
//! 15 minutes old. An attachment is read from its own row on every request.

use std::io::Write as _;
use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use conveyor_domain::TenantId;
use conveyor_pack::live::{SiteArgs, SiteView, site_view};
use conveyor_pack::snapshot::DEFAULT_FEEDBACK_URL;
use conveyor_store as store;
use conveyor_store::public_rows::{CARD_TEXT_RULE, CardTextRule, marker_tx, withdrawn_tx};
use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::config::Config;
use crate::state::AppState;

mod refresh;

use refresh::{Marker, PACE, Reason, Refresher, Source};

// The shared integration-test harness (an ephemeral Postgres 18 and per-test databases), used
// by the record-page route tests. Declared at file scope because the `#[path]` base must be a
// directory that exists on disk; an inline module's virtual directory cannot carry `..`.
#[cfg(test)]
#[path = "../../../apps/server/tests/common/mod.rs"]
mod test_common;

/// The HTTP cache directive on a live hit. `no-cache` lets a browser keep a copy and makes it ask
/// before every reuse; `private` keeps the copy out of shared caches. There is no `max-age` on
/// purpose: Cloudflare raised `max-age=0` on the `.js` files to four hours (measured
/// 2026-12-30), so a browser could show withdrawn text for that long. `no-cache` holds beside
/// any `max-age` a proxy adds.
const HIT_CACHE: &str = "private, no-cache";

/// The directive on a miss. A 404 here may become a 200 the moment someone publishes; caching
/// the absence is the failure measured on 2026-11-14.
const MISS_CACHE: &str = "no-store";

const JAVASCRIPT: &str = "application/javascript; charset=utf-8";

/// The public view of this process. One public tenant per process, so one slot is enough.
pub struct DesignCache {
    view: Refresher<PublicView>,
    card_text: Option<CardTextRule>,
}

impl DesignCache {
    /// A cache with no built view and no running refresh.
    pub fn new() -> Self {
        Self::with_card_text_rule(CARD_TEXT_RULE)
    }

    /// A cache that applies another rule to card text, so that a test can bring its own.
    #[doc(hidden)]
    pub fn with_card_text_rule(card_text: Option<CardTextRule>) -> Self {
        Self {
            view: Refresher::new(),
            card_text,
        }
    }

    /// Start the refresh, when a public tenant is configured and it does not run yet. The server
    /// calls this before it listens, so a reader rarely meets a cold view; a request calls it too.
    pub fn start(&self, state: &AppState) {
        if let Some(slug) = &state.config.public_tenant {
            self.view.start(PACE, || self.database(state, slug));
        }
    }

    fn database(&self, state: &AppState, slug: &str) -> Database {
        Database {
            pool: state.pool.clone(),
            config: Arc::clone(&state.config),
            slug: slug.to_owned(),
            card_text: self.card_text,
        }
    }

    /// Whether anything started the refresh.
    pub fn started(&self) -> bool {
        self.view.started()
    }
}

impl Default for DesignCache {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for DesignCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DesignCache")
    }
}

/// A live path, parsed.
enum LivePath {
    /// `/design/data/snapshot.js`
    Snapshot,
    /// `/design/data/programme.json` — the programme section, downloadable.
    Programme,
    /// `/design/data/programme.csv` — the same rows as CSV.
    ProgrammeCsv,
    /// `/design/data/issues.json` — the live issue registry (U1, #998), from the shared cache.
    Issues,
    /// `/design/data/standards.json` — the live standards record (#1022/#1212), from the
    /// `record_snapshot` table.
    StandardsJson,
    /// `/design/data/standards.js` — the same record as the page's `window.CONVEYOR_STANDARDS`.
    StandardsJs,
    /// `/design/docs/outputs.js`
    Outputs,
    /// `/design/docs/output-<uuid>.html`
    Page(Uuid),
    /// `/design/docs/standards/<id>.html` — one standards artefact page, stored by the record
    /// worker at a record version (#1567). The string is the record's own `document.path`.
    RecordPage(String),
    /// `/design/docs/attachment-<uuid>`
    Attachment(Uuid),
    /// The output-page shape with an id that does not parse. It is a live path, so it must answer
    /// `404 no-store` rather than fall through to the static 404.
    Malformed,
}

fn live_path(path: &str) -> Option<LivePath> {
    // The static lookup ignores `//`, `/./` and a trailing slash, so the live lookup must too:
    // otherwise such a spelling skips this route and reads an old copy from the stored pack.
    let path = format!("/{}", crate::web::sanitize(path)?.to_str()?);
    let path = path.as_str();
    match path {
        "/design/data/snapshot.js" => return Some(LivePath::Snapshot),
        "/design/data/programme.json" => return Some(LivePath::Programme),
        "/design/data/programme.csv" => return Some(LivePath::ProgrammeCsv),
        "/design/data/issues.json" => return Some(LivePath::Issues),
        "/design/data/standards.json" => return Some(LivePath::StandardsJson),
        "/design/data/standards.js" => return Some(LivePath::StandardsJs),
        "/design/docs/outputs.js" => return Some(LivePath::Outputs),
        _ => {}
    }
    if let Some(id) = path.strip_prefix("/design/docs/attachment-") {
        return Some(Uuid::parse_str(id).map_or(LivePath::Malformed, LivePath::Attachment));
    }
    if let Some(name) = path.strip_prefix("/design/docs/standards/") {
        // Only a single artefact page name is a record path; anything else (a directory URL,
        // a traversal attempt, a non-HTML file) is not this route and falls through to the
        // static pack, whose answer the path had before #1567.
        let valid = name.len() > ".html".len()
            && name.ends_with(".html")
            && !name.contains('/')
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        return valid.then(|| LivePath::RecordPage(format!("docs/standards/{name}")));
    }
    let id = path
        .strip_prefix("/design/docs/output-")?
        .strip_suffix(".html")?;
    Some(Uuid::parse_str(id).map_or(LivePath::Malformed, LivePath::Page))
}

/// Whether a stored file is an older copy of what a live route answers. The static lookup never
/// serves one, so a removed page cannot come back from the image or the synced pack.
///
/// Letter case and trailing dots are ignored: a file system may resolve such a name to the same
/// file. A standards page is not one of these: the stored pack is its declared fallback (#1567).
pub(crate) fn is_stored_copy(relative: &std::path::Path) -> bool {
    let Some(path) = relative.to_str() else {
        return false;
    };
    let path = path.trim_end_matches('.').to_ascii_lowercase();
    live_path(&path).is_some_and(|live| !matches!(live, LivePath::RecordPage(_)))
}

/// Answer a live design path, or `None` when this is not one.
///
/// Called before the static lookup. `GET` and `HEAD` only; any other method falls through and
/// ends as the API's 405/404, which is correct for a read-only public surface.
pub async fn serve(
    state: &AppState,
    method: &Method,
    uri: &Uri,
    headers: &HeaderMap,
) -> Option<Response> {
    if *method != Method::GET && *method != Method::HEAD {
        return None;
    }
    let live = live_path(uri.path())?;
    let head = *method == Method::HEAD;
    // #1567: a record page answers before the static lookup. `None` here is NOT a miss: it
    // falls through to the baked pack, so the route keeps its pre-record behavior whenever the
    // record version does not carry the page.
    if let LivePath::RecordPage(path) = &live {
        return record_page(state, path, head, headers).await;
    }
    Some(answer(state, live, head, headers).await)
}

/// Serve one standards artefact page from the record version `standards.json` reports (#1567).
///
/// The page's bytes are the ones the worker verified against the artefact's `document.sha256`,
/// so the ETag is that hash and the body revalidates exactly as the record does. `None` is the
/// static fallback (no public tenant, no published snapshot, or the newest version carries no
/// such page); a database failure is a `503`, never a silently stale page.
async fn record_page(
    state: &AppState,
    path: &str,
    head: bool,
    headers: &HeaderMap,
) -> Option<Response> {
    let slug = state.config.public_tenant.as_deref()?;
    let tenant = match store::tenants::id_by_slug(&state.pool, slug).await {
        Ok(Some(tenant)) => tenant,
        Ok(None) => return None,
        Err(error) => {
            tracing::error!(%error, "the public tenant could not be read");
            return Some(problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "the public view is unavailable",
            ));
        }
    };
    let page = match store::record::record_page::page_at_latest_snapshot(&state.pool, tenant, path)
        .await
    {
        Ok(page) => page,
        Err(error) => {
            tracing::error!(%error, %path, "the record page could not be read");
            return Some(problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "the record page is unavailable",
            ));
        }
    };
    let page = page?;
    let etag = format!("\"{}\"", page.sha256);
    if let Some(response) = not_modified_with(headers, &etag, HIT_CACHE) {
        return Some(response);
    }
    let mut response = hit(
        page.content.into(),
        "text/html; charset=utf-8",
        &etag,
        head,
        false,
    );
    // The same provenance the record routes carry: the version whose bytes these are.
    if let Ok(value) = HeaderValue::from_str(&page.version.to_string()) {
        response.headers_mut().insert(
            axum::http::HeaderName::from_static("x-record-version"),
            value,
        );
    }
    Some(response)
}

async fn answer(state: &AppState, live: LivePath, head: bool, headers: &HeaderMap) -> Response {
    let Some(slug) = state.config.public_tenant.as_deref() else {
        return miss(StatusCode::NOT_FOUND, "no public tenant is configured");
    };
    if matches!(live, LivePath::Malformed) {
        return miss(StatusCode::NOT_FOUND, "no such output");
    }
    // An attachment's bytes live in the object store, not in the cached site view: one read of the
    // row, one storage read, and the same ETag/`no-store` discipline as the other live paths.
    if let LivePath::Attachment(id) = live {
        return answer_attachment(state, slug, id, head, headers).await;
    }
    // U1 (#998): the issue registry is GitHub behind the shared 30 s cache. It needs neither
    // the tenant lookup nor a database read; an unconfigured public binding names itself so.
    if matches!(live, LivePath::Issues) {
        let (body, stale, _age) = crate::issues::registry(state).await;
        let bytes = serde_json::to_vec(&body).unwrap_or_else(|_| b"{\"issues\":[]}".to_vec());
        let etag = etag_for(&body);
        if let Some(response) = not_modified(headers, &etag) {
            return response;
        }
        return hit(
            bytes.into(),
            "application/json; charset=utf-8",
            &etag,
            head,
            stale,
        );
    }

    // #1212: the standards record is the snapshot table's newest row behind the shared cache;
    // the record-live ref and the committed pack beside the image are its bootstrap fallback.
    if matches!(live, LivePath::StandardsJson | LivePath::StandardsJs) {
        let js = matches!(live, LivePath::StandardsJs);
        return match crate::record::record(state, js).await {
            Some(mut served) => {
                let etag = format!("\"{}\"", sha256_hex(served.body.as_bytes()));
                if let Some(response) = not_modified(headers, &etag) {
                    return response;
                }
                let content_type = if js {
                    "application/javascript; charset=utf-8"
                } else {
                    "application/json; charset=utf-8"
                };
                let mut response = hit(
                    std::mem::take(&mut served.body).into(),
                    content_type,
                    &etag,
                    head,
                    served.stale,
                );
                // The display age is not the verdict; the version provenance is (#1212). A
                // fallback carries no version, so it reports none rather than inventing one.
                let record_headers = response.headers_mut();
                if let Ok(value) = HeaderValue::from_str(&served.age.to_string()) {
                    record_headers.insert(
                        axum::http::HeaderName::from_static("x-record-age-seconds"),
                        value,
                    );
                }
                if let Some(version) = served.version {
                    if let Ok(value) = HeaderValue::from_str(&version.to_string()) {
                        record_headers.insert(
                            axum::http::HeaderName::from_static("x-record-version"),
                            value,
                        );
                    }
                    if let Ok(value) = HeaderValue::from_str(&served.lag.to_string()) {
                        record_headers
                            .insert(axum::http::HeaderName::from_static("x-record-lag"), value);
                    }
                }
                response
            }
            None => problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "the standards record is unavailable",
            ),
        };
    }

    state.design.start(state);
    let database = state.design.database(state, slug);
    let (view, stale) = match state.design.view.current(&PACE, &database).await {
        Ok(found) => found,
        Err(reason) => return refused(reason),
    };
    let file = match live {
        LivePath::Snapshot => &view.snapshot,
        LivePath::Programme => &view.programme,
        LivePath::ProgrammeCsv => &view.programme_csv,
        LivePath::Outputs => &view.outputs,
        LivePath::Page(id) => {
            let Some(page) = view.site.pages.get(&id) else {
                return miss(StatusCode::NOT_FOUND, "no such output");
            };
            let etag = format!("\"{}\"", sha256_hex(page.as_bytes()));
            return not_modified(headers, &etag).unwrap_or_else(|| {
                hit(
                    page.clone().into(),
                    "text/html; charset=utf-8",
                    &etag,
                    head,
                    stale,
                )
            });
        }
        LivePath::Attachment(_)
        | LivePath::Malformed
        | LivePath::Issues
        | LivePath::RecordPage(_)
        | LivePath::StandardsJson
        | LivePath::StandardsJs => unreachable!("these paths answer before the view is read"),
    };
    file.answer(headers, head, stale)
}

/// One served file: its bytes, once plain and once compressed, and the hash of the plain bytes.
struct File {
    content_type: &'static str,
    plain: Bytes,
    gzip: Bytes,
    hash: String,
}

impl File {
    fn new(content_type: &'static str, text: String) -> std::io::Result<Self> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(text.as_bytes())?;
        Ok(Self {
            content_type,
            hash: sha256_hex(text.as_bytes()),
            gzip: encoder.finish()?.into(),
            plain: text.into_boxed_str().into_boxed_bytes().into(),
        })
    }

    /// The response in the encoding the client accepts. The two encodings carry two ETags.
    fn answer(&self, headers: &HeaderMap, head: bool, stale: bool) -> Response {
        let gzip = accepts_gzip(headers);
        let etag = if gzip {
            format!("\"{}-gzip\"", self.hash)
        } else {
            format!("\"{}\"", self.hash)
        };
        let bytes = if gzip { &self.gzip } else { &self.plain };
        let mut response = not_modified(headers, &etag)
            .unwrap_or_else(|| hit(bytes.clone(), self.content_type, &etag, head, stale));
        let response_headers = response.headers_mut();
        response_headers.insert(header::VARY, HeaderValue::from_static("accept-encoding"));
        if gzip && response.status() == StatusCode::OK {
            response
                .headers_mut()
                .insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
        }
        response
    }
}

/// Whether `Accept-Encoding` names gzip without refusing it.
fn accepts_gzip(headers: &HeaderMap) -> bool {
    headers
        .get_all(header::ACCEPT_ENCODING)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .any(|coding| {
            let mut parts = coding.split(';').map(str::trim);
            let named = parts
                .next()
                .is_some_and(|name| name.eq_ignore_ascii_case("gzip"));
            let refused = parts.any(|parameter| {
                parameter
                    .strip_prefix("q=")
                    .and_then(|weight| weight.parse::<f32>().ok())
                    == Some(0.0)
            });
            named && !refused
        })
}

/// The built files, and what is left of the view they were made from: its pages and the rows it
/// shows. The files' own text is moved out of `site`.
struct PublicView {
    tenant: TenantId,
    site: SiteView,
    snapshot: File,
    programme: File,
    programme_csv: File,
    outputs: File,
}

impl PublicView {
    fn new(tenant: TenantId, mut site: SiteView) -> std::io::Result<Self> {
        let take = std::mem::take::<String>;
        Ok(Self {
            tenant,
            snapshot: File::new(JAVASCRIPT, take(&mut site.snapshot_js))?,
            programme: File::new(
                "application/json; charset=utf-8",
                take(&mut site.programme_json),
            )?,
            programme_csv: File::new("text/csv; charset=utf-8", take(&mut site.programme_csv))?,
            outputs: File::new(JAVASCRIPT, take(&mut site.outputs_js))?,
            site,
        })
    }
}

/// The reads of the refresh task and of a request's check.
struct Database {
    pool: sqlx::PgPool,
    config: Arc<Config>,
    slug: String,
    card_text: Option<CardTextRule>,
}

impl Database {
    async fn tenant(&self) -> Result<TenantId, Reason> {
        store::tenants::id_by_slug(&self.pool, &self.slug)
            .await
            .map_err(unavailable)?
            .ok_or(Reason::UnknownTenant)
    }
}

/// Log a failed read and name it for the reader.
fn unavailable(error: impl std::fmt::Display) -> Reason {
    tracing::error!(%error, "the live design view could not be read");
    Reason::Database
}

impl Source for Database {
    type View = PublicView;

    async fn build(&self) -> Result<(PublicView, Marker), Reason> {
        let tenant = self.tenant().await?;
        // The marker is read first: an event that lands during the build makes the view look out
        // of date, never up to date.
        let before = self.marker().await?;
        let view = site_view(
            &self.pool,
            SiteArgs {
                tenant,
                tenant_slug: &self.slug,
                issues: issues_registry(),
                rework: rework_register(),
                feedback_url: DEFAULT_FEEDBACK_URL,
                git_sha: self.config.git_sha.as_deref().unwrap_or("unknown"),
                build_time: self.config.build_time.as_deref().unwrap_or("unknown"),
            },
        )
        .await
        .map_err(unavailable)?;
        // Hashing and compressing 30 MB is processor work, off the request threads.
        let view = tokio::task::spawn_blocking(move || PublicView::new(tenant, view))
            .await
            .map_err(unavailable)?
            .map_err(unavailable)?;
        Ok((view, before))
    }

    async fn withdrawn(&self, view: &PublicView) -> Result<bool, Reason> {
        let read = async {
            let mut tx = store::begin_scoped_read_only(&self.pool, view.tenant).await?;
            let shown = &view.site.shown;
            let withdrawn = withdrawn_tx(&mut tx, view.tenant, shown, self.card_text).await?;
            tx.rollback().await?;
            Ok::<_, sqlx::Error>(withdrawn > 0)
        };
        read.await.map_err(unavailable)
    }

    async fn marker(&self) -> Result<Marker, Reason> {
        let tenant = self.tenant().await?;
        let read = async {
            let mut tx = store::begin_scoped_read_only(&self.pool, tenant).await?;
            let marker = marker_tx(&mut tx, tenant).await?;
            tx.rollback().await?;
            Ok::<_, sqlx::Error>(marker)
        };
        read.await.map_err(unavailable)
    }
}

/// The answer when there is no view to serve.
fn refused(reason: Reason) -> Response {
    match reason {
        Reason::UnknownTenant => miss(StatusCode::NOT_FOUND, "no public tenant is configured"),
        Reason::Database => problem(
            StatusCode::SERVICE_UNAVAILABLE,
            "the public view is unavailable",
        ),
        Reason::Building => problem(
            StatusCode::SERVICE_UNAVAILABLE,
            "the public view is being built",
        ),
    }
}

/// The embedded issue registry for `/design/data/snapshot.js`.
///
/// The committed issue registry was retired in conveyor#4369; the live registry is served those
/// routes from GitHub (`crate::issues::registry`) and is never read from a committed file.
fn issues_registry() -> Value {
    json!({"issues": []})
}

/// The committed rework register beside the pack, when the image carries one.
///
/// A missing or unparseable register is `None` — the honest "register not published" the
/// wrapper renders — never an error: the live view must serve the rest of the pack either way.
fn rework_register() -> Option<Value> {
    let path = crate::web::web_root()
        .map(|root| root.join("design/data/rework.json"))
        .filter(|path| path.is_file())?;
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
}

fn not_modified(headers: &HeaderMap, etag: &str) -> Option<Response> {
    not_modified_with(headers, etag, HIT_CACHE)
}

fn not_modified_with(headers: &HeaderMap, etag: &str, cache: &'static str) -> Option<Response> {
    // The comparison is weak: a proxy that compresses a response marks its ETag `W/`.
    let candidate = headers.get(header::IF_NONE_MATCH)?.to_str().ok()?;
    if !candidate
        .split(',')
        .map(str::trim)
        .any(|value| value.strip_prefix("W/").unwrap_or(value) == etag || value == "*")
    {
        return None;
    }
    let mut response = StatusCode::NOT_MODIFIED.into_response();
    let response_headers = response.headers_mut();
    response_headers.insert(header::ETAG, HeaderValue::from_str(etag).ok()?);
    response_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    Some(response)
}

/// Serve one public document's bytes.
///
/// The row is read in the public tenant and must be active, object-backed and hashed, and either
/// published itself (a byte-backed output) or an active attachment whose parent is published. The
/// bytes are re-hashed and compared with the row's hash — a mismatch is corruption, never a file.
/// The route serves images only: SVG, PNG and JPEG are `inline`, and any other recorded type is
/// refused with 415 so the public route never becomes a file server for arbitrary bytes. Every
/// response carries `nosniff` and a sandbox CSP — an inline SVG renders but cannot run script.
async fn answer_attachment(
    state: &AppState,
    slug: &str,
    id: Uuid,
    head: bool,
    headers: &HeaderMap,
) -> Response {
    let tenant = match store::tenants::id_by_slug(&state.pool, slug).await {
        Ok(Some(tenant)) => tenant,
        Ok(None) => return miss(StatusCode::NOT_FOUND, "no public tenant is configured"),
        Err(error) => {
            tracing::error!(%error, "the public tenant could not be read");
            return problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "the public view is unavailable",
            );
        }
    };
    let mut tx = match store::begin_scoped_read_only(&state.pool, tenant).await {
        Ok(tx) => tx,
        Err(error) => {
            tracing::error!(%error, "the attachment read could not start");
            return problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "the public view is unavailable",
            );
        }
    };
    let record = match store::document::get_public_document_bytes_tx(&mut tx, tenant, id).await {
        Ok(record) => record,
        Err(error) => {
            tracing::error!(%error, "the attachment row could not be read");
            let _ = tx.rollback().await;
            return problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "the public view is unavailable",
            );
        }
    };
    let _ = tx.rollback().await;
    let Some(record) = record else {
        return miss(StatusCode::NOT_FOUND, "no such attachment");
    };
    // #1235: the route serves images only, and the type is the recorded one. A non-image row is
    // refused before its bytes are fetched, so the public route is never a file server for
    // arbitrary tenant bytes. SVG is inline so the page can display it as a figure; the sandbox
    // CSP on every response means an inline SVG renders but cannot run script.
    let content_type = record
        .meta
        .get("content_type")
        .and_then(Value::as_str)
        .unwrap_or("application/octet-stream");
    if !matches!(content_type, "image/svg+xml" | "image/png" | "image/jpeg") {
        return problem(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "the attachment is not a served image type",
        );
    }
    let (Some(key), Some(expected_hash)) =
        (record.object_key.as_deref(), record.content_hash.as_deref())
    else {
        return miss(StatusCode::NOT_FOUND, "no such attachment bytes");
    };
    let Some(objects) = conveyor_actions::integrations::objects::Objects::from_env() else {
        tracing::error!("the object store is not configured");
        return problem(
            StatusCode::SERVICE_UNAVAILABLE,
            "the attachment store is unavailable",
        );
    };
    let bytes = match objects.get(key).await {
        Ok(bytes) => bytes,
        Err(error) => {
            tracing::error!(%error, %id, "an attachment object could not be read");
            return problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "the attachment could not be read",
            );
        }
    };
    if sha256_hex(&bytes) != expected_hash {
        tracing::error!(%id, "an attachment's bytes do not match its recorded hash");
        return problem(
            StatusCode::INTERNAL_SERVER_ERROR,
            "the attachment failed its integrity check",
        );
    }
    let etag = format!("\"{expected_hash}\"");
    if let Some(response) = not_modified_with(headers, &etag, HIT_CACHE) {
        return response;
    }
    let disposition = format!("inline; filename=\"{}\"", safe_filename(&record.title));
    let mut response = StatusCode::OK.into_response();
    let response_headers = response.headers_mut();
    response_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(content_type)
            .unwrap_or(HeaderValue::from_static("application/octet-stream")),
    );
    response_headers.insert(
        header::ETAG,
        HeaderValue::from_str(&etag).expect("a sha256 etag is a valid header value"),
    );
    response_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(HIT_CACHE));
    response_headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response_headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition).expect("the filename is sanitised ASCII"),
    );
    response_headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; sandbox"),
    );
    if !head {
        *response.body_mut() = Body::from(bytes);
    }
    response
}

/// A file name safe for a `Content-Disposition` value: ASCII letters, digits, space, `-`, `_`, `.`;
/// no leading dots; bounded. The attachment's title is user-controlled.
fn safe_filename(title: &str) -> String {
    let mut out = String::with_capacity(title.len().min(120));
    for character in title.chars().take(120) {
        if character.is_ascii_alphanumeric() || matches!(character, ' ' | '-' | '_' | '.') {
            out.push(character);
        } else {
            out.push('_');
        }
    }
    let cleaned = out.trim().trim_matches('.').trim();
    if cleaned.is_empty() {
        "attachment".to_owned()
    } else {
        cleaned.to_owned()
    }
}

fn hit(bytes: Bytes, content_type: &str, etag: &str, head: bool, stale: bool) -> Response {
    let mut response = (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type.to_owned()),
            (header::ETAG, etag.to_owned()),
            (header::CACHE_CONTROL, HIT_CACHE.to_owned()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
        ],
    )
        .into_response();
    if content_type.starts_with("text/html") {
        response.headers_mut().insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(
                "default-src 'none'; style-src 'self' 'unsafe-inline'; font-src 'self'; \
                 img-src 'self' data: https:; base-uri 'none'; form-action 'none'; \
                 frame-ancestors 'none'",
            ),
        );
    }
    if stale && let Ok(value) = HeaderValue::from_str("110 - \"Response is stale\"") {
        response.headers_mut().insert(header::WARNING, value);
    }
    if !head {
        *response.body_mut() = Body::from(bytes);
    }
    response
}

fn miss(status: StatusCode, detail: &str) -> Response {
    let mut response = (
        status,
        [(header::CACHE_CONTROL, MISS_CACHE)],
        axum::Json(json!({
            "type": "about:blank",
            "title": status.canonical_reason().unwrap_or("not found"),
            "status": status.as_u16(),
            "detail": detail,
        })),
    )
        .into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/problem+json"),
    );
    response
}

fn problem(status: StatusCode, detail: &str) -> Response {
    let mut response = (
        status,
        [
            (header::CACHE_CONTROL, MISS_CACHE.to_owned()),
            (header::RETRY_AFTER, "5".to_owned()),
        ],
        axum::Json(json!({
            "type": "about:blank",
            "title": status.canonical_reason().unwrap_or("unavailable"),
            "status": status.as_u16(),
            "detail": detail,
        })),
    )
        .into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/problem+json"),
    );
    response
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The content ETag: the body without `age_seconds`, which changes every second and would turn
/// every conditional request into a cache miss. The body still carries the age; only its identity
/// excludes it.
fn etag_for(body: &Value) -> String {
    let mut stable = body.clone();
    if let Some(object) = stable.as_object_mut() {
        object.remove("age_seconds");
    }
    let bytes = serde_json::to_vec(&stable).unwrap_or_default();
    format!("\"{}\"", sha256_hex(&bytes))
}

#[cfg(test)]
mod tests {
    use super::etag_for;
    use serde_json::json;

    // The inline `tests` path is part of the resolution base:
    // crates/api/src/tests + four ups = the repository root.
    use super::test_common as common;

    use super::{live_path, serve, sha256_hex};
    use crate::state::AppState;
    use axum::body::to_bytes;
    use axum::http::{HeaderMap, Method, StatusCode, Uri, header};

    /// @verify=DVIEW.11 — the pack in the image and the synced pack hold older copies of these
    /// files. Every spelling the static lookup resolves to one of them is a live path.
    #[test]
    fn every_spelling_of_a_live_path_is_live() {
        let id = uuid::Uuid::nil();
        for path in [
            "/design/data/snapshot.js".to_owned(),
            "/design/data/programme.json".to_owned(),
            "/design/docs/outputs.js".to_owned(),
            format!("/design/docs/output-{id}.html"),
            format!("/design/docs/attachment-{id}"),
        ] {
            let (folder, file) = path.rsplit_once('/').expect("a folder");
            for spelling in [
                path.clone(),
                format!("/{path}"),
                format!("{path}/"),
                format!("{folder}//{file}"),
                format!("{folder}/./{file}"),
                path.replacen("/design/", "/design//", 1),
            ] {
                assert_eq!(
                    crate::web::sanitize(&spelling),
                    crate::web::sanitize(&path),
                    "{spelling} names the stored copy"
                );
                assert!(
                    live_path(&spelling).is_some(),
                    "{spelling} skips the live route"
                );
            }
        }
        assert!(live_path("/design/docs/control.json").is_none());
        assert!(live_path("/design/docs/../docs/outputs.js").is_none());
        assert!(crate::web::sanitize("/design/docs/../docs/outputs.js").is_none());
    }

    /// An `AppState` for a fresh test database, with `slug` as the public tenant.
    async fn state_with_public_tenant(db: &common::TestDb, slug: &str) -> (AppState, uuid::Uuid) {
        let tenant: uuid::Uuid =
            sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
                .bind(slug)
                .bind(format!("Tenant {slug}"))
                .fetch_one(&db.super_pool)
                .await
                .expect("seed the public tenant");
        let runtime_url = db.runtime_url.clone();
        let owner_url = db.owner_url.clone();
        let slug = slug.to_owned();
        let config = crate::config::Config::from_lookup(move |key| match key {
            "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
            "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
            "CONVEYOR_DEV_AUTH" => Some("1".into()),
            "BIND_ADDR" => Some("127.0.0.1:0".into()),
            "APP_KEY" => Some("conveyor".into()),
            "CONVEYOR_PUBLIC_TENANT" => Some(slug.clone()),
            "CONVEYOR_GIT_SHA" => Some("0123456789abcdef".into()),
            _ => None,
        })
        .expect("the test config");
        let state = AppState::connect(config).await.expect("the test state");
        (state, tenant)
    }

    async fn body_bytes(response: axum::response::Response) -> Vec<u8> {
        to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("the response body")
            .to_vec()
    }

    #[test]
    fn the_etag_ignores_the_second_but_not_the_content() {
        let first = json!({"issues": [], "stale": false, "age_seconds": 1});
        let later = json!({"issues": [], "stale": false, "age_seconds": 2});
        assert_eq!(etag_for(&first), etag_for(&later));
        let changed = json!({"issues": [{"number": 1}], "stale": false, "age_seconds": 1});
        assert_ne!(etag_for(&first), etag_for(&changed));
        let stale = json!({"issues": [], "stale": true, "age_seconds": 1});
        assert_ne!(etag_for(&first), etag_for(&stale));
    }

    /// @verify=DFRESH.12 — nothing is withdrawn: the check changes no byte of what was built.
    #[tokio::test]
    async fn an_unchanged_view_is_served_as_it_was_built() {
        let db = common::TestDb::fresh().await;
        let (state, tenant) = state_with_public_tenant(&db, "public").await;
        let id: uuid::Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, kind, title, status, body, publishable, published_at)
             VALUES ($1, 'document', 'Kept', 'active', '# Kept', true, now()) RETURNING id",
        )
        .bind(tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("a published document");
        state.design.start(&state);
        let database = state.design.database(&state, "public");
        let (built, _) = state
            .design
            .view
            .current(&super::PACE, &database)
            .await
            .expect("the built view");
        assert_eq!(built.site.shown.documents.len(), 1);
        for (path, file) in [
            ("/design/data/snapshot.js", &built.snapshot),
            ("/design/data/programme.json", &built.programme),
            ("/design/data/programme.csv", &built.programme_csv),
            ("/design/docs/outputs.js", &built.outputs),
        ] {
            for (encoding, stored) in [("identity", &file.plain), ("gzip", &file.gzip)] {
                let mut headers = HeaderMap::new();
                headers.insert(
                    header::ACCEPT_ENCODING,
                    encoding.parse().expect("the encoding"),
                );
                let uri: Uri = path.parse().expect("the path");
                let response = serve(&state, &Method::GET, &uri, &headers)
                    .await
                    .expect("a live path");
                assert_eq!(response.status(), StatusCode::OK, "{path}");
                assert!(body_bytes(response).await == **stored, "{path} {encoding}");
            }
        }
        let uri: Uri = format!("/design/docs/output-{id}.html")
            .parse()
            .expect("the path");
        let page = serve(&state, &Method::GET, &uri, &HeaderMap::new())
            .await
            .expect("a live path");
        assert_eq!(page.status(), StatusCode::OK);
        let page = String::from_utf8(body_bytes(page).await).expect("text");
        assert!(page.contains("Kept"));
    }

    /// record-pages-P2.1 (#1567): a page the record carries and the baked pack does not — the three
    /// `std-msp-benefit-*` pages measured on 2026-12-04 — answers from the newest record
    /// version, with bytes whose hash equals the artefact's `document.sha256`.
    #[tokio::test]
    async fn record_page_before_static() {
        let db = common::TestDb::fresh().await;
        let (state, tenant) = state_with_public_tenant(&db, "public").await;
        let ids = [
            "std-msp-benefit-evaluation-b-loop",
            "std-msp-benefit-profile-b-loop",
            "std-msp-benefit-transition-b-loop",
        ];
        let mut artefacts = Vec::new();
        let mut pages = Vec::new();
        for id in ids {
            let bytes = format!("<!doctype html><title>{id}</title>").into_bytes();
            let sha = sha256_hex(&bytes);
            let path = format!("docs/standards/{id}.html");
            sqlx::query(
                "INSERT INTO record_page (tenant_id, version, path, content, sha256) \
                 VALUES ($1, 3, $2, $3, $4)",
            )
            .bind(tenant)
            .bind(&path)
            .bind(bytes.as_slice())
            .bind(&sha)
            .execute(&db.super_pool)
            .await
            .expect("store the record page");
            artefacts.push(json!({
                "id": id,
                "document": {"path": path, "sha256": sha},
            }));
            pages.push((id, bytes, sha));
        }
        let record = json!({"schema": "design-standards/v1", "artefacts": artefacts});
        sqlx::query(
            "INSERT INTO record_snapshot (tenant_id, version, source_sha, json) \
             VALUES ($1, 3, 'sha-3', $2)",
        )
        .bind(tenant)
        .bind(record.to_string())
        .execute(&db.super_pool)
        .await
        .expect("the record snapshot");

        for (id, bytes, sha) in &pages {
            let uri: Uri = format!("/design/docs/standards/{id}.html")
                .parse()
                .expect("the page URI");
            let response = serve(&state, &Method::GET, &uri, &HeaderMap::new())
                .await
                .unwrap_or_else(|| {
                    panic!("{id} must answer from the record before the static lookup")
                });
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(
                response
                    .headers()
                    .get("x-record-version")
                    .and_then(|value| value.to_str().ok()),
                Some("3"),
                "the page reports the record version whose bytes these are"
            );
            let expected_etag = format!("\"{sha}\"");
            assert_eq!(
                response
                    .headers()
                    .get(header::ETAG)
                    .and_then(|value| value.to_str().ok()),
                Some(expected_etag.as_str()),
                "the ETag is the bytes' hash, which the record's document.sha256 names"
            );
            let body = body_bytes(response).await;
            assert_eq!(&body, bytes);
            assert_eq!(
                &sha256_hex(&body),
                sha,
                "the served bytes hash to the artefact's document.sha256"
            );
        }
    }

    /// record-pages-P2.3 (#1567): a record publish changes one page and the next GET serves the new bytes —
    /// no image deploy. The live curl is post-deploy; this proves the mechanism the route owns.
    #[tokio::test]
    async fn record_publish_updates_page_without_deploy() {
        let db = common::TestDb::fresh().await;
        let (state, tenant) = state_with_public_tenant(&db, "public").await;
        let id = "std-msp-benefit-evaluation-b-loop";
        let path = format!("docs/standards/{id}.html");
        let uri: Uri = format!("/design/docs/standards/{id}.html")
            .parse()
            .expect("the page URI");

        let mut served_bytes = Vec::new();
        for (version, marker) in [(3, "before"), (4, "after")] {
            let bytes = format!("<!doctype html><title>{id} {marker}</title>").into_bytes();
            let sha = sha256_hex(&bytes);
            sqlx::query(
                "INSERT INTO record_page (tenant_id, version, path, content, sha256) \
                 VALUES ($1, $2, $3, $4, $5)",
            )
            .bind(tenant)
            .bind(version)
            .bind(&path)
            .bind(bytes.as_slice())
            .bind(&sha)
            .execute(&db.super_pool)
            .await
            .expect("store the published page");
            sqlx::query(
                "INSERT INTO record_snapshot (tenant_id, version, source_sha, json) \
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(tenant)
            .bind(version)
            .bind(format!("sha-{version}"))
            .bind(json!({"schema": "design-standards/v1", "artefacts": []}).to_string())
            .execute(&db.super_pool)
            .await
            .expect("the record snapshot");
            let response = serve(&state, &Method::GET, &uri, &HeaderMap::new())
                .await
                .expect("the record page answers");
            assert_eq!(response.status(), StatusCode::OK);
            let body = body_bytes(response).await;
            assert_eq!(body, bytes, "version {version} serves its own bytes");
            served_bytes.push(body);
        }
        assert_ne!(
            served_bytes[0], served_bytes[1],
            "the record publish changed the served page with no deploy"
        );
    }

    /// record-pages-P2.2 (#1567): a page present only in the baked pack keeps its static answer unchanged:
    /// the record layer declines, and the router's static lookup serves the file's exact bytes.
    #[tokio::test]
    async fn static_fallback_unchanged() {
        let db = common::TestDb::fresh().await;
        let (state, _tenant) = state_with_public_tenant(&db, "public").await;
        let uri: Uri = "/design/docs/standards/std-baked-only.html"
            .parse()
            .expect("the page URI");
        // No snapshot and no page row: the record layer must not intercept the path.
        assert!(
            serve(&state, &Method::GET, &uri, &HeaderMap::new())
                .await
                .is_none(),
            "a record miss must fall through to the static pack"
        );

        let root = std::env::temp_dir().join(format!(
            "conveyor-static-pack-{}",
            uuid::Uuid::now_v7().simple()
        ));
        tokio::fs::create_dir_all(root.join("design/docs/standards"))
            .await
            .expect("the temp site");
        let bytes = b"<!doctype html><title>std-baked-only</title>";
        tokio::fs::write(
            root.join("design/docs/standards/std-baked-only.html"),
            bytes,
        )
        .await
        .expect("the baked page");
        let config = crate::web::SiteConfig {
            issuer: String::new(),
            client_id: "conveyor-web".to_owned(),
            dev_auth: false,
            game_url: None,
        };
        let response = crate::web::serve(&config, Some(&root), None, &Method::GET, &uri)
            .await
            .expect("the static pack answers");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            body_bytes(response).await,
            bytes,
            "the static bytes are served unchanged"
        );
        let _ = tokio::fs::remove_dir_all(&root).await;
    }
}
