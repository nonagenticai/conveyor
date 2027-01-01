//! The engine's tranche exit gate (conveyor#4597).
//!
//! A `continue` or `close` review ends a tranche only when the stored record says so: every member
//! project is done, and everything the tranche depends on is finished. Tranches close side by side
//! (owner ruling 2026-12-31), so a tranche number is never read as a dependency. Nothing the caller
//! sends is evidence: the review names a commit and the standing declarations it relied on, and both
//! are only compared with the record. A fact the record does not hold is named and refuses.
//!
//! [`project_fully_done_tx`] says when a project counts as finished for the work that waits on it.
//! The start of a project (`crates/actions/src/programme.rs`), the unattended driver
//! (`apps/server/src/tranche_driver.rs`) and the end of a tranche ask this one function.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::project_meta::REOPENED_AT;
use conveyor_domain::spine::{PlanError, evidence_present};
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::card::open_p0_rework_packages_tx;
use crate::closure_review::closure_reviews_gap;
use crate::document::{DocumentStoreError, published_bodies_with_published_at_tx};
use crate::github_channel::merge_reached_branch_tx;
use crate::spine::{
    BENEFIT_COLUMNS, BenefitRecord, PlanStoreError, RegisterRecord, StandingDeclarationRecord,
    TrancheRecord, WbsRecord, active_standing_declaration_tx, benefit_baseline_complete,
    get_transition_tx, list_register_tx, list_wbs_tx, tranche_gate_floor_tx,
};

/// The marker of a verdict this gate wrote into a review's evidence.
pub const EXIT_GATE_SCHEMA: &str = "tranche-exit-gate/v1";

/// The register kinds a finished project must have kept (`close_gate.bpmn`).
const EXIT_REGISTER_KINDS: [&str; 4] = ["risk", "issue", "assumption", "dependency"];

/// The commit a review is judged at, read from the synced merge facts.
#[derive(sqlx::FromRow)]
struct ExitSnapshot {
    sha: String,
    repository_id: Uuid,
    pull_number: i64,
    base_ref: String,
    default_branch: String,
    merged_at: DateTime<Utc>,
    /// The title of the merged pull request, when it was synced.
    title: Option<String>,
    /// Whether the tranche is judged for a request, and not for the record of a review.
    #[sqlx(default)]
    for_request: bool,
}

/// A project the gate judges: a member of the tranche, or something the tranche depends on.
#[derive(sqlx::FromRow)]
struct ExitProject {
    id: Uuid,
    key: String,
    status: String,
    meta: Value,
}

/// A refusal of the exit gate.
pub(crate) fn exit_refused(detail: impl Into<String>) -> PlanStoreError {
    PlanStoreError::Illegal(PlanError::TrancheExitGateRefused {
        detail: detail.into(),
    })
}

/// Judge whether a tranche may end, on stored facts only.
///
/// The review names the commit it judged (`evidence.snapshot_sha`) and the version of every
/// standing declaration of a member (`evidence.standing_declarations`). Every member project must
/// be closed, or be declared standing and pass on its delivered work packages, and every
/// prerequisite outside the tranche must be finished.
///
/// The returned verdict is what the review stores under `evidence.exit_gate`.
pub async fn tranche_exit_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche: &TrancheRecord,
    floor: Option<DateTime<Utc>>,
    evidence: &Value,
) -> Result<Value, PlanStoreError> {
    judge_tranche_tx(&mut *conn, tenant, tranche, floor, evidence, false).await
}

/// Judge whether the end of a tranche may be requested: the same gate at the same commit, and no
/// accepted package of a standing project may have been merged after that commit.
///
/// The second rule holds for a request only. Work that is finished between the request and the
/// review does not void the approval.
pub async fn tranche_request_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche: &TrancheRecord,
    evidence: &Value,
) -> Result<(), PlanStoreError> {
    let floor = tranche_gate_floor_tx(&mut *conn, tenant, tranche.id).await?;
    judge_tranche_tx(&mut *conn, tenant, tranche, floor, evidence, true)
        .await
        .map(|_verdict| ())
}

