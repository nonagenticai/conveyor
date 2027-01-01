//! C7 — the tranche/programme driver (`docs/plans/conveyor-status-overview-2026-12-27.md` §2.1).
//!
//! One unattended pass over every programme in a tenant, driven by the `tranche.advance` job
//! kind (`DEFAULT_SCHEDULES`, every five minutes, dispatched in `apps/server/src/worker.rs`).
//! For every live tranche (#4677: every non-retired tranche is evaluated so `retired` rows are
//! skipped and the driver no longer stalls on more than one active tranche). Automatic starts
//! are braked: only a member in the closure turn (the lowest-numbered non-retired, non-closed
//! tranche) whose tranche state is `authorised` or `in_review` is auto-started, at most
//! [`MAX_AUTO_STARTS_PER_TRANCHE_PASS`] starts per tranche per pass; members of other live
//! tranches are work-authorised for human/session work but are never auto-started. The closure
//! turn is a temporary limit on conveyor's own starts, removed by #4750:
//!
//! 1. It resolves the tranche's member projects (`project.tranche_id` wins, `meta.tranche` is
//!    the legacy fallback — the same resolution `conveyor_store::spine::project_tranche_state_tx`
//!    applies) and their typed prerequisite edges: `project_dependency` rows of kind `blocks`
//!    or `needs` whose `to_project` is the dependent. The direction is the one
//!    `backfill_project_dependency_blocks_tx` writes from `meta.depends_on` and the A3 record's
//!    `needs` edges use: `from_project` is the prerequisite.
//! 2. A member is **ready** when it is `active`, not yet started (`meta.start_state` is not
//!    `started`) and every prerequisite is FULLY DONE
//!    (`conveyor_store::tranche_exit::project_fully_done_tx`, the start seam's own rule). Ready
//!    members are handed to the one project-start seam
//!    (`conveyor_actions::board::projects::handoff_project_start` → `start_project_tx`) in
//!    dependency order — a topological order over the member edges, with the project key as the
//!    deterministic tiebreak, and the longest untried member first — only when the tranche is
//!    the closure turn and authorised (`authorised` or `in_review`) and neither per-pass maximum
//!    is reached. Only a new run counts as a start, so a member whose start keeps failing does
//!    not block the ones behind it; [`MAX_UNATTENDED_START_ATTEMPTS_PER_PASS`] bounds the
//!    attempts. A member that is not ready, not in the automatic-start turn, or past a maximum
//!    is skipped with a typed reason and the seam is never called for it.
//! 3. When every member project is complete, and the tranche is not `closed`, `paused` or
//!    `stopped` (the engine refuses a review of those), it opens a **pending** `tranches.review`
//!    gate for
//!    `tranche/<id>/review` (`conveyor_actions::spine::tranche_review_target`) and records the
//!    evidence it evaluated on the gate's `meta`. It never decides the gate and never writes an
//!    `approval_decision`: the review is recorded by a distinct human approver, and
//!    `tranches.review` refuses a gate that has no approving decision. Exit criteria are
//!    declared on the tranche and are not machine-evaluated anywhere
//!    (`crates/actions/src/coverage.rs`: "no measured exit-criterion evaluator exists"), so the
//!    readiness condition is "every member project is complete" and the gate says so.
//!
//! The pass is **idempotent** by construction: a started project carries `meta.start_state =
//! started` and the seam re-attaches to a live start run rather than creating a second one; a
//! review request is not duplicated because an existing `tranches.review` gate for the same
//! target (pending, approved or rejected) is read back and reported instead of inserting a
//! second row, under a transaction-scoped advisory lock so two concurrent passes serialise.
//!
//! With **no non-retired tranche** the pass writes nothing and reports the typed outcome.

use std::collections::{BTreeSet, HashMap};

use conveyor_actions::board::projects::{
    MAX_UNATTENDED_START_ATTEMPTS_PER_PASS, StartOutcome, handoff_project_start, mark_start_attempt,
};
use conveyor_domain::TenantId;
use conveyor_store::spine::{AutomaticStartGate, automatic_start_gate_for_tranche};
use conveyor_store::tranche_exit::project_fully_done_tx;
use conveyor_store::{approval as approval_store, begin_scoped};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::worker::JobFailure;

