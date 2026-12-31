#![forbid(unsafe_code)]
//! The control plane's request and response documents.
//!
//! Every type derives `serde` **and** `schemars::JsonSchema` from the same fields, so the
//! input validator, the OpenAPI operation and the MCP tool cannot disagree (S04 §5.1).
//!
//! The three shared envelopes are CONTRACT §6's, not this module's: [`PageIn`]/[`Page`] come
//! from [`crate::views`] and [`IdIn`] is re-exported from the board surface that first shipped
//! it. A slice names them; it never re-specifies their fields.
//!
//! Ids on the wire are strings (they serialise identically from `Uuid`, and an output
//! document is a representation, not a bind list); ids in an **input** are `Uuid`, so a
//! malformed id is a schema error at the edge rather than a string the store has to parse.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

pub use crate::board::views::IdIn;
pub use crate::views::{EmptyIn, Page, PageIn};

// ── claims ──────────────────────────────────────────────────────────────────────────────

/// `cards.claim` — the `If-Match` version is the request's precondition, never a body field.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimIn {
    /// The card to claim, resolved under the caller's tenant.
    pub card_id: Uuid,
    /// The lease length in seconds; the store's default applies when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_s: Option<i64>,
}

/// `cards.renew` — the fence from the claim response, not the card's version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RenewIn {
    /// The claimed card.
    pub card_id: Uuid,
    /// The `claim_fence` the holder was granted.
    pub claim_fence: i64,
}

/// `cards.release` — an absent fence releases unconditionally.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReleaseIn {
    /// The claimed card.
    pub card_id: Uuid,
    /// The holder's fence; when present a stale fence releases nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_fence: Option<i64>,
}

/// `cards.claim` / `.renew` / `.release` — the claim state after the write.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimOut {
    /// The card's monotonic claim fence; a completion must present it.
    pub claim_fence: i64,
    /// The card's new version (the `ETag` of its representation).
    pub version: i64,
    /// The lease deadline; `null` when the claim was released.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease_expires_at: Option<DateTime<Utc>>,
}

// ── runs ────────────────────────────────────────────────────────────────────────────────

/// `runs.create` — the card whose work this run executes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunCreateIn {
    /// The card the run executes.
    pub card_id: Uuid,
    /// Links the run to the trigger that created it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<Uuid>,
    /// The organisation binding the run executes under (T0, SPEC_V2 §4.4). When absent, the
    /// card's own `job_binding_id` is used; naming a binding that differs from the card's is
    /// refused `422 card_binding_mismatch`. When present (or inherited), the run records the
    /// binding and the release it pins; a retired binding or a stale pin is refused
    /// `409 job_binding_stale` before the run is written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_binding_id: Option<Uuid>,
    /// The release the caller expects the binding to pin. Must equal the binding's pin; omit to
    /// accept the binding's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_hash: Option<String>,
    /// The run's own inputs. `limits.cost_budget_usd` is the spend ceiling an internal-agent run
    /// must declare when its binding declares none (D45); the store and the executor read it.
    #[serde(default)]
    pub inputs: serde_json::Value,
    /// The §5.8 scenario plan this run executes, when the card is a work package. Omit to record
    /// an **empty** plan: the run certifies only the scenarios the caller names, so an unnamed
    /// run verifies nothing by default. A named key must resolve to one of the card's scenarios,
    /// or the run is refused `422 work_package_scenario_unknown`. The run records the plan and
    /// pins the spec version it started from (conveyor#1099, #1459).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario_keys: Option<Vec<String>>,
}

/// `runs.finish` — how the run ended.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunFinishIn {
    /// The run id.
    pub id: Uuid,
    /// `succeeded` or `failed`.
    pub outcome: String,
    /// A stable machine-readable failure class, when the run failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_class: Option<String>,
    /// A human-readable failure message, when the run failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

/// `runs.cancel` — withdraw a run before it finishes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunCancelIn {
    /// The run id.
    pub id: Uuid,
    /// Why it was cancelled; recorded on the event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `runs.abandon` — end a live run in the terminal `abandoned` state (MECH.3.2).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunAbandonIn {
    /// The run id.
    pub id: Uuid,
    /// Why it was abandoned; recorded on the event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `runs.list` — the queue's filters plus the shared page envelope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunListIn {
    /// Only runs in this status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Only runs of this card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// The shared pagination envelope (cursor + limit).
    #[serde(flatten)]
    pub page: PageIn,
}

