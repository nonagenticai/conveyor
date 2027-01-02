//! `GET /api/issues` — the live issue registry (U1, conveyor#998; tenant repository scope #3180).
//!
//! The pack's `/design/data/issues.json` is a commit-time copy: a GitHub change reaches it only
//! after the registry PR merges and the image rebuilds (measured 2026-11-29: GitHub 29 open /
//! 416 closed while the served file carried 29 / 411, and its provenance had no timestamp). This
//! module reads GitHub for the caller tenant's registered repository — never a hardcoded
//! `nonagenticai/conveyor` or a platform token — with the repository's sealed credential, caches
//! each repository's answer for [`TTL`], and answers both doors:
//!
//! - `GET /api/issues` (signed in) resolves the caller tenant's repository binding (optionally a
//!   project's linked repository via `?project_id=`) and returns that repository's registry; an
//!   unregistered repository or missing sealed credential is a named
//!   `issue-registry-unconfigured` refusal, never the conveyor repository's issues;
//! - `/design/data/issues.json` (signed out) is served from the public tenant's binding when one
//!   is configured; without a usable repository it answers a named `issue-registry-unconfigured`
//!   refusal, never another tenant's repository and never a committed file.
//!
//! #4779: the last complete list is kept in `issue_registry_snapshot`, one row per tenant and
//! repository. A fresh server answers from that stored copy at once, marked stale with its real
//! age, and loads a new list in the background. When neither a loaded list nor a stored copy
//! exists the routes answer `issue-registry-not-loaded` (503 with `Retry-After`), never an empty list.
//!
//! Failure is explicit, never invented. Every issue row carries `prs` — the pull requests that
//! name it, with their state and merge fact; an issue with no linked PR carries an empty list,
//! never a claim that it was not delivered.
//!
//! A refresh that cannot finish is an **error**: the sweep counts its pages, and a budget that
//! runs out while the last page was full refuses (`issue-registry-unavailable`) rather than
//! serving a silently short map (#1045). A single page that fails to fetch or decode is a
//! different case: each page fetch is retried up to [`PAGE_RETRIES`] times with a short backoff
//! (every attempt is charged to [`MAX_CALLS`] and bounded by [`REFRESH_TIMEOUT`]); a page that
//! still fails is recorded in `missing` and the sweep stays **partial** (`partial: true`) with
//! every page it did fetch, instead of throwing the whole sweep away. A partial snapshot drops
//! its page-1 ETag so the next refresh re-walks the pages that were missing.
//!
//! `error decoding response body` from reqwest is the body-read/decode failure: `Response::json`
//! wraps both a body read error and a JSON parse error in `Kind::Decode`. Under the 10 s per
//! request client timeout or a reset/truncated transfer, or when a proxy/GitHub answers a 2xx
//! with an HTML error page, that is a transient page fetch error, so it is retried and then
//! recorded as a missing page rather than aborting the sweep.
//!
//! The signed-in body adds `queue`: every open pull request with its merge state, draft flag,
//! auto-merge armed flag and check rollup, fetched in one GraphQL call on demand — the public
//! `/design/data/issues.json` never pays for it. Cache entries are keyed by
//! `(tenant, repository id, repository slug)`.
//!
//! Bounded: at most [`MAX_CALLS`] REST calls per registry refresh, a page-1 ETag that turns an
//! unchanged registry into one conditional request, and one paginated pull list — never one
//! call per issue. A list whose `Link` header carries no `rel="last"` (GitHub's `/issues` list
//! names only `rel="next"`, measured 2026-12-28) is still walked in concurrent page chunks
//! (`PAGE_BATCH`), stopping at the first short page, instead of one page per round trip. The queue
//! is one GraphQL call per [`TTL`].
//!
//! Concurrency: one refresh per scope at a time. A reader that finds a stale or absent snapshot
//! claims that scope's refresh slot; every other reader returns immediately — the previous
//! snapshot marked `stale: true`, or the stored copy from `issue_registry_snapshot` when there
//! is none — instead of waiting on GitHub. The cache lock is held only for the map read/write,
//! never across a refresh. A reader that already has a previous snapshot waits up to
//! [`REFRESH_WAIT`] for the refresh; a slower sweep is served the previous snapshot marked
//! stale while the refresh finishes in the background and stores the fresh snapshot for the
//! next reader. A cold reader (no previous snapshot) with a stored copy answers immediately
//! from that copy (`stale: true`, `age_seconds` counted from when the copy was loaded) and the
//! GitHub sweep runs in the background; a cold reader with no data at all waits at most
//! [`COLD_WAIT`] for the first refresh and then answers a clear error while the refresh keeps
//! running in the background. The whole GitHub sweep is bounded by [`REFRESH_TIMEOUT`]: a sweep
//! that exceeds it is a failed refresh (the previous snapshot stays served marked stale and the
//! [`TTL`] back-off applies).

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::{Query, State};
use axum::http::{StatusCode, header};
use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::error::ApiError;
use crate::extract::Caller;
use crate::state::AppState;

/// How long a snapshot is served before GitHub is consulted again.
pub const TTL: Duration = Duration::from_secs(30);

/// The most GitHub calls one registry refresh may spend (issue pages plus pull pages). Measured
/// 2026-12-27: the repository holds 3,841 `/issues` objects (1,942 issues + 1,899 pull requests)
/// = 39 issue pages, and 1,899 pulls = 19 pull pages, so a cold refresh spends 58 calls. The
/// 160-call budget leaves room for ~10,600 objects (about 2.3 months at the measured
/// ~100 objects/day growth from 1,034 on 2026-11-29): every pull appears once in `/issues` and
/// again in `/pulls`, so growth costs ~1.5 calls per 100 objects. A Link-less page chunk can
/// probe up to `PAGE_BATCH - 1` pages past the last one per list; the remaining budget absorbs
/// that. A refresh that still cannot finish is an error, never a silently short map.
pub const MAX_CALLS: usize = 160;

/// The hard ceiling on one GitHub registry sweep (issue pages plus pull pages). Measured
/// 2026-12-28: the cold sweep for `nonagenticai/conveyor` took 31–32 s end-to-end, exceeding the
/// previous 30 s ceiling and turning `/api/issues` into a 502. The ceiling now leaves ~3x
/// headroom over that measurement; with the Link-less issue pages fetched in concurrent chunks
/// the same sweep is a handful of round trips instead of one per page. A sweep that outlives it
/// is a failed refresh: the previous snapshot stays served marked stale and the [`TTL`] back-off
/// applies. Without it a slow or failing GitHub would occupy the scope's single refresh slot
/// indefinitely.
pub const REFRESH_TIMEOUT: Duration = Duration::from_secs(90);

/// How long a reader that already has a cached snapshot waits for an in-flight refresh before
/// it is served that snapshot marked stale (stale-while-revalidate). An unchanged registry
/// answers in one conditional request, well inside this wait; a changed one needs the whole
/// sweep, measured at 31-32 s, so a longer wait delays the reader and still ends stale. At 15 s
/// the walk's `/issues` page took most of its 20 s budget before it could draw (2026-12-29). The
/// refresh keeps running in the background and stores its result for the next reader. A cold
/// reader with a stored copy is served that copy immediately and never waits.
pub const REFRESH_WAIT: Duration = Duration::from_secs(5);

/// How long a cold reader with no usable data at all (no cached snapshot and no stored
/// copy) waits for the first GitHub refresh before answering a clear error. The
/// refresh keeps running in the background and warms the cache for the next reader; a request
/// never hangs for the whole [`REFRESH_TIMEOUT`] sweep.
pub const COLD_WAIT: Duration = Duration::from_secs(5);

/// The `Retry-After` value the temporary `issue-registry-not-loaded` and
/// `issue-registry-unavailable` refusals carry.
pub const RETRY_AFTER_SECS: u64 = 5;

/// How long a started server waits after a failed first load before it tries again (#4779).
pub const FAILED_LOAD_PAUSE: Duration = Duration::from_secs(30);

/// One page of GitHub's list endpoints.
const PER_PAGE: usize = 100;

/// How many times a failed page fetch is retried after its first attempt (so a page is tried
/// `PAGE_RETRIES + 1` times). Every attempt is charged to [`MAX_CALLS`] and the whole sweep is
/// bounded by [`REFRESH_TIMEOUT`].
const PAGE_RETRIES: usize = 2;

/// The first retry backoff; each further retry doubles it (250 ms, then 500 ms).
const RETRY_BACKOFF: Duration = Duration::from_millis(250);

/// `Closes|Fixes|Resolves #n`, case-insensitive (GitHub's own linking grammar).
static CLOSES: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"(?i)\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)\s*:?\s*#(\d+)")
        .expect("the linking pattern is a constant")
});

/// A lane branch names its issue: `issue/<n>-<slug>`.
static BRANCH: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"^issue/(\d+)-").expect("the lane-branch pattern is a constant")
});

/// One cache key per tenant repository: two tenants or two repositories never share a snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct ScopeKey {
    tenant: TenantId,
    repository_id: Uuid,
    slug: String,
}

