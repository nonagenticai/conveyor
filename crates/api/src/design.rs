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
//! carries a content `ETag`. A file whose rows can be withdrawn is `private, no-cache`, which tells
//! a browser to ask before every reuse; the standards and the issue registry hold no such row and
//! are `public, max-age=0, must-revalidate`.
//!
//! **One background refresh (#4600, #4729).** The snapshot, the programme download and the
//! outputs index are one built view, refreshed by one task per process (`design/refresh.rs`); a
//! request never builds. An output page is rendered from that view and its own body, and is a 404
//! before the view is asked for when its row is not public (#4715). Every request asks the
//! database whether a published document, attachment, project, card or capability in the view was
//! withdrawn. If so the whole view is dropped, because one row can stand in several sections of
//! one file. Every other row follows with the next build. Until a new build has succeeded, and
//! when a view cannot be checked, the answer is a `503`; an output page then asks again by itself.
//! A failed refresh alone serves the last good view with `Warning: 110` until its data is
//! 15 minutes old. An output published after the view was built gets the same waiting page and asks
//! for an early build; when a build that started later does not have it either, it is a `404`.
//! An attachment is read from its own row on every request.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_pack::live::{SiteArgs, SiteView, site_view, site_view_page};
use conveyor_pack::snapshot::DEFAULT_FEEDBACK_URL;
use conveyor_store as store;
use conveyor_store::public_rows::{marker_tx, withdrawn_tx};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::time::timeout;
use uuid::Uuid;

use crate::config::Config;
use crate::state::AppState;

mod refresh;

use refresh::{Marker, PACE, Pace, Reason, Refresher, Source};

// The shared integration-test harness (an ephemeral Postgres 18 and per-test databases), used
// by the record-page route tests. Declared at file scope because the `#[path]` base must be a
// directory that exists on disk; an inline module's virtual directory cannot carry `..`.
#[cfg(test)]
#[path = "../../../apps/server/tests/common/mod.rs"]
mod test_common;

/// The HTTP cache directive on a file whose rows can be withdrawn: the built files, the output
/// pages and the attachments. `no-cache` lets a browser keep a copy and makes it ask before every
/// reuse; `private` keeps the copy out of shared caches. There is no `max-age`: a proxy may raise
/// one, and `no-cache` holds beside any `max-age` a proxy adds.
const HIT_CACHE: &str = "private, no-cache";

/// The directive on the standards and the issue registry. They show no row of the public view, so
/// no withdrawal has to reach a copy of them.
const OPEN_CACHE: &str = "public, max-age=0, must-revalidate";

/// The directive on a miss. A 404 here may become a 200 the moment someone publishes; caching
/// the absence is the failure measured on 2026-11-14.
const MISS_CACHE: &str = "no-store";

const JAVASCRIPT: &str = "application/javascript; charset=utf-8";

/// The public view of this process. One public tenant per process, so one slot is enough.
pub struct DesignCache {
    view: Refresher<PublicView>,
    /// The published outputs that a request did not find in the view: when each was published, and
    /// when a request first saw that. At most one entry per published output.
    missing: Mutex<HashMap<Uuid, (DateTime<Utc>, Instant)>>,
}

impl DesignCache {
    /// A cache with no built view and no running refresh.
    pub fn new() -> Self {
        Self {
            view: Refresher::new(),
            missing: Mutex::new(HashMap::new()),
        }
    }

    /// Start the refresh, when a public tenant is configured and it does not run yet. The server
    /// calls this before it listens, so a reader rarely meets a cold view; a request calls it too.
    pub fn start(&self, state: &AppState) {
        if let Some(slug) = &state.config.public_tenant {
            self.view.start(PACE, || Database::new(state, slug));
        }
    }

    /// Whether the output `id`, public at `seen` and not in `view`, can still appear. Then an early
    /// build is asked for. It cannot when the view was read after the publication was first seen:
    /// the next build would leave it out again.
    fn may_appear(
        &self,
        id: Uuid,
        (published_at, seen): (DateTime<Utc>, Instant),
        view: &PublicView,
    ) -> bool {
        let first_seen = {
            let mut missing = self.missing.lock().unwrap_or_else(PoisonError::into_inner);
            let entry = missing.entry(id).or_insert((published_at, seen));
            // Unpublished and published again: another publication.
            if entry.0 != published_at {
                *entry = (published_at, seen);
            }
            entry.1
        };
        let may_appear = view.read_at < first_seen;
        if may_appear {
            self.view.want(first_seen);
        }
        may_appear
    }

