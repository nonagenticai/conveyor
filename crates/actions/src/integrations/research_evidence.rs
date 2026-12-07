#![forbid(unsafe_code)]
//! B03 (#1715): the research family — eight evidence acquisitions.
//!
//! Seven are `Effect::Read`; `research.web_capture` is an `Effect::Write` because it stores a
//! document, but it is idempotent: the row id is content-addressed over the URL and the Markdown's
//! hash, so a repeat capture of unchanged evidence resolves to the same row rather than duplicating
//! it. Every operation is one builtin `ActionSpec` with a closed input
//! (`#[serde(deny_unknown_fields)]`). The result distinguishes evidence from a **typed absence**:
//! an `unavailable { reason }` or `not_found` is a successful document, not a bare error and not an
//! empty collection a writer could read as "nothing exists". The two rules this area enforces are
//! the blog contract's (§4 citation, §5 evidence): a borrowed idea is a page span from the edition
//! actually opened, and a claim about conveyor resolves to a dated artefact — or is recorded as an
//! `open_question`, never replaced by a substitute.
//!
//! **Transports, not external actions.** These handlers are internal because two of them need a
//! tenant header a caller must not forge (`research.book_query` sets `X-Tenant-Id` from the
//! caller's tenancy) and the rest need a typed absence the external engine cannot express (its
//! 401/404 is a failed call, not a document). This module therefore owns the small read transports
//! it composes — the same shape as `ingest.rs`, `strata.rs`, `produce.rs` and `github.rs`, which is
//! why it is on `crates/api/tests/externals_declared.rs`'s allowlist.
//!
//! The GitHub reads reuse [`GitHub`]'s read-only methods (`branch_head`, `tree`, `file_at`,
//! `pull`, `check_runs`); the book query reuses [`Strata`]; the media, literature and webscraper
//! reads are plain bounded HTTP against configured base URLs. Every external failure becomes a
//! typed absence; only a database failure (the captured document) is an `ActionError`.

use std::time::Duration;

use conveyor_domain::TenantId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_store as store;

use crate::integrations::audio::LICENCE_TOKEN_SECRET;
use crate::integrations::github::{GitHub, GitHubError, RepoRef};
use crate::integrations::strata::{RAG_TOKEN_SECRET, Strata, StrataError};
use crate::invoke::{ActionError, HandlerCtx};

/// The per-tenant sealed GitHub read token. There is **no** platform fallback: a tenant read of a
/// repository uses that tenant's own credential, never a shared token that would widen the repos
/// one tenant could reach.
pub const GITHUB_TOKEN_SECRET: &str = "github.token";
/// The media-discovery base URL (the engine's external-service name, `media_discovery`).
const MEDIA_URL_ENV: &str = "CONVEYOR_EXTERNAL_MEDIA_DISCOVERY_URL";
/// The reference CLI's spelling of the same base URL.
const MEDIA_URL_FALLBACK: &str = "RESEARCH_MEDIA_URL";
/// A media licence bearer, when the tenant has not sealed `licence.token`.
const MEDIA_TOKEN_ENV: &str = "RESEARCH_MEDIA_TOKEN";
/// The literature provider; absent means the action fails closed.
pub const LITERATURE_URL_ENV: &str = "RESEARCH_LITERATURE_URL";
/// The webscraper base URL (the engine's external-service name, `webscraper`).
const SCRAPER_URL_ENV: &str = "CONVEYOR_EXTERNAL_WEBSCRAPER_URL";
/// The reference CLI's spelling of the same base URL.
const SCRAPER_URL_FALLBACK: &str = "RESEARCH_WEBSCRAPER_URL";
/// The books leaf a query defaults to when the input names none.
const BOOKS_LEAF_ENV: &str = "CONVEYOR_STRATA_BOOKS_LEAF";

/// The registers and templates a snapshot matches by default (the plan's six paths).
pub const RESEARCH_PATHS: &[&str] = &[
    "docs/blog/sources.toml",
    "docs/blog/books.toml",
    "docs/blog/taxonomy.json",
    "docs/blog/templates/article.html",
    "docs/blog/BACKLOG.md",
    "docs/blog/role-map.md",
];

/// The prefix every `research.repo_read` path must sit under.
const RESEARCH_PREFIX: &str = "docs/blog/";

// ── the typed outcomes ─────────────────────────────────────────────────────────────────────

/// One matched blob in a snapshot: the path and the git blob SHA-1 the commit pins.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SnapshotEntry {
    /// Path inside the repository.
    pub path: String,
    /// The git blob SHA-1.
    pub blob_sha: String,
}

/// `research.repo_snapshot`'s result: a pinned commit and its matched blobs, or a typed absence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum RepoSnapshotOut {
    /// The branch resolved and its tree was listed.
    Found {
        /// The commit the branch resolved to.
        commit: String,
        /// One entry per matched path.
        entries: Vec<SnapshotEntry>,
    },
    /// The branch did not resolve, or the transport was unavailable.
    Unavailable {
        /// Why no snapshot exists.
        reason: String,
    },
}

/// `research.repo_read`'s result: the exact bytes at a pinned commit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum RepoReadOut {
    /// The file exists at the pinned commit.
    Found {
        /// The path GitHub reported.
        path: String,
        /// The git blob SHA-1.
        blob_sha: String,
        /// The UTF-8 text.
        content: String,
        /// The sha256 of the bytes, lowercase hex.
        content_sha256: String,
    },
    /// The path is not under the research allow-list, or the commit is not a full SHA; it was
    /// never read.
    Refused {
        /// The refused path.
        path: String,
        /// Why it was refused.
        reason: String,
    },
    /// The path does not exist at the pinned commit.
    NotFound {
        /// The path that was not found.
        path: String,
    },
    /// The transport was unavailable.
    Unavailable {
        /// Why the read could not be made.
        reason: String,
    },
}

/// One book passage, carrying the page span a citation needs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BookHit {
    /// The book or chapter title.
    pub title: String,
    /// The edition / source id.
    pub source: String,
    /// First page; `0` when the shelf carries no span (never silently invented).
    pub page_start: u32,
    /// Last page; `0` when the shelf carries no span.
    pub page_end: u32,
    /// The passage text.
    pub text: String,
}