/// One run as every run action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunOut {
    /// The run id.
    pub id: String,
    /// The card it executes, when it is card-scoped.
    pub card_id: Option<String>,
    /// The owning project.
    pub project_id: String,
    /// `queued | running | waiting_approval | succeeded | failed | cancelled | abandoned`.
    pub status: String,
    /// The attempt number, starting at 1.
    pub attempt: i32,
    /// A stable machine-readable failure class, when failed.
    pub error_class: Option<String>,
    /// A human-readable failure message, when failed.
    pub error_message: Option<String>,
    /// When execution started.
    pub started_at: Option<DateTime<Utc>>,
    /// When execution finished.
    pub finished_at: Option<DateTime<Utc>>,
    /// The row version.
    pub version: i64,
    /// The process step this run is a child of, when its parent runs a process.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_step_id: Option<String>,
    /// The workflow node this run is a child of, when its parent runs a workflow (0037).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow_step_id: Option<String>,
    /// The job binding this run pinned (T18-3c).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_binding_id: Option<String>,
    /// The release the binding pinned (T18-3c).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_hash: Option<String>,
    /// The executor kind pinned when the run was created (T18-3c).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executor_kind: Option<String>,
    /// When the run row was created.
    pub created_at: DateTime<Utc>,
    /// The §5.8 scenario plan the run executes — a creation snapshot (conveyor#1099).
    #[serde(default)]
    pub scenario_keys: Vec<String>,
    /// The `work_package_spec.version` the plan was taken from; `None` for a non-work package.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work_package_spec_version: Option<i64>,
    /// The run's declared outputs, keyed by the process's `outputs` names (S18 P3b).
    ///
    /// `runs.get` composes it from the terminal step's stored output: each declared name resolves
    /// against `steps.<n>.output`, and an `agent.run` step's unresolved name is its answer
    /// `steps.<n>.output.output` (the `AgentRunOut.output`) — the `swebench-fix` mapping
    /// `patch → steps.<n>.output.output`. A declared name that resolves to nothing is `null`, never
    /// invented; a run with no declared outputs (or no process) is `null`, not `{}`. Every other
    /// run action returns `null`, because only the detail read loads the trace.
    #[serde(default)]
    pub output: Value,
}

/// `runs.get` — the run to read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunGetIn {
    /// The run id.
    pub id: Uuid,
}

/// `runs.ancestors` — the run whose lineage is read (the same id field as `runs.get`).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunAncestorsIn {
    /// The run id.
    pub id: Uuid,
}

/// `runs.ancestors` — the ancestor chain, nearest first, each ancestor in `runs.get`'s run
/// vocabulary (id, status, executor kind, binding pin and release pin).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunAncestorsOut {
    /// The ancestors, immediate parent first and the root last.
    pub ancestors: Vec<RunOut>,
}

/// `runs.checkpoints_get` — the run whose checkpoints are read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunCheckpointsGetIn {
    /// The run id.
    pub run_id: Uuid,
}

/// One checkpoint: the `run_step` attempt row the procedure wrote, in procedure order.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunCheckpointOut {
    /// The checkpoint (run_step) id.
    pub id: String,
    /// The run it belongs to.
    pub run_id: String,
    /// 1-based order the procedure wrote.
    pub position: i32,
    /// The attempt number; a retry appends a new checkpoint row.
    pub attempt: i32,
    /// The action this checkpoint records.
    pub action: String,
    /// `queued | running | succeeded | failed | skipped`.
    pub status: String,
    /// The resolved input.
    pub input: Value,
    /// The recorded output (`runs.checkpoints_edit`'s mapped-editable field).
    pub output: Value,
    /// The failure message, when the step failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The If-Match version.
    pub version: i64,
}

/// `runs.checkpoints_get` — the run and its checkpoints in procedure order.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunCheckpointsOut {
    /// The run id.
    pub run_id: String,
    /// Checkpoints ordered by position then attempt (the order the procedure wrote them).
    pub checkpoints: Vec<RunCheckpointOut>,
}

/// `runs.checkpoints_edit` — the checkpoint and the mapped-editable fields to write.
///
/// The expected checkpoint version is the request's `If-Match` (CONTRACT §3), never a body
/// field. `fields` is keyed by the checkpoint field's name so a field the mapping does not
/// mark editable is refused as `422` invalid input naming that field.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunCheckpointEditIn {
    /// The run the checkpoint belongs to.
    pub run_id: Uuid,
    /// The checkpoint (run_step) id.
    pub checkpoint_id: Uuid,
    /// Field updates keyed by field name; only the mapped-editable fields are accepted.
    pub fields: BTreeMap<String, Value>,
}

/// `runs.restart_plan` — the run to preview a restart for, optionally from one checkpoint.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunRestartPlanIn {
    /// The run id.
    pub id: Uuid,
    /// The checkpoint to restart from; omit to re-run only the steps without a reusable result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkpoint_id: Option<Uuid>,
}

/// One step's disposition in a restart plan.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunRestartPlanStepOut {
    /// 1-based step position in procedure order.
    pub position: i32,
    /// The latest checkpoint (run_step) row for this position.
    pub checkpoint_id: String,
    /// The action the step invokes.
    pub action: String,
    /// The latest attempt's recorded status.
    pub status: String,
    /// `reuse` when the recorded result is kept; `rerun` when the step runs again.
    pub plan: String,
    /// A stable machine code for the disposition (`unchanged`, `failed`, `not_run`, `skipped`,
    /// `from_checkpoint`, `upstream_rerun`).
    pub reason: String,
}

