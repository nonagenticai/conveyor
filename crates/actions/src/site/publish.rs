#![forbid(unsafe_code)]
//! `site.publish` — render a site snapshot from its deterministic plan into exactly one branch,
//! one commit and one pull request, and adopt that PR on a second publish of the same plan.
//!
//! The snapshot is the one `site.plan` folds: the plan fixes the page order, the authored section
//! order and the output target of every page and locale row, and `plan_sha` is the canonical
//! snapshot hash. This action renders those targets as deterministic HTML carrying stable markers
//! (a `conveyor-plan-sha` meta tag, the route and locale, one `<section data-kind=…>` per section)
//! so a later `site.verify` can assert them on the live page. The `<html>` element carries
//! `lang="<locale>"` and, for the right-to-left locales `ar` and `he`, `dir="rtl"` (WVE.5.3).
//!
//! It composes the existing Git Data transport (`crates/actions/src/integrations/github.rs`) once
//! and **never merges**: the PR is the human gate. The branch is deterministic per site
//! (`site/<site>`), so a re-publish either adopts the open PR carrying the same `plan_sha` or
//! refuses a changed plan rather than opening a second PR for the same site.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_store as store;

use crate::integrations::github::{GitHub, GitHubError, RepoRef, TreeChange, git_blob_sha};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};

use super::locale::is_rtl;
use super::plan::{PageIn, PropValue, SectionIn, SitePlanIn, SitePlanOut, plan};

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

fn conflict(code: &'static str, detail: impl Into<String>) -> ActionError {
    ActionError::new(409, code, detail)
}

/// `site.publish` input: the repository, the base branch and the canonical snapshot.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SitePublishIn {
    /// The `repository` row naming the site repository and its write credential.
    pub repository_id: Uuid,
    /// The base branch the PR targets (e.g. `main`).
    pub base: String,
    /// The canonical snapshot `site.plan` folds.
    pub snapshot: SitePlanIn,
}

/// `site.publish` output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct SitePublishOut {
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
    /// The repository paths the PR carries, in plan order.
    pub files: Vec<String>,
    /// The canonical plan SHA carried in the PR body and the rendered markers.
    pub plan_sha: String,
}

/// One rendered target file ready for the tree.
pub(crate) struct RenderedFile {
    pub(crate) repo_path: String,
    pub(crate) bytes: Vec<u8>,
}

/// Escape the five HTML-significant characters.
fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// The rendered text and marker type of one typed prop value.
fn prop_value(value: &PropValue) -> (String, &'static str) {
    match value {
        PropValue::Text { value } => (escape_html(value), "text"),
        PropValue::Integer { value } => (value.to_string(), "integer"),
        PropValue::Bool { value } => (value.to_string(), "bool"),
    }
}

/// Render one page target as deterministic HTML with its verification markers.
///
/// The markers are literal and stable: `conveyor-site`, `conveyor-plan-sha`, `conveyor-route`
/// and `conveyor-locale` meta tags plus matching `<main>` data attributes, and one
/// `<section data-kind="…">` per section in authored order. The `<html>` element carries the
/// page locale as `lang` and `dir="rtl"` for the right-to-left locales `ar` and `he`.
fn render_target(
    site: &str,
    plan_sha: &str,
    route: &str,
    locale: &str,
    title: &str,
    sections: &[SectionIn],
) -> String {
    let site_attr = escape_html(site);
    let sha_attr = escape_html(plan_sha);
    let route_attr = escape_html(route);
    let locale_attr = escape_html(locale);
    let title_text = escape_html(title);

    let mut out = String::new();
    out.push_str("<!doctype html>\n");
    let dir_attr = if is_rtl(locale) { " dir=\"rtl\"" } else { "" };
    out.push_str(&format!("<html lang=\"{locale_attr}\"{dir_attr}>\n"));
    out.push_str("<head>\n");
    out.push_str("<meta charset=\"utf-8\">\n");
    out.push_str(&format!("<title>{title_text}</title>\n"));
    out.push_str(&format!(
        "<meta name=\"conveyor-site\" content=\"{site_attr}\">\n"
    ));
    out.push_str(&format!(
        "<meta name=\"conveyor-plan-sha\" content=\"{sha_attr}\">\n"
    ));
    out.push_str(&format!(
        "<meta name=\"conveyor-route\" content=\"{route_attr}\">\n"
    ));
    out.push_str(&format!(
        "<meta name=\"conveyor-locale\" content=\"{locale_attr}\">\n"
    ));
    out.push_str("</head>\n");
    out.push_str("<body>\n");
    out.push_str(&format!(
        "<main data-site=\"{site_attr}\" data-plan-sha=\"{sha_attr}\" data-route=\"{route_attr}\" data-locale=\"{locale_attr}\">\n"
    ));
    out.push_str(&format!("<header><h1>{title_text}</h1></header>\n"));
    for (index, section) in sections.iter().enumerate() {
        let kind_attr = escape_html(&section.kind);
        out.push_str(&format!(
            "<section data-kind=\"{kind_attr}\" data-index=\"{index}\">\n"
        ));
        // `props` is a BTreeMap, so iteration is key-sorted and deterministic.
        for (key, value) in &section.props {
            let (text, kind) = prop_value(value);
            let key_attr = escape_html(key);
            out.push_str(&format!(
                "<p data-prop=\"{key_attr}\" data-prop-type=\"{kind}\">{text}</p>\n"
            ));
        }
        out.push_str("</section>\n");
    }
    out.push_str("</main>\n");
    out.push_str("</body>\n");
    out.push_str("</html>\n");
    out
}