/// `research.book_query`'s result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum BookQueryOut {
    /// The shelf answered; `hits` may be empty and that is distinct from `unavailable`.
    Found {
        /// The matching passages.
        hits: Vec<BookHit>,
    },
    /// The shelf is not configured or refused the call.
    Unavailable {
        /// Why the shelf could not be asked.
        reason: String,
    },
}

/// `research.media_search`'s result: the service's item list, passed through.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum MediaSearchOut {
    /// The service answered.
    Found {
        /// The item objects, unchanged.
        items: Vec<Value>,
    },
    /// The service is unconfigured or refused the bearer.
    Unavailable {
        /// Why the search could not be made.
        reason: String,
    },
}

/// `research.media_transcript`'s result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum MediaTranscriptOut {
    /// The service returned a transcript.
    Found {
        /// The item id.
        item_id: String,
        /// The transcript text.
        transcript: String,
    },
    /// The item has no transcript, or the service is unconfigured; never fabricated.
    Unavailable {
        /// Why no transcript exists.
        reason: String,
    },
}

/// `research.papers_search`'s result: literature hits, or a fail-closed absence.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum PapersSearchOut {
    /// The provider answered.
    Found {
        /// The literature hits, unchanged.
        hits: Vec<Value>,
    },
    /// No provider is configured (or it could not answer); absence is not "no literature exists".
    Unavailable {
        /// Why the provider could not be asked.
        reason: String,
    },
}

/// `research.web_capture`'s result: the stored evidence document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum WebCaptureOut {
    /// The page was captured and stored as a document.
    Found {
        /// The stored document id.
        document_id: String,
        /// The page title.
        title: String,
        /// The links the page carried.
        links: Vec<String>,
        /// The captured word count.
        word_count: u32,
    },
    /// The page yielded no static text, or the scraper is unconfigured.
    Unavailable {
        /// Why the page could not be captured.
        reason: String,
    },
}

/// One check run on an artefact.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RunCheck {
    /// The check's name.
    pub name: String,
    /// `queued`, `in_progress` or `completed`.
    pub status: String,
    /// `success`, `failure`, …; `None` while not completed.
    pub conclusion: Option<String>,
}

/// `research.artifact_lookup`'s result: the state a claim needs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ArtifactLookupOut {
    /// The reference resolved.
    Found {
        /// `pr`, `file`, `commit` or `branch`.
        kind: String,
        /// The reference as resolved.
        reference: String,
        /// `open`/`closed`/`merged` for a PR, `present` for a file, `committed`, `branch`.
        state: String,
        /// The commit or blob SHA the state is pinned to.
        sha: String,
        /// The merge time, for a merged PR.
        merged_at: Option<String>,
        /// The check runs on the commit.
        check_runs: Vec<RunCheck>,
    },
    /// The reference does not exist.
    NotFound {
        /// The kind that was looked up.
        kind: String,
        /// The reference that was not found.
        reference: String,
    },
    /// The transport was unavailable.
    Unavailable {
        /// Why the lookup could not be made.
        reason: String,
    },
}

// ── the closed inputs ─────────────────────────────────────────────────────────────────────

/// `research.repo_snapshot`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepoSnapshotIn {
    /// `owner/name` or a `github.com` URL.
    pub repo: String,
    /// The branch to pin.
    #[serde(rename = "ref")]
    pub ref_name: String,
    /// Exact paths or trailing-`*` prefixes; empty means [`RESEARCH_PATHS`].
    #[serde(default)]
    pub paths: Vec<String>,
}

/// `research.repo_read`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepoReadIn {
    /// `owner/name` or a `github.com` URL.
    pub repo: String,
    /// The commit SHA to read at; a branch is never accepted as the pin.
    pub commit: String,
    /// A path under `docs/blog/`.
    pub path: String,
}

/// `research.book_query`'s input. It has **no** tenant field: the tenant is the caller's.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BookQueryIn {
    /// The question.
    pub query: String,
    /// Edition / source ids to restrict the query to.
    #[serde(default)]
    pub source_ids: Vec<String>,
    /// The books leaf ids; empty uses the configured default leaf.
    #[serde(default)]
    pub leaf_ids: Vec<String>,
    /// The passage cap; defaults to 8.
    #[serde(default)]
    pub top_k: Option<u32>,
}

/// `research.media_search`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MediaSearchIn {
    /// The search query.
    pub query: String,
    /// The item cap; defaults to 20.
    #[serde(default)]
    pub limit: Option<u32>,
}

/// `research.media_transcript`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MediaTranscriptIn {
    /// The media item id.
    pub item_id: String,
}

/// `research.papers_search`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PapersSearchIn {
    /// The search query.
    pub query: String,
}

/// `research.web_capture`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WebCaptureIn {
    /// The URL to capture.
    pub url: String,
}

/// The four artefact kinds a claim can cite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    /// A pull request, referenced by number.
    Pr,
    /// A file, referenced by path (at `pin`, or the default branch).
    File,
    /// A commit, referenced by SHA or ref.
    Commit,
    /// A branch, referenced by name.
    Branch,
}

/// `research.artifact_lookup`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArtifactLookupIn {
    /// `owner/name` or a `github.com` URL.
    pub repo: String,
    /// What to look up.
    pub kind: ArtifactKind,
    /// A PR number, a path, a commit SHA or a branch name.
    pub reference: String,
    /// For `file`: the commit or branch to read at; absent means the default branch.
    #[serde(default)]
    pub pin: Option<String>,
}

// ── the pure/IO cores the actions call (and the tests drive directly) ────────────────────────

/// Parse `owner/name` (or a GitHub URL) into a [`RepoRef`].
pub fn parse_repo(reference: &str) -> Option<RepoRef> {
    let trimmed = reference.trim();
    if let Some(repo) = RepoRef::parse(trimmed) {
        return Some(repo);
    }
    let (owner, name) = trimmed.split_once('/')?;
    let name = name.strip_suffix(".git").unwrap_or(name);
    if owner.is_empty() || name.is_empty() || name.contains('/') {
        return None;
    }
    Some(RepoRef {
        owner: owner.to_owned(),
        name: name.to_owned(),
    })
}