/// `runs.restart_plan` — a dry-run restart preview; nothing is written.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunRestartPlanOut {
    /// The run the plan was computed for.
    pub run_id: String,
    /// `partial` when at least one step's result is reused; `full` when every step reruns.
    pub mode: String,
    /// The checkpoint the plan restarts from, when the caller selected one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkpoint_id: Option<String>,
    /// One entry per step position in procedure order.
    pub steps: Vec<RunRestartPlanStepOut>,
}

/// One `run_step` row as `runs.get` returns it: the trace, one row per attempt.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunStepOut {
    /// The row id.
    pub id: String,
    /// The process step this row came from, when it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_step_id: Option<String>,
    /// 1-based order within the run.
    pub position: i32,
    /// The attempt number; a retry appends a new row.
    pub attempt: i32,
    /// The action this step invokes.
    pub action: String,
    /// `queued | running | succeeded | failed | skipped`.
    pub status: String,
    /// The resolved input.
    pub input: Value,
    /// The action's output, once it succeeded.
    pub output: Value,
    /// The failure message, when it failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The judge's verdict document (S13 §5.5): decision, score, reason, the criteria names it
    /// judged against and the hash of the output it judged. Absent for a step with no SOP or a
    /// gate (the human decision IS the inspection).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judge: Option<Value>,
    /// When the step started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<Utc>>,
    /// When the step finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<DateTime<Utc>>,
    /// The §5.8 scenario keys this attempt verifies (conveyor#1099); empty means it verifies
    /// nothing.
    #[serde(default)]
    pub scenario_keys: Vec<String>,
}

/// The process a run executes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunProcessRef {
    /// The process version's row id.
    pub id: String,
    /// Its title.
    pub title: String,
    /// The version within its key family.
    pub version: i64,
}

/// `runs.get` — one run with its steps, gates, card, process and inputs.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunGetOut {
    /// The run itself, in the queue's projection.
    pub run: RunOut,
    /// The run's trace, ordered by position then attempt.
    pub steps: Vec<RunStepOut>,
    /// Gates scoped to this run.
    pub approvals: Vec<ApprovalOut>,
    /// The process, when the run is process-driven.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process: Option<RunProcessRef>,
    /// The `run.execute` job driving this run; `null` when none exists (#1317).
    ///
    /// Always serialised, so a client can tell "no job" from an older server. `default` is
    /// deserialisation-only: a stored body from before the field still parses.
    #[serde(default)]
    pub job: Option<RunJobOut>,
    /// This run's edge in the S13 run tree and its direct children.
    pub tree: RunTreeOut,
    /// The caller-supplied run inputs.
    pub inputs: Value,
}

/// The `run.execute` job that drives a run (#1317) — the read an operator needs to tell a run
/// that is being worked from one nobody has claimed.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunJobOut {
    /// The job id.
    pub id: String,
    /// The job kind (`run.execute`).
    pub kind: String,
    /// `pending | running | succeeded | failed | dead`.
    pub status: String,
    /// Attempts so far.
    pub attempts: i32,
    /// The lease deadline while a worker holds the job; `null` otherwise.
    pub lease_until: Option<DateTime<Utc>>,
}

/// One run's place in the run tree (S13): its parent edge and its direct children.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunTreeOut {
    /// The run that started this one; `None` for a card/project root.
    pub parent_run_id: Option<String>,
    /// The `process_step` that started this run, when it is a child.
    pub step_id: Option<String>,
    /// 0 for a root, up to 3.
    pub depth: i32,
    /// Direct children, oldest first.
    pub children: Vec<RunTreeChildOut>,
}

/// One direct child edge of a run.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunTreeChildOut {
    /// The child run.
    pub id: String,
    /// Its status.
    pub status: String,
    /// The parent's `process_step` that started it.
    pub step_id: Option<String>,
    /// Its depth (the parent's + 1).
    pub depth: i32,
}

// ── approvals ───────────────────────────────────────────────────────────────────────────

/// `approvals.decide` — one approver's decision. There is no version: a gate is decided by a
/// quorum count, so the write is status-guarded (CONTRACT §3).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ApprovalDecideIn {
    /// The approval id.
    pub approval_id: Uuid,
    /// `approve` or `reject`.
    pub decision: String,
    /// A free-text note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Per-item decisions, when the gate covers several items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_decisions: Option<Value>,
    /// A delegated decision is recorded as `decided_by_kind='rule'` with the reference in
    /// `via`, never as a human decision: the audit says a policy acted under a named decision,
    /// and a gate that requires a person accepts it only by naming its delegation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delegation_ref: Option<Uuid>,
}

/// One acceptance scenario's evidence for a work package's `card_done` gate.
///
/// Exactly one of `run_id`, `step_id` or `proof_id` names what verifies the scenario.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScenarioEvidenceIn {
    /// The scenario key from the card's work-package spec.
    pub scenario: String,
    /// A run of the gate's card that exercises the scenario.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// A step of one of the gate's card's runs that exercises the scenario.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step_id: Option<Uuid>,
    /// A verified Lean certificate for the card's scenario contract that proves the scenario.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof_id: Option<Uuid>,
}

