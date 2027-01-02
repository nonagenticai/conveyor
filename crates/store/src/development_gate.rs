#![forbid(unsafe_code)]
//! Who may decide a development project's gates, and what proves its checks (conveyor#4717).
//!
//! A person decides the review, merge and deploy gate. Two recorded choices of the tenant add to
//! that, and nothing else does:
//!
//! * the review and the merge gate can be given to an agent role
//!   ([`crate::approval_policy::agent_setting_for`]). An agent then also needs the recorded checks
//!   of the exact commit the gate judges: [`unproven_checks_tx`], read when it decides and again
//!   when its decision is used, which is the merge. Later steps rely on the recorded merge
//!   ([`crate::approval::counted_at_the_merge_tx`]);
//! * the merge gate can have an earned auto-merge policy (SPEC_V2 §6.4). Its decision is recognised
//!   by the terms its one writer records ([`is_earned_auto_merge`]).
//!
//! Whether an approval counts is read by [`crate::approval::approval_counts_tx`], for these gates
//! and for the closing ones.

use conveyor_domain::TenantId;
use conveyor_domain::development::{ApproverKind, CiVerdict};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::github_channel::GithubCheckRunFact;
use crate::repository::github_repo_slug;

/// The independent review of the delivered work.
pub const REVIEW_GATE: &str = "development_projects.review";
/// The merge of the delivered work.
pub const MERGE_GATE: &str = "development_projects.merge_gate";
/// The deployment of the merged work.
pub const DEPLOY_GATE: &str = "development_projects.deploy_gate";

/// Whether `gate` judges the work of a development project.
pub fn judges_development(gate: &str) -> bool {
    matches!(gate, REVIEW_GATE | MERGE_GATE | DEPLOY_GATE)
}

/// Whether a decision is the tenant's earned auto-merge policy's, by the facts that
/// [`crate::development::auto_approve_tx`] records: a rule's decision on the merge gate whose `via`
/// is that gate's `auto` policy. A decision that somebody sent has the channel it came through,
/// and one under a delegation names it; this one has neither.
pub fn is_earned_auto_merge(gate: &str, decided_by_kind: &str, via: Option<&Value>) -> bool {
    let text = |key: &str| via?.get(key)?.as_str();
    gate == MERGE_GATE
        && decided_by_kind == "rule"
        && text("action") == Some(MERGE_GATE)
        && text("approver_kind") == Some(ApproverKind::Auto.as_str())
        && via
            .is_some_and(|via| via.get("channel").is_none() && via.get("delegation_ref").is_none())
}

/// The check-run conclusions that make a commit's CI verdict `red`.
const FAILING_CHECK_CONCLUSIONS: [&str; 7] = [
    "failure",
    "timed_out",
    "cancelled",
    "startup_failure",
    "action_required",
    "stale",
    "error",
];

/// The check-run conclusions that, with status `completed`, pass a check.
const PASSING_CHECK_CONCLUSIONS: [&str; 3] = ["success", "neutral", "skipped"];

/// Derive a commit's CI verdict from its synced check runs: `Red` when any concluded failing,
/// `Green` when every check is completed with a passing conclusion, `None` while incomplete.
pub fn synced_ci_verdict(runs: &[GithubCheckRunFact]) -> Option<CiVerdict> {
    if runs.is_empty() {
        return None;
    }
    if runs.iter().any(|run| {
        run.conclusion
            .as_deref()
            .is_some_and(|conclusion| FAILING_CHECK_CONCLUSIONS.contains(&conclusion))
    }) {
        return Some(CiVerdict::Red);
    }
    let all_passed = runs.iter().all(|run| {
        run.status == "completed"
            && run
                .conclusion
                .as_deref()
                .is_some_and(|conclusion| PASSING_CHECK_CONCLUSIONS.contains(&conclusion))
    });
    all_passed.then_some(CiVerdict::Green)
}

/// What a commit's check runs say about the checks its repository requires.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RequiredChecks {
    /// Every required check completed with a passing conclusion.
    Green,
    /// These required checks have a run that has not completed.
    Pending(Vec<String>),
    /// These required checks concluded failing.
    Red(Vec<String>),
    /// These required checks have no run on the commit.
    Missing(Vec<String>),
}

/// Judge `(name, status, conclusion)` check runs of ONE commit against the required check names.
///
/// A failing run decides over a missing one, and a missing one over a pending one. A completed run
/// whose conclusion is not a passing one is red.
pub fn required_checks_verdict<'a>(
    required: &[String],
    runs: impl Iterator<Item = (&'a str, &'a str, Option<&'a str>)> + Clone,
) -> RequiredChecks {
    let (mut red, mut missing, mut pending) = (Vec::new(), Vec::new(), Vec::new());
    for name in required {
        let mut own = runs.clone().filter(|run| run.0 == name).peekable();
        if own.peek().is_none() {
            missing.push(name.clone());
            continue;
        }
        let (mut failed, mut incomplete) = (false, false);
        for (_, status, conclusion) in own {
            if status != "completed" {
                incomplete = true;
            } else if !conclusion.is_some_and(|value| PASSING_CHECK_CONCLUSIONS.contains(&value)) {
                failed = true;
            }
        }
        if failed {
            red.push(name.clone());
        } else if incomplete {
            pending.push(name.clone());
        }
    }
    if !red.is_empty() {
        RequiredChecks::Red(red)
    } else if !missing.is_empty() {
        RequiredChecks::Missing(missing)
    } else if !pending.is_empty() {
        RequiredChecks::Pending(pending)
    } else {
        RequiredChecks::Green
    }
}

