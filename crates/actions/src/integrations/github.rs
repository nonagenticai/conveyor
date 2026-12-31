#![forbid(unsafe_code)]
//! The GitHub transport behind `publish.design` — Git Data API and one Pull Request.
//!
//! The conveyor does not clone, check out or push with git. A publish is a small, explicit
//! sequence of API calls:
//!
//! ```text
//! GET  /repos/{o}/{r}/git/ref/heads/{branch}      the base commit
//! GET  /repos/{o}/{r}/git/commits/{commit}        its tree
//! GET  /repos/{o}/{r}/git/trees/{tree}?recursive  every current blob (path → sha)
//! POST /repos/{o}/{r}/git/blobs                   only the changed files
//! POST /repos/{o}/{r}/git/trees                   base_tree + changes (sha:null deletes)
//! POST /repos/{o}/{r}/git/commits                 one commit
//! POST /repos/{o}/{r}/git/refs                    the publish branch
//! POST /repos/{o}/{r}/pulls                       the review PR
//! ```
//!
//! **Never merges.** The PR is the human gate; the transport has no merge call.
//!
//! **The token is write-only.** It arrives from a sealed `secret`, is held in this struct, and is
//! never returned, logged or put in an error. [`Debug`] is hand-written to redact it.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use chrono::{DateTime, Utc};
use reqwest::{Client, Method, Response, StatusCode};
use serde_json::{Value, json};
use sha1::{Digest as _, Sha1};
use tokio::sync::Mutex;

use crate::integrations::github_app::{GitHubApp, GitHubCredential, parse_credential};

/// The public API root. Tests point this at a local stub.
pub const DEFAULT_API: &str = "https://api.github.com";

/// The per-call timeout. A blob upload is small; a hung GitHub must not hold a job for minutes.
pub const DEFAULT_TIMEOUT_MS: u64 = 60_000;

/// The GitHub pull-request list page size (`per_page`) and the page cap for one read
/// (conveyor#4557): 50 pages covers 5,000 PRs, more than the 2,188 PRs measured on
/// nonagenticai/conveyor on 2026-12-29, so a PR beyond the first page is reached while the loop
/// stays bounded.
const PULL_REQUEST_PAGE_SIZE: usize = 100;
const PULL_REQUEST_MAX_PAGES: usize = 50;

/// The API base from `CONVEYOR_GITHUB_API_BASE` (tests) or the public API.
fn api_base_from_env() -> String {
    std::env::var("CONVEYOR_GITHUB_API_BASE")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_API.to_owned())
}

/// Normalise and validate an API base.
fn normalize_api(api: &str) -> Result<String, GitHubError> {
    let api = api.trim().trim_end_matches('/').to_owned();
    if !(api.starts_with("http://") || api.starts_with("https://")) {
        return Err(GitHubError::Unavailable);
    }
    Ok(api)
}

/// A repository the caller named by URL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepoRef {
    /// The owner (user or organisation).
    pub owner: String,
    /// The repository name.
    pub name: String,
}

impl RepoRef {
    /// Parse `https://github.com/<owner>/<repo>[.git]`, `http://…` or `git@github.com:<owner>/<repo>.git`.
    pub fn parse(url: &str) -> Option<Self> {
        let trimmed = url.trim().trim_end_matches('/');
        let path = trimmed
            .strip_prefix("https://github.com/")
            .or_else(|| trimmed.strip_prefix("http://github.com/"))
            .or_else(|| trimmed.strip_prefix("git@github.com:"))?;
        let path = path.strip_suffix(".git").unwrap_or(path);
        Self::parse_slug(path)
    }

    /// Parse `owner/name` — the development project's `repo` field (#1480). The segments are the
    /// same ones [`Self::parse`] extracts from a URL, so both entries share one validator.
    pub fn parse_slug(slug: &str) -> Option<Self> {
        let trimmed = slug.trim().trim_end_matches('/');
        let mut parts = trimmed.split('/');
        let owner = parts.next()?;
        let name = parts.next()?;
        if !valid_segment(owner) || !valid_segment(name) || parts.next().is_some() {
            return None;
        }
        Some(Self {
            owner: owner.to_owned(),
            name: name.to_owned(),
        })
    }

    /// `owner/name`.
    pub fn slug(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }
}

/// A GitHub owner or repository segment: non-empty, not a dot segment, and limited to the
/// characters GitHub allows. The value becomes part of the API path, so a `..` or a slash must
/// never reach it.
fn valid_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment != "."
        && segment != ".."
        && segment
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
}

/// One Actions run, as the closure receipt reads it (#1480).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunInfo {
    /// `queued | in_progress | completed | …`.
    pub status: String,
    /// `success | failure | cancelled | skipped | …`; `None` until the run completes.
    pub conclusion: Option<String>,
    /// The commit the run executed.
    pub head_sha: String,
}

/// One blob in the base tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeEntry {
    /// Path inside the repository.
    pub path: String,
    /// The git blob SHA-1.
    pub sha: String,
}

/// One change in the new tree. `sha: None` deletes the path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeChange {
    /// Path inside the repository.
    pub path: String,
    /// The new blob SHA, or `None` to delete.
    pub sha: Option<String>,
}

/// The PR the publish opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pull {
    /// The PR number.
    pub number: u64,
    /// Its browser URL.
    pub html_url: String,
}

/// One open pull request, as the publish adoption check reads it (#1158).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PullSummary {
    /// The PR number.
    pub number: u64,
    /// Its browser URL.
    pub html_url: String,
    /// The body; the publish's snapshot sha is carried there.
    #[serde(default)]
    pub body: Option<String>,
    /// The head ref, so an adopted PR still reports its branch.
    #[serde(default)]
    pub head: PullHead,
    /// The base ref, so an adopted PR is only adopted for the same base branch.
    #[serde(default)]
    pub base: PullHead,
}

/// The `head` or `base` block of a pull request.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PullHead {
    /// The branch name.
    #[serde(rename = "ref", default)]
    pub ref_name: String,
    /// The head commit the PR's checks run on.
    #[serde(default)]
    pub sha: String,
    /// The `owner:branch` label GitHub carries for the same-repo owner check.
    #[serde(default)]
    pub label: String,
}

/// One pull request as `get_pull` reads it: the state B07 verifies before reporting a publish.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PullStatus {
    /// The PR number.
    pub number: u64,
    /// `open` or `closed`.
    pub state: String,
    /// Whether it has been merged.
    #[serde(default)]
    pub merged: bool,
    /// GitHub's merge commit SHA; `null` until the PR is merged. B07's verification is pinned to
    /// this commit — never the branch head or the PR head.
    #[serde(default)]
    pub merge_commit_sha: Option<String>,
    /// GitHub's mergeability verdict; `null` while it is still being computed.
    #[serde(default)]
    pub mergeable: Option<bool>,
    /// The head branch and its SHA.
    #[serde(default)]
    pub head: PullHead,
    /// The base branch the PR targets.
    #[serde(default)]
    pub base: PullHead,
    /// Its browser URL.
    pub html_url: String,
}

/// What a pull request changes, read whole at one head (#4607).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullChange {
    /// The head commit the file list belongs to.
    pub head_sha: String,
    /// The head branch.
    pub head_ref: String,
    /// The base branch.
    pub base_ref: String,
    /// Every changed path; a renamed file counts under its old and its new name.
    pub paths: Vec<String>,
}

/// The pull-request members [`PullChange`] is bound to.
#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
struct PullIdentity {
    head: PullHead,
    base: PullHead,
    changed_files: usize,
}

/// Which repository GitHub means by a name (#4607). A rename changes the name and keeps the id.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct RepositoryIdentity {
    /// GitHub's own id.
    pub id: u64,
    /// The current `owner/name`.
    pub full_name: String,
    /// The branch GitHub merges into by default.
    #[serde(default)]
    pub default_branch: Option<String>,
}

/// One pull request in any state, as the blog claim check reads it (B02, #1714).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullSearchRow {
    /// The PR number.
    pub number: u64,
    /// `open` or `closed` (a merged PR is `closed`).
    pub state: String,
    /// The title.
    pub title: String,
    /// The head branch name.
    pub head_ref: String,
    /// The body, when GitHub carries one.
    pub body: Option<String>,
}

/// One commit message from the commits search (B02, #1714).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitMessage {
    /// The commit SHA.
    pub sha: String,
    /// The full commit message.
    pub message: String,
}

/// One file's bytes at a pinned reference (`GET /repos/{o}/{r}/contents/{path}?ref=`).
///
/// The read-only counterpart of [`GitHub::create_blob`]: it never writes and it never resolves a
/// moving branch for its caller. `sha` is the git blob SHA-1 the tree entry carries, so a dossier
/// can name the exact bytes it was produced from. Added for `research.repo_read` (B03, #1715).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileAt {
    /// The path GitHub reported (normalised if the caller's spelling differed).
    pub path: String,
    /// The git blob SHA-1.
    pub sha: String,
    /// The decoded bytes.
    pub content: Vec<u8>,
}