/// The resolved scope of one registry read: the repository, the tenant identity for provenance,
/// and the OPENED credential bearer. `Debug` is deliberately not derived: `token` is a secret.
#[derive(Clone)]
struct Scope {
    key: ScopeKey,
    tenant_slug: String,
    slug: String,
    token: String,
}

/// The live issue registry, one slot per repository, refreshed at most once per [`TTL`].
pub struct IssuesCache {
    inner: Mutex<HashMap<ScopeKey, Cached>>,
    /// Scopes with a refresh in flight — the single-flight gate. A `std::sync::Mutex` (never
    /// held across an await) so the RAII [`RefreshSlot`] guard can release the claim on every
    /// exit path, including a cancelled request future.
    refreshing: std::sync::Mutex<HashSet<ScopeKey>>,
    /// The signed-in open-PR queue per repository; fetched on demand, never by the public route.
    queue: Mutex<HashMap<ScopeKey, QueueCached>>,
    client: Option<reqwest::Client>,
    /// Scopes whose last cold load failed and when; readers and the background loader wait
    /// [`FAILED_LOAD_PAUSE`] before another attempt (#4779).
    failures: std::sync::Mutex<HashMap<ScopeKey, Instant>>,
    /// The pause after a failed first load, in milliseconds (a test seam; production keeps
    /// [`FAILED_LOAD_PAUSE`]).
    retry_pause_ms: AtomicU64,
    /// Whether the background public loader was started.
    started: std::sync::atomic::AtomicBool,
}

impl Default for IssuesCache {
    fn default() -> Self {
        Self::new()
    }
}

impl IssuesCache {
    /// A cache with no snapshot. The client is built once; a build failure leaves it absent and
    /// the refresh returns an error (the route answers explicitly).
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(HashMap::new()),
            refreshing: std::sync::Mutex::new(HashSet::new()),
            queue: Mutex::new(HashMap::new()),
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .ok(),
            failures: std::sync::Mutex::new(HashMap::new()),
            retry_pause_ms: AtomicU64::new(FAILED_LOAD_PAUSE.as_millis() as u64),
            started: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// Start loading the public list in the background (#4779). Returns at once: the start and
    /// readiness of the server never depend on the load. Idempotent per process.
    pub fn start(&self, state: &AppState) {
        if self.started.swap(true, Ordering::SeqCst) {
            return;
        }
        let state = state.clone();
        tokio::spawn(async move { background_load(state).await });
    }

    /// Set the pause after a failed first load (test seam; production uses
    /// [`FAILED_LOAD_PAUSE`]).
    #[doc(hidden)]
    pub fn set_retry_pause(&self, pause: Duration) {
        self.retry_pause_ms
            .store(pause.as_millis().max(1) as u64, Ordering::SeqCst);
    }

    fn retry_pause(&self) -> Duration {
        Duration::from_millis(self.retry_pause_ms.load(Ordering::SeqCst).max(1))
    }

    fn failure_remaining(&self, key: &ScopeKey) -> Option<Duration> {
        let mut failures = self
            .failures
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let at = *failures.get(key)?;
        let pause = self.retry_pause();
        let elapsed = at.elapsed();
        if elapsed >= pause {
            failures.remove(key);
            None
        } else {
            Some(pause - elapsed)
        }
    }

    fn record_failure(&self, key: &ScopeKey) {
        self.failures
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(key.clone(), Instant::now());
    }

    fn clear_failure(&self, key: &ScopeKey) {
        self.failures
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .remove(key);
    }
}

impl std::fmt::Debug for IssuesCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("IssuesCache")
    }
}

#[derive(Clone)]
struct Cached {
    rows: Arc<Vec<Value>>,
    /// GitHub's page-1 ETag; `None` for a stored copy served from the database.
    etag: Option<String>,
    generated_at: DateTime<Utc>,
    /// `"github"`: the list's source is the GitHub registry (a stored copy keeps this origin and
    /// is marked `stale`).
    source: &'static str,
    stale: bool,
    /// The tenant slug the snapshot was read for (provenance).
    tenant: String,
    /// The repository slug `owner/name` the snapshot was read from.
    repo: String,
    /// Pages that still failed after their retries during the last GitHub sweep. Empty for a
    /// complete snapshot; non-empty marks the payload `partial: true` and lists the gaps instead
    /// of discarding the rest of the sweep.
    missing: Vec<String>,
    /// When GitHub was last consulted. Gates the TTL independently of `generated_at`: a failed
    /// refresh backs off for one TTL without resetting the snapshot's age.
    last_attempt: Instant,
    /// True when this snapshot was read from the stored copy in the database (no live load yet).
    from_copy: bool,
}

impl Cached {
    fn age_seconds(&self) -> u64 {
        let age = Utc::now().signed_duration_since(self.generated_at);
        u64::try_from(age.num_seconds()).unwrap_or(0)
    }

    fn body(&self) -> Value {
        let source = format!("github:{}", self.repo);
        let mut body = json!({
            "schema": "issue-registry/v1",
            "provenance": {
                "tenant": self.tenant,
                "source": source,
                "generated_at": self.generated_at.to_rfc3339(),
            },
            "issues": self.rows.as_ref(),
            "source": self.source,
            "stale": self.stale,
            "age_seconds": self.age_seconds(),
            "partial": !self.missing.is_empty(),
        });
        if !self.missing.is_empty() {
            body["missing"] = json!(self.missing);
        }
        body
    }
}

/// One open-PR queue snapshot: the rows, when they were read, and the honest error when the
/// queue could not be read at all (never an empty list presented as "no open PRs").
#[derive(Clone)]
struct QueueCached {
    rows: Arc<Vec<Value>>,
    /// Pushed `issue/<n>-` branches with no open pull — a claim with no review yet.
    claims: Arc<Vec<Value>>,
    generated_at: DateTime<Utc>,
    stale: bool,
    error: Option<String>,
    last_attempt: Instant,
    built: Instant,
}

impl QueueCached {
    fn body(&self) -> Value {
        json!({
            "schema": "issue-queue/v1",
            "generated_at": self.generated_at.to_rfc3339(),
            "stale": self.stale,
            "age_seconds": self.built.elapsed().as_secs(),
            "error": self.error,
            "pulls": self.rows.as_ref(),
            "claims": self.claims.as_ref(),
        })
    }
}

/// The open-PR queue in one call: merge state, draft flag, auto-merge, the check rollup, and the
/// pushed `issue/` branches (so a claim with no PR is visible).
const QUEUE_QUERY: &str = r#"query($owner:String!,$name:String!){repository(owner:$owner,name:$name){pullRequests(states:OPEN,first:50,orderBy:{field:UPDATED_AT,direction:DESC}){nodes{number title url isDraft state createdAt updatedAt headRefName mergeStateStatus mergeable autoMergeRequest{enabledAt} statusCheckRollup{state} closingIssuesReferences(first:5){nodes{number}}}} refs(refPrefix:"refs/heads/issue/",first:100){nodes{name target{... on Commit{committedDate}}}}}}"#;

/// Why a tenant's repository scope could not be resolved.
enum ScopeError {
    /// The tenant has no registered repository.
    NoRepository,
    /// The tenant has several repositories and no project/default selects one.
    Ambiguous { count: usize },
    /// The repository exists but its credential or URL is unusable.
    Unconfigured(String),
    /// The database read failed.
    Database(sqlx::Error),
}

impl ScopeError {
    /// Why the scope could not be resolved, for a log line (never a secret).
    fn reason(&self) -> String {
        match self {
            ScopeError::NoRepository => "no registered repository".to_owned(),
            ScopeError::Ambiguous { count } => {
                format!("{count} registered repositories and no explicit binding")
            }
            ScopeError::Unconfigured(detail) => detail.clone(),
            ScopeError::Database(error) => error.to_string(),
        }
    }
}

fn store_scope_error(error: store::repository::RepositoryStoreError) -> ScopeError {
    use store::repository::RepositoryStoreError as E;
    match error {
        E::Database(error) => ScopeError::Database(error),
        E::Ambiguous { count } => ScopeError::Ambiguous { count },
        other => ScopeError::Unconfigured(other.to_string()),
    }
}

fn scope_error_to_api(error: ScopeError, tenant_slug: &str) -> ApiError {
    match error {
        ScopeError::NoRepository => ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "issue-registry-unconfigured",
            format!(
                "tenant {tenant_slug} has no registered repository; register one with \
                 repositories.create and bind a sealed credential"
            ),
        ),
        ScopeError::Ambiguous { count } => ApiError::new(
            StatusCode::CONFLICT,
            "issue-registry-repository-ambiguous",
            format!(
                "tenant {tenant_slug} has {count} registered repositories; pass \
                 ?project_id=<id> or link one repository to the project as primary"
            ),
        ),
        ScopeError::Unconfigured(detail) => ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "issue-registry-unconfigured",
            format!("tenant {tenant_slug} has no usable repository binding: {detail}"),
        ),
        ScopeError::Database(error) => {
            tracing::error!(%error, "issue registry: repository binding read failed");
            ApiError::internal("the request could not be completed")
        }
    }
}

