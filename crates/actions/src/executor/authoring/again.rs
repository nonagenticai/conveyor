//! The second time: what an earlier run was told, and how its change is taken back.
//!
//! A run that follows a rejected change or a red check gets that finding as data and works on the
//! branch as it is. An undo is a run of its own (`inputs.delivery.undo`): it puts the files the
//! agent changed back as they were at the last accepted commit, as one new commit on top. The
//! branch's history stays, and work by anybody else is never taken back.

use std::collections::BTreeSet;

use super::*;
use crate::executor::rework::{self, MAX_REWORKS, REVIEW_REJECTED, REWORK_EXHAUSTED};

/// How many failed checks are read, and how much of a reviewer's note.
const MAX_CHECKS: usize = 3;
const MAX_NOTE_CHARS: usize = 4_000;

/// What the run before this one was told, and what it had pushed.
pub(super) struct Earlier {
    pub(super) findings: Value,
    pub(super) push: Value,
}

/// The finding this run has to settle; refused when the package was reworked too often.
pub(super) async fn earlier(
    ctx: &Delivery<'_>,
    steps: &BTreeMap<i32, RunStepRow>,
) -> Result<Option<Earlier>, Stop> {
    let read = |record: &Value| Earlier {
        findings: record["findings"].clone(),
        push: record["push"].clone(),
    };
    if let Some(output) = succeeded_output(steps, LEAD_EARLIER) {
        return Ok(Some(read(output)));
    }
    let ended = rework::findings(ctx.pool, ctx.tenant, ctx.card_id, ctx.run_id)
        .await
        .map_err(db)?;
    let Some(last) = ended.first() else {
        return Ok(None);
    };
    if rework::count_for(&ended, Some(ctx.spec_version)) > MAX_REWORKS {
        let detail = format!(
            "the change was sent back after {MAX_REWORKS} reworks; change the work package, or \
             undo the change, before the agent writes again"
        );
        return Err(refuse(ctx, None, REWORK_EXHAUSTED, &detail).await);
    }
    let input = json!({"run_id": last.id.to_string()});
    start_step(
        ctx,
        LEAD_EARLIER,
        "delivery.earlier_finding",
        &input,
        Vec::new(),
    )
    .await?;
    let findings = if last.error_class == REVIEW_REJECTED {
        json!({"rejected_by_reviewer": notes(ctx, last.id).await?})
    } else {
        let commit = last.push.get("commit").and_then(Value::as_str);
        json!({"failed_checks": red_checks(ctx, commit.unwrap_or_default()).await?})
    };
    let record = json!({"run_id": last.id.to_string(), "findings": findings, "push": last.push});
    finish_step(ctx, LEAD_EARLIER, "succeeded", &record).await?;
    Ok(Some(read(&record)))
}

/// What the people or agents who rejected the run's gates wrote.
async fn notes(ctx: &Delivery<'_>, run_id: Uuid) -> Result<Vec<String>, Stop> {
    let mut tx = store::begin_scoped(ctx.pool, ctx.tenant)
        .await
        .map_err(db)?;
    let rejected: Vec<Uuid> = store::approval::list_approvals_tx(
        &mut tx,
        ctx.tenant,
        Some("rejected"),
        Some(run_id),
        None,
        None,
        None,
        None,
        50,
    )
    .await
    .map_err(db)?
    .into_iter()
    .map(|record| record.approval.id)
    .collect();
    let decisions =
        store::approval::list_decisions_for_approvals_tx(&mut tx, ctx.tenant, &rejected)
            .await
            .map_err(db)?;
    tx.commit().await.map_err(db)?;
    let notes: Vec<String> = decisions
        .iter()
        .filter(|decision| decision.decision == "reject")
        .map(|decision| clip(decision.note.trim(), MAX_NOTE_CHARS))
        .filter(|note| !note.is_empty())
        .collect();
    Ok(if notes.is_empty() {
        vec!["The reviewer rejected the change without saying why.".to_owned()]
    } else {
        notes
    })
}

/// The checks that failed on `commit`, each with what its log says. A log that cannot be read
/// does not stop the rework; the agent then has the check's name.
async fn red_checks(ctx: &Delivery<'_>, commit: &str) -> Result<Vec<Value>, Stop> {
    let mut tx = store::begin_scoped(ctx.pool, ctx.tenant)
        .await
        .map_err(db)?;
    let runs = store::github_channel::list_check_runs_tx(&mut tx, ctx.tenant, ctx.repository.id)
        .await
        .map_err(db)?;
    tx.commit().await.map_err(db)?;
    let red = runs.into_iter().filter(|run| {
        run.head_sha.eq_ignore_ascii_case(commit)
            && synced_ci_verdict(std::slice::from_ref(run)) == Some(CiVerdict::Red)
    });
    let mut checks = Vec::new();
    for run in red.take(MAX_CHECKS) {
        let log = check_log(ctx, &run)
            .await
            .unwrap_or_else(|| "the log could not be read".to_owned());
        checks.push(json!({"check": clip(&run.name, 200), "log": log}));
    }
    Ok(checks)
}