/// The job kind the worker dispatches (`apps/server/src/worker.rs`).
pub const JOB_KIND: &str = "tranche.advance";

/// #4677 brake: the maximum automatic starts per tranche per driver pass. Only a new run counts;
/// a member that stays pending or is refused does not use up a start.
pub const MAX_AUTO_STARTS_PER_TRANCHE_PASS: usize = 2;

/// A member no longer needs work when it is closed or archived. A *prerequisite* is judged by the
/// stricter [`project_fully_done_tx`].
fn complete(status: &str) -> bool {
    matches!(status, "closed" | "archived")
}

/// Why one programme was not advanced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProgrammeOutcome {
    /// The programme has no non-retired tranche: nothing is in force.
    NoActiveTranche,
    /// Historical outcome; the driver no longer stalls when several tranches are active (#4677).
    MultipleActiveTranches {
        /// The active tranche numbers, sorted.
        numbers: Vec<i32>,
    },
    /// Exactly one live tranche was evaluated.
    Advanced(TrancheAdvance),
    /// Every live tranche of the programme was evaluated, ordered by tranche number.
    AdvancedAll(Vec<TrancheAdvance>),
}

/// One programme's pass result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgrammeReport {
    /// The programme evaluated.
    pub programme_id: Uuid,
    /// What the pass did (or why it did nothing).
    pub outcome: ProgrammeOutcome,
}

/// The result for the unique active tranche of one programme.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrancheAdvance {
    /// The active tranche.
    pub tranche_id: Uuid,
    /// Its number.
    pub tranche_number: i32,
    /// Its state (`authorised` or `in_review`).
    pub tranche_state: String,
    /// The ready projects handed to the start seam, in the order they were attempted.
    pub starts: Vec<ProjectStartOutcome>,
    /// The members not handed to the seam, with their typed reason.
    pub skipped: Vec<ProjectSkip>,
    /// True when every member project is `closed` or `archived`.
    pub all_projects_complete: bool,
    /// The review request outcome.
    pub review: ReviewOutcome,
}

/// One project's start attempt through the seam.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectStartOutcome {
    /// The project id.
    pub project_id: Uuid,
    /// The project key.
    pub key: String,
    /// What the seam did.
    pub outcome: StartAttempt,
}

/// What the start seam returned for one ready project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartAttempt {
    /// A new start-process run was created and started.
    Started {
        /// The created run id, when the seam returned a parsable uuid.
        run_id: Option<Uuid>,
    },
    /// A live start-process run already existed and was re-attached.
    Reattached {
        /// The live run id, when the seam returned a parsable uuid.
        run_id: Option<Uuid>,
    },
    /// A pending prerequisite was recorded on the project instead of a run.
    Pending {
        /// The named prerequisite code recorded on `meta.start_reason`.
        reason: String,
    },
    /// The seam found nothing to do: already started, or no start card to hand off.
    AlreadyStarted,
    /// The seam refused the start; the project is left for the next pass.
    Refused {
        /// The refusal code (`blocked_by`, `inception_outputs_missing`, ...).
        code: String,
    },
}

/// One member project not handed to the start seam this pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectSkip {
    /// The project id.
    pub project_id: Uuid,
    /// The project key.
    pub key: String,
    /// Why it was skipped.
    pub reason: SkipReason,
}

