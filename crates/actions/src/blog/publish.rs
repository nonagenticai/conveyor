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

use chrono::NaiveDate;
use conveyor_domain::TenantId;
use conveyor_domain::blog::{RqChange, RqEntry, RqError, check_rq_change};
use conveyor_store as store;
use conveyor_store::blog_evidence::NewArticleEvidence;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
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
/// `docs/blog/research-questions.md` — the one register path a publish plan may edit, and only
/// through a typed [`RegisterEditIn`].
pub const REGISTER_PATH: &str = "docs/blog/research-questions.md";

const STANCES: [&str; 4] = ["supports", "complicates", "refutes", "context"];

fn invalid(field: &str, code: &'static str, detail: impl Into<String>) -> ActionError {
    let detail = detail.into();
    let mut error = ActionError::new(422, code, detail.clone());
    error.errors.push(FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail,
    });
    error
}

/// A typed refusal that carries the stable code at both the error and field level.
fn refusal(field: &str, code: &'static str, detail: impl Into<String>) -> ActionError {
    invalid(field, code, detail)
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

/// Accept a register edit's `rqs` either as the action's JSON array or as the manifest contract's
/// comma-separated `rqs:` string, so a process input template can pass `steps.3.output.rqs`
/// directly without re-joining it into an array.
fn deserialize_rqs<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(String),
        Many(Vec<String>),
    }
    let split = |text: &str| {
        text.split(',')
            .map(str::trim)
            .filter(|entry| !entry.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let values = match OneOrMany::deserialize(deserializer)? {
        OneOrMany::One(text) => split(&text),
        OneOrMany::Many(values) => values.iter().flat_map(|value| split(value)).collect(),
    };
    Ok(values)
}

/// A typed edit to `docs/blog/research-questions.md`: append the article to the named RQ's
/// `articles:` list. The applied bytes are deterministic; a repeat listing is a no-op.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RegisterEditIn {
    /// The single research-question id (`RQ-1`) for the one-RQ form. Absent/null when `rqs` is
    /// used, or for a zero-RQ article.
    #[serde(default)]
    pub rq: Option<String>,
    /// One edit per manifest RQ: each entry is `RQ-n` or `RQ-n:stance` (the manifest `rqs:`
    /// spelling). The edit must cover every RQ the article manifest declares.
    #[serde(default, deserialize_with = "deserialize_rqs")]
    #[schemars(with = "Vec<String>")]
    pub rqs: Vec<String>,
    /// The article slug appended to each RQ's `articles:` list (must be the published slug).
    pub article_slug: String,
    /// The stance written after the slug (`supports`, `complicates`, `refutes`, `context`).
    /// Absent: derived from the article manifest's `rqs:` pair. A supplied stance that
    /// contradicts the manifest is refused.
    #[serde(default)]
    pub stance: Option<String>,
}

/// One file in the publish plan.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PublishFileIn {
    /// The repository-relative path the file occupies.
    pub repo_path: String,
    /// The stored document whose bytes become the file. Exactly one of this, `backlog_edit` and
    /// `register_edit`.
    #[serde(default)]
    pub document_id: Option<Uuid>,
    /// A row edit against an existing file. Exactly one of this, `document_id` and
    /// `register_edit`.
    #[serde(default)]
    pub backlog_edit: Option<BacklogEditIn>,
    /// A typed research-question register edit, accepted only for `docs/blog/research-questions.md`.
    #[serde(default)]
    pub register_edit: Option<RegisterEditIn>,
}

/// One captured web-evidence document carried in the publish plan.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptureIn {
    /// The stored capture document whose bytes become `<stem>.md` (via `research.web_capture`).
    pub document_id: Uuid,
    /// The captured page URL.
    pub url: String,
    /// When the page was fetched (RFC 3339 UTC); absent takes the document meta or created_at.
    #[serde(default)]
    pub fetched_at: Option<String>,
    /// The page title; absent takes the document title or the URL.
    #[serde(default)]
    pub title: Option<String>,
    /// Expected sha256 of the captured Markdown bytes; a disagreement is refused.
    #[serde(default)]
    pub text_sha256: Option<String>,
}

/// `blog.publish` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlogPublishIn {
    /// The `repository` row naming the homepage repository and its write credential. Absent (or
    /// a row with no credential) refuses `publish_not_configured`.
    #[serde(default)]
    pub repository_id: Option<Uuid>,
    /// The base branch the PR targets (e.g. `main`).
    pub base: String,
    /// The article slug. The branch is `blog/<slug>` and one article has one PR.
    pub slug: String,
    /// The ordered file plan.
    pub files: Vec<PublishFileIn>,
    /// Captured web evidence documents published as `<stem>.md`, `<stem>.json` and
    /// `web/index.json` under `docs/blog/research/<slug>/web/`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub captures: Vec<CaptureIn>,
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
    /// A typed register edit applied to the base register.
    Register { bytes: Vec<u8>, digest: String },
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
/// The allowed set is exactly the four artefacts plus the figure set R02 splices and the one
/// research-question register path: a figure's committed source under `docs/blog/figures/<slug>/`
/// and its committed render under `assets/blog/figures/<slug>/`, and `docs/blog/research-questions.md`.
/// A path outside this set is refused, so the plan cannot publish an arbitrary file (R10.2).
fn allowed_plan_path(path: &str, slug: &str) -> bool {
    let article = format!("blog/{slug}.html");
    let research = format!("docs/blog/research/{slug}.toml");
    let og = format!("assets/og/blog-{slug}.png");
    let figure_source = format!("docs/blog/figures/{slug}/");
    let figure_render = format!("assets/blog/figures/{slug}/");
    let capture_dir = format!("docs/blog/research/{slug}/web/");
    let direct_capture = path.strip_prefix(&capture_dir).is_some_and(|rest| {
        !rest.is_empty()
            && !rest.contains('/')
            && (rest.ends_with(".md") || rest.ends_with(".json"))
            && rest.len() > 3
    });
    path == article
        || path == research
        || path == og
        || path == BACKLOG_PATH
        || path == REGISTER_PATH
        || (path.starts_with(&figure_source) && path.len() > figure_source.len())
        || (path.starts_with(&figure_render) && path.len() > figure_render.len())
        || direct_capture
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
                    "{} is outside the publish plan: the four artefacts, {REGISTER_PATH}, the \
                     figure set under docs/blog/figures/<slug>/ and assets/blog/figures/<slug>/, \
                     plus direct .md/.json captures under docs/blog/research/<slug>/web/",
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
        match (&file.document_id, &file.backlog_edit, &file.register_edit) {
            (Some(_), None, None) | (None, Some(_), None) | (None, None, Some(_)) => {}
            _ => {
                return Err(invalid(
                    &format!("files[{index}]"),
                    "invalid_source",
                    "exactly one of document_id, backlog_edit and register_edit is required",
                ));
            }
        }
        if let Some(edit) = &file.register_edit {
            if file.repo_path != REGISTER_PATH {
                return Err(invalid(
                    &format!("files[{index}].repo_path"),
                    "invalid_path",
                    format!(
                        "a register_edit is accepted only for {REGISTER_PATH}, not {}",
                        file.repo_path
                    ),
                ));
            }
            if edit.article_slug.trim().is_empty() {
                return Err(invalid(
                    &format!("files[{index}].register_edit"),
                    "invalid_value",
                    "register_edit needs a non-empty article_slug",
                ));
            }
            for raw in &edit.rqs {
                let raw = raw.trim();
                if raw.is_empty() {
                    continue;
                }
                let (rq, stance) = match raw.split_once(':') {
                    Some((rq, stance)) => (rq.trim(), Some(stance.trim())),
                    None => (raw, None),
                };
                if rq.is_empty() {
                    return Err(invalid(
                        &format!("files[{index}].register_edit.rqs"),
                        "register_edit_invalid",
                        format!("rqs entry {raw:?} has no RQ id"),
                    ));
                }
                if let Some(stance) = stance
                    && !is_stance(stance)
                {
                    return Err(invalid(
                        &format!("files[{index}].register_edit.rqs"),
                        "register_stance_invalid",
                        format!("{stance:?} is not one of {}", STANCES.join(", ")),
                    ));
                }
            }
        }
        if file.repo_path == REGISTER_PATH && file.register_edit.is_none() {
            return Err(invalid(
                &format!("files[{index}]"),
                "invalid_source",
                format!("{REGISTER_PATH} is published only through a register_edit"),
            ));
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
    let mut capture_urls: BTreeSet<&str> = BTreeSet::new();
    for (index, capture) in input.captures.iter().enumerate() {
        let url = capture.url.trim();
        if url.is_empty() {
            return Err(invalid(
                &format!("captures[{index}].url"),
                "invalid_capture",
                "the capture url must not be empty",
            ));
        }
        if !capture_urls.insert(url) {
            return Err(invalid(
                &format!("captures[{index}].url"),
                "duplicate_capture",
                format!("capture url {url:?} appears twice in the plan"),
            ));
        }
    }
    Ok(())
}

/// The deterministic stem `scripts/research.py::_stem` gives a captured URL: the last 48 chars of
/// the lowercased URL with non-alphanumeric runs collapsed to `-`, plus the first 8 hex chars of
/// the sha256 of the URL.
pub fn capture_stem(url: &str) -> String {
    let lowered = url.to_lowercase();
    let mut normalized = String::new();
    let mut dash = false;
    for ch in lowered.chars() {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
            normalized.push(ch);
            dash = false;
        } else if !dash {
            normalized.push('-');
            dash = true;
        }
    }
    let trimmed = normalized.trim_matches('-');
    let chars: Vec<char> = trimmed.chars().collect();
    let tail: String = if chars.len() > 48 {
        chars[chars.len() - 48..].iter().collect()
    } else {
        trimmed.to_owned()
    };
    let tail = tail.trim_matches('-');
    let tail = if tail.is_empty() { "item" } else { tail };
    format!("{tail}-{}", &digest(url.as_bytes())[..8])
}