/// Resolve the caller tenant's repository binding and its sealed credential.
///
/// `repository` is an explicitly named repository slug (`owner/name`); when absent the
/// tenant/project default applies, and more than one unlinked repository is an ambiguity.
async fn resolve_scope(
    state: &AppState,
    tenant: TenantId,
    tenant_slug: &str,
    project_id: Option<Uuid>,
    repository: Option<&str>,
) -> Result<Option<Scope>, ScopeError> {
    let mut tx = store::begin_scoped_read_only(&state.pool, tenant)
        .await
        .map_err(ScopeError::Database)?;
    let binding =
        store::repository::resolve_repository_binding_tx(&mut tx, tenant, project_id, repository)
            .await
            .map_err(store_scope_error)?;
    let Some(binding) = binding else {
        return Ok(None);
    };
    let Some(slug) = binding.repository.github_slug() else {
        return Err(ScopeError::Unconfigured(format!(
            "the registered repository {:?} is not a GitHub repository URL",
            binding.repository.url
        )));
    };
    let (alias, bytes) =
        store::repository::open_repository_credential_tx(&mut tx, tenant, &binding)
            .await
            .map_err(store_scope_error)?;
    let Some(token) = store::repository::credential_token(&bytes) else {
        return Err(ScopeError::Unconfigured(format!(
            "the sealed credential {alias:?} for repository {slug} holds no usable token"
        )));
    };
    Ok(Some(Scope {
        key: ScopeKey {
            tenant,
            repository_id: binding.repository.id,
            slug: slug.clone(),
        },
        tenant_slug: tenant_slug.to_owned(),
        slug,
        token,
    }))
}

/// Why the public registry route has no list to serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicRegistryError {
    /// The public tenant has no usable repository (none registered, several and none chosen, or
    /// the registered one cannot be used). The response carries no reason beyond that.
    Unconfigured,
    /// Neither a loaded list nor a stored copy exists yet (the first load has not finished).
    NotLoaded,
    /// The database could not be read. A database fault is never reported as a missing repository.
    Database,
}

/// Why a repository's registry has no list to serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RegistryError {
    /// Neither a loaded list nor a stored copy exists yet.
    NotLoaded,
    /// The stored copy could not be read from the database.
    Database,
}

/// The public tenant's resolved repository scope, or why there is none.
enum PublicScope {
    /// No public tenant is configured at all.
    NoPublicTenant,
    /// The public tenant's usable repository binding.
    Scope(Scope),
    /// The public tenant has no usable repository (unknown tenant, none registered, several and
    /// none chosen, or a binding that cannot be used).
    Unconfigured,
    /// The database could not be read while resolving the public scope.
    Database,
}

/// Resolve the public tenant and its repository binding.
async fn public_scope(state: &AppState) -> PublicScope {
    let Some(slug) = state
        .config
        .public_tenant
        .clone()
        .filter(|slug| !slug.is_empty())
    else {
        return PublicScope::NoPublicTenant;
    };
    let tenant = match store::tenants::id_by_slug(&state.pool, &slug).await {
        Ok(Some(tenant)) => tenant,
        Ok(None) => {
            tracing::warn!(tenant = %slug, "the public issue registry names no known tenant");
            return PublicScope::Unconfigured;
        }
        Err(error) => {
            tracing::warn!(%error, tenant = %slug, "the public issue registry could not read its tenant");
            return PublicScope::Database;
        }
    };
    match resolve_scope(
        state,
        tenant,
        &slug,
        None,
        state.config.public_repository.as_deref(),
    )
    .await
    {
        Ok(Some(scope)) => PublicScope::Scope(scope),
        Ok(None) => {
            tracing::warn!(tenant = %slug, "the public issue registry has no registered repository");
            PublicScope::Unconfigured
        }
        Err(ScopeError::Database(error)) => {
            tracing::warn!(
                tenant = %slug,
                %error,
                "the public issue registry could not resolve its repository binding"
            );
            PublicScope::Database
        }
        Err(error) => {
            // Public and unauthenticated: the reason stays in the server log; the answer is the
            // one generic "no usable repository" refusal.
            tracing::warn!(
                tenant = %slug,
                reason = %error.reason(),
                "the public issue registry has no usable repository binding"
            );
            PublicScope::Unconfigured
        }
    }
}

/// The registry body, its `stale` flag and its age in seconds — public design door.
///
/// The public tenant's registered repository supplies it; `CONVEYOR_PUBLIC_REPOSITORY` names the
/// repository explicitly when the tenant has more than one. An unregistered, ambiguous or unusable
/// binding is `issue-registry-unconfigured`; a database fault is `issue-registry-unavailable`; a
/// list that is not loaded yet is `issue-registry-not-loaded`.
pub async fn registry(state: &AppState) -> Result<(Value, bool, u64), PublicRegistryError> {
    let scope = match public_scope(state).await {
        PublicScope::Scope(scope) => scope,
        PublicScope::NoPublicTenant | PublicScope::Unconfigured => {
            return Err(PublicRegistryError::Unconfigured);
        }
        PublicScope::Database => return Err(PublicRegistryError::Database),
    };
    registry_for_scope(state, &scope)
        .await
        .map_err(|error| match error {
            RegistryError::NotLoaded => PublicRegistryError::NotLoaded,
            RegistryError::Database => PublicRegistryError::Database,
        })
}

/// Read the stored copy for one scope from `issue_registry_snapshot`.
///
/// Returns `Ok(None)` when the repository has no stored copy (or the stored JSON does not parse);
/// a database read error is [`RegistryError::Database`], never a missing repository.
async fn load_stored_copy(
    state: &AppState,
    scope: &Scope,
) -> Result<Option<Cached>, RegistryError> {
    let row = store::issue_registry::load(&state.pool, scope.key.tenant, scope.key.repository_id)
        .await
        .map_err(|error| {
            tracing::warn!(
                %error,
                repo = %scope.slug,
                "the stored issue registry copy could not be read"
            );
            RegistryError::Database
        })?;
    let Some(row) = row else {
        return Ok(None);
    };
    let rows: Vec<Value> = match serde_json::from_str(&row.issues) {
        Ok(rows) => rows,
        Err(error) => {
            tracing::warn!(
                %error,
                repo = %scope.slug,
                "the stored issue registry copy is not a JSON issue list"
            );
            return Ok(None);
        }
    };
    Ok(Some(Cached {
        rows: Arc::new(rows),
        etag: None,
        generated_at: row.loaded_at,
        source: "github",
        stale: true,
        tenant: scope.tenant_slug.clone(),
        repo: scope.slug.clone(),
        missing: Vec::new(),
        // The stored copy is not a fresh in-memory snapshot; its real age comes from loaded_at.
        last_attempt: Instant::now(),
        from_copy: true,
    }))
}

/// One repository's registry, its `stale` flag and its age in seconds.
///
/// The snapshot is resolved through [`snapshot_for_scope_with_fallback`]. A fresh process with no
/// in-memory snapshot reads the stored copy from the database and answers from it at once,
/// marked stale, while a new list is loaded in the background. The registry cache lock is never
/// held across the GitHub sweep.
async fn registry_for_scope(
    state: &AppState,
    scope: &Scope,
) -> Result<(Value, bool, u64), RegistryError> {
    let cache = Arc::clone(&state.issues);
    let key = scope.key.clone();
    let refresh_state = state.clone();
    let refresh_scope = scope.clone();
    // The stored copy is read only when this process holds no snapshot for the scope, so a warm
    // or fresh cache never pays a database read.
    let has_snapshot = cache.inner.lock().await.contains_key(&key);
    let stored = if has_snapshot {
        None
    } else {
        load_stored_copy(state, scope).await?
    };
    let cached = snapshot_for_scope_with_fallback(
        &cache,
        &key,
        REFRESH_WAIT,
        COLD_WAIT,
        || stored,
        move |previous| async move { refresh(&refresh_state, &refresh_scope, previous).await },
    )
    .await
    .map_err(|_| RegistryError::NotLoaded)?;
    // The queue is read after the registry lock is released: the queue has its own cache and
    // its own GitHub call, and holding the registry lock across it would serialise both (#1110).
    // A copy answered from the stored snapshot skips the live queue call so a fresh server
    // answers within its budget while the source is slow; the next refresh carries the queue.
    let mut body = cached.body();
    let stale = cached.stale;
    let age = cached.age_seconds();
    if !cached.from_copy {
        body["queue"] = queue_for_scope(state, scope).await;
    }
    Ok((body, stale, age))
}

/// What the background public loader does next.
enum BackgroundWait {
    /// The public list is loaded (or a background refresh already holds the only attempt).
    Done,
    /// No public tenant is configured; nothing to load.
    Stop,
    /// Wait this long before the next attempt (zero means a short poll of an in-flight attempt).
    Wait(Duration),
}

