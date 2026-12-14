#![forbid(unsafe_code)]
//! `site.publish` — render a planned snapshot into exactly one branch, one commit and one pull
//! request, and adopt that PR on a second publish of the same plan.
//!
//! The render is deterministic: pages sorted by route, locales sorted by tag, sections in
//! authored order, props in key order. Every rendered page carries
//! `<meta name="conveyor-site-plan" content="<plan_sha>">`, the marker `site.verify` reads back.
//!
//! The branch is `site/<site>`, and the adoption key is `plan_sha` carried in the PR body: an
//! open PR on the branch with the same plan is adopted; a different plan is refused rather than
//! opening a second PR or rewriting a stale one. **It never merges** — the PR is the human gate.

use std::collections::BTreeMap;

use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::github::{GitHub, GitHubError, RepoRef, TreeChange, git_blob_sha};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::plan::{
    LocaleRowIn, PageIn, PropValue, SectionIn, SitePlanIn, invalid, plan, target_path,
};

/// The meta tag name every rendered page carries so `site.verify` can prove the plan.
pub const PLAN_MARKER_NAME: &str = "conveyor-site-plan";

/// The exact marker tag a rendered page carries for `plan_sha`.
pub fn marker_tag(plan_sha: &str) -> String {
    format!(
        "<meta name=\"{}\" content=\"{plan_sha}\">",
        PLAN_MARKER_NAME
    )
}

/// Whether `html` carries the exact marker for `plan_sha`.
pub fn marker_present(html: &str, plan_sha: &str) -> bool {
    html.contains(&marker_tag(plan_sha))
}

/// `site.publish` input: the publish target plus the same canonical snapshot `site.plan` reads.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SitePublishIn {
    /// The `repository` row naming the target GitHub repository and its write credential.
    pub repository_id: Uuid,
    /// The base branch the PR targets (e.g. `main`).
    pub base: String,
    /// The site id; the branch is `site/<site>` and one site has one open PR.
    pub site: String,
    /// The pages. Order is not semantic: the plan sorts them by route.
    pub pages: Vec<PageIn>,
}

/// `site.publish` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SitePublishOut {
    /// The site id the plan was built for.
    pub site: String,
    /// SHA-256 over the key-sorted canonical JSON of the normalised snapshot.
    pub plan_sha: String,
    /// The head branch (`site/<site>`).
    pub branch: String,
    /// The head commit SHA.
    pub commit_sha: String,
    /// The PR number.
    pub pr_number: u64,
    /// The PR browser URL.
    pub pr_url: String,
    /// `true` when an open PR for this plan was adopted rather than created.
    pub adopted: bool,
    /// The repository paths the PR carries (the plan's deterministic targets).
    pub files: Vec<String>,
}

fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

fn render_section(section: &SectionIn, out: &mut String) {
    out.push_str("<section data-kind=\"");
    out.push_str(&escape_html(&section.kind));
    out.push_str("\">");
    for (key, value) in &section.props {
        out.push_str("<div data-prop=\"");
        out.push_str(&escape_html(key));
        let (kind, rendered) = match value {
            PropValue::Text { value } => ("text", escape_html(value)),
            PropValue::Integer { value } => ("integer", value.to_string()),
            PropValue::Bool { value } => ("bool", value.to_string()),
        };
        out.push_str("\" data-type=\"");
        out.push_str(kind);
        out.push_str("\">");
        out.push_str(&rendered);
        out.push_str("</div>");
    }
    out.push_str("</section>");
}

