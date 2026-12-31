//! Protected paths at the merge (#4607; T6 design D3/I4).
//!
//! A repository's gate set names `protected_paths`. A pull request that touches one of them merges
//! only behind an approved [`PROTECTED_PATHS_GATE`] approval of that exact pull request, head and
//! base, decided by a person who is neither its requester, the merge's caller, nor the implementer.
//! The approval is an ordinary one: `approvals.request` (or a delivery run) opens it and
//! `approvals.decide` decides it.
//!
//! Every merge the server sends passes [`guard_request`] (a request that leaves through an external
//! action or a registered tool) or [`require`] (the direct GitHub client). The changed files are
//! read from GitHub, never from the caller, and anything that cannot be read refuses the merge.
//!
//! A pull request merge leaves pinned to the head that was checked. A merge that cannot be pinned
//! (queueing, auto-merge, a branch merge, a tool with its own arguments) and a direct write to the
//! default branch have no head to approve, so a repository with protected paths refuses them by
//! name; `outgoing` holds the list.

use chrono::DateTime;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use url::Url;
use uuid::Uuid;

use crate::content::common::{conflict, human_approvers_tx};
use crate::integrations::github::{GitHub, GitHubError, RepoRef};
use crate::invoke::ActionError;
use crate::sources::IntegrationSources;

mod outgoing;

use outgoing::{Found, Kind};

/// The approval gate that admits a merge touching a protected path.
pub const PROTECTED_PATHS_GATE: &str = "dev.protected_paths";

const ACTION: &str = "dev.protected_paths";

/// How many matching paths a refusal spells out before it counts the rest.
const NAMED_PATHS: usize = 10;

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
        /// Why an approval that exists does not count.
        reason: Option<String>,
    },
}

/// A repository with protected paths, ready to be asked about one pull request.
struct Protected {
    repo: RepoRef,
    patterns: Vec<String>,
    github: GitHub,
}

