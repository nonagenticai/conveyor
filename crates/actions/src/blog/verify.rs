#![forbid(unsafe_code)]
//! `blog.verify_retrieval` — prove a merged article is served, indexed and cited, from a run
//! pinned to the merge commit.
//!
//! This is a **second run**, started only after the PR is merged. It reads the merged tree at the
//! merge SHA GitHub reports (never the branch head or the PR head), checks the four publish paths
//! and `dist/sitemap.xml`, fires the knowledge resync, and — on a later bounded re-query — reads
//! the resync run to a terminal state and asks the site chat a question the article answers.
//!
//! **Fire-and-stop.** Conveyor has no merge event and no webhook. The first call fires the resync
//! and returns `UNVERIFIED` with the run id; it never parks on a poll, because the agent loop's
//! 1200 s ceiling (`crates/workflow/src/agent.rs`) would fail a parked run typed. A queued or
//! running resync is `UNVERIFIED`, never a pass. Only a terminal-successful run *and* a site-chat
//! answer that states this article's argument and cites this page produce `verified`.
//!
//! The resync run-read route and the chat request shape are open questions in the B07 plan; they
//! are isolated here (`resync_run_url`, `chat_request`) so a later contract pins them in one place.

use std::time::Duration;

use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::github::{GitHub, RepoRef};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The knowledge resync route (§8). `202` and `409` are success.
fn resync_url(base: &str, source_id: &str) -> String {
    format!(
        "{}/api/internal/knowledge/sources/{source_id}/resync",
        base.trim_end_matches('/')
    )
}

/// The resync run-status route. The plan's open question #2 names no read; this is the default
/// B07 records until care-bus pins it.
fn resync_run_url(base: &str, run_id: &str) -> String {
    format!(
        "{}/api/internal/knowledge/resync/runs/{run_id}",
        base.trim_end_matches('/')
    )
}

/// The site chat request. Kept as one function so a contract change is one edit.
fn chat_request(question: &str, tenant: &str) -> serde_json::Value {
    serde_json::json!({ "question": question, "tenant_id": tenant })
}

/// A terminal run status: the run has stopped. Anything else keeps verification pending.
fn run_terminal(status: &str) -> bool {
    matches!(
        status,
        "succeeded" | "success" | "completed" | "failed" | "cancelled" | "dead" | "error"
    )
}

/// A terminal run that actually succeeded. A failed run is terminal but never a pass.
fn run_succeeded(status: &str) -> bool {
    matches!(status, "succeeded" | "success" | "completed")
}

/// The site chat check: the question and the argument phrase the answer must state.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChatCheckIn {
    /// The site chat URL.
    pub url: String,
    /// The question the article answers.
    pub question: String,
    /// A phrase the answer must contain (this article's argument).
    pub argument: String,
}

/// `blog.verify_retrieval` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VerifyRetrievalIn {
    /// The `repository` row the merged PR lives in.
    pub repository_id: Uuid,
    /// The PR number whose merge is verified.
    pub pr_number: u64,
    /// The article slug (the four publish paths derive from it).
    pub slug: String,
    /// The canonical page URL the sitemap must carry and the answer must cite.
    pub page_url: String,
    /// The `site-blog` knowledge source id.
    pub knowledge_source_id: String,
    /// The knowledge service base URL.
    pub site_base: String,
    /// The sealed tenant secret (by name) whose value is the service bearer.
    pub bearer_secret: String,
    /// The site chat check; without it the run can prove the tree and resync but not the
    /// citation, and it records `UNVERIFIED` rather than claiming success.
    #[serde(default)]
    pub chat: Option<ChatCheckIn>,
    /// A resync run id from an earlier fire. Present ⇒ this is the bounded re-query.
    #[serde(default)]
    pub resync_run_id: Option<String>,
    /// The merge commit SHA the `blog.verify_start` entry read from `blog.pr_status`. When set,
    /// verification is pinned to this SHA and refuses if GitHub now reports a different merge
    /// commit (the PR moved); absent reads the merge SHA from the PR itself.
    #[serde(default)]
    pub merge_sha: Option<String>,
}

/// One publish path's presence in the merged tree.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct FileCheckOut {
    /// The repository path.
    pub path: String,
    /// Whether the merged tree at the merge SHA contains it.
    pub present: bool,
}

/// The resync POST's outcome.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct ResyncCheckOut {
    /// `true` for `202` or `409`.
    pub accepted: bool,
    /// The HTTP status.
    pub status: u16,
    /// The run id the service returned, when it named one.
    pub run_id: Option<String>,
}

/// The resync run's state.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct RunCheckOut {
    /// The run id.
    pub id: String,
    /// The status the service reported.
    pub status: String,
    /// Whether the run has stopped.
    pub terminal: bool,
}

