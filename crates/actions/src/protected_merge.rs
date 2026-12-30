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

use chrono::DateTime;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Map, Value};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::content::common::{conflict, human_approvers_tx};
use crate::integrations::github::{GitHub, GitHubError, RepoRef};
use crate::invoke::ActionError;
use crate::sources::IntegrationSources;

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

/// Resolve the repository's protected paths and the client that reads its pull requests.
async fn protected_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    sources: &IntegrationSources,
    repo: &str,
) -> Result<Option<Protected>, ActionError> {
    let sets = store::development::protected_paths_tx(&mut *conn, tenant)
        .await
        .map_err(database)?;
    let armed = sets
        .iter()
        .any(|(_, _, paths)| paths.as_array().is_none_or(|paths| !paths.is_empty()));
    if !armed {
        return Ok(None);
    }
    let slug = store::repository::github_repo_slug(repo);
    let Some(wanted) = slug.as_deref().and_then(RepoRef::parse_slug) else {
        return Err(unreadable(
            409,
            format!("the merge names no readable repository ({repo:?})"),
        ));
    };
    let mut all = Vec::new();
    let mut client = None;
    for (repository_id, url, stored) in sets {
        let same = store::repository::github_repo_slug(&url)
            .is_some_and(|have| have.eq_ignore_ascii_case(&wanted.slug()));
        if !same {
            continue;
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
        all.extend(named);
        if client.is_none() {
            let record = store::repository::get_repository_tx(&mut *conn, tenant, repository_id)
                .await
                .map_err(database)?
                .ok_or_else(|| unreadable(409, "the repository row is gone"))?;
            client = Some(
                crate::blog::repository_client(&mut *conn, tenant, sources, &record, ACTION)
                    .await
                    .map_err(unreadable_from)?,
            );
        }
    }
    Ok(client.map(|github| Protected {
        repo: wanted,
        patterns: all,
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
        .filter(|path| {
            protected
                .patterns
                .iter()
                .any(|pattern| path_matches(pattern, path))
        })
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

/// `PUT /repos/{owner}/{name}/pulls/{number}/merge`, GitHub's own merge route.
fn rest_merge(method: &str, path: &str) -> Option<(String, u64)> {
    if !method.eq_ignore_ascii_case("PUT") {
        return None;
    }
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let segments: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    // A destination may mount the API below a prefix (`/api/v3`).
    match segments.get(segments.len().checked_sub(6)?..)? {
        ["repos", owner, name, "pulls", number, "merge"] => {
            Some((format!("{owner}/{name}"), number.parse().unwrap_or(0)))
        }
        _ => None,
    }
}

/// The coding gateway's merge documents inside `value`: the request itself, or one nested in a job.
fn gateway_merges(value: &mut Value) -> Vec<&mut Map<String, Value>> {
    match value {
        Value::Object(object) => {
            let merges = object
                .get("op")
                .and_then(Value::as_str)
                .is_some_and(|op| op.trim().eq_ignore_ascii_case("pulls_merge"));
            if merges {
                vec![object]
            } else {
                object.values_mut().flat_map(gateway_merges).collect()
            }
        }
        Value::Array(items) => items.iter_mut().flat_map(gateway_merges).collect(),
        _ => Vec::new(),
    }
}

fn number_of(value: Option<&Value>) -> u64 {
    match value {
        Some(Value::Number(number)) => number.as_u64().unwrap_or(0),
        Some(Value::String(text)) => text.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

fn head_of(object: &Map<String, Value>) -> Option<String> {
    object
        .get("sha")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|sha| !sha.is_empty())
        .map(str::to_owned)
}

/// Every head the outgoing request pins a merge to, in order; `None` for a merge it does not pin.
fn pinned_heads(rest: bool, body: Option<Value>) -> Vec<Option<String>> {
    let Some(mut body) = body else {
        return if rest { vec![None] } else { Vec::new() };
    };
    if rest {
        return vec![body.as_object().and_then(head_of)];
    }
    gateway_merges(&mut body)
        .into_iter()
        .map(|merge| head_of(merge))
        .collect()
}

/// Check a request that is about to leave the server, and pin every merge in it to the head that
/// was checked. A request that merges nothing is returned untouched and reads nothing.
///
/// `body` renders what is really sent from the input, so a pin that would be dropped is refused.
#[allow(clippy::too_many_arguments)] // the request, and who sends it
pub(crate) async fn guard_request(
    pool: &PgPool,
    tenant: TenantId,
    sources: &IntegrationSources,
    caller: Uuid,
    method: &str,
    path: &str,
    input: &mut Value,
    body: impl Fn(&Value) -> Option<Value>,
) -> Result<(), ActionError> {
    let rest = rest_merge(method, path);
    let mut heads = Vec::new();
    {
        let targets: Vec<(String, u64, &mut Map<String, Value>)> = match &rest {
            Some((repo, number)) => {
                if input.is_null() {
                    *input = Value::Object(Map::new());
                }
                match input.as_object_mut() {
                    Some(object) => vec![(repo.clone(), *number, object)],
                    None => return Err(unreadable(409, "the merge request is not an object")),
                }
            }
            None => gateway_merges(input)
                .into_iter()
                .map(|object| {
                    let repo = object.get("repo").and_then(Value::as_str);
                    let repo = repo.unwrap_or_default().to_owned();
                    (repo, number_of(object.get("pull_number")), object)
                })
                .collect(),
        };
        for (repo, number, object) in targets {
            let head = head_of(object);
            let merge = Merge {
                repo: &repo,
                number,
                head: head.as_deref(),
            };
            match verdict(pool, tenant, sources, merge, &[caller]).await? {
                Verdict::Unprotected => heads.push(None),
                Verdict::Allowed { head } => {
                    object.insert("sha".to_owned(), Value::String(head.clone()));
                    heads.push(Some(head));
                }
                Verdict::NeedsApproval {
                    target,
                    paths,
                    reason,
                } => return Err(refusal(&target, &paths, reason.as_deref())),
            }
        }
    }
    if heads.iter().all(Option::is_none) {
        return Ok(());
    }
    let sent = pinned_heads(rest.is_some(), body(input));
    let carried = sent.len() == heads.len()
        && heads
            .iter()
            .zip(&sent)
            .all(|(head, sent)| head.is_none() || head == sent);
    if carried {
        Ok(())
    } else {
        Err(unreadable(
            409,
            "this action cannot pin the merge to the commit that was checked (`sha`)",
        ))
    }
}

// ── the matcher ───────────────────────────────────────────────────────────────────────────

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
    use serde_json::json;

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
    fn a_merge_is_recognised_wherever_it_sits() {
        assert_eq!(
            rest_merge("put", "/api/v3/repos/acme/site/pulls/7/merge?x=1"),
            Some(("acme/site".to_owned(), 7))
        );
        assert_eq!(rest_merge("GET", "/repos/acme/site/pulls/7/merge"), None);
        assert_eq!(rest_merge("PUT", "/repos/acme/site/pulls/7"), None);
        assert_eq!(rest_merge("PUT", "/merge"), None);
        let mut job =
            json!({"kind": "github", "params": [{"op": " Pulls_Merge "}, {"op": "pulls_get"}]});
        assert_eq!(gateway_merges(&mut job).len(), 1);
        let mut read = json!({"op": "pulls_get", "repo": "acme/site"});
        assert!(gateway_merges(&mut read).is_empty());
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
