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
//!   is configured, and otherwise from the committed file marked stale.
//!
//! Failure is explicit, never invented. Every issue row carries `prs` — the pull requests that
//! name it, with their state and merge fact; an issue with no linked PR carries an empty list,
//! never a claim that it was not delivered.
//!
//! A refresh that cannot finish is an **error**: the sweep counts its pages, and a budget that
//! runs out while the last page was full refuses (`issue-registry-unavailable`) rather than
//! serving a silently short map (#1045).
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
//! snapshot marked `stale: true`, or the committed-file fallback when there is none — instead
//! of waiting on GitHub. The cache lock is held only for the map read/write, never across a
//! refresh. A reader that already has a previous snapshot waits up to [`REFRESH_WAIT`] for the
//! refresh; a slower sweep is served the previous snapshot marked stale while the refresh
//! finishes in the background and stores the fresh snapshot for the next reader. A cold reader
//! (no previous snapshot) waits for the whole sweep and reports failure explicitly. The whole
//! GitHub sweep is bounded by [`REFRESH_TIMEOUT`]: a sweep that exceeds it is a failed refresh
//! (the previous snapshot stays served marked stale and the [`TTL`] back-off applies).

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant, SystemTime};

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
/// it is served that snapshot marked stale (stale-while-revalidate). The refresh keeps running
/// in the background and stores its result for the next reader. A cold reader (no previous
/// snapshot) waits for the whole sweep and reports a failure explicitly.
pub const REFRESH_WAIT: Duration = Duration::from_secs(15);

/// One page of GitHub's list endpoints.
const PER_PAGE: usize = 100;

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
#[derive(Default)]
pub struct IssuesCache {
    inner: Mutex<HashMap<ScopeKey, Cached>>,
    /// Scopes with a refresh in flight — the single-flight gate. A `std::sync::Mutex` (never
    /// held across an await) so the RAII [`RefreshSlot`] guard can release the claim on every
    /// exit path, including a cancelled request future.
    refreshing: std::sync::Mutex<HashSet<ScopeKey>>,
    /// The signed-in open-PR queue per repository; fetched on demand, never by the public route.
    queue: Mutex<HashMap<ScopeKey, QueueCached>>,
    client: Option<reqwest::Client>,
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
        }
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
    /// GitHub's page-1 ETag; `None` for the committed-file fallback.
    etag: Option<String>,
    generated_at: DateTime<Utc>,
    /// `"github"` or `"file"`.
    source: &'static str,
    stale: bool,
    /// The tenant slug the snapshot was read for (provenance).
    tenant: String,
    /// The repository slug `owner/name` the snapshot was read from (`""` for a file fallback).
    repo: String,
    /// An explicit diagnostic carried by the fallback (for example an ambiguous public binding),
    /// surfaced in the payload instead of silently swallowed.
    warning: Option<String>,
    /// When GitHub was last consulted. Gates the TTL independently of `built`: a failed refresh
    /// backs off for one TTL without resetting the snapshot's age.
    last_attempt: Instant,
    built: Instant,
    /// The committed file's mtime, when this snapshot came from it.
    file_mtime: Option<SystemTime>,
}

impl Cached {
    fn age_seconds(&self) -> u64 {
        match self.file_mtime {
            Some(mtime) => SystemTime::now()
                .duration_since(mtime)
                .map(|age| age.as_secs())
                .unwrap_or(0),
            None => self.built.elapsed().as_secs(),
        }
    }