/// Load the public list in the background, waiting after a failed load before another attempt.
async fn background_load(state: AppState) {
    loop {
        match background_attempt(&state).await {
            BackgroundWait::Done | BackgroundWait::Stop => break,
            BackgroundWait::Wait(delay) => {
                let delay = if delay.is_zero() {
                    Duration::from_millis(50)
                } else {
                    delay
                };
                tokio::time::sleep(delay).await;
            }
        }
    }
}

/// One background load attempt for the public list.
async fn background_attempt(state: &AppState) -> BackgroundWait {
    let scope = match public_scope(state).await {
        PublicScope::NoPublicTenant => return BackgroundWait::Stop,
        PublicScope::Scope(scope) => scope,
        PublicScope::Unconfigured | PublicScope::Database => {
            return BackgroundWait::Wait(state.issues.retry_pause());
        }
    };
    let key = scope.key.clone();
    let fresh = {
        let guard = state.issues.inner.lock().await;
        guard
            .get(&key)
            .filter(|cached| cached.last_attempt.elapsed() < TTL)
            .cloned()
    };
    if fresh.is_some() {
        return BackgroundWait::Done;
    }
    if let Some(remaining) = state.issues.failure_remaining(&key) {
        return BackgroundWait::Wait(remaining);
    }
    let Some(slot) = try_claim_refresh(&state.issues, &key) else {
        // A reader-triggered refresh is in flight; look again shortly.
        return BackgroundWait::Wait(Duration::ZERO);
    };
    let previous = state.issues.inner.lock().await.get(&key).cloned();
    match refresh(state, &scope, previous).await {
        Ok(refreshed) => {
            state.issues.clear_failure(&key);
            state.issues.inner.lock().await.insert(key, refreshed);
            drop(slot);
            BackgroundWait::Done
        }
        Err(error) => {
            tracing::warn!(repo = %scope.slug, %error, "the background issue list load failed");
            state.issues.record_failure(&key);
            drop(slot);
            BackgroundWait::Wait(state.issues.retry_pause())
        }
    }
}

/// The single-flight refresh claim for one scope, released on drop. Owns a clone of the cache
/// so a refresh that outlives its requesting reader can keep the claim until it completes.
struct RefreshSlot {
    cache: Arc<IssuesCache>,
    key: ScopeKey,
}

impl Drop for RefreshSlot {
    fn drop(&mut self) {
        self.cache
            .refreshing
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .remove(&self.key);
    }
}

/// Claim `key`'s refresh slot, or `None` when another caller already holds it.
fn try_claim_refresh(cache: &Arc<IssuesCache>, key: &ScopeKey) -> Option<RefreshSlot> {
    let mut refreshing = cache
        .refreshing
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if !refreshing.insert(key.clone()) {
        return None;
    }
    Some(RefreshSlot {
        cache: Arc::clone(cache),
        key: key.clone(),
    })
}

/// One scope's snapshot, refreshed at most once at a time.
///
/// A snapshot whose `last_attempt` is within [`TTL`] is returned directly. Otherwise exactly one
/// caller claims the scope's refresh slot and runs `refresh` with the cache lock released;
/// every other caller returns immediately: the previous snapshot marked `stale: true`, the
/// stored-copy fallback when there is no snapshot, or the error when neither exists.
///
/// A reader with a previous snapshot waits at most `wait` ([`REFRESH_WAIT`]) for the refresh; if
/// it has not finished by then the reader is served the previous snapshot marked stale and the
/// refresh continues in the background, storing its result for the next reader. A cold reader
/// (no snapshot) with a usable `cold_fallback` (the stored copy from the database) is served
/// that fallback immediately marked stale and the refresh runs in the background. A cold
/// reader with no usable data at all waits at most `cold_wait` ([`COLD_WAIT`]) for the first
/// refresh and then answers a clear error while the refresh keeps running in the background.
///
/// The refresh task owns the [`RefreshSlot`] and releases it on completion, failure or timeout
/// (and on unwind); a cancelled *reader* future does not cancel the refresh task, so one slow
/// sweep warms the cache instead of being restarted by every retry.
#[cfg(test)]
async fn snapshot_for_scope<F, Fut>(
    cache: &Arc<IssuesCache>,
    key: &ScopeKey,
    refresh: F,
) -> Result<Cached, String>
where
    F: FnOnce(Option<Cached>) -> Fut + Send + 'static,
    Fut: Future<Output = Result<Cached, String>> + Send + 'static,
{
    snapshot_for_scope_with_fallback(cache, key, REFRESH_WAIT, COLD_WAIT, || None, refresh).await
}

/// [`snapshot_for_scope`] with an explicit stale-while-revalidate wait (unit-testable without
/// waiting [`REFRESH_WAIT`]).
#[cfg(test)]
async fn snapshot_for_scope_with_wait<F, Fut>(
    cache: &Arc<IssuesCache>,
    key: &ScopeKey,
    wait: Duration,
    refresh: F,
) -> Result<Cached, String>
where
    F: FnOnce(Option<Cached>) -> Fut + Send + 'static,
    Fut: Future<Output = Result<Cached, String>> + Send + 'static,
{
    snapshot_for_scope_with_fallback(cache, key, wait, COLD_WAIT, || None, refresh).await
}

/// [`snapshot_for_scope`] with an explicit stale-while-revalidate wait, a cold-wait budget and a
/// lazy stored-copy fallback built only when the cache is actually cold or refreshing.
async fn snapshot_for_scope_with_fallback<F, Fut, B>(
    cache: &Arc<IssuesCache>,
    key: &ScopeKey,
    wait: Duration,
    cold_wait: Duration,
    cold_fallback: B,
    refresh: F,
) -> Result<Cached, String>
where
    F: FnOnce(Option<Cached>) -> Fut + Send + 'static,
    Fut: Future<Output = Result<Cached, String>> + Send + 'static,
    B: FnOnce() -> Option<Cached>,
{
    let fresh = {
        let guard = cache.inner.lock().await;
        guard
            .get(key)
            .filter(|cached| cached.last_attempt.elapsed() < TTL)
            .cloned()
    };
    if let Some(cached) = fresh {
        return Ok(cached);
    }

    let mut cold_fallback = Some(cold_fallback);
    // After a failed cold load the server waits before another attempt: neither a reader nor the
    // background loop starts a refresh inside the pause. A stored copy or an older snapshot is
    // still served stale in the meantime.
    if cache.failure_remaining(key).is_some() {
        let previous = cache.inner.lock().await.get(key).cloned();
        let fallback = match previous {
            Some(previous) => Some(previous),
            None => cold_fallback.take().and_then(|build| build()),
        };
        return match fallback {
            Some(mut cached) => {
                cached.stale = true;
                Ok(cached)
            }
            None => Err(
                "the issue registry has not been loaded yet; waiting before the next attempt"
                    .to_owned(),
            ),
        };
    }
    let Some(slot) = try_claim_refresh(cache, key) else {
        // Another caller is refreshing this scope: never wait on GitHub and never fan out.
        let previous = cache.inner.lock().await.get(key).cloned();
        let fallback = match previous {
            Some(previous) => Some(previous),
            None => cold_fallback.take().and_then(|build| build()),
        };
        return match fallback {
            Some(mut cached) => {
                cached.stale = true;
                Ok(cached)
            }
            None => Err("the issue registry refresh is already in progress".to_owned()),
        };
    };

    // Re-check after claiming the slot: a refresh may have completed between the first check
    // and the claim. Read the previous snapshot and release the cache lock before GitHub.
    let previous = {
        let guard = cache.inner.lock().await;
        match guard
            .get(key)
            .filter(|cached| cached.last_attempt.elapsed() < TTL)
        {
            Some(cached) => return Ok(cached.clone()),
            None => guard.get(key).cloned(),
        }
    };

    if let Some(previous) = previous {
        // Stale-while-revalidate: run the refresh on its own task so a slow sweep outliving
        // the reader's wait keeps going after the reader has been served the previous
        // snapshot. The task owns the refresh slot and stores the fresh snapshot when done.
        let task_cache = Arc::clone(cache);
        let task_key = key.clone();
        let task_previous = previous.clone();
        let handle = tokio::spawn(async move {
            let result = refresh(Some(task_previous)).await;
            match result {
                Ok(refreshed) => {
                    task_cache.clear_failure(&task_key);
                    task_cache
                        .inner
                        .lock()
                        .await
                        .insert(task_key, refreshed.clone());
                    drop(slot);
                    Ok(refreshed)
                }
                Err(error) => {
                    // `refresh` turns a failed refresh with a previous snapshot into
                    // Ok(stale); an error here reaches a waiting reader, or is dropped
                    // after the slot is released when the task outlived its reader.
                    drop(slot);
                    Err(error)
                }
            }
        });
        return match tokio::time::timeout(wait, handle).await {
            Ok(joined) => {
                joined.map_err(|error| format!("issue registry refresh task failed: {error}"))?
            }
            Err(_) => {
                // Dropping the JoinHandle detaches the task; it keeps the refresh slot and
                // stores the fresh snapshot for the next reader.
                let mut stale = previous;
                stale.stale = true;
                Ok(stale)
            }
        };
    }

    if let Some(fallback) = cold_fallback.take().and_then(|build| build()) {
        // Cold cache with a stored copy: answer now from it marked stale and refresh GitHub in
        // the background. The task owns the refresh slot and stores either the fresh snapshot
        // or the fallback with a reset `last_attempt` (the TTL back-off) when the sweep fails.
        let task_cache = Arc::clone(cache);
        let task_key = key.clone();
        let task_fallback = fallback.clone();
        tokio::spawn(async move {
            let result = refresh(None).await;
            match result {
                Ok(refreshed) => {
                    task_cache.clear_failure(&task_key);
                    task_cache.inner.lock().await.insert(task_key, refreshed);
                }
                Err(error) => {
                    tracing::warn!(%error, "the cold issue registry could not be refreshed");
                    let mut backed_off = task_fallback;
                    backed_off.stale = true;
                    backed_off.last_attempt = Instant::now();
                    task_cache.inner.lock().await.insert(task_key, backed_off);
                }
            }
            drop(slot);
        });
        let mut stale = fallback;
        stale.stale = true;
        return Ok(stale);
    }

    // Cold cache and truly no data: wait only briefly for the first refresh. A sweep still
    // running after `cold_wait` keeps going in the background and warms the cache for the next
    // reader; this reader gets a clear error now instead of a long hang.
    let task_cache = Arc::clone(cache);
    let task_key = key.clone();
    let handle = tokio::spawn(async move {
        let result = refresh(None).await;
        match result {
            Ok(refreshed) => {
                task_cache.clear_failure(&task_key);
                task_cache
                    .inner
                    .lock()
                    .await
                    .insert(task_key, refreshed.clone());
                drop(slot);
                Ok(refreshed)
            }
            Err(error) => {
                task_cache.record_failure(&task_key);
                drop(slot);
                Err(error)
            }
        }
    });
    match tokio::time::timeout(cold_wait, handle).await {
        Ok(joined) => {
            joined.map_err(|error| format!("issue registry refresh task failed: {error}"))?
        }
        Err(_) => Err(format!(
            "the first issue registry refresh is still running after {}s with no cached snapshot; retry shortly",
            cold_wait.as_secs()
        )),
    }
}