/// The typed reason a member project was skipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SkipReason {
    /// The project is complete (`closed` or `archived`); nothing to start.
    Complete {
        /// The project status.
        status: String,
    },
    /// The project is not `active` (draft, paused, ...).
    NotActive {
        /// The project status.
        status: String,
    },
    /// The project already carries `meta.start_state = "started"`.
    AlreadyStarted,
    /// The member's tranche is not the current closure turn (the lowest-numbered non-retired,
    /// non-closed tranche), so the unattended pass does not auto-start it (#4677 brake).
    NotClosureTurn {
        /// The member's tranche number.
        tranche: i32,
        /// The programme's closure-turn number, when a non-closed tranche exists.
        closure_turn: Option<i32>,
    },
    /// The member's tranche is the closure turn but not authorised (`authorised` or `in_review`),
    /// so the unattended pass does not auto-start it (#4677 brake).
    TrancheNotAuthorised {
        /// The tranche's state.
        state: String,
    },
    /// The per-pass maximum of new runs was reached; the member starts on a later pass.
    StartCapReached {
        /// The per-pass maximum.
        limit: usize,
    },
    /// The per-pass maximum of start attempts was reached; the member is tried on a later pass,
    /// before the members this pass tried.
    AttemptCapReached {
        /// The per-pass maximum.
        limit: usize,
    },
    /// At least one prerequisite (`blocks`/`needs` edge) is not FULLY DONE.
    PrerequisiteIncomplete {
        /// The blocking prerequisite project keys, sorted.
        blockers: Vec<String>,
    },
}

/// The tranche-review request outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReviewOutcome {
    /// The tranche has no member projects: nothing to review.
    NoMembers,
    /// Not every member project is complete: no review requested.
    NotReady {
        /// How many member projects are not complete yet.
        incomplete: usize,
    },
    /// The tranche is `closed`, `paused` or `stopped`: the engine refuses a review of it, so no
    /// person is asked for one.
    NotReviewable {
        /// The tranche's state.
        state: String,
    },
    /// The driver opened a pending `tranches.review` gate; it never approves it.
    Requested {
        /// The pending approval id.
        approval_id: Uuid,
    },
    /// A `tranches.review` gate for this tranche already exists (any status); no second row.
    AlreadyRequested {
        /// The existing approval id.
        approval_id: Uuid,
        /// Its status (`pending`, `approved`, `rejected`, ...).
        status: String,
    },
}

/// A typed driver failure.
#[derive(Debug)]
pub enum DriverError {
    /// A database error (the job is retryable).
    Database(sqlx::Error),
    /// The caller named a programme this tenant does not own (a permanent refusal).
    ProgrammeNotFound(Uuid),
    /// A store refusal that is not a database error (reported, retryable).
    Store(String),
}

impl std::fmt::Display for DriverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DriverError::Database(error) => write!(f, "database: {error}"),
            DriverError::ProgrammeNotFound(id) => {
                write!(f, "no programme {id} in this tenant")
            }
            DriverError::Store(detail) => write!(f, "{detail}"),
        }
    }
}

impl std::error::Error for DriverError {}

