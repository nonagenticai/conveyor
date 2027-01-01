//! Protected paths at the merge (#4607; T6 design D3/I4).
//!
//! A repository's gate set names `protected_paths`. A pull request that touches one of them merges
//! only behind an approved [`PROTECTED_PATHS_GATE`] approval of that exact pull request, head and
//! base, decided by somebody who neither requested the approval, built the change, started the
//! delivery run that delivers it, nor merges it.
//! The approval is an ordinary one: `approvals.request` (or a delivery run) opens it and
//! `approvals.decide` decides it.
//!
//! That somebody is a person, or the one agent account the tenant's owner registered
//! ([`store::protected_approval`]). An agent's approval counts only with evidence for the whole
//! fixed list, and what the server can read itself is not taken from that evidence: the required
//! checks are green on that head, and the record names who built the change. A change to the
//! database ([`changes_database`]) is approved by the owner.
//!
//! Every merge the server sends passes [`guard_request`] (a request that leaves through an external
//! action or a registered tool) or [`require`] (the direct GitHub client). The changed files are
//! read from GitHub, never from the caller, and anything that cannot be read refuses the merge.
//!
//! A pull request merge leaves pinned to the head that was checked. A merge that cannot be pinned
//! (queueing, auto-merge, a branch merge, a tool with its own arguments) and a direct write of a
//! protected path to the default or a protected branch have no head to approve, so a repository
//! with protected paths refuses them by name; `outgoing` recognises them.
//!
//! Protection belongs to the repository, not to its name: a name that is not a stored one is
//! compared by GitHub's own id. A tenant that protects nothing is never looked up.

use chrono::DateTime;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use url::Url;
use uuid::Uuid;

use crate::content::common::conflict;
use crate::development::{RequiredChecks, required_checks_verdict};
use crate::integrations::github::{CheckRunInfo, GitHub, GitHubError, RepoRef, RepositoryIdentity};
use crate::invoke::ActionError;
use crate::sources::IntegrationSources;

mod outgoing;

use outgoing::{Found, Kind};

/// The approval gate that admits a merge touching a protected path.
pub const PROTECTED_PATHS_GATE: &str = store::protected_approval::GATE;

const ACTION: &str = PROTECTED_PATHS_GATE;

/// How many check runs one read of GitHub returns at most.
const CHECK_RUNS: usize = 100;

/// How many matching paths a refusal spells out before it counts the rest.
const NAMED_PATHS: usize = 10;

/// The fixed list of what is a change to the database: a folder that has one of these words in its
/// name, a file that is called one of them, and a file with one of these extensions.
const DATABASE_WORDS: [&str; 7] = [
    "migrations",
    "migration",
    "migrate",
    "alembic",
    "flyway",
    "liquibase",
    "prisma",
];
const DATABASE_EXTENSIONS: [&str; 3] = ["sql", "ddl", "prisma"];

/// The pull request a merge names.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Merge<'a> {
    /// `owner/name`, or a GitHub URL.
    pub repo: &'a str,
    /// The pull request number.
    pub number: u64,
    /// The head the caller means to merge; `None` accepts the current head, which the caller must
    /// then pin the merge to.
    pub head: Option<&'a str>,
}

/// What the check decided.
#[derive(Clone, Debug)]
pub(crate) enum Verdict {
    /// The repository protects nothing: GitHub was not read.
    Unprotected,
    /// The merge of `head` may go ahead.
    Allowed { head: String },
    /// The merge waits for an approval of `target`.
    NeedsApproval {
        target: String,
        paths: Vec<String>,
        /// Why an approval that exists does not count, or who alone can give one.
        reason: Option<String>,
    },
}

/// A repository with protected paths, ready to be asked about one pull request.
struct Protected {
    repo: RepoRef,
    /// Every name this repository is known by.
    names: Vec<String>,
    patterns: Vec<String>,
    /// Every check its gate sets require; `None` when one of those lists is malformed.
    required: Option<Vec<String>>,
    github: GitHub,
}

/// The changes that matter for one pull request head.
struct Touched {
    head: String,
    head_ref: String,
    target: String,
    paths: Vec<String>,
    /// The e-mail addresses of whoever made the change; read only where an approval is needed.
    authors: Vec<String>,
    /// Whether anything in the whole change, protected or not, changes the database.
    database: bool,
    /// The check runs of the head, or why they are not known; only an agent's approval needs them.
    checks: Result<Vec<CheckRunInfo>, String>,
}

/// The `meta.target` an approval must carry: a new head or another base is another target.
fn gate_target(repo: &RepoRef, number: u64, head: &str, base: &str) -> String {
    format!(
        "{}#{number}@{}:{base}",
        repo.slug().to_ascii_lowercase(),
        head.to_ascii_lowercase()
    )
}

fn unreadable(status: u16, detail: impl std::fmt::Display) -> ActionError {
    ActionError::new(
        status,
        "dev_gate_unreadable",
        format!("the protected-path check could not be completed, so nothing was merged: {detail}"),
    )
}

/// What a repository needs when its credential does not open or does not reach far enough.
const CREDENTIAL: &str = "give the repository a credential that can read its pull requests and \
                          branches (`repositories.update`)";

/// What a failed read of GitHub says, with 503 for a fault that may pass and 409 for one that a
/// person has to correct.
fn diagnosed(error: GitHubError) -> (u16, String) {
    let status = match &error {
        GitHubError::Forbidden { status: 403, body } => {
            // GitHub answers an exhausted rate limit with a 403 too.
            if body.to_ascii_lowercase().contains("rate limit") {
                503
            } else {
                409
            }
        }
        GitHubError::Unavailable
        | GitHubError::Unauthorized
        | GitHubError::NotFound { .. }
        | GitHubError::Credential(_) => 409,
        _ => 503,
    };
    (status, crate::blog::github_failure(ACTION, error).detail)
}