async fn judge_tranche_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche: &TrancheRecord,
    floor: Option<DateTime<Utc>>,
    evidence: &Value,
    for_request: bool,
) -> Result<Value, PlanStoreError> {
    let sha = evidence
        .get("snapshot_sha")
        .and_then(Value::as_str)
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| exit_refused("the review names no snapshot commit"))?;
    let mut snapshot =
        exit_snapshot_tx(&mut *conn, tenant, tranche.programme_id, &sha, floor).await?;
    snapshot.for_request = for_request;
    // Share-locked, so a member cannot reopen between this read and the review's commit.
    let members: Vec<ExitProject> = sqlx::query_as(
        "SELECT id, key, status, meta FROM project
          WHERE tenant_id = $1 AND programme_id = $2
            AND (tranche_id = $3
                 OR (tranche_id IS NULL AND meta->>'tranche' = $4::int::text))
          ORDER BY key, id
            FOR SHARE",
    )
    .bind(tenant.as_uuid())
    .bind(tranche.programme_id)
    .bind(tranche.id)
    .bind(tranche.number)
    .fetch_all(&mut *conn)
    .await?;
    if members.is_empty() {
        return Err(exit_refused(format!(
            "tranche {} has no member project, so nothing proves it is done",
            tranche.number
        )));
    }
    let mut problems = Vec::new();
    let mut facts = Vec::new();
    let mut pins = standing_pins(evidence)?;
    for member in &members {
        let declaration = active_standing_declaration_tx(&mut *conn, tenant, member.id).await?;
        let (found, fact) = match &declaration {
            None => closed_member_tx(&mut *conn, tenant, member, &snapshot).await?,
            Some(declaration) => {
                let mut found = Vec::new();
                if pins.remove(&declaration.id) != Some(declaration.version) {
                    found.push(format!(
                        "the review does not name standing declaration {} at its current version {}",
                        declaration.id, declaration.version
                    ));
                }
                let (more, fact) =
                    standing_member_tx(&mut *conn, tenant, member, declaration, &snapshot).await?;
                found.extend(more);
                (found, fact)
            }
        };
        if !found.is_empty() {
            problems.push(format!("{}: {}", member.key, found.join("; ")));
        }
        facts.push(fact);
    }
    for (declaration, version) in pins {
        problems.push(format!(
            "standing declaration {declaration} at version {version} is not in force for a member \
             of this tranche"
        ));
    }
    // Every reason at once, so whoever corrects the record does not meet them one by one.
    let open = open_dependencies_tx(&mut *conn, tenant, tranche, &snapshot).await?;
    if !problems.is_empty() {
        problems.extend(open.map(|open| {
            format!(
                "tranche {} depends on unfinished work: {open}",
                tranche.number
            )
        }));
        return Err(exit_refused(problems.join(" | ")));
    }
    if let Some(detail) = open {
        return Err(PlanStoreError::Illegal(PlanError::TrancheDependencyOpen {
            number: tranche.number,
            detail,
        }));
    }
    Ok(serde_json::json!({
        "schema": EXIT_GATE_SCHEMA,
        "snapshot": {
            "sha": snapshot.sha,
            "repository_id": snapshot.repository_id,
            "pull_number": snapshot.pull_number,
            "merged_at": snapshot.merged_at,
        },
        "members": facts,
    }))
}

/// Resolve the judged commit to a merge into the default branch of one of the programme's
/// repositories, at or after the start of the review round.
///
/// The synced merge facts are the only stored evidence that a commit is on the default branch, so a
/// commit without one is unknown and refused. The tip of the branch is not required.
async fn exit_snapshot_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
    sha: &str,
    floor: Option<DateTime<Utc>>,
) -> Result<ExitSnapshot, PlanStoreError> {
    let snapshot = merge_at_tx(&mut *conn, tenant, programme_id, sha).await?;
    let snapshot = snapshot.ok_or_else(|| {
        exit_refused(format!(
            "whether snapshot commit {sha} is on the default branch is unknown: no repository of \
             this programme has a synced merge at it"
        ))
    })?;
    if snapshot.base_ref != snapshot.default_branch {
        return Err(exit_refused(format!(
            "snapshot commit {sha} was merged into {:?}, not into the default branch {:?}",
            snapshot.base_ref, snapshot.default_branch
        )));
    }
    if let Some(floor) = floor
        && snapshot.merged_at < floor
    {
        return Err(exit_refused(format!(
            "snapshot commit {sha} was merged at {}, before this review round began at {}",
            snapshot.merged_at.to_rfc3339(),
            floor.to_rfc3339()
        )));
    }
    Ok(snapshot)
}