/// Run one GitHub fetch inside the hard overall timeout; a timeout is a failed refresh error.
async fn fetch_with_timeout<F, Fut>(timeout: Duration, fetch: F) -> Result<Cached, String>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<Cached, String>>,
{
    match tokio::time::timeout(timeout, fetch()).await {
        Ok(result) => result,
        Err(_) => {
            let seconds = timeout.as_secs();
            Err(format!("github sweep timed out after {seconds}s"))
        }
    }
}

async fn refresh(
    state: &AppState,
    scope: &Scope,
    previous: Option<Cached>,
) -> Result<Cached, String> {
    let fetched = fetch_with_timeout(REFRESH_TIMEOUT, || {
        fetch_github(state, scope, previous.as_ref())
    })
    .await;
    let settled = settle_refresh(&scope.slug, previous.as_ref(), fetched)?;
    store_copy(state, scope, &settled).await;
    Ok(settled)
}

/// Keep the last complete list in `issue_registry_snapshot` (#4779).
///
/// Only a fresh live list is stored: a stale snapshot (a failed refresh), a partial sweep
/// (`missing` non-empty) and a stored copy are never written. A save failure is logged and never
/// fails the served list.
async fn store_copy(state: &AppState, scope: &Scope, cached: &Cached) {
    if cached.source != "github" || cached.stale {
        return;
    }
    let Ok(issues) = serde_json::to_string(cached.rows.as_ref()) else {
        tracing::warn!(
            repo = %scope.slug,
            "the issue registry rows could not be serialised for the stored copy"
        );
        return;
    };
    let complete = cached.missing.is_empty();
    match store::issue_registry::save(
        &state.pool,
        scope.key.tenant,
        scope.key.repository_id,
        &issues,
        cached.generated_at,
        complete,
    )
    .await
    {
        Ok(outcome) => {
            tracing::debug!(repo = %scope.slug, ?outcome, "the issue registry stored copy settled");
        }
        Err(error) => {
            tracing::warn!(
                %error,
                repo = %scope.slug,
                "the issue registry stored copy could not be saved"
            );
        }
    }
}

/// Apply one fetch outcome: a successful snapshot is fresh; a failed refresh keeps the previous
/// snapshot marked stale with `last_attempt` reset (the [`TTL`] back-off) or returns the error
/// when there is no previous snapshot. Pure over its inputs so the timeout path is testable.
fn settle_refresh(
    repo: &str,
    previous: Option<&Cached>,
    fetched: Result<Cached, String>,
) -> Result<Cached, String> {
    match fetched {
        Ok(mut cached) => {
            cached.stale = false;
            Ok(cached)
        }
        Err(error) => {
            tracing::warn!(repo = %repo, %error, "the live issue registry could not be refreshed");
            match previous {
                Some(previous) => {
                    let mut stale = previous.clone();
                    stale.stale = true;
                    stale.last_attempt = Instant::now();
                    Ok(stale)
                }
                None => Err(error),
            }
        }
    }
}

const PAGE_BATCH: usize = 8;

fn issue_url(base: &str, slug: &str, page: usize) -> String {
    format!("{base}/repos/{slug}/issues?state=all&per_page={PER_PAGE}&page={page}")
}

fn pull_url(base: &str, slug: &str, page: usize) -> String {
    format!(
        "{base}/repos/{slug}/pulls?state=all&per_page={PER_PAGE}&sort=updated&direction=desc&page={page}"
    )
}

/// The `last` page from a GitHub `Link` header. Absent means one page, or a stub/proxy that drops it.
fn last_page(link: Option<&axum::http::HeaderValue>) -> Option<usize> {
    let link = link?.to_str().ok()?;
    link.split(',').find_map(|part| {
        if !part.contains("rel=\"last\"") {
            return None;
        }
        // Walk the query pairs. Every request URL carries `per_page=100`, so splitting on the
        // bare `page=` reads that value first and drops the header on every real response.
        let query = part.trim().strip_prefix('<')?.split('?').nth(1)?;
        query
            .split('&')
            .find_map(|pair| pair.strip_prefix("page="))
            .and_then(|page| page.split('>').next()?.parse().ok())
    })
}

/// Why one page fetch failed. The shared [`MAX_CALLS`] budget is fatal to the sweep (#1045):
/// a truncated map is never served. A page that still fails after its retries is not fatal: it
/// is recorded in the sweep's `missing` list and the rest of the rows are kept as a partial
/// snapshot.
#[derive(Debug, Clone)]
enum PageFailure {
    /// The call budget was exhausted; the sweep cannot be completed honestly.
    Budget(String),
    /// The page could not be fetched or decoded after [`PAGE_RETRIES`] retries.
    Page(String),
}

impl PageFailure {
    /// The human-readable error string for logs and payload diagnostics.
    fn into_message(self) -> String {
        match self {
            PageFailure::Budget(message) | PageFailure::Page(message) => message,
        }
    }
}

/// One page response: its rows, the `Link` last page, the ETag (page 1 only) and whether the
/// conditional request answered `304 Not Modified`.
struct PageResponse {
    batch: Vec<Value>,
    last: Option<usize>,
    etag: Option<String>,
    not_modified: bool,
}

/// The full error chain, so `error decoding response body` is logged with its cause (for example
/// `operation timed out` or a hyper body error) instead of only the outer reqwest message.
fn error_chain(error: &dyn std::error::Error) -> String {
    let mut out = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        out.push_str(": ");
        out.push_str(&cause.to_string());
        source = cause.source();
    }
    out
}