/// A pull request's state, for `research.artifact_lookup` (B03, #1715).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullState {
    /// The PR number.
    pub number: u64,
    /// `open` or `closed`.
    pub state: String,
    /// Whether the PR was merged (`merged`, or a non-null `merged_at`).
    pub merged: bool,
    /// When it was merged, as GitHub's ISO-8601 string; `None` while unmerged.
    pub merged_at: Option<String>,
    /// The merge commit when merged, else the head commit.
    pub sha: String,
}

/// One check run on a commit.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct CheckRun {
    /// The check's name.
    pub name: String,
    /// `queued`, `in_progress` or `completed`.
    pub status: String,
    /// `success`, `failure`, `neutral`, … — `null` until the run completes.
    #[serde(default)]
    pub conclusion: Option<String>,
}

/// The `{total_count, check_runs}` page `GET /commits/{sha}/check-runs` returns.
///
/// `check_runs` is **not** defaulted: a body without it is a protocol error, so a caller cannot
/// read an unreadable answer as "no checks". GitHub always includes the array (possibly empty).
#[derive(Debug, serde::Deserialize)]
struct CheckRunsPage {
    check_runs: Vec<CheckRun>,
}

/// One issue fact as the GitHub channel sync reads it (`GET /repos/{o}/{r}/issues`; conveyor#3177).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssueInfo {
    /// GitHub's numeric issue id.
    pub id: u64,
    /// The issue number within the repository.
    pub number: u64,
    /// The issue title.
    pub title: String,
    /// `open` or `closed`.
    pub state: String,
    /// The issue's browser URL.
    pub html_url: String,
}

/// One branch fact: the branch name and the commit SHA its head points at (conveyor#3177).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchInfo {
    /// The branch name.
    pub name: String,
    /// The commit SHA at the branch head.
    pub head_sha: String,
}

/// One pull-request fact as the GitHub channel sync reads it (conveyor#3177).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullRequestInfo {
    /// GitHub's numeric pull request id.
    pub id: u64,
    /// The pull request number within the repository.
    pub number: u64,
    /// The pull request title.
    pub title: String,
    /// The pull request body.
    pub body: String,
    /// `open` or `closed`.
    pub state: String,
    /// The head branch name.
    pub head_ref: String,
    /// The head commit SHA.
    pub head_sha: String,
    /// The base branch name.
    pub base_ref: String,
    /// Whether the pull request has been merged.
    pub merged: bool,
    /// When it was merged, when it was.
    pub merged_at: Option<DateTime<Utc>>,
    /// GitHub's merge commit SHA, when merged.
    pub merge_commit_sha: Option<String>,
    /// The pull request's browser URL.
    pub html_url: String,
}

/// One check-run fact with GitHub's own id and the pull requests it ran for (conveyor#3177).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckRunInfo {
    /// GitHub's numeric check-run id.
    pub id: u64,
    /// The check's name.
    pub name: String,
    /// `queued | in_progress | completed | …`.
    pub status: String,
    /// `success | failure | neutral | …`; `None` until the run completes.
    pub conclusion: Option<String>,
    /// The commit SHA the check ran on.
    pub head_sha: String,
    /// The pull request numbers GitHub attaches to the check.
    pub pull_numbers: Vec<u64>,
}

/// One repository's metadata, as the public-link contract reads it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RepoMetadata {
    /// Whether the repository is private.
    #[serde(default)]
    pub private: bool,
    /// Whether the repository is a fork.
    #[serde(default)]
    pub fork: bool,
    /// The SPDX licence identifier, when GitHub reports one.
    #[serde(default)]
    pub license: Option<String>,
    /// The repository's default branch.
    #[serde(default)]
    pub default_branch: String,
    /// The repository browser URL.
    #[serde(default)]
    pub html_url: String,
}

/// The merge-queue entry an `enqueuePullRequest` mutation returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergeQueueEntry {
    /// The queue position, when GitHub reports one.
    pub position: Option<u64>,
    /// The queue state (`QUEUED`, …).
    pub state: String,
}

/// Why a GitHub call did not produce what the caller needed.
#[derive(Debug, thiserror::Error)]
pub enum GitHubError {
    /// No token, or an API base that is not http(s).
    #[error("the GitHub client is not configured")]
    Unavailable,
    /// 401 — the token is wrong or expired.
    #[error("GitHub rejected the token")]
    Unauthorized,
    /// 403 — the token lacks the permission, or the rate limit is exhausted.
    #[error("GitHub refused the request: {status} {body}")]
    Forbidden {
        /// The HTTP status.
        status: u16,
        /// A truncated response body.
        body: String,
    },
    /// 404 — the repository, branch or commit does not exist.
    #[error("GitHub has no such {what}")]
    NotFound {
        /// What was missing (`repository`, `branch`, `commit`, …).
        what: &'static str,
    },
    /// The sealed credential is malformed or does not match the repository's installation.
    /// The message never contains key or token material.
    #[error("the GitHub credential is invalid: {0}")]
    Credential(String),
    /// 422 — GitHub rejected the document (a branch collision, a bad tree, …).
    #[error("GitHub rejected the request: {status} {body}")]
    Validation {
        /// The HTTP status.
        status: u16,
        /// A truncated response body.
        body: String,
    },
    /// The connection failed or timed out.
    #[error("GitHub could not be reached: {0}")]
    Transport(String),
    /// A 2xx body this client cannot read.
    #[error("GitHub answered a body this client cannot read: {0}")]
    Protocol(String),
}

impl GitHubError {
    /// A retryable failure is a transport or server fault; everything else is the caller's.
    pub fn retryable(&self) -> bool {
        matches!(self, Self::Transport(_))
            || matches!(self, Self::Forbidden { status, .. } if *status >= 500)
    }
}

/// Remove a secret from text an upstream answered.
pub(crate) fn redact(text: &str, secret: &str) -> String {
    let secret = secret.trim();
    if secret.is_empty() {
        text.to_owned()
    } else {
        text.replace(secret, "<redacted>")
    }
}