/// One generated capture sidecar (`<stem>.json`).
#[derive(Serialize)]
struct CaptureSidecar<'a> {
    url: &'a str,
    fetched_at: &'a str,
    title: &'a str,
    text_path: &'a str,
    text_sha256: &'a str,
    links: &'a [String],
}

/// One generated `web/index.json` row, field order matching the homepage capture index.
#[derive(Serialize)]
struct CaptureIndexRow {
    url: String,
    fetched_at: String,
    text_path: String,
    title: String,
    text_sha256: String,
}

/// Remove one planned document file and return its bytes, if present.
fn remove_planned_document(planned: &mut Vec<PlannedFile>, repo_path: &str) -> Option<Vec<u8>> {
    let index = planned
        .iter()
        .position(|file| file.repo_path == repo_path)?;
    match planned.remove(index).source {
        PlannedSource::Document { bytes, .. } => Some(bytes),
        _ => None,
    }
}

/// The article manifest's required `published: YYYY-MM-DD` date.
///
/// The date lives in the `<!--build ... -->` manifest at byte 0, never in arbitrary HTML lines.
/// Publish refuses an article without a manifest or with a missing/unparseable published date,
/// so the artefact and capture date ordering below can never be skipped.
fn article_published_date(article_html: &str) -> Result<NaiveDate, ActionError> {
    let parsed = conveyor_blog::parse_manifest(article_html).ok_or_else(|| {
        invalid(
            "files",
            "manifest_published_invalid",
            "the article must begin with a <!--build ... --> manifest carrying published: YYYY-MM-DD",
        )
    })?;
    let raw = parsed
        .fields
        .get("published")
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            invalid(
                "files",
                "manifest_published_invalid",
                "the article manifest has no published: YYYY-MM-DD date",
            )
        })?;
    NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|_| {
        invalid(
            "files",
            "manifest_published_invalid",
            format!("the article manifest published date {raw:?} is not YYYY-MM-DD"),
        )
    })
}

/// The leading `YYYY-MM-DD` date of a timestamp string, when it parses.
fn iso_date_prefix(value: &str) -> Option<NaiveDate> {
    let trimmed = value.trim();
    let candidate = trimmed.get(..10).unwrap_or(trimmed);
    NaiveDate::parse_from_str(candidate, "%Y-%m-%d").ok()
}

/// Validate a capture index document and its referenced planned files: every row must carry
/// `url`, `fetched_at`, `text_path`, `title` and `text_sha256`, the `text_path` must be a direct
/// file under `docs/blog/research/<slug>/web/`, non-empty, and its bytes must hash to the row's
/// `text_sha256`.
fn validate_capture_index(
    slug: &str,
    planned: &[PlannedFile],
    base_files: &BTreeMap<String, Vec<u8>>,
    published: NaiveDate,
    index_bytes: &[u8],
) -> Result<Vec<Value>, ActionError> {
    let value: Value = serde_json::from_slice(index_bytes).map_err(|error| {
        invalid(
            "files",
            "capture_index_invalid",
            format!("web/index.json is not valid JSON: {error}"),
        )
    })?;
    let rows = value.as_array().ok_or_else(|| {
        invalid(
            "files",
            "capture_index_invalid",
            "web/index.json must be a JSON array of capture rows",
        )
    })?;
    let prefix = format!("docs/blog/research/{slug}/web/");
    for (index, row) in rows.iter().enumerate() {
        let object = row.as_object().ok_or_else(|| {
            invalid(
                "files",
                "capture_index_invalid",
                format!("capture index row {index} is not a JSON object"),
            )
        })?;
        for field in ["url", "fetched_at", "text_path", "title", "text_sha256"] {
            let present = object
                .get(field)
                .and_then(Value::as_str)
                .is_some_and(|value| !value.trim().is_empty());
            if !present {
                return Err(invalid(
                    "files",
                    "capture_index_invalid",
                    format!("capture index row {index} has no {field}"),
                ));
            }
        }
        let url = object["url"].as_str().expect("validated url").trim();
        if conveyor_blog::is_repository_document_reference(url) {
            return Err(invalid(
                "files",
                "source_capture_invalid",
                format!(
                    "capture index row {index} url {url:?} is a repository document; a conveyor repository path is an artefact (kind repo_path), not a captured published secondary source"
                ),
            ));
        }
        let fetched_at = object["fetched_at"]
            .as_str()
            .expect("validated fetched_at")
            .trim();
        let captured_on = iso_date_prefix(fetched_at).ok_or_else(|| {
            invalid(
                "files",
                "capture_date_invalid",
                format!(
                    "capture index row {index} fetched_at {fetched_at:?} is not a YYYY-MM-DD timestamp"
                ),
            )
        })?;
        if captured_on > published {
            return Err(invalid(
                "files",
                "date_after_published",
                format!(
                    "capture index row {index} url {url:?} was fetched {captured_on}, after the article published date {published}"
                ),
            ));
        }
        let text_path = object
            .get("text_path")
            .and_then(Value::as_str)
            .expect("validated text_path")
            .trim();
        let rest = text_path.strip_prefix(&prefix).ok_or_else(|| {
            invalid(
                "files",
                "capture_index_invalid",
                format!("capture index row {index} names text_path {text_path:?} outside {prefix}"),
            )
        })?;
        if rest.is_empty() || rest.contains('/') {
            return Err(invalid(
                "files",
                "capture_index_invalid",
                format!(
                    "capture index row {index} names text_path {text_path:?} that is not a direct file under {prefix}"
                ),
            ));
        }
        let planned_bytes = planned.iter().find_map(|file| {
            if file.repo_path != text_path {
                return None;
            }
            match &file.source {
                PlannedSource::Document { bytes, .. } => Some(bytes.as_slice()),
                _ => None,
            }
        });
        let bytes = planned_bytes
            .or_else(|| base_files.get(text_path).map(Vec::as_slice))
            .ok_or_else(|| {
                invalid(
                    "files",
                    "capture_index_invalid",
                    format!(
                        "capture index row {index} names text_path {text_path:?}, which is not a planned file or a base capture file"
                    ),
                )
            })?;
        if bytes.is_empty() {
            return Err(invalid(
                "files",
                "capture_index_invalid",
                format!("capture index row {index} text_path {text_path:?} is empty"),
            ));
        }
        let want = object
            .get("text_sha256")
            .and_then(Value::as_str)
            .expect("validated text_sha256")
            .trim();
        let got = digest(bytes);
        if got != want {
            return Err(invalid(
                "files",
                "capture_index_invalid",
                format!(
                    "capture index row {index} text_sha256 {want:?} does not match {text_path:?} ({got})"
                ),
            ));
        }
    }
    Ok(rows.clone())
}

/// Require every URL a dossier cites (its `[[source]].url`) to have a capture index row.
fn validate_dossier_captures(
    dossier_toml: &str,
    slug: &str,
    index_rows: &[Value],
) -> Result<(), ActionError> {
    let dossier = conveyor_blog::model::Dossier::parse_toml(dossier_toml)
        .map_err(|error| invalid("files", "dossier_invalid_toml", error.to_string()))?;
    for source in &dossier.source {
        let Some(url) = source
            .url
            .as_deref()
            .map(str::trim)
            .filter(|url| !url.is_empty())
        else {
            continue;
        };
        let covered = index_rows.iter().any(|row| {
            row.get("url")
                .and_then(Value::as_str)
                .is_some_and(|indexed| indexed.trim() == url.trim())
        });
        if !covered {
            return Err(invalid(
                "files",
                "capture_missing",
                format!(
                    "the dossier cites url {url:?}, which has no capture index row under docs/blog/research/{slug}/web/index.json"
                ),
            ));
        }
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
                PlannedSource::Register { digest, .. } => digest.as_str(),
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

/// One capture index summary row carried in the PR body.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CaptureSummary {
    url: String,
    title: String,
    fetched_at: String,
}

/// Read the final capture index rows the publish plan carries, for the PR body summary.
fn capture_summaries(slug: &str, final_bytes: &BTreeMap<String, Vec<u8>>) -> Vec<CaptureSummary> {
    let path = format!("docs/blog/research/{slug}/web/index.json");
    let Some(bytes) = final_bytes.get(&path) else {
        return Vec::new();
    };
    let Ok(Value::Array(rows)) = serde_json::from_slice::<Value>(bytes) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for row in rows {
        let Some(object) = row.as_object() else {
            continue;
        };
        let field = |key: &str| {
            object
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or_default()
        };
        let url = field("url");
        if url.is_empty() {
            continue;
        }
        let title = field("title");
        out.push(CaptureSummary {
            url: url.to_owned(),
            title: if title.is_empty() {
                url.to_owned()
            } else {
                title.to_owned()
            },
            fetched_at: field("fetched_at").to_owned(),
        });
    }
    out
}

/// The data the publish PR body summarises, derived from the plan that is being opened.
struct PublishPrBody<'a> {
    slug: &'a str,
    snapshot: &'a str,
    article_html: &'a str,
    dossier: &'a conveyor_blog::model::Dossier,
    authored_paths: &'a [String],
    captures: &'a [CaptureSummary],
    evidence_rows: usize,
    article_stances: &'a BTreeMap<String, String>,
    evidence_level: &'a str,
}