/// `research.repo_snapshot`: resolve a branch to a commit and list the matching blobs.
pub async fn repo_snapshot(
    github: &GitHub,
    repo: &RepoRef,
    reference: &str,
    patterns: &[String],
) -> RepoSnapshotOut {
    let commit = match github.branch_head(repo, reference).await {
        Ok(commit) => commit,
        Err(GitHubError::NotFound { .. }) => {
            return RepoSnapshotOut::Unavailable {
                reason: format!("the branch {reference:?} does not exist"),
            };
        }
        Err(error) => {
            return RepoSnapshotOut::Unavailable {
                reason: error.to_string(),
            };
        }
    };
    let tree = match github.commit_tree(repo, &commit).await {
        Ok(tree) => tree,
        Err(error) => {
            return RepoSnapshotOut::Unavailable {
                reason: error.to_string(),
            };
        }
    };
    let entries = match github.tree(repo, &tree).await {
        Ok(entries) => entries,
        Err(error) => {
            return RepoSnapshotOut::Unavailable {
                reason: error.to_string(),
            };
        }
    };
    let matched = entries
        .into_iter()
        .filter(|entry| is_selected(&entry.path, patterns))
        .map(|entry| SnapshotEntry {
            path: entry.path,
            blob_sha: entry.sha,
        })
        .collect();
    RepoSnapshotOut::Found {
        commit,
        entries: matched,
    }
}

/// Whether `path` is matched by the patterns (exact, or a trailing-`*` prefix). Empty patterns use
/// [`RESEARCH_PATHS`].
fn is_selected(path: &str, patterns: &[String]) -> bool {
    if patterns.is_empty() {
        return RESEARCH_PATHS.contains(&path);
    }
    patterns
        .iter()
        .any(|pattern| match pattern.strip_suffix('*') {
            Some(prefix) => path.starts_with(prefix),
            None => path == pattern,
        })
}

/// `research.repo_read`: read one file at a pinned commit, inside the research allow-list.
///
/// The commit must be a full 40-hex SHA: a branch name is a moving ref and contradicts the
/// action's guarantee that a dossier names the exact bytes it was produced from.
pub async fn repo_read(github: &GitHub, repo: &RepoRef, commit: &str, path: &str) -> RepoReadOut {
    if !is_full_sha(commit) {
        return RepoReadOut::Refused {
            path: path.to_owned(),
            reason: "commit must be a full 40-hex sha; a branch is a moving ref and is refused"
                .to_owned(),
        };
    }
    if !allowed_path(path) {
        return RepoReadOut::Refused {
            path: path.to_owned(),
            reason: format!("the path is outside the research allow-list ({RESEARCH_PREFIX})"),
        };
    }
    match github.file_at(repo, path, Some(commit)).await {
        Ok(file) => RepoReadOut::Found {
            content_sha256: sha256_hex(&file.content),
            content: String::from_utf8_lossy(&file.content).into_owned(),
            blob_sha: file.sha,
            path: file.path,
        },
        Err(GitHubError::NotFound { .. }) => RepoReadOut::NotFound {
            path: path.to_owned(),
        },
        Err(error) => RepoReadOut::Unavailable {
            reason: error.to_string(),
        },
    }
}

/// Whether `value` is a full 40-character hexadecimal SHA-1.
pub fn is_full_sha(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// The research allow-list: the `docs/blog/` subtree and the six named registers.
fn allowed_path(path: &str) -> bool {
    path.starts_with(RESEARCH_PREFIX) || RESEARCH_PATHS.contains(&path)
}

/// `research.book_query`: a page-span query under the caller's tenancy.
pub async fn book_query(
    strata: &Strata,
    token: &str,
    tenant: TenantId,
    query: &str,
    source_ids: &[String],
    leaf_ids: &[String],
    top_k: u32,
) -> BookQueryOut {
    let mut body = json!({"query": query, "top_k": top_k.max(1)});
    if !leaf_ids.is_empty() {
        body["leaf_ids"] = json!(leaf_ids);
    }
    if !source_ids.is_empty() {
        body["source_ids"] = json!(source_ids);
    }
    match strata.query(token, tenant, &body).await {
        // `Strata::query` returns the `results` member. Only a real array is a sheet of hits: an
        // empty array is a Found with no passages, but a missing or wrong-shaped payload is a
        // typed `unavailable` and never reads as "the shelf has nothing".
        Ok(results) => match results.as_array() {
            Some(rows) => BookQueryOut::Found {
                hits: book_hits(rows),
            },
            None => BookQueryOut::Unavailable {
                reason: "strata-rag answered a results field that is not an array".to_owned(),
            },
        },
        Err(StrataError::Unauthorized) => BookQueryOut::Unavailable {
            reason: "strata-rag rejected the tenant token".to_owned(),
        },
        Err(error) => BookQueryOut::Unavailable {
            reason: error.to_string(),
        },
    }
}

/// Map the shelf's hit objects to page-span hits. A missing span is `0`, never invented.
fn book_hits(rows: &[Value]) -> Vec<BookHit> {
    rows.iter()
        .map(|hit| {
            let source = hit
                .get("source")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let title = hit
                .get("title")
                .and_then(Value::as_str)
                .filter(|title| !title.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| source.clone());
            let span = |name: &str| {
                hit.get(name).and_then(Value::as_u64).or_else(|| {
                    hit.get("metadata")
                        .and_then(|meta| meta.get(name))
                        .and_then(Value::as_u64)
                })
            };
            BookHit {
                title,
                source,
                page_start: span("page_start").unwrap_or(0) as u32,
                page_end: span("page_end").unwrap_or(0) as u32,
                text: hit
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            }
        })
        .collect()
}

/// `research.media_search`: `POST /api/search` behind the licence bearer.
pub async fn media_search(
    http: &reqwest::Client,
    base: &str,
    token: Option<&str>,
    query: &str,
    limit: u32,
) -> MediaSearchOut {
    let Some(token) = usable_token(token) else {
        return MediaSearchOut::Unavailable {
            reason: "media-discovery is not configured: no licence token".to_owned(),
        };
    };
    if base.trim().is_empty() {
        return MediaSearchOut::Unavailable {
            reason: "media-discovery is not configured: no service URL".to_owned(),
        };
    }
    let url = format!("{}/api/search", base.trim_end_matches('/'));
    let response = http
        .post(&url)
        .bearer_auth(token)
        .json(&json!({"query": query, "limit": limit}))
        .send()
        .await;
    let response = match response {
        Ok(response) => response,
        Err(error) => {
            return MediaSearchOut::Unavailable {
                reason: transport_reason("media-discovery", &error),
            };
        }
    };
    let status = response.status();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return MediaSearchOut::Unavailable {
            reason: "media-discovery rejected the licence token".to_owned(),
        };
    }
    if !status.is_success() {
        return MediaSearchOut::Unavailable {
            reason: format!("media-discovery answered HTTP {status}"),
        };
    }
    // Only a real `items`/`results` array is Found; an empty array is a genuine no-hits answer,
    // while a missing or wrong-shaped payload is a typed `unavailable`.
    match body.get("items").or_else(|| body.get("results")) {
        Some(Value::Array(items)) => MediaSearchOut::Found {
            items: items.clone(),
        },
        Some(_) => MediaSearchOut::Unavailable {
            reason: "media-discovery answered an items field that is not an array".to_owned(),
        },
        None => MediaSearchOut::Unavailable {
            reason: "media-discovery answered a body with no items array".to_owned(),
        },
    }
}

