#![forbid(unsafe_code)]
//! B02 (#1714): commissioning and claim — `blog.commission_check`.
//!
//! One `docs/blog/BACKLOG.md` row is proven unclaimed before anything is written. The check is
//! fail-closed: a row that is not in the parsed register, an unreadable `BACKLOG.md`, or any
//! claim signal the transport could not read is `unknown`, never `unclaimed`. The duplicate
//! subject rule (BLOG-SPEC §14) is enforced from the register itself: the same slug assigned to
//! more than one row is `duplicate_subject` before a single claim signal is read, because two
//! sessions would otherwise pass the four checks on two rows for one argument.
//!
//! The four signals are the shell ritual the `blog-commissioner` agent ran by hand, narrowed to
//! **active** claims: remote branches (dropping the head branch of a closed PR), open pull
//! requests only, commit messages not already contained in the pinned reference, and article
//! paths under `blog/` (the research dossier and captures are written before commissioning and
//! are not claims). They are read through B03's GitHub transport
//! ([`crate::integrations::github::GitHub`]), named by the same tenant/`IntegrationSources` seam
//! every other read uses — so a test points the action at a local stub and no network leaves the
//! box. The action is read-only: it touches no conveyor row.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::integrations::github::{GitHub, GitHubError, RepoRef};
use crate::invoke::{ActionError, HandlerCtx};

/// The repository whose registers and refs a commission is checked against.
pub const HOMEPAGE_REPO: &str = "nonagenticai/nonagentic_homepage";
/// The register the duplicate-subject rule is read from.
pub const BACKLOG_PATH: &str = "docs/blog/BACKLOG.md";
/// The pinned taxonomy a commission's audience and word target are validated against.
pub const TAXONOMY_PATH: &str = "docs/blog/taxonomy.json";
/// The pinned-ref default when the caller names none (open question 4's repository variable is
/// advanced by B01's synced snapshot; `main` is the register's live ref today).
pub const DEFAULT_SOURCE_REF: &str = "main";
/// The directory checked for an existing article file; the research dossier and capture evidence
/// are prepared before commissioning and are not claims.
pub const PATH_PREFIXES: [&str; 1] = ["blog/"];

/// The verdict is `unclaimed` only when every one of the four signals was read and is clear.
pub const VERDICT_UNCLAIMED: &str = "unclaimed";
/// At least one signal matched an existing artefact.
pub const VERDICT_CLAIMED: &str = "claimed";
/// The register assigns the same slug to more than one row (§14).
pub const VERDICT_DUPLICATE: &str = "duplicate_subject";
/// A read failed, the row is absent, or the register could not be parsed. Never `unclaimed`.
pub const VERDICT_UNKNOWN: &str = "unknown";

/// A signal's state: `clear`, `matched`, `unreadable`, or `not_read` (a duplicate-subject
/// refusal reads no signal at all, because the register already decided the answer).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Signal {
    /// `clear | matched | unreadable | not_read`.
    pub state: String,
    /// The matching branch names, PR labels, commit summaries or paths. Empty unless `matched`.
    pub matches: Vec<String>,
}

impl Signal {
    /// No match was found.
    pub fn clear() -> Self {
        Self {
            state: "clear".to_owned(),
            matches: Vec::new(),
        }
    }

    /// The read was deliberately skipped.
    pub fn not_read() -> Self {
        Self {
            state: "not_read".to_owned(),
            matches: Vec::new(),
        }
    }

    /// The read failed; the verdict must become `unknown`.
    pub fn unreadable() -> Self {
        Self {
            state: "unreadable".to_owned(),
            matches: Vec::new(),
        }
    }

    /// One signal read. A transport error is `unreadable`; a match is `matched`; nothing is
    /// `clear`.
    pub fn from_read(result: Result<Vec<String>, GitHubError>) -> Self {
        match result {
            Err(_) => Self::unreadable(),
            Ok(matches) if matches.is_empty() => Self::clear(),
            Ok(matches) => Self {
                state: "matched".to_owned(),
                matches,
            },
        }
    }