/// Compose the human-review PR body: verbatim claim, RQ/evidence stance, sources and captures,
/// snapshot, authored paths, and the validation that ran. The authored paths are listed without
/// a fixed changed-file count because the homepage CI job rebuilds and commits `dist/`.
fn publish_pr_body(data: &PublishPrBody<'_>) -> String {
    let fields = conveyor_blog::parse_manifest(data.article_html)
        .map(|parsed| parsed.fields)
        .unwrap_or_default();
    let field = |key: &str| {
        fields
            .get(key)
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
    };
    let claim = field("claim");
    let evidence = field("evidence")
        .map(str::to_owned)
        .or_else(|| (!data.evidence_level.is_empty()).then(|| data.evidence_level.to_owned()));
    let rqs = field("rqs").map(str::to_owned).or_else(|| {
        (!data.article_stances.is_empty()).then(|| {
            data.article_stances
                .iter()
                .map(|(rq, stance)| format!("{rq}:{stance}"))
                .collect::<Vec<_>>()
                .join(", ")
        })
    });
    let sources_field = field("sources").unwrap_or("");
    let research = field("research")
        .map(|path| format!("docs/blog/{path}"))
        .unwrap_or_else(|| format!("docs/blog/research/{}.toml", data.slug));

    let mut out = String::new();
    out.push_str(&format!(
        "Automated publish of the reviewed article `{}`.\n\n",
        data.slug
    ));
    out.push_str(&format!("- snapshot: `{}`\n", data.snapshot));
    out.push_str(&format!("- article: `blog/{}.html`\n", data.slug));
    out.push_str(&format!("- dossier: `{research}`\n"));

    out.push_str("\n### Claim\n\n");
    match claim {
        Some(claim) => out.push_str(&format!("> {claim}\n\n")),
        None => out.push_str("Not declared in the article manifest.\n\n"),
    }

    out.push_str("### Stance\n\n");
    out.push_str(&format!(
        "- evidence: {}\n",
        evidence
            .as_deref()
            .unwrap_or("not declared in the manifest")
    ));
    out.push_str(&format!(
        "- rqs: {}\n",
        rqs.as_deref().unwrap_or("none declared")
    ));
    if !data.article_stances.is_empty() {
        let mut moved = Vec::new();
        let mut listed = Vec::new();
        for (rq, stance) in data.article_stances {
            match status_for_stance(stance, data.evidence_level) {
                Some(status) => moved.push(format!("{rq} -> {status}")),
                None => listed.push(format!("{rq} ({stance})")),
            }
        }
        if !moved.is_empty() {
            out.push_str(&format!(
                "- RQ register status move: {}\n",
                moved.join(", ")
            ));
        }
        if !listed.is_empty() {
            out.push_str(&format!(
                "- RQ register listing only (status unchanged): {}\n",
                listed.join(", ")
            ));
        }
    }

    out.push_str("\n### Sources and captures\n\n");
    let mut listed_urls: BTreeSet<String> = BTreeSet::new();
    let mut seen_ids: BTreeSet<&str> = BTreeSet::new();
    let mut any_source = false;
    let manifest_ids = sources_field
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty() && *id != "none");
    for id in manifest_ids.chain(data.dossier.source.iter().map(|s| s.id.as_str())) {
        if !seen_ids.insert(id) {
            continue;
        }
        if let Some(source) = data.dossier.source.iter().find(|source| source.id == id) {
            any_source = true;
            out.push_str(&format!("- source `{}`", source.id));
            if let Some(url) = source
                .url
                .as_deref()
                .map(str::trim)
                .filter(|url| !url.is_empty())
            {
                listed_urls.insert(url.to_owned());
                out.push_str(&format!(" — {url}"));
                if let Some(capture) = data.captures.iter().find(|capture| capture.url == url) {
                    out.push_str(&format!(
                        " — \"{}\" (fetched {})",
                        capture.title, capture.fetched_at
                    ));
                }
            }
            out.push('\n');
        } else {
            any_source = true;
            out.push_str(&format!(
                "- source `{id}` (no dossier entry in this plan)\n"
            ));
        }
    }
    for capture in data
        .captures
        .iter()
        .filter(|capture| !listed_urls.contains(&capture.url))
    {
        any_source = true;
        out.push_str(&format!(
            "- capture {} — \"{}\" (fetched {})\n",
            capture.url, capture.title, capture.fetched_at
        ));
    }
    if !any_source {
        out.push_str("- none in this plan\n");
    }

    out.push_str("\n### Authored paths in this commit\n\n");
    for path in data.authored_paths {
        out.push_str(&format!("- `{path}`\n"));
    }
    out.push_str(
        "\nHomepage CI rebuilds and commits generated `dist/` files on article PRs (`blog-dist`), \
         so the PR's full diff includes generated files beyond this list.\n",
    );

    out.push_str("\n### Validation\n\n");
    out.push_str(
        "- `blog.publish` validated the plan: allowed artefact paths, article manifest and dates, \
         dossier dates, capture index hashes and URL coverage, and any RQ register edit.\n",
    );
    out.push_str(
        "- `blog.review` holds a passing certification for this dossier (required before \
         publication).\n",
    );
    out.push_str(&format!(
        "- Article-to-claim evidence ledger updated ({} new row(s); idempotent).\n",
        data.evidence_rows
    ));
    out.push_str(
        "- Homepage CI runs `make verify` (homepage unit tests, `scripts/blog_check.py --check`, \
         `scripts/blog_index.py --check`, link/perf checks, dist drift) on this PR; the \
         `blog-dist` job rebuilds and commits `dist/`.\n",
    );

    out.push_str("\n### What the human is approving\n\n");
    out.push_str(
        "The reviewed article page and manifest (claim, evidence and RQ stance), its sources and \
         captures, OG card, backlog row and any RQ register edit listed above.\n\n",
    );
    out.push_str(
        "This PR is the human gate. Conveyor never merges it; retrieval is verified by a second \
         run pinned to the merge commit.\n",
    );
    out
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

/// Load one plan document's bytes: an object-backed document through the documents store, or a
/// text-body document (as `blog.render` and `blog.dossier_merge` store the article and dossier).
async fn load_plan_document(
    tx: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    action: &'static str,
) -> Result<Vec<u8>, ActionError> {
    let record = store::document::get_document_tx(&mut *tx, tenant, id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "blog.publish: read the plan document");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("such document"))?;
    if record.object_key.is_some() {
        return Ok(fetch_bytes(&mut *tx, tenant, id, action).await?.bytes);
    }
    record
        .body
        .map(String::into_bytes)
        .ok_or_else(|| ActionError::resource_not_found("such document bytes"))
}

// ── the research-question register edit (P4.6) ─────────────────────────────────────────────

fn is_stance(value: &str) -> bool {
    STANCES.contains(&value)
}

/// The article manifest's `rqs:` pairs (`RQ-n:stance`), as the homepage register names them.
fn article_rq_stances(article_html: &str) -> BTreeMap<String, String> {
    let report = conveyor_blog::manifest_parse("", article_html);
    let mut out = BTreeMap::new();
    let Some(raw) = report.fields.get("rqs") else {
        return out;
    };
    for entry in raw.split(',') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        if let Some((id, stance)) = entry.split_once(':') {
            let id = id.trim();
            let stance = stance.trim();
            if !id.is_empty() && is_stance(stance) {
                out.insert(id.to_owned(), stance.to_owned());
            }
        }
    }
    out
}

/// The article manifest's `evidence:` level (`hypothesis | demonstrated | measured`), lowercased.
/// Absent when the manifest does not declare one.
fn article_evidence_level(article_html: &str) -> String {
    let report = conveyor_blog::manifest_parse("", article_html);
    report
        .fields
        .get("evidence")
        .map(|value| value.trim().to_ascii_lowercase())
        .unwrap_or_default()
}

/// Whether an article's evidence level is observational enough to move an RQ status.
///
/// Per BLOG-SPEC §6 and the site taxonomy, `hypothesis` is argued from theory and design intent
/// with no measurement; only `demonstrated` (observed at least once with a dated artefact) and
/// `measured` (quantified on a stated population and method) count as evidence that moved a
/// research question (BLOG-SPEC §13 row 7). A missing or unrecognised level moves nothing.
fn evidence_moves_status(evidence_level: &str) -> bool {
    matches!(evidence_level, "demonstrated" | "measured")
}