/// `approvals.request` — a question posed for a human to decide (S06b §5).
///
/// This is the agent's only path to a person, and it is how a project mid-run asks something
/// that no `run → waiting_approval` transition produced. At least one of `project_id`,
/// `card_id` or `run_id` is required — **unless** the gate names a destructive `action`, in
/// which case its computed `target` is its identity and it stands on its own (#285). A gate
/// with neither a parent nor a target belongs to no list anybody reads, so it could only ever
/// expire, and is refused.
///
/// `gate` and `kind` are free text on the row. The convention is a
/// `catalogue_entry(kind='gate')` code, but nothing seeds that catalogue and every existing
/// gate (`open_gate_tx`'s callers) is opened with a plain name, so this action refuses a
/// **blank** name and does not fail closed on a vocabulary nobody populates.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ApprovalRequestIn {
    /// The project the question belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// The card the question belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// The run the question belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// The gate name.
    pub gate: String,
    /// The gate's kind.
    pub kind: String,
    /// What is being asked; stored in `meta.description`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The answer the requester proposes; stored in `meta.proposed_answer`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposed_answer: Option<String>,
    /// The change request this gate decides (the `change` gate), stored in `meta.change_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_id: Option<Uuid>,
    /// A free-text question sets this; the decision writer refuses an empty note on such a gate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requires_answer: Option<bool>,
    /// The decisions a responder may give; stored in `meta.allowed_decisions`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_decisions: Option<Value>,
    /// The exact thing this gate authorises, stored in `meta.target`.
    ///
    /// A destructive action refuses to run unless the approval's target equals the target the
    /// call names — an approval for one deployment can never authorise a restart of another.
    /// Optional because every gate that predates the ops writes has none; a gate with no target
    /// authorises no destructive call.
    ///
    /// Prefer `action` + `input` below: the target string is then computed by the action itself
    /// (#282), so a caller cannot mistype it into a gate that authorises nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// The destructive action this gate will authorise (#282).
    ///
    /// When present, `input` must be the input that action will be invoked with, and
    /// `meta.target` is computed from it by the same function the invoke boundary uses. That is
    /// what makes an approval and the call it authorises agree by construction rather than by a
    /// caller copying a string correctly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The input the named `action` will be invoked with; ignored without `action`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<Value>,
    /// What the approver is shown as the proposed change (stored in `meta.proposed_input`).
    ///
    /// `input` above is the input the *target* is computed from; this is the same document kept
    /// for the approvals screen so a person can read exactly what will run (#285). Optional and
    /// usually equal to `input`; a caller may omit it for an input it does not want to expose.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposed_input: Option<Value>,
    /// How many distinct approvals resolve it. Defaults to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_decisions: Option<u16>,
    /// When the expiry job may resolve it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
    /// The typed evidence the gate resolves against (T3, #74). Stored in `meta.evidence`.
    #[serde(default)]
    pub evidence: Vec<crate::pm::EvidenceRef>,
    /// Per-scenario evidence for a work package's `card_done` gate: each item names a scenario and exactly one of a run, a step or a verified Lean proof of that same card, appended to `meta.evidence` in the shape the done gate reads.
    #[serde(default)]
    pub scenario_evidence: Vec<ScenarioEvidenceIn>,
    /// Refuse an empty evidence list when true.
    #[serde(default)]
    pub require_evidence: bool,
    /// A non-empty reason opens an evidence-less gate (stored in `meta.evidence_waiver`); an
    /// empty reason is not a waiver, so a gate that requires evidence is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_waiver_reason: Option<String>,
    /// Evidence kinds this gate refuses to open without (#746).
    ///
    /// `require_evidence` only refuses an *empty* list, so a caller that omits the proof is still
    /// accepted — advisory, not a gate. Naming a kind here is what makes it required: the
    /// programme release gate names `lean_proof`.
    #[serde(default)]
    pub required_kinds: Vec<String>,
    /// The specification digest a `lean_proof` evidence item must answer (#744).
    ///
    /// Stored in `meta.pinned_spec_sha256` beside the resolved evidence. A `lean_proof` item on
    /// a gate without a pin is refused: a certificate proves a statement about a named
    /// specification, and an unnamed one can be satisfied by any proof at all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_spec_sha256: Option<String>,
    /// The weakest link grade a `lean_proof` evidence item may carry (#2335): `assumed`,
    /// `traced` or `extracted`. Unset keeps today's behaviour (no link-grade check).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_link_grade: Option<String>,
}

/// `approvals.escalate` — escalate a pending approval without deciding it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ApprovalEscalateIn {
    /// The pending approval to escalate.
    pub approval_id: Uuid,
    /// Why the approval is escalated; recorded on the escalation approval.
    pub reason: String,
}