/// Render every planned target from the snapshot and the plan's target paths.
///
/// Rendering never re-derives order or paths: it walks the plan's pages and targets, looks up the
/// page's authored sections and the locale row's title, and returns one file per planned target.
pub(crate) fn render_plan(
    snapshot: &SitePlanIn,
    planned: &SitePlanOut,
) -> Result<Vec<RenderedFile>, ActionError> {
    let by_route: BTreeMap<&str, &PageIn> = snapshot
        .pages
        .iter()
        .map(|page| (page.path.as_str(), page))
        .collect();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut files = Vec::new();
    for page in &planned.pages {
        let source = by_route
            .get(page.path.as_str())
            .ok_or_else(ActionError::internal)?;
        let titles: BTreeMap<&str, &str> = source
            .locales
            .iter()
            .map(|row| (row.locale.as_str(), row.title.as_str()))
            .collect();
        for target in &page.targets {
            let title = *titles
                .get(target.locale.as_str())
                .ok_or_else(ActionError::internal)?;
            if !seen.insert(target.path.as_str()) {
                return Err(ActionError::internal());
            }
            let html = render_target(
                &snapshot.site,
                &planned.plan_sha,
                &page.path,
                &target.locale,
                title,
                &source.sections,
            );
            files.push(RenderedFile {
                repo_path: target.path.clone(),
                bytes: html.into_bytes(),
            });
        }
    }
    Ok(files)
}

/// The PR body carries the adoption key: the canonical plan SHA (#1158 shape).
fn body_names_plan(body: Option<&str>, plan_sha: &str) -> bool {
    body.is_some_and(|body| body.contains(&format!("plan: `{plan_sha}`")))
}

/// Validate the publish request before any transport call.
fn check_request(input: &SitePublishIn) -> Result<(), ActionError> {
    if input.base.trim().is_empty() || input.base.contains('/') {
        return Err(invalid(
            "base",
            "invalid_branch",
            "the base is a branch name",
        ));
    }
    Ok(())
}