/// A failed read of GitHub as a refusal that says what to do about it.
fn unread(error: GitHubError) -> ActionError {
    // GitHub answered, but not with one whole list of one head; the answer says what to do.
    if let GitHubError::Validation { status: 409, body } = error {
        return unreadable(409, body);
    }
    let gone = matches!(error, GitHubError::NotFound { .. });
    let (status, detail) = diagnosed(error);
    let next = match (status, gone) {
        (503, _) => "try again".to_owned(),
        (_, true) => format!("check the number or name, or {CREDENTIAL}"),
        _ => CREDENTIAL.to_owned(),
    };
    unreadable(status, format!("{detail}; {next}"))
}

fn database(error: impl std::fmt::Display) -> ActionError {
    tracing::error!(%error, "read the protected-path gate");
    unreadable(503, "the stored gate could not be read; try again")
}

/// The stored patterns; anything but a list of non-blank strings is not a gate set to trust.
fn patterns(stored: &Value) -> Option<Vec<String>> {
    stored
        .as_array()?
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .map(str::trim)
                .filter(|pattern| !pattern.is_empty())
                .map(str::to_owned)
        })
        .collect()
}

/// One gate set that protects something, and what reads its repository.
struct Candidate {
    /// The name it was registered under.
    stored: RepoRef,
    /// `None` when the stored list is malformed.
    patterns: Option<Vec<String>>,
    /// The checks it requires; `None` when the stored list is malformed.
    required: Option<Vec<String>>,
    default_branch: String,
    /// The repository's own client, or why there is none: only a lookup needs it.
    github: Result<GitHub, String>,
    /// What GitHub says the stored name is, once it was asked.
    identity: Option<RepositoryIdentity>,
}

impl Candidate {
    fn github(&self) -> Result<&GitHub, ActionError> {
        self.github
            .as_ref()
            .map_err(|detail| unreadable(409, detail))
    }

    fn patterns(&self) -> Result<&[String], ActionError> {
        self.patterns.as_deref().ok_or_else(|| {
            unreadable(
                409,
                format!(
                    "the protected paths of {} are malformed; store the list again with \
                     `dev.gate_set_set`",
                    self.stored.slug()
                ),
            )
        })
    }

    /// Whether it may protect one of `paths`; a malformed list may protect anything.
    fn may_cover(&self, paths: &[String]) -> bool {
        self.patterns.as_ref().is_none_or(|patterns| {
            paths.iter().any(|path| {
                reached(patterns, path)
                    || patterns.iter().any(|pattern| matched(pattern, path).above)
            })
        })
    }
}

/// Every gate set of the tenant, or none when no repository protects anything.
async fn armed_sets_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<(Uuid, String, Value)>, ActionError> {
    let sets = store::development::protected_paths_tx(&mut *conn, tenant)
        .await
        .map_err(database)?;
    let armed = sets
        .iter()
        .any(|(_, _, paths)| paths.as_array().is_none_or(|paths| !paths.is_empty()));
    Ok(if armed { sets } else { Vec::new() })
}

/// The repository a request names, when that is a readable GitHub `owner/name`.
fn named_repository(repo: &str) -> Option<RepoRef> {
    store::repository::github_repo_slug(repo)
        .as_deref()
        .and_then(RepoRef::parse_slug)
}

/// Which repository the stored address of a gate set names.
enum Stored {
    /// This `owner/name` on GitHub.
    GitHub(String),
    /// A repository on another host.
    Elsewhere,
    Unreadable,
}

/// Read a stored repository address in any form git or a browser takes.
fn stored_repository(address: &str) -> Stored {
    // The name of a GitHub owner has no dot: `host.example/name` starts with a host.
    if let Some(slug) = store::repository::github_repo_slug(address)
        && slug
            .split_once('/')
            .is_some_and(|(owner, _)| !owner.contains('.'))
    {
        return Stored::GitHub(slug);
    }
    let address = address.trim();
    // Over SSH the host can be an alias from someone's configuration, which can stand for any host.
    let (parts, over_ssh) = match address.split_once("://") {
        Some((scheme, rest)) => (
            rest.split_once('/'),
            !["http", "https"].contains(&scheme.to_ascii_lowercase().as_str()),
        ),
        // `git@host:owner/name`, or an address without its scheme.
        None => match address.split_once(':') {
            Some(parts) => (Some(parts), true),
            None => (address.split_once('/'), false),
        },
    };
    let Some((authority, path)) = parts else {
        return Stored::Unreadable;
    };
    let host = authority.rsplit('@').next().unwrap_or_default();
    let host = host.split(':').next().unwrap_or_default();
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let words: Vec<&str> = path.split('/').filter(|word| !word.is_empty()).collect();
    let named = match (host.as_str(), words.as_slice()) {
        // Only a browser's address goes on after the name; `host:443/owner/name` has a port.
        (_, words) if over_ssh && words.len() != 2 => None,
        ("github.com" | "www.github.com" | "ssh.github.com", [owner, name, ..])
        | ("api.github.com", ["repos", owner, name, ..]) => {
            store::repository::github_repo_slug(&format!("{owner}/{name}"))
        }
        _ => None,
    };
    let on_github = host == "github.com" || host.ends_with(".github.com");
    let is_a_host = if over_ssh {
        matches!(host.as_str(), "gitlab.com" | "bitbucket.org")
    } else {
        host.contains('.')
            && host
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '.'))
    };
    match named {
        Some(slug) => Stored::GitHub(slug),
        None if is_a_host && !on_github => Stored::Elsewhere,
        None => Stored::Unreadable,
    }
}

