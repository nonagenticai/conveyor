//! Runs: create, read and transition.
//!
//! The database enforces *one live run per card* with a partial unique index; the transition
//! table lives in `conveyor_domain::run`. `transition_run_tx` reads the row `FOR UPDATE`,
//! asks the domain, then writes with the old status still in the `WHERE` — so a status that
//! moved underneath cannot be overwritten even if the row lock were somehow lost.

use std::collections::HashSet;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use conveyor_domain::{Run, RunError, RunStatus, TenantId};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::parent::{Parent, ParentError, ensure_optional_parent_tx, ensure_parent_tx};
use crate::version_of;

/// The parent row read `FOR UPDATE` before a child is created:
/// `(card_id, depth, status, job_binding_id, release_hash, kind, scenario_keys,
/// work_package_spec_version)`.
type ParentRow = (
    Option<Uuid>,
    i32,
    String,
    Option<Uuid>,
    Option<String>,
    String,
    Vec<String>,
    Option<i64>,
);

/// The sort of work a run executes.
///
/// The kind is explicit because it decides whether a job binding is owed. A [`RunKind::Job`] run
/// executes a card's work package and may not exist without its binding and pinned release
/// (SPEC_V2 §4.4); a project, process or workflow run has its own path and may stay unbound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunKind {
    /// A card's work-package run; always bound.
    Job,
    /// A plain (non-job) project run; it may stay unbound.
    Project,
    /// A `process_runs.start` run; bound only when the caller names a binding (T16).
    Process,
    /// A workflow run; a child inherits its parent's binding.
    Workflow,
}

impl RunKind {
    /// Every kind, in the stored vocabulary's order.
    pub const ALL: [RunKind; 4] = [
        RunKind::Job,
        RunKind::Project,
        RunKind::Process,
        RunKind::Workflow,
    ];

    /// The stored `run.kind`.
    pub fn as_str(self) -> &'static str {
        match self {
            RunKind::Job => "job",
            RunKind::Project => "project",
            RunKind::Process => "process",
            RunKind::Workflow => "workflow",
        }
    }
}

impl FromStr for RunKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == value)
            .ok_or_else(|| format!("unknown run.kind {value:?}"))
    }
}

/// A run to create.
#[derive(Clone, Debug)]
pub struct NewRun {
    /// The card this run executes, when it is card-scoped.
    pub card_id: Option<Uuid>,
    /// The owning project.
    pub project_id: Uuid,
    /// The attempt number; `1` unless a caller is replaying an attempt.
    pub attempt: i32,
    /// A correlation id linking the run to its trigger.
    pub correlation_id: Option<Uuid>,
    /// The published process version this run executes, when it is process-driven.
    pub process_id: Option<Uuid>,
    /// The caller-supplied run inputs (`process_runs.start`); `{}` for an ordinary run.
    pub inputs: serde_json::Value,
    /// The capability the run executes under (D22/§17). `None` until S15 fills the resolver.
    pub capability_id: Option<Uuid>,
    /// The capability agent configuration the run was resolved against; `None` with the capability.
    pub capability_agent_id: Option<Uuid>,
    /// The run that started this one; `None` for a card/project ROOT (0033).
    pub parent_run_id: Option<Uuid>,
    /// The `process_step` that started this child, when the parent is a PROCESS run; required
    /// whenever `parent_run_id` is set and the parent is a process.
    pub step_id: Option<Uuid>,
    /// The `run_step` that started this child, when the parent is a WORKFLOW run (0037). Exactly
    /// one of `step_id` / `workflow_step_id` is set on a child.
    pub workflow_step_id: Option<Uuid>,
    /// 0 for a root, `parent.depth + 1` below. The database allows 0..=3.
    pub depth: i32,
    /// The process version the run pinned (CONTRACT §21); `1` for a non-process run.
    pub process_version: i64,
    /// The sort of work this run executes. A [`RunKind::Job`] run must name its binding; the
    /// other kinds may stay unbound.
    pub kind: RunKind,
    /// The job binding this run names (T0, §4.4). `None` for a run with no organisation pin.
    pub job_binding_id: Option<Uuid>,
    /// The release the caller claims the binding pins. Must equal the binding's pin; the store
    /// refuses a mismatch `409 job_binding_stale` before the INSERT.
    pub release_hash: Option<String>,
}

impl NewRun {
    /// A first attempt for `project` (optionally on `card`).
    pub fn new(project_id: Uuid, card_id: Option<Uuid>) -> Self {
        Self {
            card_id,
            project_id,
            attempt: 1,
            correlation_id: None,
            process_id: None,
            inputs: serde_json::Value::Object(serde_json::Map::new()),
            capability_id: None,
            capability_agent_id: None,
            parent_run_id: None,
            step_id: None,
            workflow_step_id: None,
            depth: 0,
            process_version: 1,
            // The default is the plain project run; only the card and process paths declare a
            // job/process/workflow kind.
            kind: RunKind::Project,
            job_binding_id: None,
            release_hash: None,
        }
    }
}

/// Why a run operation failed.
#[derive(Debug, thiserror::Error)]
pub enum RunStoreError {
    /// No such run in this tenant.
    #[error("the run does not exist in this tenant")]
    NotFound,
    /// The card already has a live run (`uq_run_live`).
    #[error("the card already has a live run")]
    LiveRunExists,
    /// The domain refused the transition.
    #[error(transparent)]
    Illegal(#[from] RunError),
    /// The run was abandoned; an abandoned run is terminal and refuses every later transition
    /// (`409 run_abandoned`, MECH.3.2).
    #[error("the run was abandoned and refuses later transitions")]
    RunAbandoned,
    /// A stored vocabulary value no longer parses.
    #[error("the database holds run.status = {0:?}, which the domain does not know")]
    UnknownStatus(String),
    /// A referenced parent (`card_id`, `project_id`) does not exist in this tenant.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// The parent named for a child is absent or not live.
    #[error("the parent run is not live")]
    ParentNotLive,
    /// A child must run on its parent's card — the card is the work package.
    #[error("a child run must be on the same card as its parent")]
    ChildCardMismatch,
    /// The run tree is at most four levels (`depth` 0..=3).
    #[error("the run tree is at most 3 levels deep")]
    DepthExceeded,
    /// A child names no `process_step`; the parent alone is not a tree edge.
    #[error("a child run must name the process step that started it")]
    ChildWithoutStep,
    /// A child named BOTH a process step and a workflow step; exactly one is the edge.
    #[error("a child run names both a process step and a workflow step")]
    ChildStepAmbiguous,
    /// The named `process_step` does not exist in this tenant.
    #[error("the process step does not exist in this tenant")]
    StepNotFound,
    /// The `(parent, step)` already has a live child (`uq_run_child_live`).
    #[error("the parent step already has a live child run")]
    LiveChildExists,
    /// The `(parent, step, attempt)` already exists (`uq_run_child_attempt`).
    #[error("the parent step already has a run at that attempt")]
    ChildAttemptExists,
    /// The run's terminal memory row could not be written (S21 step 6).
    #[error("the run's memory row could not be written: {0}")]
    Memory(#[from] crate::memory::MemoryStoreError),
    /// The run named a retired (or draft) binding, or a release that is not its pin
    /// (`409 job_binding_stale`, SPEC_V2 §4.4).
    #[error(
        "job_binding_stale: the binding pins release {binding_hash:?} but the run requested \
         {requested_hash:?}"
    )]
    JobBindingStale {
        /// The release hash the binding pins.
        binding_hash: String,
        /// The hash the caller named (the binding's own when the caller named none).
        requested_hash: String,
    },
    /// A run that names a release must name the binding that pins it.
    #[error("a run that names a release must name its job binding")]
    ReleaseWithoutBinding,
    /// A job run did not name the binding — and therefore the release pin — it executes under
    /// (`422 binding_required`, SPEC_V2 §4.4). Refused before the INSERT.
    #[error("a job run must name its job binding and pinned release")]
    BindingRequired,
    /// A job run did not name the card whose work package it executes (`422 card_required`,
    /// SPEC_V2 §5.1, v1-p5-5). Refused before the INSERT.
    #[error("a job run must name the card whose work package it executes")]
    CardRequired,
    /// The card already holds [`RUN_REPEAT_MAX_FAILURES`] terminal failed runs of the same
    /// process inside [`RUN_REPEAT_WINDOW_SECS`] (`409 run_repeat_exhausted`, #1606 P2). The
    /// live loop this refuses created 573 runs of one process on one card in 27 minutes.
    #[error(
        "the card already has {failures} terminal failed runs of this process in the last \
         {window_secs}s"
    )]
    RepeatExhausted {
        /// How many terminal failed runs the window holds.
        failures: i64,
        /// The window the count covers, in seconds.
        window_secs: i64,
    },
    /// A stored `run.kind` the store does not know.
    #[error("the database holds run.kind = {0:?}, which the store does not know")]
    UnknownKind(String),
    /// The run names a capability that is not published (`409 capability_not_ready`).
    #[error("capability {id} is {status}, not active; work starts on a published capability")]
    CapabilityNotActive {
        /// The capability the run, its agent or its binding names.
        id: Uuid,
        /// The status it has now.
        status: String,
    },
    /// The run already executes under a different capability/agent than the binding names.
    #[error("the run already executes under a different executor configuration")]
    ExecutorMismatch,
    /// The named binding does not exist in this tenant.
    #[error("the job binding does not exist in this tenant")]
    BindingNotFound,
    /// The organisation spine refused the binding lookup.
    #[error(transparent)]
    Organisation(Box<crate::organisation::OrganisationStoreError>),
    /// The step bookkeeping the failure/cancel path also owes (one run tree is one unit of
    /// work, so failing a run skips its queued steps and cancels its live descendants).
    #[error(transparent)]
    Process(#[from] crate::process::ProcessStoreError),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl From<crate::organisation::OrganisationStoreError> for RunStoreError {
    fn from(error: crate::organisation::OrganisationStoreError) -> Self {
        use crate::organisation::OrganisationStoreError as Organisation;
        match error {
            Organisation::StaleRelease {
                binding_hash,
                requested_hash,
            } => RunStoreError::JobBindingStale {
                binding_hash,
                requested_hash,
            },
            Organisation::NotFound("binding") => RunStoreError::BindingNotFound,
            Organisation::Database(error) => RunStoreError::Database(error),
            other => RunStoreError::Organisation(Box::new(other)),
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct RunRow {
    id: Uuid,
    card_id: Option<Uuid>,
    project_id: Uuid,
    status: String,
    attempt: i32,
    error_class: Option<String>,
    error_message: Option<String>,
    started_at: Option<chrono::DateTime<chrono::Utc>>,
    finished_at: Option<chrono::DateTime<chrono::Utc>>,
    version: i64,
    parent_run_id: Option<Uuid>,
    step_id: Option<Uuid>,
    depth: i32,
    process_version: i64,
}

impl TryFrom<RunRow> for Run {
    type Error = RunStoreError;
    fn try_from(row: RunRow) -> Result<Self, Self::Error> {
        let status = RunStatus::from_str(&row.status)
            .map_err(|_| RunStoreError::UnknownStatus(row.status))?;
        Ok(Self {
            id: row.id,
            card_id: row.card_id,
            project_id: row.project_id,
            status,
            attempt: row.attempt,
            error_class: row.error_class,
            error_message: row.error_message,
            started_at: row.started_at,
            finished_at: row.finished_at,
            version: version_of(row.version),
        })
    }
}

const COLUMNS: &str = "id, card_id, project_id, status, attempt, error_class, error_message, \
                       started_at, finished_at, version, parent_run_id, step_id, depth, \
                       process_version, workflow_step_id, job_binding_id, release_hash, \
                       executor_kind, scenario_keys, work_package_spec_version";

/// One run row together with its position in the run tree (0033).
///
/// [`Run`] is the domain aggregate and deliberately carries no tree state; a caller that needs
/// the edge or the depth (a child's `parent_run_id`, the depth the insert derived) reads them
/// here.
#[derive(Clone, Debug)]
pub struct RunNode {
    /// The domain value.
    pub run: Run,
    /// The run that started this one; `None` for a ROOT.
    pub parent_run_id: Option<Uuid>,
    /// The `process_step` that started this child; `None` on a ROOT.
    pub step_id: Option<Uuid>,
    /// 0 for a root, `parent.depth + 1` below (the database allows 0..=3).
    pub depth: i32,
    /// The process version the run pinned.
    pub process_version: i64,
}

impl TryFrom<RunRow> for RunNode {
    type Error = RunStoreError;
    fn try_from(row: RunRow) -> Result<Self, Self::Error> {
        let parent_run_id = row.parent_run_id;
        let step_id = row.step_id;
        let depth = row.depth;
        let process_version = row.process_version;
        Ok(Self {
            run: Run::try_from(row)?,
            parent_run_id,
            step_id,
            depth,
            process_version,
        })
    }
}

/// Read one run with its position in the run tree.
pub async fn get_run_node_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<RunNode>, RunStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM run WHERE tenant_id = $1 AND id = $2");
    let row: Option<RunRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    row.map(RunNode::try_from).transpose()
}

/// The output of a run's last SUCCEEDED step, when it has one.
///
/// This is the value a `call` step hands its parent: a child process's final step output (or a
/// child workflow's final node output) is the work the child produced, and `run` itself carries
/// no output column — the trace is the record. A run with no succeeded step answers `None`, and
/// the parent records a child result without an output rather than inventing one.
pub async fn last_step_output_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<serde_json::Value>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT output FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND status = 'succeeded'
          ORDER BY position DESC, attempt DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await
}

/// The error text and resolved input of a run's last failed step, when one exists.
///
/// A failed workflow child records the typed refusal code (`needs_split`, `shape_invalid`,
/// `convergence_failed`, …) on its failed `run_step.error`, while the run row carries only the
/// generic `workflow_failed` message. Its failed row's input also holds the refusal detail (the
/// convergence document naming the failed sentences). A parent `call` step reads this so the
/// child's typed code and detail reach the parent's step error and the run's `error_message`.
pub async fn last_step_failure_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<(String, serde_json::Value)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT error, input FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND status = 'failed' AND error IS NOT NULL
          ORDER BY position DESC, attempt DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await
}