/// Run the publish: plan the snapshot, render its targets and open at most one PR.
#[crate::action(
    name = "site.publish",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn site_publish(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SitePublishIn,
) -> Result<HandlerOutput<SitePublishOut>, ActionError> {
    let action = "site.publish";
    // Validate the request and fold the snapshot before any repository read or transport call.
    check_request(&input)?;
    let planned = plan(&input.snapshot)?;
    let rendered = render_plan(&input.snapshot, &planned)?;
    let branch = format!("site/{}", input.snapshot.site);

    // The write credential is the target repository's sealed secret; it never appears in input.
    let repository =
        store::repository::get_repository_tx(&mut *tx, ctx.tenant, input.repository_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "site.publish: read repository");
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
    let credential = store::secret::open_tx(&mut *tx, ctx.tenant, secret_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "site.publish: open the credential");
            ActionError::new(
                503,
                "publish_credential_unavailable",
                "the publish credential cannot be opened",
            )
        })?;
    let credential = String::from_utf8(credential)
        .map_err(|_| {
            ActionError::new(
                422,
                "publish_not_configured",
                "the publish credential is not a UTF-8 token",
            )
        })?
        .trim()
        .to_owned();
    let github = GitHub::with_credential(
        &credential,
        &ctx.sources.github_api_base,
        repository.installation_ref.as_deref(),
    )
    .map_err(|error| crate::blog::github_failure(action, error))?;

    let plan_sha = planned.plan_sha.clone();
    let files: Vec<String> = rendered.iter().map(|file| file.repo_path.clone()).collect();

    // Adoption: an open PR on this site's branch either carries this plan (adopt it) or a
    // different one (refuse — the transport has no ref-update, and a stale PR must not be reused).
    let open = github
        .list_pulls(&repo)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    if let Some(pull) = open.iter().find(|pull| pull.head.ref_name == branch) {
        if body_names_plan(pull.body.as_deref(), &plan_sha) {
            return Ok(HandlerOutput::ok(SitePublishOut {
                branch,
                commit_sha: pull.head.sha.clone(),
                pr_number: pull.number,
                pr_url: pull.html_url.clone(),
                adopted: true,
                files,
                plan_sha,
            }));
        }
        return Err(conflict(
            "adopted_plan_changed",
            format!(
                "PR #{} already covers {branch} with a different plan; the transport has no ref-update, so close it or publish the same snapshot",
                pull.number
            ),
        ));
    }

    // The base commit and its tree.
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

    // One blob per changed file; an unchanged file is skipped.
    let mut changes: Vec<TreeChange> = Vec::new();
    for file in &rendered {
        let git_sha = git_blob_sha(&file.bytes);
        if remote_by_path.get(file.repo_path.as_str()) == Some(&git_sha.as_str()) {
            continue;
        }
        let blob_sha = github
            .create_blob(&repo, &file.bytes)
            .await
            .map_err(|error| crate::blog::github_failure(action, error))?;
        changes.push(TreeChange {
            path: file.repo_path.clone(),
            sha: Some(blob_sha),
        });
    }
    if changes.is_empty() {
        return Err(conflict(
            "nothing_to_publish",
            "every target in the plan is already byte-identical on the base branch",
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
        site = input.snapshot.site,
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
            GitHubError::Validation { .. } => conflict(
                "branch_exists",
                format!("{branch} already exists; refusing to open a second PR for this site"),
            ),
            other => crate::blog::github_failure(action, other),
        })?;
    let body = format!(
        "Automated publish of the `{site}` site snapshot.\n\n\
         - plan: `{plan_sha}`\n\
         - files changed: {count}\n\n\
         This PR is the human gate. Conveyor never merges it; verify the served page with \
         `site.verify`.\n",
        site = input.snapshot.site,
        count = changes.len()
    );
    let pull = github
        .open_pull(
            &repo,
            &format!("site: publish {}", input.snapshot.site),
            &body,
            &branch,
            &input.base,
        )
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    Ok(HandlerOutput::created(SitePublishOut {
        branch,
        commit_sha: commit,
        pr_number: pull.number,
        pr_url: pull.html_url,
        adopted: false,
        files,
        plan_sha,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::site::plan::LocaleRowIn;

    fn snapshot() -> SitePlanIn {
        SitePlanIn {
            site: "care-bus".to_owned(),
            pages: vec![
                PageIn {
                    path: "/".to_owned(),
                    sections: vec![
                        SectionIn {
                            kind: "hero".to_owned(),
                            props: BTreeMap::from([(
                                "headline".to_owned(),
                                PropValue::Text {
                                    value: "Care, <connected> & safe.".to_owned(),
                                },
                            )]),
                        },
                        SectionIn {
                            kind: "faq".to_owned(),
                            props: BTreeMap::from([
                                ("count".to_owned(), PropValue::Integer { value: 3 }),
                                ("live".to_owned(), PropValue::Bool { value: true }),
                            ]),
                        },
                    ],
                    locales: vec![
                        LocaleRowIn {
                            locale: "en".to_owned(),
                            title: "Home".to_owned(),
                        },
                        LocaleRowIn {
                            locale: "nl".to_owned(),
                            title: "Start".to_owned(),
                        },
                    ],
                },
                PageIn {
                    path: "/about".to_owned(),
                    sections: vec![SectionIn {
                        kind: "prose".to_owned(),
                        props: BTreeMap::new(),
                    }],
                    locales: vec![LocaleRowIn {
                        locale: "en".to_owned(),
                        title: "About".to_owned(),
                    }],
                },
            ],
        }
    }

    #[test]
    fn rendering_uses_the_plan_paths_and_is_deterministic() {
        let input = snapshot();
        let planned = plan(&input).expect("plan");
        let first = render_plan(&input, &planned).expect("render");
        let second = render_plan(&input, &planned).expect("render");
        let paths: Vec<&str> = first.iter().map(|f| f.repo_path.as_str()).collect();
        assert_eq!(
            paths,
            vec!["en/index.html", "nl/index.html", "en/about/index.html"]
        );
        assert_eq!(
            first.iter().map(|f| &f.bytes).collect::<Vec<_>>(),
            second.iter().map(|f| &f.bytes).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_rendered_page_carries_its_markers_and_escaped_content() {
        let input = snapshot();
        let planned = plan(&input).expect("plan");
        let rendered = render_plan(&input, &planned).expect("render");
        let html = std::str::from_utf8(&rendered[0].bytes).expect("utf8");
        assert!(html.contains(&format!(
            "<meta name=\"conveyor-plan-sha\" content=\"{}\">",
            planned.plan_sha
        )));
        assert!(html.contains("<meta name=\"conveyor-site\" content=\"care-bus\">"));
        assert!(html.contains("<meta name=\"conveyor-route\" content=\"/\">"));
        assert!(html.contains("<meta name=\"conveyor-locale\" content=\"en\">"));
        assert!(html.contains("<title>Home</title>"));
        assert!(html.contains("<section data-kind=\"hero\" data-index=\"0\">"));
        assert!(html.contains("<section data-kind=\"faq\" data-index=\"1\">"));
        assert!(html.contains("Care, &lt;connected&gt; &amp; safe."));
        assert!(html.contains("<p data-prop=\"count\" data-prop-type=\"integer\">3</p>"));
        assert!(html.contains("<p data-prop=\"live\" data-prop-type=\"bool\">true</p>"));
        // The locale row's own title is used for the second target.
        let nl = std::str::from_utf8(&rendered[1].bytes).expect("utf8");
        assert!(nl.contains("<title>Start</title>"));
    }

    #[test]
    fn a_changed_snapshot_changes_the_rendered_marker() {
        let base = snapshot();
        let base_plan = plan(&base).expect("plan");
        let base_html = String::from_utf8(render_plan(&base, &base_plan).unwrap()[0].bytes.clone())
            .expect("utf8");
        let mut changed = snapshot();
        changed.pages[0].sections[0].props.insert(
            "headline".to_owned(),
            PropValue::Text {
                value: "Care, reconnected.".to_owned(),
            },
        );
        let changed_plan = plan(&changed).expect("plan");
        let changed_html = String::from_utf8(
            render_plan(&changed, &changed_plan).unwrap()[0]
                .bytes
                .clone(),
        )
        .expect("utf8");
        assert_ne!(base_plan.plan_sha, changed_plan.plan_sha);
        assert!(base_html.contains(&base_plan.plan_sha));
        assert!(changed_html.contains(&changed_plan.plan_sha));
        assert!(!changed_html.contains(&base_plan.plan_sha));
    }

    #[test]
    fn the_pr_body_names_the_plan_only_when_it_matches() {
        assert!(body_names_plan(Some("plan: `abc123`\nfiles: 3"), "abc123"));
        assert!(!body_names_plan(Some("plan: `xyz987`\nfiles: 3"), "abc123"));
        assert!(!body_names_plan(None, "abc123"));
    }

    #[test]
    fn an_invalid_snapshot_is_refused_by_the_plan() {
        let mut input = snapshot();
        input.pages[1].path = "/".to_owned();
        let error = plan(&input).expect_err("a duplicate route is refused");
        assert_eq!(error.code, "action-invalid-input");
    }

    #[test]
    fn the_plan_validation_refuses_an_empty_snapshot() {
        let input = SitePlanIn {
            site: "care-bus".to_owned(),
            pages: Vec::new(),
        };
        let error = plan(&input).expect_err("an empty snapshot is refused");
        assert_eq!(error.code, "action-invalid-input");
        assert_eq!(error.errors[0].field, "pages");
    }
}