/// `approvals.list` — the gate filters plus the shared page envelope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ApprovalListIn {
    /// Only gates in this status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Only gates of this run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// Only gates of this card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// Only gates of this project — includes its cards' gates and its runs' gates (S06c's
    /// `inputRequests` reads a project's pending approvals through this filter).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// Only gates that sign off this eval (S19). An eval gate carries no run, card or project,
    /// so this is the only filter that can list a sign-off tab.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eval_id: Option<Uuid>,
    /// The shared pagination envelope (cursor + limit).
    #[serde(flatten)]
    pub page: PageIn,
}

/// A question about the kind of a project or request, in the parts a screen shows (conveyor#4714).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ApprovalQuestionOut {
    /// The question itself.
    pub question: String,
    /// The idea, in the words of whoever had it.
    pub words: String,
    /// What happens after an answer.
    pub after: String,
    /// What it means that none of the choices fits, which is a `reject`.
    pub if_none: String,
    /// The choices. An `approve` whose note is a choice's `title` picks it.
    pub choices: Vec<ApprovalChoiceOut>,
}

/// One answer a person can pick.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ApprovalChoiceOut {
    /// Its name.
    pub title: String,
    /// What it means.
    pub explain: String,
}

/// One approval gate as `approvals.decide` and `.list` return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ApprovalOut {
    /// The approval id.
    pub id: String,
    /// The gated run, when run-scoped.
    pub run_id: Option<String>,
    /// The gated card, when card-scoped.
    pub card_id: Option<String>,
    /// The owning project, when known.
    pub project_id: Option<String>,
    /// The eval this gate signs off (S19), when it is a sign-off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eval_id: Option<String>,
    /// The gate name (`catalogue_entry(kind='gate').code`).
    ///
    /// For an action gate this **is** the action's name: `approvals.request` refuses a request
    /// whose `gate` disagrees with the `action` it names, so the approvals screen can render it
    /// as the action without a second field (#285).
    pub gate: String,
    /// The gate's kind.
    pub kind: String,
    /// `pending | approved | rejected | expired | voided`.
    pub status: String,
    /// The exact thing this gate authorises, when it names one (`meta.target`).
    ///
    /// A destructive call is refused unless this equals the target it computes, so this is the
    /// string that tells an approver what they are approving.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// What was asked, in the requester's words (`meta.description`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The answer the requester proposed (`meta.proposed_answer`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposed_answer: Option<String>,
    /// Whether a decision must carry an answer in its note (`meta.requires_answer`).
    #[serde(default)]
    pub requires_answer: bool,
    /// The decisions a responder may give (`meta.allowed_decisions`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_decisions: Option<Value>,
    /// The parts of a question about the kind of a project or request; absent on any other gate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<ApprovalQuestionOut>,
    /// The input the approved call will run with (`meta.proposed_input`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposed_input: Option<Value>,
    /// The typed evidence the gate resolved (`meta.evidence`): `[{kind, id}]`.
    ///
    /// A gate asked to resolve evidence records what it resolved (T3), so an approver reads the
    /// record the gate protects, not only the requester's description. Absent on a gate that
    /// carried none — never an empty list pretending the question was asked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<Value>,
    /// Who posed the gate, when a person did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_by: Option<String>,
    /// That person's label: display name, else email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_by_label: Option<String>,
    /// The quorum: this many distinct approvals resolve the gate.
    pub required_decisions: u16,
    /// Approvals recorded so far.
    pub approvals: u16,
    /// When the expiry job may resolve it.
    pub expires_at: Option<DateTime<Utc>>,
    /// The row version.
    pub version: i64,
    /// When the gate was requested.
    pub created_at: DateTime<Utc>,
    /// Every decision recorded on the gate, oldest first. A count cannot show who decided or
    /// through which channel, which is what the cockpit must render.
    #[serde(default)]
    pub decisions: Vec<ApprovalDecisionOut>,
}

/// One recorded decision on a gate (`approval_decision` is immutable: this is a fact).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ApprovalDecisionOut {
    /// The deciding `app_user`.
    pub approver_id: String,
    /// The approver's label: display name, else email.
    pub approver: String,
    /// `approve | reject`.
    pub decision: String,
    /// The note the decider left (`''` when absent).
    pub note: String,
    /// `human | triage_agent | rule | agent` — an agent's decision is visibly not a person's.
    pub decided_by_kind: String,
    /// The transport attribution recorded by the writer (`via.channel` and its siblings).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<Value>,
    /// When the decision was recorded.
    pub decided_at: DateTime<Utc>,
}

// ── andon ───────────────────────────────────────────────────────────────────────────────

/// `andon.engage` — which cord is being pulled and why.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AndonEngageIn {
    /// The reason, recorded on the row and the event.
    pub reason: String,
    /// D78's scope kind (`tenant`, `floor`, `group`, `agent`, `portfolio`, `programme`,
    /// `project`, `work_package`). Absent is the tenant-global cord.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_kind: Option<String>,
    /// The scope row; exactly one for every local kind and none for `tenant`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_id: Option<Uuid>,
}