/// One `run` row with the read projection's sort key.
///
/// [`Run`] is the domain value and carries no `created_at`; the list projection sorts and
/// pages on it, so it travels beside the value rather than being tacked onto the aggregate.
#[derive(Clone, Debug)]
pub struct RunRecord {
    /// The domain value.
    pub run: Run,
    /// The process step that started this run, when it is a child of a process parent.
    pub process_step_id: Option<Uuid>,
    /// The workflow node that started this run, when it is a child of a workflow parent (0037).
    pub workflow_step_id: Option<Uuid>,
    /// The job binding this run pinned (T0, §4.4).
    pub job_binding_id: Option<Uuid>,
    /// The release the binding pinned (T18-3c).
    pub release_hash: Option<String>,
    /// The executor kind pinned when the run was created (T18-3c).
    pub executor_kind: Option<String>,
    /// When the row was created (the page's sort key).
    pub created_at: DateTime<Utc>,
    /// The §5.8 scenario plan the run executes (conveyor#1099).
    pub scenario_keys: Vec<String>,
    /// The `work_package_spec.version` the plan was taken from; `None` for a non-work package.
    pub work_package_spec_version: Option<i64>,
}

#[derive(Debug, sqlx::FromRow)]
struct RunRecordRow {
    id: Uuid,
    card_id: Option<Uuid>,
    project_id: Uuid,
    status: String,
    attempt: i32,
    error_class: Option<String>,
    error_message: Option<String>,
    started_at: Option<DateTime<Utc>>,
    finished_at: Option<DateTime<Utc>>,
    version: i64,
    /// The `run.step_id` edge (a process parent's step).
    step_id: Option<Uuid>,
    /// The `run.workflow_step_id` edge (a workflow parent's node, 0037).
    workflow_step_id: Option<Uuid>,
    /// The organisation pin (T18-3c).
    job_binding_id: Option<Uuid>,
    /// The release the binding pinned (T18-3c).
    release_hash: Option<String>,
    /// The executor kind pinned at creation (T18-3c).
    executor_kind: Option<String>,
    created_at: DateTime<Utc>,
    /// The run's §5.8 scenario plan (conveyor#1099).
    scenario_keys: Vec<String>,
    /// The spec version the plan was taken from.
    work_package_spec_version: Option<i64>,
}

impl TryFrom<RunRecordRow> for RunRecord {
    type Error = RunStoreError;
    fn try_from(row: RunRecordRow) -> Result<Self, Self::Error> {
        let status = RunStatus::from_str(&row.status)
            .map_err(|_| RunStoreError::UnknownStatus(row.status))?;
        Ok(Self {
            run: Run {
                id: row.id,
                card_id: row.card_id,
                project_id: row.project_id,
                status,
                attempt: row.attempt,
                error_class: row.error_class,
                error_message: row.error_message,
                started_at: row.started_at,
                finished_at: row.finished_at,
                version: version_of(row.version),
            },
            process_step_id: row.step_id,
            workflow_step_id: row.workflow_step_id,
            job_binding_id: row.job_binding_id,
            release_hash: row.release_hash,
            executor_kind: row.executor_kind,
            created_at: row.created_at,
            scenario_keys: row.scenario_keys,
            work_package_spec_version: row.work_package_spec_version,
        })
    }
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

fn constraint_of(error: &sqlx::Error) -> Option<&str> {
    error
        .as_database_error()
        .and_then(|database| database.constraint())
}

/// Refuse work on a capability that is not `active`: one named directly, one a capability agent
/// belongs to, or one a job binding names. Work that names none passes.
///
/// The rows stay share-locked until the caller's transaction ends, so an edit of the capability
/// ([`crate::capability::update_capability_tx`]) and the start of a run on it are one after the
/// other: the edit sees the run, or the run sees the edited status.
pub async fn ensure_capabilities_active_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capabilities: &[Uuid],
    agents: &[Uuid],
    binding: Option<Uuid>,
) -> Result<(), RunStoreError> {
    if capabilities.is_empty() && agents.is_empty() && binding.is_none() {
        return Ok(());
    }
    let rows: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT c.id, c.status
           FROM capability c
          WHERE c.tenant_id = $1
            AND (c.id = ANY($2)
                 OR c.id IN (SELECT a.capability_id FROM capability_agent a
                              WHERE a.tenant_id = $1 AND a.id = ANY($3))
                 OR c.id IN (SELECT b.capability_id FROM job_binding b
                              WHERE b.tenant_id = $1 AND b.id = $4)
                 OR c.id IN (SELECT a.capability_id
                               FROM job_binding b
                               JOIN capability_agent a
                                 ON a.tenant_id = b.tenant_id AND a.id = b.capability_agent_id
                              WHERE b.tenant_id = $1 AND b.id = $4))
          ORDER BY c.id
            FOR SHARE OF c",
    )
    .bind(tenant.as_uuid())
    .bind(capabilities)
    .bind(agents)
    .bind(binding)
    .fetch_all(&mut *conn)
    .await?;
    match rows.into_iter().find(|(_, status)| status != "active") {
        Some((id, status)) => Err(RunStoreError::CapabilityNotActive { id, status }),
        None => Ok(()),
    }
}

/// Whether a run is still queued and may start: `false` when it is not queued.
///
/// A run that waited in the queue is new work until it starts, so the capabilities it names are
/// active here too ([`RunStoreError::CapabilityNotActive`]). The run row is locked before the
/// capability rows, as [`insert_child_run_tx`] does, and stays locked until the caller's
/// transaction ends: a run found queued here is still queued at the caller's transition. An edit
/// of a capability locks no run row, so the two never wait for each other in a circle.
pub async fn ensure_queued_run_may_start_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<bool, RunStoreError> {
    let named: Option<(Option<Uuid>, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "SELECT capability_id, capability_agent_id, job_binding_id
           FROM run
          WHERE tenant_id = $1 AND id = $2 AND status = 'queued'
            FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((capability, agent, binding)) = named else {
        return Ok(false);
    };
    ensure_capabilities_active_tx(
        &mut *conn,
        tenant,
        capability.as_slice(),
        agent.as_slice(),
        binding,
    )
    .await?;
    Ok(true)
}

/// Insert a queued run inside the caller's scoped transaction.
///
/// `project_id` is required and resolved in the caller's tenant; `card_id` is optional and
/// resolved when present (CONTRACT §2 — the FK alone does not enforce tenancy).
///
/// A run that names a `job_binding_id` resolves its pin HERE, before the INSERT: a retired or
/// draft binding, or a `release_hash` that is not the binding's pin, is
/// [`RunStoreError::JobBindingStale`] and nothing is written (SPEC_V2 §4.4, T0 P2.2). A
/// [`RunKind::Job`] run with no binding is likewise refused
/// [`RunStoreError::BindingRequired`] before any write; the database CHECK is the second door.
/// A [`RunKind::Job`] run with no card is refused [`RunStoreError::CardRequired`] the same way:
/// the card is the work package the run executes (SPEC_V2 §5.1, v1-p5-5).
///
/// A run that names a capability, directly or through its agent or binding, starts only while
/// that capability is active ([`RunStoreError::CapabilityNotActive`]).
pub async fn insert_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewRun,
) -> Result<Run, RunStoreError> {
    // The job path owes its binding: a card's work package cannot run without the release its
    // binding pins, and this refusal runs before the parent lookups and the INSERT.
    if input.kind == RunKind::Job && input.job_binding_id.is_none() {
        return Err(RunStoreError::BindingRequired);
    }
    // The same path owes its card: a job run executes a work package, so a cardless job run is
    // no work at all. Refused before the parent lookups, the binding lookup and the INSERT.
    if input.kind == RunKind::Job && input.card_id.is_none() {
        return Err(RunStoreError::CardRequired);
    }
    // #1606 P2 — one failure signature is not re-bought. A ROOT run that pins a process on a
    // card is the door every process start uses (`process_runs.start`, and the coach's error
    // loop through it); children go through `insert_child_run_tx`, and `runs.create`, workflow
    // roots and `projects.execute` pin no process. The predicate is kind-agnostic on purpose:
    // process roots are `RunKind::Process`, while pre-0096 rows (including the 598 coach
    // failures) are `project`; both carry `process_id`. The window is anchored on `finished_at`
    // — the failure time is what a repeat re-buys — and every failed-status writer sets it.
    if input.parent_run_id.is_none()
        && let (Some(card_id), Some(process_id)) = (input.card_id, input.process_id)
    {
        let failures: i64 = sqlx::query_scalar(
            "SELECT count(*)::bigint
               FROM run
              WHERE tenant_id = $1 AND card_id = $2 AND process_id = $3
                AND parent_run_id IS NULL
                AND status = 'failed'
                AND finished_at >= now() - make_interval(secs => $4::int)",
        )
        .bind(tenant.as_uuid())
        .bind(card_id)
        .bind(process_id)
        .bind(RUN_REPEAT_WINDOW_SECS)
        .fetch_one(&mut *conn)
        .await?;
        if failures >= RUN_REPEAT_MAX_FAILURES {
            return Err(RunStoreError::RepeatExhausted {
                failures,
                window_secs: i64::from(RUN_REPEAT_WINDOW_SECS),
            });
        }
    }
    ensure_parent_tx(conn, tenant, Parent::Project, input.project_id).await?;
    ensure_optional_parent_tx(conn, tenant, Parent::Card, input.card_id).await?;
    let (job_binding_id, release_hash, executor_kind) = match input.job_binding_id {
        Some(binding_id) => {
            let (id, hash, kind) = crate::organisation::resolve_binding_pin_tx(
                conn,
                tenant,
                binding_id,
                input.release_hash.as_deref(),
            )
            .await?;
            (Some(id), Some(hash), Some(kind))
        }
        None if input.release_hash.is_some() => return Err(RunStoreError::ReleaseWithoutBinding),
        None => (None, None, None),
    };
    ensure_capabilities_active_tx(
        &mut *conn,
        tenant,
        input.capability_id.as_slice(),
        input.capability_agent_id.as_slice(),
        job_binding_id,
    )
    .await?;
    let sql = format!(
        "INSERT INTO run (tenant_id, card_id, project_id, status, attempt, correlation_id,
                          process_id, inputs, capability_id, capability_agent_id,
                          parent_run_id, step_id, depth, process_version,
                          job_binding_id, release_hash, kind, executor_kind)
         VALUES ($1, $2, $3, 'queued', $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15,
                 $16, $17)
         RETURNING {COLUMNS}"
    );
    let row: RunRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.card_id)
        .bind(input.project_id)
        .bind(input.attempt)
        .bind(input.correlation_id)
        .bind(input.process_id)
        .bind(&input.inputs)
        .bind(input.capability_id)
        .bind(input.capability_agent_id)
        .bind(input.parent_run_id)
        .bind(input.step_id)
        .bind(input.depth)
        .bind(input.process_version)
        .bind(job_binding_id)
        .bind(release_hash.as_deref())
        .bind(input.kind.as_str())
        .bind(executor_kind.as_deref())
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                RunStoreError::LiveRunExists
            } else {
                RunStoreError::Database(error)
            }
        })?;
    row.try_into()
}