/// `research.media_transcript`: `GET /api/items/{id}/transcript`. The handler contract can
/// express this read because it is a transport, so the text is returned when the item has one.
pub async fn media_transcript(
    http: &reqwest::Client,
    base: &str,
    token: Option<&str>,
    item_id: &str,
) -> MediaTranscriptOut {
    let Some(token) = usable_token(token) else {
        return MediaTranscriptOut::Unavailable {
            reason: "media-discovery is not configured: no licence token".to_owned(),
        };
    };
    if base.trim().is_empty() {
        return MediaTranscriptOut::Unavailable {
            reason: "media-discovery is not configured: no service URL".to_owned(),
        };
    }
    let url = format!(
        "{}/api/items/{}/transcript",
        base.trim_end_matches('/'),
        encode_component(item_id)
    );
    let response = match http.get(&url).bearer_auth(token).send().await {
        Ok(response) => response,
        Err(error) => {
            return MediaTranscriptOut::Unavailable {
                reason: transport_reason("media-discovery", &error),
            };
        }
    };
    let status = response.status();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return MediaTranscriptOut::Unavailable {
            reason: "media-discovery rejected the licence token".to_owned(),
        };
    }
    if status == reqwest::StatusCode::NOT_FOUND {
        return MediaTranscriptOut::Unavailable {
            reason: format!("media item {item_id:?} has no transcript"),
        };
    }
    if !status.is_success() {
        return MediaTranscriptOut::Unavailable {
            reason: format!("media-discovery answered HTTP {status}"),
        };
    }
    match body
        .get("transcript")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        Some(transcript) => MediaTranscriptOut::Found {
            item_id: item_id.to_owned(),
            transcript: transcript.to_owned(),
        },
        None => MediaTranscriptOut::Unavailable {
            reason: format!("media item {item_id:?} returned no transcript text"),
        },
    }
}

/// `research.papers_search`: fail closed when the literature provider is absent.
pub async fn papers_search(
    http: &reqwest::Client,
    literature_url: Option<&str>,
    query: &str,
) -> PapersSearchOut {
    let Some(url) = literature_url.map(str::trim).filter(|url| !url.is_empty()) else {
        return PapersSearchOut::Unavailable {
            reason: format!(
                "{LITERATURE_URL_ENV} is not configured: no literature provider exists, so an \
                 empty list would read as \"no literature exists\""
            ),
        };
    };
    let response = match http.post(url).json(&json!({"query": query})).send().await {
        Ok(response) => response,
        Err(error) => {
            return PapersSearchOut::Unavailable {
                reason: transport_reason("the literature provider", &error),
            };
        }
    };
    let status = response.status();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        return PapersSearchOut::Unavailable {
            reason: format!("the literature provider answered HTTP {status}"),
        };
    }
    let hits = body
        .get("results")
        .or_else(|| body.get("hits"))
        .and_then(Value::as_array)
        .cloned()
        .or_else(|| body.as_array().cloned());
    match hits {
        Some(hits) => PapersSearchOut::Found { hits },
        None => PapersSearchOut::Unavailable {
            reason: "the literature provider answered a body this action cannot read".to_owned(),
        },
    }
}

/// The captured page, before it is stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capture {
    /// The URL captured.
    pub url: String,
    /// The page title.
    pub title: String,
    /// The Markdown body.
    pub markdown: String,
    /// The page's links.
    pub links: Vec<String>,
    /// The word count.
    pub word_count: u32,
}

/// The capture core's outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CaptureResult {
    /// A static page with text.
    Captured(Capture),
    /// No static text, or the scraper is unconfigured.
    Unavailable {
        /// Why the page could not be captured.
        reason: String,
    },
}

/// Fetch `url` through the webscraper and keep the static text. A JS-only page is a typed absence,
/// never a retry loop.
pub async fn capture_static(
    http: &reqwest::Client,
    scraper_base: &str,
    url: &str,
) -> CaptureResult {
    if scraper_base.trim().is_empty() {
        return CaptureResult::Unavailable {
            reason: "the webscraper is not configured: no service URL".to_owned(),
        };
    }
    let endpoint = format!("{}/api/scrape/url", scraper_base.trim_end_matches('/'));
    let response = http
        .post(&endpoint)
        .json(&json!({
            "url": url,
            "scraper_type": "auto",
            "screenshot": false,
            "timeout": 60.0
        }))
        .send()
        .await;
    let response = match response {
        Ok(response) => response,
        Err(error) => {
            return CaptureResult::Unavailable {
                reason: transport_reason("the webscraper", &error),
            };
        }
    };
    let status = response.status();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() || body.get("error").is_some() {
        return CaptureResult::Unavailable {
            reason: format!(
                "the webscraper refused {url:?} (HTTP {status}); no substituted source was recorded"
            ),
        };
    }
    let text = body
        .get("text_content")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if text.trim().is_empty() {
        return CaptureResult::Unavailable {
            reason: format!(
                "no static text at {url:?}: the page may need JavaScript; no fabricated capture"
            ),
        };
    }
    let title = body
        .get("title")
        .and_then(Value::as_str)
        .filter(|title| !title.trim().is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| url.to_owned());
    let links = body
        .get("links")
        .and_then(Value::as_array)
        .map(|links| {
            links
                .iter()
                .filter_map(|link| {
                    link.get("url")
                        .or_else(|| link.get("href"))
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                })
                .collect()
        })
        .unwrap_or_default();
    let word_count = text.split_whitespace().count() as u32;
    CaptureResult::Captured(Capture {
        url: url.to_owned(),
        title,
        markdown: text.to_owned(),
        links,
        word_count,
    })
}