/// The citation check.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct CitationCheckOut {
    /// The answer's `sources[]` (or text) names this page.
    pub cited_this_page: bool,
    /// The answer states this article's argument.
    pub states_argument: bool,
}

/// `blog.verify_retrieval` output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct VerifyRetrievalOut {
    /// `verified` or `unverified`.
    pub status: String,
    /// Whether the PR is merged.
    pub merged: bool,
    /// The merge commit SHA the run is pinned to; `null` only on a refusal.
    pub evidence_sha: Option<String>,
    /// Each publish path and whether it is present.
    pub files: Vec<FileCheckOut>,
    /// The publish paths missing from the merged tree.
    pub missing: Vec<String>,
    /// Whether `dist/sitemap.xml` carries the canonical page URL.
    pub sitemap: bool,
    /// The resync POST, when this call fired one.
    pub resync: Option<ResyncCheckOut>,
    /// The resync run, when this call re-queried one.
    pub run: Option<RunCheckOut>,
    /// The citation check, when this call ran one.
    pub citation: Option<CitationCheckOut>,
    /// Why the result is unverified, when it is.
    pub reason: Option<String>,
}

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![crate::spec::FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

fn unverified(
    evidence_sha: String,
    files: Vec<FileCheckOut>,
    missing: Vec<String>,
    sitemap: bool,
    reason: &str,
) -> VerifyRetrievalOut {
    VerifyRetrievalOut {
        status: "unverified".to_owned(),
        merged: true,
        evidence_sha: Some(evidence_sha),
        files,
        missing,
        sitemap,
        resync: None,
        run: None,
        citation: None,
        reason: Some(reason.to_owned()),
    }
}

/// The site's authenticated HTTP client.
struct Site {
    client: reqwest::Client,
    base: String,
    bearer: String,
    tenant: String,
}

impl Site {
    fn new(base: &str, bearer: String, tenant: String) -> Result<Self, ActionError> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .map_err(|error| {
                tracing::error!(%error, "blog.verify_retrieval: build the site client");
                ActionError::internal()
            })?;
        Ok(Self {
            client,
            base: base.trim_end_matches('/').to_owned(),
            bearer,
            tenant,
        })
    }

    fn authorized(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        request
            .header("Authorization", format!("Bearer {}", self.bearer))
            .header("X-Active-Tenant-Id", &self.tenant)
    }

    /// Fire the resync; `202` and `409` are success. Returns the status and the run id, if named.
    async fn resync(&self, source_id: &str) -> Result<(u16, Option<String>), ActionError> {
        let response = self
            .authorized(self.client.post(resync_url(&self.base, source_id)))
            .json(&serde_json::json!({}))
            .send()
            .await
            .map_err(|error| {
                ActionError::new(
                    502,
                    "site_unavailable",
                    format!("the knowledge resync call failed: {error}"),
                )
            })?;
        let status = response.status().as_u16();
        let body = response
            .json::<serde_json::Value>()
            .await
            .unwrap_or_default();
        let run_id = body
            .get("run_id")
            .or_else(|| body.get("id"))
            .or_else(|| body.get("job_id"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .or_else(|| {
                body.pointer("/data/run_id")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned)
            });
        Ok((status, run_id))
    }

    /// Read a resync run's status.
    async fn run(&self, run_id: &str) -> Result<String, ActionError> {
        let response = self
            .authorized(self.client.get(resync_run_url(&self.base, run_id)))
            .send()
            .await
            .map_err(|error| {
                ActionError::new(
                    502,
                    "site_unavailable",
                    format!("the resync run read failed: {error}"),
                )
            })?;
        if !response.status().is_success() {
            return Err(ActionError::new(
                502,
                "site_unavailable",
                format!("the resync run read answered {}", response.status()),
            ));
        }
        let body = response
            .json::<serde_json::Value>()
            .await
            .unwrap_or_default();
        body.get("status")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                ActionError::new(502, "site_protocol", "the resync run answer has no status")
            })
    }

    /// Ask the site chat and return the answer document.
    async fn chat(&self, url: &str, question: &str) -> Result<serde_json::Value, ActionError> {
        let response = self
            .authorized(self.client.post(url))
            .json(&chat_request(question, &self.tenant))
            .send()
            .await
            .map_err(|error| {
                ActionError::new(
                    502,
                    "site_unavailable",
                    format!("the site chat call failed: {error}"),
                )
            })?;
        if !response.status().is_success() {
            return Err(ActionError::new(
                502,
                "site_unavailable",
                format!("the site chat answered {}", response.status()),
            ));
        }
        response.json::<serde_json::Value>().await.map_err(|error| {
            ActionError::new(
                502,
                "site_protocol",
                format!("the site chat answer is unreadable: {error}"),
            )
        })
    }
}