/// Pin a run's §5.8 scenario plan and the spec version it started from (conveyor#1099).
///
/// Called by the one bound-run creation path immediately after the INSERT, inside the same
/// transaction: the plan is a creation snapshot, and every later step is checked against it.
/// A child run inherits its parent's plan in [`insert_child_run_tx`], so this is never called
/// on a child. The database refuses a blank or duplicate key (`0118`'s CHECKs).
pub async fn set_run_plan_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    scenario_keys: &[String],
    work_package_spec_version: Option<i64>,
) -> Result<(), RunStoreError> {
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE run
            SET scenario_keys = $3, work_package_spec_version = $4, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(scenario_keys)
    .bind(work_package_spec_version)
    .fetch_optional(&mut *conn)
    .await?;
    if updated.is_none() {
        return Err(RunStoreError::NotFound);
    }
    Ok(())
}

/// The documented sentinel recorded in `run.started_by` when the system itself started the run
/// — a nil/service actor such as `wip.pull`'s delivery admission or a schedule — rather than a
/// person or an agent principal.
///
/// Distinct from `NULL`, which means "no starter recorded" (a run row created before 0338, or a
/// creation path that named no actor at all). `approval::record_decision_tx` and the meeting
/// writer treat both as "no person to exclude" and refuse neither, so the marker is data, not
/// a refusal: it lets an operator tell an intentionally system-started run from one that forgot
/// to record its starter. The row it names is the global `app_user` sentinel
/// `system:run-starter` (kind `service`, no membership, so it can never authenticate or decide
/// anything), ensured by [`set_run_started_by_tx`] so `run_started_by_fk` holds.
pub const SYSTEM_STARTER: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_51f5);

/// The deterministic `app_user.oidc_subject` of the [`SYSTEM_STARTER`] sentinel row.
const SYSTEM_STARTER_SUBJECT: &str = "system:run-starter";

/// Whether `started_by` names the system-starter sentinel rather than a person or an agent.
pub fn is_system_starter(started_by: Uuid) -> bool {
    started_by == SYSTEM_STARTER
}

/// Record who started (created) a run: the `runs.create` / `cards.assign` actor.
///
/// The delivery executor opens the review and merge gates on the run with `requested_by` set to
/// its own agent actor, so the gate's requester exclusion names no person. `approval::
/// record_decision_tx` reads this column to refuse a decision on a run-scoped development gate
/// by the run's starter (`gate_decider_is_starter`). Called in the creation transaction, so a
/// run never exists without its starter.
///
/// A nil actor is the system itself: it records [`SYSTEM_STARTER`] explicitly rather than
/// leaving `NULL` to pass silently. An agent principal records its own `app_user` id; the
/// person behind the agent is not carried by `HandlerCtx` (an agent acts as its own principal,
/// never a borrowed human), so that accountable person is not recorded on this path.
pub async fn set_run_started_by_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    started_by: Uuid,
) -> Result<(), RunStoreError> {
    let started_by = if started_by.is_nil() {
        SYSTEM_STARTER
    } else {
        started_by
    };
    if is_system_starter(started_by) {
        // `app_user` has no tenant column and no RLS; the sentinel is one global service row
        // shared by every tenant, written once and reused. No membership is granted.
        sqlx::query(
            "INSERT INTO app_user (id, oidc_subject, display_name, kind, status)
             VALUES ($1, $2, 'System starter', 'service', 'active')
             ON CONFLICT DO NOTHING",
        )
        .bind(SYSTEM_STARTER)
        .bind(SYSTEM_STARTER_SUBJECT)
        .execute(&mut *conn)
        .await?;
    }
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE run
            SET started_by = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(started_by)
    .fetch_optional(&mut *conn)
    .await?;
    if updated.is_none() {
        return Err(RunStoreError::NotFound);
    }
    Ok(())
}

/// Record who started a run that a process, a workflow or the GTM engine made (conveyor#4717).
///
/// `account` is the person or agent whose own call made the run; `None` is a service, whatever
/// account it acts for. An account is recorded also on a run under another run. A service records
/// the starter of the run above it, or, for a run of its own, [`SYSTEM_STARTER`].
///
/// A start does not fail on who made it: an account without an `app_user` row leaves the run
/// without a starter, as does a run above that records none.
pub async fn record_run_starter_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    account: Option<Uuid>,
) -> Result<(), RunStoreError> {
    let parent: Option<Option<Uuid>> =
        sqlx::query_scalar("SELECT parent_run_id FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(run_id)
            .fetch_optional(&mut *conn)
            .await?;
    let parent = parent.ok_or(RunStoreError::NotFound)?;
    if account.is_none() && parent.is_none() {
        return set_run_started_by_tx(conn, tenant, run_id, SYSTEM_STARTER).await;
    }
    sqlx::query(
        "UPDATE run
            SET started_by = CASE
                    WHEN $3::uuid IS NOT NULL THEN (SELECT id FROM app_user WHERE id = $3)
                    ELSE (SELECT above.started_by FROM run above
                           WHERE above.tenant_id = $1 AND above.id = $4)
                END,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(account)
    .bind(parent)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Record the external job reference a run's dispatched work returned (conveyor#2591 §5.3).
///
/// Updates `run.external_ref` and `updated_at` when the tenant owns the run, without touching
/// `version`: the ref is bookkeeping on the run's own work, not a caller precondition. Returns
/// whether a row matched (false when the tenant has no such run).
pub async fn set_external_ref_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    external_ref: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE run
            SET external_ref = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(external_ref)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// Insert a CHILD run under a live parent, inside the caller's scoped transaction.
///
/// The tree's rules are checked here and then enforced by the database: the parent must be
/// `queued | running | waiting_approval`, the child must be on the parent's card, the depth is
/// `parent.depth + 1` and may not pass 3 (`run.depth` CHECK), and `step_id` is required
/// (`run_parent_step_check`). The input's `parent_run_id`/`depth` are ignored — the parameter
/// and the parent's depth are authoritative.
///
/// The two partial unique indexes are mapped to their own errors rather than the root's
/// [`RunStoreError::LiveRunExists`]: a second live child for one `(parent, step)` is a refused
/// retry (`uq_run_child_live`), and a repeat of one attempt is `uq_run_child_attempt`.
pub async fn insert_child_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    parent_run_id: Uuid,
    input: &NewRun,
) -> Result<Run, RunStoreError> {
    // `FOR UPDATE` is what makes the parent's liveness and the child's insert one decision: a
    // concurrent `runs.cancel` (or the reaper) waits for this transaction, so a child can never
    // commit after its parent was cancelled — the insert then sees `cancelled` and refuses.
    let parent: Option<ParentRow> = sqlx::query_as(
        "SELECT card_id, depth, status, job_binding_id, release_hash, kind, scenario_keys,
                work_package_spec_version
           FROM run WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(parent_run_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((
        parent_card_id,
        parent_depth,
        parent_status,
        parent_binding,
        parent_release,
        parent_kind,
        parent_scenario_keys,
        parent_spec_version,
    )) = parent
    else {
        return Err(RunStoreError::NotFound);
    };
    let status = RunStatus::from_str(&parent_status)
        .map_err(|_| RunStoreError::UnknownStatus(parent_status))?;
    if status.is_terminal() {
        return Err(RunStoreError::ParentNotLive);
    }
    if input.card_id != parent_card_id {
        return Err(RunStoreError::ChildCardMismatch);
    }
    let depth = parent_depth.saturating_add(1);
    if depth > 3 {
        return Err(RunStoreError::DepthExceeded);
    }
    // The edge is one step of the PARENT's own kind: a process `call` names a `process_step`, a
    // workflow's procedure node names a `run_step` of the parent run (0037). A generic uuid was
    // refused before the fix, which is why a workflow could not start a process at all.
    let (step_id, workflow_step_id) = match (input.step_id, input.workflow_step_id) {
        (Some(_), Some(_)) => return Err(RunStoreError::ChildStepAmbiguous),
        (None, None) => return Err(RunStoreError::ChildWithoutStep),
        (Some(step_id), None) => {
            // The FK would accept another tenant's `process_step`; resolve it in scope first.
            let step_present: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM process_step WHERE tenant_id = $1 AND id = $2)",
            )
            .bind(tenant.as_uuid())
            .bind(step_id)
            .fetch_one(&mut *conn)
            .await?;
            if !step_present {
                return Err(RunStoreError::StepNotFound);
            }
            (Some(step_id), None)
        }
        (None, Some(workflow_step_id)) => {
            // A workflow step must be a row of THIS parent run, not merely an existing run_step.
            let step_present: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM run_step
                                 WHERE tenant_id = $1 AND id = $2 AND run_id = $3)",
            )
            .bind(tenant.as_uuid())
            .bind(workflow_step_id)
            .bind(parent_run_id)
            .fetch_one(&mut *conn)
            .await?;
            if !step_present {
                return Err(RunStoreError::StepNotFound);
            }
            (None, Some(workflow_step_id))
        }
    };
    ensure_parent_tx(conn, tenant, Parent::Project, input.project_id).await?;
    // A child is new work of its own: it names its own capability and agent. The parent's binding
    // was checked when the root started.
    ensure_capabilities_active_tx(
        &mut *conn,
        tenant,
        input.capability_id.as_slice(),
        input.capability_agent_id.as_slice(),
        None,
    )
    .await?;
    let sql = format!(
        "INSERT INTO run (tenant_id, card_id, project_id, status, attempt, correlation_id,
                          process_id, inputs, capability_id, capability_agent_id,
                          parent_run_id, step_id, workflow_step_id, depth, process_version,
                          job_binding_id, release_hash, kind, scenario_keys,
                          work_package_spec_version)
         VALUES ($1, $2, $3, 'queued', $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15,
                 $16, $17, $18, $19)
         RETURNING {COLUMNS}"
    );
    let row: RunRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.card_id)
        .bind(input.project_id)
        .bind(input.attempt)
        .bind(input.correlation_id)
        .bind(input.process_id)
        .bind(&input.inputs)
        .bind(input.capability_id)
        .bind(input.capability_agent_id)
        .bind(parent_run_id)
        .bind(step_id)
        .bind(workflow_step_id)
        .bind(depth)
        .bind(input.process_version)
        // The parent's pin is authoritative: a child cannot change the binding mid-tree, and
        // `input.job_binding_id`/`release_hash` are ignored exactly like `depth`. The kind is
        // copied for the same reason — a child IS the kind of work its parent started.
        .bind(parent_binding)
        .bind(parent_release.as_deref())
        .bind(parent_kind.as_str())
        // The plan is the parent's plan: a child executes inside the same work package and
        // cannot widen what the root run pinned. `input.scenario_keys`/spec version are ignored
        // for the same reason as the binding and the kind.
        .bind(&parent_scenario_keys)
        .bind(parent_spec_version)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if !is_unique_violation(&error) {
                return RunStoreError::Database(error);
            }
            match constraint_of(&error) {
                Some("uq_run_child_attempt" | "uq_run_child_attempt_workflow") => {
                    RunStoreError::ChildAttemptExists
                }
                Some("uq_run_child_live" | "uq_run_child_live_workflow") => {
                    RunStoreError::LiveChildExists
                }
                _ => RunStoreError::LiveRunExists,
            }
        })?;
    // The caller gets the domain value; the edge is on the returned row and in the input.
    Ok(RunNode::try_from(row)?.run)
}

/// Read one run inside the caller's scoped transaction.
pub async fn get_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<Run>, RunStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM run WHERE tenant_id = $1 AND id = $2");
    let row: Option<RunRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    row.map(Run::try_from).transpose()
}