    /// The view shows the output `id` now, so the recorded first sighting goes. A later absence
    /// is a new question: kept, the old time would answer 404 while a build can still bring the
    /// page back.
    fn shown(&self, id: Uuid) {
        self.missing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&id);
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
    // One way of reading paths for both routes: this one and the static lookup.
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

/// Whether the static lookup leaves `relative` to the live route: one way of reading paths for
/// both routes. A standards page under its own name is not left to it, because the pack is its
/// declared fallback (#1567).
pub(crate) fn is_live(relative: &std::path::Path) -> bool {
    let Some(name) = relative.to_str() else {
        return false;
    };
    let plain = percent_decoded(name)
        .replace('\\', "/")
        .to_ascii_lowercase();
    let plain = plain.trim_start_matches('/').trim_end_matches(['.', '/']);
    if crate::web::sanitize(plain).is_none() {
        return plain.starts_with("design/");
    }
    match live_path(plain) {
        Some(LivePath::RecordPage(_)) => live_path(name).is_none(),
        live => live.is_some(),
    }
}

/// `text` with its percent escapes decoded, at most three times over, so that the work stays
/// proportional to the length of the path.
fn percent_decoded(text: &str) -> String {
    let mut text = text.to_owned();
    for _ in 0..3 {
        let bytes = text.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut at = 0;
        while at < bytes.len() {
            let escape = (bytes[at] == b'%')
                .then(|| text.get(at + 1..at + 3))
                .flatten()
                .filter(|hex| hex.bytes().all(|digit| digit.is_ascii_hexdigit()))
                .and_then(|hex| u8::from_str_radix(hex, 16).ok());
            out.push(escape.unwrap_or(bytes[at]));
            at += if escape.is_some() { 3 } else { 1 };
        }
        text = String::from_utf8_lossy(&out).into_owned();
    }
    text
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
    if let Some(response) = not_modified(headers, &etag, OPEN_CACHE) {
        return Some(response);
    }
    let mut response = hit(
        page.content.into(),
        "text/html; charset=utf-8",
        (&etag, OPEN_CACHE),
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
        return match crate::issues::registry(state).await {
            Ok((body, stale, _age)) => {
                let bytes = serde_json::to_vec(&body).unwrap_or_else(|_| b"{}".to_vec());
                let etag = etag_for(&body);
                if let Some(response) = not_modified(headers, &etag, OPEN_CACHE) {
                    return response;
                }
                hit(
                    bytes.into(),
                    "application/json; charset=utf-8",
                    (&etag, OPEN_CACHE),
                    head,
                    stale,
                )
            }
            Err(error) => issues_problem(error),
        };
    }

    // #1212: the standards record is the snapshot table's newest row behind the shared cache;
    // the record-live ref and the committed pack beside the image are its bootstrap fallback.
    if matches!(live, LivePath::StandardsJson | LivePath::StandardsJs) {
        let js = matches!(live, LivePath::StandardsJs);
        return match crate::record::record(state, js).await {
            Some(mut served) => {
                let etag = format!("\"{}\"", sha256_hex(served.body.as_bytes()));
                if let Some(response) = not_modified(headers, &etag, OPEN_CACHE) {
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
                    (&etag, OPEN_CACHE),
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

    let database = Database::new(state, slug);
    // An output page reads its own row first: an id that is not a published output is a 404
    // before the view is asked for (#4715).
    let mut public = None;
    if let LivePath::Page(id) = live {
        match database.published_output(id).await {
            Ok(Some(published_at)) => public = Some((published_at, Instant::now())),
            Ok(None) => return miss(StatusCode::NOT_FOUND, "no such output"),
            Err(Reason::UnknownTenant) => return refused(Reason::UnknownTenant),
            Err(Reason::Database | Reason::Building) => return refreshing_page(head),
        }
    }
    state.design.start(state);
    let is_page = matches!(live, LivePath::Page(_));
    let pace = Pace {
        wait: if is_page { PAGE_WAIT } else { PACE.wait },
        ..PACE
    };
    let (view, stale) = match state.design.view.current(&pace, &database).await {
        Ok(found) => found,
        Err(Reason::Database | Reason::Building) if is_page => return refreshing_page(head),
        Err(reason) => return refused(reason),
    };
    let file = match live {
        LivePath::Snapshot => &view.snapshot,
        LivePath::Programme => &view.programme,
        LivePath::ProgrammeCsv => &view.programme_csv,
        LivePath::Outputs => &view.outputs,
        // The view holds no bodies (#4715): one page reads only its own document's body.
        LivePath::Page(id) => {
            if view.site.shows_output(id) {
                state.design.shown(id);
            } else if public.is_some_and(|public| state.design.may_appear(id, public, &view)) {
                return refreshing_page(head);
            }
            let read = timeout(
                PACE.check_timeout,
                site_view_page(&state.pool, &view.site, id),
            );
            let page = match read.await {
                Ok(page) => page.map_err(unavailable),
                Err(error) => Err(unavailable(error)),
            };
            return match page {
                Ok(Some(page)) => {
                    File::new("text/html; charset=utf-8", page).answer(headers, head, stale)
                }
                Ok(None) => miss(StatusCode::NOT_FOUND, "no such output"),
                Err(_) => refreshing_page(head),
            };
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

/// One served file and the hash of its bytes.
struct File {
    content_type: &'static str,
    bytes: Bytes,
    etag: String,
}

impl File {
    fn new(content_type: &'static str, text: String) -> Self {
        Self {
            content_type,
            etag: format!("\"{}\"", sha256_hex(text.as_bytes())),
            bytes: text.into_boxed_str().into_boxed_bytes().into(),
        }
    }

    fn answer(&self, headers: &HeaderMap, head: bool, stale: bool) -> Response {
        not_modified(headers, &self.etag, HIT_CACHE).unwrap_or_else(|| {
            let (bytes, tag) = (self.bytes.clone(), (self.etag.as_str(), HIT_CACHE));
            hit(bytes, self.content_type, tag, head, stale)
        })
    }
}

/// The built files, and what is left of the view they were made from: the rows it shows and what
/// an output page is rendered with. The files' own text is moved out of `site`.
struct PublicView {
    tenant: TenantId,
    /// Before the first read of the build: whatever was public then is in the view.
    read_at: Instant,
    site: SiteView,
    snapshot: File,
    programme: File,
    programme_csv: File,
    outputs: File,
}

impl PublicView {
    fn new(tenant: TenantId, read_at: Instant, mut site: SiteView) -> Self {
        let take = std::mem::take::<String>;
        Self {
            tenant,
            read_at,
            snapshot: File::new(JAVASCRIPT, take(&mut site.snapshot_js)),
            programme: File::new(
                "application/json; charset=utf-8",
                take(&mut site.programme_json),
            ),
            programme_csv: File::new("text/csv; charset=utf-8", take(&mut site.programme_csv)),
            outputs: File::new(JAVASCRIPT, take(&mut site.outputs_js)),
            site,
        }
    }
}

/// How long the database may work on one short read. It is shorter than
/// [`refresh::Pace::check_timeout`], so the connection is free again before the next check.
const CHECK_LIMIT: Duration = Duration::from_secs(8);

/// The reads of the refresh task and of a request's check. The database ends each of them after a
/// limit, so a read that hangs does not keep a connection.
#[derive(Clone)]
struct Database {
    pool: sqlx::PgPool,
    config: Arc<Config>,
    slug: String,
}

impl Database {
    fn new(state: &AppState, slug: &str) -> Self {
        Self {
            pool: state.pool.clone(),
            config: Arc::clone(&state.config),
            slug: slug.to_owned(),
        }
    }

    async fn marker_of(&self, tenant: TenantId) -> Result<Marker, Reason> {
        let read = async {
            let mut tx = store::begin_scoped_read_only_for(&self.pool, tenant, CHECK_LIMIT).await?;
            let marker = marker_tx(&mut tx, tenant).await?;
            tx.rollback().await?;
            Ok::<_, sqlx::Error>(marker)
        };
        read.await.map_err(unavailable)
    }

    async fn tenant(&self) -> Result<TenantId, Reason> {
        store::tenants::id_by_slug_for(&self.pool, &self.slug, CHECK_LIMIT)
            .await
            .map_err(unavailable)?
            .ok_or(Reason::UnknownTenant)
    }

    /// When `id` was published, if it is an output of the public view now: one row, read without
    /// the view.
    async fn published_output(&self, id: Uuid) -> Result<Option<DateTime<Utc>>, Reason> {
        let read = async {
            let tenant = self.tenant().await?;
            let row = async {
                let mut tx =
                    store::begin_scoped_read_only_for(&self.pool, tenant, CHECK_LIMIT).await?;
                let published_at =
                    store::document::published_output_instant_tx(&mut tx, tenant, id).await?;
                tx.rollback().await?;
                Ok::<_, store::document::DocumentStoreError>(published_at)
            };
            row.await.map_err(unavailable)
        };
        timeout(PACE.check_timeout, read)
            .await
            .unwrap_or_else(|error| Err(unavailable(error)))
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
        let read_at = Instant::now();
        let tenant = self.tenant().await?;
        // The marker is read first: an event that lands during the build makes the view look out
        // of date, never up to date.
        let before = self.marker_of(tenant).await?;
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
        // Hashing 30 MB is processor work, off the request threads.
        let view = tokio::task::spawn_blocking(move || PublicView::new(tenant, read_at, view))
            .await
            .map_err(unavailable)?;
        Ok((view, before))
    }

    async fn withdrawn(&self, view: &PublicView) -> Result<bool, Reason> {
        let read = async {
            let mut tx =
                store::begin_scoped_read_only_for(&self.pool, view.tenant, CHECK_LIMIT).await?;
            let withdrawn = withdrawn_tx(&mut tx, view.tenant, &view.site.shown).await?;
            tx.rollback().await?;
            Ok::<_, sqlx::Error>(withdrawn > 0)
        };
        read.await.map_err(unavailable)
    }

    async fn marker(&self, view: &PublicView) -> Result<Marker, Reason> {
        self.marker_of(view.tenant).await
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

/// How long a page request waits for a view before it gets [`refreshing_page`].
const PAGE_WAIT: Duration = Duration::from_secs(10);

/// The page a reader gets while there is no view. It asks again after a minute, without a script:
/// the page policy of [`hit`] allows none and does not limit a refresh.
fn refreshing_page(head: bool) -> Response {
    const PAGE: &str = "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
        <meta http-equiv=\"refresh\" content=\"60\"><title>Refreshing</title></head>\
        <body><p>This page is being refreshed, try again in a minute.</p></body></html>\n";
    let mut response = hit(
        Bytes::from_static(PAGE.as_bytes()),
        "text/html; charset=utf-8",
        ("", MISS_CACHE),
        head,
        false,
    );
    *response.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
    let headers = response.headers_mut();
    headers.remove(header::ETAG);
    headers.insert(header::RETRY_AFTER, HeaderValue::from_static("60"));
    response
}

/// The embedded issue registry for `/design/data/snapshot.js`.
///
/// The live registry is served those routes from GitHub (`crate::issues::registry`) or from its
/// stored copy; no committed file is read.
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

fn not_modified(headers: &HeaderMap, etag: &str, cache: &'static str) -> Option<Response> {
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
    if let Some(response) = not_modified(headers, &etag, HIT_CACHE) {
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

fn hit(
    bytes: Bytes,
    content_type: &str,
    (etag, cache): (&str, &'static str),
    head: bool,
    stale: bool,
) -> Response {
    let mut response = (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type.to_owned()),
            (header::ETAG, etag.to_owned()),
            (header::CACHE_CONTROL, cache.to_owned()),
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

/// The public issue list's named temporary refusals (#4779): no usable repository (no
/// `Retry-After`), not loaded yet (with `Retry-After`), or a database fault (`Retry-After`;
/// never "no repository is set up"). The body is an RFC 9457 problem document, never an empty
/// issue list.
fn issues_problem(error: crate::issues::PublicRegistryError) -> Response {
    use crate::issues::PublicRegistryError as E;
    let (code, detail, retry_after) = match error {
        E::Unconfigured => (
            "issue-registry-unconfigured",
            "no usable repository is set up",
            None,
        ),
        E::NotLoaded => (
            "issue-registry-not-loaded",
            "the issue list is not loaded yet; retry shortly",
            Some("5"),
        ),
        E::Database => (
            "issue-registry-unavailable",
            "the issue list is temporarily unavailable; retry shortly",
            Some("5"),
        ),
    };
    let mut response = (
        StatusCode::SERVICE_UNAVAILABLE,
        [(header::CACHE_CONTROL, MISS_CACHE.to_owned())],
        axum::Json(json!({
            "type": code,
            "title": StatusCode::SERVICE_UNAVAILABLE
                .canonical_reason()
                .unwrap_or("Service Unavailable"),
            "status": StatusCode::SERVICE_UNAVAILABLE.as_u16(),
            "detail": detail,
        })),
    )
        .into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/problem+json"),
    );
    if let Some(retry_after) = retry_after
        && let Ok(value) = HeaderValue::from_str(retry_after)
    {
        response.headers_mut().insert(header::RETRY_AFTER, value);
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

    use super::{serve, sha256_hex};
    use crate::state::AppState;
    use axum::body::to_bytes;
    use axum::http::{HeaderMap, Method, StatusCode, Uri, header};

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

    /// @verify=DFRESH.23 — the limits hold together: the database ends a read before the task gives
    /// it up, a request answers before the proxy does, and a view is replaced before it expires.
    #[test]
    fn the_limits_fit_into_each_other() {
        use super::{CHECK_LIMIT, PACE, PAGE_WAIT};
        use std::time::Duration;
        let read_limit = conveyor_pack::live::READ_LIMIT;
        assert!(!CHECK_LIMIT.is_zero() && CHECK_LIMIT < PACE.check_timeout);
        assert!(!read_limit.is_zero() && read_limit < PACE.build_timeout);
        // A hung connection is found before the view expires, and there is time to build again.
        assert!(PACE.build_timeout < PACE.max_age / 2);
        // With no change at all, the slowest build the database allows still ends in time.
        assert!(
            PACE.rebuild_after + PACE.check_every + PACE.check_timeout + read_limit < PACE.max_age
        );
        // The bound a reader is promised for the rows that the withdrawal check does not cover.
        assert!(PACE.max_age <= Duration::from_secs(15 * 60));
        // A failure is tried again sooner than a good view is replaced, and never at once.
        assert!(!PACE.retry_after.is_zero() && PACE.retry_after < PACE.min_interval);
        assert!(PACE.check_every < PACE.min_interval && PACE.min_interval < PACE.rebuild_after);
        // The proxy gives up at 100 s. A page also reads its own row and its body.
        let proxy = Duration::from_secs(100);
        assert!(PACE.wait + PACE.check_timeout < proxy);
        assert!(PAGE_WAIT + PACE.check_timeout * 3 < proxy);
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
        let database = super::Database::new(&state, "public");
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
            let uri: Uri = path.parse().expect("the path");
            let response = serve(&state, &Method::GET, &uri, &HeaderMap::new())
                .await
                .expect("a live path");
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            assert_eq!(response.headers()[header::ETAG], file.etag.as_str());
            assert!(body_bytes(response).await == *file.bytes, "{path}");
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

    /// @verify=DPATH.3 — a standards page is read the same way: the record answers first, and the pack
    /// stays its fallback.
    #[tokio::test]
    async fn both_routes_read_a_standards_path_the_same_way() {
        let db = common::TestDb::fresh().await;
        let (state, tenant) = state_with_public_tenant(&db, "public").await;
        let bytes = b"<!doctype html><title>made up</title>".to_vec();
        sqlx::query(
            "INSERT INTO record_page (tenant_id, version, path, content, sha256) \
             VALUES ($1, 3, 'docs/standards/std-made-up.html', $2, $3)",
        )
        .bind(tenant)
        .bind(bytes.as_slice())
        .bind(sha256_hex(&bytes))
        .execute(&db.super_pool)
        .await
        .expect("store the record page");
        sqlx::query(
            "INSERT INTO record_snapshot (tenant_id, version, source_sha, json) \
             VALUES ($1, 3, 'sha-3', $2)",
        )
        .bind(tenant)
        .bind(json!({"schema": "design-standards/v1", "artefacts": []}).to_string())
        .execute(&db.super_pool)
        .await
        .expect("the record snapshot");
        for path in [
            "/design/docs/standards/std-made-up.html",
            "//design/docs/standards/std-made-up.html",
            "/design//docs/standards/std-made-up.html",
            "/design/docs/./standards//std-made-up.html",
            "/design/docs/standards/std-made-up.html/",
        ] {
            let uri: Uri = path.parse().expect("the page URI");
            let response = serve(&state, &Method::GET, &uri, &HeaderMap::new())
                .await
                .unwrap_or_else(|| panic!("the record answers {path}"));
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            assert_eq!(response.headers()["x-record-version"], "3", "{path}");
            assert_eq!(body_bytes(response).await, bytes, "{path}");
        }
    }

    /// @verify=DPATH.4 — decoding ends, and text without a complete escape stays as it is.
    #[test]
    fn percent_escapes_are_decoded_a_limited_number_of_times() {
        for (text, plain) in [
            ("design/docs", "design/docs"),
            ("%64esign%2Fdocs", "design/docs"),
            ("design%252Fdocs", "design/docs"),
            ("design%2525252Fdocs", "design%2Fdocs"),
            ("100%", "100%"),
            ("%zz%2", "%zz%2"),
            ("%+1", "%+1"),
            ("%C3%A9%2e", "\u{e9}."),
            ("%\u{e9}", "%\u{e9}"),
            ("%ff", "\u{fffd}"),
        ] {
            assert_eq!(super::percent_decoded(text), plain, "{text}");
        }
    }
}