    /// Whether this signal matched an existing artefact.
    pub fn is_matched(&self) -> bool {
        self.state == "matched"
    }

    /// Whether this signal could not be read.
    pub fn is_unreadable(&self) -> bool {
        self.state == "unreadable"
    }
}

/// The four claim signals, one per shell check the commissioner ran.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClaimSignals {
    /// Remote branches matching the slug.
    pub branches: Signal,
    /// Open pull requests matching the slug.
    pub prs: Signal,
    /// Commit messages matching the slug that are not contained in the reference.
    pub commits: Signal,
    /// `blog/` paths matching the slug.
    pub paths: Signal,
}

impl ClaimSignals {
    /// The duplicate-subject refusal reads no signal; all four are recorded as `not_read`.
    pub fn not_read() -> Self {
        Self {
            branches: Signal::not_read(),
            prs: Signal::not_read(),
            commits: Signal::not_read(),
            paths: Signal::not_read(),
        }
    }

    /// The signals that matched, by name.
    pub fn matched_signals(&self) -> Vec<&'static str> {
        [
            ("branches", &self.branches),
            ("prs", &self.prs),
            ("commits", &self.commits),
            ("paths", &self.paths),
        ]
        .into_iter()
        .filter(|(_, signal)| signal.is_matched())
        .map(|(name, _)| name)
        .collect()
    }

    /// The signals that could not be read, by name.
    pub fn unreadable_signals(&self) -> Vec<&'static str> {
        [
            ("branches", &self.branches),
            ("prs", &self.prs),
            ("commits", &self.commits),
            ("paths", &self.paths),
        ]
        .into_iter()
        .filter(|(_, signal)| signal.is_unreadable())
        .map(|(name, _)| name)
        .collect()
    }

    /// The first matched signal and its first match — the evidence a refusal names.
    pub fn first_match(&self) -> Option<(&'static str, &str)> {
        [
            ("branches", &self.branches),
            ("prs", &self.prs),
            ("commits", &self.commits),
            ("paths", &self.paths),
        ]
        .into_iter()
        .find_map(|(name, signal)| {
            signal.is_matched().then(|| {
                (
                    name,
                    signal.matches.first().map(String::as_str).unwrap_or(""),
                )
            })
        })
    }
}

/// One `docs/blog/BACKLOG.md` table row (the six columns the register carries).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BacklogRow {
    /// The row id (`B-042`, `D-001`).
    pub id: String,
    /// The article slug (`rework-is-the-only-measure-that-matters`).
    pub slug: String,
    /// The series (`origins`, `research`, …).
    pub series: String,
    /// The source ids the row rests on (`—` is no source).
    pub sources: Vec<String>,
    /// The research questions (`RQ-1…8`, `RQ-3`, …).
    pub rqs: Vec<String>,
    /// The status cell (`open`, `blocked: …`, `published 2026-12-06`, …).
    pub status: String,
}

/// `blog.commission_check` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CommissionCheckIn {
    /// The backlog row the caller intends to claim (`B-042`).
    pub backlog_row: String,
    /// The article slug the row assigns.
    pub slug: String,
    /// The pinned homepage ref. Absent means [`DEFAULT_SOURCE_REF`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<String>,
}

/// `blog.commission_check` output.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CommissionCheckOut {
    /// `unclaimed | claimed | duplicate_subject | unknown`.
    pub verdict: String,
    /// The four signals, whatever their state.
    pub signals: ClaimSignals,
    /// How many register rows assign this slug.
    pub assignment_count: usize,
}

impl CommissionCheckOut {
    fn unknown() -> Self {
        Self {
            verdict: VERDICT_UNKNOWN.to_owned(),
            signals: ClaimSignals::not_read(),
            assignment_count: 0,
        }
    }
}