/// Apply a run transition inside the caller's scoped transaction.
///
/// A terminal run is refused by the domain before any write. `started_at` is set by the
/// database clock on the transition to `running`; `finished_at` on the transition to a
/// terminal status. Both are `coalesce`d, so a replayed step does not overwrite the first
/// instant.
pub async fn transition_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    to: RunStatus,
) -> Result<Run, RunStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM run WHERE tenant_id = $1 AND id = $2 FOR UPDATE");
    let row: Option<RunRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_optional(&mut *conn)
        .await?;
    let run: Run = row.ok_or(RunStoreError::NotFound)?.try_into()?;
    let from = run.status;
    if from == RunStatus::Abandoned {
        return Err(RunStoreError::RunAbandoned);
    }
    let next = run.transition(to)?;

    let sql = format!(
        "UPDATE run
            SET status = $3, version = version + 1, updated_at = now(),
                started_at = CASE WHEN $3 = 'running'
                                  THEN coalesce(started_at, now()) ELSE started_at END,
                finished_at = CASE WHEN $3 IN ('succeeded', 'failed', 'cancelled', 'abandoned')
                                   THEN coalesce(finished_at, now()) ELSE finished_at END
          WHERE tenant_id = $1 AND id = $2 AND status = $4
         RETURNING {COLUMNS}"
    );
    let row: Option<RunRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .bind(next.status.as_str())
        .bind(from.as_str())
        .fetch_optional(&mut *conn)
        .await?;
    // The row was locked and the domain agreed; a zero-row write would mean the lock did not
    // hold, which is a bug rather than a business outcome.
    let is_root = row.as_ref().is_some_and(|row| row.parent_run_id.is_none());
    let run = row
        .map(Run::try_from)
        .transpose()?
        .ok_or(RunStoreError::NotFound)?;
    Box::pin(record_run_memory(conn, tenant, &run, is_root)).await?;
    Ok(run)
}

/// Abandon a live run: `queued | running | waiting_approval → abandoned` (MECH.3.2).
///
/// The abandoned status is terminal and refuses every later transition with
/// [`RunStoreError::RunAbandoned`]. The write goes through [`transition_run_tx`], so the domain
/// transition table, the status-guarded UPDATE, `finished_at` and the terminal memory row are
/// the same ones every other transition uses.
pub async fn abandon_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Run, RunStoreError> {
    transition_run_tx(conn, tenant, run_id, RunStatus::Abandoned).await
}

/// Record the run's terminal outcome in the card's work-package memory, then enqueue its
/// consolidation (S15; SPEC_V2 §6.6.4, §7.6; S21 step 6).
///
/// One `attempt`/`system` hot row per terminal **root** run of a card, written through
/// `store::memory::insert_memory_tx` in the caller's transaction: the row and the terminal status
/// commit together or not at all. A child run shares its parent's card and is part of the parent's
/// attempt (writing one row per child would crowd the card's hot rows), so it writes no row and
/// enqueues no consolidation; a card-less run has no work package and likewise writes no memory
/// row and enqueues no consolidation. A failed root run (card-less included) also records its
/// proposed execution lesson in the same transaction, before the card guard.
/// For a root run the consolidation job is keyed by the card and the triggering run
/// (`memory.consolidate:{card_id}:{run_id}`) with the consolidation identity in its payload, so
/// a new trigger arriving mid-flight is not swallowed and a retry reuses the same source_run.
async fn record_run_memory(
    conn: &mut PgConnection,
    tenant: TenantId,
    run: &Run,
    is_root: bool,
) -> Result<(), RunStoreError> {
    if !run.status.is_terminal() {
        return Ok(());
    }
    if is_root && run.status == RunStatus::Failed {
        crate::lesson::record_execution_tx(
            conn,
            tenant,
            crate::lesson::NewExecutionLesson {
                run_id: run.id,
                card_id: run.card_id,
                programme_id: None,
                statement: String::new(),
                recorded_by: None,
                proposer_kind: Some("service".to_owned()),
                meta: serde_json::json!({
                    "trigger": "failed_run",
                    "run_id": run.id,
                    "status": run.status.as_str(),
                    "error_class": run.error_class,
                }),
            },
        )
        .await
        .map_err(|error| match error {
            crate::lesson::LessonStoreError::Database(error) => RunStoreError::Database(error),
            other => RunStoreError::Database(sqlx::Error::Protocol(other.to_string())),
        })?;
    }
    let Some(card_id) = run.card_id else {
        // A project-scoped run has no work package.
        return Ok(());
    };
    if is_root {
        let body = run_memory_body(run);
        let capability_id: Option<Uuid> =
            sqlx::query_scalar("SELECT capability_id FROM run WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(run.id)
                .fetch_optional(&mut *conn)
                .await?
                .flatten();
        crate::memory::insert_memory_tx(
            conn,
            tenant,
            &crate::memory::NewMemory {
                card_id,
                run_id: Some(run.id),
                capability_id,
                kind: conveyor_domain::memory::MemoryKind::Attempt,
                source: conveyor_domain::memory::MemorySource::System,
                body: &body,
                supersedes_id: None,
                supersedes_reason: None,
                meta: serde_json::json!({
                    "run_id": run.id,
                    "status": run.status.as_str(),
                    "error_class": run.error_class,
                }),
                client_key: None,
            },
        )
        .await?;
        // This block runs for a root run only: a child run shares its parent's card and is
        // part of the parent's attempt, so it writes no memory row and enqueues no
        // consolidation job of its own (CONTRACT §24).
        let _ =
            crate::memory::enqueue_consolidation_tx(conn, tenant, card_id, run.id, Some(run.id))
                .await?;
    }
    Ok(())
}

/// Write the terminal memory row for a run whose terminal status a **sweep** wrote directly,
/// outside `transition_run_tx` / `fail_run_tx` / `cancel_run_tx` (S21 step 6).
///
/// Both reapers (`run.reap` and the process `process.step` sweep) fail runs with one bulk
/// statement. The row and its card's consolidation job still belong to the same transaction, so
/// they read the row back here and reuse the one writer. A run that vanished or is not terminal
/// writes nothing; a failed card-less root run still records its execution lesson but writes no
/// memory row and enqueues no consolidation job, exactly as the transition helpers behave.
pub(crate) async fn record_run_memory_for_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<(), RunStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM run WHERE tenant_id = $1 AND id = $2");
    let row: Option<RunRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(row) = row else {
        return Ok(());
    };
    let is_root = row.parent_run_id.is_none();
    let run: Run = row.try_into()?;
    Box::pin(record_run_memory(conn, tenant, &run, is_root)).await
}

/// The one-line body of a run's attempt row: what the next run on the card needs to know.
///
/// Kept short on purpose — the hot rows are rendered into the next prompt, so the body is the
/// fact, never a transcript. The cap is far below `domain::memory::MAX_BODY_CHARS` (16 KiB).
fn run_memory_body(run: &Run) -> String {
    let mut body = format!(
        "run {} attempt {} {}",
        run.id,
        run.attempt,
        run.status.as_str()
    );
    if let Some(class) = &run.error_class {
        body.push_str(": ");
        body.push_str(class);
        if let Some(message) = &run.error_message {
            body.push_str(" — ");
            body.push_str(message);
        }
    }
    body.chars().take(2_000).collect()
}

/// The process a run executes, if any. The domain `Run` value carries no process id (it is a
/// lifecycle aggregate), so an action that must know whether the executor owns the run asks here.
pub async fn process_of_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<Uuid>, RunStoreError> {
    let row: Option<Option<Uuid>> =
        sqlx::query_scalar("SELECT process_id FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(run_id)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row.flatten())
}

/// Fail a run and record why. `None` means the row is absent or already terminal.
///
/// The guard is `NOT terminal`, not version-based (CONTRACT §3: a status transition is
/// status-guarded). It deliberately admits `queued` as well as `running`: a run whose
/// `run.execute` job died before it started has to be fail-closed too, or the card's live-run
/// slot would be held by a run nobody is executing.
pub async fn fail_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    error_class: Option<&str>,
    error_message: Option<&str>,
) -> Result<Option<Run>, RunStoreError> {
    let sql = format!(
        "UPDATE run
            SET status = 'failed', error_class = $3, error_message = $4,
                version = version + 1, updated_at = now(),
                finished_at = coalesce(finished_at, now())
          WHERE tenant_id = $1 AND id = $2
            AND status NOT IN ('succeeded', 'failed', 'cancelled', 'abandoned')
        RETURNING {COLUMNS}"
    );
    let row: Option<RunRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .bind(error_class)
        .bind(error_message)
        .fetch_optional(&mut *conn)
        .await?;
    if row.is_none() {
        // An abandoned run refuses the transition with its own refusal, not the quiet `None`
        // every other terminal status returns (MECH.3.2).
        let status: Option<String> =
            sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(run_id)
                .fetch_optional(&mut *conn)
                .await?;
        if status.as_deref() == Some("abandoned") {
            return Err(RunStoreError::RunAbandoned);
        }
    }
    let is_root = row.as_ref().is_some_and(|row| row.parent_run_id.is_none());
    let run = row.map(Run::try_from).transpose()?;
    if let Some(run) = &run {
        // The run tree is one unit of work on the failure path too: a live child under a failed
        // root would keep running (and holding `uq_run_child_live`) for a parent nobody waits
        // for, and the root's own queued steps would read as "still to do" forever.
        crate::process::skip_queued_run_steps_tx(conn, tenant, run.id).await?;
        cancel_descendants_tx(conn, tenant, run.id).await?;
        Box::pin(record_run_memory(conn, tenant, run, is_root)).await?;
    }
    Ok(run)
}

/// One keyset page of runs, newest first.
///
/// `cursor` is the decoded `(created_at, id)` of the previous page's last row — the action
/// layer encodes and decodes it with [`crate::actions::encode_time_cursor`] /
/// [`crate::actions::decode_time_cursor`] (CONTRACT §5). The predicate is the row-value form
/// `(created_at, id) < (…)`, so the `run_created_idx` / `run_card_created_idx` indexes serve
/// it and a concurrent insert cannot make a later page skip a row.
pub async fn list_runs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    card_id: Option<Uuid>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<RunRecord>, RunStoreError> {
    let sql = format!(
        "SELECT {COLUMNS}, created_at
           FROM run
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
            AND ($3::uuid IS NULL OR card_id = $3)
            AND ($4::timestamptz IS NULL OR (created_at, id) < ($4, $5))
          ORDER BY created_at DESC, id DESC
          LIMIT $6"
    );
    let rows: Vec<RunRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .bind(card_id)
        .bind(cursor.map(|cursor| cursor.0))
        .bind(cursor.map(|cursor| cursor.1))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await?;
    rows.into_iter().map(RunRecord::try_from).collect()
}

/// The card's live ROOT run, if it has one.
///
/// "Live" is the database's definition — `queued | running | waiting_approval` — and the
/// partial unique index `uq_run_live` ensures there is at most one. Since 0033 that index is
/// **root-only**: a child run shares its parent's card, so it must never be reported as the
/// card's run (`parent_run_id IS NULL`). A terminal run is history and never matches, which is
/// what lets `runs.create` retry.
pub async fn live_run_for_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<Run>, RunStoreError> {
    let sql = format!(
        "SELECT {COLUMNS}
           FROM run
          WHERE tenant_id = $1 AND card_id = $2 AND parent_run_id IS NULL
            AND status IN ('queued', 'running', 'waiting_approval')"
    );
    let row: Option<RunRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .fetch_optional(&mut *conn)
        .await?;
    row.map(Run::try_from).transpose()
}

/// The process KEY a run executes, if any.
///
/// A guard that identifies a process by its row id breaks the day the key forks: a v2 draft is
/// a new row, so a failed v1 run would look like some other process and a per-id count would
/// read zero. The key family is the stable identity.
pub async fn process_key_of_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<String>, RunStoreError> {
    let key: Option<Option<String>> = sqlx::query_scalar(
        "SELECT p.key
           FROM run r
           JOIN process p ON p.tenant_id = r.tenant_id AND p.id = r.process_id
          WHERE r.tenant_id = $1 AND r.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(key.flatten())
}

/// How many ROOT runs of the process KEY the card has ever had, across every version of the
/// family.
///
/// The coach's recursion cap counts history, not liveness: a *terminal* coach run is exactly
/// what makes the next failure a repeat, and [`live_run_for_card_tx`] cannot see it. Root-only,
/// like every card-wide query since 0033.
pub async fn count_root_runs_for_card_process_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    process_key: &str,
) -> Result<i64, RunStoreError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM run r
           JOIN process p ON p.tenant_id = r.tenant_id AND p.id = r.process_id
          WHERE r.tenant_id = $1 AND r.card_id = $2 AND p.key = $3
            AND r.parent_run_id IS NULL",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(process_key)
    .fetch_one(&mut *conn)
    .await?;
    Ok(count)
}