async fn check_log(ctx: &Delivery<'_>, run: &GithubCheckRunFact) -> Option<String> {
    let action = "github.actions_runs_logs";
    let id: u64 = ci_run_id(ctx, run.github_id).await.ok()?.parse().ok()?;
    let input = json!({"op": "actions_runs_logs", "repo": ctx.repo, "run_id": id});
    let request_id = format!("delivery:{}:{LEAD_EARLIER}:{action}:{id}", ctx.run_id);
    let body = match call_action(ctx, action, input, None, &request_id).await {
        Ok(body) => body,
        Err(error) => {
            tracing::warn!(run = %ctx.run_id, code = error.code, "read the log of a red check");
            return None;
        }
    };
    let content = body.get("content").and_then(Value::as_str)?;
    let archive = base64::engine::general_purpose::STANDARD
        .decode(content)
        .ok()?;
    log::failure(&archive, &run.name)
}

/// Which commit to go back to and which files that concerns.
#[derive(Debug, PartialEq, Eq)]
struct Plan {
    head: String,
    target: String,
    paths: BTreeSet<String>,
    /// The paths that the branch does not have now.
    absent: BTreeSet<String>,
}

/// Walk back from the head over the agent's own commits to one that was accepted, that is an
/// undo, or that is not the agent's. `None` when the head is such a commit.
fn plan(head: &str, lane: &str, pushes: &[Value], accepted: &[String]) -> Option<Plan> {
    let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    let text = |push: &Value, key: &str| push.get(key).and_then(Value::as_str).map(str::to_owned);
    let is = |push: &Value, key: &str| push.get(key).and_then(Value::as_bool) == Some(true);
    let mut plan = Plan {
        head: head.to_owned(),
        target: head.to_owned(),
        paths: BTreeSet::new(),
        absent: BTreeSet::new(),
    };
    for _ in 0..pushes.len() {
        if accepted.iter().any(|sha| same(sha, &plan.target)) {
            break;
        }
        let own = pushes.iter().find(|push| {
            text(push, "branch").as_deref() == Some(lane)
                && text(push, "commit").is_some_and(|sha| same(&sha, &plan.target))
                && !is(push, "answered")
        });
        let Some(own) = own.filter(|push| !is(push, "undo")) else {
            break;
        };
        let removed = strings(own, "removed");
        // The newest commit comes first, so it says whether the file is there now.
        for path in strings(own, "paths") {
            if !plan.paths.contains(&path) {
                if removed.contains(&path) {
                    plan.absent.insert(path.clone());
                }
                plan.paths.insert(path);
            }
        }
        plan.target = text(own, "base_commit")?;
    }
    (!same(&plan.target, head)).then_some(plan)
}