/// The homepage repository ref the GitHub reads target.
pub fn homepage() -> RepoRef {
    RepoRef::parse_slug(HOMEPAGE_REPO).expect("HOMEPAGE_REPO is owner/name")
}

/// Resolve a branch, tag or commit ref to the immutable 40-hex commit SHA GitHub names.
///
/// `blog.start` freezes this SHA into the run inputs so a later replay reads the same homepage
/// vocabulary and dossier bytes (P4.8). A ref the transport cannot resolve, or an answer that is
/// not a 40-character hex commit, is an error — the caller refuses typed rather than freezing the
/// mutable ref string.
pub async fn resolve_source_ref(github: &GitHub, reference: &str) -> Result<String, GitHubError> {
    let trimmed = reference.trim();
    if trimmed.is_empty() {
        return Err(GitHubError::Protocol("the source ref is empty".to_owned()));
    }
    let sha = github.commit_sha(&homepage(), trimmed).await?;
    let sha = sha.trim().to_ascii_lowercase();
    if sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Ok(sha)
    } else {
        Err(GitHubError::Protocol(format!(
            "the commit sha {sha:?} resolved for {trimmed:?} is not 40 hex characters"
        )))
    }
}

/// Reject a slug that cannot be a git branch or a safe search term.
pub fn validate_slug(raw: &str) -> Result<String, ActionError> {
    let slug = raw.trim().to_ascii_lowercase();
    let valid = !slug.is_empty()
        && slug.len() <= 80
        && !slug.starts_with('-')
        && !slug.ends_with('-')
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !valid {
        return Err(ActionError::new(
            422,
            "invalid_input",
            "slug must be lowercase kebab-case (a-z, 0-9, '-') and not start or end with '-'",
        ));
    }
    Ok(slug)
}

/// Parse the register's markdown tables.
///
/// A row is six `|`-separated cells whose first cell is `<SERIES>-<n>`. The header and
/// separator rows fail that test and are skipped; prose outside the tables is ignored. An empty
/// result means the register could not be parsed, which the caller maps to `unknown`.
pub fn parse_backlog(markdown: &str) -> Vec<BacklogRow> {
    markdown.lines().filter_map(parse_row).collect()
}

fn parse_row(line: &str) -> Option<BacklogRow> {
    let trimmed = line.trim();
    if !trimmed.starts_with('|') {
        return None;
    }
    let cells: Vec<&str> = trimmed
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect();
    if cells.len() != 6 {
        return None;
    }
    let id = strip_code(cells[0]);
    let (series_token, number) = id.split_once('-')?;
    if series_token.is_empty()
        || !series_token.bytes().all(|b| b.is_ascii_uppercase())
        || number.is_empty()
        || !number.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let slug = strip_code(cells[1]);
    if slug.is_empty() {
        return None;
    }
    Some(BacklogRow {
        id,
        slug,
        series: strip_code(cells[2]),
        sources: list_cell(cells[3]),
        rqs: list_cell(cells[4]),
        status: strip_code(cells[5]),
    })
}

fn strip_code(raw: &str) -> String {
    raw.trim().trim_matches('`').trim().to_owned()
}

fn list_cell(raw: &str) -> Vec<String> {
    let raw = strip_code(raw);
    if raw.is_empty() || raw == "—" || raw == "-" {
        return Vec::new();
    }
    raw.split(',')
        .map(strip_code)
        .filter(|item| !item.is_empty())
        .collect()
}

/// Read and parse `BACKLOG.md` at the pinned ref.
pub async fn read_backlog(github: &GitHub, reference: &str) -> Result<Vec<BacklogRow>, String> {
    let file = github
        .file_at(&homepage(), BACKLOG_PATH, Some(reference))
        .await
        .map_err(|error| format!("{BACKLOG_PATH} at {reference}: {error}"))?;
    let text =
        String::from_utf8(file.content).map_err(|_| format!("{BACKLOG_PATH} is not UTF-8"))?;
    let rows = parse_backlog(&text);
    if rows.is_empty() {
        return Err(format!("{BACKLOG_PATH} has no parsable table rows"));
    }
    Ok(rows)
}

