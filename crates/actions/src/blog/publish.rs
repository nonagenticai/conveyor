#![forbid(unsafe_code)]
//! `blog.publish` — turn a reviewed file plan into exactly one branch, one commit and one pull
//! request, and adopt that PR on a second publish of the same snapshot.
//!
//! It composes the existing Git Data transport (`crates/actions/src/integrations/github.rs`) once,
//! under a blog-specific action so the file plan is explicit and auditable. **It never merges**:
//! the PR is the human gate. The run ends here; retrieval is `blog.verify_retrieval`'s second run.
//!
//! The plan always carries four artefacts (BLOG-SPEC §12): the article HTML, its research TOML,
//! its OG PNG and a row edit to `docs/blog/BACKLOG.md`. The branch is deterministic per article
//! (`blog/<slug>`), so a re-publish either adopts the open PR carrying the same snapshot or
//! refuses a changed plan rather than opening a second PR for the same article.
//!
//! The adoption key is the snapshot SHA — a canonical hash over the base branch, every path and
//! its content digest — carried in the PR body. That is the #1158 adoption shape, reused here.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::blog_evidence::NewArticleEvidence;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::actions::fetch_bytes;
use crate::integrations::github::{
    GitHub, GitHubError, RepoRef, TreeChange, TreeEntry, git_blob_sha,
};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};

/// `docs/blog/BACKLOG.md` — the row-edit target the plan must carry.
pub const BACKLOG_PATH: &str = "docs/blog/BACKLOG.md";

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

/// A row edit against an existing file in the base tree.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BacklogEditIn {
    /// Insert the row after the first line that contains this text. The anchor is required:
    /// appending at end-of-file when it is absent would publish the row in the wrong section.
    pub anchor: String,
    /// The Markdown row to insert.
    pub row: String,
}

/// One file in the publish plan.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PublishFileIn {
    /// The repository-relative path the file occupies.
    pub repo_path: String,
    /// The stored document whose bytes become the file. Exactly one of this and `backlog_edit`.
    #[serde(default)]
    pub document_id: Option<Uuid>,
    /// A row edit against an existing file. Exactly one of this and `document_id`.
    #[serde(default)]
    pub backlog_edit: Option<BacklogEditIn>,
}

/// `blog.publish` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlogPublishIn {
    /// The `repository` row naming the homepage repository and its write credential.
    pub repository_id: Uuid,
    /// The base branch the PR targets (e.g. `main`).
    pub base: String,
    /// The article slug. The branch is `blog/<slug>` and one article has one PR.
    pub slug: String,
    /// The ordered file plan.
    pub files: Vec<PublishFileIn>,
}

/// `blog.publish` output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct BlogPublishOut {
    /// The head branch (`blog/<slug>`).
    pub branch: String,
    /// The head commit SHA.
    pub commit_sha: String,
    /// The PR number.
    pub pr_number: u64,
    /// The PR browser URL.
    pub pr_url: String,
    /// `true` when an open PR for this snapshot was adopted rather than created.
    pub adopted: bool,
    /// The repository paths the PR carries.
    pub files: Vec<String>,
    /// The canonical snapshot SHA carried in the PR body.
    pub snapshot_sha: String,
}

/// What one planned file holds.
enum PlannedSource {
    /// Bytes read from the document store.
    Document { bytes: Vec<u8>, digest: String },
    /// A row edit applied to the base file.
    Backlog { edit: BacklogEditIn, digest: String },
}

struct PlannedFile {
    repo_path: String,
    source: PlannedSource,
}

fn valid_repo_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains("..")
        && !path.contains('\\')
        && !path.chars().any(char::is_control)
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
}

/// Is `path` one of the publish plan's allowed artefacts for `slug`?
///
/// The allowed set is exactly the four artefacts plus the figure set R02 splices: a figure's
/// committed source under `docs/blog/figures/<slug>/` and its committed render under
/// `assets/blog/figures/<slug>/`. A path outside this set is refused, so the plan cannot publish
/// an arbitrary file (R10.2).
fn allowed_plan_path(path: &str, slug: &str) -> bool {
    let article = format!("blog/{slug}.html");
    let research = format!("docs/blog/research/{slug}.toml");
    let og = format!("assets/og/blog-{slug}.png");
    let figure_source = format!("docs/blog/figures/{slug}/");
    let figure_render = format!("assets/blog/figures/{slug}/");
    path == article
        || path == research
        || path == og
        || path == BACKLOG_PATH
        || (path.starts_with(&figure_source) && path.len() > figure_source.len())
        || (path.starts_with(&figure_render) && path.len() > figure_render.len())
}