/// The content-addressed id a capture is stored under: UUIDv5 over the **tenant**, the URL and the
/// Markdown's sha256. The tenant is part of the name because `document.id` is a global primary key:
/// without it, two tenants capturing the same page would produce the same id and the second insert
/// would collide. A repeat capture of unchanged evidence by the same tenant maps to the same row,
/// so the write is idempotent.
pub fn capture_document_id(capture: &Capture, tenant: TenantId) -> Uuid {
    let content_hash = sha256_hex(capture.markdown.as_bytes());
    let name = format!(
        "conveyor:research.web_capture:{tenant}:{}\n{}",
        capture.url, content_hash
    );
    Uuid::new_v5(&Uuid::NAMESPACE_URL, name.as_bytes())
}

/// The body-only evidence row a capture is stored as. Pure, so a test can assert the row the
/// handler would write without a database.
pub fn document_from_capture(
    capture: &Capture,
    tenant: TenantId,
    actor_id: Uuid,
) -> store::document::NewDocument {
    let content_hash = sha256_hex(capture.markdown.as_bytes());
    store::document::NewDocument {
        id: capture_document_id(capture, tenant),
        project_id: None,
        card_id: None,
        parent_document_id: None,
        kind: "document".to_owned(),
        title: capture.title.clone(),
        status: "active".to_owned(),
        object_key: None,
        content_hash: Some(content_hash),
        body: Some(capture.markdown.clone()),
        external_ref: Some(capture.url.clone()),
        meta: json!({
            "url": capture.url,
            "word_count": capture.word_count,
            "links": capture.links,
        }),
        publishable: false,
        category: Some("evidence".to_owned()),
        unit: None,
        created_by: Some(actor_id),
        updated_by: Some(actor_id),
    }
}

/// `research.artifact_lookup`: the state a claim needs about a PR, file, commit or branch.
pub async fn artifact_lookup(
    github: &GitHub,
    repo: &RepoRef,
    input: &ArtifactLookupIn,
) -> ArtifactLookupOut {
    let reference = input.reference.trim();
    match input.kind {
        ArtifactKind::Pr => {
            let Ok(number) = reference.parse::<u64>() else {
                return ArtifactLookupOut::NotFound {
                    kind: "pr".to_owned(),
                    reference: reference.to_owned(),
                };
            };
            match github.pull(repo, number).await {
                Ok(pull) => {
                    let check_runs = match checks(github, repo, &pull.sha).await {
                        Ok(runs) => runs,
                        Err(reason) => {
                            return ArtifactLookupOut::Unavailable {
                                reason: format!(
                                    "the pull resolved but its check runs could not be read: {reason}"
                                ),
                            };
                        }
                    };
                    ArtifactLookupOut::Found {
                        kind: "pr".to_owned(),
                        reference: number.to_string(),
                        state: if pull.merged {
                            "merged".to_owned()
                        } else {
                            pull.state
                        },
                        sha: pull.sha,
                        merged_at: pull.merged_at,
                        check_runs,
                    }
                }
                Err(GitHubError::NotFound { .. }) => ArtifactLookupOut::NotFound {
                    kind: "pr".to_owned(),
                    reference: reference.to_owned(),
                },
                Err(error) => ArtifactLookupOut::Unavailable {
                    reason: error.to_string(),
                },
            }
        }
        ArtifactKind::Commit => match github.commit_sha(repo, reference).await {
            Ok(sha) => {
                let check_runs = match checks(github, repo, &sha).await {
                    Ok(runs) => runs,
                    Err(reason) => {
                        return ArtifactLookupOut::Unavailable {
                            reason: format!(
                                "the commit resolved but its check runs could not be read: {reason}"
                            ),
                        };
                    }
                };
                ArtifactLookupOut::Found {
                    kind: "commit".to_owned(),
                    reference: reference.to_owned(),
                    state: "committed".to_owned(),
                    sha,
                    merged_at: None,
                    check_runs,
                }
            }
            Err(GitHubError::NotFound { .. }) => ArtifactLookupOut::NotFound {
                kind: "commit".to_owned(),
                reference: reference.to_owned(),
            },
            Err(error) => ArtifactLookupOut::Unavailable {
                reason: error.to_string(),
            },
        },
        ArtifactKind::Branch => match github.branch_head(repo, reference).await {
            Ok(sha) => {
                let check_runs = match checks(github, repo, &sha).await {
                    Ok(runs) => runs,
                    Err(reason) => {
                        return ArtifactLookupOut::Unavailable {
                            reason: format!(
                                "the branch resolved but its check runs could not be read: {reason}"
                            ),
                        };
                    }
                };
                ArtifactLookupOut::Found {
                    kind: "branch".to_owned(),
                    reference: reference.to_owned(),
                    state: "branch".to_owned(),
                    sha,
                    merged_at: None,
                    check_runs,
                }
            }
            Err(GitHubError::NotFound { .. }) => ArtifactLookupOut::NotFound {
                kind: "branch".to_owned(),
                reference: reference.to_owned(),
            },
            Err(error) => ArtifactLookupOut::Unavailable {
                reason: error.to_string(),
            },
        },
        ArtifactKind::File => {
            // A file read must be pinned to a commit; the default branch is a moving ref.
            let Some(pin) = input
                .pin
                .as_deref()
                .map(str::trim)
                .filter(|pin| !pin.is_empty())
            else {
                return ArtifactLookupOut::Unavailable {
                    reason: "a file lookup requires a pin (a full 40-hex sha); a default branch is a moving ref".to_owned(),
                };
            };
            if !is_full_sha(pin) {
                return ArtifactLookupOut::Unavailable {
                    reason: "the file pin must be a full 40-hex sha; a branch is a moving ref"
                        .to_owned(),
                };
            }
            match github.file_at(repo, reference, Some(pin)).await {
                Ok(file) => {
                    let check_runs = match checks(github, repo, pin).await {
                        Ok(runs) => runs,
                        Err(reason) => {
                            return ArtifactLookupOut::Unavailable {
                                reason: format!(
                                    "the file resolved but its commit's check runs could not be read: {reason}"
                                ),
                            };
                        }
                    };
                    ArtifactLookupOut::Found {
                        kind: "file".to_owned(),
                        reference: file.path,
                        state: "present".to_owned(),
                        sha: file.sha,
                        merged_at: None,
                        check_runs,
                    }
                }
                Err(GitHubError::NotFound { .. }) => ArtifactLookupOut::NotFound {
                    kind: "file".to_owned(),
                    reference: reference.to_owned(),
                },
                Err(error) => ArtifactLookupOut::Unavailable {
                    reason: error.to_string(),
                },
            }
        }
    }
}