/// The synced merge that made commit `sha` in one of the programme's repositories.
async fn merge_at_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
    sha: &str,
) -> Result<Option<ExitSnapshot>, PlanStoreError> {
    Ok(sqlx::query_as(
        "SELECT m.merge_sha AS sha, m.repository_id, m.pull_number, m.base_ref,
                r.default_branch, m.merged_at, pull.title
           FROM github_merge_fact m
           JOIN repository r ON r.tenant_id = m.tenant_id AND r.id = m.repository_id
           LEFT JOIN github_pull_request_fact pull
             ON pull.tenant_id = m.tenant_id AND pull.repository_id = m.repository_id
            AND pull.number = m.pull_number
          WHERE m.tenant_id = $1 AND m.merge_sha = $2
            AND EXISTS (
                SELECT 1 FROM project_repository pr
                  JOIN project p ON p.tenant_id = pr.tenant_id AND p.id = pr.project_id
                 WHERE pr.tenant_id = m.tenant_id AND pr.repository_id = m.repository_id
                   AND p.programme_id = $3)
          ORDER BY (m.base_ref = r.default_branch) DESC, m.merged_at, m.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(sha)
    .bind(programme_id)
    .fetch_optional(&mut *conn)
    .await?)
}

/// One readable line about the commit a tranche review is judged at, for whoever decides it.
pub async fn describe_snapshot_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche: &TrancheRecord,
    sha: &str,
) -> Result<String, PlanStoreError> {
    let short: String = sha.chars().take(10).collect();
    let Some(merge) = merge_at_tx(&mut *conn, tenant, tranche.programme_id, sha).await? else {
        return Ok(format!(
            "Judged at commit {short}, which the record does not hold as merged; the review will \
             be refused until it does."
        ));
    };
    let title = merge
        .title
        .map(|title| format!(" {title:?}"))
        .unwrap_or_default();
    Ok(format!(
        "Judged at commit {short}, merged into {} on {} by pull request #{}{title}.",
        merge.base_ref,
        merge.merged_at.format("%Y-%m-%d %H:%M UTC"),
        merge.pull_number
    ))
}

/// The declaration versions the review names: `evidence.standing_declarations`, an array of
/// `{declaration_id, version}`. An entry of any other shape refuses the review.
fn standing_pins(evidence: &Value) -> Result<BTreeMap<Uuid, i64>, PlanStoreError> {
    let malformed = || {
        exit_refused("evidence.standing_declarations is not a list of {declaration_id, version}")
    };
    let mut pins = BTreeMap::new();
    match evidence.get("standing_declarations") {
        None | Some(Value::Null) => {}
        Some(Value::Array(rows)) => {
            for row in rows {
                let id = row
                    .get("declaration_id")
                    .and_then(Value::as_str)
                    .and_then(|raw| Uuid::parse_str(raw).ok())
                    .ok_or_else(malformed)?;
                let version = row
                    .get("version")
                    .and_then(Value::as_i64)
                    .ok_or_else(malformed)?;
                if pins.insert(id, version).is_some() {
                    return Err(malformed());
                }
            }
        }
        Some(_) => return Err(malformed()),
    }
    Ok(pins)
}

/// Judge a member that must be closed: its status and the closure gate of its current lifecycle.
///
/// This reads the closure; it does not judge whether the project was allowed to close
/// (conveyor#4725 owns that).
async fn closed_member_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    member: &ExitProject,
    snapshot: &ExitSnapshot,
) -> Result<(Vec<String>, Value), PlanStoreError> {
    let mut problems = Vec::new();
    if member.status != "closed" {
        problems.push(format!("the project is {}, not closed", member.status));
    }
    let reopened_at = match member.meta.get(REOPENED_AT) {
        None | Some(Value::Null) => None,
        Some(raw) => {
            let parsed = raw
                .as_str()
                .and_then(|raw| DateTime::parse_from_rfc3339(raw).ok())
                .map(|at| at.with_timezone(&Utc));
            if parsed.is_none() {
                problems.push(format!(
                    "when it was reopened is unknown: {REOPENED_AT} is {raw}"
                ));
            }
            parsed
        }
    };
    let gate: Option<(Uuid, String, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT a.id, a.status,
                (SELECT max(d.created_at) FROM approval_decision d
                  WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id
                    AND d.decision = 'approve')
           FROM approval a
          WHERE a.tenant_id = $1 AND a.project_id = $2 AND a.gate = 'closure'
            AND ($3::timestamptz IS NULL OR a.created_at > $3)
          ORDER BY a.created_at DESC, a.id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(member.id)
    .bind(reopened_at)
    .fetch_optional(&mut *conn)
    .await?;
    let mut decided = None;
    match &gate {
        None => problems.push("the record holds no closure gate for it".to_owned()),
        Some((id, status, _)) if status != "approved" => {
            problems.push(format!("its closure gate {id} is {status}"));
        }
        Some((id, _, None)) => {
            problems.push(format!("its closure gate {id} has no approving decision"));
        }
        Some((id, _, Some(at))) => {
            decided = Some(*at);
            if *at > snapshot.merged_at {
                problems.push(format!(
                    "its closure gate {id} was decided at {}, after the judged commit",
                    at.to_rfc3339()
                ));
            }
        }
    }
    problems.extend(open_p0_tx(&mut *conn, tenant, &member.key).await?);
    let fact = serde_json::json!({
        "project_id": member.id,
        "key": member.key,
        "judged_by": "closure",
        "closure_gate_id": gate.map(|(id, _, _)| id),
        "closure_decided_at": decided,
    });
    Ok((problems, fact))
}

/// Judge a declared standing member on what the record stores about it.
async fn standing_member_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    member: &ExitProject,
    declaration: &StandingDeclarationRecord,
    snapshot: &ExitSnapshot,
) -> Result<(Vec<String>, Value), PlanStoreError> {
    let (mut problems, delivered) =
        standing_packages_tx(&mut *conn, tenant, member, declaration, snapshot).await?;
    let registers = list_register_tx(&mut *conn, tenant, member.id, None).await?;
    let missing: Vec<&str> = EXIT_REGISTER_KINDS
        .into_iter()
        .filter(|kind| {
            !registers
                .iter()
                .any(|row| row.kind == *kind && register_row_is_kept(row))
        })
        .collect();
    if !missing.is_empty() {
        problems.push(format!(
            "no register entry with text, other than archived ones, of kind {}",
            missing.join(", ")
        ));
    }
    problems.extend(open_p0_tx(&mut *conn, tenant, &member.key).await?);
    problems.extend(unmeasured_benefits_tx(&mut *conn, tenant, member.id, snapshot).await?);
    let receipt = project_receipt_tx(&mut *conn, tenant, member.id, &snapshot.sha).await?;
    problems.extend(receipt.refusal(&member.key));
    let fact = serde_json::json!({
        "project_id": member.id,
        "key": member.key,
        "judged_by": "standing_declaration",
        "declaration_id": declaration.id,
        "declaration_version": declaration.version,
        "delivered_packages": delivered,
        "ongoing_nodes": declaration.ongoing_nodes,
    });
    Ok((problems, fact))
}