/// The gate sets that may protect the repository `wanted`: every one that protects something, those
/// stored under its name first. One that is stored under its name does not rule out another that is
/// stored under an older or newer name. Nothing is asked of GitHub here.
async fn candidates_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    sources: &IntegrationSources,
    wanted: Option<&RepoRef>,
) -> Result<Vec<Candidate>, ActionError> {
    let mut armed = Vec::new();
    for (repository_id, url, protected) in armed_sets_tx(&mut *conn, tenant).await? {
        if protected.as_array().is_some_and(Vec::is_empty) {
            continue;
        }
        let stored = match stored_repository(&url) {
            Stored::GitHub(slug) => RepoRef::parse_slug(&slug),
            Stored::Elsewhere => continue,
            Stored::Unreadable => None,
        };
        let Some(stored) = stored else {
            return Err(unreadable(
                409,
                format!(
                    "repository {repository_id} has protected paths, and its stored address names \
                     no repository; register it again with its `https://` address \
                     (`repositories.create`), give that one the protected paths \
                     (`dev.gate_set_set`) and remove this one (`repositories.delete`)"
                ),
            ));
        };
        armed.push((repository_id, stored, patterns(&protected)));
    }
    let named = |stored: &RepoRef| {
        wanted.is_some_and(|wanted| stored.slug().eq_ignore_ascii_case(&wanted.slug()))
    };
    armed.sort_by_key(|(_, stored, _)| !named(stored));
    let mut candidates = Vec::new();
    for (repository_id, stored, patterns) in armed {
        let record = store::repository::get_repository_tx(&mut *conn, tenant, repository_id)
            .await
            .map_err(database)?
            .ok_or_else(|| unreadable(409, "the repository row is gone"))?;
        let github = crate::blog::repository_client(&mut *conn, tenant, sources, &record, ACTION)
            .await
            .map_err(|error| format!("{}; {CREDENTIAL}", error.detail));
        let required = store::development::gate_set_tx(&mut *conn, tenant, repository_id)
            .await
            .map_err(database)?
            .and_then(|set| self::patterns(&set.required_checks));
        candidates.push(Candidate {
            stored,
            patterns,
            required,
            default_branch: record.default_branch,
            github,
            identity: None,
        });
    }
    Ok(candidates)
}

/// Keep the candidates that are the repository `wanted`, whatever name each was stored under.
///
/// GitHub answers an old name with the renamed repository, so two names of one repository have one
/// id. A client that reads the stored repository reads it under every name, so a name it cannot
/// find is another repository's.
async fn identified(
    candidates: Vec<Candidate>,
    wanted: &RepoRef,
) -> Result<Vec<Candidate>, ActionError> {
    let mut same = Vec::new();
    for mut candidate in candidates {
        if candidate.stored.slug().eq_ignore_ascii_case(&wanted.slug()) {
            same.push(candidate);
            continue;
        }
        let unknown = |(status, detail): (u16, String)| {
            unreadable(
                status,
                format!(
                    "{} has protected paths, and it could not be established whether {} is the \
                     same repository under another name ({detail}); give {0} a credential that can read \
                     it (`repositories.update`), or register it again under its current address and \
                     remove this one (`repositories.delete`)",
                    candidate.stored.slug(),
                    wanted.slug(),
                ),
            )
        };
        let failed = |error| unknown(diagnosed(error));
        let github = candidate
            .github
            .as_ref()
            .map_err(|detail| unknown((409, detail.clone())))?;
        let stored = github
            .repository_identity(&candidate.stored)
            .await
            .map_err(failed)?;
        let found = github.repository_identity(wanted).await;
        match found {
            Ok(found) if found.id == stored.id => {
                candidate.identity = Some(stored);
                same.push(candidate);
            }
            Ok(_) | Err(GitHubError::NotFound { .. }) => {}
            Err(error) => return Err(failed(error)),
        }
    }
    Ok(same)
}

/// Join the gate sets of the repository a merge names into what is asked about its pull request;
/// `None` when nothing protects it.
async fn protected(
    candidates: Vec<Candidate>,
    repo: &str,
) -> Result<Option<Protected>, ActionError> {
    if candidates.is_empty() {
        return Ok(None);
    }
    let Some(wanted) = named_repository(repo) else {
        return Err(unreadable(
            409,
            format!("the merge names no readable repository ({repo:?})"),
        ));
    };
    let mut same = identified(candidates, &wanted).await?;
    if same.is_empty() {
        return Ok(None);
    }
    let mut patterns = Vec::new();
    let required: Option<Vec<Vec<String>>> = same
        .iter()
        .map(|candidate| candidate.required.clone())
        .collect();
    let mut names = vec![wanted.slug()];
    for candidate in &same {
        patterns.extend_from_slice(candidate.patterns()?);
        names.push(candidate.stored.slug());
        names.extend(candidate.identity.iter().map(|now| now.full_name.clone()));
    }
    names.sort_by_key(|name| name.to_ascii_lowercase());
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    let github = same
        .remove(0)
        .github
        .map_err(|detail| unreadable(409, detail))?;
    Ok(Some(Protected {
        repo: wanted,
        names,
        patterns,
        required: required.map(|lists| lists.concat()),
        github,
    }))
}