/// Verify a merged article's retrieval. See the module docs for the fire-and-stop split.
#[crate::action(
    name = "blog.verify_retrieval",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_verify_retrieval(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: VerifyRetrievalIn,
) -> Result<HandlerOutput<VerifyRetrievalOut>, ActionError> {
    verify_retrieval_core(&mut *tx, &ctx, input).await
}

/// The verification core shared by `blog.verify_retrieval` and the `blog.verify_start` entry:
/// verify a merged article's retrieval from a run pinned to the merge SHA.
pub(crate) async fn verify_retrieval_core(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: VerifyRetrievalIn,
) -> Result<HandlerOutput<VerifyRetrievalOut>, ActionError> {
    let action = "blog.verify_retrieval";
    if input.slug.trim().is_empty() || input.slug.contains('/') {
        return Err(invalid(
            "slug",
            "invalid_slug",
            "the slug is a path segment",
        ));
    }
    if input.knowledge_source_id.trim().is_empty() || input.knowledge_source_id.contains('/') {
        return Err(invalid(
            "knowledge_source_id",
            "invalid_source_id",
            "the source id is a path segment",
        ));
    }
    if input.page_url.trim().is_empty() {
        return Err(invalid(
            "page_url",
            "required",
            "the canonical page URL is required",
        ));
    }

    let repository =
        store::repository::get_repository_tx(&mut *tx, ctx.tenant, input.repository_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "blog.verify_retrieval: read repository");
                ActionError::internal()
            })?
            .ok_or_else(|| ActionError::resource_not_found("such repository"))?;
    let repo = RepoRef::parse(&repository.url).ok_or_else(|| {
        ActionError::new(
            422,
            "publish_not_configured",
            "the repository URL is not a GitHub repository",
        )
    })?;
    let token = ctx
        .sources
        .github_read_token
        .as_deref()
        .filter(|token| !token.trim().is_empty())
        .ok_or_else(|| {
            ActionError::new(
                503,
                "github_unconfigured",
                "GITHUB_READ_TOKEN is not configured for this deployment",
            )
        })?;
    let github = GitHub::with_api(token, &ctx.sources.github_api_base)
        .map_err(|error| crate::blog::github_failure(action, error))?;

    // The PR must be merged, and verification is pinned to the merge commit GitHub reports.
    let pull = github
        .get_pull(&repo, input.pr_number)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let merge_sha = match (pull.merged, pull.merge_commit_sha) {
        (true, Some(sha)) if !sha.is_empty() => sha,
        _ => {
            return Err(ActionError::new(
                409,
                "pr_not_merged",
                format!(
                    "PR #{} is not merged (merged=false); verification is a second run after merge and has no evidence SHA",
                    input.pr_number
                ),
            ));
        }
    };
    if let Some(expected) = input
        .merge_sha
        .as_deref()
        .map(str::trim)
        .filter(|sha| !sha.is_empty())
        && expected != merge_sha
    {
        return Err(ActionError::new(
            409,
            "merge_sha_moved",
            format!(
                "PR #{} now reports merge SHA {merge_sha}, not the pinned {expected}; re-read                  `blog.pr_status` before verifying",
                input.pr_number
            ),
        ));
    }

    // Read the merged tree at the merge SHA.
    let tree_sha = github
        .commit_tree(&repo, &merge_sha)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let remote = github
        .tree(&repo, &tree_sha)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let by_path: std::collections::BTreeMap<&str, &str> = remote
        .iter()
        .map(|entry| (entry.path.as_str(), entry.sha.as_str()))
        .collect();
    // The three article artefacts plus the sitemap. The sitemap is read, not required to be one of
    // the publish paths, so it is checked separately below.
    let required = [
        format!("blog/{}.html", input.slug),
        format!("docs/blog/research/{}.toml", input.slug),
        format!("assets/og/blog-{}.png", input.slug),
    ];
    let mut files = Vec::with_capacity(required.len());
    let mut missing = Vec::new();
    for path in &required {
        let present = by_path.contains_key(path.as_str());
        if !present {
            missing.push(path.clone());
        }
        files.push(FileCheckOut {
            path: path.clone(),
            present,
        });
    }
    // The canonical URL must be in the merged tree's sitemap; a page served but absent from the
    // sitemap is invisible to every later refresh (§8).
    let sitemap = match by_path.get("dist/sitemap.xml") {
        None => false,
        Some(sha) => {
            let bytes = github
                .blob(&repo, sha)
                .await
                .map_err(|error| crate::blog::github_failure(action, error))?;
            String::from_utf8_lossy(&bytes).contains(input.page_url.as_str())
        }
    };

    if missing
        .iter()
        .any(|path| path.ends_with(".html") || path.ends_with(".toml") || path.ends_with(".png"))
    {
        return Ok(HandlerOutput::ok(unverified(
            merge_sha,
            files,
            missing,
            sitemap,
            "tree_incomplete",
        )));
    }

    // The site client: the bearer is a sealed tenant secret, never an input value.
    let bearer = store::secret::open_named_tx(&mut *tx, ctx.tenant, &input.bearer_secret)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "blog.verify_retrieval: open the site bearer");
            ActionError::new(
                503,
                "site_credential_unavailable",
                "the site service bearer cannot be opened",
            )
        })?;
    let bearer = String::from_utf8(bearer)
        .map_err(|_| {
            ActionError::new(
                422,
                "site_credential_invalid",
                "the site bearer is not UTF-8",
            )
        })?
        .trim()
        .to_owned();
    let site = Site::new(&input.site_base, bearer, ctx.tenant.as_uuid().to_string())?;

    let Some(run_id) = input.resync_run_id.as_deref() else {
        // Fire step: post the resync and stop. A 202 or 409 is the only accepted answer.
        let (status, run_id) = site.resync(&input.knowledge_source_id).await?;
        if status != 202 && status != 409 {
            return Err(ActionError::new(
                502,
                "resync_refused",
                format!("the resync answered {status}; only 202 and 409 are success"),
            ));
        }
        let mut out = unverified(merge_sha, files, missing, sitemap, "resync_queued");
        out.resync = Some(ResyncCheckOut {
            accepted: true,
            status,
            run_id,
        });
        return Ok(HandlerOutput::ok(out));
    };

    // Bounded re-query: the run must be terminal and succeeded before anything else counts.
    let status = site.run(run_id).await?;
    let terminal = run_terminal(&status);
    let mut out = if !terminal {
        unverified(merge_sha, files, missing, sitemap, "run_pending")
    } else if !run_succeeded(&status) {
        unverified(merge_sha, files, missing, sitemap, "run_failed")
    } else {
        unverified(merge_sha, files, missing, sitemap, "run_succeeded")
    };
    out.run = Some(RunCheckOut {
        id: run_id.to_owned(),
        status: status.clone(),
        terminal,
    });
    if !terminal || !run_succeeded(&status) {
        return Ok(HandlerOutput::ok(out));
    }
    if !sitemap {
        out.reason = Some("sitemap_absent".to_owned());
        return Ok(HandlerOutput::ok(out));
    }
    let Some(chat) = input.chat.as_ref() else {
        out.reason = Some("citation_unchecked".to_owned());
        return Ok(HandlerOutput::ok(out));
    };
    let answer = site.chat(&chat.url, &chat.question).await?;
    let (cited, states) = citation(&answer, &input.page_url, &chat.argument);
    out.citation = Some(CitationCheckOut {
        cited_this_page: cited,
        states_argument: states,
    });
    if cited && states {
        out.status = "verified".to_owned();
        out.reason = None;
    } else {
        out.reason = Some(if !cited {
            "citation_not_this_page".to_owned()
        } else {
            "argument_not_stated".to_owned()
        });
    }
    Ok(HandlerOutput::ok(out))
}