/// One rendered page for one locale row.
pub(crate) fn render_page(
    site: &str,
    page: &PageIn,
    locale: &LocaleRowIn,
    plan_sha: &str,
) -> String {
    let mut html = String::new();
    html.push_str("<!doctype html>\n<html lang=\"");
    html.push_str(&escape_html(&locale.locale));
    html.push_str("\">\n<head>\n<meta charset=\"utf-8\">\n");
    html.push_str(&marker_tag(plan_sha));
    html.push_str("\n<title>");
    html.push_str(&escape_html(&locale.title));
    html.push_str("</title>\n</head>\n<body data-site=\"");
    html.push_str(&escape_html(site));
    html.push_str("\" data-plan=\"");
    html.push_str(plan_sha);
    html.push_str("\">\n<main>\n");
    for section in &page.sections {
        render_section(section, &mut html);
        html.push('\n');
    }
    html.push_str("</main>\n</body>\n</html>\n");
    html
}

/// Every file the plan renders, keyed by deterministic target path.
pub(crate) fn render_site(
    site: &str,
    pages: &[PageIn],
    plan_sha: &str,
) -> BTreeMap<String, Vec<u8>> {
    let mut ordered: Vec<&PageIn> = pages.iter().collect();
    ordered.sort_by(|a, b| a.path.cmp(&b.path));
    let mut files = BTreeMap::new();
    for page in ordered {
        let mut locales = page.locales.clone();
        locales.sort_by(|a, b| a.locale.cmp(&b.locale));
        for locale in &locales {
            let html = render_page(site, page, locale, plan_sha);
            files.insert(target_path(&page.path, &locale.locale), html.into_bytes());
        }
    }
    files
}

fn body_names_plan(body: Option<&str>, plan_sha: &str) -> bool {
    body.is_some_and(|body| body.contains(&format!("plan: `{plan_sha}`")))
}

#[allow(clippy::too_many_arguments)]
async fn record_publish(
    tx: &mut PgConnection,
    tenant: TenantId,
    input: &SitePublishIn,
    plan_sha: &str,
    branch: &str,
    commit_sha: &str,
    pr_number: u64,
    pr_url: &str,
    files: &[String],
    adopted: bool,
) -> Result<(), ActionError> {
    sqlx::query(
        "INSERT INTO site_publish
             (tenant_id, site, plan_sha, repository_id, base, branch, commit_sha,
              pr_number, pr_url, files, adopted)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         ON CONFLICT (tenant_id, site, plan_sha) DO UPDATE SET
             repository_id = EXCLUDED.repository_id,
             base = EXCLUDED.base,
             branch = EXCLUDED.branch,
             commit_sha = EXCLUDED.commit_sha,
             pr_number = EXCLUDED.pr_number,
             pr_url = EXCLUDED.pr_url,
             files = EXCLUDED.files,
             adopted = EXCLUDED.adopted,
             updated_at = now()",
    )
    .bind(tenant.as_uuid())
    .bind(&input.site)
    .bind(plan_sha)
    .bind(input.repository_id)
    .bind(&input.base)
    .bind(branch)
    .bind(commit_sha)
    .bind(i64::try_from(pr_number).unwrap_or(i64::MAX))
    .bind(pr_url)
    .bind(files)
    .bind(adopted)
    .execute(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "site.publish: record the publish");
        ActionError::internal()
    })?;
    Ok(())
}