/// Validate the plan's shape, its allowed artefact set, and require all four artefacts.
fn check_plan(input: &BlogPublishIn) -> Result<(), ActionError> {
    if !valid_slug(&input.slug) {
        return Err(invalid(
            "slug",
            "invalid_slug",
            "the slug is a path segment: letters, digits, '-' and '_'",
        ));
    }
    if input.base.trim().is_empty() || input.base.contains('/') {
        return Err(invalid(
            "base",
            "invalid_branch",
            "the base is a branch name",
        ));
    }
    if input.files.is_empty() {
        return Err(invalid("files", "required", "the plan is empty"));
    }
    let mut seen: BTreeMap<&str, ()> = BTreeMap::new();
    for (index, file) in input.files.iter().enumerate() {
        if !valid_repo_path(&file.repo_path) {
            return Err(invalid(
                &format!("files[{index}].repo_path"),
                "invalid_path",
                "the path is repository-relative and has no '..' or leading '/'",
            ));
        }
        if !allowed_plan_path(&file.repo_path, &input.slug) {
            return Err(invalid(
                &format!("files[{index}].repo_path"),
                "invalid_path",
                format!(
                    "{} is outside the publish plan: the four artefacts plus the figure set \
                     under docs/blog/figures/<slug>/ and assets/blog/figures/<slug>/",
                    file.repo_path
                ),
            ));
        }
        if seen.insert(file.repo_path.as_str(), ()).is_some() {
            return Err(invalid(
                &format!("files[{index}].repo_path"),
                "duplicate_path",
                format!("{} appears twice in the plan", file.repo_path),
            ));
        }
        match (&file.document_id, &file.backlog_edit) {
            (Some(_), None) | (None, Some(_)) => {}
            _ => {
                return Err(invalid(
                    &format!("files[{index}]"),
                    "invalid_source",
                    "exactly one of document_id and backlog_edit is required",
                ));
            }
        }
    }
    let has_article = input
        .files
        .iter()
        .any(|f| f.repo_path.starts_with("blog/") && f.repo_path.ends_with(".html"));
    let has_research = input
        .files
        .iter()
        .any(|f| f.repo_path.starts_with("docs/blog/research/") && f.repo_path.ends_with(".toml"));
    let has_og = input.files.iter().any(|f| {
        f.repo_path.starts_with("assets/og/")
            && f.repo_path.ends_with(".png")
            && f.document_id.is_some()
    });
    let has_backlog = input
        .files
        .iter()
        .any(|f| f.repo_path == BACKLOG_PATH && f.backlog_edit.is_some());
    if !has_article || !has_research || !has_og || !has_backlog {
        return Err(invalid(
            "files",
            "plan_incomplete",
            "the plan must carry the article HTML, the research TOML, the OG PNG and the BACKLOG row edit",
        ));
    }
    Ok(())
}

/// The canonical snapshot SHA over the base, every path and its content digest.
fn snapshot_sha(base: &str, planned: &[PlannedFile]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"conveyor-blog-publish/v1\0");
    hasher.update(base.as_bytes());
    hasher.update(b"\0");
    let mut entries: Vec<(&str, &str)> = planned
        .iter()
        .map(|file| {
            let digest = match &file.source {
                PlannedSource::Document { digest, .. } => digest.as_str(),
                PlannedSource::Backlog { digest, .. } => digest.as_str(),
            };
            (file.repo_path.as_str(), digest)
        })
        .collect();
    entries.sort_unstable();
    for (path, digest) in entries {
        hasher.update(path.as_bytes());
        hasher.update(b"\0");
        hasher.update(digest.as_bytes());
        hasher.update(b"\0");
    }
    hex(&hasher.finalize())
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn digest(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// The PR body carries the adoption key (#1158).
fn body_names_snapshot(body: Option<&str>, snapshot: &str) -> bool {
    body.is_some_and(|body| body.contains(&format!("snapshot: `{snapshot}`")))
}

/// Insert `row` after the first line containing `anchor`, preserving every other byte.
fn apply_backlog_edit(
    base: &[u8],
    edit: &BacklogEditIn,
    path: &str,
) -> Result<Vec<u8>, ActionError> {
    let text = std::str::from_utf8(base).map_err(|_| {
        conflict(
            "backlog_not_text",
            format!("{path} in the base tree is not UTF-8 text"),
        )
    })?;
    let mut out = String::with_capacity(text.len() + edit.row.len() + 2);
    let mut inserted = false;
    for line in text.split_inclusive('\n') {
        out.push_str(line);
        if !inserted && line.contains(edit.anchor.as_str()) {
            out.push_str(edit.row.trim_end_matches('\n'));
            out.push('\n');
            inserted = true;
        }
    }
    if !inserted {
        return Err(conflict(
            "backlog_anchor_missing",
            format!("{path} has no line containing the anchor {:?}", edit.anchor),
        ));
    }
    Ok(out.into_bytes())
}

fn base_entry<'a>(remote: &'a [TreeEntry], path: &str) -> Option<&'a TreeEntry> {
    remote.iter().find(|entry| entry.path == path)
}