/// The register status a manifest stance moves an RQ to, when the article's evidence level can
/// move it. `context` moves nothing in every case, and `hypothesis` never moves it.
fn status_for_stance(stance: &str, evidence_level: &str) -> Option<&'static str> {
    if !evidence_moves_status(evidence_level) {
        return None;
    }
    match stance {
        "supports" => Some("supported"),
        "complicates" => Some("partial"),
        "refutes" => Some("contradicted"),
        _ => None,
    }
}

/// The RQ id on a register heading line (`RQ-1 — …`, optionally with a markdown `#` prefix).
fn heading_rq_id(line: &str) -> Option<String> {
    let trimmed = line.trim_start_matches(' ');
    let body = match trimmed.strip_prefix('#') {
        Some(rest) => rest.trim_start_matches('#').trim_start(),
        None => trimmed,
    };
    let rest = body.strip_prefix("RQ-")?;
    let digits = rest
        .bytes()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    if digits == 0 {
        return None;
    }
    if rest
        .as_bytes()
        .get(digits)
        .is_some_and(|byte| byte.is_ascii_alphanumeric())
    {
        return None;
    }
    Some(format!("RQ-{}", &rest[..digits]))
}

/// A `key: value` register field line (`^[a-z]+:` with no leading space, homepage parser).
fn field_parts(line: &str) -> Option<(&str, &str)> {
    if line.starts_with(' ') {
        return None;
    }
    let (key, rest) = line.split_once(':')?;
    if key.is_empty() || !key.bytes().all(|byte| byte.is_ascii_lowercase()) {
        return None;
    }
    Some((key, rest.trim_start()))
}

/// One `articles:` entry: the slug and its optional stance.
fn parse_articles_value(value: &str) -> Result<Vec<(String, Option<String>)>, ()> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed == "—" || trimmed == "-" {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for raw in trimmed.split(',') {
        let part = raw.trim();
        if part.is_empty() {
            return Err(());
        }
        let Some(rest) = part.strip_prefix('`') else {
            return Err(());
        };
        let Some((slug, after)) = rest.split_once('`') else {
            return Err(());
        };
        let bytes = slug.as_bytes();
        if bytes.is_empty()
            || !(bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
            || !bytes
                .iter()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
        {
            return Err(());
        }
        let after = after.trim();
        let stance = if after.is_empty() {
            None
        } else {
            let Some(inner) = after
                .strip_prefix('(')
                .and_then(|rest| rest.strip_suffix(')'))
            else {
                return Err(());
            };
            let stance = inner.trim();
            if !is_stance(stance) {
                return Err(());
            }
            Some(stance.to_owned())
        };
        out.push((slug.to_owned(), stance));
    }
    Ok(out)
}

/// The register markdown blocks: `(rq id, heading line index, block end exclusive)`.
fn register_blocks(lines: &[&str]) -> Vec<(String, usize, usize)> {
    let mut blocks = Vec::new();
    let mut current: Option<(String, usize)> = None;
    for (index, line) in lines.iter().enumerate() {
        if let Some(id) = heading_rq_id(line) {
            if let Some((previous, start)) = current.take() {
                blocks.push((previous, start, index));
            }
            current = Some((id, index));
        }
    }
    if let Some((id, start)) = current {
        blocks.push((id, start, lines.len()));
    }
    blocks
}

/// The `articles:` field span and value for one block: `(field line, last content line, value)`.
fn block_articles(
    plain: &[&str],
    start: usize,
    end: usize,
) -> Result<Option<(usize, usize, String)>, ActionError> {
    let mut at: Option<usize> = None;
    let mut stop = end;
    for (index, line) in plain.iter().enumerate().take(end).skip(start) {
        if let Some((key, _)) = field_parts(line) {
            if key == "articles" {
                at = Some(index);
            } else if at.is_some() {
                stop = index;
                break;
            }
        }
    }
    let Some(at) = at else {
        return Ok(None);
    };
    let (_, first) = field_parts(plain[at]).expect("the articles field parsed");
    let mut parts = vec![first.trim().to_owned()];
    let mut last = at;
    for (index, line) in plain.iter().enumerate().take(stop).skip(at + 1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if field_parts(line).is_some() || heading_rq_id(line).is_some() {
            break;
        }
        parts.push(trimmed.to_owned());
        last = index;
    }
    let value = parts
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    Ok(Some((at, last, value)))
}

/// The `status:` field line for one register block, when it carries one.
fn block_status(plain: &[&str], start: usize, end: usize) -> Option<usize> {
    plain
        .iter()
        .enumerate()
        .take(end)
        .skip(start)
        .find_map(|(index, line)| {
            field_parts(line)
                .filter(|(key, _)| *key == "status")
                .map(|_| index)
        })
}

/// Rewrite a `status:` field line's value, preserving its key spacing and line ending.
fn set_status_line(raw: &str, status: &str) -> String {
    let (body, ending) = match raw.strip_suffix('\n') {
        Some(body) => (body, "\n"),
        None => (raw, ""),
    };
    let Some((prefix, rest)) = body.split_once(':') else {
        return raw.to_owned();
    };
    let leading_len = rest.len() - rest.trim_start().len();
    let leading = &rest[..leading_len];
    let after = &rest[leading_len..];
    let trailing_len = after.len() - after.trim_end().len();
    let trailing = &after[after.len() - trailing_len..];
    let spacing = if leading.is_empty() && after.trim().is_empty() {
        " "
    } else {
        leading
    };
    format!("{prefix}:{spacing}{status}{trailing}{ending}")
}

/// The normalized status a register `status:` line carries, as `parse_register_entries` reads it.
fn status_of_line(line: &str) -> String {
    field_parts(line)
        .filter(|(key, _)| *key == "status")
        .map(|(_, value)| {
            value
                .trim()
                .trim_matches('*')
                .trim_matches('_')
                .trim_matches('`')
                .trim()
                .to_ascii_lowercase()
        })
        .unwrap_or_default()
}

/// Apply one typed register edit to the base `research-questions.md` bytes.
///
/// The edit appends `` `<slug>` (<stance>) `` to the named RQ's `articles:` list (replacing the
/// empty-list `—`) and, only when the article's manifest `evidence:` is `demonstrated` or
/// `measured`, persists the stance-derived `status:` move (`supports` → supported, `complicates`
/// → partial, `refutes` → contradicted; `context` leaves it unchanged). A `hypothesis` article
/// records its listing and leaves the existing status unchanged (BLOG-SPEC §13 row 7). A repeat
/// listing of the same slug with the same status is an identical no-op. A missing RQ block,
/// status line or malformed `articles:` list is a typed refusal.
pub fn apply_register_edit(
    base: &[u8],
    edit: &RegisterEditIn,
    stance: &str,
    evidence_level: &str,
) -> Result<Vec<u8>, ActionError> {
    apply_register_edit_one(
        base,
        edit.rq.as_deref().map(str::trim).unwrap_or(""),
        &edit.article_slug,
        stance,
        evidence_level,
    )
}

/// Apply one typed edit for one RQ to the register bytes.
fn apply_register_edit_one(
    base: &[u8],
    rq: &str,
    article_slug: &str,
    stance: &str,
    evidence_level: &str,
) -> Result<Vec<u8>, ActionError> {
    let text = std::str::from_utf8(base).map_err(|_| {
        refusal(
            "files",
            "register_not_text",
            format!("{REGISTER_PATH} in the base tree is not UTF-8 text"),
        )
    })?;
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let plain: Vec<&str> = lines
        .iter()
        .map(|line| line.strip_suffix('\n').unwrap_or(line))
        .collect();
    let blocks = register_blocks(&plain);
    let Some((_, start, end)) = blocks.into_iter().find(|(id, _, _)| id == rq) else {
        return Err(refusal(
            "files",
            "register_rq_missing",
            format!("{REGISTER_PATH} has no {rq} block"),
        ));
    };
    let Some((at, last, value)) = block_articles(&plain, start, end)? else {
        return Err(refusal(
            "files",
            "register_list_malformed",
            format!("{REGISTER_PATH} {rq} has no articles: list"),
        ));
    };
    let entries = parse_articles_value(&value).map_err(|_| {
        refusal(
            "files",
            "register_list_malformed",
            format!("{REGISTER_PATH} {rq} has a malformed articles: list: {value:?}"),
        )
    })?;
    if let Some((_, existing)) = entries.iter().find(|(slug, _)| slug == article_slug)
        && existing.as_deref() != Some(stance)
    {
        return Err(refusal(
            "files",
            "register_stance_conflict",
            format!(
                "{REGISTER_PATH} {rq} already lists {article_slug} with stance {existing:?}, not {stance:?}"
            ),
        ));
    }
    let already_listed = entries.iter().any(|(slug, _)| slug == article_slug);
    let status_at = if let Some(moved) = status_for_stance(stance, evidence_level) {
        let Some(index) = block_status(&plain, start, end) else {
            return Err(refusal(
                "files",
                "register_status_missing",
                format!("{REGISTER_PATH} {rq} has no status: line"),
            ));
        };
        Some((index, moved))
    } else {
        None
    };
    let status_changed =
        status_at.is_some_and(|(index, moved)| status_of_line(plain[index]) != moved);
    if already_listed && !status_changed {
        // Idempotent repeat: the same slug is already listed and the status line agrees.
        return Ok(base.to_vec());
    }
    let entry = format!("`{article_slug}` ({stance})");
    let capacity = text.len() + entry.len() + 32;
    let new_value = if entries.is_empty() {
        entry
    } else {
        format!("{value}, {entry}")
    };
    let ending = if lines[at].ends_with('\n') { "\n" } else { "" };
    let mut out = String::with_capacity(capacity);
    for (index, raw) in lines.iter().enumerate() {
        if !already_listed && index == at {
            out.push_str("articles: ");
            out.push_str(&new_value);
            out.push_str(ending);
        } else if !already_listed && index > at && index <= last {
            continue;
        } else if status_changed
            && let Some((status_index, moved)) = status_at
            && index == status_index
        {
            out.push_str(&set_status_line(raw, moved));
        } else {
            out.push_str(raw);
        }
    }
    Ok(out.into_bytes())
}

/// Apply one edit per manifest RQ to the base register bytes, in RQ order.
fn apply_register_edits(
    base: &[u8],
    article_slug: &str,
    edits: &[(String, String)],
    evidence_level: &str,
) -> Result<Vec<u8>, ActionError> {
    let mut bytes = base.to_vec();
    for (rq, stance) in edits {
        bytes = apply_register_edit_one(&bytes, rq, article_slug, stance, evidence_level)?;
    }
    Ok(bytes)
}

/// Resolve one plan `register_edit` into one `(rq, stance)` edit per manifest RQ.
///
/// The article manifest is the authority: every RQ the edit names must be declared in the
/// manifest, a supplied stance that contradicts the manifest is refused, and the edit must cover
/// every RQ the manifest declares (the homepage membership rule).
struct ResolvedRegisterEdit {
    rqs: Vec<(String, String)>,
}

fn resolve_register_edits(
    index: usize,
    edit: &RegisterEditIn,
    article_stances: &BTreeMap<String, String>,
    slug: &str,
) -> Result<ResolvedRegisterEdit, ActionError> {
    if edit.article_slug != slug {
        return Err(refusal(
            &format!("files[{index}].register_edit.article_slug"),
            "register_article_mismatch",
            format!(
                "the register edit names article {:?}, but this publish is for {:?}",
                edit.article_slug, slug
            ),
        ));
    }
    let mut requested: Vec<(String, Option<String>)> = Vec::new();
    if let Some(rq) = edit
        .rq
        .as_deref()
        .map(str::trim)
        .filter(|rq| !rq.is_empty())
    {
        requested.push((
            rq.to_owned(),
            edit.stance.as_deref().map(str::trim).map(str::to_owned),
        ));
    }
    for raw in &edit.rqs {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        let (rq, stance) = match raw.split_once(':') {
            Some((rq, stance)) => (rq.trim().to_owned(), Some(stance.trim().to_owned())),
            None => (raw.to_owned(), None),
        };
        if rq.is_empty() {
            return Err(refusal(
                &format!("files[{index}].register_edit.rqs"),
                "register_edit_invalid",
                format!("rqs entry {raw:?} has no RQ id"),
            ));
        }
        let effective = stance.or_else(|| edit.stance.as_deref().map(str::trim).map(str::to_owned));
        requested.push((rq, effective));
    }
    let mut seen: BTreeMap<String, Option<String>> = BTreeMap::new();
    for (rq, stance) in requested {
        if let Some(existing) = seen.get(&rq)
            && *existing != stance
        {
            return Err(refusal(
                &format!("files[{index}].register_edit"),
                "register_stance_conflict",
                format!("the register edit gives {rq} two different stances"),
            ));
        }
        seen.insert(rq, stance);
    }
    for (rq, stance) in &seen {
        let Some(manifest_stance) = article_stances.get(rq) else {
            return Err(refusal(
                &format!("files[{index}].register_edit"),
                "register_rq_not_in_manifest",
                format!(
                    "the register edit lists {rq}, which the article manifest does not declare in rqs:"
                ),
            ));
        };
        let Some(stance) = stance else {
            continue;
        };
        if !is_stance(stance) {
            return Err(refusal(
                &format!("files[{index}].register_edit"),
                "register_stance_invalid",
                format!("{stance:?} is not one of {}", STANCES.join(", ")),
            ));
        }
        if stance != manifest_stance {
            return Err(refusal(
                &format!("files[{index}].register_edit"),
                "register_stance_conflict",
                format!(
                    "the register edit gives {rq} stance {stance:?}, but the article manifest declares {manifest_stance:?}"
                ),
            ));
        }
    }
    let missing: Vec<&str> = article_stances
        .keys()
        .filter(|rq| !seen.contains_key(rq.as_str()))
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        return Err(refusal(
            &format!("files[{index}].register_edit"),
            "register_edit_incomplete",
            format!(
                "the article manifest declares {}; the register edit must name each one; missing: {}",
                article_stances
                    .keys()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", "),
                missing.join(", ")
            ),
        ));
    }
    let rqs = seen
        .into_iter()
        .map(|(rq, stance)| {
            let stance = stance
                .or_else(|| article_stances.get(&rq).cloned())
                .unwrap_or_else(|| "context".to_owned());
            (rq, stance)
        })
        .collect();
    Ok(ResolvedRegisterEdit { rqs })
}