/// Read the pull request's whole change from GitHub and keep the protected paths it touches.
async fn touched(protected: &Protected, merge: Merge<'_>) -> Result<Touched, ActionError> {
    let change = protected
        .github
        .pull_change(&protected.repo, merge.number)
        .await
        .map_err(unread)?;
    if let Some(expected) = merge.head
        && !expected.eq_ignore_ascii_case(&change.head_sha)
    {
        return Err(ActionError::new(
            409,
            "dev_gate_head_moved",
            format!(
                "pull request #{} is at {}, not the {expected} this merge names; nothing was merged",
                merge.number, change.head_sha
            ),
        ));
    }
    let database = change.paths.iter().any(|path| changes_database(path));
    let mut paths: Vec<String> = change
        .paths
        .into_iter()
        .filter(|path| covered(&protected.patterns, path))
        .collect();
    paths.sort();
    paths.dedup();
    let (authors, checks) = if paths.is_empty() {
        (Vec::new(), Ok(Vec::new()))
    } else {
        let authors = protected
            .github
            .pull_authors(&protected.repo, merge.number)
            .await
            .map_err(unread)?;
        let checks = match protected
            .github
            .check_runs_for(&protected.repo, &change.head_sha)
            .await
        {
            Ok(runs) if runs.len() < CHECK_RUNS => Ok(runs),
            Ok(_) => Err(format!(
                "GitHub lists {CHECK_RUNS} check runs or more, so the list may not be whole"
            )),
            Err(error) => Err(diagnosed(error).1),
        };
        (authors, checks)
    };
    Ok(Touched {
        authors,
        database,
        checks,
        target: gate_target(
            &protected.repo,
            merge.number,
            &change.head_sha,
            &change.base_ref,
        ),
        head: change.head_sha,
        head_ref: change.head_ref,
        paths,
    })
}

/// The accounts that have one of these e-mail addresses, given in lower case.
async fn accounts_tx(conn: &mut PgConnection, emails: &[String]) -> Result<Vec<Uuid>, ActionError> {
    sqlx::query_scalar("SELECT id FROM app_user WHERE lower(btrim(email)) = ANY($1)")
        .bind(emails)
        .fetch_all(&mut *conn)
        .await
        .map_err(database)
}

/// Whether `path` is a change to the database by the fixed list, whatever case it is written in.
fn changes_database(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    let (folders, file) = path.rsplit_once('/').unwrap_or(("", path.as_str()));
    let (stem, extension) = file.rsplit_once('.').unwrap_or((file, ""));
    DATABASE_EXTENSIONS.contains(&extension)
        || DATABASE_WORDS.contains(&stem)
        || folders
            .split(|ch: char| !ch.is_ascii_alphanumeric())
            .any(|word| DATABASE_WORDS.contains(&word))
}

/// Why the approvers of a database change are not enough; `None` when the owner is one of them.
fn without_owner(owner: Option<Uuid>, approvers: &[Uuid]) -> Option<String> {
    match owner {
        None => Some(
            "it changes the database, which only the owner approves, and no owner is registered"
                .to_owned(),
        ),
        Some(owner) if approvers.contains(&owner) => None,
        Some(_) => Some("it changes the database, which only the registered owner approves".into()),
    }
}

/// Why the required checks do not stand behind an agent's approval; `None` when all are green.
fn unproven_checks(protected: &Protected, touched: &Touched) -> Option<String> {
    let why = match (protected.required.as_deref(), &touched.checks) {
        (None, _) => "the stored list of them is malformed".to_owned(),
        (Some([]), _) => "the repository's gate set names none".to_owned(),
        (_, Err(error)) => format!("they could not be read: {error}"),
        (Some(required), Ok(runs)) => {
            let runs = runs.iter().map(|run| {
                let conclusion = run.conclusion.as_deref();
                (run.name.as_str(), run.status.as_str(), conclusion)
            });
            match required_checks_verdict(required, runs) {
                RequiredChecks::Green => return None,
                RequiredChecks::Red(names) => format!("failed: {}", names.join(", ")),
                RequiredChecks::Pending(names) => format!("not finished: {}", names.join(", ")),
                RequiredChecks::Missing(names) => format!("not run: {}", names.join(", ")),
            }
        }
    };
    Some(format!(
        "an agent approved it, and its required checks are not proven green ({why})"
    ))
}

/// Why the approval `state` does not admit this change; `None` when it does.
async fn objection_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protected: &Protected,
    number: u64,
    touched: &Touched,
    state: &store::approval::TargetApprovalState,
    excluded: &[Uuid],
) -> Result<Option<String>, ActionError> {
    let approval = state.id;
    let registered = store::protected_approval::agent_tx(&mut *conn, tenant)
        .await
        .map_err(database)?;
    let (mut approvers, mut by_agent, mut all_count) = (Vec::new(), false, true);
    // The one person of a tenant whose policy allows it decides on a run they started.
    let mut bound_by_start = Vec::new();
    for decision in store::protected_approval::approving_tx(&mut *conn, tenant, approval)
        .await
        .map_err(database)?
    {
        let agent = decision.decided_by_kind == "agent"
            && decision.approver_id.is_some()
            && decision.approver_id == registered
            && store::protected_approval::unmet(decision.item_decisions.as_ref()).is_empty();
        // The label of the decision is not enough: the account is registered as a person now.
        let person = decision.decided_by_kind == "human"
            && decision.account_kind.as_deref() == Some("human");
        by_agent |= agent;
        if !(person && decision.sole_holder) {
            bound_by_start.extend(decision.approver_id);
        }
        all_count &= agent || person;
        approvers.extend(decision.approver_id);
    }
    if approvers.is_empty() || !all_count {
        return Ok(Some(format!(
            "approval {approval} was not decided by a person or the agent account the owner \
             registered"
        )));
    }

    let by = |accounts: &[Uuid]| approvers.iter().any(|approver| accounts.contains(approver));
    if by(&accounts_tx(&mut *conn, &touched.authors).await?) {
        return Ok(Some(format!(
            "approval {approval} was decided by an author of the change: the approver's e-mail \
             address is on a commit, or on the account that opened the pull request"
        )));
    }
    let (mut implementers, mut starters) = (Vec::new(), Vec::new());
    for name in &protected.names {
        for (implementer, started) in store::development::implementers_for_pull_tx(
            &mut *conn,
            tenant,
            name,
            &touched.head_ref,
            number,
        )
        .await
        .map_err(database)?
        {
            implementers.push(implementer);
            starters.extend(started);
        }
    }
    if by(&implementers) || by(excluded) || by(state.requested_by.as_slice()) {
        return Ok(Some(format!(
            "approval {approval} was decided by its requester, the implementer or whoever is merging"
        )));
    }
    if starters
        .iter()
        .any(|starter| bound_by_start.contains(starter))
    {
        return Ok(Some(format!(
            "approval {approval} was decided by somebody who started a delivery run of the change"
        )));
    }
    let builders = store::development::builders_for_pull_tx(&mut *conn, tenant, &touched.head_ref)
        .await
        .map_err(database)?;
    if by(&builders.accounts) {
        return Ok(Some(format!(
            "approval {approval} was decided by a builder of a work package it delivers: the \
             assignee or the creator of its card"
        )));
    }
    if by_agent {
        if by(&builders.delivered) {
            return Ok(Some(format!(
                "approval {approval} was decided by an agent that delivered a work package of this \
                 change itself"
            )));
        }
        // Without a builder on record nothing shows that the agent did not build it itself.
        if builders.unknown > 0 || (builders.accounts.is_empty() && implementers.is_empty()) {
            return Ok(Some(
                "an agent approved it, and the record names no builder for all of it, so a person \
                 must decide"
                    .to_owned(),
            ));
        }
        if let Some(reason) = unproven_checks(protected, touched) {
            return Ok(Some(reason));
        }
    }
    if !touched.database {
        return Ok(None);
    }
    let owner = store::protected_approval::owner_tx(&mut *conn, tenant)
        .await
        .map_err(database)?;
    Ok(without_owner(owner, &approvers))
}