/// `andon.release` — which cord is being released.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AndonReleaseIn {
    /// D78's scope kind; absent is the tenant-global cord.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_kind: Option<String>,
    /// The scope row; exactly one for every local kind and none for `tenant`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_id: Option<Uuid>,
}

/// `andon.state` / `andon.history` — which cord to read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AndonScopeIn {
    /// D78's scope kind; absent is the tenant-global cord.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_kind: Option<String>,
    /// The scope row; exactly one for every local kind and none for `tenant`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_id: Option<Uuid>,
}

/// `andon.engage` / `.release` / `.state` — one cord's current state.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AndonOut {
    /// The scope kind the row stops (`tenant` for the global cord).
    pub scope_kind: String,
    /// The scoped row; `None` exactly for the tenant cord.
    pub scope_id: Option<String>,
    /// Whether the cord is currently pulled.
    pub engaged: bool,
    /// Who pulled it.
    pub engaged_by: Option<String>,
    /// When it was last pulled.
    pub engaged_at: Option<DateTime<Utc>>,
    /// When it was last released.
    pub released_at: Option<DateTime<Utc>>,
    /// Why it was pulled.
    pub reason: String,
    /// The row version.
    pub version: i64,
}

/// `andon.history` — the cord's transitions, oldest first.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AndonHistoryOut {
    /// Each `andon.engaged` / `andon.released` transition for the requested scope.
    pub transitions: Vec<AndonTransitionOut>,
}

/// One historical cord transition (D78 makes the scope the filter, not a payload field).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AndonTransitionOut {
    /// `andon.engaged` or `andon.released`.
    pub kind: String,
    /// When the transition committed.
    pub at: DateTime<Utc>,
    /// The actor that appended the transition (a person for a release; engage may be a machine).
    pub actor: Option<String>,
    /// The engage reason; `None` on a release.
    pub reason: Option<String>,
}

// ── messages and notifications ──────────────────────────────────────────────────────────

/// `messages.send` — one piece of content, fanned out to N delivery rows.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MessageSendIn {
    /// The recipients, in the channel's own address form. A send that resolves to nobody is
    /// refused.
    #[serde(default)]
    pub recipients: Vec<String>,
    /// `web | telegram | mcp`.
    pub channel_kind: String,
    /// The content.
    pub body: String,
    /// `text` unless the channel defines another kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Channel-specific payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `messages.send` — the message and one delivery per recipient.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MessageSendOut {
    /// The message id.
    pub message_id: String,
    /// One id per recipient; each is a `delivery.send` dedupe key.
    pub delivery_ids: Vec<String>,
}

/// `notifications.list` — the caller's deliveries, unread first when asked.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct NotificationListIn {
    /// Only deliveries the caller has not acknowledged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<bool>,
    /// The shared pagination envelope (cursor + limit).
    #[serde(flatten)]
    pub page: PageIn,
}

/// One delivery row as the caller's notification inbox sees it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DeliveryOut {
    /// The delivery id.
    pub id: String,
    /// The message it delivers.
    pub message_id: String,
    /// `web | telegram | mcp`.
    pub channel_kind: String,
    /// The channel's address for this recipient.
    pub recipient_ref: String,
    /// `pending | sent | delivered | failed | expired`.
    pub state: String,
    /// How many send attempts were made.
    pub attempts: i32,
    /// The last failure, when one was recorded.
    pub last_error: Option<String>,
    /// When the channel accepted it.
    pub sent_at: Option<DateTime<Utc>>,
    /// When the recipient was known to have received it.
    pub delivered_at: Option<DateTime<Utc>>,
    /// When an undelivered row stops being retried.
    pub expires_at: Option<DateTime<Utc>>,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
}

/// `notifications.update` — one channel preference for the calling user.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct NotificationUpdateIn {
    /// `web | telegram | mcp`.
    pub channel_kind: String,
    /// Turn this channel on or off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The quiet-hours window, when the channel honours one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quiet_hours: Option<Value>,
}

/// `notifications.update` — the stored preference.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct NotificationPreference {
    /// `web | telegram | mcp`.
    pub channel_kind: String,
    /// Whether the channel is enabled.
    pub enabled: bool,
    /// The quiet-hours window.
    pub quiet_hours: Value,
}

// ── channels ────────────────────────────────────────────────────────────────────────────

/// `channels.bind` — a tenant's channel route (platform-admin, audited).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelBindIn {
    /// The tenant the binding belongs to.
    pub tenant_id: Uuid,
    /// `web | telegram | mcp`.
    pub channel_kind: String,
    /// The route selector (a project key, `default`, or the channel's own id).
    pub route_key: String,
    /// Chat id, topic id, bot reference — secrets by reference only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<Value>,
}