/// The check runs on a commit. A missing or wrong-shaped payload is an error (the caller turns it
/// into a typed `unavailable`), never a fabricated empty list; a genuinely empty `check_runs` array
/// is `Ok(vec![])` and stays a Found with no checks.
async fn checks(github: &GitHub, repo: &RepoRef, reference: &str) -> Result<Vec<RunCheck>, String> {
    github
        .check_runs(repo, reference)
        .await
        .map(|runs| {
            runs.into_iter()
                .map(|run| RunCheck {
                    name: run.name,
                    status: run.status,
                    conclusion: run.conclusion,
                })
                .collect()
        })
        .map_err(|error| error.to_string())
}

// ── the handlers (one ActionSpec each, through the macro) ───────────────────────────────────

#[crate::action(
    name = "research.repo_snapshot",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_repo_snapshot(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RepoSnapshotIn,
) -> Result<RepoSnapshotOut, ActionError> {
    let Some(github) = github_client(&mut *tx, ctx.tenant).await else {
        return Ok(RepoSnapshotOut::Unavailable {
            reason: format!(
                "GitHub is not configured: the tenant has no {GITHUB_TOKEN_SECRET} secret"
            ),
        });
    };
    let Some(repo) = parse_repo(&input.repo) else {
        return Ok(RepoSnapshotOut::Unavailable {
            reason: "the repository must be owner/name or a github.com URL".to_owned(),
        });
    };
    Ok(repo_snapshot(&github, &repo, &input.ref_name, &input.paths).await)
}

#[crate::action(
    name = "research.repo_read",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_repo_read(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RepoReadIn,
) -> Result<RepoReadOut, ActionError> {
    if !allowed_path(&input.path) {
        return Ok(RepoReadOut::Refused {
            path: input.path,
            reason: format!("the path is outside the research allow-list ({RESEARCH_PREFIX})"),
        });
    }
    if !is_full_sha(&input.commit) {
        return Ok(RepoReadOut::Refused {
            path: input.path,
            reason: "commit must be a full 40-hex sha; a branch is a moving ref and is refused"
                .to_owned(),
        });
    }
    let Some(github) = github_client(&mut *tx, ctx.tenant).await else {
        return Ok(RepoReadOut::Unavailable {
            reason: format!(
                "GitHub is not configured: the tenant has no {GITHUB_TOKEN_SECRET} secret"
            ),
        });
    };
    let Some(repo) = parse_repo(&input.repo) else {
        return Ok(RepoReadOut::Unavailable {
            reason: "the repository must be owner/name or a github.com URL".to_owned(),
        });
    };
    Ok(repo_read(&github, &repo, &input.commit, &input.path).await)
}

#[crate::action(
    name = "research.book_query",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_book_query(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookQueryIn,
) -> Result<BookQueryOut, ActionError> {
    let Some(strata) = Strata::from_env() else {
        return Ok(BookQueryOut::Unavailable {
            reason: "strata-rag is not configured (CONVEYOR_STRATA_RAG_URL)".to_owned(),
        });
    };
    let token = match store::secret::open_named_tx(&mut *tx, ctx.tenant, RAG_TOKEN_SECRET).await {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(token) if !token.trim().is_empty() => token.trim().to_owned(),
            _ => {
                return Ok(BookQueryOut::Unavailable {
                    reason: format!("the tenant's {RAG_TOKEN_SECRET} is not a bearer token"),
                });
            }
        },
        Err(_) => {
            return Ok(BookQueryOut::Unavailable {
                reason: format!(
                    "the tenant has no {RAG_TOKEN_SECRET} secret; the shelf cannot be asked"
                ),
            });
        }
    };
    let leaf_ids = if input.leaf_ids.is_empty() {
        env_nonempty(BOOKS_LEAF_ENV).into_iter().collect()
    } else {
        input.leaf_ids
    };
    Ok(book_query(
        &strata,
        &token,
        ctx.tenant,
        &input.query,
        &input.source_ids,
        &leaf_ids,
        input.top_k.unwrap_or(8),
    )
    .await)
}

#[crate::action(
    name = "research.media_search",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_media_search(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MediaSearchIn,
) -> Result<MediaSearchOut, ActionError> {
    let base = first_env(&[MEDIA_URL_ENV, MEDIA_URL_FALLBACK]).unwrap_or_default();
    let token = media_token(&mut *tx, ctx.tenant).await;
    let http = research_http(Duration::from_secs(30));
    Ok(media_search(
        &http,
        &base,
        token.as_deref(),
        &input.query,
        input.limit.unwrap_or(20),
    )
    .await)
}

#[crate::action(
    name = "research.media_transcript",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_media_transcript(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MediaTranscriptIn,
) -> Result<MediaTranscriptOut, ActionError> {
    let base = first_env(&[MEDIA_URL_ENV, MEDIA_URL_FALLBACK]).unwrap_or_default();
    let token = media_token(&mut *tx, ctx.tenant).await;
    let http = research_http(Duration::from_secs(30));
    Ok(media_transcript(&http, &base, token.as_deref(), &input.item_id).await)
}

#[crate::action(
    name = "research.papers_search",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_papers_search(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: PapersSearchIn,
) -> Result<PapersSearchOut, ActionError> {
    let url = env_nonempty(LITERATURE_URL_ENV);
    let http = research_http(Duration::from_secs(30));
    Ok(papers_search(&http, url.as_deref(), &input.query).await)
}