/// Whether an independent approver approved exactly this target.
async fn decide_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protected: &Protected,
    number: u64,
    touched: Touched,
    excluded: &[Uuid],
) -> Result<Verdict, ActionError> {
    if touched.paths.is_empty() {
        return Ok(Verdict::Allowed { head: touched.head });
    }
    // The target names the head, so no approval of it can be older than what it judged.
    let state = store::approval::approved_target_state_tx(
        &mut *conn,
        tenant,
        PROTECTED_PATHS_GATE,
        &touched.target,
        DateTime::UNIX_EPOCH,
    )
    .await
    .map_err(database)?;
    let reason = match state {
        Some(state) => {
            let objection = objection_tx(
                &mut *conn, tenant, protected, number, &touched, &state, excluded,
            )
            .await?;
            if objection.is_none() {
                return Ok(Verdict::Allowed { head: touched.head });
            }
            objection
        }
        // Say before anybody approves it that not everybody can.
        None if touched.database => {
            let owner = store::protected_approval::owner_tx(&mut *conn, tenant)
                .await
                .map_err(database)?;
            without_owner(owner, &[])
        }
        None => None,
    };
    Ok(Verdict::NeedsApproval {
        target: touched.target,
        paths: touched.paths,
        reason,
    })
}

/// The typed refusal: `409 dev_gate_protected`, the matching paths and the approval to ask for.
fn refusal(target: &str, paths: &[String], reason: Option<&str>) -> ActionError {
    let mut named = paths
        .iter()
        .take(NAMED_PATHS)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if paths.len() > NAMED_PATHS {
        named.push_str(&format!(" and {} more", paths.len() - NAMED_PATHS));
    }
    let reason = reason
        .map(|reason| format!("; {reason}"))
        .unwrap_or_default();
    conflict(
        "dev_gate_protected",
        format!(
            "this pull request changes protected paths ({named}){reason}; an independent approver, \
             who did not request, build or start this merge, must approve gate \
             `{PROTECTED_PATHS_GATE}` for target `{target}`"
        ),
    )
}

/// The verdict on one merge, holding no transaction while GitHub is read.
pub(crate) async fn verdict(
    pool: &PgPool,
    tenant: TenantId,
    sources: &IntegrationSources,
    merge: Merge<'_>,
    excluded: &[Uuid],
) -> Result<Verdict, ActionError> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    let wanted = named_repository(merge.repo);
    let candidates = candidates_tx(&mut tx, tenant, sources, wanted.as_ref()).await;
    let _ = tx.rollback().await;
    let Some(protected) = protected(candidates?, merge.repo).await? else {
        return Ok(Verdict::Unprotected);
    };
    let touched = touched(&protected, merge).await?;
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    let verdict = decide_tx(&mut tx, tenant, &protected, merge.number, touched, excluded).await;
    let _ = tx.rollback().await;
    verdict
}

/// Refuse a merge through the direct GitHub client unless it may go ahead.
///
/// The caller passes the head it pins the merge to; `excluded` names whoever may not have approved
/// (the caller, and any author the action knows).
pub(crate) async fn require(
    conn: &mut PgConnection,
    tenant: TenantId,
    sources: &IntegrationSources,
    merge: Merge<'_>,
    excluded: &[Uuid],
) -> Result<(), ActionError> {
    let wanted = named_repository(merge.repo);
    let candidates = candidates_tx(&mut *conn, tenant, sources, wanted.as_ref()).await?;
    let Some(protected) = protected(candidates, merge.repo).await? else {
        return Ok(());
    };
    let touched = touched(&protected, merge).await?;
    match decide_tx(
        &mut *conn,
        tenant,
        &protected,
        merge.number,
        touched,
        excluded,
    )
    .await?
    {
        Verdict::Unprotected | Verdict::Allowed { .. } => Ok(()),
        Verdict::NeedsApproval {
            target,
            paths,
            reason,
        } => Err(refusal(&target, &paths, reason.as_deref())),
    }
}

// ── requests that leave through a generic door ────────────────────────────────────────────