/// The open P0 work of a project: findings in the ledger without a valid waiver, and open rework
/// packages. It refuses the exit for every member project and every prerequisite project.
async fn open_p0_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project: &str,
) -> Result<Option<String>, PlanStoreError> {
    let mut open: Vec<String> = conveyor_domain::findings::open_p0_findings(project, Utc::now())
        .into_iter()
        .map(|finding| finding.id)
        .collect();
    open.extend(open_p0_rework_packages_tx(&mut *conn, tenant, project).await?);
    Ok((!open.is_empty()).then(|| format!("open P0 work: {}", open.join(", "))))
}

/// What the record says about a project's receipt at the judged commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectReceipt {
    /// The record stores no receipt for the project.
    NotStored,
    /// The stored receipt was made at another commit than the judged one.
    Outdated {
        /// The commit the receipt was made at.
        receipt_sha: String,
        /// The commit the review is judged at.
        judged_sha: String,
    },
    /// The stored receipt is for the judged commit and is not green.
    Red,
    /// The stored receipt is for the judged commit and is green.
    Green,
}

impl ProjectReceipt {
    /// Why this receipt refuses the exit, naming the project; `None` only when it is green.
    pub fn refusal(&self, project: &str) -> Option<String> {
        match self {
            Self::NotStored => Some(format!("receipt not stored for project {project}")),
            Self::Outdated {
                receipt_sha,
                judged_sha,
            } => Some(format!(
                "receipt of project {project} is outdated: it was made at {receipt_sha}, not at \
                 the judged commit {judged_sha}"
            )),
            Self::Red => Some(format!("receipt of project {project} is red")),
            Self::Green => None,
        }
    }
}

/// Read a project's receipt at the judged commit.
///
/// The receipt (`docs/evidence/rework/<KEY>.json`) is a repository file and no table holds its
/// verdict or its commit, so the answer is always [`ProjectReceipt::NotStored`] and no standing
/// project passes the whole gate yet. This is the one place that will read the stored fact. It
/// never reads the file or anything the caller sends.
async fn project_receipt_tx(
    _conn: &mut PgConnection,
    _tenant: TenantId,
    _project_id: Uuid,
    _judged_sha: &str,
) -> Result<ProjectReceipt, PlanStoreError> {
    Ok(ProjectReceipt::NotStored)
}