/// One channel binding.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelBindingOut {
    /// The binding id.
    pub id: String,
    /// The tenant that owns it.
    pub tenant_id: String,
    /// `web | telegram | mcp`.
    pub channel_kind: String,
    /// The route selector.
    pub route_key: String,
    /// The channel configuration.
    pub config: Value,
    /// Whether the binding currently receives traffic.
    pub active: bool,
}

/// `channels.unbind` — the binding to deactivate.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelUnbindIn {
    /// The tenant the binding belongs to.
    pub tenant_id: Uuid,
    /// `web | telegram | mcp`.
    pub channel_kind: String,
    /// The route selector.
    pub route_key: String,
}

// ── S06d: the connector catalogue and the grant matrix ─────────────────────────────────

/// `channels.kinds` — one connector kind this build serves.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelKindOut {
    /// `telegram`, `webhook`, `web`, `mcp`, …
    pub kind: String,
    /// The human label.
    pub label: String,
    /// Whether the dispatcher may offer it requests.
    pub can_send: bool,
    /// Whether the generic inbound route can receive from it.
    pub can_receive: bool,
    /// `provisioned | credential | human`.
    pub identity: String,
    /// The typed config schema the web form renders.
    pub config_schema: Value,
    /// Config fields whose value is the name of a sealed secret.
    pub secret_fields: Vec<String>,
    /// The compiled grant default for a machine kind.
    pub default_actions: Vec<String>,
    /// Onboarding instructions for the operator.
    pub instructions: String,
}

/// `channels.kinds` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelKindsOut {
    /// Every built-in kind.
    pub kinds: Vec<ChannelKindOut>,
}

/// One binding in the admin projection.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelBindingAdminOut {
    /// The binding id.
    pub id: String,
    /// The tenant that owns it.
    pub tenant_id: String,
    /// The connector kind.
    pub channel_kind: String,
    /// The route selector.
    pub route_key: String,
    /// The non-secret config (secret fields hold names, never values).
    pub config: Value,
    /// Whether the binding currently receives traffic.
    pub active: bool,
    /// The generic inbound path, when the kind can receive.
    pub inbound_url: Option<String>,
    /// Each declared secret field and whether its named secret exists.
    pub secrets_set: std::collections::BTreeMap<String, bool>,
}

/// `channels.get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelGetIn {
    /// The binding id.
    pub binding_id: Uuid,
}

/// `channels.list` takes nothing.
pub type ChannelListIn = crate::views::EmptyIn;

/// `channels.list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelListOut {
    /// Every binding of the tenant.
    pub bindings: Vec<ChannelBindingAdminOut>,
}

/// `channels.test` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelTestIn {
    /// The binding to exercise.
    pub binding_id: Uuid,
}

/// `channels.test` output: the queued message and delivery.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelTestOut {
    /// The queued message.
    pub message_id: String,
    /// Its delivery; its state is the proof the config works.
    pub delivery_id: String,
}

/// `channels.webhook_repair` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelWebhookRepairIn {
    /// The binding whose bot webhook should be registered.
    pub binding_id: Uuid,
}

/// Telegram `getWebhookInfo` health for a binding.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelWebhookHealthOut {
    /// The URL Telegram reports as registered, if any.
    pub url: Option<String>,
    /// How many updates Telegram is still holding for delivery.
    pub pending_update_count: i64,
    /// Unix timestamp of the last delivery error, if any.
    pub last_error_date: Option<i64>,
    /// The last delivery error message, if any.
    pub last_error_message: Option<String>,
    /// True when the registered URL matches this binding and there is no recorded error.
    pub healthy: bool,
}

/// `channels.webhook_repair` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelWebhookRepairOut {
    /// The binding id.
    pub binding_id: String,
    /// The bot id Telegram `getMe` reported.
    pub external_id: String,
    /// The bot username, when Telegram reports one.
    pub bot_username: Option<String>,
    /// The public inbound URL registered with `setWebhook`.
    pub webhook_url: String,
    /// True when `setWebhook` succeeded.
    pub set_webhook: bool,
    /// `getWebhookInfo` health after registration.
    pub webhook_info: ChannelWebhookHealthOut,
}

/// One cell of the connector × action matrix.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelPolicyAction {
    /// The action name.
    pub action: String,
    /// The kind's compiled default.
    pub default: bool,
    /// The effective answer (override or default), after the floor.
    pub allowed: bool,
    /// True when the tenant stored this cell.
    pub overridden: bool,
    /// False when the floor or the action's shape closes it to every machine.
    pub grantable: bool,
    /// Why it is not grantable (`human sign-off`, `administration`, …).
    pub denial: Option<String>,
}

/// One resource group in the matrix.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelPolicyGroup {
    /// The action-name resource half.
    pub resource: String,
    /// Its actions.
    pub actions: Vec<ChannelPolicyAction>,
}

/// One binding summarised beside its kind's matrix.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelPolicyBinding {
    /// The route selector.
    pub route_key: String,
    /// Whether it is live.
    pub active: bool,
    /// The inbound path, when the kind can receive.
    pub inbound_url: Option<String>,
}