/// A request exactly as it is about to be sent.
pub(crate) enum Outgoing<'a> {
    Http {
        method: &'a str,
        /// The final address: the check reads what the server will, not what a template said.
        url: &'a Url,
        /// The JSON body; a pin is written into it.
        body: &'a mut Option<Value>,
    },
    Mcp {
        /// The server's registered name and address: they say whose server it is.
        server: &'a str,
        tool: &'a str,
        arguments: &'a mut Value,
    },
}

impl Outgoing<'_> {
    fn found(&self) -> Vec<Found> {
        match self {
            Self::Http { method, url, body } => outgoing::in_request(method, url, body.as_ref()),
            Self::Mcp {
                server,
                tool,
                arguments,
            } => outgoing::in_tool(server, tool, arguments),
        }
    }

    /// Pin the merge at `pointer` to `head`; `false` when there is no object to write it in.
    fn pin(&mut self, pointer: &str, head: &str) -> bool {
        let document = match self {
            Self::Http { body, .. } => body.get_or_insert_with(|| json!({})),
            Self::Mcp { arguments, .. } => &mut **arguments,
        };
        if pointer.is_empty() && document.is_null() {
            *document = json!({});
        }
        let object = document.pointer_mut(pointer).and_then(Value::as_object_mut);
        match object {
            Some(object) => {
                object.insert("sha".to_owned(), Value::String(head.to_owned()));
                true
            }
            None => false,
        }
    }

    /// The head the merge at `pointer` is already pinned to.
    fn head(&self, pointer: &str) -> Option<String> {
        let document = match self {
            Self::Http { body, .. } => body.as_ref()?,
            Self::Mcp { arguments, .. } => &**arguments,
        };
        let sha = document.pointer(pointer)?.get("sha")?.as_str()?.trim();
        (!sha.is_empty()).then(|| sha.to_owned())
    }
}

/// Check a request that is about to leave the server, and pin every merge in it to the head that
/// was checked. A request that merges nothing is returned untouched and reads nothing.
///
/// Call it last, on what is really sent: nothing may change the request afterwards.
pub(crate) async fn guard_request(
    pool: &PgPool,
    tenant: TenantId,
    sources: &IntegrationSources,
    caller: Uuid,
    mut request: Outgoing<'_>,
) -> Result<(), ActionError> {
    for found in request.found() {
        let Kind::Pull { number, pointer } = &found.kind else {
            refuse_unpinned(pool, tenant, sources, &found).await?;
            continue;
        };
        let head = request.head(pointer);
        let merge = Merge {
            repo: found.repo.as_deref().unwrap_or_default(),
            number: *number,
            head: head.as_deref(),
        };
        match verdict(pool, tenant, sources, merge, &[caller]).await? {
            Verdict::Unprotected => {}
            Verdict::Allowed { head } => {
                if !request.pin(pointer, &head) {
                    return Err(unreadable(
                        409,
                        "this request cannot pin the merge to the commit that was checked (`sha`)",
                    ));
                }
            }
            Verdict::NeedsApproval {
                target,
                paths,
                reason,
            } => return Err(refusal(&target, &paths, reason.as_deref())),
        }
    }
    Ok(())
}

/// Refuse an operation that names no head to check, where it reaches something protected.
async fn refuse_unpinned(
    pool: &PgPool,
    tenant: TenantId,
    sources: &IntegrationSources,
    found: &Found,
) -> Result<(), ActionError> {
    let wanted = found.repo.as_deref().and_then(named_repository);
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    let candidates = candidates_tx(&mut tx, tenant, sources, wanted.as_ref()).await;
    let _ = tx.rollback().await;
    let mut candidates = candidates?;
    // What touches no protected path needs no look at GitHub.
    if let Kind::Branch {
        paths: Some(paths), ..
    } = &found.kind
    {
        candidates.retain(|candidate| candidate.may_cover(paths));
    }
    if let Some(wanted) = &wanted {
        candidates = identified(candidates, wanted).await?;
    }
    for candidate in &candidates {
        if reaches(
            candidate,
            wanted.as_ref().unwrap_or(&candidate.stored),
            found,
        )
        .await?
        {
            return Err(unpinned_refusal(found));
        }
    }
    Ok(())
}

fn unpinned_refusal(found: &Found) -> ActionError {
    let place = match &found.repo {
        Some(repo) => format!("{repo} has protected paths"),
        None => "it does not say which repository it changes, and this tenant has protected paths"
            .to_owned(),
    };
    let instead = match found.kind {
        Kind::Pull { .. } | Kind::Unpinned => {
            "this operation cannot be tied to a pull request head that was checked; merge the pull \
             request with `github.pulls_merge`"
        }
        Kind::Branch { ref branches, .. } if branches.is_empty() => {
            "it does not name the branch it writes, which can be the default one; name the branch, \
             and make a change to a protected one through a pull request"
        }
        Kind::Branch { .. } => {
            "it writes to a protected branch directly; make this change through a pull request"
        }
        Kind::Unclear { .. } => {
            "it names a protected path or branch without saying what it does to it; make a change \
             through a pull request"
        }
    };
    conflict(
        "dev_gate_protected",
        format!("`{}` was not sent: {place}, and {instead}", found.name),
    )
}

/// Whether `found` reaches what `candidate` protects in its repository, named `repo`.
async fn reaches(
    candidate: &Candidate,
    repo: &RepoRef,
    found: &Found,
) -> Result<bool, ActionError> {
    let patterns = candidate.patterns()?;
    match &found.kind {
        Kind::Pull { .. } | Kind::Unpinned => Ok(true),
        // Without a branch it writes to the default one.
        Kind::Branch { branches, .. } if branches.is_empty() => Ok(true),
        Kind::Branch { branches, .. } => is_protected(candidate, repo, branches).await,
        Kind::Unclear { branches, texts } => {
            let named = texts
                .iter()
                .any(|text| reached(patterns, text) || is_default(candidate, text));
            Ok(named || is_protected(candidate, repo, branches).await?)
        }
    }
}