/// Split the rendered article into `(beat, inner-html)` pairs from its
/// `<section class="block" id="<beat>">` blocks, in document order.
fn beat_sections(html: &str) -> Vec<(String, String)> {
    const OPEN: &str = "<section class=\"block";
    const CLOSE: &str = "</section>";
    let mut out = Vec::new();
    let mut cursor = 0usize;
    while let Some(rel) = html[cursor..].find(OPEN) {
        let start = cursor + rel;
        let Some(gt) = html[start..].find('>') else {
            break;
        };
        let tag = &html[start..start + gt];
        let beat = tag
            .split("id=\"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .map(str::to_owned);
        let body_start = start + gt + 1;
        let Some(close) = html[body_start..].find(CLOSE) else {
            break;
        };
        if let Some(beat) = beat {
            out.push((beat, html[body_start..body_start + close].to_owned()));
        }
        cursor = body_start + close + CLOSE.len();
    }
    out
}

/// Write the article's beat-to-claim evidence rows from the plan's article and dossier (R09.8).
///
/// The dossier identity derives from the exact plan bytes (`dossier_identity`). A passing
/// `blog_review` for `(tenant, slug, dossier sha256)` is required first, so a publish with no
/// review is a typed `review_not_passed` refusal that writes nothing. Each rendered beat section
/// runs the claim map against the merged dossier rows; every resolved sentence whose stable id
/// names a `blog_claim` row inserts one `blog_article_evidence` row, idempotently. A resolved
/// stable id with no merged row is a typed `claim_unresolved` refusal, never a silent skip.
/// Returns how many rows were new.
pub async fn write_article_evidence(
    tx: &mut PgConnection,
    tenant: TenantId,
    slug: &str,
    article_html: &str,
    dossier_toml: &str,
) -> Result<usize, ActionError> {
    let (dossier_id, dossier_sha256) = super::dossier_identity(tenant, dossier_toml);

    // A pass over exactly these bytes is the gate; no pass, no evidence row.
    let passed = store::blog_evidence::review_passed_tx(&mut *tx, tenant, slug, &dossier_sha256)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the passing review");
            ActionError::internal()
        })?;
    if !passed {
        return Err(ActionError::new(
            422,
            "review_not_passed",
            format!(
                "article '{slug}' has no passing review of dossier {dossier_sha256}; run \
                 blog.review_certify first"
            ),
        ));
    }

    // The merged rows are the authority the claim map joins against.
    let dossier_id = dossier_id.to_string();
    let rows = store::blog_evidence::read_dossier_tx(&mut *tx, tenant, &dossier_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the dossier evidence rows");
            ActionError::internal()
        })?;
    if rows.claims.is_empty() {
        return Err(ActionError::new(
            422,
            "dossier_not_merged",
            format!("dossier {dossier_id} has no evidence rows; run blog.dossier_merge first"),
        ));
    }
    let meta = conveyor_blog::model::Dossier::parse_toml(dossier_toml)
        .map_err(|error| ActionError::new(422, "dossier_invalid_toml", error.to_string()))?
        .meta;
    let dossier = super::dossier_from_rows(meta, &rows);
    let by_stable: BTreeMap<&str, Uuid> = rows
        .claims
        .iter()
        .map(|claim| (claim.stable_id.as_str(), claim.id))
        .collect();

    // One row per resolved (beat, claim); a resolved stable id with no row refuses.
    let mut seen: BTreeSet<(String, Uuid)> = BTreeSet::new();
    let mut evidence: Vec<NewArticleEvidence> = Vec::new();
    for (beat, body) in beat_sections(article_html) {
        let map = conveyor_blog::claim_map_dossier(slug, &body, &dossier);
        for sentence in map.sentences {
            if sentence.state != conveyor_blog::claim_map::ClaimState::Resolved {
                continue;
            }
            let stable_id = sentence.claim_id.ok_or_else(ActionError::internal)?;
            let claim_id = *by_stable.get(stable_id.as_str()).ok_or_else(|| {
                ActionError::new(
                    422,
                    "claim_unresolved",
                    format!(
                        "the article's '{beat}' beat resolves claim '{stable_id}', which the \
                         merged dossier {dossier_id} does not carry"
                    ),
                )
            })?;
            if seen.insert((beat.clone(), claim_id)) {
                evidence.push(NewArticleEvidence {
                    claim_id,
                    beat: beat.clone(),
                });
            }
        }
    }

    store::blog_evidence::insert_article_evidence_tx(&mut *tx, tenant, slug, &evidence)
        .await
        .map_err(|error| match error {
            store::blog_evidence::BlogEvidenceError::UnknownClaim(claim_id) => ActionError::new(
                422,
                "claim_unresolved",
                format!("claim {claim_id} does not exist in this tenant"),
            ),
            other => {
                tracing::error!(%other, "write the article evidence rows");
                ActionError::internal()
            }
        })
}