/// The work a declared standing project must have finished: at least one work package proven
/// delivered, and every package not declared ongoing accepted.
///
/// Returns what is wrong and the delivered packages. A cancelled package is not accepted.
async fn standing_packages_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project: &ExitProject,
    declaration: &StandingDeclarationRecord,
    snapshot: &ExitSnapshot,
) -> Result<(Vec<String>, Vec<Uuid>), PlanStoreError> {
    let mut problems = Vec::new();
    if project.status != "active" {
        problems.push(format!(
            "it is declared standing but the project is {}; retire the declaration",
            project.status
        ));
    }
    let ongoing = ongoing_ids(&declaration.ongoing_nodes);
    let packages: Vec<WbsRecord> = list_wbs_tx(&mut *conn, tenant, project.id)
        .await?
        .into_iter()
        .filter(|node| node.kind == "work_package")
        .collect();
    let mut delivered = Vec::new();
    for package in &packages {
        if package.status == "accepted" {
            if package_delivered_tx(&mut *conn, tenant, package, snapshot).await? {
                delivered.push(package.id);
            } else if snapshot.for_request
                && merged_later_tx(&mut *conn, tenant, package, snapshot).await?
            {
                problems.push(format!(
                    "work package {:?} ({}) was merged after the judged commit",
                    package.title, package.id
                ));
            }
        } else if !ongoing.contains(&package.id) {
            problems.push(format!(
                "work package {:?} ({}) is {} and not declared ongoing",
                package.title, package.id, package.status
            ));
        }
    }
    if delivered.is_empty() {
        problems.push(
            "no accepted work package is proven delivered to the default branch at the judged \
             commit"
                .to_owned(),
        );
    }
    Ok((problems, delivered))
}

/// The ids a declaration names as ongoing. An unreadable entry names nothing, so its package
/// blocks.
fn ongoing_ids(nodes: &Value) -> Vec<Uuid> {
    nodes
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|node| node.get("id").and_then(Value::as_str))
        .filter_map(|raw| Uuid::parse_str(raw).ok())
        .collect()
}

/// Whether an accepted package's own evidence and the synced merges prove it was in the default
/// branch at the judged commit.
async fn package_delivered_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    package: &WbsRecord,
    snapshot: &ExitSnapshot,
) -> Result<bool, PlanStoreError> {
    let Some(merge_sha) = accepted_merge_sha(package) else {
        return Ok(false);
    };
    Ok(merge_reached_branch_tx(
        &mut *conn,
        tenant,
        snapshot.repository_id,
        &merge_sha,
        &snapshot.default_branch,
        snapshot.merged_at,
    )
    .await?)
}

/// Whether an accepted package names a merge that the record dates after the judged commit: the
/// merge itself, or its arrival on the default branch. Without such a merge on record nothing is
/// known to be later.
async fn merged_later_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    package: &WbsRecord,
    snapshot: &ExitSnapshot,
) -> Result<bool, PlanStoreError> {
    let Some(merge_sha) = package
        .evidence
        .pointer("/evidence/merge_sha")
        .and_then(Value::as_str)
        .map(|sha| sha.trim().to_ascii_lowercase())
    else {
        return Ok(false);
    };
    let later: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM github_merge_fact
                         WHERE tenant_id = $1 AND merge_sha = $2 AND merged_at > $3)",
    )
    .bind(tenant.as_uuid())
    .bind(&merge_sha)
    .bind(snapshot.merged_at)
    .fetch_one(&mut *conn)
    .await?;
    if later {
        return Ok(true);
    }
    let (repository, branch) = (snapshot.repository_id, snapshot.default_branch.as_str());
    let by_then = snapshot.merged_at;
    if merge_reached_branch_tx(&mut *conn, tenant, repository, &merge_sha, branch, by_then).await? {
        return Ok(false);
    }
    Ok(merge_reached_branch_tx(
        &mut *conn,
        tenant,
        repository,
        &merge_sha,
        branch,
        Utc::now(),
    )
    .await?)
}