/// The provisioned identity shown beside a kind.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelIdentityOut {
    /// The `app_user` id.
    pub user_id: String,
    /// The deterministic subject.
    pub subject: String,
    /// The display name.
    pub display_name: String,
}

/// One machine kind's authorization card.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelPolicyChannel {
    /// The connector kind.
    pub channel_kind: String,
    /// The human label.
    pub label: String,
    /// Whether any active binding exists.
    pub bound: bool,
    /// Its bindings.
    pub bindings: Vec<ChannelPolicyBinding>,
    /// The provisioned identity (absent for a credential-identity kind).
    pub identity: Option<ChannelIdentityOut>,
    /// The action matrix, grouped by resource.
    pub groups: Vec<ChannelPolicyGroup>,
}

/// `channels.policy_get|set|reset` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelPolicyView {
    /// One card per machine connector kind.
    pub channels: Vec<ChannelPolicyChannel>,
}

/// One override in `channels.policy_set`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelPolicyEntryIn {
    /// The action name.
    pub action: String,
    /// Whether the channel may invoke it.
    pub allowed: bool,
}

/// `channels.policy_set` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelPolicySetIn {
    /// The machine connector kind.
    pub channel_kind: String,
    /// The complete override set for that kind; an omitted action uses the compiled default.
    pub entries: Vec<ChannelPolicyEntryIn>,
}

/// `channels.policy_reset` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChannelPolicyResetIn {
    /// The machine connector kind.
    pub channel_kind: String,
}

/// One action's gating policy as `approval_policies.*` returns it (#282, extended by T6).
///
/// A policy the tenant never set still has an answer here: the strict default, so a reader never
/// has to interpret an absent row as a decision.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ApprovalPolicyOut {
    /// The action the policy governs.
    pub action: String,
    /// `required` — an approved approval naming the exact target is needed; `waived` — it is not.
    pub approval: String,
    /// `forbidden` — the requester cannot decide its own gate (§5.4); `allowed` — they may.
    pub self_approval: String,
    /// `human` — a person decides the gate (the default); `auto` — the tenant's earned
    /// auto-merge policy decides when its conditions hold (§6.4); or the lane's explicit
    /// non-governance kinds `triage_agent`, `rule`, `agent`, `service` (§5.4).
    pub approver_kind: String,
    /// The typed conditions an auto policy carries; empty for a human policy.
    pub conditions: Value,
    /// When an auto policy stops applying; `null` for a human policy.
    pub expires_at: Option<DateTime<Utc>>,
    /// How many decisions the gate needs (1 by default; `≥2` is dual control).
    pub required_decisions: u16,
}

impl ApprovalPolicyOut {
    /// The answer for an action that declares no approval target: no policy applies.
    ///
    /// `not_applicable` is a presentation value, not a stored [`ApprovalRequirement`]: the store
    /// keeps its two spellings, and only a read of an ungated action produces this one.
    pub fn not_applicable(action: &str) -> Self {
        Self {
            action: action.to_owned(),
            approval: "not_applicable".to_owned(),
            self_approval: "forbidden".to_owned(),
            approver_kind: "human".to_owned(),
            conditions: Value::Object(serde_json::Map::new()),
            expires_at: None,
            required_decisions: 1,
        }
    }
}

/// `approval_policies.get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApprovalPolicyGetIn {
    /// The action whose policy is asked for.
    pub action: String,
}

/// `approval_policies.set` input — the complete decision for one action.
///
/// Both settings are required: a `set` replaces the whole policy, so leaving one out would mean
/// silently resetting it to the default rather than leaving it alone. The three auto-merge
/// fields are optional; omitting them records the strict human default.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApprovalPolicySetIn {
    /// The action whose gating this decides.
    pub action: String,
    /// `required` or `waived`.
    pub approval: String,
    /// `forbidden` or `allowed`.
    pub self_approval: String,
    /// `human` (default), `auto`, or the explicit non-governance kinds `triage_agent`, `rule`,
    /// `agent`, `service`. `auto` is accepted only for a development gate and requires typed
    /// conditions and a future expiry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approver_kind: Option<String>,
    /// The typed auto-merge conditions (consecutive green runs, revert count, path scope,
    /// independent-reviewer requirement).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conditions: Option<Value>,
    /// When the auto policy expires. Required for `auto`, absent for `human`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
    /// The quorum the gate requires (1 by default; `≥2` is dual control). An `auto` policy
    /// carries 1 — a rule is not a second approver.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_decisions: Option<u16>,
}

/// One row of the global gate vocabulary, as `gate_kinds.list` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GateKindOut {
    /// The gate key every `approval.gate` names.
    pub key: String,
    /// The SAFe value boundary: `team | programme_increment | portfolio | other`.
    pub boundary: String,
    /// How many approving decisions the gate needs.
    pub required_decisions: i32,
    /// What the gate decides; empty when absent.
    pub description: String,
}