/// Whether a commit is already contained in the pinned reference: `compare(ref_sha, commit_sha)`
/// answers `behind` or `identical`. A commit ahead of or diverged from the reference is still an
/// active claim.
fn commit_is_contained(status: &str) -> bool {
    matches!(status, "behind" | "identical")
}

/// Read the four claim signals for `slug` against the homepage repository.
///
/// Only **active** claims count: a closed (merged) PR is not a claim and its head branch is
/// ignored; a commit already contained in the pinned reference is history, not a claim; paths
/// under `docs/blog/research/` are prepared evidence and are not checked.
pub async fn collect_signals(github: &GitHub, slug: &str, reference: &str) -> ClaimSignals {
    let repo = homepage();
    let needle = slug.to_ascii_lowercase();
    let contains = |value: &str| value.to_ascii_lowercase().contains(&needle);

    // One pull list serves both the open-PR signal and the closed-PR head-branch filter. If the
    // list is unreadable the PR signal fails closed; the branch signal still filters on slug only.
    let pulls = github.pulls_all(&repo).await;
    let closed_heads: Vec<String> = match &pulls {
        Ok(rows) => rows
            .iter()
            .filter(|row| row.state != "open")
            .map(|row| row.head_ref.clone())
            .collect(),
        Err(_) => Vec::new(),
    };

    let branches = github.branches(&repo).await.map(|names| {
        names
            .into_iter()
            .filter(|name| contains(name) && !closed_heads.contains(name))
            .collect::<Vec<_>>()
    });

    let prs = pulls.map(|rows| {
        rows.into_iter()
            .filter(|row| {
                row.state == "open"
                    && (contains(&row.title)
                        || contains(&row.head_ref)
                        || row.body.as_deref().is_some_and(contains))
            })
            .map(|row| format!("#{} {} ({})", row.number, row.title, row.state))
            .collect::<Vec<_>>()
    });

    let commits: Result<Vec<String>, GitHubError> = async {
        let rows = github.search_commits(&repo, slug).await?;
        let matching: Vec<_> = rows
            .into_iter()
            .filter(|row| contains(&row.message))
            .collect();
        if matching.is_empty() {
            return Ok(Vec::new());
        }
        let reference_sha = github.commit_sha(&repo, reference).await?;
        let mut active = Vec::new();
        for row in matching {
            let status = github.compare(&repo, &reference_sha, &row.sha).await?;
            if commit_is_contained(&status) {
                continue;
            }
            let first = row.message.lines().next().unwrap_or_default();
            active.push(format!("{} {}", &row.sha[..row.sha.len().min(7)], first));
        }
        Ok(active)
    }
    .await;

    let paths = github.tree_at(&repo, reference).await.map(|entries| {
        entries
            .into_iter()
            .filter(|entry| {
                PATH_PREFIXES
                    .iter()
                    .any(|prefix| entry.path.starts_with(*prefix))
            })
            .filter(|entry| contains(&entry.path))
            .map(|entry| entry.path)
            .collect::<Vec<_>>()
    });

    ClaimSignals {
        branches: Signal::from_read(branches),
        prs: Signal::from_read(prs),
        commits: Signal::from_read(commits),
        paths: Signal::from_read(paths),
    }
}

/// The number of row ids assigning `slug`. A conveyor publish appends a `published` row for the
/// same id/slug under `## Published`; that append pair is one assignment, not a duplicate subject.
fn count_assignments(rows: &[BacklogRow], slug: &str) -> usize {
    let mut ids: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for row in rows.iter().filter(|row| row.slug == slug) {
        ids.insert(row.id.as_str());
    }
    ids.len()
}