/// Run the publish.
#[crate::action(
    name = "blog.publish",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "publish",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_publish(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BlogPublishIn,
) -> Result<HandlerOutput<BlogPublishOut>, ActionError> {
    let action = "blog.publish";
    // R10.2: validate the plan first — before the evidence write and before any transport call —
    // so a plan outside the four artefacts plus the figure set leaves no branch, commit or PR.
    check_plan(&input)?;

    // The write credential is the target repository's sealed secret; it never appears in input.
    let repository =
        store::repository::get_repository_tx(&mut *tx, ctx.tenant, input.repository_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "blog.publish: read repository");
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
            tracing::error!(%error, action, "blog.publish: open the credential");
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

    // Read every document's bytes and compute each file's digest for the snapshot.
    let mut planned: Vec<PlannedFile> = Vec::with_capacity(input.files.len());
    let mut article_html: Option<String> = None;
    let mut dossier_toml: Option<String> = None;
    for file in &input.files {
        let source = match (&file.document_id, &file.backlog_edit) {
            (Some(id), None) => {
                let loaded = fetch_bytes(&mut *tx, ctx.tenant, *id, action).await?;
                let digest = digest(&loaded.bytes);
                // The evidence write (R09.8) reads the article and its dossier from the plan.
                if file.repo_path.starts_with("blog/") && file.repo_path.ends_with(".html") {
                    article_html = Some(String::from_utf8(loaded.bytes.clone()).map_err(|_| {
                        invalid("files", "article_not_text", "the article HTML is not UTF-8")
                    })?);
                } else if file.repo_path.starts_with("docs/blog/research/")
                    && file.repo_path.ends_with(".toml")
                {
                    dossier_toml = Some(String::from_utf8(loaded.bytes.clone()).map_err(|_| {
                        invalid("files", "dossier_not_text", "the dossier TOML is not UTF-8")
                    })?);
                }
                PlannedSource::Document {
                    bytes: loaded.bytes,
                    digest,
                }
            }
            (None, Some(edit)) => {
                let digest = digest(format!("{}\0{}", edit.anchor, edit.row).as_bytes());
                PlannedSource::Backlog {
                    edit: edit.clone(),
                    digest,
                }
            }
            _ => {
                return Err(invalid(
                    &file.repo_path,
                    "invalid_source",
                    "exactly one source",
                ));
            }
        };
        planned.push(PlannedFile {
            repo_path: file.repo_path.clone(),
            source,
        });
    }

    // R09.8: write the article's beat-to-claim evidence before any GitHub transport call. A plan
    // without its article and dossier documents, or an article without a passing review, refuses
    // here — leaving no branch, commit or PR.
    let article_html = article_html.ok_or_else(|| {
        invalid(
            "files",
            "article_document_required",
            "the plan must carry the article HTML as a stored document",
        )
    })?;
    let dossier_toml = dossier_toml.ok_or_else(|| {
        invalid(
            "files",
            "dossier_document_required",
            "the plan must carry the dossier TOML as a stored document",
        )
    })?;
    write_article_evidence(
        &mut *tx,
        ctx.tenant,
        &input.slug,
        &article_html,
        &dossier_toml,
    )
    .await?;

    let snapshot = snapshot_sha(&input.base, &planned);
    let branch = format!("blog/{}", input.slug);

    // Adoption: an open PR on this article's branch either carries this snapshot (adopt it) or a
    // different one (refuse — the transport has no ref-update, and a stale PR must not be reused).
    let open = github
        .list_pulls(&repo)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    if let Some(pull) = open.iter().find(|pull| pull.head.ref_name == branch) {
        if body_names_snapshot(pull.body.as_deref(), &snapshot) {
            return Ok(HandlerOutput::ok(BlogPublishOut {
                branch,
                commit_sha: pull.head.sha.clone(),
                pr_number: pull.number,
                pr_url: pull.html_url.clone(),
                adopted: true,
                files: planned.iter().map(|file| file.repo_path.clone()).collect(),
                snapshot_sha: snapshot,
            }));
        }
        return Err(conflict(
            "adopted_plan_changed",
            format!(
                "PR #{} already covers {branch} with a different snapshot; the transport has no ref-update, so close it or publish the same plan",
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

    // Resolve the final bytes: documents as stored, backlog edits against the base blob.
    let mut final_bytes: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for file in &planned {
        let bytes = match &file.source {
            PlannedSource::Document { bytes, .. } => bytes.clone(),
            PlannedSource::Backlog { edit, .. } => {
                let base = base_entry(&remote, &file.repo_path).ok_or_else(|| {
                    conflict(
                        "backlog_file_missing",
                        format!("{} is not in the {} tree", file.repo_path, input.base),
                    )
                })?;
                let blob = github
                    .blob(&repo, &base.sha)
                    .await
                    .map_err(|error| crate::blog::github_failure(action, error))?;
                apply_backlog_edit(&blob, edit, &file.repo_path)?
            }
        };
        final_bytes.insert(file.repo_path.clone(), bytes);
    }

    // One blob per changed file; an unchanged file is skipped.
    let mut changes: Vec<TreeChange> = Vec::new();
    for (path, bytes) in &final_bytes {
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
        return Err(conflict(
            "nothing_to_publish",
            "every file in the plan is already byte-identical on the base branch",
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
        "blog: publish {slug}\n\nsnapshot: {snapshot}\nfiles: {count}\n\nSigned-off-by: {login} <{id}+{login}@users.noreply.github.com>",
        slug = input.slug,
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
                format!("{branch} already exists; refusing to open a second PR for this article"),
            ),
            other => crate::blog::github_failure(action, other),
        })?;
    let body = format!(
        "Automated publish of the reviewed article `{slug}`.\n\n\
         - snapshot: `{snapshot}`\n\
         - article: `blog/{slug}.html`\n\
         - files changed: {count}\n\n\
         This PR is the human gate. Conveyor never merges it; retrieval is verified by a second \
         run pinned to the merge commit.\n",
        slug = input.slug,
        count = changes.len()
    );
    let pull = github
        .open_pull(
            &repo,
            &format!("blog: publish {}", input.slug),
            &body,
            &branch,
            &input.base,
        )
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    Ok(HandlerOutput::created(BlogPublishOut {
        branch,
        commit_sha: commit,
        pr_number: pull.number,
        pr_url: pull.html_url,
        adopted: false,
        files: final_bytes.keys().cloned().collect(),
        snapshot_sha: snapshot,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(path: &str, bytes: &[u8]) -> PlannedFile {
        PlannedFile {
            repo_path: path.to_owned(),
            source: PlannedSource::Document {
                bytes: bytes.to_vec(),
                digest: digest(bytes),
            },
        }
    }

    fn plan() -> Vec<PlannedFile> {
        vec![
            doc("blog/x.html", b"html"),
            doc("docs/blog/research/x.toml", b"toml"),
            PlannedFile {
                repo_path: BACKLOG_PATH.to_owned(),
                source: PlannedSource::Backlog {
                    edit: BacklogEditIn {
                        anchor: "## Published".to_owned(),
                        row: "| x |".to_owned(),
                    },
                    digest: digest(b"edit"),
                },
            },
        ]
    }

    #[test]
    fn the_snapshot_is_order_independent() {
        let mut reversed = plan();
        reversed.reverse();
        assert_eq!(
            snapshot_sha("main", &plan()),
            snapshot_sha("main", &reversed)
        );
        assert_ne!(
            snapshot_sha("main", &plan()),
            snapshot_sha("trunk", &plan())
        );
    }

    #[test]
    fn a_backlog_row_is_inserted_after_its_anchor() {
        let base = b"# Backlog\n\n## Published\n| a |\n\n## Draft\n| b |\n";
        let edit = BacklogEditIn {
            anchor: "## Published".to_owned(),
            row: "| x |".to_owned(),
        };
        let out = apply_backlog_edit(base, &edit, BACKLOG_PATH).expect("edit");
        let text = String::from_utf8(out).expect("utf8");
        assert!(text.contains("## Published\n| x |\n| a |"), "{text}");
    }

    #[test]
    fn a_missing_anchor_is_refused() {
        let edit = BacklogEditIn {
            anchor: "## Published".to_owned(),
            row: "| x |".to_owned(),
        };
        let error = apply_backlog_edit(b"# Backlog\n", &edit, BACKLOG_PATH).expect_err("no anchor");
        assert_eq!(error.code, "backlog_anchor_missing");
    }
}
