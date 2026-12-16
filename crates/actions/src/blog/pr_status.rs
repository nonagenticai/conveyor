#![forbid(unsafe_code)]
//! `blog.pr_status` — the PR's merge state and each check run's conclusion.
//!
//! The build gate is the PR's own check runs (the homepage `make verify` runs in GitHub; conveyor
//! runs no Python). A check that has not completed is reported as `pending`, never as `success`,
//! and so is a completed check whose conclusion GitHub has not filled in yet: an unfinished build
//! must not be read as green.

use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::github::{GitHub, RepoRef};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// `blog.pr_status` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlogPrStatusIn {
    /// The `repository` row the PR lives in.
    pub repository_id: Uuid,
    /// The PR number.
    pub pr_number: u64,
}

/// One check run, normalized so an unfinished check can never read as success.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct PrCheckOut {
    /// The check's name.
    pub name: String,
    /// `queued | in_progress | completed`.
    pub status: String,
    /// `success | failure | neutral | …`, or `pending` while the check is unfinished.
    pub conclusion: String,
}

/// `blog.pr_status` output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct BlogPrStatusOut {
    /// The PR number.
    pub number: u64,
    /// `open` or `closed`.
    pub state: String,
    /// Whether the PR is merged.
    pub merged: bool,
    /// The merge commit SHA; `null` until merged.
    pub merged_sha: Option<String>,
    /// The head commit the checks run on.
    pub head_sha: String,
    /// Every check run on the head commit.
    pub checks: Vec<PrCheckOut>,
    /// `true` when any check is still pending.
    pub pending: bool,
}

/// Normalize a check: unfinished (or a completed check with no conclusion) is `pending`.
fn normalize_check(check: crate::integrations::github::CheckRun) -> PrCheckOut {
    let conclusion = match (check.status.as_str(), check.conclusion.as_deref()) {
        ("completed", Some(conclusion)) => conclusion.to_owned(),
        _ => "pending".to_owned(),
    };
    PrCheckOut {
        name: check.name,
        status: check.status,
        conclusion,
    }
}

/// Read one PR and its head commit's check runs.
#[crate::action(
    name = "blog.pr_status",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_pr_status(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BlogPrStatusIn,
) -> Result<HandlerOutput<BlogPrStatusOut>, ActionError> {
    Ok(HandlerOutput::ok(
        read_pr_status(&mut *tx, &ctx, &input).await?,
    ))
}

/// Read one PR and its head commit's check runs — the shared read `blog.pr_status` and the
/// `blog.verify_start` entry use, so the pending normalization has one implementation.
pub(crate) async fn read_pr_status(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: &BlogPrStatusIn,
) -> Result<BlogPrStatusOut, ActionError> {
    let action = "blog.pr_status";
    let repository =
        store::repository::get_repository_tx(&mut *tx, ctx.tenant, input.repository_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "blog.pr_status: read repository");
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

    let pull = github
        .get_pull(&repo, input.pr_number)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let checks = github
        .check_runs(&repo, &pull.head.sha)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let checks: Vec<PrCheckOut> = checks.into_iter().map(normalize_check).collect();
    let pending = checks.iter().any(|check| check.conclusion == "pending");
    // GitHub fills `merge_commit_sha` with a test-merge commit on an OPEN mergeable PR. Only a
    // merged PR has a merge SHA; reporting the test-merge SHA as one would lie about the state.
    let merged_sha = if pull.merged {
        pull.merge_commit_sha
    } else {
        None
    };
    Ok(BlogPrStatusOut {
        number: pull.number,
        state: pull.state,
        merged: pull.merged,
        merged_sha,
        head_sha: pull.head.sha,
        checks,
        pending,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::github::CheckRun;

    #[test]
    fn an_unfinished_check_is_pending_never_success() {
        let check = normalize_check(CheckRun {
            name: "build".to_owned(),
            status: "in_progress".to_owned(),
            conclusion: None,
        });
        assert_eq!(check.conclusion, "pending");
    }

    #[test]
    fn a_completed_check_keeps_its_conclusion() {
        let check = normalize_check(CheckRun {
            name: "build".to_owned(),
            status: "completed".to_owned(),
            conclusion: Some("success".to_owned()),
        });
        assert_eq!(check.conclusion, "success");
    }
}