#[crate::action(
    name = "research.web_capture",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_web_capture(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WebCaptureIn,
) -> Result<WebCaptureOut, ActionError> {
    let Some(base) = first_env(&[SCRAPER_URL_ENV, SCRAPER_URL_FALLBACK]) else {
        return Ok(WebCaptureOut::Unavailable {
            reason: "the webscraper is not configured".to_owned(),
        });
    };
    let http = research_http(Duration::from_secs(120));
    let capture = match capture_static(&http, &base, &input.url).await {
        CaptureResult::Captured(capture) => capture,
        CaptureResult::Unavailable { reason } => return Ok(WebCaptureOut::Unavailable { reason }),
    };
    let document = document_from_capture(&capture, ctx.tenant, ctx.actor_id);
    // The document id is content-addressed (tenant + URL + Markdown hash), so a repeat capture of
    // unchanged evidence resolves to the same row instead of duplicating it.
    if let Some(existing) = store::document::get_document_tx(&mut *tx, ctx.tenant, document.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "research.web_capture: read the existing document");
            ActionError::internal()
        })?
    {
        return Ok(WebCaptureOut::Found {
            document_id: existing.id.to_string(),
            title: existing.title,
            links: capture.links,
            word_count: capture.word_count,
        });
    }
    let stored = store_capture(&mut *tx, ctx.tenant, &document).await?;
    Ok(WebCaptureOut::Found {
        document_id: stored.id.to_string(),
        title: capture.title,
        links: capture.links,
        word_count: capture.word_count,
    })
}

/// Insert the captured document, tolerating the same-tenant get→insert race: the INSERT runs in a
/// savepoint, so a unique violation is rolled back to it and the winner's row is read instead.
///
/// PostgreSQL aborts a transaction on any statement error, so a bare retry without a savepoint
/// would fail with "current transaction is aborted" rather than return a typed result.
async fn store_capture(
    conn: &mut PgConnection,
    tenant: TenantId,
    document: &store::document::NewDocument,
) -> Result<store::document::DocumentRecord, ActionError> {
    sqlx::query("SAVEPOINT research_web_capture")
        .execute(&mut *conn)
        .await
        .map_err(|error| {
            tracing::error!(%error, "research.web_capture: open the insert savepoint");
            ActionError::internal()
        })?;
    match store::document::create_document_tx(&mut *conn, tenant, document).await {
        Ok(created) => {
            sqlx::query("RELEASE SAVEPOINT research_web_capture")
                .execute(&mut *conn)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "research.web_capture: release the insert savepoint");
                    ActionError::internal()
                })?;
            Ok(created)
        }
        Err(store::document::DocumentStoreError::Database(error))
            if is_unique_violation(&error) =>
        {
            // The INSERT aborted; undo it and read the row a concurrent identical capture wrote.
            sqlx::query("ROLLBACK TO SAVEPOINT research_web_capture")
                .execute(&mut *conn)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "research.web_capture: roll back the raced insert");
                    ActionError::internal()
                })?;
            match store::document::get_document_tx(&mut *conn, tenant, document.id).await {
                Ok(Some(existing)) => Ok(existing),
                Ok(None) => {
                    tracing::error!("research.web_capture: the raced insert left no row");
                    Err(ActionError::internal())
                }
                Err(error) => {
                    tracing::error!(%error, "research.web_capture: re-read the raced row");
                    Err(ActionError::internal())
                }
            }
        }
        Err(error) => {
            tracing::error!(%error, "research.web_capture: store the captured document");
            Err(ActionError::internal())
        }
    }
}

/// Whether a database error is a unique-key violation (SQLSTATE 23505).
fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|database| database.code())
        .is_some_and(|code| code.as_ref() == "23505")
}

#[crate::action(
    name = "research.artifact_lookup",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_artifact_lookup(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ArtifactLookupIn,
) -> Result<ArtifactLookupOut, ActionError> {
    let Some(github) = github_client(&mut *tx, ctx.tenant).await else {
        return Ok(ArtifactLookupOut::Unavailable {
            reason: format!(
                "GitHub is not configured: the tenant has no {GITHUB_TOKEN_SECRET} secret"
            ),
        });
    };
    let Some(repo) = parse_repo(&input.repo) else {
        return Ok(ArtifactLookupOut::Unavailable {
            reason: "the repository must be owner/name or a github.com URL".to_owned(),
        });
    };
    Ok(artifact_lookup(&github, &repo, &input).await)
}

// ── the configuration plumbing ─────────────────────────────────────────────────────────────

/// Build the GitHub read client from the tenant's sealed token, or the platform env token.
async fn github_client(conn: &mut PgConnection, tenant: TenantId) -> Option<GitHub> {
    // The tenant's own sealed token only. A platform fallback would let one tenant read any repo a
    // shared credential can reach, so there is deliberately none.
    let token = match store::secret::open_named_tx(&mut *conn, tenant, GITHUB_TOKEN_SECRET).await {
        Ok(bytes) => String::from_utf8(bytes)
            .ok()
            .map(|token| token.trim().to_owned())
            .filter(|token| !token.is_empty()),
        Err(_) => None,
    };
    let token = token?;
    // `GitHub::new` reads `CONVEYOR_GITHUB_API_BASE` (the test stub) or the public API.
    GitHub::new(token).ok()
}

/// The media licence bearer: the tenant's sealed `licence.token`, else the env fallback.
async fn media_token(conn: &mut PgConnection, tenant: TenantId) -> Option<String> {
    let sealed = match store::secret::open_named_tx(&mut *conn, tenant, LICENCE_TOKEN_SECRET).await
    {
        Ok(bytes) => bearer_from_bytes(bytes),
        Err(_) => None,
    };
    sealed.or_else(|| env_nonempty(MEDIA_TOKEN_ENV))
}