/// The merge commit of a `work_package_acceptance/v1` record that names this package, is accepted
/// and carries only passing scenario receipts at that commit.
fn accepted_merge_sha(package: &WbsRecord) -> Option<String> {
    let record = &package.evidence;
    let names_package = record
        .get("work_package_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        == Some(package.id);
    let accepted = record
        .get("status")
        .and_then(Value::as_str)
        .is_some_and(|status| status.eq_ignore_ascii_case("accepted"));
    let sha = record
        .pointer("/evidence/merge_sha")
        .and_then(Value::as_str)?
        .trim()
        .to_ascii_lowercase();
    let scenarios = record.pointer("/evidence/scenarios")?.as_object()?;
    let passed = !scenarios.is_empty()
        && scenarios.values().all(|receipt| {
            let text = |name: &str| {
                receipt
                    .get(name)
                    .and_then(Value::as_str)
                    .map(|value| value.trim().to_ascii_lowercase())
                    .unwrap_or_default()
            };
            matches!(
                text("result").as_str(),
                "pass" | "passed" | "success" | "ok"
            ) && text("sha") == sha
        });
    (names_package && accepted && passed).then_some(sha)
}

/// What is missing before a project's benefit counts as measured at the judged commit: a profile
/// with a complete baseline, and an enacted transition with a later reading and its evidence.
async fn unmeasured_benefits_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    snapshot: &ExitSnapshot,
) -> Result<Vec<String>, PlanStoreError> {
    let sql = format!(
        "SELECT {BENEFIT_COLUMNS} FROM benefit_profile
          WHERE tenant_id = $1 AND project_id = $2 AND status <> 'retired'
          ORDER BY reference, id"
    );
    let profiles: Vec<BenefitRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .fetch_all(&mut *conn)
        .await?;
    if profiles.is_empty() {
        return Ok(vec!["it has no benefit profile".to_owned()]);
    }
    let mut problems = Vec::new();
    for profile in profiles {
        let transition = get_transition_tx(&mut *conn, tenant, profile.id).await?;
        let measured = benefit_baseline_complete(profile.baseline.as_ref())
            && transition.is_some_and(|transition| {
                transition.baseline_measured_at.is_some()
                    && transition.enacted_at.is_some()
                    && transition
                        .post_measured_at
                        .is_some_and(|at| at <= snapshot.merged_at)
                    && transition.post_value.is_some()
                    && evidence_present(&transition.evidence)
            });
        if !measured {
            problems.push(format!(
                "benefit {} is not measured at the judged commit",
                profile.reference
            ));
        }
    }
    Ok(problems)
}

/// Whether a register row shows that the register was kept: it carries text and is not history.
///
/// An archived or retired row proves nothing, and neither does a row with only a title (owner
/// ruling 2027-01-01 and conveyor#4725, which reads a closing project the same way). Whether the
/// row is open is not judged: a standing project runs on, so its registers hold open rows, and an
/// accepted risk is one of them, never a settled one.
fn register_row_is_kept(row: &RegisterRecord) -> bool {
    let status = row.status.trim().to_ascii_lowercase();
    !row.body.trim().is_empty() && !matches!(status.as_str(), "archived" | "retired")
}

/// Whether a standing declaration of a member of this tranche was made after `at`: whoever decided
/// the review gate then decided without it.
pub async fn standing_declaration_newer_than_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche: &TrancheRecord,
    at: DateTime<Utc>,
) -> Result<bool, PlanStoreError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM programme_standing_declaration s
              JOIN project p ON p.tenant_id = s.tenant_id AND p.id = s.project_id
             WHERE s.tenant_id = $1 AND s.status = 'active' AND s.declared_at > $5
               AND p.programme_id = $2
               AND (p.tranche_id = $3
                    OR (p.tranche_id IS NULL AND p.meta->>'tranche' = $4::int::text))
        )",
    )
    .bind(tenant.as_uuid())
    .bind(tranche.programme_id)
    .bind(tranche.id)
    .bind(tranche.number)
    .bind(at)
    .fetch_one(&mut *conn)
    .await?)
}

// ── what the tranche depends on ─────────────────────────────────────────────────────────