impl From<sqlx::Error> for DriverError {
    fn from(error: sqlx::Error) -> Self {
        DriverError::Database(error)
    }
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct TrancheRow {
    id: Uuid,
    number: i32,
    name: String,
    state: String,
    exit_criteria: Value,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct MemberRow {
    id: Uuid,
    key: String,
    status: String,
    start_state: Option<String>,
    start_attempted_at: Option<String>,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct PrerequisiteRow {
    from_project: Uuid,
    from_key: String,
    from_status: String,
    from_meta: Value,
    to_project: Uuid,
}

/// The `tranche.advance` job arm: parse the optional programme filter, run the pass, log it.
///
/// Payload: `{}` (every programme in the tenant) or `{"programme_id": "<uuid>"}`. A malformed
/// payload is a permanent job failure; a database error is retryable.
pub async fn run(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    payload: &Value,
) -> Result<(), JobFailure> {
    let programme_id = match payload.get("programme_id") {
        None | Some(Value::Null) => None,
        Some(Value::String(raw)) => Some(Uuid::parse_str(raw.trim()).map_err(|_| {
            JobFailure::permanent(format!(
                "tranche.advance: programme_id {raw:?} is not a uuid"
            ))
        })?),
        Some(other) => {
            return Err(JobFailure::permanent(format!(
                "tranche.advance: programme_id must be a uuid string, got {other}"
            )));
        }
    };
    let reports =
        advance(pool, app_key, tenant, programme_id)
            .await
            .map_err(|error| match error {
                DriverError::Database(error) => JobFailure::retryable(format!("database: {error}")),
                DriverError::ProgrammeNotFound(id) => JobFailure::permanent(format!(
                    "tranche.advance: no programme {id} in this tenant"
                )),
                DriverError::Store(detail) => JobFailure::retryable(detail),
            })?;
    for report in &reports {
        match &report.outcome {
            ProgrammeOutcome::NoActiveTranche => tracing::debug!(
                programme = %report.programme_id,
                "tranche.advance: no active tranche; nothing to do"
            ),
            ProgrammeOutcome::MultipleActiveTranches { numbers } => tracing::warn!(
                programme = %report.programme_id,
                ?numbers,
                "tranche.advance: multiple active tranches (legacy outcome)"
            ),
            ProgrammeOutcome::Advanced(advance) => tracing::info!(
                programme = %report.programme_id,
                tranche = %advance.tranche_id,
                number = advance.tranche_number,
                state = %advance.tranche_state,
                started = advance.starts.iter().filter(|s| matches!(s.outcome, StartAttempt::Started { .. } | StartAttempt::Reattached { .. })).count(),
                skipped = advance.skipped.len(),
                all_complete = advance.all_projects_complete,
                review = ?advance.review,
                "tranche.advance"
            ),
            ProgrammeOutcome::AdvancedAll(advances) => tracing::info!(
                programme = %report.programme_id,
                tranches = advances.len(),
                "tranche.advance: every live tranche evaluated"
            ),
        }
    }
    Ok(())
}

/// Advance every programme in the tenant (or only `programme_filter`), one pass.
pub async fn advance(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    programme_filter: Option<Uuid>,
) -> Result<Vec<ProgrammeReport>, DriverError> {
    let programmes: Vec<Uuid> = {
        let mut tx = begin_scoped(pool, tenant).await?;
        let rows: Vec<Uuid> = sqlx::query_scalar(
            "SELECT id FROM programme WHERE tenant_id = $1 ORDER BY created_at, id",
        )
        .bind(tenant.as_uuid())
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        rows
    };
    if let Some(wanted) = programme_filter {
        if !programmes.contains(&wanted) {
            return Err(DriverError::ProgrammeNotFound(wanted));
        }
        return Ok(vec![
            advance_programme(pool, app_key, tenant, wanted).await?,
        ]);
    }
    let mut reports = Vec::with_capacity(programmes.len());
    for programme_id in programmes {
        reports.push(advance_programme(pool, app_key, tenant, programme_id).await?);
    }
    Ok(reports)
}

async fn advance_programme(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<ProgrammeReport, DriverError> {
    let tranches: Vec<TrancheRow> = {
        let mut tx = begin_scoped(pool, tenant).await?;
        let live: Vec<TrancheRow> = sqlx::query_as(
            "SELECT id, number, name, state, exit_criteria
               FROM programme_tranche
              WHERE tenant_id = $1 AND programme_id = $2
                AND state <> 'retired'
              ORDER BY number, id",
        )
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        live
    };
    if tranches.is_empty() {
        return Ok(ProgrammeReport {
            programme_id,
            outcome: ProgrammeOutcome::NoActiveTranche,
        });
    }
    // #4677 brake: the closure turn is the lowest-numbered non-retired, non-closed tranche.
    let closure_turn = tranches
        .iter()
        .filter(|tranche| tranche.state != "closed")
        .map(|tranche| tranche.number)
        .min();
    let mut advances = Vec::with_capacity(tranches.len());
    for tranche in &tranches {
        advances.push(
            advance_tranche(pool, app_key, tenant, programme_id, tranche, closure_turn).await?,
        );
    }
    let outcome = if advances.len() == 1 {
        ProgrammeOutcome::Advanced(advances.into_iter().next().expect("one tranche advance"))
    } else {
        ProgrammeOutcome::AdvancedAll(advances)
    };
    Ok(ProgrammeReport {
        programme_id,
        outcome,
    })
}

/// Evaluate one live tranche: start its ready members in dependency order and request the
/// tranche review when every member is closed or archived.
async fn advance_tranche(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    programme_id: Uuid,
    tranche: &TrancheRow,
    closure_turn: Option<i32>,
) -> Result<TrancheAdvance, DriverError> {
    let (members, prerequisites, finished) = {
        let mut tx = begin_scoped(pool, tenant).await?;
        let members: Vec<MemberRow> = sqlx::query_as(
            "SELECT id, key, status, meta->>'start_state' AS start_state,
                    meta->>'start_attempted_at' AS start_attempted_at
               FROM project
              WHERE tenant_id = $1 AND programme_id = $2
                AND (tranche_id = $3
                     OR (tranche_id IS NULL
                         AND meta->>'tranche' ~ '^[0-9]+$'
                         AND (meta->>'tranche')::int = $4))
              ORDER BY key, id",
        )
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .bind(tranche.id)
        .bind(tranche.number)
        .fetch_all(&mut *tx)
        .await?;
        let ids: Vec<Uuid> = members.iter().map(|member| member.id).collect();
        let prerequisites: Vec<PrerequisiteRow> = if ids.is_empty() {
            Vec::new()
        } else {
            sqlx::query_as(
                "SELECT d.from_project, blocker.\"key\" AS from_key, blocker.status AS from_status,
                        coalesce(blocker.meta, '{}'::jsonb) AS from_meta, d.to_project
                   FROM project_dependency d
                   JOIN project blocker
                     ON blocker.tenant_id = d.tenant_id AND blocker.id = d.from_project
                  WHERE d.tenant_id = $1
                    AND d.kind IN ('blocks', 'needs')
                    AND d.to_project = ANY($2)
                  ORDER BY blocker.\"key\", blocker.id",
            )
            .bind(tenant.as_uuid())
            .bind(&ids)
            .fetch_all(&mut *tx)
            .await?
        };
        let mut finished: BTreeSet<Uuid> = BTreeSet::new();
        let mut judged: BTreeSet<Uuid> = BTreeSet::new();
        for edge in &prerequisites {
            if judged.insert(edge.from_project)
                && project_fully_done_tx(
                    &mut tx,
                    tenant,
                    edge.from_project,
                    &edge.from_status,
                    &edge.from_meta,
                )
                .await
                .map_err(|error| DriverError::Store(format!("prerequisite: {error}")))?
            {
                finished.insert(edge.from_project);
            }
        }
        tx.commit().await?;
        (members, prerequisites, finished)
    };

    let all_projects_complete =
        !members.is_empty() && members.iter().all(|member| complete(&member.status));

    let mut starts = Vec::new();
    let mut skipped = Vec::new();
    // #4677 brake: every non-retired tranche is work-authorised for human/session work, but
    // this unattended pass auto-starts only the closure turn whose state is authorised/in_review
    // and at most MAX_AUTO_STARTS_PER_TRANCHE_PASS members per tranche per pass. Temporary: #4750
    // starts work in every live tranche.
    let start_gate = automatic_start_gate_for_tranche(tranche.number, &tranche.state, closure_turn);
    let mut candidates: Vec<&MemberRow> = Vec::new();
    let order = order_members(&members, &prerequisites);
    for project_id in order {
        let Some(member) = members.iter().find(|member| member.id == project_id) else {
            continue;
        };
        if complete(&member.status) {
            skipped.push(ProjectSkip {
                project_id,
                key: member.key.clone(),
                reason: SkipReason::Complete {
                    status: member.status.clone(),
                },
            });
            continue;
        }
        if member.status != "active" {
            skipped.push(ProjectSkip {
                project_id,
                key: member.key.clone(),
                reason: SkipReason::NotActive {
                    status: member.status.clone(),
                },
            });
            continue;
        }
        let mut blockers: Vec<String> = prerequisites
            .iter()
            .filter(|edge| edge.to_project == project_id && !finished.contains(&edge.from_project))
            .map(|edge| edge.from_key.clone())
            .collect();
        blockers.sort();
        blockers.dedup();
        if !blockers.is_empty() {
            skipped.push(ProjectSkip {
                project_id,
                key: member.key.clone(),
                reason: SkipReason::PrerequisiteIncomplete { blockers },
            });
            continue;
        }
        if member.start_state.as_deref() == Some("started") {
            skipped.push(ProjectSkip {
                project_id,
                key: member.key.clone(),
                reason: SkipReason::AlreadyStarted,
            });
            continue;
        }
        match &start_gate {
            AutomaticStartGate::Allowed | AutomaticStartGate::Standalone => {}
            AutomaticStartGate::Missing => {
                skipped.push(ProjectSkip {
                    project_id,
                    key: member.key.clone(),
                    reason: SkipReason::TrancheNotAuthorised {
                        state: "missing".to_owned(),
                    },
                });
                continue;
            }
            AutomaticStartGate::NotClosureTurn { .. } => {
                skipped.push(ProjectSkip {
                    project_id,
                    key: member.key.clone(),
                    reason: SkipReason::NotClosureTurn {
                        tranche: tranche.number,
                        closure_turn,
                    },
                });
                continue;
            }
            AutomaticStartGate::TrancheNotAuthorised { state } => {
                skipped.push(ProjectSkip {
                    project_id,
                    key: member.key.clone(),
                    reason: SkipReason::TrancheNotAuthorised {
                        state: state.clone(),
                    },
                });
                continue;
            }
        }
        candidates.push(member);
    }
    // The longest untried member first; the sort is stable, so members not tried yet keep the
    // dependency order.
    candidates.sort_by(|a, b| a.start_attempted_at.cmp(&b.start_attempted_at));
    let mut new_runs = 0usize;
    let mut attempts = 0usize;
    for member in candidates {
        let project_id = member.id;
        if new_runs >= MAX_AUTO_STARTS_PER_TRANCHE_PASS {
            skipped.push(ProjectSkip {
                project_id,
                key: member.key.clone(),
                reason: SkipReason::StartCapReached {
                    limit: MAX_AUTO_STARTS_PER_TRANCHE_PASS,
                },
            });
            continue;
        }
        if attempts >= MAX_UNATTENDED_START_ATTEMPTS_PER_PASS {
            skipped.push(ProjectSkip {
                project_id,
                key: member.key.clone(),
                reason: SkipReason::AttemptCapReached {
                    limit: MAX_UNATTENDED_START_ATTEMPTS_PER_PASS,
                },
            });
            continue;
        }
        attempts += 1;
        mark_start_attempt(pool, tenant, project_id).await?;
        match handoff_project_start(pool, app_key, tenant, project_id).await {
            Ok(outcome) => {
                if matches!(outcome, StartOutcome::Started { .. }) {
                    new_runs += 1;
                }
                starts.push(ProjectStartOutcome {
                    project_id,
                    key: member.key.clone(),
                    outcome: start_attempt(outcome),
                });
            }
            Err(error) => {
                tracing::warn!(
                    %error,
                    %project_id,
                    key = %member.key,
                    "tranche.advance: project start refused"
                );
                starts.push(ProjectStartOutcome {
                    project_id,
                    key: member.key.clone(),
                    outcome: StartAttempt::Refused {
                        code: error.code.to_owned(),
                    },
                });
            }
        }
    }

    let review = if members.is_empty() {
        ReviewOutcome::NoMembers
    } else if !all_projects_complete {
        ReviewOutcome::NotReady {
            incomplete: members
                .iter()
                .filter(|member| !complete(&member.status))
                .count(),
        }
    } else if matches!(tranche.state.as_str(), "closed" | "paused" | "stopped") {
        // The engine refuses every review of a closed tranche, and one of a paused or stopped
        // tranche until its own gate reopens it: asking a person would be a question without an
        // answer. A `planned` tranche is reviewable and is asked for.
        ReviewOutcome::NotReviewable {
            state: tranche.state.clone(),
        }
    } else {
        request_review(pool, tenant, programme_id, tranche, &members).await?
    };

    Ok(TrancheAdvance {
        tranche_id: tranche.id,
        tranche_number: tranche.number,
        tranche_state: tranche.state.clone(),
        starts,
        skipped,
        all_projects_complete,
        review,
    })
}

fn start_attempt(outcome: StartOutcome) -> StartAttempt {
    match outcome {
        StartOutcome::Started { run, .. } => StartAttempt::Started {
            run_id: Uuid::parse_str(&run.id).ok(),
        },
        StartOutcome::Reattached { run, .. } => StartAttempt::Reattached {
            run_id: Uuid::parse_str(&run.id).ok(),
        },
        StartOutcome::Pending { reason, .. } => StartAttempt::Pending { reason },
        StartOutcome::AlreadyStarted => StartAttempt::AlreadyStarted,
    }
}

/// Open (or read back) the pending `tranches.review` gate for a completed tranche.
///
/// The driver **requests**, never approves: the gate is inserted `pending` with no
/// `approval_decision` row, and the evidence it evaluated is recorded on `meta`. A distinct
/// human approver decides the gate; only then can `tranches.review` record the review.
async fn request_review(
    pool: &PgPool,
    tenant: TenantId,
    programme_id: Uuid,
    tranche: &TrancheRow,
    members: &[MemberRow],
) -> Result<ReviewOutcome, DriverError> {
    let gate = conveyor_actions::spine::TRANCHE_REVIEW_GATE;
    let target = conveyor_actions::spine::tranche_review_target(tranche.id);
    let mut tx = begin_scoped(pool, tenant).await?;
    // Serialise two concurrent passes on the same tranche so the read-then-insert below cannot
    // open a second pending gate.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))")
        .bind(format!(
            "tranche-review:{}:{}",
            tenant.as_uuid(),
            tranche.id
        ))
        .execute(&mut *tx)
        .await?;
    // Any existing gate of the current round for this exact target counts: a pending gate is the
    // request already open, an approved gate is waiting for the reviewer to record the review, and
    // a rejected gate is a human decision the driver must not re-ask on every tick. A gate of an
    // earlier round is one `tranches.review` refuses, so it is not a request for this one.
    let floor = conveyor_store::spine::tranche_gate_floor_tx(&mut tx, tenant, tranche.id)
        .await
        .map_err(|error| match error {
            conveyor_store::spine::PlanStoreError::Database(error) => DriverError::Database(error),
            other => DriverError::Store(format!("tranches.review gate: {other}")),
        })?;
    let existing: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT id, status
           FROM approval
          WHERE tenant_id = $1 AND gate = $2 AND meta->>'target' = $3
            AND ($4::timestamptz IS NULL OR created_at >= $4)
          ORDER BY (status IN ('pending', 'approved')) DESC, created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(gate)
    .bind(&target)
    .bind(floor)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some((approval_id, status)) = existing {
        tx.commit().await?;
        return Ok(ReviewOutcome::AlreadyRequested {
            approval_id,
            status,
        });
    }
    let projects: Vec<Value> = members
        .iter()
        .map(|member| {
            json!({
                "id": member.id.to_string(),
                "key": member.key,
                "status": member.status,
            })
        })
        .collect();
    let mut input = approval_store::NewApproval::new(gate, "gate");
    input.requested_by = None;
    input.meta = json!({
        "target": target,
        "tranche_id": tranche.id.to_string(),
        "programme_id": programme_id.to_string(),
        "tranche_number": tranche.number,
        "proposed_answer": "continue",
        "description": format!(
            "Tranche {} ({}): every member project is complete; request the end-of-tranche \
             review. A distinct approver decides; the driver never approves.",
            tranche.number, tranche.name
        ),
        "tranche_review_evidence": {
            "tranche_id": tranche.id.to_string(),
            "tranche_number": tranche.number,
            "projects": projects,
            "all_projects_complete": true,
            "exit_criteria": tranche.exit_criteria,
            "exit_criteria_evaluated": false,
            "note": "exit criteria are declared on the tranche and not machine-evaluated; \
                     every member project is closed or archived",
        }
    });
    let approval = approval_store::insert_approval_tx(&mut tx, tenant, &input)
        .await
        .map_err(|error| match error {
            approval_store::ApprovalStoreError::Database(error) => DriverError::Database(error),
            other => DriverError::Store(format!("tranches.review gate: {other}")),
        })?;
    tx.commit().await?;
    Ok(ReviewOutcome::Requested {
        approval_id: approval.id,
    })
}

/// Topological order over the member projects' prerequisite edges, tiebroken by `(key, id)`.
///
/// Only edges whose both ends are members order the sequence; a prerequisite outside the
/// tranche gates readiness but has no position in it. A cycle cannot exist (the store refuses
/// one at insert); if one ever reached here the unplaced members are appended in key order
/// rather than dropped.
fn order_members(members: &[MemberRow], prerequisites: &[PrerequisiteRow]) -> Vec<Uuid> {
    let member_ids: BTreeSet<Uuid> = members.iter().map(|member| member.id).collect();
    let mut indegree: HashMap<Uuid, usize> = members.iter().map(|member| (member.id, 0)).collect();
    let mut dependents: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for edge in prerequisites {
        if member_ids.contains(&edge.to_project) && member_ids.contains(&edge.from_project) {
            *indegree.entry(edge.to_project).or_default() += 1;
            dependents
                .entry(edge.from_project)
                .or_default()
                .push(edge.to_project);
        }
    }
    let mut ready: BTreeSet<(String, Uuid)> = members
        .iter()
        .filter(|member| indegree.get(&member.id).copied().unwrap_or(0) == 0)
        .map(|member| (member.key.clone(), member.id))
        .collect();
    let mut order: Vec<Uuid> = Vec::with_capacity(members.len());
    while let Some((_, id)) = ready.pop_first() {
        order.push(id);
        for next in dependents.get(&id).into_iter().flatten() {
            if let Some(degree) = indegree.get_mut(next) {
                *degree = degree.saturating_sub(1);
                if *degree == 0
                    && !order.contains(next)
                    && let Some(member) = members.iter().find(|member| member.id == *next)
                {
                    ready.insert((member.key.clone(), *next));
                }
            }
        }
    }
    if order.len() < members.len() {
        let mut rest: Vec<&MemberRow> = members
            .iter()
            .filter(|member| !order.contains(&member.id))
            .collect();
        rest.sort_by(|a, b| a.key.as_str().cmp(b.key.as_str()).then(a.id.cmp(&b.id)));
        order.extend(rest.into_iter().map(|member| member.id));
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(key: &str) -> MemberRow {
        MemberRow {
            id: Uuid::now_v7(),
            key: key.to_owned(),
            status: "active".to_owned(),
            start_state: None,
            start_attempted_at: None,
        }
    }

    fn edge(from: &MemberRow, to: &MemberRow) -> PrerequisiteRow {
        PrerequisiteRow {
            from_project: from.id,
            from_key: from.key.clone(),
            from_status: "active".to_owned(),
            from_meta: json!({}),
            to_project: to.id,
        }
    }

    #[test]
    fn a_prerequisite_orders_before_its_dependent() {
        let b = member("B");
        let z = member("Z");
        let a_late = member("A-LATE");
        let members = vec![a_late.clone(), b.clone(), z.clone()];
        let edges = vec![edge(&z, &a_late), edge(&a_late, &b)];
        let order = order_members(&members, &edges);
        assert_eq!(order, vec![z.id, a_late.id, b.id]);
    }

    #[test]
    fn independent_members_order_by_key() {
        let c = member("C");
        let a = member("A");
        let b = member("B");
        let members = vec![c.clone(), a.clone(), b.clone()];
        let order = order_members(&members, &[]);
        assert_eq!(order, vec![a.id, b.id, c.id]);
    }

    #[test]
    fn an_edge_outside_the_tranche_does_not_order_members() {
        let a = member("A");
        let b = member("B");
        let outside = MemberRow {
            id: Uuid::now_v7(),
            key: "OUT".to_owned(),
            status: "active".to_owned(),
            start_state: None,
            start_attempted_at: None,
        };
        let members = vec![a.clone(), b.clone()];
        let edges = vec![edge(&outside, &b)];
        let order = order_members(&members, &edges);
        assert_eq!(order, vec![a.id, b.id]);
    }
}