/// Parse the register markdown into the domain's `RqEntry` rows.
///
/// `move_statuses` applies the article's manifest stances only when the manifest `evidence:` level
/// is `demonstrated` or `measured`: `supports` → supported, `complicates` → partial, `refutes` →
/// contradicted, `context` nothing; a `hypothesis` article leaves the status unchanged, matching
/// the bytes `apply_register_edit_one` writes. This is the publish diff `check_rq_change` judges.
/// `article` is the published slug only when the RQ's `articles:` list names it; the `RqEntry`
/// `evidence` field carries the stance when listed.
fn parse_register_entries(
    text: &str,
    article_stances: &BTreeMap<String, String>,
    article_slug: &str,
    move_statuses: bool,
    evidence_level: &str,
) -> Result<Vec<RqEntry>, ActionError> {
    let plain: Vec<&str> = text
        .split_inclusive('\n')
        .map(|line| line.strip_suffix('\n').unwrap_or(line))
        .collect();
    let blocks = register_blocks(&plain);
    let mut entries = Vec::with_capacity(blocks.len());
    for (id, start, end) in blocks {
        let mut status = String::new();
        for line in &plain[start..end] {
            if field_parts(line).is_some_and(|(key, _)| key == "status") {
                status = status_of_line(line);
                break;
            }
        }
        let listed = match block_articles(&plain, start, end)? {
            None => Vec::new(),
            Some((_, _, value)) => parse_articles_value(&value).map_err(|_| {
                refusal(
                    "files",
                    "register_list_malformed",
                    format!("{REGISTER_PATH} {id} has a malformed articles: list: {value:?}"),
                )
            })?,
        };
        let names_article = listed.iter().any(|(slug, _)| slug == article_slug);
        let article = names_article.then(|| article_slug.to_owned());
        let evidence = if names_article {
            article_stances
                .get(&id)
                .cloned()
                .map(|stance| vec![stance])
                .unwrap_or_else(|| vec![article_slug.to_owned()])
        } else {
            Vec::new()
        };
        if move_statuses
            && let Some(moved) = article_stances
                .get(&id)
                .and_then(|stance| status_for_stance(stance, evidence_level))
        {
            status = moved.to_owned();
        }
        entries.push(RqEntry {
            id,
            status,
            article,
            evidence,
        });
    }
    Ok(entries)
}