/// Fetch one list page, retrying a transient failure up to [`PAGE_RETRIES`] times with a short
/// exponential backoff, and charge every attempt to the shared [`MAX_CALLS`] budget.
///
/// The `error decoding response body` seen in production is reqwest's `Kind::Decode`: in reqwest
/// 0.13 `Response::json()` wraps *both* the body read and the JSON parse in `Decode` (and the
/// client's 10 s total-request timeout fires while reading the body), so a truncated body, a
/// reset connection or a 2xx HTML error page all surface with that same outer message. Each is a
/// transient fetch error, not a reason to abort the sweep: retry it, and if it still fails let
/// the caller record the page as missing and keep the rest of the sweep.
async fn fetch_page(
    client: &reqwest::Client,
    url: String,
    token: &str,
    label: &str,
    page: usize,
    if_none_match: Option<&str>,
    calls: &AtomicUsize,
) -> Result<PageResponse, PageFailure> {
    let mut retries = 0usize;
    loop {
        if calls.fetch_add(1, Ordering::Relaxed) >= MAX_CALLS {
            return Err(PageFailure::Budget(format!(
                "{label} truncated at {MAX_CALLS} calls"
            )));
        }
        let attempt = async {
            let mut request = client
                .get(url.clone())
                .bearer_auth(token)
                .header(header::ACCEPT, "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28")
                .header(header::USER_AGENT, "conveyor");
            if let Some(etag) = if_none_match {
                request = request.header(header::IF_NONE_MATCH, etag);
            }
            let response = request
                .send()
                .await
                .map_err(|error| format!("{label} page {page}: {}", error_chain(&error)))?;
            let status = response.status();
            if status == StatusCode::NOT_MODIFIED {
                return Ok(PageResponse {
                    batch: Vec::new(),
                    last: None,
                    etag: None,
                    not_modified: true,
                });
            }
            if !status.is_success() {
                return Err(format!("{label} page {page}: {status}"));
            }
            let etag = response
                .headers()
                .get(header::ETAG)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            let last = last_page(response.headers().get(header::LINK));
            // Read and parse separately so a body-read failure and a non-JSON body (an HTML
            // error page from a proxy or GitHub) are both explicit errors, never a panic.
            let body = response
                .bytes()
                .await
                .map_err(|error| format!("{label} page {page}: {}", error_chain(&error)))?;
            let batch: Vec<Value> = serde_json::from_slice(&body).map_err(|error| {
                format!("{label} page {page}: non-JSON response body ({error})")
            })?;
            Ok(PageResponse {
                batch,
                last,
                etag,
                not_modified: false,
            })
        }
        .await;
        match attempt {
            Ok(response) => return Ok(response),
            Err(error) => {
                if retries >= PAGE_RETRIES {
                    return Err(PageFailure::Page(error));
                }
                retries += 1;
                tokio::time::sleep(RETRY_BACKOFF * retries as u32).await;
            }
        }
    }
}

async fn fetch_issue_page(
    client: &reqwest::Client,
    base: &str,
    slug: &str,
    token: &str,
    page: usize,
    calls: &AtomicUsize,
) -> Result<PageResponse, PageFailure> {
    fetch_page(
        client,
        issue_url(base, slug, page),
        token,
        "issues",
        page,
        None,
        calls,
    )
    .await
}

async fn fetch_pull_page(
    client: &reqwest::Client,
    base: &str,
    slug: &str,
    token: &str,
    page: usize,
    calls: &AtomicUsize,
) -> Result<PageResponse, PageFailure> {
    fetch_page(
        client,
        pull_url(base, slug, page),
        token,
        "pulls",
        page,
        None,
        calls,
    )
    .await
}

/// The rows one half of the sweep collected plus the page errors that survived their retries.
/// A non-empty `missing` marks the snapshot partial; every page that did succeed is kept.
#[derive(Default)]
struct SweepRows {
    rows: Vec<Value>,
    missing: Vec<String>,
}

/// The issue pages after the ETag page. When GitHub names the last page, exactly those pages are
/// fetched in concurrent chunks; without a `rel="last"` Link (the live `/issues` list names only
/// `rel="next"`; a stub or stripping proxy drops the header) fixed chunks of `PAGE_BATCH` pages
/// are fetched concurrently and the walk stops at the first short page, discarding any pages
/// fetched past the end in the same chunk. Both paths stay inside the shared `MAX_CALLS` budget.
///
/// A page that still fails after its retries is recorded in `missing` instead of failing the
/// sweep: in the Link-named path every other named page is still fetched; in the Link-less walk
/// the other pages already fetched in the same chunk are kept, then the walk stops because a
/// failed page's length is unknown and the next chunk may be past the real end. An exhausted
/// [`MAX_CALLS`] budget remains a hard [`PageFailure::Budget`] error (#1045), never a short map.
async fn issue_rest(
    client: &reqwest::Client,
    base: &str,
    slug: &str,
    token: &str,
    last: Option<usize>,
    first_full: bool,
    calls: Arc<AtomicUsize>,
) -> Result<SweepRows, PageFailure> {
    let mut out = SweepRows::default();
    if !first_full {
        return Ok(out);
    }
    if let Some(last) = last.filter(|last| *last >= 2) {
        for chunk in (2..=last).collect::<Vec<_>>().chunks(PAGE_BATCH) {
            let mut set = tokio::task::JoinSet::new();
            for &page in chunk {
                let client = client.clone();
                let base = base.to_owned();
                let slug = slug.to_owned();
                let token = token.to_owned();
                let calls = Arc::clone(&calls);
                set.spawn(async move {
                    let result =
                        fetch_issue_page(&client, &base, &slug, &token, page, &calls).await;
                    (page, result)
                });
            }
            while let Some(result) = set.join_next().await {
                let (_, result) = result
                    .map_err(|error| PageFailure::Page(format!("issues page task: {error}")))?;
                match result {
                    Ok(response) => out.rows.extend(response.batch),
                    Err(PageFailure::Budget(error)) => {
                        return Err(PageFailure::Budget(error));
                    }
                    Err(PageFailure::Page(error)) => out.missing.push(error),
                }
            }
        }
        return Ok(out);
    }
    let mut page = 2usize;
    loop {
        let mut set = tokio::task::JoinSet::new();
        for chunk_page in page..page + PAGE_BATCH {
            let client = client.clone();
            let base = base.to_owned();
            let slug = slug.to_owned();
            let token = token.to_owned();
            let calls = Arc::clone(&calls);
            set.spawn(async move {
                let result =
                    fetch_issue_page(&client, &base, &slug, &token, chunk_page, &calls).await;
                (chunk_page, result)
            });
        }
        let mut batches: Vec<(usize, Result<PageResponse, PageFailure>)> =
            Vec::with_capacity(PAGE_BATCH);
        while let Some(result) = set.join_next().await {
            let (chunk_page, result) =
                result.map_err(|error| PageFailure::Page(format!("issues page task: {error}")))?;
            batches.push((chunk_page, result));
        }
        batches.sort_by_key(|(chunk_page, _)| *chunk_page);
        let mut short = false;
        let mut failed = false;
        for (_, result) in batches {
            match result {
                Ok(response) => {
                    let done = response.batch.len() < PER_PAGE;
                    out.rows.extend(response.batch);
                    if done {
                        short = true;
                        break;
                    }
                }
                Err(PageFailure::Budget(error)) => {
                    return Err(PageFailure::Budget(error));
                }
                Err(PageFailure::Page(error)) => {
                    out.missing.push(error);
                    // Keep every other page fetched in this chunk, then stop walking: the
                    // failed page's length is unknown.
                    failed = true;
                }
            }
        }
        if short || failed {
            break;
        }
        page += PAGE_BATCH;
    }
    Ok(out)
}

/// The whole pull list: page 1 for its Link, then the rest in concurrent chunks. A page that
/// still fails after its retries is recorded in `missing` and the remaining pages are kept, the
/// same partial-sweep semantics as [`issue_rest`]. A page-1 failure still yields the issues that
/// were fetched (the snapshot is marked partial); an exhausted budget is the hard error.
async fn pulls_all(
    client: &reqwest::Client,
    base: &str,
    slug: &str,
    token: &str,
    calls: Arc<AtomicUsize>,
) -> Result<SweepRows, PageFailure> {
    let mut out = SweepRows::default();
    let first = match fetch_pull_page(client, base, slug, token, 1, &calls).await {
        Ok(response) => response,
        Err(PageFailure::Budget(error)) => return Err(PageFailure::Budget(error)),
        Err(PageFailure::Page(error)) => {
            out.missing.push(error);
            return Ok(out);
        }
    };
    let last = first.last;
    out.rows.extend(first.batch);
    if let Some(last) = last.filter(|last| *last >= 2) {
        for chunk in (2..=last).collect::<Vec<_>>().chunks(PAGE_BATCH) {
            let mut set = tokio::task::JoinSet::new();
            for &page in chunk {
                let client = client.clone();
                let base = base.to_owned();
                let slug = slug.to_owned();
                let token = token.to_owned();
                let calls = Arc::clone(&calls);
                set.spawn(async move {
                    let result = fetch_pull_page(&client, &base, &slug, &token, page, &calls).await;
                    (page, result)
                });
            }
            while let Some(result) = set.join_next().await {
                let (_, result) = result
                    .map_err(|error| PageFailure::Page(format!("pulls page task: {error}")))?;
                match result {
                    Ok(response) => out.rows.extend(response.batch),
                    Err(PageFailure::Budget(error)) => {
                        return Err(PageFailure::Budget(error));
                    }
                    Err(PageFailure::Page(error)) => out.missing.push(error),
                }
            }
        }
        return Ok(out);
    }
    // Without a `rel="last"` Link (a stub, a stripping proxy), probe page 2 alone so a
    // single-page repository stays at exactly two calls, then walk the remaining pages in
    // concurrent chunks until the first short page.
    let probe = match fetch_pull_page(client, base, slug, token, 2, &calls).await {
        Ok(response) => response,
        Err(PageFailure::Budget(error)) => return Err(PageFailure::Budget(error)),
        Err(PageFailure::Page(error)) => {
            out.missing.push(error);
            return Ok(out);
        }
    };
    let probe_done = probe.batch.len() < PER_PAGE;
    out.rows.extend(probe.batch);
    if probe_done {
        return Ok(out);
    }
    let mut page = 3usize;
    loop {
        let mut set = tokio::task::JoinSet::new();
        for chunk_page in page..page + PAGE_BATCH {
            let client = client.clone();
            let base = base.to_owned();
            let slug = slug.to_owned();
            let token = token.to_owned();
            let calls = Arc::clone(&calls);
            set.spawn(async move {
                let result =
                    fetch_pull_page(&client, &base, &slug, &token, chunk_page, &calls).await;
                (chunk_page, result)
            });
        }
        let mut batches: Vec<(usize, Result<PageResponse, PageFailure>)> =
            Vec::with_capacity(PAGE_BATCH);
        while let Some(result) = set.join_next().await {
            let (chunk_page, result) =
                result.map_err(|error| PageFailure::Page(format!("pulls page task: {error}")))?;
            batches.push((chunk_page, result));
        }
        batches.sort_by_key(|(chunk_page, _)| *chunk_page);
        let mut short = false;
        let mut failed = false;
        for (_, result) in batches {
            match result {
                Ok(response) => {
                    let done = response.batch.len() < PER_PAGE;
                    out.rows.extend(response.batch);
                    if done {
                        short = true;
                        break;
                    }
                }
                Err(PageFailure::Budget(error)) => {
                    return Err(PageFailure::Budget(error));
                }
                Err(PageFailure::Page(error)) => {
                    out.missing.push(error);
                    failed = true;
                }
            }
        }
        if short || failed {
            break;
        }
        page += PAGE_BATCH;
    }
    Ok(out)
}