    fn body(&self) -> Value {
        let source = if self.source == "github" {
            format!("github:{}", self.repo)
        } else {
            "committed-file".to_owned()
        };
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
        });
        if let Some(warning) = &self.warning {
            body["warning"] = Value::String(warning.clone());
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

/// The registry body, its `stale` flag and its age in seconds — public design door.
///
/// The public tenant's registered repository supplies it when configured; `CONVEYOR_PUBLIC_REPOSITORY`
/// names the repository explicitly when the tenant has more than one. An ambiguous binding is
/// logged and surfaced as a payload `warning`, and an unregistered or unresolvable public tenant
/// falls back to the committed file marked stale (never another tenant's repository).
pub async fn registry(state: &AppState) -> (Value, bool, u64) {
    let slug = state.config.public_tenant.clone().unwrap_or_default();
    let scope: Option<Scope> = match store::tenants::id_by_slug(&state.pool, &slug).await {
        Ok(Some(tenant)) => {
            match resolve_scope(
                state,
                tenant,
                &slug,
                None,
                state.config.public_repository.as_deref(),
            )
            .await
            {
                Ok(scope) => scope,
                Err(error) => {
                    let warning = match &error {
                        ScopeError::Ambiguous { count } => format!(
                            "issue-registry-repository-ambiguous: tenant {slug} has {count} \
                             registered repositories; set CONVEYOR_PUBLIC_REPOSITORY to name one"
                        ),
                        // Public and unauthenticated: a stable generic code, never the raw
                        // store/credential detail (that stays in the server log below).
                        _ => format!(
                            "issue-registry-repository-unresolved: tenant {slug}; \
                             repository binding could not be resolved"
                        ),
                    };
                    tracing::warn!(
                        tenant = %slug,
                        reason = %error.reason(),
                        "the public issue registry could not resolve its repository binding"
                    );
                    let mut cached = file_cached(state, &slug);
                    cached.warning = Some(warning);
                    return (cached.body(), true, cached.age_seconds());
                }
            }
        }
        Ok(None) => None,
        Err(error) => {
            tracing::warn!(%error, "the public issue registry could not read its tenant");
            None
        }
    };
    let Some(scope) = scope else {
        let cached = file_cached(state, &slug);
        return (cached.body(), true, cached.age_seconds());
    };
    match registry_for_scope(state, &scope).await {
        Ok(out) => out,
        Err(error) => {
            tracing::warn!(repo = %scope.slug, %error, "the public issue registry could not be refreshed");
            let cached = file_cached(state, &slug);
            (cached.body(), true, cached.age_seconds())
        }
    }
}

/// One repository's registry, its `stale` flag and its age in seconds.
///
/// The snapshot is resolved through [`snapshot_for_scope`], whose single-flight gate refreshes
/// at most once per scope while concurrent readers answer immediately from the previous snapshot
/// or the committed-file fallback. The registry cache lock is never held across the GitHub
/// sweep.
async fn registry_for_scope(state: &AppState, scope: &Scope) -> Result<(Value, bool, u64), String> {
    let cache = Arc::clone(&state.issues);
    let key = scope.key.clone();
    let refresh_state = state.clone();
    let refresh_scope = scope.clone();
    let cached = snapshot_for_scope(&cache, &key, move |previous| async move {
        refresh(&refresh_state, &refresh_scope, previous).await
    })
    .await?;
    // The queue is read after the registry lock is released: the queue has its own cache and
    // its own GitHub call, and holding the registry lock across it would serialise both (#1110).
    let mut body = cached.body();
    let stale = cached.stale;
    let age = cached.age_seconds();
    body["queue"] = queue_for_scope(state, scope).await;
    Ok((body, stale, age))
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
/// every other caller returns immediately: the previous snapshot marked `stale: true`, or the
/// error when no snapshot exists yet (the public route then falls back to the committed file).
/// A reader with a previous snapshot waits at most [`REFRESH_WAIT`] for the refresh; if it has
/// not finished by then the reader is served the previous snapshot marked stale and the refresh
/// continues in the background, storing its result for the next reader. A cold reader (no
/// previous snapshot) waits for the full sweep and fails closed on an error or timeout. The
/// refresh slot is released on completion, failure, timeout and cancellation, so a slow GitHub
/// sweep cannot wedge the scope.
async fn snapshot_for_scope<F, Fut>(
    cache: &Arc<IssuesCache>,
    key: &ScopeKey,
    refresh: F,
) -> Result<Cached, String>
where
    F: FnOnce(Option<Cached>) -> Fut + Send + 'static,
    Fut: Future<Output = Result<Cached, String>> + Send + 'static,
{
    snapshot_for_scope_with_wait(cache, key, REFRESH_WAIT, refresh).await
}

/// [`snapshot_for_scope`] with an explicit stale-while-revalidate wait (unit-testable without
/// waiting [`REFRESH_WAIT`]).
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

    let Some(slot) = try_claim_refresh(cache, key) else {
        // Another caller is refreshing this scope: never wait on GitHub and never fan out.
        let previous = cache.inner.lock().await.get(key).cloned();
        return match previous {
            Some(mut previous) => {
                previous.stale = true;
                Ok(previous)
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

    match previous {
        Some(previous) => {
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
            match tokio::time::timeout(wait, handle).await {
                Ok(joined) => joined
                    .map_err(|error| format!("issue registry refresh task failed: {error}"))?,
                Err(_) => {
                    // Dropping the JoinHandle detaches the task; it keeps the refresh slot and
                    // stores the fresh snapshot for the next reader.
                    let mut stale = previous;
                    stale.stale = true;
                    Ok(stale)
                }
            }
        }
        None => {
            // Cold cache: there is no snapshot to serve, so wait for the whole sweep and fail
            // closed when it fails (the signed-in route answers 502; the public route falls back
            // to the committed file).
            let result = refresh(None).await;
            match result {
                Ok(refreshed) => {
                    cache
                        .inner
                        .lock()
                        .await
                        .insert(key.clone(), refreshed.clone());
                    drop(slot);
                    Ok(refreshed)
                }
                Err(error) => {
                    drop(slot);
                    Err(error)
                }
            }
        }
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
    settle_refresh(&scope.slug, previous.as_ref(), fetched)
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
            cached.built = Instant::now();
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

async fn fetch_issue_page(
    client: &reqwest::Client,
    base: &str,
    slug: &str,
    token: &str,
    page: usize,
    calls: &AtomicUsize,
) -> Result<(Vec<Value>, Option<usize>), String> {
    if calls.fetch_add(1, Ordering::Relaxed) >= MAX_CALLS {
        return Err(format!("issues truncated at {MAX_CALLS} calls"));
    }
    let response = client
        .get(issue_url(base, slug, page))
        .bearer_auth(token)
        .header(header::ACCEPT, "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header(header::USER_AGENT, "conveyor")
        .send()
        .await
        .map_err(|error| format!("issues page {page}: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("issues page {page}: {}", response.status()));
    }
    let last = last_page(response.headers().get(header::LINK));
    let batch = response
        .json()
        .await
        .map_err(|error| format!("issues page {page}: {error}"))?;
    Ok((batch, last))
}

async fn fetch_pull_page(
    client: &reqwest::Client,
    base: &str,
    slug: &str,
    token: &str,
    page: usize,
    calls: &AtomicUsize,
) -> Result<(Vec<Value>, Option<usize>), String> {
    if calls.fetch_add(1, Ordering::Relaxed) >= MAX_CALLS {
        return Err(format!("pulls truncated at {MAX_CALLS} calls"));
    }
    let response = client
        .get(pull_url(base, slug, page))
        .bearer_auth(token)
        .header(header::ACCEPT, "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header(header::USER_AGENT, "conveyor")
        .send()
        .await
        .map_err(|error| format!("pulls page {page}: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("pulls page {page}: {}", response.status()));
    }
    let last = last_page(response.headers().get(header::LINK));
    let batch = response
        .json()
        .await
        .map_err(|error| format!("pulls page {page}: {error}"))?;
    Ok((batch, last))
}

/// The issue pages after the ETag page. When GitHub names the last page, exactly those pages are
/// fetched in concurrent chunks; without a `rel="last"` Link (the live `/issues` list names only
/// `rel="next"`; a stub or stripping proxy drops the header) fixed chunks of `PAGE_BATCH` pages
/// are fetched concurrently and the walk stops at the first short page, discarding any pages
/// fetched past the end in the same chunk. Both paths stay inside the shared `MAX_CALLS` budget.
async fn issue_rest(
    client: &reqwest::Client,
    base: &str,
    slug: &str,
    token: &str,
    last: Option<usize>,
    first_full: bool,
    calls: Arc<AtomicUsize>,
) -> Result<Vec<Value>, String> {
    if !first_full {
        return Ok(Vec::new());
    }
    let mut out: Vec<Value> = Vec::new();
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
                    fetch_issue_page(&client, &base, &slug, &token, page, &calls).await
                });
            }
            while let Some(result) = set.join_next().await {
                let (batch, _) = result.map_err(|error| format!("issues page: {error}"))??;
                out.extend(batch);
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
        let mut batches: Vec<(usize, Vec<Value>)> = Vec::with_capacity(PAGE_BATCH);
        while let Some(result) = set.join_next().await {
            let (chunk_page, result) = result.map_err(|error| format!("issues page: {error}"))?;
            let (batch, _) = result?;
            batches.push((chunk_page, batch));
        }
        batches.sort_by_key(|(chunk_page, _)| *chunk_page);
        let mut short = false;
        for (_, batch) in batches {
            let done = batch.len() < PER_PAGE;
            out.extend(batch);
            if done {
                short = true;
                break;
            }
        }
        if short {
            break;
        }
        page += PAGE_BATCH;
    }
    Ok(out)
}

/// The whole pull list: page 1 for its Link, then the rest in concurrent chunks.
async fn pulls_all(
    client: &reqwest::Client,
    base: &str,
    slug: &str,
    token: &str,
    calls: Arc<AtomicUsize>,
) -> Result<Vec<Value>, String> {
    let (first, last) = fetch_pull_page(client, base, slug, token, 1, &calls).await?;
    let mut out: Vec<Value> = first;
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
                    fetch_pull_page(&client, &base, &slug, &token, page, &calls).await
                });
            }
            while let Some(result) = set.join_next().await {
                let (batch, _) = result.map_err(|error| format!("pulls page: {error}"))??;
                out.extend(batch);
            }
        }
        return Ok(out);
    }
    // Without a `rel="last"` Link (a stub, a stripping proxy), probe page 2 alone so a
    // single-page repository stays at exactly two calls, then walk the remaining pages in
    // concurrent chunks until the first short page.
    let (probe, _) = fetch_pull_page(client, base, slug, token, 2, &calls).await?;
    let probe_done = probe.len() < PER_PAGE;
    out.extend(probe);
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
        let mut batches: Vec<(usize, Vec<Value>)> = Vec::with_capacity(PAGE_BATCH);
        while let Some(result) = set.join_next().await {
            let (chunk_page, result) = result.map_err(|error| format!("pulls page: {error}"))?;
            let (batch, _) = result?;
            batches.push((chunk_page, batch));
        }
        batches.sort_by_key(|(chunk_page, _)| *chunk_page);
        let mut short = false;
        for (_, batch) in batches {
            let done = batch.len() < PER_PAGE;
            out.extend(batch);
            if done {
                short = true;
                break;
            }
        }
        if short {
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
    let url = issue_url(base, slug, 1);
    let mut request = client
        .get(url)
        .bearer_auth(token)
        .header(header::ACCEPT, "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header(header::USER_AGENT, "conveyor");
    if let Some(previous_etag) = previous.and_then(|cached| cached.etag.as_deref()) {
        request = request.header(header::IF_NONE_MATCH, previous_etag);
    }
    let response = request
        .send()
        .await
        .map_err(|error| format!("issues page 1: {error}"))?;
    calls.fetch_add(1, Ordering::Relaxed);
    if response.status() == StatusCode::NOT_MODIFIED {
        let Some(previous) = previous else {
            return Err("github answered 304 with no cached snapshot".to_owned());
        };
        return Ok(Cached {
            built: Instant::now(),
            last_attempt: Instant::now(),
            stale: false,
            ..previous.clone()
        });
    }
    if !response.status().is_success() {
        return Err(format!("issues page 1: {}", response.status()));
    }
    let issue_last = last_page(response.headers().get(header::LINK));
    let etag: Option<String> = response
        .headers()
        .get(header::ETAG)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let first: Vec<Value> = response
        .json()
        .await
        .map_err(|error| format!("issues page 1: {error}"))?;
    let first_count = first.len();
    issues.extend(first);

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
    issues.extend(issue_rest?);
    let pulls = pulls?;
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

    Ok(Cached {
        rows: Arc::new(rows),
        etag,
        generated_at: Utc::now(),
        source: "github",
        stale: false,
        tenant: scope.tenant_slug.clone(),
        repo: scope.slug.clone(),
        warning: None,
        built: Instant::now(),
        last_attempt: Instant::now(),
        file_mtime: None,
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

/// The committed registry beside the pack, stamped `file` and `stale` with its age.
fn file_cached(state: &AppState, tenant_slug: &str) -> Cached {
    let path = committed_path(state);
    let (rows, generated_at) = match path
        .as_ref()
        .and_then(|path| std::fs::read_to_string(path).ok())
    {
        Some(text) => match serde_json::from_str::<Value>(&text) {
            Ok(value) => {
                let issues = value["issues"].as_array().cloned().unwrap_or_default();
                (issues, Utc::now())
            }
            Err(_) => (Vec::new(), Utc::now()),
        },
        None => (Vec::new(), Utc::now()),
    };
    let file_mtime = path
        .as_ref()
        .and_then(|path| std::fs::metadata(path).ok())
        .and_then(|metadata| metadata.modified().ok());
    Cached {
        rows: Arc::new(rows),
        etag: None,
        generated_at,
        source: "file",
        stale: true,
        tenant: tenant_slug.to_owned(),
        repo: String::new(),
        warning: None,
        built: Instant::now(),
        last_attempt: Instant::now(),
        file_mtime,
    }
}

/// The committed issue registry file: the git-synced design-pack root wins over the image root.
///
/// The live pack root (`CONVEYOR_DESIGN_PACK_ROOT`, e.g. `/pack/current/docs`) carries the
/// git-synced pack and is preferred when it carries `design/data/issues.json`; the image site
/// root (`CONVEYOR_WEB_ROOT`, else `/srv/site`) answers only when the design-pack root is unset
/// or the file is absent there.
pub(crate) fn committed_path(state: &AppState) -> Option<std::path::PathBuf> {
    let relative = std::path::Path::new("design/data/issues.json");
    let live = state
        .config
        .design_pack_root
        .as_deref()
        .map(std::path::PathBuf::from)
        .or_else(crate::web::design_pack_root)
        .map(|root| root.join(relative))
        .filter(|path| path.is_file());
    live.or_else(|| {
        state
            .config
            .web_root
            .as_deref()
            .map(std::path::PathBuf::from)
            .or_else(crate::web::web_root)
            .map(|root| root.join(relative))
            .filter(|path| path.is_file())
    })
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
        Err(error) => {
            tracing::warn!(repo = %scope.slug, %error, "the issue registry could not be refreshed");
            Err(ApiError::new(
                StatusCode::BAD_GATEWAY,
                "issue-registry-unavailable",
                format!(
                    "the issue registry for {} could not be refreshed: {error}",
                    scope.slug
                ),
            ))
        }
    }
}

#[cfg(test)]
mod tests;