/// Map a `check_rq_change` refusal to the action's typed code.
fn rq_refusal(error: RqError) -> ActionError {
    let code = match &error {
        RqError::MissingPinnedRef => "rq_register_ref_missing",
        RqError::EditOutsidePublishPr => "rq_edit_outside_publish_pr",
        RqError::StatusChangeWithoutPublishedArticle { .. } => "rq_status_without_article",
        RqError::ArticleNotPublished { .. } => "rq_article_not_published",
        RqError::EvidenceMissing { .. } => "rq_evidence_missing",
    };
    refusal("files", code, error.to_string())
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
    let document = conveyor_blog::model::Dossier::parse_toml(dossier_toml)
        .map_err(|error| ActionError::new(422, "dossier_invalid_toml", error.to_string()))?;
    let meta = document.meta.clone();
    let dossier = super::dossier_from_rows(meta, &rows, &document);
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
    let repository_id = input.repository_id.ok_or_else(|| {
        ActionError::new(
            422,
            "publish_not_configured",
            "no publish repository is configured for this run; supply repository_id",
        )
    })?;
    let repository = store::repository::get_repository_tx(&mut *tx, ctx.tenant, repository_id)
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
    let credential = store::secret::open_tx(&mut *tx, ctx.tenant, secret_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "blog.publish: open the credential");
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

    // Read every document's bytes and compute each file's digest for the snapshot.
    let mut planned: Vec<PlannedFile> = Vec::with_capacity(input.files.len());
    let mut article_html: Option<String> = None;
    let mut dossier_toml: Option<String> = None;
    for file in &input.files {
        let source = match (&file.document_id, &file.backlog_edit, &file.register_edit) {
            (Some(id), None, None) => {
                let bytes = load_plan_document(&mut *tx, ctx.tenant, *id, action).await?;
                let digest = digest(&bytes);
                // The evidence write (R09.8) reads the article and its dossier from the plan.
                if file.repo_path.starts_with("blog/") && file.repo_path.ends_with(".html") {
                    article_html = Some(String::from_utf8(bytes.clone()).map_err(|_| {
                        invalid("files", "article_not_text", "the article HTML is not UTF-8")
                    })?);
                } else if file.repo_path.starts_with("docs/blog/research/")
                    && file.repo_path.ends_with(".toml")
                {
                    dossier_toml = Some(String::from_utf8(bytes.clone()).map_err(|_| {
                        invalid("files", "dossier_not_text", "the dossier TOML is not UTF-8")
                    })?);
                }
                PlannedSource::Document { bytes, digest }
            }
            (None, Some(edit), None) => {
                let digest = digest(format!("{}\0{}", edit.anchor, edit.row).as_bytes());
                PlannedSource::Backlog {
                    edit: edit.clone(),
                    digest,
                }
            }
            (None, None, Some(_)) => PlannedSource::Register {
                bytes: Vec::new(),
                digest: String::new(),
            },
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

    // P3 captures: each typed capture becomes `<stem>.md` (the document bytes), `<stem>.json`
    // (its sidecar) and one row of `web/index.json`; all enter the snapshot and the created tree.
    // Direct `.md`/`.json` files under the same web directory are validated by the same index
    // gate before any transport or evidence write.
    let web_dir = format!("docs/blog/research/{}/web/", input.slug);
    let published_date = article_published_date(&article_html)?;
    let dossier = conveyor_blog::model::Dossier::parse_toml(&dossier_toml)
        .map_err(|error| invalid("files", "dossier_invalid_toml", error.to_string()))?;
    for artefact in &dossier.artefact {
        let date = NaiveDate::parse_from_str(artefact.date.trim(), "%Y-%m-%d").map_err(|_| {
            invalid(
                "files",
                "artefact_date_invalid",
                format!(
                    "dossier artefact {} has date {:?}; expected YYYY-MM-DD",
                    artefact.reference, artefact.date
                ),
            )
        })?;
        if date > published_date {
            return Err(invalid(
                "files",
                "date_after_published",
                format!(
                    "dossier artefact {} is dated {}, after the article published date {published_date}",
                    artefact.reference, artefact.date
                ),
            ));
        }
    }
    let mut seen_paths: BTreeSet<String> =
        planned.iter().map(|file| file.repo_path.clone()).collect();
    let mut index_rows: Vec<CaptureIndexRow> = Vec::new();
    let mut capture_bodies: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (index, capture) in input.captures.iter().enumerate() {
        let url = capture.url.trim().to_owned();
        if url.is_empty() {
            return Err(invalid(
                &format!("captures[{index}].url"),
                "invalid_capture",
                "the capture url must not be empty",
            ));
        }
        if conveyor_blog::is_repository_document_reference(&url) {
            return Err(invalid(
                &format!("captures[{index}].url"),
                "source_capture_invalid",
                format!(
                    "capture url {url:?} is a repository document; a conveyor repository path is an artefact (kind repo_path), not a captured published secondary source"
                ),
            ));
        }
        let document = store::document::get_document_tx(&mut *tx, ctx.tenant, capture.document_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "blog.publish: read capture document");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                invalid(
                    &format!("captures[{index}].document_id"),
                    "capture_document_missing",
                    format!(
                        "capture document {} does not exist in the tenant",
                        capture.document_id
                    ),
                )
            })?;
        let stored_url = document
            .external_ref
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| {
                document
                    .meta
                    .get("url")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
            });
        if let Some(stored) = stored_url.as_deref() {
            if conveyor_blog::is_repository_document_reference(stored) {
                return Err(invalid(
                    &format!("captures[{index}].url"),
                    "source_capture_invalid",
                    format!(
                        "capture document {} records repository document url {stored:?}; a conveyor repository path is an artefact (kind repo_path), not a captured published secondary source",
                        capture.document_id
                    ),
                ));
            }
            if stored != url {
                return Err(invalid(
                    &format!("captures[{index}].url"),
                    "capture_url_mismatch",
                    format!(
                        "capture document {} records url {stored:?}, not the supplied {url:?}",
                        capture.document_id
                    ),
                ));
            }
        }
        let bytes = load_plan_document(&mut *tx, ctx.tenant, capture.document_id, action).await?;
        if bytes.is_empty() {
            return Err(invalid(
                &format!("captures[{index}]"),
                "capture_empty",
                format!(
                    "capture document {} carries no text bytes",
                    capture.document_id
                ),
            ));
        }
        let text_sha256 = digest(&bytes);
        capture_bodies.insert(url.clone(), bytes.clone());
        if let Some(expected) = capture
            .text_sha256
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            && expected != text_sha256
        {
            return Err(invalid(
                &format!("captures[{index}].text_sha256"),
                "capture_hash_mismatch",
                format!("capture url {url:?} hashes to {text_sha256}, not the supplied {expected}"),
            ));
        }
        let fetched_at = capture
            .fetched_at
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| {
                document
                    .meta
                    .get("fetched_at")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| document.created_at.format("%Y-%m-%dT%H:%M:%SZ").to_string());
        let captured_on = iso_date_prefix(&fetched_at).ok_or_else(|| {
            invalid(
                &format!("captures[{index}].fetched_at"),
                "capture_date_invalid",
                format!("capture {url:?} fetched_at {fetched_at:?} is not a YYYY-MM-DD timestamp"),
            )
        })?;
        if captured_on > published_date {
            return Err(invalid(
                &format!("captures[{index}].fetched_at"),
                "date_after_published",
                format!(
                    "capture {url:?} was fetched {captured_on}, after the article published date {published_date}"
                ),
            ));
        }
        let title = capture
            .title
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| {
                let title = document.title.trim();
                (!title.is_empty()).then(|| title.to_owned())
            })
            .unwrap_or_else(|| url.clone());
        let links: Vec<String> = document
            .meta
            .get("links")
            .and_then(Value::as_array)
            .map(|links| {
                links
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let stem = capture_stem(&url);
        let md_path = format!("{web_dir}{stem}.md");
        let json_path = format!("{web_dir}{stem}.json");
        let sidecar = CaptureSidecar {
            url: &url,
            fetched_at: &fetched_at,
            title: &title,
            text_path: &md_path,
            text_sha256: &text_sha256,
            links: &links,
        };
        let sidecar_bytes = format!(
            "{}\n",
            serde_json::to_string_pretty(&sidecar).expect("capture sidecar serialises")
        )
        .into_bytes();
        for (path, file_bytes) in [(md_path.clone(), bytes), (json_path, sidecar_bytes)] {
            if !seen_paths.insert(path.clone()) {
                return Err(invalid(
                    &format!("captures[{index}]"),
                    "duplicate_path",
                    format!("{path} appears twice in the plan"),
                ));
            }
            let file_digest = digest(&file_bytes);
            planned.push(PlannedFile {
                repo_path: path,
                source: PlannedSource::Document {
                    bytes: file_bytes,
                    digest: file_digest,
                },
            });
        }
        index_rows.push(CaptureIndexRow {
            url,
            fetched_at,
            text_path: md_path,
            title,
            text_sha256,
        });
    }
    // Source-claim fidelity against the capture bytes the plan actually ships: a dossier claim
    // that adds distinctive content absent from its capture is refused before any transport or
    // ledger write, naming the unsupported terms.
    for source in &dossier.source {
        for claim in &source.claim {
            let url = claim
                .url
                .as_deref()
                .or(source.url.as_deref())
                .unwrap_or("")
                .trim();
            if url.is_empty() || conveyor_blog::is_repository_document_reference(url) {
                continue;
            }
            let Some(body) = capture_bodies.get(url) else {
                continue;
            };
            let body_text = String::from_utf8_lossy(body);
            if conveyor_blog::evidence::claim_exceeds_capture(&claim.text, &body_text) {
                return Err(invalid(
                    "captures",
                    "claim_exceeds_capture",
                    format!(
                        "dossier claim under source '{}' asserts conveyor implementation or design that its capture does not contain: {:?}",
                        source.id, claim.text
                    ),
                ));
            }
            let unsupported =
                conveyor_blog::evidence::claim_unsupported_terms(&claim.text, &body_text);
            if !unsupported.is_empty() {
                return Err(invalid(
                    "captures",
                    "claim_not_grounded_in_capture",
                    format!(
                        "dossier claim under source '{}' asserts content its capture does not contain; unsupported terms: {}; keep the claim a faithful paraphrase of the captured source: {:?}",
                        source.id,
                        unsupported.join(", "),
                        claim.text
                    ),
                ));
            }
        }
    }
    if input.captures.is_empty() {
        let index_path = format!("{web_dir}index.json");
        let direct_index_bytes = planned.iter().find_map(|file| {
            if file.repo_path != index_path {
                return None;
            }
            match &file.source {
                PlannedSource::Document { bytes, .. } => Some(bytes.as_slice()),
                _ => None,
            }
        });
        let early_rows = match direct_index_bytes {
            Some(bytes) => validate_capture_index(
                &input.slug,
                &planned,
                &BTreeMap::new(),
                published_date,
                bytes,
            )?,
            None => Vec::new(),
        };
        validate_dossier_captures(&dossier_toml, &input.slug, &early_rows)?;
    }

    // P4.6: the register edit is validated before any write transport call. The article manifest
    // is the authority on which RQs the article carries, how its stance reads them, and how its
    // evidence level moves them (a `hypothesis` article never moves a status).
    let article_stances = article_rq_stances(&article_html);
    let evidence_level = article_evidence_level(&article_html);
    let register_index = input
        .files
        .iter()
        .position(|file| file.register_edit.is_some());
    if register_index.is_none() && !article_stances.is_empty() {
        let listed = article_stances
            .keys()
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        return Err(refusal(
            "files",
            "register_edit_required",
            format!(
                "the article manifest lists {listed}; the publish plan must carry the \
                 {REGISTER_PATH} register_edit naming this article"
            ),
        ));
    }
    let mut pending_register: Option<(usize, ResolvedRegisterEdit)> = None;
    if let Some(index) = register_index {
        let edit = input.files[index]
            .register_edit
            .clone()
            .expect("register index names a register edit");
        let resolved = resolve_register_edits(index, &edit, &article_stances, &input.slug)?;
        pending_register = Some((index, resolved));
    }

    let evidence_rows = write_article_evidence(
        &mut *tx,
        ctx.tenant,
        &input.slug,
        &article_html,
        &dossier_toml,
    )
    .await?;

    // The base commit is read once: the register edit, the preserved capture index and the
    // base tree all pin to it.
    let base_head = github
        .branch_head(&repo, &input.base)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    if let Some((index, resolved)) = pending_register {
        if resolved.rqs.is_empty() {
            // A zero-RQ article declares no RQ to list: the register entry is optional and is
            // omitted from the published tree.
            planned.remove(index);
        } else {
            // The base register is read at the pinned base commit for the deterministic edit and
            // the RQ diff; every refusal leaves no branch, commit, tree or pull request.
            let pinned_base = base_head.clone();
            let base_file = github
                .file_at(&repo, REGISTER_PATH, Some(pinned_base.as_str()))
                .await
                .map_err(|error| match error {
                    GitHubError::NotFound { .. } => refusal(
                        "files",
                        "register_file_missing",
                        format!("{REGISTER_PATH} is not in the {} tree", input.base),
                    ),
                    other => crate::blog::github_failure(action, other),
                })?;
            let register_bytes = apply_register_edits(
                &base_file.content,
                &input.slug,
                &resolved.rqs,
                &evidence_level,
            )?;
            let base_text = std::str::from_utf8(&base_file.content).map_err(|_| {
                refusal(
                    "files",
                    "register_not_text",
                    format!("{REGISTER_PATH} in the base tree is not UTF-8 text"),
                )
            })?;
            let head_text = std::str::from_utf8(&register_bytes).map_err(|_| {
                refusal(
                    "files",
                    "register_not_text",
                    format!("{REGISTER_PATH} after the edit is not UTF-8 text"),
                )
            })?;
            let base_entries = parse_register_entries(
                base_text,
                &article_stances,
                &input.slug,
                false,
                &evidence_level,
            )?;
            let head_entries = parse_register_entries(
                head_text,
                &article_stances,
                &input.slug,
                true,
                &evidence_level,
            )?;
            let change = RqChange {
                register_ref: pinned_base.clone(),
                publish_pr: true,
                published_articles: vec![input.slug.clone()],
                base: base_entries,
                head: head_entries,
            };
            check_rq_change(&change).map_err(rq_refusal)?;
            let digest = digest(&register_bytes);
            planned[index].source = PlannedSource::Register {
                bytes: register_bytes,
                digest,
            };
        }
    }

    // P3 capture preservation: keep the base branch's reviewed capture rows in web/index.json,
    // validate them against the base tree and merge the new captures on top; base capture files
    // are not deleted, so a re-publish never orphans a reviewed capture.
    let index_path = format!("{web_dir}index.json");
    if !index_rows.is_empty() {
        let base_index_bytes = match github
            .file_at(&repo, &index_path, Some(base_head.as_str()))
            .await
        {
            Ok(file) => Some(file.content),
            Err(GitHubError::NotFound { .. }) => None,
            Err(error) => return Err(crate::blog::github_failure(action, error)),
        };
        let mut base_capture_files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        let mut merged_index_rows: Vec<Value> = Vec::new();
        if let Some(bytes) = base_index_bytes.as_deref() {
            let parsed: Value = serde_json::from_slice(bytes).map_err(|error| {
                invalid(
                    "files",
                    "capture_index_invalid",
                    format!("base {index_path} is not valid JSON: {error}"),
                )
            })?;
            let rows = parsed.as_array().ok_or_else(|| {
                invalid(
                    "files",
                    "capture_index_invalid",
                    format!("base {index_path} must be a JSON array of capture rows"),
                )
            })?;
            for (row_index, row) in rows.iter().enumerate() {
                let object = row.as_object().ok_or_else(|| {
                    invalid(
                        "files",
                        "capture_index_invalid",
                        format!("base capture index row {row_index} is not a JSON object"),
                    )
                })?;
                for field in ["url", "fetched_at", "text_path", "title", "text_sha256"] {
                    let present = object
                        .get(field)
                        .and_then(Value::as_str)
                        .is_some_and(|value| !value.trim().is_empty());
                    if !present {
                        return Err(invalid(
                            "files",
                            "capture_index_invalid",
                            format!("base capture index row {row_index} has no {field}"),
                        ));
                    }
                }
                let url = object["url"].as_str().expect("validated url").trim();
                if conveyor_blog::is_repository_document_reference(url) {
                    return Err(invalid(
                        "files",
                        "source_capture_invalid",
                        format!(
                            "base capture index row {row_index} url {url:?} is a repository document; a conveyor repository path is an artefact (kind repo_path), not a captured published secondary source"
                        ),
                    ));
                }
                let text_path = object["text_path"]
                    .as_str()
                    .expect("validated text_path")
                    .trim();
                let rest = text_path.strip_prefix(&web_dir).ok_or_else(|| {
                invalid(
                    "files",
                    "capture_index_invalid",
                    format!(
                        "base capture index row {row_index} names text_path {text_path:?} outside {web_dir}"
                    ),
                )
            })?;
                if rest.is_empty() || rest.contains('/') {
                    return Err(invalid(
                        "files",
                        "capture_index_invalid",
                        format!(
                            "base capture index row {row_index} names text_path {text_path:?} that is not a direct file under {web_dir}"
                        ),
                    ));
                }
                let file = github
                .file_at(&repo, text_path, Some(base_head.as_str()))
                .await
                .map_err(|error| match error {
                    GitHubError::NotFound { .. } => invalid(
                        "files",
                        "capture_index_invalid",
                        format!(
                            "base capture index row {row_index} names missing file {text_path:?}"
                        ),
                    ),
                    other => crate::blog::github_failure(action, other),
                })?;
                let want = object["text_sha256"]
                    .as_str()
                    .expect("validated text_sha256")
                    .trim();
                let got = digest(&file.content);
                if got != want {
                    return Err(invalid(
                        "files",
                        "capture_index_invalid",
                        format!(
                            "base capture index row {row_index} text_sha256 {want:?} does not match {text_path:?} ({got})"
                        ),
                    ));
                }
                let fetched_at = object["fetched_at"].as_str().expect("validated fetched_at");
                let captured_on = iso_date_prefix(fetched_at).ok_or_else(|| {
                    invalid(
                        "files",
                        "capture_index_invalid",
                        format!(
                            "base capture {url:?} fetched_at {fetched_at:?} is not a YYYY-MM-DD timestamp"
                        ),
                    )
                })?;
                if captured_on > published_date {
                    return Err(invalid(
                        "files",
                        "date_after_published",
                        format!(
                            "base capture {url:?} was fetched {captured_on}, after the article published date {published_date}"
                        ),
                    ));
                }
                base_capture_files.insert(text_path.to_owned(), file.content);
                merged_index_rows.push(Value::Object(object.clone()));
            }
        }
        // Keep every base row — including a prior capture of the same URL — and append the new
        // captures. A recapture with changed bytes never overwrites the reviewed base file: when
        // the deterministic stem path collides, the new capture gets a sha-suffixed path. An
        // identical recapture keeps the base row/file and drops the duplicate new files.
        let base_by_url: BTreeMap<String, String> = merged_index_rows
            .iter()
            .filter_map(|row| {
                let url = row.get("url").and_then(Value::as_str)?.trim().to_owned();
                let sha = row
                    .get("text_sha256")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                Some((url, sha))
            })
            .collect();
        let base_paths: BTreeSet<String> = base_capture_files.keys().cloned().collect();
        let mut merged_new_rows: Vec<CaptureIndexRow> = Vec::new();
        for mut row in index_rows.drain(..) {
            if base_by_url
                .get(row.url.trim())
                .is_some_and(|sha| sha == row.text_sha256.trim())
            {
                let old_md = row.text_path.clone();
                let old_json = old_md
                    .strip_suffix(".md")
                    .map(|stem| format!("{stem}.json"))
                    .unwrap_or_default();
                remove_planned_document(&mut planned, &old_md);
                if !old_json.is_empty() {
                    remove_planned_document(&mut planned, &old_json);
                }
                continue;
            }
            let path_collides = base_paths.contains(&row.text_path)
                || merged_new_rows
                    .iter()
                    .any(|existing| existing.text_path == row.text_path);
            if path_collides {
                let old_md = row.text_path.clone();
                let old_json = old_md
                    .strip_suffix(".md")
                    .map(|stem| format!("{stem}.json"))
                    .unwrap_or_default();
                let stem = old_md
                    .strip_prefix(&web_dir)
                    .and_then(|rest| rest.strip_suffix(".md"))
                    .unwrap_or("capture");
                let sha8: String = row.text_sha256.trim().chars().take(8).collect();
                let mut candidate = format!("{web_dir}{stem}-{sha8}.md");
                let mut counter = 2usize;
                while base_paths.contains(&candidate)
                    || merged_new_rows
                        .iter()
                        .any(|existing| existing.text_path == candidate)
                    || planned.iter().any(|file| file.repo_path == candidate)
                {
                    candidate = format!("{web_dir}{stem}-{sha8}-{counter}.md");
                    counter += 1;
                }
                let md_bytes = remove_planned_document(&mut planned, &old_md);
                let json_bytes = remove_planned_document(&mut planned, &old_json);
                if let Some(bytes) = md_bytes {
                    let md_digest = digest(&bytes);
                    planned.push(PlannedFile {
                        repo_path: candidate.clone(),
                        source: PlannedSource::Document {
                            bytes,
                            digest: md_digest,
                        },
                    });
                }
                let new_json = candidate
                    .strip_suffix(".md")
                    .map(|stem| format!("{stem}.json"))
                    .unwrap_or_default();
                if let Some(bytes) = json_bytes {
                    let mut object = serde_json::from_slice::<Value>(&bytes)
                        .ok()
                        .and_then(|value| value.as_object().cloned())
                        .unwrap_or_default();
                    object.insert("text_path".to_owned(), Value::String(candidate.clone()));
                    let updated = format!(
                        "{}\n",
                        serde_json::to_string_pretty(&Value::Object(object))
                            .expect("capture sidecar serialises")
                    )
                    .into_bytes();
                    let json_digest = digest(&updated);
                    planned.push(PlannedFile {
                        repo_path: new_json,
                        source: PlannedSource::Document {
                            bytes: updated,
                            digest: json_digest,
                        },
                    });
                }
                row.text_path = candidate;
            }
            merged_new_rows.push(row);
        }
        for row in &merged_new_rows {
            merged_index_rows
                .push(serde_json::to_value(row).expect("a capture index row serialises to JSON"));
        }
        if !seen_paths.insert(index_path.clone()) {
            return Err(invalid(
                "captures",
                "duplicate_path",
                format!("{index_path} appears twice in the plan"),
            ));
        }
        let index_bytes = format!(
            "{}\n",
            serde_json::to_string_pretty(&merged_index_rows).expect("capture index serialises")
        )
        .into_bytes();
        let rows = validate_capture_index(
            &input.slug,
            &planned,
            &base_capture_files,
            published_date,
            &index_bytes,
        )?;
        let file_digest = digest(&index_bytes);
        planned.push(PlannedFile {
            repo_path: index_path.clone(),
            source: PlannedSource::Document {
                bytes: index_bytes,
                digest: file_digest,
            },
        });
        validate_dossier_captures(&dossier_toml, &input.slug, &rows)?;
    }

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
    let head = base_head;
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
            PlannedSource::Register { bytes, .. } => bytes.clone(),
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
    let captures = capture_summaries(&input.slug, &final_bytes);
    let authored_paths: Vec<String> = changes.iter().map(|change| change.path.clone()).collect();
    let body = publish_pr_body(&PublishPrBody {
        slug: &input.slug,
        snapshot: &snapshot,
        article_html: &article_html,
        dossier: &dossier,
        authored_paths: &authored_paths,
        captures: &captures,
        evidence_rows,
        article_stances: &article_stances,
        evidence_level: &evidence_level,
    });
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
    use serde_json::json;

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

    fn register_edit(rq: &str) -> RegisterEditIn {
        RegisterEditIn {
            rq: Some(rq.to_owned()),
            rqs: Vec::new(),
            article_slug: "lineage-article".to_owned(),
            stance: None,
        }
    }

    #[test]
    fn a_register_edit_appends_to_the_named_rq_list_and_is_idempotent() {
        let base = "# Research questions\n\n\
            RQ-1 — Determinism pays\n\n\
            status: open\n\
            articles: —\n\n\
            RQ-2 — The frameworks transfer\n\n\
            status: open\n\
            articles: `a` (context), `b` (supports)\n";
        let applied = apply_register_edit(
            base.as_bytes(),
            &register_edit("RQ-1"),
            "supports",
            "measured",
        )
        .expect("the edit applies");
        let text = String::from_utf8(applied.clone()).expect("utf8");
        assert_eq!(
            text,
            base.replacen("status: open\n", "status: supported\n", 1)
                .replacen(
                    "articles: —\n",
                    "articles: `lineage-article` (supports)\n",
                    1
                )
        );
        let appended = apply_register_edit(
            base.as_bytes(),
            &register_edit("RQ-2"),
            "complicates",
            "measured",
        )
        .expect("the edit appends");
        let appended = String::from_utf8(appended).expect("utf8");
        assert!(
            appended.contains(
                "articles: `a` (context), `b` (supports), `lineage-article` (complicates)\n"
            ),
            "{appended}"
        );
        assert!(
            appended.contains("status: partial\n"),
            "RQ-2's complicates stance moves its status: {appended}"
        );
        let repeat = apply_register_edit(&applied, &register_edit("RQ-1"), "supports", "measured")
            .expect("the repeat edit is a no-op");
        assert_eq!(repeat, applied, "a repeat listing changes no bytes");
    }

    #[test]
    fn a_hypothesis_register_edit_records_the_listing_without_moving_status() {
        let base = "# Research questions\n\n\
            RQ-1 — Determinism pays\n\n\
            status: open\n\
            articles: —\n";
        let applied = apply_register_edit(
            base.as_bytes(),
            &register_edit("RQ-1"),
            "supports",
            "hypothesis",
        )
        .expect("the edit applies");
        let text = String::from_utf8(applied).expect("utf8");
        assert!(text.contains("status: open\n"), "{text}");
        assert!(
            text.contains("articles: `lineage-article` (supports)\n"),
            "{text}"
        );
    }

    #[test]
    fn register_edit_rqs_accepts_the_contract_scalar_string() {
        let edit: RegisterEditIn = serde_json::from_value(json!({
            "rqs": "RQ-1:context, RQ-2:context",
            "article_slug": "lineage-article",
        }))
        .expect("the contract's comma-separated rqs string deserializes");
        assert_eq!(edit.rqs, vec!["RQ-1:context", "RQ-2:context"]);
        let array: RegisterEditIn = serde_json::from_value(json!({
            "rqs": ["RQ-1:context, RQ-2:context"],
            "article_slug": "lineage-article",
        }))
        .expect("the JSON array form carries the contract string and splits it");
        assert_eq!(array.rqs, vec!["RQ-1:context", "RQ-2:context"]);
    }

    #[test]
    fn parse_register_entries_gates_register_edit_status_on_evidence() {
        let text = "# Research questions\n\n\
            RQ-1 — Determinism pays\n\n\
            status: open\n\
            articles: `lineage-article` (supports)\n";
        let stances =
            std::collections::BTreeMap::from([("RQ-1".to_owned(), "supports".to_owned())]);
        let hypothesis =
            parse_register_entries(text, &stances, "lineage-article", true, "hypothesis")
                .expect("parse hypothesis entries");
        assert_eq!(hypothesis[0].status, "open");
        assert_eq!(hypothesis[0].article.as_deref(), Some("lineage-article"));
        assert_eq!(hypothesis[0].evidence, vec!["supports".to_owned()]);
        let measured = parse_register_entries(text, &stances, "lineage-article", true, "measured")
            .expect("parse measured entries");
        assert_eq!(measured[0].status, "supported");
    }

    #[test]
    fn a_register_edit_refuses_a_missing_rq_and_a_malformed_list() {
        let base = "# Research questions\n\n\
            RQ-1 — Determinism pays\n\n\
            status: open\n\
            articles: —\n";
        let missing = apply_register_edit(
            base.as_bytes(),
            &register_edit("RQ-9"),
            "supports",
            "measured",
        )
        .expect_err("no RQ-9");
        assert_eq!(missing.code, "register_rq_missing");

        let malformed = base.replace("articles: —", "articles: not-a-list");
        let error = apply_register_edit(
            malformed.as_bytes(),
            &register_edit("RQ-1"),
            "supports",
            "measured",
        )
        .expect_err("malformed list");
        assert_eq!(error.code, "register_list_malformed");
    }
}