/// [`redact`] every string in a JSON value.
fn redact_value(value: &mut Value, secret: &str) {
    match value {
        Value::String(text) => *text = redact(text, secret),
        Value::Array(items) => items.iter_mut().for_each(|item| redact_value(item, secret)),
        Value::Object(members) => members
            .values_mut()
            .for_each(|item| redact_value(item, secret)),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

/// How the transport authenticates: a raw bearer token (PAT) or a GitHub App that mints
/// installation tokens.
#[derive(Clone)]
enum TokenSource {
    Static(String),
    App(GitHubApp),
}

/// The GitHub client.
#[derive(Clone)]
pub struct GitHub {
    client: Client,
    api: String,
    source: TokenSource,
    /// Cached identity (`login`, numeric id) for this credential. Shared by clones.
    identity: Arc<Mutex<Option<(String, u64)>>>,
}

impl std::fmt::Debug for GitHub {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GitHub")
            .field("api", &self.api)
            .field("token", &"<redacted>")
            .finish()
    }
}

impl GitHub {
    /// Build from the environment with a sealed credential in either shape (PAT or App JSON).
    pub fn new_credential(credential: impl AsRef<str>) -> Result<Self, GitHubError> {
        let api = api_base_from_env();
        Self::with_credential(credential.as_ref(), &api, None)
    }

    /// Build against a named API base from a **raw bearer token**. A sealed credential goes
    /// through [`Self::with_credential`]: it may be the JSON App credential, whose private key must
    /// never reach an `Authorization` header.
    ///
    /// # Errors
    ///
    /// [`GitHubError::Unavailable`] for a blank token or a non-http(s) API base, and
    /// [`GitHubError::Credential`] for a value that is a JSON or PEM document, not a token. The
    /// error never carries the value.
    pub fn with_api(token: impl Into<String>, api: &str) -> Result<Self, GitHubError> {
        let token = token.into();
        if token.trim().is_empty() {
            return Err(GitHubError::Unavailable);
        }
        if !conveyor_store::secret::is_raw_bearer(&token) {
            return Err(GitHubError::Credential(
                "a raw bearer token is required, not a JSON or PEM credential".to_owned(),
            ));
        }
        let api = normalize_api(api)?;
        Self::build_client(api, TokenSource::Static(token))
    }

    /// Build against a named API base from a sealed credential: a raw bearer token or the JSON
    /// App credential. When `installation_ref` is non-empty it must match the credential's
    /// `installation_id`; a mismatch is refused.
    ///
    /// # Errors
    ///
    /// [`GitHubError::Unavailable`] for a blank credential or a non-http(s) API base,
    /// [`GitHubError::Credential`] for a malformed or mismatched App credential, and
    /// [`GitHubError::Transport`] when the HTTP client cannot be built.
    pub fn with_credential(
        credential: &str,
        api: &str,
        installation_ref: Option<&str>,
    ) -> Result<Self, GitHubError> {
        let parsed = parse_credential(credential, installation_ref)?;
        let api = normalize_api(api)?;
        let source = match parsed {
            // `with_api` refuses a structured value the JSON detection did not recognise.
            GitHubCredential::Token(token) => return Self::with_api(token, &api),
            GitHubCredential::App(credential) => {
                TokenSource::App(GitHubApp::from_credential(&credential, &api)?)
            }
        };
        Self::build_client(api, source)
    }

    fn build_client(api: String, source: TokenSource) -> Result<Self, GitHubError> {
        let client = Client::builder()
            .timeout(Duration::from_millis(DEFAULT_TIMEOUT_MS))
            .build()
            .map_err(|error| GitHubError::Transport(error.to_string()))?;
        Ok(Self {
            client,
            api,
            source,
            identity: Arc::new(Mutex::new(None)),
        })
    }

    fn authed_request(&self, method: Method, path: &str, bearer: &str) -> reqwest::RequestBuilder {
        self.client
            .request(method, format!("{}{}", self.api, path))
            .header("Authorization", format!("Bearer {bearer}"))
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .header("User-Agent", "conveyor-publish")
    }

    fn api_request(
        &self,
        method: Method,
        path: &str,
        bearer: &str,
        body: Option<&Value>,
    ) -> reqwest::RequestBuilder {
        let request = self.authed_request(method, path, bearer);
        match body {
            Some(body) => request.json(body),
            None => request,
        }
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        what: &'static str,
    ) -> Result<Value, GitHubError> {
        self.send_body(method, path, None, what).await
    }

    async fn send_json(
        &self,
        method: Method,
        path: &str,
        body: &Value,
        what: &'static str,
    ) -> Result<Value, GitHubError> {
        self.send_body(method, path, Some(body), what).await
    }

    /// Send one API request with the credential's bearer. An App request whose installation
    /// token GitHub rejects with 401 invalidates that cached token, mints one fresh installation
    /// token and retries the original request once; a second 401 on the fresh token is surfaced
    /// and never retried again. A raw PAT is neither invalidated nor retried.
    async fn send_body(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
        what: &'static str,
    ) -> Result<Value, GitHubError> {
        match &self.source {
            TokenSource::Static(token) => {
                let request = self.api_request(method, path, token, body);
                self.send_request(request, token, what).await
            }
            TokenSource::App(app) => {
                let bearer = app.installation_token().await?;
                let request = self.api_request(method.clone(), path, &bearer, body);
                match self.send_request(request, &bearer, what).await {
                    Err(GitHubError::Unauthorized) => {
                        let fresh = app.refresh_token(&bearer).await?;
                        let request = self.api_request(method, path, &fresh, body);
                        let result = self.send_request(request, &fresh, what).await;
                        if matches!(result, Err(GitHubError::Unauthorized)) {
                            app.invalidate_token(&fresh).await;
                        }
                        result
                    }
                    other => other,
                }
            }
        }
    }

    async fn send_request(
        &self,
        request: reqwest::RequestBuilder,
        bearer: &str,
        what: &'static str,
    ) -> Result<Value, GitHubError> {
        let response = request
            .send()
            .await
            .map_err(|error| GitHubError::Transport(error.to_string()))?;
        self.check(response, Some(bearer), what).await
    }

    /// Read a response. `bearer` is the token the request carried: it is removed from an error
    /// body, and from the `errors` a GraphQL call answers with status 200, before either can reach
    /// an error or a log.
    async fn check(
        &self,
        response: Response,
        bearer: Option<&str>,
        what: &'static str,
    ) -> Result<Value, GitHubError> {
        let status = response.status();
        if status == StatusCode::NO_CONTENT {
            return Ok(Value::Null);
        }
        if status.is_success() {
            let mut value = response
                .json::<Value>()
                .await
                .map_err(|error| GitHubError::Protocol(error.to_string()))?;
            if let Some(bearer) = bearer
                && let Some(errors) = value.get_mut("errors")
            {
                redact_value(errors, bearer);
            }
            return Ok(value);
        }
        let body = response.text().await.unwrap_or_default();
        let body = match bearer {
            Some(bearer) => redact(&body, bearer),
            None => body,
        };
        let body = body.chars().take(500).collect::<String>();
        if status == StatusCode::UNAUTHORIZED {
            return Err(GitHubError::Unauthorized);
        }
        if status == StatusCode::NOT_FOUND {
            return Err(GitHubError::NotFound { what });
        }
        if status == StatusCode::UNPROCESSABLE_ENTITY {
            return Err(GitHubError::Validation {
                status: status.as_u16(),
                body,
            });
        }
        if status.is_server_error() || status == StatusCode::FORBIDDEN {
            return Err(GitHubError::Forbidden {
                status: status.as_u16(),
                body,
            });
        }
        Err(GitHubError::Validation {
            status: status.as_u16(),
            body,
        })
    }

    /// The credential's own identity: `login` and numeric `id`. The publish commit is attributed
    /// to this identity by the GitHub API, so its DCO trailer has to name the same account.
    ///
    /// A raw token asks `GET /user`; a GitHub App never calls `/user` (installation tokens are
    /// refused there): it reads `GET /app` with the App JWT for the slug and the public
    /// `GET /users/{slug}[bot]` for the bot's numeric id. The answer is cached per client.
    pub async fn user_identity(&self) -> Result<(String, u64), GitHubError> {
        if let Some(identity) = self.identity.lock().await.as_ref() {
            return Ok(identity.clone());
        }
        let identity = match &self.source {
            TokenSource::Static(_) => self.user_identity_from_user().await?,
            TokenSource::App(app) => self.user_identity_from_app(app).await?,
        };
        *self.identity.lock().await = Some(identity.clone());
        Ok(identity)
    }

    async fn user_identity_from_user(&self) -> Result<(String, u64), GitHubError> {
        let value = self.send(Method::GET, "/user", "user").await?;
        let login = value
            .get("login")
            .and_then(Value::as_str)
            .filter(|login| !login.is_empty())
            .ok_or_else(|| GitHubError::Protocol("the token's user has no login".to_owned()))?;
        let id = value.get("id").and_then(Value::as_u64).ok_or_else(|| {
            GitHubError::Protocol("the token's user has no numeric id".to_owned())
        })?;
        Ok((login.to_owned(), id))
    }

    async fn user_identity_from_app(&self, app: &GitHubApp) -> Result<(String, u64), GitHubError> {
        let jwt = app.jwt().map_err(GitHubError::Credential)?;
        let request = self.authed_request(Method::GET, "/app", &jwt);
        let value = self.send_request(request, &jwt, "app").await?;
        let slug = value
            .get("slug")
            .and_then(Value::as_str)
            .filter(|slug| !slug.is_empty())
            .ok_or_else(|| GitHubError::Protocol("the App has no slug".to_owned()))?;
        let login = format!("{slug}[bot]");
        // GitHub's bot user is public: read it without sending any credential.
        let url = format!("{}/users/{}", self.api, encode_component(&login));
        let response = self
            .client
            .get(&url)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .header("User-Agent", "conveyor-publish")
            .send()
            .await
            .map_err(|error| GitHubError::Transport(error.to_string()))?;
        let value = self.check(response, None, "user").await?;
        let id = value.get("id").and_then(Value::as_u64).ok_or_else(|| {
            GitHubError::Protocol("the App bot user has no numeric id".to_owned())
        })?;
        Ok((login, id))
    }

    /// The commit SHA a branch points at.
    pub async fn branch_head(&self, repo: &RepoRef, branch: &str) -> Result<String, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!(
                    "/repos/{}/{}/git/ref/heads/{}",
                    repo.owner, repo.name, branch
                ),
                "branch",
            )
            .await?;
        value
            .pointer("/object/sha")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| GitHubError::Protocol("the ref has no object.sha".to_owned()))
    }

    /// The tree SHA of a commit.
    pub async fn commit_tree(&self, repo: &RepoRef, commit: &str) -> Result<String, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!("/repos/{}/{}/git/commits/{}", repo.owner, repo.name, commit),
                "commit",
            )
            .await?;
        value
            .pointer("/tree/sha")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| GitHubError::Protocol("the commit has no tree.sha".to_owned()))
    }

    /// Every blob in a tree, recursively.
    pub async fn tree(&self, repo: &RepoRef, tree: &str) -> Result<Vec<TreeEntry>, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!(
                    "/repos/{}/{}/git/trees/{}?recursive=1",
                    repo.owner, repo.name, tree
                ),
                "tree",
            )
            .await?;
        if value.get("truncated").and_then(Value::as_bool) == Some(true) {
            return Err(GitHubError::Protocol(
                "GitHub truncated the recursive tree; the publish delta would be incomplete"
                    .to_owned(),
            ));
        }
        let entries = value
            .get("tree")
            .and_then(Value::as_array)
            .ok_or_else(|| GitHubError::Protocol("the tree has no `tree` array".to_owned()))?;
        Ok(entries
            .iter()
            .filter(|entry| entry.get("type").and_then(Value::as_str) == Some("blob"))
            .filter_map(|entry| {
                Some(TreeEntry {
                    path: entry.get("path")?.as_str()?.to_owned(),
                    sha: entry.get("sha")?.as_str()?.to_owned(),
                })
            })
            .collect())
    }

    /// Upload one blob and return its SHA.
    pub async fn create_blob(&self, repo: &RepoRef, bytes: &[u8]) -> Result<String, GitHubError> {
        let body = json!({
            "content": base64::engine::general_purpose::STANDARD.encode(bytes),
            "encoding": "base64",
        });
        let value = self
            .send_json(
                Method::POST,
                &format!("/repos/{}/{}/git/blobs", repo.owner, repo.name),
                &body,
                "blob",
            )
            .await?;
        value
            .get("sha")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| GitHubError::Protocol("the blob has no sha".to_owned()))
    }

    /// Create a tree over `base_tree` with the given changes.
    pub async fn create_tree(
        &self,
        repo: &RepoRef,
        base_tree: &str,
        changes: &[TreeChange],
    ) -> Result<String, GitHubError> {
        let tree: Vec<Value> = changes
            .iter()
            .map(|change| {
                json!({
                    "path": &change.path,
                    "mode": "100644",
                    "type": "blob",
                    "sha": change.sha.as_deref(),
                })
            })
            .collect();
        let body = json!({ "base_tree": base_tree, "tree": tree });
        let value = self
            .send_json(
                Method::POST,
                &format!("/repos/{}/{}/git/trees", repo.owner, repo.name),
                &body,
                "tree",
            )
            .await?;
        value
            .get("sha")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| GitHubError::Protocol("the new tree has no sha".to_owned()))
    }

    /// Create one commit.
    pub async fn create_commit(
        &self,
        repo: &RepoRef,
        message: &str,
        tree: &str,
        parents: &[String],
    ) -> Result<String, GitHubError> {
        let body = json!({ "message": message, "tree": tree, "parents": parents });
        let value = self
            .send_json(
                Method::POST,
                &format!("/repos/{}/{}/git/commits", repo.owner, repo.name),
                &body,
                "commit",
            )
            .await?;
        value
            .get("sha")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| GitHubError::Protocol("the new commit has no sha".to_owned()))
    }

    /// Create a branch ref at `sha`.
    pub async fn create_ref(
        &self,
        repo: &RepoRef,
        branch: &str,
        sha: &str,
    ) -> Result<(), GitHubError> {
        let body = json!({ "ref": format!("refs/heads/{branch}"), "sha": sha });
        self.send_json(
            Method::POST,
            &format!("/repos/{}/{}/git/refs", repo.owner, repo.name),
            &body,
            "ref",
        )
        .await
        .map(|_| ())
    }

    /// Open a pull request. This client has no merge call by design.
    pub async fn open_pull(
        &self,
        repo: &RepoRef,
        title: &str,
        body: &str,
        head: &str,
        base: &str,
    ) -> Result<Pull, GitHubError> {
        let payload = json!({ "title": title, "body": body, "head": head, "base": base });
        let value = self
            .send_json(
                Method::POST,
                &format!("/repos/{}/{}/pulls", repo.owner, repo.name),
                &payload,
                "pull request",
            )
            .await?;
        let number = value
            .get("number")
            .and_then(Value::as_u64)
            .ok_or_else(|| GitHubError::Protocol("the pull has no number".to_owned()))?;
        let html_url = value
            .get("html_url")
            .and_then(Value::as_str)
            .ok_or_else(|| GitHubError::Protocol("the pull has no html_url".to_owned()))?
            .to_owned();
        Ok(Pull { number, html_url })
    }

    /// The repository's open pull requests (the publish's adoption check, #1158).
    ///
    /// Pages of 100 are walked (bounded) rather than reading only the first page, so a busy
    /// repository cannot hide the PR an earlier attempt opened.
    pub async fn list_pulls(&self, repo: &RepoRef) -> Result<Vec<PullSummary>, GitHubError> {
        let mut out: Vec<PullSummary> = Vec::new();
        for page in 1..=20u32 {
            let value = self
                .send(
                    Method::GET,
                    &format!(
                        "/repos/{}/{}/pulls?state=open&per_page=100&page={page}",
                        repo.owner, repo.name
                    ),
                    "pull requests",
                )
                .await?;
            let rows: Vec<PullSummary> = serde_json::from_value(value).map_err(|error| {
                GitHubError::Protocol(format!("the open pull list is not readable: {error}"))
            })?;
            let count = rows.len();
            out.extend(rows);
            if count < 100 {
                return Ok(out);
            }
        }
        Err(GitHubError::Protocol(
            "the open pull list exceeded 20 pages of 100".to_owned(),
        ))
    }

    /// The repository's open pull requests whose head matches `owner:branch` (same-repo only,
    /// never a fork with the same branch name), paginated and bounded.
    pub async fn list_pulls_for_branch(
        &self,
        repo: &RepoRef,
        branch: &str,
    ) -> Result<Vec<PullSummary>, GitHubError> {
        let mut out: Vec<PullSummary> = Vec::new();
        for page in 1..=10u32 {
            let value = self
                .send(
                    Method::GET,
                    &format!(
                        "/repos/{}/{}/pulls?state=open&head={}:{}&per_page=100&page={page}",
                        repo.owner,
                        repo.name,
                        encode_component(&repo.owner),
                        encode_component(branch)
                    ),
                    "pull requests",
                )
                .await?;
            let rows: Vec<PullSummary> = serde_json::from_value(value).map_err(|error| {
                GitHubError::Protocol(format!("the branch pull list is not readable: {error}"))
            })?;
            let count = rows.len();
            out.extend(rows);
            if count < 100 {
                return Ok(out);
            }
        }
        Err(GitHubError::Protocol(
            "the branch pull list exceeded 10 pages of 100".to_owned(),
        ))
    }

    /// Read one pull request: its state, head SHA and merge flags.
    ///
    /// B07 uses it to prove a publish PR is still open (or merged) before it reports a
    /// publication; `list_pulls` only ever sees open ones.
    pub async fn get_pull(&self, repo: &RepoRef, number: u64) -> Result<PullStatus, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!("/repos/{}/{}/pulls/{number}", repo.owner, repo.name),
                "pull request",
            )
            .await?;
        serde_json::from_value(value).map_err(|error| {
            GitHubError::Protocol(format!("the pull request is not readable: {error}"))
        })
    }

    /// Every path pull request `number` changes, with the head and base the list belongs to.
    ///
    /// The list is whole or it is an error: GitHub stops at 3000 files, so a list of that length
    /// is refused, the rows must add up to the pull request's own `changed_files`, and the pull
    /// request must read the same after the last page as before the first.
    pub async fn pull_change(
        &self,
        repo: &RepoRef,
        number: u64,
    ) -> Result<PullChange, GitHubError> {
        const PER_PAGE: usize = 100;
        const MAX_PAGES: usize = 30;
        #[derive(serde::Deserialize)]
        struct Row {
            filename: String,
            status: String,
            previous_filename: Option<String>,
        }
        let before = self.pull_identity(repo, number).await?;
        let mut paths = Vec::new();
        let mut listed = 0;
        for page in 1..=MAX_PAGES {
            let value = self
                .send(
                    Method::GET,
                    &format!(
                        "/repos/{}/{}/pulls/{number}/files?per_page={PER_PAGE}&page={page}",
                        repo.owner, repo.name
                    ),
                    "pull request files",
                )
                .await?;
            let rows: Vec<Row> = serde_json::from_value(value).map_err(|error| {
                GitHubError::Protocol(format!("the changed files are not readable: {error}"))
            })?;
            let last = rows.len() < PER_PAGE;
            listed += rows.len();
            for row in rows {
                if row.status == "renamed" && row.previous_filename.is_none() {
                    return Err(GitHubError::Protocol(format!(
                        "the renamed file {} has no old name",
                        row.filename
                    )));
                }
                paths.extend(row.previous_filename);
                paths.push(row.filename);
            }
            if last {
                break;
            }
        }
        if listed >= PER_PAGE * MAX_PAGES {
            return Err(GitHubError::Validation {
                status: 409,
                body: format!(
                    "pull request #{number} changes {listed} files or more, the most GitHub lists; \
                     split it"
                ),
            });
        }
        if listed != before.changed_files {
            return Err(GitHubError::Validation {
                status: 409,
                body: format!(
                    "GitHub lists {listed} of the {} files pull request #{number} changes; try again",
                    before.changed_files
                ),
            });
        }
        if self.pull_identity(repo, number).await? != before {
            return Err(GitHubError::Validation {
                status: 409,
                body: format!("pull request #{number} moved while its files were read; try again"),
            });
        }
        Ok(PullChange {
            head_sha: before.head.sha,
            head_ref: before.head.ref_name,
            base_ref: before.base.ref_name,
            paths,
        })
    }

    /// The repository `repo` names today; GitHub answers an old name with the renamed repository.
    pub async fn repository_identity(
        &self,
        repo: &RepoRef,
    ) -> Result<RepositoryIdentity, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!("/repos/{}/{}", repo.owner, repo.name),
                "repository",
            )
            .await?;
        serde_json::from_value(value).map_err(|error| {
            GitHubError::Protocol(format!("the repository is not readable: {error}"))
        })
    }

    /// Whether GitHub protects `branch`; a branch that does not exist is not protected.
    pub async fn branch_is_protected(
        &self,
        repo: &RepoRef,
        branch: &str,
    ) -> Result<bool, GitHubError> {
        let path = format!(
            "/repos/{}/{}/branches/{}",
            repo.owner,
            repo.name,
            encode_component(branch)
        );
        match self.send(Method::GET, &path, "branch").await {
            Ok(value) => value
                .get("protected")
                .and_then(Value::as_bool)
                .ok_or_else(|| {
                    GitHubError::Protocol("the branch does not say if it is protected".to_owned())
                }),
            Err(GitHubError::NotFound { .. }) => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// The e-mail addresses of whoever made pull request `number`, in lower case: the authors,
    /// committers and co-authors of its commits, and the public address of the account that opened
    /// it. GitHub lists 250 commits; a longer pull request is refused rather than read in part.
    pub async fn pull_authors(
        &self,
        repo: &RepoRef,
        number: u64,
    ) -> Result<Vec<String>, GitHubError> {
        const PER_PAGE: usize = 100;
        const MOST: usize = 250;
        let text = |value: &Value, pointer: &str| {
            value
                .pointer(pointer)
                .and_then(Value::as_str)
                .map(|text| text.trim().to_ascii_lowercase())
                .filter(|text| !text.is_empty())
        };
        let address = format!("/repos/{}/{}/pulls/{number}", repo.owner, repo.name);
        let pull = self.send(Method::GET, &address, "pull request").await?;
        let opener = text(&pull, "/user/login");
        let mut authors = Vec::new();
        let mut listed = 0;
        for page in 1.. {
            let path = format!("{address}/commits?per_page={PER_PAGE}&page={page}");
            let value = self
                .send(Method::GET, &path, "pull request commits")
                .await?;
            let rows = value.as_array().ok_or_else(|| {
                GitHubError::Protocol("the pull request's commits are not a list".to_owned())
            })?;
            for row in rows {
                authors.extend(text(row, "/commit/author/email"));
                authors.extend(text(row, "/commit/committer/email"));
                let message = text(row, "/commit/message").unwrap_or_default();
                authors.extend(message.lines().filter_map(|line| {
                    let name = line.trim().strip_prefix("co-authored-by:")?;
                    let (_, email) = name.rsplit_once('<')?;
                    Some(email.split('>').next()?.trim().to_owned())
                }));
            }
            listed += rows.len();
            if rows.len() < PER_PAGE {
                break;
            }
        }
        let commits = pull.get("commits").and_then(Value::as_u64);
        if listed >= MOST || commits.is_some_and(|commits| commits > listed as u64) {
            return Err(GitHubError::Validation {
                status: 409,
                body: format!(
                    "pull request #{number} has {MOST} commits or more, the most GitHub lists; \
                     split it or combine its commits"
                ),
            });
        }
        if let Some(login) = opener {
            let path = format!("/users/{}", encode_component(&login));
            match self.send(Method::GET, &path, "account").await {
                Ok(account) => authors.extend(text(&account, "/email")),
                Err(GitHubError::NotFound { .. }) => {}
                Err(error) => return Err(error),
            }
        }
        authors.sort();
        authors.dedup();
        Ok(authors)
    }

    async fn pull_identity(
        &self,
        repo: &RepoRef,
        number: u64,
    ) -> Result<PullIdentity, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!("/repos/{}/{}/pulls/{number}", repo.owner, repo.name),
                "pull request",
            )
            .await?;
        let mut pull: PullIdentity = serde_json::from_value(value).map_err(|error| {
            GitHubError::Protocol(format!("the pull request is not readable: {error}"))
        })?;
        if pull.head.sha.is_empty() || pull.base.ref_name.is_empty() {
            return Err(GitHubError::Protocol(
                "the pull request names no head commit or base branch".to_owned(),
            ));
        }
        // The base branch moving on is not a change of this pull request.
        pull.base.sha.clear();
        Ok(pull)
    }

    /// Move an existing branch ref to `sha` without force (`force: false`). A non-fast-forward
    /// update is answered as [`GitHubError::Validation`] with status 422 and never retried here.
    pub async fn update_ref(
        &self,
        repo: &RepoRef,
        branch: &str,
        sha: &str,
    ) -> Result<(), GitHubError> {
        let body = json!({ "sha": sha, "force": false });
        self.send_json(
            Method::PATCH,
            &format!(
                "/repos/{}/{}/git/refs/heads/{}",
                repo.owner, repo.name, branch
            ),
            &body,
            "ref",
        )
        .await
        .map(|_| ())
    }

    /// Delete one branch ref (`DELETE /repos/{o}/{r}/git/refs/heads/{branch}`).
    pub async fn delete_ref(&self, repo: &RepoRef, branch: &str) -> Result<(), GitHubError> {
        self.send(
            Method::DELETE,
            &format!(
                "/repos/{}/{}/git/refs/heads/{}",
                repo.owner, repo.name, branch
            ),
            "ref",
        )
        .await
        .map(|_| ())
    }

    /// Read one repository's metadata (`GET /repos/{o}/{r}`).
    pub async fn repository_metadata(&self, repo: &RepoRef) -> Result<RepoMetadata, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!("/repos/{}/{}", repo.owner, repo.name),
                "repository",
            )
            .await?;
        let license = value
            .pointer("/license/spdx_id")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map(str::to_owned);
        Ok(RepoMetadata {
            private: value
                .get("private")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            fork: value.get("fork").and_then(Value::as_bool).unwrap_or(false),
            license,
            default_branch: value
                .get("default_branch")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            html_url: value
                .get("html_url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        })
    }

    /// Enqueue a pull request on GitHub's merge queue (`enqueuePullRequest` GraphQL mutation).
    /// The head SHA is verified against the pull request's current head so a stale entry never
    /// queues a different commit. This action is never automatic; its caller owns the gate.
    pub async fn enqueue_pull(
        &self,
        repo: &RepoRef,
        number: u64,
        expected_head_sha: &str,
    ) -> Result<MergeQueueEntry, GitHubError> {
        let query = "query($owner:String!,$name:String!,$number:Int!){repository(owner:$owner,name:$name){pullRequest(number:$number){id state headRefOid}}}";
        let read_body = json!({
            "query": query,
            "variables": {
                "owner": repo.owner,
                "name": repo.name,
                "number": number,
            }
        });
        let read = self
            .send_json(Method::POST, "/graphql", &read_body, "graphql")
            .await?;
        if let Some(errors) = read.get("errors").and_then(Value::as_array)
            && !errors.is_empty()
        {
            return Err(GitHubError::Protocol(format!(
                "the merge-queue pull lookup failed: {errors:?}"
            )));
        }
        let pull = read
            .pointer("/data/repository/pullRequest")
            .ok_or_else(|| {
                GitHubError::Protocol("the pull lookup returned no pullRequest".to_owned())
            })?;
        let id = pull
            .get("id")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| GitHubError::Protocol("the pull request has no node id".to_owned()))?;
        let state = pull
            .get("state")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if state != "OPEN" {
            return Err(GitHubError::Validation {
                status: 409,
                body: format!("pull request #{number} is {state}, not OPEN"),
            });
        }
        let head = pull
            .get("headRefOid")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !expected_head_sha.is_empty() && head != expected_head_sha {
            return Err(GitHubError::Validation {
                status: 409,
                body: format!(
                    "pull request #{number} head is {head}, not the expected {expected_head_sha}"
                ),
            });
        }
        // `expectedHeadOid` makes GitHub refuse a head pushed after the read above.
        let mutation = "mutation($pullRequestId:ID!,$expectedHeadOid:GitObjectID){enqueuePullRequest(input:{pullRequestId:$pullRequestId,expectedHeadOid:$expectedHeadOid}){mergeQueueEntry{position state}}}";
        let queued_body = json!({
            "query": mutation,
            "variables": { "pullRequestId": id, "expectedHeadOid": head }
        });
        let queued = self
            .send_json(Method::POST, "/graphql", &queued_body, "graphql")
            .await?;
        if let Some(errors) = queued.get("errors").and_then(Value::as_array)
            && !errors.is_empty()
        {
            return Err(GitHubError::Validation {
                status: 409,
                body: format!("the merge queue refused the entry: {errors:?}"),
            });
        }
        let entry = queued
            .pointer("/data/enqueuePullRequest/mergeQueueEntry")
            .ok_or_else(|| {
                GitHubError::Protocol("the enqueue mutation returned no mergeQueueEntry".to_owned())
            })?;
        Ok(MergeQueueEntry {
            position: entry.get("position").and_then(Value::as_u64),
            state: entry
                .get("state")
                .and_then(Value::as_str)
                .unwrap_or("QUEUED")
                .to_owned(),
        })
    }

    /// Squash-merge a pull request directly, pinned to `expected_head_sha`: GitHub refuses the merge
    /// when the head moved. Only for a base without a merge queue (ADR 0044: every base below
    /// `main`); the caller owns the gate and the check verdict. Returns the merge commit SHA.
    pub async fn merge_pull(
        &self,
        repo: &RepoRef,
        number: u64,
        expected_head_sha: &str,
    ) -> Result<String, GitHubError> {
        let merged = self
            .send_json(
                Method::PUT,
                &format!("/repos/{}/{}/pulls/{number}/merge", repo.owner, repo.name),
                &json!({"merge_method": "squash", "sha": expected_head_sha}),
                "pull request merge",
            )
            .await?;
        if merged.get("merged").and_then(Value::as_bool) != Some(true) {
            return Err(GitHubError::Validation {
                status: 409,
                body: format!("pull request #{number} was not merged: {merged}"),
            });
        }
        merged
            .get("sha")
            .and_then(Value::as_str)
            .filter(|sha| !sha.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| GitHubError::Protocol("the merge answer has no sha".to_owned()))
    }

    /// The merge commit SHA of the merged pull request `number` (#3369).
    ///
    /// `None` when the PR is not merged or GitHub reports no merge commit — an open PR's
    /// `merge_commit_sha` is a test-merge commit, not a merge, so it is never returned. A PR
    /// that does not exist is [`GitHubError::NotFound`].
    pub async fn merged_pull_commit(
        &self,
        repo: &RepoRef,
        number: u64,
    ) -> Result<Option<String>, GitHubError> {
        let pull = self.get_pull(repo, number).await?;
        if !pull.merged {
            return Ok(None);
        }
        Ok(pull.merge_commit_sha.filter(|sha| !sha.trim().is_empty()))
    }

    /// Every check run on `sha`.
    ///
    /// B07 reads them to prove the merge commit is green before it records the publication.
    pub async fn check_runs(
        &self,
        repo: &RepoRef,
        sha: &str,
    ) -> Result<Vec<CheckRun>, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!(
                    "/repos/{}/{}/commits/{sha}/check-runs?per_page=100",
                    repo.owner, repo.name
                ),
                "check runs",
            )
            .await?;
        let page: CheckRunsPage = serde_json::from_value(value).map_err(|error| {
            GitHubError::Protocol(format!("the check-run list is not readable: {error}"))
        })?;
        Ok(page.check_runs)
    }

    /// Every issue of the repository, excluding pull requests (the issues endpoint lists both;
    /// conveyor#3177). One page of 100, matching `branches` and `pulls_all`.
    pub async fn issues(&self, repo: &RepoRef) -> Result<Vec<IssueInfo>, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!(
                    "/repos/{}/{}/issues?state=all&per_page=100",
                    repo.owner, repo.name
                ),
                "issues",
            )
            .await?;
        #[derive(serde::Deserialize)]
        struct Row {
            id: u64,
            number: u64,
            #[serde(default)]
            title: String,
            #[serde(default)]
            state: String,
            #[serde(default)]
            html_url: String,
            #[serde(default)]
            pull_request: Option<Value>,
        }
        let rows: Vec<Row> = serde_json::from_value(value).map_err(|error| {
            GitHubError::Protocol(format!("the issue list is not readable: {error}"))
        })?;
        Ok(rows
            .into_iter()
            .filter(|row| row.pull_request.is_none())
            .map(|row| IssueInfo {
                id: row.id,
                number: row.number,
                title: row.title,
                state: row.state,
                html_url: row.html_url,
            })
            .collect())
    }

    /// Every branch of the repository with its head commit SHA (conveyor#3177).
    pub async fn branches_with_heads(
        &self,
        repo: &RepoRef,
    ) -> Result<Vec<BranchInfo>, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!("/repos/{}/{}/branches?per_page=100", repo.owner, repo.name),
                "branches",
            )
            .await?;
        #[derive(Default, serde::Deserialize)]
        struct Commit {
            #[serde(default)]
            sha: String,
        }
        #[derive(serde::Deserialize)]
        struct Row {
            name: String,
            #[serde(default)]
            commit: Commit,
        }
        let rows: Vec<Row> = serde_json::from_value(value).map_err(|error| {
            GitHubError::Protocol(format!("the branch list is not readable: {error}"))
        })?;
        Ok(rows
            .into_iter()
            .map(|row| BranchInfo {
                name: row.name,
                head_sha: row.commit.sha,
            })
            .collect())
    }

    /// Every pull request of the repository in any state with its head, base and merge facts
    /// (conveyor#3177). Pages `state=all` in created-desc order until a page returns fewer than
    /// [`PULL_REQUEST_PAGE_SIZE`] rows (at most [`PULL_REQUEST_MAX_PAGES`] pages), deduping by
    /// number and keeping the first (newest) occurrence (conveyor#4557).
    pub async fn pull_requests(&self, repo: &RepoRef) -> Result<Vec<PullRequestInfo>, GitHubError> {
        #[derive(Default, serde::Deserialize)]
        struct Ref {
            #[serde(default, rename = "ref")]
            ref_name: String,
            #[serde(default)]
            sha: String,
        }
        #[derive(serde::Deserialize)]
        struct Row {
            #[serde(default)]
            id: u64,
            number: u64,
            #[serde(default)]
            title: String,
            #[serde(default)]
            body: Option<String>,
            #[serde(default)]
            state: String,
            #[serde(default)]
            head: Ref,
            #[serde(default)]
            base: Ref,
            #[serde(default)]
            merged: bool,
            #[serde(default)]
            merged_at: Option<String>,
            #[serde(default)]
            merge_commit_sha: Option<String>,
            #[serde(default)]
            html_url: String,
        }
        let mut rows: Vec<Row> = Vec::new();
        let mut seen: HashSet<u64> = HashSet::new();
        for page in 1..=PULL_REQUEST_MAX_PAGES {
            let value = self
                .send(
                    Method::GET,
                    &format!(
                        "/repos/{}/{}/pulls?state=all&per_page={}&sort=created&direction=desc&page={page}",
                        repo.owner, repo.name, PULL_REQUEST_PAGE_SIZE
                    ),
                    "pull requests",
                )
                .await?;
            let page_rows: Vec<Row> = serde_json::from_value(value).map_err(|error| {
                GitHubError::Protocol(format!("the pull list is not readable: {error}"))
            })?;
            let short = page_rows.len() < PULL_REQUEST_PAGE_SIZE;
            for row in page_rows {
                if seen.insert(row.number) {
                    rows.push(row);
                }
            }
            if short {
                break;
            }
        }
        let mut pulls = Vec::with_capacity(rows.len());
        for row in rows {
            let merged_at = match row.merged_at.as_deref().filter(|raw| !raw.is_empty()) {
                None => None,
                Some(raw) => Some(
                    DateTime::parse_from_rfc3339(raw)
                        .map_err(|error| {
                            GitHubError::Protocol(format!(
                                "the pull merged_at {raw:?} is not RFC 3339: {error}"
                            ))
                        })?
                        .with_timezone(&Utc),
                ),
            };
            let merged = row.merged || merged_at.is_some();
            pulls.push(PullRequestInfo {
                id: row.id,
                number: row.number,
                title: row.title,
                body: row.body.unwrap_or_default(),
                state: row.state,
                head_ref: row.head.ref_name,
                head_sha: row.head.sha,
                base_ref: row.base.ref_name,
                merged,
                merged_at,
                merge_commit_sha: row.merge_commit_sha.filter(|sha| !sha.trim().is_empty()),
                html_url: row.html_url,
            });
        }
        Ok(pulls)
    }

    /// Every check run on `sha` with GitHub's own check-run id and attached pull numbers
    /// (conveyor#3177).
    pub async fn check_runs_for(
        &self,
        repo: &RepoRef,
        sha: &str,
    ) -> Result<Vec<CheckRunInfo>, GitHubError> {
        if sha.is_empty() || sha.contains('/') {
            return Err(GitHubError::Protocol(
                "a commit sha is a non-empty path segment".to_owned(),
            ));
        }
        let value = self
            .send(
                Method::GET,
                &format!(
                    "/repos/{}/{}/commits/{sha}/check-runs?per_page=100",
                    repo.owner, repo.name
                ),
                "check runs",
            )
            .await?;
        #[derive(serde::Deserialize)]
        struct PullRef {
            number: u64,
        }
        #[derive(serde::Deserialize)]
        struct Row {
            id: u64,
            #[serde(default)]
            name: String,
            #[serde(default)]
            status: String,
            #[serde(default)]
            conclusion: Option<String>,
            #[serde(default)]
            head_sha: String,
            #[serde(default)]
            pull_requests: Vec<PullRef>,
        }
        #[derive(serde::Deserialize)]
        struct Page {
            check_runs: Vec<Row>,
        }
        let page: Page = serde_json::from_value(value).map_err(|error| {
            GitHubError::Protocol(format!("the check-run list is not readable: {error}"))
        })?;
        Ok(page
            .check_runs
            .into_iter()
            .map(|row| CheckRunInfo {
                id: row.id,
                name: row.name,
                status: row.status,
                conclusion: row.conclusion,
                head_sha: row.head_sha,
                pull_numbers: row
                    .pull_requests
                    .into_iter()
                    .map(|pull| pull.number)
                    .collect(),
            })
            .collect())
    }

    /// The id of the Actions workflow run a check run belongs to. An Actions job and its check run
    /// share one id; a check another App created has no job and is [`GitHubError::NotFound`].
    pub async fn check_workflow_run_id(
        &self,
        repo: &RepoRef,
        check_run_id: i64,
    ) -> Result<u64, GitHubError> {
        self.send(
            Method::GET,
            &format!(
                "/repos/{}/{}/actions/jobs/{check_run_id}",
                repo.owner, repo.name
            ),
            "workflow job",
        )
        .await?
        .get("run_id")
        .and_then(Value::as_u64)
        .ok_or_else(|| GitHubError::Protocol("the workflow job has no run_id".to_owned()))
    }

    /// One workflow run by id (#1480). A run that does not exist is [`GitHubError::NotFound`].
    pub async fn run(&self, repo: &RepoRef, run_id: &str) -> Result<RunInfo, GitHubError> {
        if run_id.is_empty() || run_id.contains('/') {
            return Err(GitHubError::Protocol(
                "a run id is a non-empty path segment".to_owned(),
            ));
        }
        let value = self
            .send(
                Method::GET,
                &format!(
                    "/repos/{}/{}/actions/runs/{}",
                    repo.owner, repo.name, run_id
                ),
                "run",
            )
            .await?;
        let status = value
            .get("status")
            .and_then(Value::as_str)
            .ok_or_else(|| GitHubError::Protocol("the run has no status".to_owned()))?;
        let head_sha = value
            .get("head_sha")
            .and_then(Value::as_str)
            .ok_or_else(|| GitHubError::Protocol("the run has no head_sha".to_owned()))?;
        Ok(RunInfo {
            status: status.to_owned(),
            conclusion: value
                .get("conclusion")
                .and_then(Value::as_str)
                .map(str::to_owned),
            head_sha: head_sha.to_owned(),
        })
    }

    /// The compare status of `base...head` (#1480): `ahead`, `behind`, `diverged` or
    /// `identical`. An unknown base or head is [`GitHubError::NotFound`].
    ///
    /// `compare(merge_sha, "main")` answering `ahead` or `identical` proves `merge_sha` is an
    /// ancestor of `main`; `behind` and `diverged` do not.
    pub async fn compare(
        &self,
        repo: &RepoRef,
        base: &str,
        head: &str,
    ) -> Result<String, GitHubError> {
        for value in [base, head] {
            if value.is_empty() || value.contains('/') {
                return Err(GitHubError::Protocol(
                    "a compare ref is a non-empty path segment".to_owned(),
                ));
            }
        }
        let value = self
            .send(
                Method::GET,
                &format!(
                    "/repos/{}/{}/compare/{}...{}",
                    repo.owner, repo.name, base, head
                ),
                "compare",
            )
            .await?;
        value
            .get("status")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| GitHubError::Protocol("the compare answer has no status".to_owned()))
    }

    /// Every branch of the repository (B02's claim check, #1714).
    ///
    /// One page of 100. A slug worth claiming is a published article's branch, not one of a
    /// thousand long-lived refs; a truncation here can only weaken a *positive* claim, never
    /// manufacture `unclaimed` (the other three signals still have to be readable).
    pub async fn branches(&self, repo: &RepoRef) -> Result<Vec<String>, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!("/repos/{}/{}/branches?per_page=100", repo.owner, repo.name),
                "branches",
            )
            .await?;
        #[derive(serde::Deserialize)]
        struct Row {
            name: String,
        }
        let rows: Vec<Row> = serde_json::from_value(value).map_err(|error| {
            GitHubError::Protocol(format!("the branch list is not readable: {error}"))
        })?;
        Ok(rows.into_iter().map(|row| row.name).collect())
    }

    /// Every pull request in any state (B02's claim check, #1714).
    ///
    /// `state=all` is what the commissioner's `gh pr list --state all` reads; one page of 100
    /// is enough to find an adopted article's PR.
    pub async fn pulls_all(&self, repo: &RepoRef) -> Result<Vec<PullSearchRow>, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!(
                    "/repos/{}/{}/pulls?state=all&per_page=100",
                    repo.owner, repo.name
                ),
                "pull requests",
            )
            .await?;
        #[derive(Default, serde::Deserialize)]
        struct Head {
            #[serde(rename = "ref", default)]
            ref_name: String,
        }
        #[derive(serde::Deserialize)]
        struct Row {
            number: u64,
            state: String,
            #[serde(default)]
            title: String,
            #[serde(default)]
            body: Option<String>,
            #[serde(default)]
            head: Head,
        }
        let rows: Vec<Row> = serde_json::from_value(value).map_err(|error| {
            GitHubError::Protocol(format!("the pull list is not readable: {error}"))
        })?;
        Ok(rows
            .into_iter()
            .map(|row| PullSearchRow {
                number: row.number,
                state: row.state,
                title: row.title,
                head_ref: row.head.ref_name,
                body: row.body,
            })
            .collect())
    }

    /// Commit messages matching `query` in `repo` (B02's claim check, #1714).
    ///
    /// The search API is repository-scoped; the caller passes the slug it greps for. A search
    /// that returns nothing is an empty list, distinct from an unreadable response (which is an
    /// error and makes the claim verdict `unknown`).
    pub async fn search_commits(
        &self,
        repo: &RepoRef,
        query: &str,
    ) -> Result<Vec<CommitMessage>, GitHubError> {
        let q = format!("repo:{}/{} {}", repo.owner, repo.name, query.trim());
        let value = self
            .send(
                Method::GET,
                &format!("/search/commits?q={}&per_page=100", encode_component(&q)),
                "commit search",
            )
            .await?;
        #[derive(serde::Deserialize)]
        struct Commit {
            #[serde(default)]
            message: String,
        }
        #[derive(serde::Deserialize)]
        struct Row {
            sha: String,
            commit: Commit,
        }
        #[derive(serde::Deserialize)]
        struct Page {
            #[serde(default)]
            items: Vec<Row>,
        }
        let page: Page = serde_json::from_value(value).map_err(|error| {
            GitHubError::Protocol(format!("the commit search is not readable: {error}"))
        })?;
        Ok(page
            .items
            .into_iter()
            .map(|row| CommitMessage {
                sha: row.sha,
                message: row.commit.message,
            })
            .collect())
    }

    /// The blobs of a reference's tree, recursively (B02's path signal, #1714).
    ///
    /// A branch is resolved to its commit first, so the caller never matches a moving ref.
    pub async fn tree_at(
        &self,
        repo: &RepoRef,
        reference: &str,
    ) -> Result<Vec<TreeEntry>, GitHubError> {
        let commit = self.commit_sha(repo, reference).await?;
        let tree = self.commit_tree(repo, &commit).await?;
        self.tree(repo, &tree).await
    }

    /// One file's bytes at a pinned reference: `GET /repos/{o}/{r}/contents/{path}?ref=<ref>`.
    ///
    /// A read-only method for `research.repo_read` (B03, #1715); it never reuses the write path.
    /// The Contents API returns line-wrapped base64, so the whitespace is stripped before decode.
    /// A file larger than the Contents API's 1 MB inline cap answers `encoding: "none"`; the
    /// caller then reads the blob by the SHA the entry carries, still pinned, never a branch.
    pub async fn file_at(
        &self,
        repo: &RepoRef,
        path: &str,
        reference: Option<&str>,
    ) -> Result<FileAt, GitHubError> {
        let mut url = format!(
            "/repos/{}/{}/contents/{}",
            repo.owner,
            repo.name,
            encode_path(path)
        );
        if let Some(reference) = reference.filter(|value| !value.trim().is_empty()) {
            url.push_str("?ref=");
            url.push_str(&encode_component(reference));
        }
        let value = self.send(Method::GET, &url, "file").await?;
        if value.get("type").and_then(Value::as_str) != Some("file") {
            return Err(GitHubError::NotFound { what: "file" });
        }
        let sha = value
            .get("sha")
            .and_then(Value::as_str)
            .ok_or_else(|| GitHubError::Protocol("the contents entry has no sha".to_owned()))?
            .to_owned();
        let resolved_path = value
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or(path)
            .to_owned();
        let content = if value.get("encoding").and_then(Value::as_str) == Some("base64") {
            let raw: String = value
                .get("content")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .chars()
                .filter(|ch| !ch.is_whitespace())
                .collect();
            base64::engine::general_purpose::STANDARD
                .decode(raw.as_bytes())
                .map_err(|error| {
                    GitHubError::Protocol(format!("the file content is not base64: {error}"))
                })?
        } else {
            self.blob(repo, &sha).await?
        };
        Ok(FileAt {
            path: resolved_path,
            sha,
            content,
        })
    }

    /// One git blob by SHA: `GET /repos/{o}/{r}/git/blobs/{sha}`.
    ///
    /// Serves both read callers. B03's [`GitHub::file_at`] reaches it when a Contents-API file is
    /// over its 1 MB inline cap (`encoding: "none"`): the caller then reads the blob by the SHA
    /// the entry carries, still pinned to the ref it asked for. B07's `blog.publish` reads the
    /// base `docs/blog/BACKLOG.md` through it to apply a row edit, and `blog.verify_retrieval`
    /// reads the merged `dist/sitemap.xml`. GitHub line-wraps the base64, so every whitespace
    /// character is stripped before decode; a non-base64 encoding is refused rather than decoded
    /// as empty bytes. The caller derives the digest it needs from the returned bytes (the git
    /// blob SHA-1 is in `FileAt.sha`; B03's evidence hashes the content with sha256).
    pub async fn blob(&self, repo: &RepoRef, sha: &str) -> Result<Vec<u8>, GitHubError> {
        if sha.is_empty() || sha.contains('/') {
            return Err(GitHubError::Protocol(
                "a blob sha is a non-empty path segment".to_owned(),
            ));
        }
        let value = self
            .send(
                Method::GET,
                &format!(
                    "/repos/{}/{}/git/blobs/{}",
                    repo.owner,
                    repo.name,
                    encode_component(sha)
                ),
                "blob",
            )
            .await?;
        let encoding = value
            .get("encoding")
            .and_then(Value::as_str)
            .unwrap_or("base64");
        if encoding != "base64" {
            return Err(GitHubError::Protocol(format!(
                "the blob encoding {encoding:?} is not base64"
            )));
        }
        let raw: String = value
            .get("content")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .chars()
            .filter(|ch| !ch.is_whitespace())
            .collect();
        base64::engine::general_purpose::STANDARD
            .decode(raw.as_bytes())
            .map_err(|error| {
                GitHubError::Protocol(format!("the blob content is not base64: {error}"))
            })
    }

    /// A pull request's state, merge time and commit: `GET /repos/{o}/{r}/pulls/{number}`.
    pub async fn pull(&self, repo: &RepoRef, number: u64) -> Result<PullState, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!("/repos/{}/{}/pulls/{}", repo.owner, repo.name, number),
                "pull request",
            )
            .await?;
        let state = value
            .get("state")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let merged_at = value
            .get("merged_at")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let merged = value
            .get("merged")
            .and_then(Value::as_bool)
            .unwrap_or(merged_at.is_some());
        let head = value.pointer("/head/sha").and_then(Value::as_str);
        let merge = value.get("merge_commit_sha").and_then(Value::as_str);
        let sha = if merged {
            merge.or(head)
        } else {
            head.or(merge)
        }
        .ok_or_else(|| GitHubError::Protocol("the pull has no commit sha".to_owned()))?
        .to_owned();
        Ok(PullState {
            number,
            state,
            merged,
            merged_at,
            sha,
        })
    }

    /// The commit SHA a commit-ish resolves to: `GET /repos/{o}/{r}/commits/{ref}`.
    pub async fn commit_sha(&self, repo: &RepoRef, reference: &str) -> Result<String, GitHubError> {
        let value = self
            .send(
                Method::GET,
                &format!(
                    "/repos/{}/{}/commits/{}",
                    repo.owner,
                    repo.name,
                    encode_component(reference)
                ),
                "commit",
            )
            .await?;
        value
            .get("sha")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| GitHubError::Protocol("the commit has no sha".to_owned()))
    }
}

