#![forbid(unsafe_code)]
//! `site.verify` — read a published site branch back and prove every planned page carries the
//! `site.publish` plan marker.
//!
//! The action resolves the latest `site_publish` row for the tenant and site (filtered by
//! `plan_sha` when the caller names one), reads the recorded branch head + tree through the
//! same GitHub transport `site.publish` used, fetches every recorded page blob, and refuses
//! with `site_marker_missing` when a page lacks the exact
//! `<meta name="conveyor-site-plan" content="<plan_sha>">` marker.

use std::collections::BTreeMap;

use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::github::{GitHub, RepoRef};
use crate::invoke::{ActionError, HandlerCtx};

use super::plan::invalid;
use super::publish::{PLAN_MARKER_NAME, marker_present, marker_tag};

/// `site.verify` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SiteVerifyIn {
    /// The site id the publish was recorded for.
    pub site: String,
    /// The plan to verify; absent verifies the latest recorded publish for the site.
    #[serde(default)]
    pub plan_sha: Option<String>,
}

/// One verified page target.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SiteVerifiedFileOut {
    /// The repository path.
    pub path: String,
    /// The git blob SHA the branch tree carries for this path.
    pub sha: String,
    /// The rendered page size in bytes.
    pub byte_len: i64,
    /// Whether the exact plan marker is present.
    pub marker_present: bool,
}

/// `site.verify` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SiteVerifyOut {
    /// The site id.
    pub site: String,
    /// The plan the marker names.
    pub plan_sha: String,
    /// The repository the publish targeted.
    pub repository_id: Uuid,
    /// The published branch.
    pub branch: String,
    /// The PR number recorded for the publish.
    pub pr_number: u64,
    /// The PR browser URL.
    pub pr_url: String,
    /// Always `true` on success; a missing or mismatched marker is a typed refusal.
    pub verified: bool,
    /// The exact marker tag every page must carry.
    pub marker: String,
    /// Each recorded page target read back from the branch.
    pub files: Vec<SiteVerifiedFileOut>,
}

/// Verify a published site branch carries the plan marker on every page.
#[crate::action(
    name = "site.verify",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn site_verify(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SiteVerifyIn,
) -> Result<SiteVerifyOut, ActionError> {
    let action = "site.verify";
    if !super::plan::valid_segment(&input.site) {
        return Err(invalid(
            "site",
            "invalid_site",
            "the site id is a path segment: letters, digits, '-' and '_'",
        ));
    }
    let record: Option<(String, Uuid, String, Vec<String>, i64, String)> = sqlx::query_as(
        "SELECT plan_sha, repository_id, branch, files, pr_number, pr_url
           FROM site_publish
          WHERE tenant_id = $1
            AND site = $2
            AND ($3::text IS NULL OR plan_sha = $3)
          ORDER BY updated_at DESC, id DESC
          LIMIT 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&input.site)
    .bind(input.plan_sha.as_deref())
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, action, "read the site publish record");
        ActionError::internal()
    })?;
    let (plan_sha, repository_id, branch, files, pr_number, pr_url) =
        record.ok_or_else(|| ActionError::resource_not_found("site publish"))?;
    if files.is_empty() {
        return Err(ActionError::new(
            409,
            "site_no_files",
            "the publish record names no page files to verify",
        ));
    }

    let repository = store::repository::get_repository_tx(&mut *tx, ctx.tenant, repository_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "read the publish repository");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("such repository"))?;
    let secret_id = repository.credential_secret_id.ok_or_else(|| {
        ActionError::new(
            422,
            "publish_not_configured",
            "this repository has no credential secret; add a fine-grained GitHub write token",
        )
    })?;
    let repo = RepoRef::parse(&repository.url).ok_or_else(|| {
        ActionError::new(
            422,
            "publish_not_configured",
            "the publish target must be a GitHub repository URL",
        )
    })?;
    let token = store::secret::open_tx(&mut *tx, ctx.tenant, secret_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "open the publish credential");
            ActionError::new(
                503,
                "publish_credential_unavailable",
                "the publish credential cannot be opened",
            )
        })?;
    let token = String::from_utf8(token)
        .map_err(|_| {
            ActionError::new(
                422,
                "publish_not_configured",
                "the publish credential is not a UTF-8 token",
            )
        })?
        .trim()
        .to_owned();
    let github = GitHub::with_api(token, &ctx.sources.github_api_base)
        .map_err(|error| crate::blog::github_failure(action, error))?;

    let head = github
        .branch_head(&repo, &branch)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let tree_sha = github
        .commit_tree(&repo, &head)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let entries = github
        .tree(&repo, &tree_sha)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let by_path: BTreeMap<&str, &str> = entries
        .iter()
        .map(|entry| (entry.path.as_str(), entry.sha.as_str()))
        .collect();

    let marker = marker_tag(&plan_sha);
    let mut checked = Vec::with_capacity(files.len());
    let mut missing_markers = Vec::new();
    for path in &files {
        let sha = by_path.get(path.as_str()).ok_or_else(|| {
            ActionError::new(
                409,
                "site_page_missing",
                format!("{path} is not in branch {branch} at commit {head}"),
            )
        })?;
        let bytes = github
            .blob(&repo, sha)
            .await
            .map_err(|error| crate::blog::github_failure(action, error))?;
        let html = String::from_utf8_lossy(&bytes);
        let present = marker_present(html.as_ref(), &plan_sha);
        if !present {
            missing_markers.push(path.clone());
        }
        checked.push(SiteVerifiedFileOut {
            path: path.clone(),
            sha: (*sha).to_owned(),
            byte_len: i64::try_from(bytes.len()).unwrap_or(i64::MAX),
            marker_present: present,
        });
    }

    if !missing_markers.is_empty() {
        return Err(ActionError::new(
            422,
            "site_marker_missing",
            format!(
                "the {} marker ({}) is missing or mismatched on: {}",
                marker,
                PLAN_MARKER_NAME,
                missing_markers.join(", ")
            ),
        ));
    }

    Ok(SiteVerifyOut {
        site: input.site,
        plan_sha,
        repository_id,
        branch,
        pr_number: u64::try_from(pr_number).unwrap_or(0),
        pr_url,
        verified: true,
        marker,
        files: checked,
    })
}