async fn fetch_github(
    state: &AppState,
    scope: &Scope,
    previous: Option<&Cached>,
) -> Result<Cached, String> {
    let Some(client) = state.issues.client.as_ref() else {
        return Err("no HTTP client".to_owned());
    };
    let base = state.config.github_api_base.trim_end_matches('/');
    let calls = Arc::new(AtomicUsize::new(0));
    let token = scope.token.as_str();
    let slug = scope.slug.as_str();

    // The issues list, newest first. Page 1 alone carries the ETag fast path: an unchanged
    // registry is one request, and the pull sweep never starts (#1135).
    let mut issues: Vec<Value> = Vec::new();
    let previous_etag = previous.and_then(|cached| cached.etag.as_deref());
    let first_page = fetch_page(
        client,
        issue_url(base, slug, 1),
        token,
        "issues",
        1,
        previous_etag,
        &calls,
    )
    .await
    .map_err(PageFailure::into_message)?;
    if first_page.not_modified {
        let Some(previous) = previous else {
            return Err("github answered 304 with no cached snapshot".to_owned());
        };
        return Ok(Cached {
            last_attempt: Instant::now(),
            stale: false,
            ..previous.clone()
        });
    }
    let issue_last = first_page.last;
    let etag: Option<String> = first_page.etag;
    let first_count = first_page.batch.len();
    issues.extend(first_page.batch);

    // The remaining issue pages and the whole pull list are independent: fetching them
    // concurrently is what cuts the cold refresh from ~27 s to the slower of the two sweeps.
    // One shared budget keeps the total at MAX_CALLS; exceeding it is an error, never a short map.
    let (issue_rest, pulls) = tokio::join!(
        issue_rest(
            client,
            base,
            slug,
            token,
            issue_last,
            first_count == PER_PAGE,
            Arc::clone(&calls),
        ),
        pulls_all(client, base, slug, token, Arc::clone(&calls)),
    );
    let issue_rest = issue_rest.map_err(PageFailure::into_message)?;
    let pulls = pulls.map_err(PageFailure::into_message)?;
    issues.extend(issue_rest.rows);
    let mut missing = issue_rest.missing;
    missing.extend(pulls.missing);
    missing.sort();
    let pulls = pulls.rows;
    if issues.is_empty() {
        return Err("github returned no issues".to_owned());
    }

    // Every pull that names an issue, merged or open: the tree needs "in review" as much as
    // "merged", and an issue with no pull carries an empty list — never a claim it was not
    // delivered.
    let mut prs_by_issue: HashMap<u64, Vec<Value>> = HashMap::new();
    for pull in &pulls {
        let Some(number) = pull["number"].as_u64() else {
            continue;
        };
        let entry = json!({
            "number": number,
            "url": pull["html_url"].clone(),
            "state": pull["state"].clone(),
            "merged": pull["merged_at"].is_string(),
            "mergedAt": pull["merged_at"].clone(),
            "createdAt": pull["created_at"].clone(),
            "updatedAt": pull["updated_at"].clone(),
        });
        for issue_number in referenced_issues(pull) {
            prs_by_issue
                .entry(issue_number)
                .or_default()
                .push(entry.clone());
        }
    }
    for prs in prs_by_issue.values_mut() {
        prs.sort_by_key(|pr| pr["number"].as_u64().unwrap_or(0));
    }

    let mut rows: Vec<Value> = Vec::new();
    for issue in &issues {
        if issue.get("pull_request").is_some() {
            continue;
        }
        let Some(number) = issue["number"].as_u64() else {
            continue;
        };
        let labels: Vec<Value> = issue["labels"]
            .as_array()
            .map(|labels| {
                labels
                    .iter()
                    .filter_map(|label| {
                        let name = label["name"].as_str()?;
                        Some(json!({
                            "name": name,
                            "color": label["color"].as_str().unwrap_or(""),
                        }))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let (is_merged, merged_at) = match prs_by_issue.get(&number) {
            Some(prs) => {
                let merged = prs
                    .iter()
                    .find(|pr| pr["merged"].as_bool() == Some(true))
                    .map(|pr| pr["mergedAt"].clone())
                    .unwrap_or(Value::Null);
                (merged.is_string(), merged)
            }
            None => (false, Value::Null),
        };
        let prs = prs_by_issue.get(&number).cloned().unwrap_or_default();
        // SPEC_V2 §5.8 (D69): a unit row publishes its four typed artefacts, derived from the body
        // by the port of `scripts/ci/issue_contract.py::readiness_detail`. The body itself and its
        // author never enter the row; every published string passes the title's redaction.
        let is_unit = labels
            .iter()
            .any(|label| label["name"].as_str() == Some("unit"));
        let readiness = is_unit.then(|| {
            redact_detail(&crate::unit_readiness::detail(
                issue["body"].as_str().unwrap_or(""),
            ))
        });
        let mut row = json!({
            "number": number,
            "title": redact_title(issue["title"].as_str().unwrap_or("")),
            "state": issue["state"].clone(),
            "state_reason": issue["state_reason"].clone(),
            "url": issue["html_url"].clone(),
            "createdAt": issue["created_at"].clone(),
            "updatedAt": issue["updated_at"].clone(),
            "labels": labels,
            "merged": is_merged,
            "mergedAt": merged_at,
            "prs": prs,
        });
        if let Some(readiness) = readiness {
            row["readiness"] = readiness;
        }
        rows.push(row);
    }
    rows.sort_by_key(|row| std::cmp::Reverse(row["number"].as_u64().unwrap_or(0)));

    // A partial sweep drops the page-1 ETag: a conditional 304 next time would keep the same
    // gap forever instead of re-walking the pages that were missing.
    let etag = if missing.is_empty() { etag } else { None };
    Ok(Cached {
        rows: Arc::new(rows),
        etag,
        generated_at: Utc::now(),
        source: "github",
        stale: false,
        tenant: scope.tenant_slug.clone(),
        repo: scope.slug.clone(),
        missing,
        last_attempt: Instant::now(),
        from_copy: false,
    })
}

/// The issue numbers one pull claims: its lane branch, and its body's linking keywords.
fn referenced_issues(pull: &Value) -> Vec<u64> {
    let mut numbers: Vec<u64> = Vec::new();
    if let Some(reference) = pull["head"]["ref"].as_str()
        && let Some(captures) = BRANCH.captures(reference)
        && let Some(number) = captures.get(1).and_then(|m| m.as_str().parse().ok())
    {
        numbers.push(number);
    }
    if let Some(body) = pull["body"].as_str() {
        for captures in CLOSES.captures_iter(body) {
            if let Some(number) = captures.get(1).and_then(|m| m.as_str().parse().ok())
                && !numbers.contains(&number)
            {
                numbers.push(number);
            }
        }
    }
    numbers
}

/// The same redaction the title carries, applied to every string of a published readiness detail.
fn redact_detail(value: &Value) -> Value {
    match value {
        Value::String(text) => Value::String(redact_title(text)),
        Value::Array(items) => Value::Array(items.iter().map(redact_detail).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, item)| (key.clone(), redact_detail(item)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// The title redaction: the shared pack redactor, then the IPv6 rule the shell's `clean()` adds.
fn redact_title(title: &str) -> String {
    static IPV6: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"\b(?:[0-9a-fA-F]{1,4}:){2,}[0-9a-fA-F]{0,4}\b")
            .expect("the ipv6 pattern is a constant")
    });
    let text = conveyor_pack::snapshot::redact_text(title);
    IPV6.replace_all(&text, "[redacted-ip]").into_owned()
}

/// The open-PR queue body for one repository, refreshed at most once per [`TTL`].
///
/// The public registry body carries it (`design/data/issues.json`) and the signed-in
/// `/api/issues` returns the same shape: one GraphQL call per TTL, never per reader. A failed
/// refresh keeps the previous rows marked stale, or answers `error` — never an empty list that
/// reads as "no open PRs".
async fn queue_for_scope(state: &AppState, scope: &Scope) -> Value {
    let mut guard = state.issues.queue.lock().await;
    let fresh = guard
        .get(&scope.key)
        .filter(|cached| cached.last_attempt.elapsed() < TTL)
        .cloned();
    if let Some(cached) = fresh {
        return cached.body();
    }
    let previous = guard.get(&scope.key).cloned();
    let fresh = match refresh_queue(state, scope, previous.as_ref()).await {
        Ok(cached) => cached,
        Err(error) => {
            tracing::warn!(repo = %scope.slug, %error, "the open-PR queue could not be refreshed");
            match previous {
                Some(mut stale) => {
                    stale.stale = true;
                    stale.last_attempt = Instant::now();
                    stale
                }
                None => QueueCached {
                    rows: Arc::new(Vec::new()),
                    claims: Arc::new(Vec::new()),
                    generated_at: Utc::now(),
                    stale: true,
                    error: Some(error),
                    last_attempt: Instant::now(),
                    built: Instant::now(),
                },
            }
        }
    };
    let body = fresh.body();
    guard.insert(scope.key.clone(), fresh);
    body
}

async fn refresh_queue(
    state: &AppState,
    scope: &Scope,
    _previous: Option<&QueueCached>,
) -> Result<QueueCached, String> {
    let token = scope.token.trim();
    if token.is_empty() {
        return Err("no read token".to_owned());
    }
    let client = state
        .issues
        .client
        .as_ref()
        .ok_or_else(|| "no HTTP client".to_owned())?;
    let base = state.config.github_api_base.trim_end_matches('/');
    let (owner, name) = scope
        .slug
        .split_once('/')
        .ok_or_else(|| format!("repository {:?} is not owner/name", scope.slug))?;
    let response = client
        .post(format!("{base}/graphql"))
        .bearer_auth(token)
        .header(header::ACCEPT, "application/vnd.github+json")
        .header(header::USER_AGENT, "conveyor")
        .json(&json!({
            "query": QUEUE_QUERY,
            "variables": { "owner": owner, "name": name },
        }))
        .send()
        .await
        .map_err(|error| format!("queue: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("queue: {}", response.status()));
    }
    let payload: Value = response
        .json()
        .await
        .map_err(|error| format!("queue: {error}"))?;
    if let Some(errors) = payload.get("errors") {
        return Err(format!("queue: {errors}"));
    }
    let nodes = payload["data"]["repository"]["pullRequests"]["nodes"]
        .as_array()
        .ok_or_else(|| "queue: no pull nodes".to_owned())?;
    let mut rows = Vec::with_capacity(nodes.len());
    let mut open_heads: Vec<String> = Vec::with_capacity(nodes.len());
    for node in nodes {
        if let Some(head) = node["headRefName"].as_str() {
            open_heads.push(head.to_owned());
        }
        let issues: Vec<Value> = node["closingIssuesReferences"]["nodes"]
            .as_array()
            .map(|nodes| {
                nodes
                    .iter()
                    .filter_map(|issue| issue["number"].as_u64())
                    .map(|number| json!({ "number": number }))
                    .collect()
            })
            .unwrap_or_default();
        rows.push(json!({
            "number": node["number"].clone(),
            "title": redact_title(node["title"].as_str().unwrap_or("")),
            "url": node["url"].clone(),
            "state": node["state"].clone(),
            "isDraft": node["isDraft"].clone(),
            "mergeStateStatus": node["mergeStateStatus"].clone(),
            "mergeable": node["mergeable"].clone(),
            "armed": node["autoMergeRequest"].is_object(),
            "checks": node["statusCheckRollup"]["state"].clone(),
            "head": node["headRefName"].clone(),
            "createdAt": node["createdAt"].clone(),
            "updatedAt": node["updatedAt"].clone(),
            "issues": issues,
        }));
    }
    // A pushed issue branch with no open pull is a claim, not a queue row; it is shown so a
    // session's claim is visible and an abandoned one can be reaped.
    let mut claims = Vec::new();
    for reference in payload["data"]["repository"]["refs"]["nodes"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        let Some(name) = reference["name"].as_str() else {
            continue;
        };
        if open_heads.iter().any(|head| head == name) {
            continue;
        }
        let issue = BRANCH
            .captures(name)
            .and_then(|captures| captures.get(1))
            .and_then(|number| number.as_str().parse::<u64>().ok());
        claims.push(json!({
            "branch": name,
            "issue": issue,
            "at": reference["target"]["committedDate"].clone(),
        }));
    }
    // #1110 P3: a `status:claimed` issue with no branch and no open pull is still a claim —
    // today it is invisible in every queue view. It is read from this repository's registry cache;
    // the lock is taken here, after the registry's own lock was released by `registry_for_scope()`.
    {
        let cached = state.issues.inner.lock().await.get(&scope.key).cloned();
        if let Some(cached) = cached {
            let mut linked: Vec<u64> = claims
                .iter()
                .filter_map(|claim| claim["issue"].as_u64())
                .collect();
            for row in &rows {
                for issue in row["issues"]
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or_default()
                {
                    if let Some(number) = issue["number"].as_u64() {
                        linked.push(number);
                    }
                }
            }
            for issue in cached.rows.iter() {
                if !issue["state"]
                    .as_str()
                    .is_some_and(|state| state.eq_ignore_ascii_case("open"))
                {
                    continue;
                }
                let Some(number) = issue["number"].as_u64() else {
                    continue;
                };
                if linked.contains(&number) {
                    continue;
                }
                let claimed = issue["labels"].as_array().is_some_and(|labels| {
                    labels
                        .iter()
                        .any(|label| label["name"].as_str() == Some("status:claimed"))
                });
                if !claimed {
                    continue;
                }
                claims.push(json!({
                    "branch": Value::Null,
                    "issue": number,
                    "at": issue["updatedAt"].clone(),
                    "state": "claimed, no branch",
                }));
            }
        }
    }
    claims.sort_by(|a, b| b["at"].as_str().cmp(&a["at"].as_str()));
    Ok(QueueCached {
        rows: Arc::new(rows),
        claims: Arc::new(claims),
        generated_at: Utc::now(),
        stale: false,
        error: None,
        last_attempt: Instant::now(),
        built: Instant::now(),
    })
}

/// `?project_id=<uuid>` — select the repository linked to that project instead of the tenant
/// default.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct IssuesQuery {
    /// Project whose linked repository supplies the registry; absent uses the tenant default.
    #[serde(default)]
    pub project_id: Option<Uuid>,
}

/// The live registry, signed in.
#[utoipa::path(
    get,
    path = "/api/issues",
    tag = "issues",
    params(
        ("project_id" = Option<Uuid>, Query, description = "Project whose linked repository is read; absent uses the tenant's default repository")
    ),
    responses(
        (status = 200, description = "The live issue registry: rows, provenance, `stale` and its age"),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 503, description = "The tenant has no usable repository binding", body = crate::error::ProblemDetail)
    )
)]
pub async fn issues(
    State(state): State<AppState>,
    caller: Caller,
    Query(query): Query<IssuesQuery>,
) -> Result<Json<Value>, ApiError> {
    let scope = match resolve_scope(
        &state,
        caller.tenant,
        &caller.tenant_slug,
        query.project_id,
        None,
    )
    .await
    {
        Ok(Some(scope)) => scope,
        Ok(None) => {
            return Err(scope_error_to_api(
                ScopeError::NoRepository,
                &caller.tenant_slug,
            ));
        }
        Err(error) => return Err(scope_error_to_api(error, &caller.tenant_slug)),
    };
    match registry_for_scope(&state, &scope).await {
        Ok((body, _, _)) => Ok(Json(body)),
        Err(RegistryError::NotLoaded) => {
            tracing::warn!(
                repo = %scope.slug,
                "the issue registry has not been loaded yet"
            );
            Err(ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "issue-registry-not-loaded",
                "the issue list is not loaded yet; retry shortly",
            )
            .with_retry_after(RETRY_AFTER_SECS))
        }
        Err(RegistryError::Database) => {
            tracing::warn!(repo = %scope.slug, "the stored issue registry copy could not be read");
            Err(ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "issue-registry-unavailable",
                "the issue list is temporarily unavailable; retry shortly",
            )
            .with_retry_after(RETRY_AFTER_SECS))
        }
    }
}

#[cfg(test)]
mod tests;