/// Whether `branch` is the default one; the coding gateway keeps the same three off its writes.
fn is_default(candidate: &Candidate, branch: &str) -> bool {
    branch == candidate.default_branch || matches!(branch, "main" | "master")
}

/// Whether one of `branches` is the default branch or one GitHub protects.
async fn is_protected(
    candidate: &Candidate,
    repo: &RepoRef,
    branches: &[String],
) -> Result<bool, ActionError> {
    if branches.is_empty() {
        return Ok(false);
    }
    if branches.iter().any(|branch| is_default(candidate, branch)) {
        return Ok(true);
    }
    let github = candidate.github()?;
    let current = match &candidate.identity {
        Some(identity) => identity.default_branch.clone(),
        None => {
            github
                .repository_identity(repo)
                .await
                .map_err(unread)?
                .default_branch
        }
    };
    if current.is_some_and(|current| branches.contains(&current)) {
        return Ok(true);
    }
    for branch in branches {
        if github
            .branch_is_protected(repo, branch)
            .await
            .map_err(unread)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

// ── the matcher ───────────────────────────────────────────────────────────────────────────

/// Whether any of `patterns` covers `path`.
fn covered(patterns: &[String], path: &str) -> bool {
    patterns.iter().any(|pattern| path_matches(pattern, path))
}

/// Whether a change of `path` reaches what `patterns` protect: a path that ends in `/` may be a
/// folder, which is changed with all that is below it.
fn reached(patterns: &[String], path: &str) -> bool {
    covered(patterns, path)
        || (path.ends_with('/') && patterns.iter().any(|pattern| matched(pattern, path).below))
}

/// Whether `path` is covered by a protected-path `pattern`, compared segment by segment.
///
/// `*` and `?` stay inside one segment and `**` crosses any number of them. A pattern that names a
/// folder (`docs/plans`, `docs/plans/`, `docs/plans/**`) covers the folder and all below it.
fn path_matches(pattern: &str, path: &str) -> bool {
    matched(pattern, path).covered
}

/// How a protected-path pattern relates to a path.
struct Matched {
    /// It covers the path.
    covered: bool,
    /// It can cover something below the path, if that is a folder.
    below: bool,
    /// It says itself that the path is a folder above what it covers.
    above: bool,
}

fn matched(pattern: &str, path: &str) -> Matched {
    fn segments(text: &str) -> Vec<&str> {
        text.split('/')
            .filter(|segment| !segment.is_empty() && *segment != ".")
            .collect()
    }
    let (mut pattern, path) = (segments(pattern), segments(path));
    if pattern.last() != Some(&"**") {
        pattern.push("**");
    }
    // `reached[i]`: the pattern read so far matches the first `i` segments of the path.
    let mut reached = vec![false; path.len() + 1];
    reached[0] = true;
    let (mut below, mut above, mut open) = (false, false, false);
    for piece in &pattern {
        // The rest of the pattern can still match below the whole path.
        below |= reached[path.len()];
        above |= reached[path.len()] && !open;
        open |= piece.contains(['*', '?', '[']);
        let mut next = vec![false; path.len() + 1];
        for at in 0..=path.len() {
            next[at] = if *piece == "**" {
                reached[at] || (at > 0 && next[at - 1])
            } else {
                at > 0
                    && reached[at - 1]
                    && conveyor_analysis::environment::glob_match(piece, path[at - 1])
            };
        }
        reached = next;
    }
    let covered = reached[path.len()];
    Matched {
        covered,
        below: covered || below,
        above,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @verify=PROTMERGE.13
    #[test]
    fn patterns_match_by_segment() {
        for (pattern, path, want) in [
            ("migrations/**", "migrations/0268_dev_gate_set.sql", true),
            ("migrations/**", "migrations/old/1.sql", true),
            ("migrations/**", "migrations", true),
            ("migrations/**", "crates/migrations/1.sql", false),
            ("migrations/**", "migrations2/1.sql", false),
            (".github/workflows/**", ".github/workflows/ci.yml", true),
            (".github/workflows/**", ".github/CODEOWNERS", false),
            (".github/CODEOWNERS", ".github/CODEOWNERS", true),
            (".github/CODEOWNERS", ".github/codeowners", false),
            ("docs/plans", "docs/plans/a/b.md", true),
            ("docs/plans/", "docs/plans/a.md", true),
            ("/docs/plans", "docs/plans/a.md", true),
            ("./docs/plans", "docs/plans/a.md", true),
            ("docs/plans", "docs/plans2.md", false),
            ("seed/*.json", "seed/a.json", true),
            ("seed/*.json", "seed/a/b.json", false),
            ("seed/?.json", "seed/ab.json", false),
            ("**/Cargo.toml", "Cargo.toml", true),
            ("**/Cargo.toml", "crates/actions/Cargo.toml", true),
            ("a/**/z", "a/z", true),
            ("a/**/z", "a/b/c/z", true),
            ("a/**/z", "a/b/c", false),
            ("**", "anything/at/all", true),
        ] {
            assert_eq!(path_matches(pattern, path), want, "{pattern} on {path}");
        }
        // Many `**` stay cheap.
        let deep = "a/".repeat(200) + "b";
        assert!(!path_matches(
            &"**/a/".repeat(40).replace("a/", "c/"),
            &deep
        ));
    }

    /// @verify=PROTMERGE.19
    #[test]
    fn a_database_change_is_recognised_by_the_fixed_list() {
        for (path, want) in [
            ("migrations/0001_first.sql", true),
            ("migrations/README.md", true),
            ("apps/web/prisma/schema.txt", true),
            ("services/db-migrations/versions/1.py", true),
            ("backend/Alembic/env.py", true),
            ("alembic.ini", true),
            ("crates/store/src/migrate.rs", true),
            ("seed/Data.SQL", true),
            ("schema.prisma", true),
            ("docs/plans/migration-notes.md", false),
            ("docs/immigration/a.md", false),
            ("crates/store/src/lib.rs", false),
            ("sql", false),
            ("", false),
        ] {
            assert_eq!(changes_database(path), want, "{path}");
        }
    }

    /// @verify=PROTMERGE.26 — a folder is changed with all that is below it.
    #[test]
    fn a_folder_reaches_what_is_below_it() {
        for (pattern, path, want) in [
            ("db/migrations/**", "db/", true),
            ("db/migrations/**", "/", true),
            ("db/migrations/**", "db/migrations/old/", true),
            ("db/migrations/**", "db", false),
            ("db/migrations/**", "database/", false),
            ("db/migrations/**", "db/seed/", false),
            ("db/*/live.sql", "db/a/", true),
            ("**/Cargo.toml", "crates/actions/", true),
            ("**/Cargo.toml", "guides/a.md", false),
        ] {
            let patterns = [pattern.to_owned()];
            assert_eq!(reached(&patterns, path), want, "{pattern} on {path}");
        }
    }

    #[test]
    fn a_pin_lands_where_the_merge_sits() {
        let url = Url::parse("https://api.test/repos/a/b/pulls/7/merge").expect("a URL");
        for mut body in [None, Some(Value::Null), Some(json!({"sha": "old"}))] {
            let mut request = Outgoing::Http {
                method: "PUT",
                url: &url,
                body: &mut body,
            };
            assert!(request.pin("", "new"));
            assert_eq!(request.head("").as_deref(), Some("new"));
            assert_eq!(body, Some(json!({"sha": "new"})));
        }
        let mut arguments = json!({"jobs": [{"op": "pulls_merge"}]});
        let mut request = Outgoing::Mcp {
            server: "",
            tool: "run",
            arguments: &mut arguments,
        };
        assert_eq!(request.head("/jobs/0"), None);
        assert!(request.pin("/jobs/0", "new"));
        assert!(!request.pin("/jobs/1", "new"));
        assert_eq!(arguments["jobs"][0]["sha"], json!("new"));
    }

    #[test]
    fn a_malformed_list_is_not_a_gate_set() {
        assert_eq!(patterns(&json!([])), Some(vec![]));
        assert_eq!(patterns(&json!([" a/** "])), Some(vec!["a/**".to_owned()]));
        for bad in [json!(null), json!({}), json!(["a", 1]), json!([" "])] {
            assert_eq!(patterns(&bad), None, "{bad}");
        }
    }

    /// @verify=PROTMERGE.11 — only a fault that may pass asks for another try.
    #[test]
    fn a_failed_read_says_if_another_try_helps() {
        let forbidden = |status, body: &str| GitHubError::Forbidden {
            status,
            body: body.to_owned(),
        };
        for (error, status, next) in [
            (GitHubError::Unauthorized, 409, "repositories.update"),
            (
                forbidden(403, "Resource not accessible"),
                409,
                "repositories.update",
            ),
            (
                forbidden(403, "API rate limit exceeded"),
                503,
                "; try again",
            ),
            (forbidden(502, "bad gateway"), 503, "; try again"),
            (
                GitHubError::Transport("timed out".to_owned()),
                503,
                "; try again",
            ),
            (
                GitHubError::NotFound { what: "branch" },
                409,
                "check the number or name",
            ),
        ] {
            let refused = unread(error);
            assert_eq!(refused.status, status, "{}", refused.detail);
            assert!(refused.detail.contains(next), "{}", refused.detail);
        }
    }

    /// @verify=PROTMERGE.7
    #[test]
    fn every_direct_merge_caller_runs_the_check() {
        fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).expect("read the source folder") {
                let path = entry.expect("a folder entry").path();
                if path.is_dir() {
                    sources(&path, out);
                } else if path.extension().is_some_and(|kind| kind == "rs") {
                    out.push(path);
                }
            }
        }
        /// The text of the function or method around `at`, up to `at`.
        fn before(text: &str, at: usize) -> &str {
            let mut starts = Vec::new();
            for indent in ["", "    "] {
                for visible in ["", "pub ", "pub(crate) ", "pub(super) "] {
                    for kind in ["fn ", "async fn "] {
                        starts.push(format!("\n{indent}{visible}{kind}"));
                    }
                }
            }
            let start = starts
                .iter()
                .filter_map(|start| text[..at].rfind(start.as_str()))
                .max()
                .unwrap_or(0);
            &text[start..at]
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        sources(&root, &mut files);
        // `land` sends the merge for its callers, so each of them is a direct caller too.
        let land = concat!("land", "_pull(");
        let definition = concat!("fn land", "_pull(");
        let merging = [
            concat!(".merge", "_pull("),
            concat!(".enqueue", "_pull("),
            land,
        ];
        let check = concat!("protected_merge::", "require(");
        let mut callers = Vec::new();
        for file in files {
            let text = std::fs::read_to_string(&file).expect("read a source file");
            for (at, _) in merging.iter().flat_map(|call| text.match_indices(call)) {
                let before = before(&text, at);
                if before.contains(definition) || before.ends_with("fn ") {
                    continue;
                }
                assert!(
                    before.contains(check),
                    "{} merges a pull request without the protected-path check",
                    file.display()
                );
                callers.push(file.clone());
            }
        }
        assert_eq!(callers.len(), 2, "the known direct callers: {callers:?}");
    }
}