/// A sealed secret's bearer: raw text, or the licences API's `{"token": "..."}` envelope.
fn bearer_from_bytes(bytes: Vec<u8>) -> Option<String> {
    let text = String::from_utf8(bytes).ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with('{') {
        return serde_json::from_str::<Value>(trimmed)
            .ok()
            .and_then(|value| {
                value
                    .get("token")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .filter(|token| !token.trim().is_empty());
    }
    Some(text)
}

/// A usable bearer: present and non-empty.
fn usable_token(token: Option<&str>) -> Option<&str> {
    token.map(str::trim).filter(|token| !token.is_empty())
}

/// A bounded HTTP client: no research transport may outlive `timeout`.
pub fn research_http(timeout: Duration) -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(timeout)
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

/// A transport failure's typed reason, naming a timeout distinctly from unreachability.
fn transport_reason(label: &str, error: &reqwest::Error) -> String {
    if error.is_timeout() {
        format!("{label} timed out: {error}")
    } else {
        format!("{label} could not be reached: {error}")
    }
}

/// The first non-empty environment variable in `names`.
fn first_env(names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| env_nonempty(name))
}

/// One environment variable's value, trimmed and non-empty.
fn env_nonempty(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

/// The sha256 of `bytes`, lowercase hex.
fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// Percent-encode one path/query component, keeping RFC 3986's unreserved set.
fn encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(char::from(byte));
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input<T: serde::de::DeserializeOwned>(value: Value) -> Option<T> {
        serde_json::from_value(value).ok()
    }

    fn tenant(seed: u128) -> TenantId {
        TenantId::from_uuid(Uuid::from_u128(seed)).expect("a non-nil tenant")
    }

    #[test]
    fn every_input_refuses_an_unknown_field() {
        // A closed schema is the contract: an unmodelled field is refused, never silently dropped.
        assert!(
            input::<RepoSnapshotIn>(json!({"repo": "o/r", "ref": "main", "extra": 1})).is_none()
        );
        assert!(
            input::<RepoReadIn>(
                json!({"repo": "o/r", "commit": "c", "path": "docs/blog/x", "extra": 1})
            )
            .is_none()
        );
        assert!(input::<BookQueryIn>(json!({"query": "q", "tenant": "forged"})).is_none());
        assert!(input::<MediaSearchIn>(json!({"query": "q", "extra": 1})).is_none());
        assert!(input::<MediaTranscriptIn>(json!({"item_id": "i", "extra": 1})).is_none());
        assert!(input::<PapersSearchIn>(json!({"query": "q", "extra": 1})).is_none());
        assert!(input::<WebCaptureIn>(json!({"url": "u", "extra": 1})).is_none());
        assert!(
            input::<ArtifactLookupIn>(
                json!({"repo": "o/r", "kind": "pr", "reference": "1", "extra": 1})
            )
            .is_none()
        );
    }

    #[test]
    fn a_repo_accepts_owner_name_and_a_url() {
        assert_eq!(parse_repo("o/r").expect("slug").slug(), "o/r");
        assert_eq!(
            parse_repo("https://github.com/nonagenticai/conveyor")
                .expect("url")
                .slug(),
            "nonagenticai/conveyor"
        );
        assert!(parse_repo("not a repo").is_none());
    }

    #[test]
    fn only_the_research_subtree_is_readable() {
        assert!(allowed_path("docs/blog/sources.toml"));
        assert!(allowed_path("docs/blog/templates/article.html"));
        assert!(!allowed_path("src/main.rs"));
        assert!(!allowed_path("docs/other/file.md"));
    }

    #[test]
    fn a_book_hit_carries_its_page_span() {
        let rows = json!([{
            "title": "A Book",
            "source": "edition-1",
            "page_start": 12,
            "page_end": 14,
            "text": "passage"
        }]);
        let hits = book_hits(rows.as_array().expect("an array"));
        assert_eq!(
            hits,
            vec![BookHit {
                title: "A Book".to_owned(),
                source: "edition-1".to_owned(),
                page_start: 12,
                page_end: 14,
                text: "passage".to_owned(),
            }]
        );
        // A metadata-carried span is read too; a missing span is 0, never invented.
        let meta_rows = json!([{"source": "e", "metadata": {"page_start": 3}}]);
        let meta = book_hits(meta_rows.as_array().expect("an array"));
        assert_eq!((meta[0].page_start, meta[0].page_end), (3, 0));
        // An empty array is a genuine no-hits answer, distinct from an unavailable payload.
        assert!(book_hits(&[]).is_empty());
    }

    #[test]
    fn a_request_sha_is_a_full_sha_and_nothing_else() {
        assert!(is_full_sha("a1b2c3d4e5f60718293a4b5c6d7e8f9012345678"));
        assert!(!is_full_sha("main"));
        assert!(!is_full_sha("a1b2c3d4"));
        assert!(!is_full_sha(""));
        assert!(!is_full_sha("g1b2c3d4e5f60718293a4b5c6d7e8f9012345678"));
    }

    #[test]
    fn the_capture_is_stored_with_its_markdown_body() {
        let capture = Capture {
            url: "https://example.test/page".to_owned(),
            title: "Page".to_owned(),
            markdown: "# Hello\n\nworld".to_owned(),
            links: vec!["https://example.test/a".to_owned()],
            word_count: 3,
        };
        let document = document_from_capture(&capture, tenant(42), Uuid::now_v7());
        assert_eq!(document.kind, "document");
        assert_eq!(document.status, "active");
        assert_eq!(document.body.as_deref(), Some("# Hello\n\nworld"));
        assert_eq!(
            document.content_hash.as_deref(),
            Some(sha256_hex(b"# Hello\n\nworld").as_str())
        );
        assert_eq!(
            document.external_ref.as_deref(),
            Some("https://example.test/page")
        );
        assert_eq!(document.meta["word_count"], 3);
        // The id is content-addressed: a repeat capture maps to the same row.
        let again = document_from_capture(&capture, tenant(42), Uuid::now_v7());
        assert_eq!(document.id, again.id);
        assert_eq!(document.id, capture_document_id(&capture, tenant(42)));
        // A changed body changes the id, so new evidence is a new row.
        let mut changed = capture.clone();
        changed.markdown.push_str("\nmore");
        assert_ne!(
            capture_document_id(&capture, tenant(42)),
            capture_document_id(&changed, tenant(42))
        );
    }

    #[test]
    fn a_capture_id_is_tenant_scoped() {
        let capture = Capture {
            url: "https://example.test/page".to_owned(),
            title: "Page".to_owned(),
            markdown: "# Hello\n\nworld".to_owned(),
            links: Vec::new(),
            word_count: 3,
        };
        let first = capture_document_id(&capture, tenant(42));
        let second = capture_document_id(&capture, tenant(43));
        assert_ne!(
            first, second,
            "two tenants capturing the same page must not share a document id"
        );
        assert_eq!(
            first,
            capture_document_id(&capture, tenant(42)),
            "a same-tenant repeat stays idempotent"
        );
        // Distinct ids are distinct primary keys, so neither tenant's insert can collide.
    }

    #[test]
    fn a_sealed_bearer_may_be_raw_or_the_licence_envelope() {
        assert_eq!(bearer_from_bytes(b"raw".to_vec()).as_deref(), Some("raw"));
        assert_eq!(
            bearer_from_bytes(br#"{"token":"minted"}"#.to_vec()).as_deref(),
            Some("minted")
        );
        assert_eq!(
            bearer_from_bytes(br#"{"expires_at":"later"}"#.to_vec()),
            None
        );
        assert_eq!(bearer_from_bytes(Vec::new()), None);
    }
}