/// What `tranche` still waits for outside itself, naming every unfinished prerequisite and who
/// needs it; `None` when there is nothing.
///
/// The rows read are the `project_dependency` edges whose dependent is a member project, and the
/// `wbs_dependency` edges whose dependent is a plan node of one. Between projects `blocks` runs
/// from the prerequisite and `needs` from the dependent; `supersedes` and `informs` hold nothing
/// back. Between packages only `needs` is read: the direction of a package-level `blocks` is not
/// settled, so such a row across the tranche's edge refuses. A prerequisite inside the tranche is a
/// member's own work, which the member rules judge.
///
/// Finished means: a project is FULLY DONE, or is declared standing and its packages are finished;
/// a plan node is accepted.
async fn open_dependencies_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche: &TrancheRecord,
    snapshot: &ExitSnapshot,
) -> Result<Option<String>, PlanStoreError> {
    // Problem text to the projects or packages that wait for it. Sorted, so the same record always
    // gives the same refusal.
    let mut open: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let projects: Vec<(Uuid, String, String, Value, String)> = sqlx::query_as(
        "WITH member AS (
             SELECT id, key FROM project
              WHERE tenant_id = $1 AND programme_id = $2
                AND (tranche_id = $3
                     OR (tranche_id IS NULL AND meta->>'tranche' = $4::int::text))
         ), edge AS (
             SELECT from_project AS prerequisite, to_project AS dependent
               FROM project_dependency WHERE tenant_id = $1 AND kind = 'blocks'
              UNION
             SELECT to_project, from_project
               FROM project_dependency WHERE tenant_id = $1 AND kind = 'needs'
         )
         SELECT p.id, p.key, p.status, p.meta, m.key
           FROM edge e
           JOIN member m ON m.id = e.dependent
           JOIN project p ON p.tenant_id = $1 AND p.id = e.prerequisite
          WHERE NOT EXISTS (SELECT 1 FROM member own WHERE own.id = p.id)
          ORDER BY p.key, p.id, m.key
            FOR SHARE OF p",
    )
    .bind(tenant.as_uuid())
    .bind(tranche.programme_id)
    .bind(tranche.id)
    .bind(tranche.number)
    .fetch_all(&mut *conn)
    .await?;
    let mut judged: BTreeMap<Uuid, Option<String>> = BTreeMap::new();
    for (id, key, status, meta, dependent) in projects {
        let problem = if let Some(known) = judged.get(&id).cloned() {
            known
        } else {
            let prerequisite = ExitProject {
                id,
                key,
                status,
                meta,
            };
            let problem =
                prerequisite_problem_tx(&mut *conn, tenant, &prerequisite, snapshot).await?;
            judged.insert(id, problem.clone());
            problem
        };
        if let Some(problem) = problem {
            open.entry(problem).or_default().push(dependent);
        }
    }
    for (problem, dependent) in open_package_prerequisites_tx(&mut *conn, tenant, tranche).await? {
        open.entry(problem).or_default().push(dependent);
    }
    let unsettled: Vec<(Uuid, String, String, String, String)> = sqlx::query_as(
        "WITH member AS (
             SELECT id FROM project
              WHERE tenant_id = $1 AND programme_id = $2
                AND (tranche_id = $3
                     OR (tranche_id IS NULL AND meta->>'tranche' = $4::int::text))
         )
         SELECT e.id, fp.key, f.title, tp.key, t.title
           FROM wbs_dependency e
           JOIN wbs_node f ON f.tenant_id = $1 AND f.id = e.from_node
           JOIN project fp ON fp.tenant_id = $1 AND fp.id = f.project_id
           JOIN wbs_node t ON t.tenant_id = $1 AND t.id = e.to_node
           JOIN project tp ON tp.tenant_id = $1 AND tp.id = t.project_id
          WHERE e.tenant_id = $1 AND e.kind = 'blocks'
            AND (f.project_id IN (SELECT id FROM member))
                <> (t.project_id IN (SELECT id FROM member))
          ORDER BY fp.key, f.title, tp.key, t.title, e.id",
    )
    .bind(tenant.as_uuid())
    .bind(tranche.programme_id)
    .bind(tranche.id)
    .bind(tranche.number)
    .fetch_all(&mut *conn)
    .await?;
    let mut reasons: Vec<String> = open
        .into_iter()
        .map(|(problem, dependents)| format!("{problem} (needed by {})", dependents.join(", ")))
        .collect();
    reasons.extend(unsettled.into_iter().map(|(id, from, title, to, other)| {
        format!(
            "the direction of `blocks` dependency {id} between work packages {title:?} of {from} \
             and {other:?} of {to} is not settled; remove it or record it as `needs`"
        )
    }));
    Ok((!reasons.is_empty()).then(|| reasons.join(" | ")))
}

/// The unfinished packages outside `tranche` that a package of a member project `needs`: what is
/// wrong with each, and the package that waits for it with its dependency row.
///
/// A recorded prerequisite holds the tranche even when the package that needs it is cancelled: the
/// plan still says so, and the refusal names the row to correct. Only one kind of package asks for
/// nothing: one that the active standing declaration of its own project names as ongoing. Such a
/// package never finishes and never blocks that project, so waiting for its prerequisite would hold
/// the tranche for work the tranche itself does not wait for. Without a declaration there is none.
pub async fn open_package_prerequisites_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche: &TrancheRecord,
) -> Result<Vec<(String, String)>, PlanStoreError> {
    let nodes: Vec<(String, String, String, bool, String)> = sqlx::query_as(
        "WITH member AS (
             SELECT id, key FROM project
              WHERE tenant_id = $1 AND programme_id = $2
                AND (tranche_id = $3
                     OR (tranche_id IS NULL AND meta->>'tranche' = $4::int::text))
         ), ongoing AS (
             SELECT (node->>'id')::uuid AS id, s.project_id
               FROM programme_standing_declaration s,
                    LATERAL jsonb_array_elements(s.ongoing_nodes) AS node
              WHERE s.tenant_id = $1 AND s.status = 'active'
         )
         SELECT p.key, n.title, n.status,
                EXISTS (SELECT 1 FROM ongoing o
                         WHERE o.id = n.id AND o.project_id = n.project_id),
                format('%s %s%s, dependency %s', m.key, d.title,
                       CASE WHEN d.status = 'cancelled' THEN ' (cancelled)' ELSE '' END, e.id)
           FROM wbs_dependency e
           JOIN wbs_node d ON d.tenant_id = $1 AND d.id = e.from_node
           JOIN member m ON m.id = d.project_id
           JOIN wbs_node n ON n.tenant_id = $1 AND n.id = e.to_node
           JOIN project p ON p.tenant_id = $1 AND p.id = n.project_id
          WHERE e.tenant_id = $1 AND e.kind = 'needs'
            AND n.status <> 'accepted'
            AND NOT (d.status <> 'cancelled'
                     AND EXISTS (SELECT 1 FROM ongoing o
                                  WHERE o.id = d.id AND o.project_id = d.project_id))
            AND NOT EXISTS (SELECT 1 FROM member own WHERE own.id = n.project_id)
          ORDER BY p.key, n.title, n.id, m.key, d.title, d.id",
    )
    .bind(tenant.as_uuid())
    .bind(tranche.programme_id)
    .bind(tranche.id)
    .bind(tranche.number)
    .fetch_all(&mut *conn)
    .await?;
    let mut open = Vec::new();
    for (project, title, status, ongoing, dependent) in nodes {
        let problem = if ongoing {
            format!(
                "work package {title:?} of {project} is declared ongoing and never finishes; the \
                 plan must change"
            )
        } else if status == "cancelled" {
            format!("work package {title:?} of {project} is cancelled; the plan must change")
        } else {
            format!("work package {title:?} of {project} is {status}, not accepted")
        };
        open.push((problem, dependent));
    }
    Ok(open)
}