/// The project's live card-less execution run, if one exists.
///
/// `card_id IS NULL` is the discriminator: a card-scoped run and a project execution can both
/// be live in the same project, and `uq_run_live` does not see the card-less one at all.
pub async fn live_project_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<Run>, RunStoreError> {
    let sql = format!(
        "SELECT {COLUMNS}
           FROM run
          WHERE tenant_id = $1 AND project_id = $2 AND card_id IS NULL
            AND parent_run_id IS NULL
            AND status IN ('queued', 'running', 'waiting_approval')"
    );
    let row: Option<RunRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .fetch_optional(&mut *conn)
        .await?;
    row.map(Run::try_from).transpose()
}

/// The live runs of one project: every run of the project in a non-terminal status (`queued`,
/// `running` or `waiting_approval`), card-scoped or project-scoped, root or child.
///
/// The close gate's open-work rule (G6 closure truth, conveyor#4295): a project may not close
/// while a run of the project is live. `live_project_run_tx` above is the card-less root-run
/// read `projects.execute` uses; this one is the whole project, because a live card-scoped run
/// (or a live child run) is still open work. The definition matches
/// `scripts/build-programme-progress.py` (`open_runs`).
pub async fn live_runs_for_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, status
           FROM run
          WHERE tenant_id = $1
            AND project_id = $2
            AND status IN ('queued', 'running', 'waiting_approval')
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await
}

/// Create-or-return the project's live execution run (`card_id IS NULL`).
///
/// Returns `(run, created)`. The partial unique index `uq_run_project_live` (migration 0023)
/// is the guarantee, not the read below: two concurrent `projects.execute` calls can both miss
/// the read, and exactly one insert survives. The loser returns the winner's row. The caller
/// enqueues `run.execute` in the same transaction only when `created` is true.
pub async fn create_project_execution_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<(Run, bool), RunStoreError> {
    ensure_parent_tx(&mut *conn, tenant, Parent::Project, project_id).await?;
    if let Some(run) = live_project_run_tx(&mut *conn, tenant, project_id).await? {
        return Ok((run, false));
    }
    let input = NewRun::new(project_id, None);
    match insert_run_tx(&mut *conn, tenant, &input).await {
        Ok(run) => Ok((run, true)),
        Err(RunStoreError::LiveRunExists) => {
            // The index fired between the read and the insert; the winner's row is the answer.
            let run = live_project_run_tx(&mut *conn, tenant, project_id)
                .await?
                .ok_or(RunStoreError::NotFound)?;
            Ok((run, false))
        }
        Err(error) => Err(error),
    }
}

/// One run as the MCP task projection sees it (S06c): the domain value plus both row
/// timestamps. `lastUpdatedAt` is the row's `updated_at`, not a derived guess.
#[derive(Clone, Debug)]
pub struct RunTaskRow {
    /// The domain value.
    pub run: Run,
    /// When the row was created (the task's `createdAt`).
    pub created_at: DateTime<Utc>,
    /// When the row was last written (the task's `lastUpdatedAt`).
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow)]
struct RunTaskRowRow {
    id: Uuid,
    card_id: Option<Uuid>,
    project_id: Uuid,
    status: String,
    attempt: i32,
    error_class: Option<String>,
    error_message: Option<String>,
    started_at: Option<DateTime<Utc>>,
    finished_at: Option<DateTime<Utc>>,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

/// Read one run with its row timestamps, for the MCP task projection.
pub async fn get_run_task_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<RunTaskRow>, RunStoreError> {
    let sql = format!(
        "SELECT {COLUMNS}, created_at, updated_at FROM run WHERE tenant_id = $1 AND id = $2"
    );
    let row: Option<RunTaskRowRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let status =
        RunStatus::from_str(&row.status).map_err(|_| RunStoreError::UnknownStatus(row.status))?;
    let run = Run {
        id: row.id,
        card_id: row.card_id,
        project_id: row.project_id,
        status,
        attempt: row.attempt,
        error_class: row.error_class,
        error_message: row.error_message,
        started_at: row.started_at,
        finished_at: row.finished_at,
        version: version_of(row.version),
    };
    Ok(Some(RunTaskRow {
        run,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }))
}

/// Everything a process step needs from the run row, in one read.
///
/// [`Run`] is the domain value and deliberately carries no `process_id`/`inputs`; the
/// executor resolves its template against them, so they travel together here rather than as
/// three queries that could observe three different instants.
#[derive(Clone, Debug)]
pub struct RunContext {
    /// The row id.
    pub id: Uuid,
    /// The lifecycle status.
    pub status: RunStatus,
    /// The attempt number, for the run-level events.
    pub attempt: i32,
    /// The card being executed.
    pub card_id: Option<Uuid>,
    /// The owning project.
    pub project_id: Uuid,
    /// The trigger correlation id (`{{run.correlation_id}}`).
    pub correlation_id: Option<Uuid>,
    /// The caller-supplied inputs (`{{run.inputs.<path>}}`).
    pub inputs: serde_json::Value,
    /// The published process version this run executes.
    pub process_id: Option<Uuid>,
    /// The capability this run executes under (D22/§17); `None` until S15 fills the resolver.
    pub capability_id: Option<Uuid>,
    /// The capability agent configuration this run was resolved against.
    pub capability_agent_id: Option<Uuid>,
    /// The sort of work this run executes; the executor keys on it to decide whether a job
    /// binding is owed.
    pub kind: RunKind,
    /// The job binding this run pins (T0, §4.4); `None` for an unbound run.
    pub job_binding_id: Option<Uuid>,
    /// The release the binding pins, when the run names one.
    pub release_hash: Option<String>,
}

/// The raw columns [`get_run_context_tx`] reads, before the status is parsed.
#[derive(Debug, sqlx::FromRow)]
struct RunContextRow {
    id: Uuid,
    status: String,
    attempt: i32,
    card_id: Option<Uuid>,
    project_id: Uuid,
    correlation_id: Option<Uuid>,
    inputs: serde_json::Value,
    process_id: Option<Uuid>,
    capability_id: Option<Uuid>,
    capability_agent_id: Option<Uuid>,
    kind: String,
    job_binding_id: Option<Uuid>,
    release_hash: Option<String>,
}

/// Read one run's executor-relevant facts inside the caller's scoped transaction.
pub async fn get_run_context_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<RunContext>, RunStoreError> {
    let row: Option<RunContextRow> = sqlx::query_as(
        "SELECT id, status, attempt, card_id, project_id, correlation_id, inputs, process_id,
                capability_id, capability_agent_id, kind, job_binding_id, release_hash
               FROM run
              WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let status = RunStatus::from_str(&row.status)
        .map_err(|_| RunStoreError::UnknownStatus(row.status.clone()))?;
    let kind =
        RunKind::from_str(&row.kind).map_err(|_| RunStoreError::UnknownKind(row.kind.clone()))?;
    Ok(Some(RunContext {
        id: row.id,
        status,
        attempt: row.attempt,
        card_id: row.card_id,
        project_id: row.project_id,
        correlation_id: row.correlation_id,
        inputs: row.inputs,
        process_id: row.process_id,
        capability_id: row.capability_id,
        capability_agent_id: row.capability_agent_id,
        kind,
        job_binding_id: row.job_binding_id,
        release_hash: row.release_hash,
    }))
}

/// Bind the run's executor configuration from its job binding (S21 step 4, ADR 0010).
///
/// The capability and the agent's own capability are active here, also when the run waited in the
/// queue while one was edited ([`RunStoreError::CapabilityNotActive`]).
///
/// A `runs.create` run names its binding but carries no `capability_agent`, because the binding
/// is what supplies one. This fills the two columns the prompt facts and the loop read; a run
/// that already names a *different* capability or agent is refused rather than overwritten.
pub async fn bind_executor_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    capability_id: Option<Uuid>,
    capability_agent_id: Option<Uuid>,
) -> Result<(), RunStoreError> {
    ensure_capabilities_active_tx(
        &mut *conn,
        tenant,
        capability_id.as_slice(),
        capability_agent_id.as_slice(),
        None,
    )
    .await?;
    let updated = sqlx::query(
        "UPDATE run
            SET capability_id = CASE WHEN capability_id IS NULL THEN $3 ELSE capability_id END,
                capability_agent_id = CASE WHEN capability_agent_id IS NULL THEN $4
                                           ELSE capability_agent_id END,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
            AND (capability_id IS NULL OR $3 IS NULL OR capability_id = $3)
            AND (capability_agent_id IS NULL OR $4 IS NULL OR capability_agent_id = $4)",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(capability_id)
    .bind(capability_agent_id)
    .execute(&mut *conn)
    .await?;
    if updated.rows_affected() == 0 {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM run WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_one(&mut *conn)
        .await?;
        return Err(if exists {
            RunStoreError::ExecutorMismatch
        } else {
            RunStoreError::NotFound
        });
    }
    Ok(())
}

/// Fail every run whose driving `run.execute`, `workflow.node` or `run.resume` job is dead.
///
/// Run liveness is the driving job's lease, not a `run.heartbeat_at` column (S06 §9 decision
/// 3). A worker killed with `SIGKILL` cannot write anything; its job row is reclaimed by the
/// lease and, once its attempts are spent, dead-lettered by
/// [`crate::jobs::finish_dead`]/`reap_exhausted`. This sweep closes the other half: the run
/// that job was driving must not stay `queued`/`running` forever, or the card's live-run slot
/// is held by a corpse and `runs.create` can never retry.
///
/// Three job kinds can drive a run: `run.execute` (the T0 start/execute dispatch),
/// `workflow.node` (one tick of a workflow run, S13) and `run.resume` (apply an approved
/// `executor` gate's draft, S21). A run is failed only when a driving job is `dead` and **no**
/// live (`pending`/`running`) driving job for the run remains; the `workflow.node` and
/// `run.resume` sweeps find the run through the job payload's `run_id` (or the job's dedupe key).
/// The run's status guard means a run already failed by an earlier sweep is not touched again.
///
/// The run is failed **here**, in the caller's transaction, because the detection and the
/// write must agree: a run with a live driving job is never touched, and "live" is checked in
/// the same statement that selects the dead ones. The `run.execute` sweep keeps the S06c trap-10
/// exception — a card-less project execution is long-lived by design, so a dead `run.execute`
/// must never reap it; its lifetime is the task TTL, not a job lease. Returns
/// `(run_id, dead_job_id)` so the caller can emit `run.failed` in-tx with the dead job as its
/// cause; this module never writes an outbox row itself. Each reaped run's attempt is recorded
/// in its card's memory in the same transaction (S21 step 6).
pub async fn reap_dead_runs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<(Uuid, Uuid)>, RunStoreError> {
    let mut rows: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "WITH latest AS (
             SELECT DISTINCT ON (j.dedupe_key) j.dedupe_key, j.id AS job_id, j.status
               FROM job j
              WHERE j.tenant_id = $1 AND j.kind = 'run.execute'
              ORDER BY j.dedupe_key, j.created_at DESC, j.id DESC
         )
         UPDATE run r
            SET status = 'failed',
                error_class = 'crashed',
                error_message = 'the run.execute job died',
                version = r.version + 1,
                updated_at = now(),
                finished_at = coalesce(r.finished_at, now())
           FROM latest
          WHERE r.tenant_id = $1
            AND r.status IN ('queued', 'running')
            -- A project execution is card-less and long-lived by design (S06c trap 10): a dead
            -- run.execute must never reap it. Its lifetime is the task TTL, not a job lease.
            AND r.card_id IS NOT NULL
            AND latest.dedupe_key = 'run:' || r.id::text
            AND latest.status = 'dead'
            AND NOT EXISTS (
                SELECT 1 FROM job live
                 WHERE live.tenant_id = $1
                   AND live.kind = 'run.execute'
                   AND live.dedupe_key = 'run:' || r.id::text
                   AND live.status IN ('pending', 'running')
            )
        RETURNING r.id, latest.job_id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;

    // S13: a workflow run is driven by one live `workflow.node` tick at a time. The tick's
    // payload names `run_id` and its dedupe key is `<run_id>:tick:<ordinal>`; either identifies
    // the run. Without this sweep, a dead tick job (the worker killed after its attempts were
    // spent) leaves the run `running` with no job and holds its card's live-run slot.
    let reaped_workflow: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "WITH dead_jobs AS (
             SELECT j.id AS job_id,
                    j.created_at,
                    coalesce(
                        nullif(j.payload->>'run_id', ''),
                        split_part(j.dedupe_key, ':', 1)
                    ) AS run_key
               FROM job j
              WHERE j.tenant_id = $1
                AND j.kind = 'workflow.node'
                AND j.status = 'dead'
         ),
         latest AS (
             SELECT DISTINCT ON (run_key) run_key, job_id
               FROM dead_jobs
              ORDER BY run_key, created_at DESC, job_id DESC
         )
         UPDATE run r
            SET status = 'failed',
                error_class = 'crashed',
                error_message = 'the workflow.node job died',
                version = r.version + 1,
                updated_at = now(),
                finished_at = coalesce(r.finished_at, now())
           FROM latest
          WHERE r.tenant_id = $1
            AND r.status IN ('queued', 'running')
            AND latest.run_key = r.id::text
            AND NOT EXISTS (
                SELECT 1 FROM job live
                 WHERE live.tenant_id = $1
                   AND live.kind = 'workflow.node'
                   AND live.status IN ('pending', 'running')
                   AND (
                        live.payload->>'run_id' = r.id::text
                     OR live.dedupe_key LIKE r.id::text || ':tick:%'
                   )
            )
        RETURNING r.id, latest.job_id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    rows.extend(reaped_workflow);