/// Put the branch's files back as they were at the last accepted commit, by a new commit.
pub(in crate::executor::delivery) async fn undo(
    ctx: &Delivery<'_>,
    anatomy: &ReleaseAnatomy,
    agent_id: Option<Uuid>,
    steps: &BTreeMap<i32, RunStepRow>,
) -> Result<(), Stop> {
    const REFUSED: &str = "delivery_undo_refused";
    if !requested(anatomy) {
        let detail = "the release does not let the agent write, so it cannot undo either";
        return Err(refuse(ctx, None, REFUSED, detail).await);
    }
    allowed(ctx, anatomy, agent_id).await?;
    if succeeded_output(steps, STEP_PUSH).is_some() {
        return Ok(close_left_workspaces(ctx.pool, ctx.tenant, ctx.app_key, ctx.run_id).await?);
    }
    require_guarded_push(ctx).await?;
    // Kept, so a dispatch that lost the answer of the push does not plan again from the new head.
    let plan = match succeeded_output(steps, LEAD_UNDO) {
        Some(output) => Plan {
            head: output["head"].as_str().unwrap_or_default().to_owned(),
            target: output["target"].as_str().unwrap_or_default().to_owned(),
            paths: strings(output, "paths").into_iter().collect(),
            absent: strings(output, "absent").into_iter().collect(),
        },
        None => {
            let input = json!({"branch": ctx.lane});
            start_step(ctx, LEAD_UNDO, "delivery.undo_plan", &input, Vec::new()).await?;
            let head = lane_head(ctx, LEAD_UNDO).await?;
            let mut tx = store::begin_scoped(ctx.pool, ctx.tenant)
                .await
                .map_err(db)?;
            let (pushes, accepted) = (
                store::delivery_rework::pushes_tx(&mut tx, ctx.tenant, ctx.card_id, STEP_PUSH)
                    .await
                    .map_err(db)?,
                store::delivery_rework::accepted_heads_tx(
                    &mut tx,
                    ctx.tenant,
                    ctx.card_id,
                    REVIEW_GATE,
                )
                .await
                .map_err(db)?,
            );
            tx.commit().await.map_err(db)?;
            let Some(plan) = plan(&head, &ctx.lane, &pushes, &accepted) else {
                let detail = format!(
                    "{} is at {head}, which is accepted, already undone, or not the agent's; \
                     there is nothing to undo",
                    ctx.lane
                );
                return Err(refuse(ctx, Some(LEAD_UNDO), REFUSED, &detail).await);
            };
            let record = json!({
                "head": plan.head,
                "target": plan.target,
                "paths": plan.paths,
                "absent": plan.absent,
            });
            finish_step(ctx, LEAD_UNDO, "succeeded", &record).await?;
            plan
        }
    };
    let workspace = open_workspace(ctx, 0, &plan.target, steps).await?;
    let at = STEP_PUSH;
    let input = json!({"branch": ctx.lane, "base_commit": plan.head});
    start_step(
        ctx,
        at,
        "github.commits_create_file_changes",
        &input,
        Vec::new(),
    )
    .await?;
    if !workspace.base_commit.eq_ignore_ascii_case(&plan.target) {
        let detail = format!(
            "the coding service opened {} and not {}",
            workspace.base_commit, plan.target
        );
        return Err(refuse(ctx, Some(at), REFUSED, &detail).await);
    }
    let (mut written, mut removed) = (Vec::new(), Vec::new());
    for path in &plan.paths {
        let input = json!({"id": workspace.id, "prefix": path});
        let tree = step_action(ctx, at, "coding_workspaces.tree", input, None).await?;
        let there = tree_entries(&tree)
            .into_iter()
            .flatten()
            .any(|entry| entry.get("path").and_then(Value::as_str) == Some(path));
        if there {
            written.push(path.clone());
        } else if !plan.absent.contains(path) {
            removed.push(path.clone());
        }
    }
    let changes = Changes {
        written,
        removed,
        ..Changes::default()
    };
    if changes.paths().is_empty() {
        let detail = format!("the files are already as they were at {}", plan.target);
        return Err(refuse(ctx, Some(at), REFUSED, &detail).await);
    }
    let files = read_files(ctx, at, &workspace, &changes).await?;
    let what = format!("Undo of the change of work package {}", ctx.card_id);
    let message = format!(
        "{}\n\nPuts the files back as they were at {}.",
        what, plan.target
    );
    let commit = commit_once(ctx, at, &plan.head, &files, &message).await?;
    let record = json!({
        "commit": commit,
        "base_commit": plan.head,
        "branch": ctx.lane,
        "paths": changes.paths(),
        "removed": changes.removed,
        "undo": true,
        "undone_to": plan.target,
    });
    finish_step(ctx, at, "succeeded", &record).await?;
    Ok(close_left_workspaces(ctx.pool, ctx.tenant, ctx.app_key, ctx.run_id).await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push(commit: &str, base: &str, paths: &[&str], removed: &[&str]) -> Value {
        json!({"commit": commit, "base_commit": base, "branch": "wp/A-1", "paths": paths,
               "removed": removed})
    }

    #[test]
    fn an_undo_goes_back_over_the_agents_own_commits_only() {
        let undo = {
            let mut undo = push("d", "c", &["x"], &[]);
            undo["undo"] = json!(true);
            undo
        };
        let answered = {
            let mut answered = push("c", "c", &[], &[]);
            answered["answered"] = json!(true);
            answered
        };
        let pushes = [
            undo,
            answered,
            push("c", "b", &["x", "y"], &["y"]),
            push("b", "a", &["y", "z"], &[]),
        ];
        let go = |head: &str, accepted: &[&str]| {
            let accepted: Vec<String> = accepted.iter().map(|sha| (*sha).to_owned()).collect();
            plan(head, "wp/A-1", &pushes, &accepted)
        };
        let back = go("c", &[]).expect("a plan");
        assert_eq!(back.target, "a");
        assert_eq!(back.paths.iter().collect::<Vec<_>>(), ["x", "y", "z"]);
        assert_eq!(back.absent.iter().collect::<Vec<_>>(), ["y"]);
        assert_eq!(go("c", &["B"]).expect("a plan").target, "b");
        assert_eq!(go("c", &["c"]), None, "accepted");
        assert_eq!(go("d", &[]), None, "already undone");
        assert_eq!(go("f", &[]), None, "somebody else's");
        assert_eq!(plan("c", "wp/A-2", &pushes, &[]), None, "another branch");
    }
}