/// Publish a site snapshot into one pull request; adopt the open PR for the same plan.
#[crate::action(
    name = "site.publish",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "publish",
    confirm = "none",
    tenancy = "tenant"
)]
async fn site_publish(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SitePublishIn,
) -> Result<HandlerOutput<SitePublishOut>, ActionError> {
    let action = "site.publish";
    if input.base.trim().is_empty() || input.base.contains('/') {
        return Err(invalid(
            "base",
            "invalid_branch",
            "the base is a branch name",
        ));
    }
    let plan_sha = plan(&SitePlanIn {
        site: input.site.clone(),
        pages: input.pages.clone(),
    })?
    .plan_sha;
    let branch = format!("site/{}", input.site);

    let repository =
        store::repository::get_repository_tx(&mut *tx, ctx.tenant, input.repository_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "read repository");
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
            tracing::error!(%error, action, "site.publish: open the credential");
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

    let rendered = render_site(&input.site, &input.pages, &plan_sha);
    let files: Vec<String> = rendered.keys().cloned().collect();

    // Adoption: same branch + same plan adopts; a changed plan is refused.
    let open = github
        .list_pulls(&repo)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    if let Some(pull) = open.iter().find(|pull| pull.head.ref_name == branch) {
        if body_names_plan(pull.body.as_deref(), &plan_sha) {
            record_publish(
                &mut *tx,
                ctx.tenant,
                &input,
                &plan_sha,
                &branch,
                &pull.head.sha,
                pull.number,
                &pull.html_url,
                &files,
                true,
            )
            .await?;
            return Ok(HandlerOutput::ok(SitePublishOut {
                site: input.site.clone(),
                plan_sha,
                branch,
                commit_sha: pull.head.sha.clone(),
                pr_number: pull.number,
                pr_url: pull.html_url.clone(),
                adopted: true,
                files,
            }));
        }
        return Err(ActionError::new(
            409,
            "site_plan_changed",
            format!(
                "PR #{} already covers {branch} with a different plan; close it or publish the same plan",
                pull.number
            ),
        ));
    }

    let head = github
        .branch_head(&repo, &input.base)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let base_tree = github
        .commit_tree(&repo, &head)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let remote = github
        .tree(&repo, &base_tree)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let remote_by_path: BTreeMap<&str, &str> = remote
        .iter()
        .map(|entry| (entry.path.as_str(), entry.sha.as_str()))
        .collect();

    let mut changes: Vec<TreeChange> = Vec::new();
    for (path, bytes) in &rendered {
        let git_sha = git_blob_sha(bytes);
        if remote_by_path.get(path.as_str()) == Some(&git_sha.as_str()) {
            continue;
        }
        let blob_sha = github
            .create_blob(&repo, bytes)
            .await
            .map_err(|error| crate::blog::github_failure(action, error))?;
        changes.push(TreeChange {
            path: path.clone(),
            sha: Some(blob_sha),
        });
    }
    if changes.is_empty() {
        return Err(ActionError::new(
            409,
            "nothing_to_publish",
            "every rendered file is already byte-identical on the base branch",
        ));
    }
    let tree = github
        .create_tree(&repo, &base_tree, &changes)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let (login, id) = github
        .user_identity()
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let message = format!(
        "site: publish {site}\n\nplan: {plan_sha}\nfiles: {count}\n\nSigned-off-by: {login} <{id}+{login}@users.noreply.github.com>",
        site = input.site,
        count = changes.len()
    );
    let commit = github
        .create_commit(&repo, &message, &tree, std::slice::from_ref(&head))
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    github
        .create_ref(&repo, &branch, &commit)
        .await
        .map_err(|error| match error {
            GitHubError::Validation { .. } => ActionError::new(
                409,
                "branch_exists",
                format!("{branch} already exists; refusing to open a second PR for this site"),
            ),
            other => crate::blog::github_failure(action, other),
        })?;
    let body = format!(
        "Automated publish of site `{site}`.\n\n\
         - plan: `{plan_sha}`\n\
         - files changed: {count}\n\n\
         This PR is the human gate. Conveyor never merges it.\n",
        site = input.site,
        count = changes.len()
    );
    let pull = github
        .open_pull(
            &repo,
            &format!("site: publish {}", input.site),
            &body,
            &branch,
            &input.base,
        )
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;

    record_publish(
        &mut *tx,
        ctx.tenant,
        &input,
        &plan_sha,
        &branch,
        &commit,
        pull.number,
        &pull.html_url,
        &files,
        false,
    )
    .await?;

    Ok(HandlerOutput::created(SitePublishOut {
        site: input.site.clone(),
        plan_sha,
        branch,
        commit_sha: commit,
        pr_number: pull.number,
        pr_url: pull.html_url,
        adopted: false,
        files,
    }))
}