    // S21 step 5: after an approved `executor` gate settles the run `running`, the `run.resume`
    // job applies the draft and finishes the run. Its payload names `run_id` and its dedupe key
    // is `run.resume:<run_id>:<approval_id>`. A dead resume leaves the run waiting with no
    // driver; fail it unless another driving job of the run is still live.
    let reaped_resume: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "WITH dead_jobs AS (
             SELECT j.id AS job_id,
                    j.created_at,
                    coalesce(
                        nullif(j.payload->>'run_id', ''),
                        split_part(j.dedupe_key, ':', 2)
                    ) AS run_key
               FROM job j
              WHERE j.tenant_id = $1
                AND j.kind = 'run.resume'
                AND j.status = 'dead'
         ),
         latest AS (
             SELECT DISTINCT ON (run_key) run_key, job_id
               FROM dead_jobs
              ORDER BY run_key, created_at DESC, job_id DESC
         )
         UPDATE run r
            SET status = 'failed',
                error_class = 'crashed',
                error_message = 'the run.resume job died',
                version = r.version + 1,
                updated_at = now(),
                finished_at = coalesce(r.finished_at, now())
           FROM latest
          WHERE r.tenant_id = $1
            AND r.status IN ('queued', 'running')
            AND latest.run_key = r.id::text
            AND NOT EXISTS (
                SELECT 1 FROM job live
                 WHERE live.tenant_id = $1
                   AND live.status IN ('pending', 'running')
                   AND (
                        (live.kind = 'run.resume'
                         AND (live.payload->>'run_id' = r.id::text
                              OR live.dedupe_key LIKE 'run.resume:' || r.id::text || ':%'))
                     OR (live.kind = 'run.execute'
                         AND (live.dedupe_key = 'run:' || r.id::text
                              OR live.payload->>'run_id' = r.id::text))
                     OR (live.kind = 'workflow.node'
                         AND (live.payload->>'run_id' = r.id::text
                              OR live.dedupe_key LIKE r.id::text || ':tick:%'))
                   )
            )
        RETURNING r.id, latest.job_id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    rows.extend(reaped_resume);

    for (run_id, _) in &rows {
        record_run_memory_for_id_tx(conn, tenant, *run_id).await?;
    }
    Ok(rows)
}

/// The wall-clock cap a run with no bound capability agent falls back to.
///
/// `conveyor_workflow::agent::DEFAULT_TIMEOUT_MS` is 300 000 ms, the contract's own default; the
/// store cannot import the workflow crate, so the value is restated here and held equal by the
/// `run_overdue` test's 300-second default case.
pub const DEFAULT_AGENT_CAP_SECS: i32 = 300;

/// One run failed by [`reap_overdue_runs_tx`].
#[derive(Clone, Debug)]
pub struct OverdueRun {
    /// The run now `failed` with `error_class = 'overdue'`.
    pub run_id: Uuid,
    /// The failure text written on the row: it names the node position, the pending `tool_call`
    /// ids and resume tokens, and the pending approvals (conveyor#2359 P6).
    pub error_message: String,
}

/// One row of the sweep's candidate read: the beat, the cap, and the node position.
#[derive(sqlx::FromRow)]
struct OverdueCandidate {
    id: Uuid,
    workflow_step_id: Option<Uuid>,
    run_step_position: Option<i32>,
    cap_secs: i32,
    progress_at: DateTime<Utc>,
}

/// Record that a live run's agent loop reached the top of an iteration.
///
/// This is the liveness beat [`reap_overdue_runs_tx`] reads. The predicate makes it a no-op for
/// a run that is not `running` (a benchmark producer has no row at all), so calling it
/// unconditionally at the loop boundary never resets a waiting run's sweep clock.
pub async fn touch_run_progress_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<(), RunStoreError> {
    sqlx::query(
        "UPDATE run
            SET progress_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'running'",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Fail every card-scoped `running` run whose agent loop has stopped beating.
///
/// Distinct from [`reap_dead_runs_tx`]: that sweep keys on a dead `run.execute` job. This one
/// keys on `run.progress_at`, the beat [`touch_run_progress_tx`] writes at every agent-loop
/// iteration, and fails a run whose beat is older than **twice its agent cap** — the cap is the
/// bound capability agent's `timeout_secs` (the same wall clock the loop enforces), falling back
/// to [`DEFAULT_AGENT_CAP_SECS`] when the run names no agent. A healthy loop can never exceed its
/// cap, so a beat older than 2× is a loop that stopped, not a slow call.
///
/// Only `running` runs are swept: a run in `waiting_approval` is waiting on a person, not
/// progress, and the S06 trap-10 exclusions apply — a card-less project execution is long-lived by
/// design, and a run with a NULL `progress_at` (never driven by the agent loop, e.g. a
/// `process.step`-driven process run) has no beat to be overdue.
///
/// The failure **names what the run still owes**: the workflow node and `run_step` position, the
/// pending `tool_call` ids with their resume tokens, and the pending approval ids. It never
/// deletes a resume token, voids an approval, or touches an idempotency row: the orphaned pending
/// rows remain as audit, and a resume against the now-failed run answers `run_not_live`. Each
/// failed run's attempt is recorded in its card's memory in the same transaction (S21 step 6), as
/// the dead-run reap does. The caller emits `run.failed` and enqueues `err.card`.
pub async fn reap_overdue_runs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<OverdueRun>, RunStoreError> {
    // The beat and the cap travel together so the write guard can re-check the same predicate:
    // a loop that beat between this read and the UPDATE makes the update match zero rows.
    let candidates: Vec<OverdueCandidate> = sqlx::query_as(
        "SELECT r.id,
                    r.workflow_step_id,
                    rs.position AS run_step_position,
                    COALESCE(ca.timeout_secs, $2) AS cap_secs,
                    r.progress_at
               FROM run r
               LEFT JOIN capability_agent ca
                      ON ca.tenant_id = r.tenant_id AND ca.id = r.capability_agent_id
               LEFT JOIN LATERAL (
                    SELECT max(position) AS position
                      FROM run_step
                     WHERE tenant_id = r.tenant_id AND run_id = r.id
               ) rs ON true
              WHERE r.tenant_id = $1
                AND r.status = 'running'
                AND r.card_id IS NOT NULL
                AND r.progress_at IS NOT NULL
                AND r.progress_at < now() - make_interval(secs => 2 * COALESCE(ca.timeout_secs, $2))
              ORDER BY r.progress_at, r.id",
    )
    .bind(tenant.as_uuid())
    .bind(DEFAULT_AGENT_CAP_SECS)
    .fetch_all(&mut *conn)
    .await?;

    let mut overdue = Vec::with_capacity(candidates.len());
    for candidate in candidates {
        let run_id = candidate.id;
        let tool_calls: Vec<(Uuid, Option<String>)> = sqlx::query_as(
            "SELECT id, resume_token
               FROM tool_call
              WHERE tenant_id = $1 AND run_id = $2 AND status = 'pending'
              ORDER BY created_at, id",
        )
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_all(&mut *conn)
        .await?;
        let approvals: Vec<(Uuid,)> = sqlx::query_as(
            "SELECT id
               FROM approval
              WHERE tenant_id = $1 AND run_id = $2 AND status = 'pending'
              ORDER BY created_at, id",
        )
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_all(&mut *conn)
        .await?;
        let approvals: Vec<Uuid> = approvals.into_iter().map(|(id,)| id).collect();
        let error_message = overdue_message(
            candidate.progress_at,
            candidate.cap_secs,
            candidate.workflow_step_id,
            candidate.run_step_position,
            &tool_calls,
            &approvals,
        );
        let updated = sqlx::query(
            "UPDATE run
                SET status = 'failed',
                    error_class = 'overdue',
                    error_message = $3,
                    version = version + 1,
                    updated_at = now(),
                    finished_at = coalesce(finished_at, now())
              WHERE tenant_id = $1 AND id = $2
                AND status = 'running'
                AND progress_at < now() - make_interval(secs => 2 * $4)",
        )
        .bind(tenant.as_uuid())
        .bind(run_id)
        .bind(&error_message)
        .bind(candidate.cap_secs)
        .execute(&mut *conn)
        .await?;
        if updated.rows_affected() == 0 {
            // The loop beat (or the status moved) between the read and the write; it is not
            // overdue, and the guard preserved that rather than racing the sweep.
            continue;
        }
        record_run_memory_for_id_tx(conn, tenant, run_id).await?;
        overdue.push(OverdueRun {
            run_id,
            error_message,
        });
    }
    Ok(overdue)
}

/// The failure text: every piece of work the stalled run still owes, in a fixed order.
fn overdue_message(
    progress_at: DateTime<Utc>,
    cap_secs: i32,
    workflow_step_id: Option<Uuid>,
    run_step_position: Option<i32>,
    tool_calls: &[(Uuid, Option<String>)],
    approvals: &[Uuid],
) -> String {
    let node = workflow_step_id
        .map(|id| id.to_string())
        .unwrap_or_else(|| "none".to_owned());
    let position = run_step_position
        .map(|position| position.to_string())
        .unwrap_or_else(|| "none".to_owned());
    let call_ids = tool_calls
        .iter()
        .map(|(id, _)| id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let tokens = tool_calls
        .iter()
        .filter_map(|(_, token)| token.clone())
        .collect::<Vec<_>>()
        .join(",");
    let approval_ids = approvals
        .iter()
        .map(Uuid::to_string)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "overdue: no agent-loop progress since {progress_at} (cap {cap_secs}s, deadline {}s); \
         node workflow_step_id={node} run_step_position={position}; \
         pending tool_calls=[{call_ids}] resume_tokens=[{tokens}] approvals=[{approval_ids}]",
        i64::from(cap_secs) * 2
    )
}

// ── presence (D78, conveyor#1259 P2) ──────────────────────────────────────────────────────

/// The tenant's default long-running threshold, when `tenant.settings` names none.
pub const DEFAULT_LONG_RUNNING_SECS: i64 = 600;

/// One live run in the tenant's presence projection.
///
/// Presence is a computed read over the `run` row and the driving `run.execute` job's lease —
/// never a stored heartbeat (docs/design/GEMBA-WALK-PRESENCE.md §1). `working` is true only for
/// a `running` run whose latest `run.execute` job holds an unexpired lease; a queued or
/// waiting run is listed with `working = false` and its own status, so the HUD can say
/// *waiting*, not *idle*.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PresenceRecord {
    /// The live run.
    pub run_id: Uuid,
    /// The card it executes, when card-scoped.
    pub card_id: Option<Uuid>,
    /// The organisation binding pin, when the run has one.
    pub job_binding_id: Option<Uuid>,
    /// The binding's job/agent display name: the job title, else the agent key.
    pub agent: Option<String>,
    /// The executor kind pinned at creation.
    pub executor_kind: Option<String>,
    /// When execution started; `None` for a queued run.
    pub started_at: Option<DateTime<Utc>>,
    /// `queued | running | waiting_approval`.
    pub status: String,
    /// The lease that makes the run live: the latest `run.execute` job's `lease_until`.
    pub lease_until: Option<DateTime<Utc>>,
    /// `status = 'running'` and that lease is unexpired.
    pub working: bool,
}

/// The latest `run.execute` job per run: the lease that proves liveness.
///
/// The same statement the presence read and the stream pointer run, so the list and a
/// `presence.changed` frame cannot disagree about `working`. `run:<id>` is
/// [`run_execute_dedupe_key`]'s spelling, written here with `'run:' || r.id::text` because it
/// is a join key, not a bind.
const LATEST_RUN_JOB_CTE: &str = "latest_job AS (
     SELECT DISTINCT ON (j.dedupe_key) j.dedupe_key, j.lease_until
       FROM job j
      WHERE j.tenant_id = $1 AND j.kind = 'run.execute'
      ORDER BY j.dedupe_key, j.created_at DESC, j.id DESC
 )";