/// Percent-encode one path segment, keeping `/` so a repository path stays a path.
fn encode_path(path: &str) -> String {
    path.split('/')
        .map(encode_component)
        .collect::<Vec<_>>()
        .join("/")
}

/// Percent-encode one component, keeping RFC 3986's unreserved set and `/` (query refs and paths).
fn encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                out.push(char::from(byte));
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// The git blob SHA-1 of a file: `sha1("blob <len>\0" + bytes)`, lowercase hex.
///
/// GitHub's tree entries are keyed by this value, so an unchanged file needs no blob upload.
pub fn git_blob_sha(bytes: &[u8]) -> String {
    let mut digest = Sha1::new();
    digest.update(format!("blob {}\0", bytes.len()).as_bytes());
    digest.update(bytes);
    let out = digest.finalize();
    let mut hex = String::with_capacity(40);
    for byte in out {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_urls_parse() {
        let repo = RepoRef::parse("https://github.com/nonagenticai/conveyor").expect("https");
        assert_eq!(repo.slug(), "nonagenticai/conveyor");
        let repo = RepoRef::parse("git@github.com:nonagenticai/conveyor.git").expect("ssh");
        assert_eq!(repo.slug(), "nonagenticai/conveyor");
        assert!(RepoRef::parse("https://gitlab.com/a/b").is_none());
        assert!(RepoRef::parse("https://github.com/a").is_none());
        assert!(RepoRef::parse("https://github.com/../evil").is_none());
    }

    #[test]
    fn repository_slugs_parse() {
        let repo = RepoRef::parse_slug("nonagenticai/conveyor").expect("slug");
        assert_eq!(repo.slug(), "nonagenticai/conveyor");
        assert!(RepoRef::parse_slug("nonagenticai").is_none());
        assert!(RepoRef::parse_slug("a/b/c").is_none());
        assert!(RepoRef::parse_slug("../evil").is_none());
        assert!(RepoRef::parse_slug("https://github.com/a/b").is_none());
    }

    #[test]
    fn a_known_blob_sha_is_the_git_one() {
        // `printf 'hello\n' | git hash-object --stdin` = ce013625030ba8dba906f756967f9e9ca394464a
        assert_eq!(
            git_blob_sha(b"hello\n"),
            "ce013625030ba8dba906f756967f9e9ca394464a"
        );
    }

    #[test]
    fn with_api_refuses_a_structured_credential_without_echoing_it() {
        for value in [
            r#"{"app_id":1,"installation_id":2,"private_key_pem":"KEY_MARKER"}"#,
            "\n  {\"private_key_pem\":\"KEY_MARKER\"}",
            "\u{feff}{\"private_key_pem\":\"KEY_MARKER\"}",
            r#"["KEY_MARKER"]"#,
            r#""KEY_MARKER""#,
        ] {
            let error = GitHub::with_api(value, DEFAULT_API).expect_err("a structured credential");
            assert!(matches!(error, GitHubError::Credential(_)), "{error:?}");
            assert!(!format!("{error} {error:?}").contains("KEY_MARKER"));
        }
        // A byte-order mark hides the JSON from the App detection; it must still be refused.
        let hidden = "\u{feff}{\"private_key_pem\":\"KEY_MARKER\"}";
        let error = GitHub::with_credential(hidden, DEFAULT_API, None).expect_err("hidden JSON");
        assert!(matches!(error, GitHubError::Credential(_)), "{error:?}");
        assert!(!format!("{error} {error:?}").contains("KEY_MARKER"));
        assert!(GitHub::with_api("ghp_raw_token", DEFAULT_API).is_ok());
    }

    #[test]
    fn an_echoed_bearer_is_redacted() {
        assert_eq!(redact("bad ghs_x token", "ghs_x"), "bad <redacted> token");
        assert_eq!(redact("nothing here", ""), "nothing here");
    }

    #[test]
    fn the_debug_impl_redacts_the_token() {
        let client = GitHub::with_api("ghp_secret_token_value", DEFAULT_API).expect("client");
        let debug = format!("{client:?}");
        assert!(!debug.contains("ghp_secret_token_value"), "{debug}");
        assert!(debug.contains("<redacted>"), "{debug}");
    }
}