/// The changes that matter for one pull request head.
struct Touched {
    head: String,
    head_ref: String,
    target: String,
    paths: Vec<String>,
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

/// A GitHub or credential failure as a refusal: a fault that may pass is a 503, the rest a 409.
fn unreadable_from(error: ActionError) -> ActionError {
    let status = if error.status >= 500 { 503 } else { 409 };
    unreadable(status, error.detail)
}

fn database(error: impl std::fmt::Display) -> ActionError {
    tracing::error!(%error, "read the protected-path gate");
    unreadable(503, "the stored gate could not be read")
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

/// One repository's gate sets: the row that holds its credential and every pattern they name.
struct Rules {
    repository_id: Uuid,
    patterns: Vec<String>,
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

/// What `sets` protect in the repository `wanted`; `None` when that is nothing.
fn rules_for(
    sets: Vec<(Uuid, String, Value)>,
    wanted: &RepoRef,
) -> Result<Option<Rules>, ActionError> {
    let mut rules: Option<Rules> = None;
    for (repository_id, url, stored) in sets {
        match stored_repository(&url) {
            Stored::GitHub(have) if have.eq_ignore_ascii_case(&wanted.slug()) => {}
            Stored::GitHub(_) | Stored::Elsewhere => continue,
            Stored::Unreadable if stored.as_array().is_some_and(Vec::is_empty) => continue,
            Stored::Unreadable => {
                return Err(unreadable(
                    409,
                    format!(
                        "repository {repository_id} has protected paths, and its stored address \
                         names no repository; store its `https://` address"
                    ),
                ));
            }
        }
        let Some(named) = patterns(&stored) else {
            return Err(unreadable(
                409,
                format!("the protected paths of {} are malformed", wanted.slug()),
            ));
        };
        if named.is_empty() {
            continue;
        }
        rules
            .get_or_insert_with(|| Rules {
                repository_id,
                patterns: Vec::new(),
            })
            .patterns
            .extend(named);
    }
    Ok(rules)
}

async fn repository_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    rules: &Rules,
) -> Result<store::repository::RepositoryRecord, ActionError> {
    store::repository::get_repository_tx(&mut *conn, tenant, rules.repository_id)
        .await
        .map_err(database)?
        .ok_or_else(|| unreadable(409, "the repository row is gone"))
}

/// Resolve the repository's protected paths and the client that reads its pull requests.
async fn protected_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    sources: &IntegrationSources,
    repo: &str,
) -> Result<Option<Protected>, ActionError> {
    let sets = armed_sets_tx(&mut *conn, tenant).await?;
    if sets.is_empty() {
        return Ok(None);
    }
    let Some(wanted) = named_repository(repo) else {
        return Err(unreadable(
            409,
            format!("the merge names no readable repository ({repo:?})"),
        ));
    };
    let Some(rules) = rules_for(sets, &wanted)? else {
        return Ok(None);
    };
    let record = repository_tx(&mut *conn, tenant, &rules).await?;
    let github = crate::blog::repository_client(&mut *conn, tenant, sources, &record, ACTION)
        .await
        .map_err(unreadable_from)?;
    Ok(Some(Protected {
        repo: wanted,
        patterns: rules.patterns,
        github,
    }))
}

/// Read the pull request's whole change from GitHub and keep the protected paths it touches.
async fn touched(protected: &Protected, merge: Merge<'_>) -> Result<Touched, ActionError> {
    let change = protected
        .github
        .pull_change(&protected.repo, merge.number)
        .await
        .map_err(|error| match error {
            // GitHub answered, and the answer is not a whole list of one head: asking again
            // cannot fix the first, and the second needs a merge of the new head.
            GitHubError::Validation { status: 409, body } => unreadable(409, body),
            other => unreadable_from(crate::blog::github_failure(ACTION, other)),
        })?;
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
    let mut paths: Vec<String> = change
        .paths
        .into_iter()
        .filter(|path| covered(&protected.patterns, path))
        .collect();
    paths.sort();
    paths.dedup();
    Ok(Touched {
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

/// Whether an independent person approved exactly this target.
async fn decide_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protected: &Protected,
    number: u64,
    touched: Touched,
    excluded: &[Uuid],
) -> Result<Verdict, ActionError> {
    let Touched {
        head,
        head_ref,
        target,
        paths,
    } = touched;
    if paths.is_empty() {
        return Ok(Verdict::Allowed { head });
    }
    // The target names the head, so no approval of it can be older than what it judged.
    let state = store::approval::approved_target_state_tx(
        &mut *conn,
        tenant,
        PROTECTED_PATHS_GATE,
        &target,
        DateTime::UNIX_EPOCH,
    )
    .await
    .map_err(database)?;
    let reason = match state {
        None => None,
        Some(state) => {
            let implementers = store::development::implementers_for_pull_tx(
                &mut *conn,
                tenant,
                &protected.repo.slug(),
                &head_ref,
                number,
            )
            .await
            .map_err(database)?;
            let approvers = human_approvers_tx(&mut *conn, tenant, state.id, ACTION).await?;
            let own = approvers.iter().any(|approver| {
                Some(*approver) == state.requested_by
                    || implementers.contains(approver)
                    || excluded.contains(approver)
            });
            if approvers.is_empty() {
                Some(format!("approval {} was not decided by a person", state.id))
            } else if own {
                Some(format!(
                    "approval {} was decided by its requester, the implementer, an author or \
                     whoever is merging",
                    state.id
                ))
            } else {
                return Ok(Verdict::Allowed { head });
            }
        }
    };
    Ok(Verdict::NeedsApproval {
        target,
        paths,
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
            "this pull request changes protected paths ({named}){reason}; a person who did not \
             request, implement or start this merge must approve gate `{PROTECTED_PATHS_GATE}` \
             for target `{target}`"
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
    let protected = protected_tx(&mut tx, tenant, sources, merge.repo).await;
    let _ = tx.rollback().await;
    let Some(protected) = protected? else {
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
    let Some(protected) = protected_tx(&mut *conn, tenant, sources, merge.repo).await? else {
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
        tool: &'a str,
        arguments: &'a mut Value,
    },
}

impl Outgoing<'_> {
    fn found(&self) -> Vec<Found> {
        match self {
            Self::Http { method, url, body } => outgoing::in_request(method, url, body.as_ref()),
            Self::Mcp { tool, arguments } => outgoing::in_tool(tool, arguments),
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
            refuse_unpinned(pool, tenant, &found).await?;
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

/// Refuse a merge-like operation that names no head to check, unless the repository it names
/// protects nothing it could reach.
async fn refuse_unpinned(
    pool: &PgPool,
    tenant: TenantId,
    found: &Found,
) -> Result<(), ActionError> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    let allowed = unpinned_allowed_tx(&mut tx, tenant, found).await;
    let _ = tx.rollback().await;
    if allowed? {
        return Ok(());
    }
    let place = match &found.repo {
        Some(repo) => format!("{repo} has protected paths"),
        None => "it does not say which repository it changes, and this tenant has protected paths"
            .to_owned(),
    };
    Err(conflict(
        "dev_gate_protected",
        format!(
            "`{}` was not sent: {place}, and this operation cannot be tied to a pull request head \
             that was checked; merge the pull request with `github.pulls_merge`",
            found.name
        ),
    ))
}

async fn unpinned_allowed_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    found: &Found,
) -> Result<bool, ActionError> {
    let sets = armed_sets_tx(&mut *conn, tenant).await?;
    if sets.is_empty() {
        return Ok(true);
    }
    let Some(wanted) = found.repo.as_deref().and_then(named_repository) else {
        return Ok(false);
    };
    let Some(rules) = rules_for(sets, &wanted)? else {
        return Ok(true);
    };
    let Kind::Branch { branches, path } = &found.kind else {
        return Ok(false);
    };
    if path
        .as_deref()
        .is_some_and(|path| !covered(&rules.patterns, path))
    {
        return Ok(true);
    }
    // The coding gateway keeps the same three branches off its write operations.
    let default = repository_tx(&mut *conn, tenant, &rules)
        .await?
        .default_branch;
    let reaches_default = branches.is_empty()
        || branches
            .iter()
            .any(|branch| *branch == default || matches!(branch.as_str(), "main" | "master"));
    Ok(!reaches_default)
}

// ── the matcher ───────────────────────────────────────────────────────────────────────────

/// Whether any of `patterns` covers `path`.
fn covered(patterns: &[String], path: &str) -> bool {
    patterns.iter().any(|pattern| path_matches(pattern, path))
}

/// Whether `path` is covered by a protected-path `pattern`, compared segment by segment.
///
/// `*` and `?` stay inside one segment and `**` crosses any number of them. A pattern that names a
/// folder (`docs/plans`, `docs/plans/`, `docs/plans/**`) covers the folder and all below it.
fn path_matches(pattern: &str, path: &str) -> bool {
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
    for piece in &pattern {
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
    reached[path.len()]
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
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        sources(&root, &mut files);
        let merging = [concat!(".merge", "_pull("), concat!(".enqueue", "_pull(")];
        let check = concat!("protected_merge::", "require(");
        let mut callers = Vec::new();
        for file in files {
            let text = std::fs::read_to_string(&file).expect("read a source file");
            if merging.iter().any(|call| text.contains(call)) {
                assert!(
                    text.contains(check),
                    "{} merges a pull request without the protected-path check",
                    file.display()
                );
                callers.push(file);
            }
        }
        assert_eq!(callers.len(), 2, "the known direct callers: {callers:?}");
    }
}