/// Every live run in the tenant, with its seat, status and lease.
///
/// One row per `queued`/`running`/`waiting_approval` run, ordered by start (unstarted last),
/// then creation, so the HUD's list is stable between reads. The agent name comes from the
/// binding's job title (the seat), falling back to the agent configuration's key.
pub async fn presence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<PresenceRecord>, sqlx::Error> {
    let sql = format!(
        "WITH {LATEST_RUN_JOB_CTE}
         SELECT r.id AS run_id,
                r.card_id,
                r.job_binding_id,
                coalesce(jc.title, ca.key) AS agent,
                r.executor_kind,
                r.started_at,
                r.status,
                lj.lease_until,
                (r.status = 'running'
                 AND lj.lease_until IS NOT NULL
                 AND lj.lease_until > now()) AS working
           FROM run r
           LEFT JOIN latest_job lj ON lj.dedupe_key = 'run:' || r.id::text
           LEFT JOIN job_binding b
                  ON b.tenant_id = r.tenant_id AND b.id = r.job_binding_id
           LEFT JOIN job_catalogue jc
                  ON jc.tenant_id = b.tenant_id AND jc.id = b.job_id
           LEFT JOIN capability_agent ca
                  ON ca.tenant_id = b.tenant_id AND ca.id = b.capability_agent_id
          WHERE r.tenant_id = $1
            AND r.status IN ('queued', 'running', 'waiting_approval')
          ORDER BY r.started_at NULLS LAST, r.created_at, r.id"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await
}

/// Whether `run_id` is `running` behind an unexpired `run.execute` lease.
///
/// The stream pointer calls this in the transition's own transaction, so a `presence.changed`
/// frame's `working` has the same source as [`presence_tx`]'s. A run that does not exist in
/// this tenant answers `false`, never an error: the frame follows a committed transition.
pub async fn run_working_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let sql = format!(
        "WITH {LATEST_RUN_JOB_CTE}
         SELECT (r.status = 'running'
                 AND lj.lease_until IS NOT NULL
                 AND lj.lease_until > now()) AS working
           FROM run r
           LEFT JOIN latest_job lj ON lj.dedupe_key = 'run:' || r.id::text
          WHERE r.tenant_id = $1 AND r.id = $2"
    );
    let working: Option<bool> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(working.unwrap_or(false))
}

/// The tenant's long-running threshold in seconds.
///
/// `tenant.settings -> 'presence' -> 'long_running_after_s'`; a missing, malformed or
/// non-positive value falls back to [`DEFAULT_LONG_RUNNING_SECS`]. The client never hard-codes
/// the number: `presence.list` returns it beside the rows.
pub async fn presence_long_running_secs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<i64, sqlx::Error> {
    let raw: Option<serde_json::Value> = sqlx::query_scalar(
        "SELECT settings -> 'presence' -> 'long_running_after_s' FROM tenant WHERE id = $1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *conn)
    .await?
    .flatten();
    Ok(raw
        .and_then(|value| value.as_i64())
        .filter(|secs| *secs > 0)
        .unwrap_or(DEFAULT_LONG_RUNNING_SECS))
}

// ── nudge (D78, conveyor#1259 P3) ─────────────────────────────────────────────────────────

/// The most characters one nudge may carry (docs/design/GEMBA-WALK-PRESENCE.md §4).
///
/// Characters, not bytes: the action's bound and the migration's `char_length` CHECK are the
/// same unit, so a 2,000-character message is accepted whichever side counts it.
pub const NUDGE_MAX_CHARS: usize = 2_000;

/// One `run_nudge` row: a steering message a player sent to a live run.
///
/// A nudge is **executor input, not a delivered conversation** (design §4), so it lives here and
/// never in the `message` family. `status` moves `pending` -> `injected` exactly once, at the
/// executor's step boundary; `injected_at` is the instant the message entered the model context.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct RunNudgeRecord {
    /// The nudge row.
    pub id: Uuid,
    /// The tenant that owns it.
    pub tenant_id: Uuid,
    /// The run the executor steers.
    pub run_id: Uuid,
    /// The steering message, verbatim.
    pub message: String,
    /// Who sent it; `None` for the engine's nil actor.
    pub requested_by: Option<Uuid>,
    /// `pending | injected`.
    pub status: String,
    /// When `runs.nudge` accepted it.
    pub created_at: DateTime<Utc>,
    /// When the executor injected it into the model context; `None` while pending.
    pub injected_at: Option<DateTime<Utc>>,
}

/// The executor's one boundary read: the run's status and its pending nudges.
///
/// The loop calls this at the top of every iteration, before the next model or tool call. A
/// status outside the live set stops the loop, and each pending nudge is applied as a steering
/// turn before that call — so a stop or a nudge never interrupts an in-flight call and the
/// executor never fabricates a partial step.
#[derive(Clone, Debug)]
pub struct RunBoundaryRecord {
    /// The run's current status.
    pub status: RunStatus,
    /// The nudges not yet injected, oldest first.
    pub nudges: Vec<RunNudgeRecord>,
}

/// Read one run's status and its pending nudges, in one call.
///
/// `None` means the run does not exist in this tenant; the executor treats that as "not live"
/// and stops rather than spend against a row it cannot see. The two statements run on the
/// caller's connection; READ COMMITTED gives each its own snapshot, so a status that moves
/// between them is caught by the loop's next boundary, never acted on twice.
pub async fn run_boundary_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<RunBoundaryRecord>, RunStoreError> {
    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(run_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(status) = status else {
        return Ok(None);
    };
    let nudges: Vec<RunNudgeRecord> = sqlx::query_as(
        "SELECT id, tenant_id, run_id, message, requested_by, status, created_at, injected_at
           FROM run_nudge
          WHERE tenant_id = $1 AND run_id = $2 AND status = 'pending'
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Some(RunBoundaryRecord {
        status: RunStatus::from_str(&status).map_err(|_| RunStoreError::UnknownStatus(status))?,
        nudges,
    }))
}

/// Store one nudge against a live run, in the caller's transaction.
///
/// The action refuses a non-live run *before* this write; the store keeps the row tenant-scoped
/// and lets the migration's CHECK hold the character bound.
pub async fn insert_nudge_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    message: &str,
    requested_by: Option<Uuid>,
) -> Result<RunNudgeRecord, sqlx::Error> {
    sqlx::query_as(
        "INSERT INTO run_nudge (tenant_id, run_id, message, requested_by)
         VALUES ($1, $2, $3, $4)
         RETURNING id, tenant_id, run_id, message, requested_by, status, created_at, injected_at",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(message)
    .bind(requested_by)
    .fetch_one(&mut *conn)
    .await
}

/// Mark the applied nudges `injected`, in the caller's transaction.
///
/// Matching on `status = 'pending'` makes the second mark of the same row a no-op (idempotent
/// replay), and `injected_at` is the database clock so the row and the executor cannot disagree
/// about when the message entered the context.
pub async fn mark_nudges_injected_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    ids: &[Uuid],
) -> Result<u64, sqlx::Error> {
    let updated = sqlx::query(
        "UPDATE run_nudge
            SET status = 'injected', injected_at = now()
          WHERE tenant_id = $1 AND run_id = $2 AND status = 'pending' AND id = ANY($3)",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(ids)
    .execute(&mut *conn)
    .await?;
    Ok(updated.rows_affected())
}

// ── the run.execute job (S06 §5.3) ────────────────────────────────────────────────────────

/// The kind of the job that drives one run's execution.
pub const RUN_EXECUTE_KIND: &str = "run.execute";

/// How many attempts a `run.execute` job gets before it is dead-lettered.
///
/// Chosen to match the `job.max_attempts` default (0001_platform.sql): a handler bug that
/// fails deterministically must still spend its budget, while a transient database error
/// gets four more tries.
pub const RUN_EXECUTE_MAX_ATTEMPTS: i32 = 5;

/// How many terminal failed runs of one process on one card a window admits before another root
/// run of that process is refused (`409 run_repeat_exhausted`, #1606 P2).
pub const RUN_REPEAT_MAX_FAILURES: i64 = 5;

/// The repeat window, in seconds. Measured 2026-12-05: 573 runs of `cap.kanban_coach.handle_error`
/// on one card in 27 minutes — the board's own error handler failing on 99.3% of its inputs.
pub const RUN_REPEAT_WINDOW_SECS: i32 = 3600;

/// The dedupe key that ties a run to its driving job.
///
/// `run.reap` matches the dead job back to its run with `'run:' || r.id::text`, so this is
/// the one spelling of the key — never a literal at a call site.
pub fn run_execute_dedupe_key(run_id: Uuid) -> String {
    format!("run:{run_id}")
}

/// The next attempt number for a card: `1 +` the runs it already has.
///
/// The attempt is derived, not stored on the card: history is the `run` rows, and a run that
/// was reaped (`failed`/`crashed`) or finished leaves its row behind, so the next create
/// continues the sequence. [`super::run::insert_run_tx`]'s `uq_run_live` still makes two
/// concurrent creates for one card a single live run.
pub async fn next_attempt_for_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<i32, sqlx::Error> {
    let next: i64 = sqlx::query_scalar(
        "SELECT (coalesce(max(attempt), 0) + 1)::bigint
               FROM run WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(i32::try_from(next).unwrap_or(i32::MAX))
}

/// The next attempt number for a child step: `1 +` the runs that `(parent, step)` already has.
///
/// Attempts are counted per TREE EDGE, not per card and not per parent: one parent may start
/// several different steps, and each `(parent_run_id, step_id)` has its own sequence — which is
/// exactly what `uq_run_child_attempt` enforces.
pub async fn next_attempt_for_child_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    parent_run_id: Uuid,
    step_id: Uuid,
) -> Result<i32, sqlx::Error> {
    let next: i64 = sqlx::query_scalar(
        "SELECT (coalesce(max(attempt), 0) + 1)::bigint
               FROM run WHERE tenant_id = $1 AND parent_run_id = $2 AND step_id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(parent_run_id)
    .bind(step_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(i32::try_from(next).unwrap_or(i32::MAX))
}

/// Enqueue the driving `run.execute` job on the caller's transaction.
///
/// `runs.create` must commit the queued row, its event and its job together: a crash between
/// them would leave either a run nobody executes or a job naming a run that never existed
/// (CONTRACT §7). The statement is `crate::jobs::enqueue`'s, on the caller's connection; the
/// dedupe key is `run:<id>` so a replay collapses onto the live job.
pub async fn enqueue_run_execute_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let payload = serde_json::json!({ "run_id": run_id });
    let row: Option<(Uuid,)> = sqlx::query_as(
        "INSERT INTO job (tenant_id, kind, dedupe_key, payload, max_attempts)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (tenant_id, kind, dedupe_key) WHERE status IN ('pending', 'running')
         DO NOTHING
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(RUN_EXECUTE_KIND)
    .bind(run_execute_dedupe_key(run_id))
    .bind(payload)
    .bind(RUN_EXECUTE_MAX_ATTEMPTS)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|(id,)| id))
}

/// The job kind the `run.failed` handler is dispatched on (S13 §5.8).
///
/// The old recorded `err.card` flow is code now: the worker's `err.card` arm moves the card to the
/// waiting lane, comments and starts the coach. The kind is a constant so the emitter and the
/// dispatcher cannot spell it differently.
pub const ERR_CARD_KIND: &str = "err.card";

/// The process-key **family** of the kanban coach (SPEC_V2 §6.2; T4, issue #75).
///
/// The guard is keyed on the family, never a process row id: a coach v2 forked from the published
/// v1 is a different row, and an id comparison stopped recognising the coach once before
/// (PR #188 audit finding F1). A failed run of any member of this family opens no interruption.
pub const COACH_PROCESS_FAMILY: &str = "cap.kanban_coach.";

/// Enqueue the `err.card` handler for a run that just failed.
///
/// The old recorded `err.card` flow was the estate's error trigger: a failed execution moved the
/// card to BLOCKED and told the coach. Here the run's own `run.failed` emission enqueues one
/// [`ERR_CARD_KIND`] job, keyed by the run, so the several emitters that can fail one run (the
/// reaper, the step executor, the action layer) produce at most one delivery. The handler
/// resolves the card from the payload through the public actions, never a second write path.
pub async fn enqueue_run_failed_trigger_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let Some(node) =
        get_run_node_tx(&mut *conn, tenant, run_id)
            .await
            .map_err(|error| match error {
                RunStoreError::Database(error) => error,
                other => sqlx::Error::Protocol(other.to_string()),
            })?
    else {
        return Ok(None);
    };
    // A CHILD's failure is its parent step's business: the parent's `on_result` decides, and a
    // `call` step that continues must not have moved the card to BLOCKED or started a coach
    // underneath itself (CONTRACT §21). Only a ROOT failure has an err.card.
    if node.parent_run_id.is_some() {
        return Ok(None);
    }
    // T4 (SPEC_V2 §6.2): a failed coach run is terminal for the interruption path. Refused at
    // the ENQUEUE choke point, so no err.card job exists at all for it (P3.2) — the handler's
    // own refusal stays as the defence for a job queued before this guard existed. The identity
    // is the process KEY family: a coach v2 forked from v1 is a different row, and an id compare
    // would stop recognising the coach (PR #188 audit finding F1).
    let coach_family = process_key_of_run_tx(&mut *conn, tenant, run_id)
        .await
        .map_err(|error| match error {
            RunStoreError::Database(error) => error,
            other => sqlx::Error::Protocol(other.to_string()),
        })?;
    if coach_family
        .as_deref()
        .is_some_and(|key| key.starts_with(COACH_PROCESS_FAMILY))
    {
        return Ok(None);
    }
    // The old error trigger read the card out of the failed execution and stopped when there was
    // none. A project-scoped run has no card to move or comment on, so it has no err.card.
    let Some(card_id) = node.run.card_id else {
        return Ok(None);
    };
    // T4: a coach CARD is equally terminal (its runs start the coach process, but a card type
    // check keeps the rule true for any process the card carries).
    if crate::coach::is_coach_card_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| match error {
            crate::coach::CoachStoreError::Database(error) => error,
            other => sqlx::Error::Protocol(other.to_string()),
        })?
    {
        return Ok(None);
    }
    let payload = serde_json::json!({
        "run_id": run_id,
        "card_id": card_id,
        "project_id": node.run.project_id,
    });
    crate::jobs::enqueue_tx(
        conn,
        tenant,
        ERR_CARD_KIND,
        &format!("err.card:{run_id}"),
        payload,
        None,
        1,
    )
    .await
}