/// Run the full check: register first, claim signals second.
///
/// The register decides before any signal is read: a row that is absent is `unknown`, and a
/// slug assigned twice is `duplicate_subject` (signals `not_read`). Only a unique, present row
/// spends the four reads.
pub async fn run_commission(
    github: &GitHub,
    backlog_row: &str,
    slug: &str,
    reference: &str,
) -> CommissionCheckOut {
    let rows = match read_backlog(github, reference).await {
        Ok(rows) => rows,
        Err(_) => return CommissionCheckOut::unknown(),
    };
    let assignment_count = count_assignments(&rows, slug);
    let candidates: Vec<&BacklogRow> = rows
        .iter()
        .filter(|row| row.id == backlog_row && row.slug == slug)
        .collect();
    if candidates.is_empty() {
        return CommissionCheckOut {
            verdict: VERDICT_UNKNOWN.to_owned(),
            signals: ClaimSignals::not_read(),
            assignment_count,
        };
    }
    if assignment_count > 1 {
        return CommissionCheckOut {
            verdict: VERDICT_DUPLICATE.to_owned(),
            signals: ClaimSignals::not_read(),
            assignment_count,
        };
    }
    // Only an `open` row is claimable. A published append row beside the commissioning row makes
    // the subject published; a claimed/drafting/blocked status is not open either. The register
    // has already answered `claimed`, so no claim signal needs to be read.
    let claimable = candidates
        .iter()
        .all(|row| row.status.trim().eq_ignore_ascii_case("open"));
    if !claimable {
        return CommissionCheckOut {
            verdict: VERDICT_CLAIMED.to_owned(),
            signals: ClaimSignals::not_read(),
            assignment_count,
        };
    }
    let signals = collect_signals(github, slug, reference).await;
    let verdict = if !signals.unreadable_signals().is_empty() {
        VERDICT_UNKNOWN
    } else if !signals.matched_signals().is_empty() {
        VERDICT_CLAIMED
    } else {
        VERDICT_UNCLAIMED
    };
    CommissionCheckOut {
        verdict: verdict.to_owned(),
        signals,
        assignment_count,
    }
}

/// Build the GitHub transport from the invocation's supplied sources, falling back to the
/// tenant's sealed `github.token`. Either source may be a raw bearer token or the JSON App
/// credential. Absent means "cannot prove", never "anonymous read".
pub(crate) async fn github_client(tx: &mut PgConnection, ctx: &HandlerCtx) -> Option<GitHub> {
    let credential = match ctx.sources.github_read_token.as_deref() {
        Some(token) if !token.trim().is_empty() => token.trim().to_owned(),
        _ => match conveyor_store::secret::open_named_tx(
            &mut *tx,
            ctx.tenant,
            crate::integrations::research_evidence::GITHUB_TOKEN_SECRET,
        )
        .await
        {
            Ok(bytes) => String::from_utf8(bytes)
                .ok()
                .map(|token| token.trim().to_owned())
                .filter(|token| !token.is_empty())?,
            Err(_) => return None,
        },
    };
    GitHub::with_credential(&credential, &ctx.sources.github_api_base, None).ok()
}

/// `blog.commission_check`: prove a backlog row unclaimed, or say why it cannot be proven.
#[crate::action(
    name = "blog.commission_check",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_commission_check(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CommissionCheckIn,
) -> Result<CommissionCheckOut, ActionError> {
    let slug = validate_slug(&input.slug)?;
    let row = input.backlog_row.trim();
    if row.is_empty() {
        return Err(ActionError::new(
            422,
            "invalid_input",
            "backlog_row must not be empty",
        ));
    }
    let reference = input
        .source_ref
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(DEFAULT_SOURCE_REF);
    let Some(github) = github_client(&mut *tx, &ctx).await else {
        // No transport is "unknown", never "unclaimed": a partial read must not commission.
        return Ok(CommissionCheckOut::unknown());
    };
    Ok(run_commission(&github, row, &slug, reference).await)
}