/// Why a prerequisite project is not finished; `None` when it is.
async fn prerequisite_problem_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project: &ExitProject,
    snapshot: &ExitSnapshot,
) -> Result<Option<String>, PlanStoreError> {
    let name = &project.key;
    if project.status == "closed" {
        let done = project_fully_done_tx(
            &mut *conn,
            tenant,
            project.id,
            &project.status,
            &project.meta,
        )
        .await
        .map_err(|error| match error {
            DocumentStoreError::Database(error) => PlanStoreError::Database(error),
            DocumentStoreError::Parent(error) => PlanStoreError::Parent(error),
            _ => PlanStoreError::NotFound {
                what: "closure review",
            },
        })?;
        let mut problems = Vec::new();
        if !done {
            problems.push(format!(
                "project {name} is closed but not FULLY DONE: it needs a published closure review \
                 with no open item, and no unproven or held-open claim"
            ));
        }
        if let Some(open) = open_p0_tx(&mut *conn, tenant, name).await? {
            problems.push(format!("project {name} has {open}"));
        }
        return Ok((!problems.is_empty()).then(|| problems.join("; ")));
    }
    let Some(declaration) = active_standing_declaration_tx(&mut *conn, tenant, project.id).await?
    else {
        let hint = if project.status == "archived" {
            "; the plan must change"
        } else {
            ""
        };
        return Ok(Some(format!(
            "project {name} is {}, not closed{hint}",
            project.status
        )));
    };
    let (mut problems, _) =
        standing_packages_tx(&mut *conn, tenant, project, &declaration, snapshot).await?;
    problems.extend(open_p0_tx(&mut *conn, tenant, name).await?);
    Ok((!problems.is_empty()).then(|| {
        format!(
            "standing project {name} is unfinished: {}",
            problems.join("; ")
        )
    }))
}

/// Whether a prerequisite project is FULLY DONE on the G8 standard: a `closed` row (not
/// `archived`), published closure reviews the close gate accepts, and no `unproven` or `held-open`
/// claim.
///
/// The reviews are read by [`closure_reviews_gap`], the close gate's own reading. A reopening time
/// that is no RFC 3339 time leaves the project unfinished: which reviews count is then unknown.
pub async fn project_fully_done_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    status: &str,
    meta: &Value,
) -> Result<bool, DocumentStoreError> {
    if status != "closed" {
        return Ok(false);
    }
    if meta
        .get("proof_status")
        .and_then(Value::as_str)
        .is_some_and(|value| value.to_lowercase().contains("unproven"))
    {
        return Ok(false);
    }
    if meta
        .get("acceptance_status")
        .and_then(Value::as_str)
        .is_some_and(|value| value.eq_ignore_ascii_case("held-open"))
    {
        return Ok(false);
    }
    let since = match meta.get(REOPENED_AT) {
        None => None,
        Some(value) => match value
            .as_str()
            .and_then(|raw| raw.parse::<DateTime<Utc>>().ok())
        {
            Some(reopened_at) => Some(reopened_at),
            None => return Ok(false),
        },
    };
    let reviews =
        published_bodies_with_published_at_tx(conn, tenant, project_id, "closure-review").await?;
    Ok(!reviews.is_empty() && closure_reviews_gap(&reviews, since).is_none())
}