/// Why these check runs of one commit do not show that all its checks passed, or `None` when they
/// do: every required check, and every other check that ran.
pub fn checks_not_passed(required: &[String], runs: &[GithubCheckRunFact]) -> Option<String> {
    if required.is_empty() {
        return Some("the repository has no required checks configured".to_owned());
    }
    let verdict = required_checks_verdict(
        required,
        runs.iter().map(|run| {
            (
                run.name.as_str(),
                run.status.as_str(),
                run.conclusion.as_deref(),
            )
        }),
    );
    match verdict {
        RequiredChecks::Red(names) => Some(format!("failed: {}", names.join(", "))),
        RequiredChecks::Missing(names) => Some(format!("not run: {}", names.join(", "))),
        RequiredChecks::Pending(names) => Some(format!("still running: {}", names.join(", "))),
        RequiredChecks::Green => match synced_ci_verdict(runs) {
            Some(CiVerdict::Green) => None,
            Some(CiVerdict::Red) => Some("a check outside the required ones failed".to_owned()),
            None => Some("a check outside the required ones has not completed".to_owned()),
        },
    }
}

/// Why the record does not show that all checks passed on the commit this development gate judges,
/// or `None` when it does.
///
/// The gate's `meta.head_sha`, the recorded CI run and the synced head of the recorded pull request
/// have to be the same commit, and the synced checks of that commit have to have passed
/// ([`checks_not_passed`]). Everything is read from the record; the caller supplies nothing.
pub async fn unproven_checks_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    #[derive(sqlx::FromRow)]
    struct Judged {
        head_sha: Option<String>,
        repo: String,
        ci: Option<Value>,
        pull_request: Option<Value>,
    }
    let why = |text: &str| Ok(Some(text.to_owned()));
    let judged: Option<Judged> = sqlx::query_as(
        "SELECT a.meta ->> 'head_sha' AS head_sha, p.repo,
                (SELECT s.evidence FROM development_step s
                  WHERE s.tenant_id = p.tenant_id AND s.development_project_id = p.id
                    AND s.step = 'ci') AS ci,
                (SELECT s.evidence FROM development_step s
                  WHERE s.tenant_id = p.tenant_id AND s.development_project_id = p.id
                    AND s.step = 'pull_request') AS pull_request
           FROM approval a
           JOIN development_project p
             ON p.tenant_id = a.tenant_id AND p.project_id = a.project_id
            AND p.id::text = a.meta ->> 'development_project_id'
          WHERE a.tenant_id = $1 AND a.id = $2 AND a.kind = 'development'",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(judged) = judged else {
        return why("the gate names no development project of its own project");
    };
    let Some(head) = judged.head_sha.filter(|sha| !sha.trim().is_empty()) else {
        return why("the gate names no commit");
    };
    let text = |evidence: &Option<Value>, key: &str| -> Option<String> {
        Some(evidence.as_ref()?.get(key)?.as_str()?.to_owned())
    };
    if text(&judged.ci, "verdict").as_deref() != Some(CiVerdict::Green.as_str())
        || !text(&judged.ci, "sha").is_some_and(|sha| sha.eq_ignore_ascii_case(&head))
    {
        return why("no green CI run is recorded on the commit the gate judges");
    }
    let Some(number) = judged
        .pull_request
        .as_ref()
        .and_then(|evidence| evidence.get("number")?.as_i64())
    else {
        return why("no pull request is recorded");
    };
    let Some(repository_id) = registered_repository_tx(&mut *conn, tenant, &judged.repo).await?
    else {
        return why("the repository is not registered, so its checks are not on the record");
    };
    let pull =
        crate::github_channel::pull_request_by_number_tx(&mut *conn, tenant, repository_id, number)
            .await?;
    let Some(pull) = pull else {
        return why("the pull request has not been read from GitHub");
    };
    if !pull.head_sha.eq_ignore_ascii_case(&head) {
        return why("the pull request has another head than the commit the gate judges");
    }
    let required: Vec<String> = crate::development::gate_set_tx(&mut *conn, tenant, repository_id)
        .await?
        .and_then(|row| serde_json::from_value(row.required_checks).ok())
        .unwrap_or_default();
    let runs = crate::github_channel::check_runs_for_sha_tx(
        &mut *conn,
        tenant,
        repository_id,
        &pull.head_sha,
    )
    .await?;
    Ok(checks_not_passed(&required, &runs))
}

/// The tenant's registered repository that `repo` (a slug or a URL) names.
async fn registered_repository_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repo: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    let Some(wanted) = github_repo_slug(repo) else {
        return Ok(None);
    };
    let repositories: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT id, url FROM repository WHERE tenant_id = $1 ORDER BY url, id")
            .bind(tenant.as_uuid())
            .fetch_all(&mut *conn)
            .await?;
    Ok(repositories
        .into_iter()
        .find(|(_, url)| {
            github_repo_slug(url).is_some_and(|slug| slug.eq_ignore_ascii_case(&wanted))
        })
        .map(|(id, _)| id))
}