/// Check the answer's `sources[]` URL and the argument phrase.
///
/// The answer text renders `[1]`, not the URL (care-bus #113), so the check is the cited content
/// and the `sources[]` URL, never a rendered link. The URL may also appear in the text; either is
/// a citation of this page.
fn citation(answer: &serde_json::Value, page_url: &str, argument: &str) -> (bool, bool) {
    let answer_text = answer
        .get("answer")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let cited = answer
        .get("sources")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|sources| {
            sources.iter().any(|source| {
                source
                    .get("url")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|url| url.contains(page_url))
            })
        })
        || answer_text.contains(page_url);
    let lowered = answer_text.to_lowercase();
    let needle = argument.trim().to_lowercase();
    let states = !needle.is_empty() && lowered.contains(needle.as_str());
    (cited, states)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_queued_run_is_not_terminal() {
        assert!(!run_terminal("queued"));
        assert!(!run_terminal("running"));
        assert!(run_terminal("succeeded"));
        assert!(run_terminal("failed"));
    }

    #[test]
    fn a_failed_run_is_terminal_but_not_a_success() {
        assert!(run_terminal("failed"));
        assert!(!run_succeeded("failed"));
    }

    #[test]
    fn a_cited_page_and_stated_argument_pass() {
        let answer = serde_json::json!({
            "answer": "The branch carries one commit and one pull request.",
            "sources": [{"url": "https://example.test/blog/x"}],
        });
        let (cited, states) = citation(
            &answer,
            "https://example.test/blog/x",
            "one commit and one pull request",
        );
        assert!(cited);
        assert!(states);
    }

    #[test]
    fn a_different_cited_page_fails() {
        let answer = serde_json::json!({
            "answer": "The branch carries one commit.",
            "sources": [{"url": "https://example.test/blog/elsewhere"}],
        });
        let (cited, _) = citation(&answer, "https://example.test/blog/x", "one commit");
        assert!(!cited);
    }
}