/// Read one run with the read projection's sort key.
///
/// [`Run`] carries no `created_at`; a handler that has just written the row still owes the
/// caller the full [`RunRecord`] representation, and `now()` from the process would be a
/// second clock. This is the one-row twin of [`list_runs_tx`].
pub async fn get_run_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<RunRecord>, RunStoreError> {
    let sql = format!("SELECT {COLUMNS}, created_at FROM run WHERE tenant_id = $1 AND id = $2");
    let row: Option<RunRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    row.map(RunRecord::try_from).transpose()
}

/// The deepest ancestor walk `runs.ancestors` will follow. The run tree's own depth ceiling is
/// 3, so a longer chain is only possible for adopted/imported rows; the cap bounds one read
/// instead of letting a pathologically deep or cyclic parent pointer spin.
const MAX_ANCESTORS: usize = 64;

/// One run's parent pointer, `None` when the run is a root or absent in this tenant.
async fn parent_run_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let row: Option<(Option<Uuid>,)> =
        sqlx::query_as("SELECT parent_run_id FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row.and_then(|(parent,)| parent))
}

/// One run's ancestor chain, nearest first (the immediate parent first, the root last), each
/// ancestor in the same [`RunRecord`] projection `runs.get` reads.
///
/// `None` when `run_id` does not exist in this tenant: a foreign run id is a `not_found`,
/// never an empty chain that reads like a root. The walk stops on a repeated id (a cycle) or
/// after [`MAX_ANCESTORS`] hops.
pub async fn list_run_ancestors_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<Vec<RunRecord>>, RunStoreError> {
    if get_run_record_tx(&mut *conn, tenant, run_id)
        .await?
        .is_none()
    {
        return Ok(None);
    }
    let mut ancestors = Vec::new();
    let mut seen = HashSet::new();
    seen.insert(run_id);
    let mut cursor = parent_run_id_tx(&mut *conn, tenant, run_id).await?;
    while let Some(parent_id) = cursor {
        if ancestors.len() >= MAX_ANCESTORS || !seen.insert(parent_id) {
            break;
        }
        let Some(parent) = get_run_record_tx(&mut *conn, tenant, parent_id).await? else {
            break;
        };
        cursor = parent_run_id_tx(&mut *conn, tenant, parent_id).await?;
        ancestors.push(parent);
    }
    Ok(Some(ancestors))
}

/// The two run columns the queue's projection does not carry (0015): the process a run
/// executes and the inputs it was created with.
///
/// Read only by `runs.get`; keeping it out of [`RunRecord`] leaves every existing caller of
/// [`get_run_record_tx`] untouched.
#[derive(Clone, Debug)]
pub struct RunDetail {
    /// The published process version this run executes, when it is process-driven.
    pub process_id: Option<Uuid>,
    /// The caller-supplied run inputs; `{}` for an ordinary run.
    pub inputs: serde_json::Value,
    /// The run that started this one; `None` for a card/project root (S13's run tree).
    pub parent_run_id: Option<Uuid>,
    /// The `process_step` that started this run, when it is a child.
    pub step_id: Option<Uuid>,
    /// 0 for a root, up to 3 (the tree's depth ceiling).
    pub depth: i32,
    /// Direct children, oldest first.
    pub children: Vec<RunTreeChild>,
}

/// One direct child edge of a run.
#[derive(Clone, Debug)]
pub struct RunTreeChild {
    /// The child run.
    pub id: Uuid,
    /// Its status (`queued | running | waiting_approval | succeeded | failed | cancelled`).
    pub status: String,
    /// The parent's `process_step` that started it.
    pub step_id: Option<Uuid>,
    /// Its depth (the parent's + 1).
    pub depth: i32,
}

/// One run's process, inputs and tree edges, or `None` when the row is absent in this tenant.
pub async fn get_run_detail_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<RunDetail>, RunStoreError> {
    #[derive(Debug, sqlx::FromRow)]
    struct DetailRow {
        process_id: Option<Uuid>,
        inputs: serde_json::Value,
        parent_run_id: Option<Uuid>,
        step_id: Option<Uuid>,
        depth: i32,
    }
    let row: Option<DetailRow> = sqlx::query_as(
        "SELECT process_id, inputs, parent_run_id, step_id, depth
               FROM run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let children: Vec<(Uuid, String, Option<Uuid>, i32)> = sqlx::query_as(
        "SELECT id, status, step_id, depth FROM run
          WHERE tenant_id = $1 AND parent_run_id = $2
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Some(RunDetail {
        process_id: row.process_id,
        inputs: row.inputs,
        parent_run_id: row.parent_run_id,
        step_id: row.step_id,
        depth: row.depth,
        children: children
            .into_iter()
            .map(|(id, status, step_id, depth)| RunTreeChild {
                id,
                status,
                step_id,
                depth,
            })
            .collect(),
    }))
}

/// Cancel a non-terminal run and record why.
///
/// The approval-expiry sweep needs the transition **and** the failure class in one write
/// (`waiting_approval → cancelled` with `error_class='approval_expired'`); the domain has no
/// `waiting_approval → failed` edge, and leaving the run live would hold `uq_run_live`
/// forever. `None` means the row is absent or already terminal (nothing to announce).
///
/// Like [`fail_run_tx`] the guard is `NOT terminal`, not version-based (CONTRACT §3), and the
/// domain's transition table is consulted first so an illegal pair is a [`RunError`], never a
/// zero-row write that looks like a lost race.
pub async fn cancel_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    error_class: &str,
) -> Result<Option<Run>, RunStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM run WHERE tenant_id = $1 AND id = $2 FOR UPDATE");
    let row: Option<RunRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let is_root = row.parent_run_id.is_none();
    let run: Run = row.try_into()?;
    if run.status == RunStatus::Abandoned {
        return Err(RunStoreError::RunAbandoned);
    }
    if run.status.is_terminal() {
        return Ok(None);
    }
    // Ask the domain first: an illegal pair is a refused transition, not a silent zero-row
    // write. The statement below repeats the guard in SQL so a concurrent writer cannot slip
    // between the read and the write.
    run.transition(RunStatus::Cancelled)?;
    let sql = format!(
        "UPDATE run
            SET status = 'cancelled', error_class = $3,
                version = version + 1, updated_at = now(),
                finished_at = coalesce(finished_at, now())
          WHERE tenant_id = $1 AND id = $2
            AND status NOT IN ('succeeded', 'failed', 'cancelled', 'abandoned')
         RETURNING {COLUMNS}"
    );
    let row: Option<RunRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .bind(error_class)
        .fetch_optional(&mut *conn)
        .await?;
    let cancelled = row.map(Run::try_from).transpose()?;
    // A cancel is a terminal outcome of the work package: the next run must see it. Every other
    // terminal path goes through `transition_run_tx`/`fail_run_tx`, which write the row; this
    // function writes its own status, so it owes the same row in the same transaction.
    if let Some(run) = &cancelled {
        Box::pin(record_run_memory(conn, tenant, run, is_root)).await?;
    }
    // The run tree is one unit of work: an expired gate (or any caller of this store function)
    // must not leave a live child holding `uq_run_child_live` on a cancelled parent.
    if cancelled.is_some() {
        cancel_descendants_tx(conn, tenant, run_id).await?;
    }
    Ok(cancelled)
}

/// Cancel every LIVE descendant of a run, recursively.
///
/// The approval-expiry and reaper paths cancel the ROOT they own; a root's children are
/// separate runs with their own driving jobs, so without this sweep they would stay
/// `queued`/`running` forever after their parent is cancelled (a zombie subtree that holds
/// `uq_run_child_live` on its edges). Depth-first through the whole tree, live-only at the
/// write: a terminal descendant is history and is left alone.
///
/// Returns the rows that moved to `cancelled`, so the caller can emit one `run.cancelled` per
/// child in its own transaction. The named `run_id` itself is never touched — its own
/// transition belongs to the caller.
pub async fn cancel_descendants_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Vec<Run>, RunStoreError> {
    let sql = format!(
        "WITH RECURSIVE descendants AS (
             SELECT id FROM run WHERE tenant_id = $1 AND parent_run_id = $2
             UNION
             SELECT child.id
               FROM run child
               JOIN descendants parent ON child.parent_run_id = parent.id
              WHERE child.tenant_id = $1
         )
         UPDATE run
            SET status = 'cancelled',
                version = version + 1,
                updated_at = now(),
                finished_at = coalesce(finished_at, now())
          WHERE tenant_id = $1
            AND id IN (SELECT id FROM descendants)
            AND status IN ('queued', 'running', 'waiting_approval')
         RETURNING {COLUMNS}"
    );
    let rows: Vec<RunRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_all(&mut *conn)
        .await?;
    rows.into_iter().map(Run::try_from).collect()
}
