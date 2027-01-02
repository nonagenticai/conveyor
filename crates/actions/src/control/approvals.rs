#![forbid(unsafe_code)]
//! Approval actions: `approvals.decide`, `approvals.list` (S06 §5.2).
//!
//! A decision is one transaction under the gate's row lock
//! (`store::approval::record_decision_tx`); the gate is opened by a run moving to
//! `waiting_approval` (`store::approval::open_gate_tx`) and voided by `runs.cancel`
//! (`store::approval::void_pending_for_run_tx`). Dual control is `required_decisions`, and the
//! `(approval_id, approver_id)` unique index is what stops one approver satisfying it twice.
//!
//! **The decider kind is derived, never client-supplied** (S06 decision 8): `ctx.actor_kind`
//! maps `user → human`, `agent → agent` and `service → rule`, and the transport is recorded in
//! `via`. An HTTP caller therefore cannot claim to be an agent (the HTTP route hardcodes
//! `actor_kind = "user"`).
//!
//! A terminal event is emitted only when the gate reached a terminal state: the first approve
//! under `required_decisions = 2` leaves the gate `pending` and announces nothing, because the
//! gate has not been resolved and a watcher told otherwise would act on a false resolution.

use std::str::FromStr;

use chrono::Utc;
use conveyor_domain::{
    Approval, ApprovalError, ApprovalStatus, DeciderKind, Decision, DecisionKind, RunStatus,
    TenantId,
};
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::CARD_DONE_GATE;
use crate::board::events::{self, RawEvent};
use crate::capability::capabilities::{APPROVED_VERSION, CAPABILITY_PUBLISH_GATE};
use crate::ci_evidence;
use crate::invoke::{ActionError, Authority, HandlerCtx, InvokeRequest};
use crate::scenario_executor::Proof;
use crate::views::{EmptyIn, Page};

use super::views::{
    ApprovalDecideIn, ApprovalDecisionOut, ApprovalEscalateIn, ApprovalListIn, ApprovalOut,
    ApprovalRequestIn, GateKindOut, ScenarioEvidenceIn,
};
use super::{approval_error, invalid, parent_error, store_error};

/// `approval.approved` (S06 §5.6) — the gate reached its quorum.
pub const APPROVAL_APPROVED: &str = "approval.approved";
/// `approval.rejected` (S06 §5.6) — one reject resolves the gate.
pub const APPROVAL_REJECTED: &str = "approval.rejected";

/// Record one approver's decision.
///
/// The gate is decided by a quorum count, so this is status-guarded and takes no `If-Match`
/// (CONTRACT §3). The second decision by the same approver is a `409` from the unique index,
/// never a silent second count.
#[crate::action(
    name = "approvals.decide",
    version = 1,
    kind = "internal",
    scopes = ["approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn approvals_decide(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ApprovalDecideIn,
) -> Result<ApprovalOut, ActionError> {
    let kind = parse_decision(&input.decision)?;
    // #2181 P2: a delegate decision is taken by a rule under a published decision document.
    // Without the reference there is no authority to act under, so it is refused before any row
    // is written.
    if kind == DecisionKind::Delegate && input.delegation_ref.is_none() {
        return Err(invalid(
            "delegation_ref",
            "missing",
            "a delegate decision must name the published decision document it acts under",
        ));
    }
    // A change request is decided with a rationale: the gate's decision note is the rationale,
    // and a decision without one is refused with the same stable code the request path uses, so
    // the change control cannot be approved or returned on a bare click.
    if input
        .note
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .is_empty()
        && let Some(record) =
            store::approval::get_approval_tx(&mut *tx, ctx.tenant, input.approval_id)
                .await
                .map_err(|error| decide_error(error, "approvals.decide"))?
        && record.approval.gate == "change"
    {
        return Err(ActionError::new(
            422,
            "change_rationale_required",
            "a change decision needs a rationale in `note`",
        ));
    }
    // #2181 P1: only a process gate has a re-run edge. A workflow gate has none, and settling
    // its run would make the offered rework a silent rejection; the gate's kind is fixed at
    // open, so this read cannot disagree with the writer below.
    if kind == DecisionKind::Rework {
        let gate_kind = store::approval::get_approval_tx(&mut *tx, ctx.tenant, input.approval_id)
            .await
            .map_err(|_| ActionError::internal())?
            .map(|record| record.approval.kind);
        match gate_kind.as_deref() {
            Some("workflow") => {
                return Err(invalid(
                    "decision",
                    "invalid_value",
                    "rework is unavailable for workflow gates: a workflow gate has no re-run edge",
                ));
            }
            Some("process") | None => {}
            Some(other) => {
                return Err(invalid(
                    "decision",
                    "invalid_value",
                    format!("rework is only available for process gates; this is a {other} gate"),
                ));
            }
        }
    }
    // A delegation names a PUBLISHED decision document in this tenant. It is validated here, so
    // a decision can never cite a delegation that does not exist, is unpublished, or is not a
    // decision. The caller does not thereby become a human: the decision is recorded as a rule
    // acting under that document, and a gate that requires a person accepts it only by name.
    let delegation = match input.delegation_ref {
        Some(reference) => {
            let found: Option<i32> = sqlx::query_scalar(
                "SELECT 1 FROM document
                  WHERE tenant_id = $1 AND id = $2
                    AND status = 'active' AND published_at IS NOT NULL
                    AND category = 'decision'",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(reference)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|_| ActionError::internal())?;
            if found.is_none() {
                return Err(invalid(
                    "delegation_ref",
                    "invalid_value",
                    "the delegation must name a published decision document in this tenant",
                ));
            }
            Some(reference)
        }
        None => None,
    };
    // The transport is DERIVED from the authenticated authority, never from the input
    // (S06 decision 8, extended by S06d). `ctx.channel` is `Some` only for a machine connector;
    // a human session's named surface (MCP/Telegram) rides `ctx.surface`, while a plain web
    // session records `web` and the engine records `internal`. The sender reference is audit
    // evidence (which chat member pressed approve), never an authorization input.
    let via = match ctx.channel.as_ref().or(ctx.surface.as_ref()) {
        Some(channel) => {
            let mut via = serde_json::json!({ "channel": channel.kind() });
            if let Some(sender) = channel.sender_ref() {
                via["sender_ref"] = serde_json::Value::String(sender.to_owned());
            }
            via
        }
        None => serde_json::json!({
            "channel": if ctx.actor_kind == "user" { "web" } else { "internal" }
        }),
    };
    let mut via = via;
    if let Some(reference) = delegation {
        via["delegation_ref"] = serde_json::Value::String(reference.to_string());
    }
    // The admin command acts for a named member: the decision keeps the member as its decider,
    // and records the real route so it is never read as that member's own web-session click.
    if ctx.actor_kind == "human" {
        let member = store::identity::display_name_tx(&mut *tx, ctx.actor_id)
            .await
            .map_err(|_| ActionError::internal())?
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| ctx.actor_id.to_string());
        via["route"] =
            serde_json::Value::String(format!("through the admin command, on behalf of {member}"));
        via["admin_command"] = serde_json::Value::Bool(true);
        via["on_behalf_of"] = serde_json::Value::String(ctx.actor_id.to_string());
    }
    // A decision on a closure gate records the closure-review document's revision and content hash
    // it saw. The close reads it on the project's `closure` gate and refuses as stale when the
    // document changed after the decision.
    if let Some(record) = store::approval::get_approval_tx(&mut *tx, ctx.tenant, input.approval_id)
        .await
        .map_err(|error| decide_error(error, "approvals.decide"))?
        && store::approval::is_closure_gate(&record.approval.gate)
        && let Some(project_id) = record.approval.project_id
    {
        let named = match (
            input.closure_document_id,
            input.closure_document_revision,
            input.closure_document_content_hash.as_deref(),
        ) {
            (None, None, None) => None,
            (Some(id), Some(revision), Some(content_hash)) => {
                Some((id, revision, content_hash.to_owned()))
            }
            _ => {
                return Err(invalid(
                    "closure_document_id",
                    "missing",
                    "a closure decision must name its closure-review document with its revision and content_hash together",
                ));
            }
        };
        let document: Option<store::approval::ClosureDocumentRef> = match named {
            Some((document_id, named_revision, named_content_hash)) => {
                let current = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, "approvals.decide: read the closure review document");
                        ActionError::internal()
                    })?;
                let Some(current) = current else {
                    return Err(ActionError::new(
                        409,
                        "closure_document_stale",
                        format!(
                            "the closure-review document {document_id} does not exist in this tenant"
                        ),
                    ));
                };
                if current.project_id != Some(project_id)
                    || current.category.as_deref() != Some("closure-review")
                {
                    return Err(ActionError::new(
                        409,
                        "closure_document_stale",
                        "the named document is not a closure review of this project",
                    ));
                }
                if current.status != "active" || current.published_at.is_none() {
                    return Err(ActionError::new(
                        409,
                        "closure_document_stale",
                        "the named closure-review document is not published and active",
                    ));
                }
                let current_revision = i64::try_from(current.version.get()).unwrap_or(i64::MAX);
                if current_revision != named_revision
                    || current.content_hash.as_deref() != Some(named_content_hash.as_str())
                {
                    return Err(ActionError::new(
                        409,
                        "closure_document_stale",
                        format!(
                            "the closure-review document {document_id} is at revision {current_revision} / content_hash {:?}, not the revision {named_revision} / content_hash {named_content_hash} the decision named",
                            current.content_hash
                        ),
                    ));
                }
                Some(store::approval::ClosureDocumentRef {
                    id: current.id,
                    revision: current_revision,
                    content_hash: current.content_hash.clone().unwrap_or_default(),
                    published_at: current
                        .published_at
                        .map(|at| at.to_rfc3339())
                        .unwrap_or_default(),
                    updated_at: current.updated_at.to_rfc3339(),
                })
            }
            // A project with no published closure-review document (an archived or folded project
            // is exempt from the mandatory set) has no revision to tie the decision to.
            None => store::approval::latest_closure_review_document_tx(
                &mut *tx, ctx.tenant, project_id,
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "approvals.decide: read the closure review document");
                ActionError::internal()
            })?,
        };
        if let Some(document) = document {
            via["closure_document"] = json!({
                "id": document.id.to_string(),
                "revision": document.revision,
                "content_hash": document.content_hash,
                "published_at": document.published_at,
                "updated_at": document.updated_at,
            });
        }
    }
    // #2181: the row's decision column carries the quorum value (rework stores as the rejection
    // it resolves to, delegate as the approval it counts towards); `via.decision` keeps the
    // exact choice the panel offered, so the audit never loses it.
    if kind != kind.stored() {
        via["decision"] = serde_json::Value::String(kind.as_str().to_owned());
    }
    let decided_by_kind = if delegation.is_some() {
        // Delegated, not human: the audit says a rule acted under a named owner decision.
        DeciderKind::Rule
    } else {
        decider_kind_tx(&mut *tx, &ctx).await?
    };
    // #4593: who may answer a question of the coach, and the card it is about, locked first.
    crate::coach::ensure_may_answer_tx(
        &mut *tx,
        &ctx,
        input.approval_id,
        decided_by_kind == DeciderKind::Human,
    )
    .await?;
    let decision = Decision {
        approver_id: ctx.actor_id,
        kind: kind.stored(),
        note: input.note.unwrap_or_default(),
        decided_by_kind,
        via: Some(via),
        item_decisions: input.item_decisions,
    };

    // The eval gate's second door (W1): a human may decide it only with `evals:approve`.
    // The store writer enforces this for every path, including this one. A human session on
    // the `/mcp` surface is not a machine channel (`ctx.channel` is None), so role authorization
    // applies unchanged.
    let eval_authorized = ctx.channel.is_none()
        && ctx.actor_kind == "user"
        && ctx.holds_scope(crate::spec::Scope::EvalsApprove);
    // The work-package close chain's laya rung is evaluated over the stored BDD spec and the
    // gate's evidence through the real three-call ladder path, before the decision is written.
    ensure_card_done_laya_evaluated(&mut *tx, &ctx, input.approval_id).await?;
    let approval = store::approval::record_decision_tx(
        &mut *tx,
        ctx.tenant,
        input.approval_id,
        &decision,
        eval_authorized,
    )
    .await
    .map_err(|error| decide_error(error, "approvals.decide"))?;
    // §5.8 (conveyor#4591): an approval is given on evidence that proves its scenarios now. The
    // check follows the writer so that every close-chain refusal keeps its precedence, and a
    // refusal here rolls the decision back with this transaction. A rejection is always possible.
    if kind.stored() == DecisionKind::Approve {
        ensure_card_done_evidence_proves(&mut *tx, ctx.tenant, input.approval_id).await?;
    }

    // D91: a project-request clarification is a question and therefore an approval (§6.6 rule
    // 3). When it resolves as an approve decision, the recorded answer updates the request in
    // this same transaction; a refused answer rolls the whole decision back rather than
    // committing a gate whose answer changed nothing. Only the resolving approve applies: a
    // reject leaves the request unchanged, a pending quorum applies nothing, and a repeated
    // decide is refused by `record_decision_tx` (NotPending / AlreadyDecided) before reaching
    // here, so no replay can apply twice.
    if approval.status == ApprovalStatus::Approved
        && approval.kind == store::project_request::CLARIFY_KIND
        && kind.stored() == DecisionKind::Approve
    {
        store::project_request::apply_project_request_clarification_tx(
            &mut *tx,
            ctx.tenant,
            approval.id,
        )
        .await
        .map_err(|error| project_request_error(error, "approvals.decide"))?;
    }

    // #3353 P2: an authoring question is a question and therefore an approval (§6.6 rule 3).
    // When the `authoring.question` gate resolves as an approve decision, the answer recorded on
    // the decision updates the `authoring_question` row in this same transaction, so a refused
    // answer rolls the decision back instead of committing an answer that changed nothing.
    if approval.status == ApprovalStatus::Approved
        && approval.kind == store::authoring::questions::QUESTION_GATE
        && kind.stored() == DecisionKind::Approve
    {
        store::authoring::questions::apply_question_answer_for_approval_tx(
            &mut *tx,
            ctx.tenant,
            approval.id,
            ctx.actor_id,
        )
        .await
        .map_err(|error| crate::authoring::authoring_error(error, "approvals.decide"))?;
    }

    // T3: an approved PM gate moves the row it names — the charter, the baseline or the change
    // request — and leaves a trace edge from each typed evidence item to the project. The
    // effect rides the decision's transaction, so a failed effect rolls the decision back.
    if approval.status == ApprovalStatus::Approved {
        let record = store::approval::get_approval_tx(&mut *tx, ctx.tenant, approval.id)
            .await
            .map_err(|error| decide_error(error, "approvals.decide"))?
            .ok_or_else(ActionError::internal)?;
        crate::pm::apply_gate_effect_tx(&mut *tx, ctx.tenant, &record, ctx.actor_id).await?;
        // v1-p44-2: an approved `job_binding` gate is the only thing that flips the binding it
        // names to `active` (SPEC_V2 §4.4). The effect rides the decision's transaction, so a
        // failed flip rolls the decision back.
        crate::organisation::apply_binding_gate_effect_tx(&mut *tx, ctx.tenant, &record).await?;
        // v1-w1a-4: an approved `job_activation` gate is the only thing that flips the job it
        // names from draft to active (SPEC_V2 §4.3). It rides the same transaction.
        crate::organisation::apply_job_activation_gate_effect_tx(&mut *tx, ctx.tenant, &record)
            .await?;
        // M8 (#2779 P3): an approved strategy claim or brand-identity gate records the approving
        // person, the judged version and the timestamp on the row it names.
        crate::strategy::apply_strategy_gate_effect_tx(&mut *tx, ctx.tenant, &record, ctx.actor_id)
            .await?;
        // R2 of the research capability (conveyor#3423): an approved `research.protocol.lock`
        // gate freezes the protocol version it names (superseding the protocol's prior locked
        // version in the same transaction).
        crate::research::apply_research_gate_effect_tx(&mut *tx, ctx.tenant, &record, ctx.actor_id)
            .await?;
        // #4593: a yes to the coach's question starts the work the question names, or asks again
        // when the card or its process has changed. A refused start rolls the decision back.
        crate::coach::answer::apply_yes_tx(&mut *tx, &ctx, &record).await?;
    }

    // Only a gate that actually resolved announces it: a first approve under a two-person
    // quorum leaves the gate pending, and a "pending" gate has no terminal event.
    match approval.status {
        ApprovalStatus::Approved => {
            emit_terminal(&mut *tx, &ctx, &approval, APPROVAL_APPROVED).await?
        }
        ApprovalStatus::Rejected => {
            emit_terminal(&mut *tx, &ctx, &approval, APPROVAL_REJECTED).await?
        }
        _ => {}
    }

    // Closing the gate resolves the run in the same transaction: the gate was the run's only
    // blocker. An approval resumes it; a rejection cancels it, because the domain's run
    // machine has no `waiting_approval → failed` edge (data-arch §3.2) and leaving the run
    // live would hold `uq_run_live` for the card forever. A run a concurrent caller already
    // cancelled has nothing to resume — the gate still stands on its own record.
    if let Some(run_id) = approval.run_id {
        if approval.kind == "process" {
            // S11: a process gate resolves to the gated STEP's resume, not the generic
            // settle/cancel below. `resolve_gate` moves the run itself and, on a rejection,
            // applies the step's `on_result` (which may continue the run). A pending quorum is a
            // no-op; the same call is made by the `approval.expire` worker for `expired`.
            // #2181 P1: a rework resolves through the same row but forces the step's retry
            // instead of applying `on_result` — the person asked for the work again.
            let resolved = if kind == DecisionKind::Rework {
                crate::process::step::resolve_rework(&mut *tx, ctx.tenant, approval.id).await
            } else {
                crate::process::step::resolve_gate(&mut *tx, ctx.tenant, approval.id).await
            };
            resolved.map_err(|failure| {
                tracing::error!(
                    approval_id = %approval.id,
                    error = %failure.message,
                    retryable = failure.retryable,
                    "resolve a process gate"
                );
                ActionError::internal()
            })?;
        } else if approval.kind == "workflow" {
            // S13: an approved workflow gate resumes the run and re-arms its tick — the next tick
            // replays the decision into the trace. A rejection is terminal, so the gate's row is
            // recorded here (the run is settled by the same branch `runs.cancel` uses).
            match approval.status {
                ApprovalStatus::Approved => {
                    settle_run(&mut *tx, ctx.tenant, run_id, RunStatus::Running).await?;
                    store::workflow::run::enqueue_workflow_node_tx(&mut *tx, ctx.tenant, run_id, 0)
                        .await
                        .map_err(|error| {
                            tracing::error!(%error, approval_id = %approval.id, "enqueue the workflow tick");
                            ActionError::internal()
                        })?;
                }
                ApprovalStatus::Rejected => {
                    if let Some(gate) =
                        store::approval::workflow_gate_tx(&mut *tx, ctx.tenant, approval.id)
                            .await
                            .map_err(|error| {
                                tracing::error!(%error, approval_id = %approval.id, "read the workflow gate");
                                ActionError::internal()
                            })?
                        && let (Some(node_id), Some(attempt)) = (gate.node_id, gate.attempt)
                    {
                        crate::workflow::node::record_gate_row(
                            &mut *tx, ctx.tenant, run_id, &node_id, attempt, false,
                        )
                        .await
                        .map_err(|failure| {
                            tracing::error!(error = %failure.message, "record the refused gate");
                            ActionError::internal()
                        })?;
                    }
                    cancel_run_for_rejection(&mut *tx, &ctx, run_id, approval.id).await?;
                }
                _ => {}
            }
        } else if approval.kind == "executor" {
            // S21 step 5: an `executor` gate decides a generated draft. A person's approval
            // records the bound L3 decision in this transaction, settles the run and enqueues the
            // one apply worker; a rejection cancels and leaves the draft unattached.
            match approval.status {
                ApprovalStatus::Approved => {
                    let meta = store::approval::approval_meta_tx(&mut *tx, ctx.tenant, approval.id)
                        .await
                        .map_err(|error| {
                            tracing::error!(
                                %error,
                                approval_id = %approval.id,
                                "read the executor gate"
                            );
                            ActionError::internal()
                        })?
                        .unwrap_or(Value::Null);
                    let document_id = meta
                        .get("draft_document_id")
                        .and_then(Value::as_str)
                        .and_then(|raw| Uuid::parse_str(raw).ok())
                        .ok_or_else(|| {
                            ActionError::new(
                                422,
                                "gate_incomplete",
                                "the executor gate names no draft document",
                            )
                        })?;
                    let decision = store::ladder::record_decision_tx(
                        &mut *tx,
                        ctx.tenant,
                        &store::ladder::NewDecision {
                            kind: crate::ladder::DRAFT_APPLY_GATE.to_owned(),
                            rung: conveyor_domain::ladder::Rung::Human,
                            project_id: approval.project_id,
                            card_id: approval.card_id,
                            question: "Apply the generated draft?".to_owned(),
                            answer: "approved".to_owned(),
                            option_set_id: None,
                            option_set_version: None,
                            option_set_hash: None,
                            option_refinement_hashes: Vec::new(),
                            probabilities: serde_json::json!({}),
                            confidence: None,
                            input_hash: None,
                            policy_id: None,
                            policy_version: None,
                            policy_refinement_id: None,
                            refinement_version: None,
                            laya_config_id: None,
                            laya_config_version: None,
                            laya_invocation_id: None,
                            laya_request_hash: None,
                            laya_response_hash: None,
                            actor_kind: ctx.actor_kind.clone(),
                            actor_id: Some(ctx.actor_id),
                            approval_id: Some(approval.id),
                            latency_ms: None,
                            outcome: conveyor_domain::ladder::Outcome::Accepted,
                            decided_at: Some(Utc::now()),
                            meta: serde_json::json!({
                                "run_id": run_id,
                                "draft_document_id": document_id,
                                "prompt_sha256": meta.get("prompt_sha256").cloned().unwrap_or(Value::Null),
                                "approval_id": approval.id,
                            }),
                            options: Vec::new(),
                        },
                    )
                    .await
                    .map_err(|error| {
                        tracing::error!(
                            %error,
                            approval_id = %approval.id,
                            "record the L3 draft decision"
                        );
                        ActionError::internal()
                    })?;
                    if settle_run(&mut *tx, ctx.tenant, run_id, RunStatus::Running).await? {
                        store::jobs::enqueue_tx(
                            &mut *tx,
                            ctx.tenant,
                            "run.resume",
                            &format!("run.resume:{run_id}:{}", approval.id),
                            serde_json::json!({
                                "run_id": run_id,
                                "approval_id": approval.id,
                                "decision_id": decision.id,
                            }),
                            None,
                            5,
                        )
                        .await
                        .map_err(|error| {
                            tracing::error!(
                                %error,
                                approval_id = %approval.id,
                                "enqueue run.resume"
                            );
                            ActionError::internal()
                        })?;
                    }
                }
                ApprovalStatus::Rejected => {
                    cancel_run_for_rejection(&mut *tx, &ctx, run_id, approval.id).await?;
                }
                _ => {}
            }
        } else if approval.kind == "development" {
            // ADR 0043 / status overview 2026-12-27 C1: a delivery gate opened on the run by the
            // `delivery` executor. An approval resumes the run through the `run.execute` worker
            // (the executor continues at its first unfinished step); a rejection cancels it.
            match approval.status {
                ApprovalStatus::Approved => {
                    if settle_run(&mut *tx, ctx.tenant, run_id, RunStatus::Running).await? {
                        store::run::enqueue_run_execute_tx(&mut *tx, ctx.tenant, run_id)
                            .await
                            .map_err(|error| {
                                tracing::error!(
                                    %error,
                                    approval_id = %approval.id,
                                    "enqueue run.execute for the delivery gate"
                                );
                                ActionError::internal()
                            })?;
                    }
                }
                ApprovalStatus::Rejected => {
                    cancel_run_for_rejection(&mut *tx, &ctx, run_id, approval.id).await?;
                }
                _ => {}
            }
        } else if approval.kind != "escalation" {
            // Every other gate kind resolves the run it names. An escalation approval is the
            // exception: it mirrors its source's parents (run/card/project) so it lists beside
            // it, but it is a SEPARATE gate — the source approval is never decided or mutated by
            // escalating it (`approvals.escalate`). Deciding the escalation therefore must not
            // settle or cancel the run either: the source gate's own decision resolves the run.
            // Without this guard the generic settle below moved a delivery run out of
            // `waiting_approval` on an escalation decision, bypassing the source gate (and a
            // rejection cancelled the run).
            match approval.status {
                ApprovalStatus::Approved => {
                    settle_run(&mut *tx, ctx.tenant, run_id, RunStatus::Running).await?;
                }
                ApprovalStatus::Rejected => {
                    cancel_run_for_rejection(&mut *tx, &ctx, run_id, approval.id).await?;
                }
                _ => {}
            }
        }
    }

    let record = reload_record(&mut *tx, ctx.tenant, &approval).await?;
    Ok(approval_out(&record))
}

/// One page of gates, newest first.
///
/// The filters are the store's; the cursor is the `(created_at, id)` of the previous page's
/// last row, so a concurrent insert cannot make a later page skip a row.
#[crate::action(
    name = "approvals.list",
    version = 1,
    kind = "internal",
    scopes = ["approvals:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn approvals_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ApprovalListIn,
) -> Result<Page<ApprovalOut>, ActionError> {
    let status = match input.status.as_deref() {
        None => None,
        Some(raw) => Some(
            ApprovalStatus::from_str(raw)
                .map_err(|_| invalid("status", "invalid_value", "not an approval status"))?,
        ),
    };
    let status = status.map(ApprovalStatus::as_str);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this endpoint issued",
            )
        })?),
    };
    let limit = store::actions::clamp_limit(input.page.limit);

    // One extra row decides whether a next page exists; it is never returned.
    let mut rows = store::approval::list_approvals_tx(
        &mut *tx,
        ctx.tenant,
        status,
        input.run_id,
        input.card_id,
        input.project_id,
        input.eval_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| approval_error(error, "approvals.list"))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.approval.id))
    } else {
        None
    };
    let mut decisions = decisions_by_approval(&mut *tx, ctx.tenant, &rows).await?;
    Ok(Page {
        items: rows
            .iter()
            .map(|row| {
                let mut out = approval_out(row);
                out.decisions = decisions.remove(&row.approval.id).unwrap_or_default();
                out
            })
            .collect(),
        next_cursor,
    })
}

/// The change a new gate is to decide: a change of this tenant, requested on the `change` gate of
/// the project it belongs to.
async fn change_for_gate_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
    change_id: Uuid,
    project_id: Option<Uuid>,
) -> Result<store::spine::RegisterRecord, ActionError> {
    if gate != crate::pm::CHANGE_GATE {
        return Err(invalid(
            "gate",
            "invalid_value",
            format!("change {change_id} is decided on the \"change\" gate, not on {gate:?}"),
        ));
    }
    let change = store::spine::get_register_tx(&mut *tx, tenant, change_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "approvals.request: read the change");
            ActionError::internal()
        })?
        .filter(|row| row.kind == "change")
        .ok_or_else(|| invalid("change_id", "not_found", "no such change request"))?;
    if project_id.is_some() && project_id != change.project_id {
        return Err(invalid(
            "project_id",
            "change_project_mismatch",
            format!("change {change_id} does not belong to this project"),
        ));
    }
    Ok(change)
}

/// The required-decisions floor declared by a project's effective policy configuration
/// (`values.policy.required_decisions` or `values.policy.<gate>.required_decisions`).
fn policy_floor_from_config(document: &Value, gate: &str) -> Option<u16> {
    let policy = document.get("values")?.get("policy")?;
    let parse = |value: &Value| {
        value
            .as_u64()
            .or_else(|| value.get("required_decisions").and_then(Value::as_u64))
    };
    let mut candidates = Vec::new();
    if let Some(count) = parse(policy) {
        candidates.push(count);
    }
    if let Some(count) = policy.get(gate).and_then(parse) {
        candidates.push(count);
    }
    candidates
        .into_iter()
        .filter_map(|count| u16::try_from(count).ok())
        .filter(|count| (1..=255).contains(count))
        .max()
}

/// Pose a question for a human to decide (S06b §5).
///
/// The agent's only path to a person. This cannot be `open_gate_tx`: that primitive requires a
/// `running` run and moves it to `waiting_approval`, and an escalation out of a project has no
/// run to move. Inserting directly is the deliberate choice — the gate's parent is the
/// project, the card or the run the caller names, and a standalone gate is exactly what
/// `uq_appr_pending`'s nullable `run_id` exists to allow.
///
/// A parentless gate is accepted only when it names a destructive action whose target the call
/// computes (#285): then `meta.target`, not a parent, is the gate's identity. Without a parent
/// and without a target nothing could ever read it, so the request is refused.
///
/// No terminal event is emitted (a request is not a resolution), and the requester is the
/// authenticated principal — never a body field.
#[crate::action(
    name = "approvals.request",
    version = 1,
    kind = "internal",
    scopes = ["approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn approvals_request(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ApprovalRequestIn,
) -> Result<ApprovalOut, ActionError> {
    let gate = input.gate.trim();
    if gate.is_empty() {
        return Err(invalid("gate", "missing", "a gate name is required"));
    }
    let kind = input.kind.trim();
    if kind.is_empty() {
        return Err(invalid("kind", "missing", "a gate kind is required"));
    }
    // Research capability gates (`research.*`) are opened only by their owning research action
    // (`crates/actions/src/research.rs`), which evaluates the gate's preconditions and inserts
    // the approval row through the store directly. Letting the generic request path open one
    // would let an `approvals:write` member forge the gate and its target (and its quorum)
    // and bypass the publication, sign-off and supersede preconditions.
    if gate.starts_with("research.") {
        return Err(ActionError::new(
            422,
            "research_gate_internal",
            format!(
                "approvals.request: the research gate {gate:?} is opened only by its owning \
                 research action"
            ),
        ));
    }
    // conveyor#4717: only a person changes the approval policies, the autonomy setting among them,
    // so only a person asks for the change.
    if gate == "approval_policies.set"
        && decider_kind_tx(&mut *tx, &ctx).await? != DeciderKind::Human
    {
        return Err(person_only(
            ctx.action,
            "only a person requests a change of an approval policy",
        ));
    }
    // A gate decides what its name says (#4745): a change belongs to the `change` gate of its own
    // project, so the request is refused on any other gate or project.
    let change = match input.change_id {
        Some(change_id) => {
            Some(change_for_gate_tx(&mut *tx, ctx.tenant, gate, change_id, input.project_id).await?)
        }
        None => None,
    };
    let project_id = input
        .project_id
        .or_else(|| change.as_ref().and_then(|row| row.project_id));
    let card_id = input.card_id;
    // The tenant's policy row is the quorum FLOOR (SPEC_V2 §5.4, §6.7). `pm::open_gate` applies
    // the same rule to the project gates; `approvals.request` is the other door that opens a
    // named gate, and it must not become the way the stored floor is bypassed. An unreadable row
    // is a configuration fault, never a licence to fall back to one.
    let floor = match store::approval_policy::get(&mut *tx, ctx.tenant, gate).await {
        Ok(Some(policy)) => policy.required_decisions,
        Ok(None) => 1,
        Err(store::approval_policy::ApprovalPolicyStoreError::Database(error)) => {
            tracing::error!(%error, "approvals: read the gate policy");
            return Err(ActionError::internal());
        }
        Err(other) => {
            tracing::error!(%other, gate, "approvals: unreadable gate policy");
            return Err(ActionError::internal());
        }
    };
    // SPEC_V2 §5.1: a project's effective configuration inherits its programme's
    // `approval_policy_defaults` (`values.policy`); the resolved floor can only strengthen
    // the tenant's stored gate policy, never lower it.
    let effective_floor = match project_id {
        Some(project_id) => store::portfolio::policy_effective_config_tx(
            &mut *tx, ctx.tenant, project_id,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "approvals.request: resolve the effective policy config");
            ActionError::internal()
        })?
        .as_ref()
        .and_then(|document| policy_floor_from_config(document, gate)),
        None => None,
    };
    let floor = effective_floor.map_or(floor, |extra| floor.max(extra));
    // ⛔ A caller may raise the quorum, never lower the tenant's floor.
    let required_decisions = input.required_decisions.unwrap_or(floor).max(floor);
    // The same bound the process gate parser applies (`process/step.rs`): a quorum above 255
    // cannot be reached in practice, so it is a typo or an attempt to make a gate undecidable.
    // Zero already had its own refusal; the type (`u16`) left 256..=65535 open.
    if !(1..=255).contains(&required_decisions) {
        return Err(invalid(
            "required_decisions",
            "invalid_value",
            "a gate needs between 1 and 255 decisions",
        ));
    }

    // #282: a gate opened for a destructive action computes its own target, so the string in
    // `meta.target` and the string the invoke boundary will compare against cannot disagree.
    if let Some(action) = input.action.as_deref()
        && action != gate
    {
        return Err(invalid(
            "gate",
            "invalid_value",
            "a gate opened for an action must carry that action's name as its gate",
        ));
    }
    if gate == crate::spine::TRANCHE_REVIEW_GATE && input.action.is_none() {
        return Err(invalid(
            "action",
            "missing",
            "a tranche review is requested with its action and input, so the approval names the \
             outcome and the commit",
        ));
    }
    let target =
        resolve_request_target(input.action.as_deref(), input.input.as_ref(), input.target)?;

    // A gate with no parent is legitimate in exactly one shape: it *is* the approval for a named
    // destructive action, and its `meta.target` says what that call will mutate. That string is
    // what the invoke boundary compares (`require_approval_tx`), so the gate has an identity and
    // a reader — the approvals screen — without belonging to a project, a card or a run. The
    // console's destructive flow (conveyor#285) requests exactly these, because the actions it
    // gates (`documents.delete`, `models.delete`, `secrets.delete`, …) have no board to hang on.
    //
    // Everything else still needs a parent: a standalone gate that authorises nothing belongs to
    // no list anybody reads, and could only ever expire.
    if project_id.is_none() && input.card_id.is_none() && input.run_id.is_none() && target.is_none()
    {
        return Err(invalid(
            "project_id",
            "missing",
            "an approval must belong to a project, a card or a run, or name a destructive action \
             (with its input) whose computed target it authorises",
        ));
    }

    // A new gate for a change asks its approver for the ids the change names now, and freezes
    // them: the decision covers what it was shown (anchor #4725).
    let mut description = input.description;
    let mut covers = Vec::new();
    if let Some(change) = &change {
        covers = store::spine::change_requested_coverage(&change.meta);
        if !covers.is_empty() {
            let text = description.unwrap_or_else(|| format!("Approve change {}", change.id));
            description = Some(
                store::spine::change_gate_description_tx(
                    &mut *tx,
                    ctx.tenant,
                    change.project_id,
                    &text,
                    &covers,
                )
                .await
                .map_err(|error| {
                    tracing::error!(%error, "approvals.request: describe the change");
                    ActionError::internal()
                })?,
            );
        }
    }

    // A review that ends a tranche is requested only when the tranche passes the exit gate at the
    // named commit. The engine records that, and says which merge the commit is, so the person
    // deciding does not have to read a hash.
    let (note, judged) = crate::spine::judge_review_request_tx(
        &mut *tx,
        ctx.tenant,
        input.action.as_deref(),
        input.input.as_ref(),
    )
    .await?
    .map(|judged| (judged.note, judged.mark))
    .unzip();
    let description = match (description, note) {
        (Some(description), Some(note)) => Some(format!("{description}\n\n{note}")),
        (description, note) => description.or(note),
    };
    let mut meta = serde_json::Map::new();
    if !covers.is_empty() {
        meta.insert(
            store::spine::REQUESTED_COVERAGE.to_owned(),
            serde_json::json!(covers),
        );
    }
    for (key, value) in [
        ("description", description),
        ("proposed_answer", input.proposed_answer),
        ("target", target),
        ("change_id", input.change_id.map(|id| id.to_string())),
    ] {
        if let Some(value) = value {
            meta.insert(key.to_owned(), Value::String(value));
        }
    }
    // The approval of a capability's publication names the version it covers. It is read here, not
    // taken from the caller; `capabilities.publish` compares it with the version it publishes.
    if gate == CAPABILITY_PUBLISH_GATE
        && let Some(capability_id) = meta
            .get("target")
            .and_then(Value::as_str)
            .and_then(|target| Uuid::parse_str(target).ok())
        && let Some(capability) =
            store::capability::get_capability_tx(&mut *tx, ctx.tenant, capability_id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "approvals.request: read the capability's version");
                    ActionError::internal()
                })?
    {
        meta.insert(APPROVED_VERSION.to_owned(), Value::from(capability.version));
    }
    if let Some(mark) = judged {
        meta.insert(crate::spine::REVIEW_REQUEST_JUDGED.to_owned(), mark);
    }
    if let Some(allowed) = input.allowed_decisions {
        // #2181 P3: the panel may only be offered decisions the server accepts. The vocabulary
        // is `DecisionKind::as_str` by construction, so request time and decision time cannot
        // disagree and no approval row carries a name `approvals.decide` would refuse.
        let names = allowed.as_array().ok_or_else(|| {
            invalid(
                "allowed_decisions",
                "invalid_value",
                "allowed_decisions must be an array of decision names",
            )
        })?;
        for name in names {
            let Some(name) = name.as_str() else {
                return Err(invalid(
                    "allowed_decisions",
                    "invalid_value",
                    "each allowed decision must be a string",
                ));
            };
            if !DecisionKind::ALL.iter().any(|kind| kind.as_str() == name) {
                return Err(invalid(
                    "allowed_decisions",
                    "invalid_value",
                    format!(
                        "unknown decision {name:?}; the server accepts approve, reject, rework \
                         or delegate"
                    ),
                ));
            }
        }
        meta.insert("allowed_decisions".to_owned(), allowed);
    }
    if input.requires_answer == Some(true) {
        meta.insert("requires_answer".to_owned(), Value::Bool(true));
    }
    if let Some(proposed) = input.proposed_input {
        meta.insert("proposed_input".to_owned(), proposed);
    }
    // #744: a gate that accepts a `lean_proof` names the specification the certificate must
    // answer, so the pin is on the row beside the evidence it was checked against.
    if let Some(pin) = input.pinned_spec_sha256.as_deref() {
        meta.insert(
            "pinned_spec_sha256".to_owned(),
            Value::String(pin.to_owned()),
        );
    }
    // #2335: the gate may name the weakest link grade its certificate may carry. The grade is
    // enforced by the same `lean_proof` resolver every other evidence path uses; the floor is
    // recorded on the row so a reader sees what the certificate was judged against.
    let required_link_grade = input
        .required_link_grade
        .as_deref()
        .map(|raw| {
            store::proof::LinkGrade::parse(raw.trim()).ok_or_else(|| {
                ActionError::new(
                    422,
                    "gate_evidence_link_grade_unknown",
                    "required_link_grade is `assumed`, `traced` or `extracted`",
                )
            })
        })
        .transpose()?;
    if let Some(required) = required_link_grade {
        meta.insert(
            "required_link_grade".to_owned(),
            Value::String(required.as_str().to_owned()),
        );
    }
    // T3: a gate resolves its typed evidence before it is opened, so an absent, draft,
    // superseded or non-typed reference never becomes a pending gate.
    //
    // §5.4: a gate for a destructive action always names evidence. The action spec is
    // authoritative — `Effect::Destructive` makes evidence mandatory whether or not the tenant
    // has stored a policy row for it — and `require_evidence` can add the requirement, never
    // remove it.
    let destructive = crate::registry::registry()
        .get(gate)
        .is_some_and(|spec| spec.effect == crate::spec::Effect::Destructive);
    let require = input.require_evidence || destructive;
    // The one override is an explicit reason, never a flag: a non-empty reason opens an
    // evidence-less gate and is stored on the row (`meta.evidence_waiver`) where the governance
    // audit reads it. An empty or whitespace-only reason is not a waiver. A reason supplied
    // alongside real evidence is ignored — there is nothing to waive.
    let waiver = input
        .evidence_waiver_reason
        .as_deref()
        .map(str::trim)
        .filter(|reason| !reason.is_empty());
    // §5.8: a work package's `card_done` gate carries one evidence object per acceptance
    // scenario (`{scenario, run_id|step_id}`). The typed `{kind, id}` list has no product writer
    // for that shape, so it is validated here — ownership included, at request time — and
    // appended to the same `meta.evidence` array the done gate reads.
    let mut scenario = resolve_scenario_evidence(
        &mut *tx,
        ctx.tenant,
        input.card_id,
        &input.scenario_evidence,
    )
    .await?;
    // §5.8 (conveyor#1589; owner ruling 2026-12-30, conveyor#4591): when the caller names no
    // evidence, the card's own succeeded steps are the evidence. The derivation runs before
    // `require_typed`, so a `card_done` request with `require_evidence: true` is not refused
    // `gate_evidence_missing` on its way to being satisfied (or refused
    // `work_package_evidence_unmet`). A hand-typed list is an assertion; the derivation is
    // always `executed`, because it admits only a registered scenario executor's own runner
    // attempt.
    let mut evidence_source = if scenario.is_empty() {
        None
    } else {
        Some("asserted")
    };
    // §5.8 (conveyor#1589): the derivation is for a request that names NO evidence at all.
    // Typed evidence is the caller's evidence; letting the derivation run over it turned a
    // supplied-evidence close into a 422 against the card's unverified spec.
    if scenario.is_empty()
        && input.evidence.is_empty()
        && waiver.is_none()
        && gate == CARD_DONE_GATE
        && let Some(card_id) = input.card_id
        && let Some(derived) = derive_scenario_evidence(&mut *tx, ctx.tenant, card_id).await?
    {
        scenario = derived;
        evidence_source = Some("executed");
    }
    // A waiver is stored only when the gate can hold one — a gate that requires evidence, or
    // the close gate's own reason — and nothing else supplies evidence. The source marker is
    // keyed on that same condition: a reason the gate ignores must not claim the evidence was
    // asserted, because no evidence was supplied or stored.
    let scenario_supplied = !scenario.is_empty();
    let waiver_stored = (require || (gate == CARD_DONE_GATE && input.card_id.is_some()))
        && !scenario_supplied
        && input.evidence.is_empty()
        && waiver.is_some();
    if waiver_stored {
        evidence_source = Some("asserted");
    }
    // The typed resolution refuses only an empty typed list, so it is asked to require evidence
    // only when nothing else supplies it: scenario evidence counts, and a waiver excuses the
    // requirement only when there is no evidence at all. Scenario evidence is appended to
    // `meta.evidence` but is not a typed kind, so it never substitutes for a kind named in
    // `required_kinds`; the typed resolver's presence rule is unchanged.
    let require_typed =
        require && input.evidence.is_empty() && scenario.is_empty() && waiver.is_none();
    let mut evidence = crate::pm::resolve_evidence(
        &mut *tx,
        ctx.tenant,
        &input.evidence,
        require_typed,
        &input.required_kinds,
        input.pinned_spec_sha256.as_deref(),
        required_link_grade.as_ref(),
    )
    .await?;
    ci_evidence::describe_tx(&mut *tx, ctx.tenant, &mut scenario)
        .await
        .map_err(|error| store_error(error, "approvals.request"))?;
    if gate == CARD_DONE_GATE
        && let (false, Some(card_id)) = (scenario.is_empty(), input.card_id)
    {
        name_the_maker(&mut *tx, ctx.tenant, card_id, &mut scenario).await?;
    }
    evidence.extend(scenario);
    if !evidence.is_empty() {
        meta.insert("evidence".to_owned(), Value::Array(evidence));
    }
    // The override metric reads this marker: `executed` evidence was derived from every
    // scenario proven by a registered scenario executor's own runner attempt; `asserted`
    // evidence was supplied by a person (a hand-typed list or a stored waiver). A gate stored
    // before the owner ruling of 2026-12-30 may also say `asserted` for an agent step.
    if let Some(source) = evidence_source {
        meta.insert(
            "evidence_source".to_owned(),
            Value::String(source.to_owned()),
        );
    }
    // A `card_done` waiver is the close gate's one override; it is stored whether or not the
    // request asked for evidence, because the done move requires one either way (§5.8). For
    // every other gate `require` remains the condition, so a reason supplied to a gate with
    // nothing to waive is still ignored.
    if waiver_stored && let Some(reason) = waiver {
        meta.insert(
            "evidence_waiver".to_owned(),
            Value::String(reason.to_owned()),
        );
    }

    let new = store::approval::NewApproval {
        run_id: input.run_id,
        card_id,
        project_id,
        gate: gate.to_owned(),
        kind: kind.to_owned(),
        required_decisions,
        requested_by: Some(ctx.actor_id),
        expires_at: input.expires_at,
        // Built above and, until now, dropped: `..NewApproval::new(..)` supplies an empty
        // `meta`, so the agent's description and proposed answer never reached the row
        // (S06b §5: `description`, `proposed_answer` go "into `meta`").
        meta: Value::Object(meta),
        ..store::approval::NewApproval::new(gate, kind)
    };
    let approval = store::approval::insert_approval_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| approval_error(error, "approvals.request"))?;

    let record = store::approval::get_approval_tx(&mut *tx, ctx.tenant, approval.id)
        .await
        .map_err(|error| approval_error(error, "approvals.request"))?
        .ok_or_else(|| {
            tracing::error!(approval = %approval.id, "the gate just inserted is absent");
            ActionError::internal()
        })?;
    // The work-package close chain's human request is multicast to every eligible surface and
    // the laya rung is evaluated over the stored BDD spec and evidence through the real ladder
    // path. One human approval state exists — this approval row; each channel gets a message +
    // delivery ledger row (and its interaction_dispatch idempotency key), never a second
    // approval.
    if gate == CARD_DONE_GATE
        && let Some(card_id) = card_id
        && store::work_package_spec::is_work_package_card_tx(&mut *tx, ctx.tenant, card_id)
            .await
            .map_err(|error| store_error(error, "approvals.request"))?
    {
        multicast_card_done_request_tx(&mut *tx, ctx.tenant, &record).await?;
        ensure_card_done_laya_evaluated(&mut *tx, &ctx, approval.id).await?;
    }
    Ok(approval_out(&record))
}

/// Escalate a pending approval by opening a linked escalation approval.
///
/// The source approval is never decided or mutated: the escalation is a NEW pending approval
/// whose `meta` names the source approval (`source_approval_id`, `source_gate`) and the
/// `reason`, and whose parents mirror the source so it appears in the same project, card or run
/// lists. There is one decision store — a person answers either gate through `approvals.decide`.
/// An unknown approval is refused `404 approval_not_found`; a terminal one is refused
/// `409 approval_not_pending`.
#[crate::action(
    name = "approvals.escalate",
    version = 1,
    kind = "internal",
    scopes = ["approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn approvals_escalate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ApprovalEscalateIn,
) -> Result<ApprovalOut, ActionError> {
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err(invalid(
            "reason",
            "missing",
            "an escalation reason is required",
        ));
    }
    let source = store::approval::get_approval_tx(&mut *tx, ctx.tenant, input.approval_id)
        .await
        .map_err(|error| approval_error(error, "approvals.escalate"))?
        .ok_or_else(|| {
            ActionError::new(
                404,
                "approval_not_found",
                format!("no approval {} in this tenant", input.approval_id),
            )
        })?;
    if source.approval.status != ApprovalStatus::Pending {
        return Err(ActionError::new(
            409,
            "approval_not_pending",
            format!(
                "approval {} is {}; only a pending approval can be escalated",
                input.approval_id,
                source.approval.status.as_str()
            ),
        ));
    }
    let mut meta = serde_json::Map::new();
    meta.insert(
        "source_approval_id".to_owned(),
        Value::String(source.approval.id.to_string()),
    );
    meta.insert(
        "source_gate".to_owned(),
        Value::String(source.approval.gate.clone()),
    );
    meta.insert("reason".to_owned(), Value::String(reason.to_owned()));
    meta.insert(
        "description".to_owned(),
        Value::String(format!(
            "Escalation of approval {}: {reason}",
            source.approval.id
        )),
    );
    let new = store::approval::NewApproval {
        run_id: source.approval.run_id,
        card_id: source.approval.card_id,
        project_id: source.approval.project_id,
        eval_id: source.eval_id,
        gate: format!("escalation:{}", source.approval.id),
        kind: "escalation".to_owned(),
        required_decisions: 1,
        requested_by: Some(ctx.actor_id),
        expires_at: None,
        callback_url: None,
        correlation_id: Some(source.approval.id),
        meta: Value::Object(meta),
    };
    let escalation = store::approval::insert_approval_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| approval_error(error, "approvals.escalate"))?;
    let record = store::approval::get_approval_tx(&mut *tx, ctx.tenant, escalation.id)
        .await
        .map_err(|error| approval_error(error, "approvals.escalate"))?
        .ok_or_else(|| {
            tracing::error!(
                approval = %escalation.id,
                "the escalation gate just inserted is absent"
            );
            ActionError::internal()
        })?;
    Ok(approval_out(&record))
}

/// The message kind the interaction dispatcher uses for one human request.
const INTERACTION_REQUESTED_KIND: &str = "interaction-requested";

/// The decision kind and question a work-package close's laya rung asks.
const CARD_DONE_LAYA_KIND: &str = "card_done";
const CARD_DONE_LAYA_QUESTION: &str =
    "Does this work package satisfy its BDD specification and evidence?";

/// Evaluate the work-package `card_done` gate's laya rung over its stored BDD spec and evidence
/// through the real three-call ladder path (`ladder.prepare` -> `laya.classify` ->
/// `ladder.evaluate`). The digest binds the decision to the approval/spec/evidence document.
///
/// No evaluation is attempted when the gate is not a work-package `card_done`, has no spec, is
/// not pending, already carries a bound laya decision, or the tenant has no `card_done` policy
/// with a laya config. An unavailable laya call leaves the decision missing, which the close
/// chain refuses; it does not make the request or decision handler succeed as if accepted.
async fn ensure_card_done_laya_evaluated(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    approval_id: Uuid,
) -> Result<(), ActionError> {
    let Some(record) = store::approval::get_approval_tx(&mut *tx, ctx.tenant, approval_id)
        .await
        .map_err(|error| approval_error(error, "approvals.laya"))?
    else {
        return Ok(());
    };
    if record.approval.gate != CARD_DONE_GATE || record.approval.status != ApprovalStatus::Pending {
        return Ok(());
    }
    let Some(card_id) = record.approval.card_id else {
        return Ok(());
    };
    if !store::work_package_spec::is_work_package_card_tx(&mut *tx, ctx.tenant, card_id)
        .await
        .map_err(|error| store_error(error, "approvals.laya"))?
    {
        return Ok(());
    }
    let Some(basis) = store::approval::card_done_laya_basis_tx(&mut *tx, ctx.tenant, approval_id)
        .await
        .map_err(|error| store_error(error, "approvals.laya"))?
    else {
        return Ok(());
    };
    if store::approval::card_done_laya_decided_tx(&mut *tx, ctx.tenant, approval_id)
        .await
        .map_err(|error| store_error(error, "approvals.laya"))?
    {
        return Ok(());
    }
    let policy = store::ladder::effective_policy_tx(
        &mut *tx,
        ctx.tenant,
        CARD_DONE_LAYA_KIND,
        Some(CARD_DONE_GATE),
    )
    .await
    .map_err(|error| match error {
        store::ladder::LadderStoreError::Database(error) => store_error(error, "approvals.laya"),
        other => {
            tracing::warn!(%other, "approvals: card_done laya policy unreadable");
            ActionError::internal()
        }
    })?;
    let Some(policy) = policy else {
        return Ok(());
    };
    let Some(laya_config) = policy.laya_config.as_ref() else {
        return Ok(());
    };
    let timeout_ms = u64::try_from(laya_config.timeout_ms).ok();
    let Some(pool) = ctx.pool.as_ref() else {
        return Ok(());
    };
    let request_input = json!({
        "kind": CARD_DONE_LAYA_KIND,
        "gate": CARD_DONE_GATE,
        "question": CARD_DONE_LAYA_QUESTION,
        "input": basis.facts.clone(),
    });
    let prepared = crate::invoke::invoke(
        pool,
        crate::registry::registry(),
        ctx.tenant,
        InvokeRequest {
            credential_alias: None,
            action: "ladder.prepare".to_owned(),
            input: request_input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: ctx.actor_id,
            actor_kind: "service".to_owned(),
            role: conveyor_auth::Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!("approvals.laya:{approval_id}:prepare")),
            trace_id: None,
            depth: ctx.depth.saturating_add(1),
            app_key: ctx.app_key.clone(),
            usage: None,
        },
    )
    .await;
    let (request, request_hash) = match prepared {
        Ok(outcome) if (200..300).contains(&outcome.status) => {
            let output = outcome.body.get("output").cloned().unwrap_or(Value::Null);
            let request = output.get("request").cloned();
            let hash = output
                .get("request_hash")
                .and_then(Value::as_str)
                .map(str::to_owned);
            match (request, hash) {
                (Some(request), Some(hash)) => (request, hash),
                _ => {
                    tracing::warn!("approvals: ladder.prepare returned no card_done wire document");
                    return Ok(());
                }
            }
        }
        Ok(outcome) => {
            tracing::warn!(
                status = outcome.status,
                "approvals: ladder.prepare refused card_done"
            );
            return Ok(());
        }
        Err(error) => {
            tracing::warn!(code = %error.code, "approvals: ladder.prepare failed for card_done");
            return Ok(());
        }
    };
    let classify_key = format!("card_done:{approval_id}:classify:{request_hash}");
    let classify_request = InvokeRequest {
        credential_alias: None,
        action: "laya.classify".to_owned(),
        input: request,
        precondition: None,
        idempotency_key: Some(classify_key.clone()),
        approval_id: None,
        actor_id: ctx.actor_id,
        actor_kind: "service".to_owned(),
        role: conveyor_auth::Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!("approvals.laya:{approval_id}:classify")),
        trace_id: None,
        depth: ctx.depth.saturating_add(1),
        app_key: ctx.app_key.clone(),
        usage: None,
    };
    match crate::invoke::invoke_with_timeout(
        pool,
        crate::registry::registry(),
        ctx.tenant,
        classify_request,
        timeout_ms,
        ctx.build.clone(),
        ctx.sources.clone(),
    )
    .await
    {
        Ok(outcome) if (200..300).contains(&outcome.status) => {}
        Ok(outcome) => {
            tracing::warn!(
                status = outcome.status,
                "approvals: laya.classify refused card_done"
            );
            return Ok(());
        }
        Err(error) => {
            tracing::warn!(code = %error.code, status = error.status, "approvals: laya.classify unavailable for card_done");
            return Ok(());
        }
    }
    let evaluate_request = InvokeRequest {
        credential_alias: None,
        action: "ladder.evaluate".to_owned(),
        input: json!({
            "kind": CARD_DONE_LAYA_KIND,
            "gate": CARD_DONE_GATE,
            "card_id": card_id,
            "question": CARD_DONE_LAYA_QUESTION,
            "input": basis.facts.clone(),
            "input_hash": basis.digest.clone(),
            "laya_key": classify_key,
            "meta": {
                "approval_id": approval_id,
                "gate": CARD_DONE_GATE,
                "card_id": card_id,
            },
        }),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: ctx.actor_id,
        actor_kind: "service".to_owned(),
        role: conveyor_auth::Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!("approvals.laya:{approval_id}:evaluate")),
        trace_id: None,
        depth: ctx.depth.saturating_add(1),
        app_key: ctx.app_key.clone(),
        usage: None,
    };
    match crate::invoke::invoke(
        pool,
        crate::registry::registry(),
        ctx.tenant,
        evaluate_request,
    )
    .await
    {
        Ok(outcome) if (200..300).contains(&outcome.status) => {}
        Ok(outcome) => {
            tracing::warn!(
                status = outcome.status,
                "approvals: ladder.evaluate refused card_done"
            );
        }
        Err(error) => {
            tracing::warn!(code = %error.code, status = error.status, "approvals: ladder.evaluate failed for card_done");
        }
    }
    Ok(())
}

/// Multicast one pending work-package `card_done` gate to every eligible surface.
///
/// Reuses the S06d dispatcher's eligibility rules: machine connectors that can send and whose
/// tenant grant set still permits `approvals.decide` get active bindings; human members whose
/// role/policy holds `approvals:write` get their web inbox. A human who cannot decide this gate
/// (the requester, the card's builder, or an excluded role holder) is skipped, and MCP is not
/// pushed because its connector is sendless — card-scoped gates reach MCP through `tasks/get`.
async fn multicast_card_done_request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    record: &store::approval::ApprovalRecord,
) -> Result<(), ActionError> {
    let approval = &record.approval;
    let requires_answer = record
        .meta
        .get("requires_answer")
        .is_some_and(|value| value.as_bool() == Some(true) || value.as_str() == Some("true"));
    let pending = store::interaction::PendingApproval {
        id: approval.id,
        gate: approval.gate.clone(),
        kind: approval.kind.clone(),
        eval_id: record.eval_id,
        card_id: approval.card_id,
        requested_by: record.requested_by,
        description: record
            .meta
            .get("description")
            .or_else(|| record.meta.get("ask"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        proposed_answer: record
            .meta
            .get("proposed_answer")
            .and_then(Value::as_str)
            .map(str::to_owned),
        requires_answer,
    };
    let body = store::interaction::interaction_text(&pending);
    let bindings = store::channel::list_bindings_tx(&mut *conn, tenant)
        .await
        .map_err(|error| store_error(error, "approvals.request"))?;
    let already: std::collections::HashSet<(String, String)> =
        store::interaction::dispatched_recipients_tx(&mut *conn, tenant, approval.id)
            .await
            .map_err(|error| store_error(error, "approvals.request"))?
            .into_iter()
            .collect();
    // Machine connectors: exactly the dispatcher's eligibility — can_send, an active binding,
    // and a grant set whose `approvals:decide` is still permitted.
    for spec in crate::channel::connectors::machine_kinds() {
        if !spec.capabilities.can_send {
            continue;
        }
        let overrides = store::rbac::channel_policy_tx(&mut *conn, tenant, spec.kind)
            .await
            .map_err(|error| store_error(error, "approvals.request"))?;
        let authority = conveyor_auth::ChannelAuthority::new(spec.kind, None, overrides);
        if !crate::registry::registry()
            .get("approvals.decide")
            .is_some_and(|decide| decide.permits_channel(&authority))
        {
            continue;
        }
        for binding in bindings
            .iter()
            .filter(|binding| binding.active && binding.channel_kind == spec.kind)
        {
            let recipient = format!("binding:{}", binding.id);
            if already.contains(&(spec.kind.to_owned(), recipient.clone())) {
                continue;
            }
            offer_card_done_request_tx(
                &mut *conn,
                tenant,
                &pending,
                &body,
                spec.kind,
                &recipient,
                Some(binding.id),
            )
            .await?;
        }
    }
    // Human web inboxes: active human members whose role/policy holds approvals:write, who
    // are eligible to decide this card's gate.
    let Some(card_id) = approval.card_id else {
        return Ok(());
    };
    let web = store::interaction::web_recipients_tx(&mut *conn, tenant)
        .await
        .map_err(|error| store_error(error, "approvals.request"))?;
    let role_policy: std::collections::HashMap<(String, String), bool> =
        store::interaction::role_policy_tx(&mut *conn, tenant)
            .await
            .map_err(|error| store_error(error, "approvals.request"))?
            .into_iter()
            .map(|(role, scope, allowed)| ((role, scope), allowed))
            .collect();
    for user in web {
        let Some(role) = conveyor_auth::Role::parse(&user.role) else {
            continue;
        };
        let allowed = role_policy
            .get(&(
                role.as_str().to_owned(),
                crate::spec::Scope::ApprovalsWrite.as_str().to_owned(),
            ))
            .copied()
            .unwrap_or_else(|| crate::spec::Scope::ApprovalsWrite.granted_to(role));
        if !allowed {
            continue;
        }
        if !store::approval::card_done_human_eligible_tx(
            &mut *conn,
            tenant,
            card_id,
            user.user_id,
            record.requested_by,
        )
        .await
        .map_err(|error| store_error(error, "approvals.request"))?
        {
            continue;
        }
        let recipient = user.user_id.to_string();
        if already.contains(&("web".to_owned(), recipient.clone())) {
            continue;
        }
        offer_card_done_request_tx(&mut *conn, tenant, &pending, &body, "web", &recipient, None)
            .await?;
    }
    Ok(())
}

/// Insert one channel offer's message, delivery, drain job and dispatch ledger row.
///
/// The offer runs under a savepoint: when `insert_dispatch_tx` reports the recipient was
/// already dispatched (`false`), the message, delivery and job are rolled back so a losing
/// racer leaves no orphan rows.
#[allow(clippy::too_many_arguments)]
pub async fn offer_card_done_request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    pending: &store::interaction::PendingApproval,
    body: &str,
    channel_kind: &str,
    recipient_ref: &str,
    binding_id: Option<Uuid>,
) -> Result<(), ActionError> {
    let action = "approvals.request";
    sqlx::query("SAVEPOINT conveyor_card_done_offer")
        .execute(&mut *conn)
        .await
        .map_err(|error| store_error(error, action))?;
    let message = store::delivery::insert_message_tx(
        &mut *conn,
        tenant,
        &store::delivery::NewMessage {
            channel_kind: channel_kind.to_owned(),
            sender_id: None,
            kind: INTERACTION_REQUESTED_KIND.to_owned(),
            body: body.to_owned(),
            meta: json!({
                "approval_id": pending.id,
                "gate": pending.gate,
                "kind": pending.kind,
                "binding_id": binding_id,
            }),
            correlation_id: Some(pending.id),
        },
    )
    .await
    .map_err(|error| request_delivery_error(error, action))?;
    let inserted = store::delivery::insert_delivery_tx(
        &mut *conn,
        tenant,
        &store::delivery::NewDelivery::new(message.id, channel_kind, recipient_ref),
    )
    .await
    .map_err(|error| request_delivery_error(error, action))?;
    store::delivery::enqueue_delivery_send_tx(&mut *conn, tenant, inserted.delivery.id, None)
        .await
        .map_err(|error| store_error(error, action))?;
    let inserted_dispatch = store::interaction::insert_dispatch_tx(
        &mut *conn,
        tenant,
        pending.id,
        channel_kind,
        recipient_ref,
        binding_id,
        message.id,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    if inserted_dispatch {
        sqlx::query("RELEASE SAVEPOINT conveyor_card_done_offer")
            .execute(&mut *conn)
            .await
            .map_err(|error| store_error(error, action))?;
    } else {
        sqlx::query("ROLLBACK TO SAVEPOINT conveyor_card_done_offer")
            .execute(&mut *conn)
            .await
            .map_err(|error| store_error(error, action))?;
        sqlx::query("RELEASE SAVEPOINT conveyor_card_done_offer")
            .execute(&mut *conn)
            .await
            .map_err(|error| store_error(error, action))?;
    }
    Ok(())
}

/// Map a delivery-store failure on the multicast path.
fn request_delivery_error(error: store::DeliveryStoreError, action: &str) -> ActionError {
    match error {
        store::DeliveryStoreError::Database(error) => store_error(error, action),
        store::DeliveryStoreError::Parent(parent) => super::parent_error(parent, action),
        other => {
            tracing::error!(%other, action, "delivery store failure");
            ActionError::internal()
        }
    }
}

/// Resolve `approvals.request`'s per-scenario evidence into the done gate's `meta.evidence` shape.
///
/// Each item names an acceptance scenario of the gated card's spec and exactly one of a run, a
/// step or a verified Lean certificate of **that same card**. Ownership is checked here, at
/// request time, so a gate can never cite another card's run or proof and only discover it at
/// the `done` move; the refusal names the scenario. A cited run or step must also have executed
/// the scenario ([`scenario_proof`]). A certificate is checked over the stored spec text and runs
/// nothing, so it is kept beside a proving run or step and refused as a scenario's only evidence
/// (`gate_evidence_proof_not_executed`, conveyor#4591). The returned objects are `{scenario,
/// run_id}`, `{scenario, step_id}` or `{scenario, proof_id}` — exactly what
/// [`crate::board::work_package_specs::verified_dod_tx`] verifies — with a `basis` that says how
/// the evidence was obtained.
async fn resolve_scenario_evidence(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Option<Uuid>,
    items: &[ScenarioEvidenceIn],
) -> Result<Vec<Value>, ActionError> {
    if items.is_empty() {
        return Ok(Vec::new());
    }
    // A scenario is a property of one card's spec, so the card is what anchors the evidence; a
    // run, step or proof alone would let the gate name evidence nobody can place.
    let Some(card_id) = card_id else {
        return Err(invalid(
            "card_id",
            "missing",
            "per-scenario evidence needs the gate's card_id; a run, step or proof alone does not \
             name the card whose scenario it proves",
        ));
    };
    // SPEC_V2 §5.8: a citation may be the scenario key (the name slug) or the authored
    // `@verify` id. Resolve it to the key once, before the ownership check: run and step plans
    // record the key, so a raw `@verify` id would otherwise read as a scenario the step never
    // verified. An unknown citation is a typed refusal, never a silent non-match.
    let spec = store::work_package_spec::get_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, card_id = %card_id, "approvals.request: read the spec");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "work_package_scenario_unknown",
                "per-scenario evidence names a card with no work-package spec",
            )
        })?;
    let parsed = conveyor_domain::work_package_spec::validate(
        &conveyor_domain::work_package_spec::WorkPackageSpecIn {
            story_persona: spec.story_persona.clone(),
            story_action: spec.story_action.clone(),
            story_benefit: spec.story_benefit.clone(),
            feature: spec.feature.clone(),
            dor: spec.dor.clone(),
        },
    )
    .map_err(|error| crate::board::work_package_specs::unsupported_stored_spec(card_id, &error))?;
    let pinned = conveyor_domain::work_package_spec::spec_sha256(
        &spec.story_persona,
        &spec.story_action,
        &spec.story_benefit,
        &spec.feature,
        &spec.dor,
    );
    let steps = store::work_package_spec::succeeded_steps_for_card_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| store_error(error, "approvals.request"))?;
    let mut executed: Vec<&str> = Vec::new();
    let mut certified: Vec<(&str, Uuid)> = Vec::new();
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let scenario = item.scenario.trim();
        if scenario.is_empty() {
            return Err(invalid(
                "scenario_evidence",
                "missing",
                "each per-scenario evidence item needs a scenario key",
            ));
        }
        let resolved = parsed
            .iter()
            .find(|candidate| candidate.key == scenario || candidate.verify == scenario)
            .ok_or_else(|| {
                ActionError::new(
                    422,
                    "work_package_scenario_unknown",
                    format!(
                        "scenario {scenario:?} is neither a scenario key nor an @verify id of \
                         the card's spec"
                    ),
                )
            })?;
        match (item.run_id, item.step_id, item.proof_id) {
            (Some(run_id), None, None) => {
                let owned = store::work_package_spec::evidence_on_card_tx(
                    &mut *conn,
                    tenant,
                    card_id,
                    &resolved.key,
                    Some(run_id),
                    None,
                    None,
                )
                .await
                .map_err(|error| store_error(error, "approvals.request"))?;
                if !owned {
                    return Err(ActionError::new(
                        422,
                        "gate_evidence_not_live",
                        format!(
                            "scenario {scenario:?} names a run that cannot be its evidence: it is \
                             not this card's, it has not succeeded, its recorded keys do not \
                             carry the scenario, or it used another version of the spec"
                        ),
                    ));
                }
                let cited = Some(CitedAttempt::Run(run_id));
                let proof =
                    scenario_proof(&mut *conn, tenant, card_id, &steps, resolved, cited).await?;
                let basis = match proof {
                    ScenarioProof::By(_, basis) => basis,
                    ScenarioProof::Missing(reason) => {
                        return Err(ActionError::new(
                            422,
                            "gate_evidence_run_not_executed",
                            format!(
                                "scenario {scenario:?} names run {run_id}, which has no step that proves \
                             it: {}. Only a scenario-executor step ({}) that ran this card's \
                             scenario and passed is evidence",
                                missing_reason(reason),
                                crate::scenario_executor::action_names(),
                            ),
                        ));
                    }
                };
                executed.push(&resolved.key);
                out.push(json!({ "scenario": resolved.key, "run_id": run_id, "basis": basis }));
            }
            (None, Some(step_id), None) => {
                let owned = store::work_package_spec::evidence_on_card_tx(
                    &mut *conn,
                    tenant,
                    card_id,
                    &resolved.key,
                    None,
                    Some(step_id),
                    None,
                )
                .await
                .map_err(|error| store_error(error, "approvals.request"))?;
                if !owned {
                    return Err(ActionError::new(
                        422,
                        "gate_evidence_not_live",
                        format!(
                            "scenario {scenario:?} names a step that cannot be its evidence: it is \
                             not this card's, it has not succeeded, its recorded keys do not \
                             carry the scenario, or it used another version of the spec"
                        ),
                    ));
                }
                let cited = Some(CitedAttempt::Step(step_id));
                let proof =
                    scenario_proof(&mut *conn, tenant, card_id, &steps, resolved, cited).await?;
                let basis = match proof {
                    ScenarioProof::By(_, basis) => basis,
                    ScenarioProof::Missing(reason) => {
                        return Err(ActionError::new(
                            422,
                            "gate_evidence_step_not_executed",
                            format!(
                                "scenario {scenario:?} names step {step_id}, which does not prove it: \
                             {}. Only a scenario-executor step ({}) that ran this card's \
                             scenario and passed is evidence",
                                missing_reason(reason),
                                crate::scenario_executor::action_names(),
                            ),
                        ));
                    }
                };
                executed.push(&resolved.key);
                out.push(json!({ "scenario": resolved.key, "step_id": step_id, "basis": basis }));
            }
            (None, None, Some(proof_id)) => {
                // Reuse the one Lean-proof resolver: tenant, verdict, pinned spec, intact
                // certificate/facts digests and link-grade floor.
                crate::pm::resolve_lean_proof(
                    &mut *conn,
                    tenant,
                    proof_id,
                    Some(&pinned),
                    Some(&store::proof::LinkGrade::Assumed),
                )
                .await?;
                let proof = store::proof::get_tx(&mut *conn, tenant, proof_id)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, %proof_id, "approvals.request: read proof");
                        ActionError::internal()
                    })?
                    .ok_or_else(|| {
                        ActionError::new(
                            422,
                            "gate_evidence_not_found",
                            format!("no proof {proof_id} in this tenant"),
                        )
                    })?;
                if proof.subject_type != "card" || proof.subject_id != card_id {
                    return Err(ActionError::new(
                        422,
                        "gate_evidence_proof_subject",
                        format!(
                            "proof {proof_id} is about {} {}, not this work-package card",
                            proof.subject_type, proof.subject_id
                        ),
                    ));
                }
                // A scenario-contract certificate's producer records `assumed`; a rewritten
                // link grade must not masquerade as a stronger link.
                if store::proof::LinkGrade::parse(&proof.link_grade)
                    != Some(store::proof::LinkGrade::Assumed)
                {
                    return Err(ActionError::new(
                        422,
                        "gate_evidence_proof_link_grade",
                        format!(
                            "proof {proof_id} records link_grade {}; a scenario-contract \
                             certificate records assumed",
                            proof.link_grade
                        ),
                    ));
                }
                let facts: Value =
                    serde_json::from_str(&proof.facts_canonical).map_err(|error| {
                        tracing::error!(%error, %proof_id, "approvals.request: parse proof facts");
                        ActionError::new(
                            422,
                            "gate_evidence_proof_facts",
                            format!("proof {proof_id}: facts_canonical is not JSON"),
                        )
                    })?;
                if facts.get("kind").and_then(Value::as_str)
                    != Some(crate::proof::render::SCENARIO_CONTRACT_KIND)
                {
                    return Err(ActionError::new(
                        422,
                        "gate_evidence_proof_subject",
                        format!("proof {proof_id} is not a scenario-contract certificate"),
                    ));
                }
                let covered = facts
                    .get("scenarios")
                    .and_then(Value::as_array)
                    .is_some_and(|rows| {
                        rows.iter().any(|row| {
                            row.get("key").and_then(Value::as_str) == Some(resolved.key.as_str())
                                || row.get("verify").and_then(Value::as_str)
                                    == Some(resolved.verify.as_str())
                        })
                    });
                if !covered {
                    return Err(ActionError::new(
                        422,
                        "gate_evidence_proof_scenario",
                        format!(
                            "proof {proof_id} does not certify scenario {scenario:?} of this \
                             card's spec"
                        ),
                    ));
                }
                let owned = store::work_package_spec::evidence_on_card_tx(
                    &mut *conn,
                    tenant,
                    card_id,
                    &resolved.key,
                    None,
                    None,
                    Some(proof_id),
                )
                .await
                .map_err(|error| store_error(error, "approvals.request"))?;
                if !owned {
                    return Err(ActionError::new(
                        422,
                        "gate_evidence_not_live",
                        format!(
                            "proof {proof_id} does not verify scenario {scenario:?} on this card"
                        ),
                    ));
                }
                certified.push((&resolved.key, proof_id));
                out.push(json!({
                    "scenario": resolved.key,
                    "proof_id": proof_id,
                    "basis": basis::CERTIFICATE,
                }));
            }
            _ => {
                return Err(invalid(
                    "scenario_evidence",
                    "invalid_value",
                    format!(
                        "scenario {scenario:?} needs exactly one of run_id, step_id or proof_id"
                    ),
                ));
            }
        }
    }
    if let Some((scenario, proof_id)) = certified
        .iter()
        .find(|(scenario, _)| !executed.contains(scenario))
    {
        return Err(ActionError::new(
            422,
            "gate_evidence_proof_not_executed",
            format!(
                "scenario {scenario:?} names only proof {proof_id}: a certificate is checked over \
                 the stored spec text and does not run the scenario. Cite the run or step that ran \
                 it as well (owner ruling 2026-12-30)"
            ),
        ));
    }
    Ok(out)
}

/// Refuse to approve a pending work-package `card_done` gate that cites a run, step or proof which
/// does not prove its scenario now (SPEC_V2 §5.8; conveyor#4591).
///
/// The evidence is judged by the request's own resolver, so a gate opened before the rule, or one
/// whose step was edited after the request, is not approved on evidence a new request could not
/// cite. An item is read as [`store::work_package_spec::verified_dod_tx`] reads it: a step wins
/// over a run, and an item that projection never counts is skipped. A scenario that no item names
/// is left to the `done` move, which refuses it. A waived gate has nothing to judge. Only a
/// decision comes here, so a gate that is already approved stands.
async fn ensure_card_done_evidence_proves(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<(), ActionError> {
    let Some(record) = store::approval::get_approval_tx(&mut *conn, tenant, approval_id)
        .await
        .map_err(|error| approval_error(error, "approvals.decide"))?
    else {
        return Ok(());
    };
    let Some(card_id) = record.approval.card_id else {
        return Ok(());
    };
    if record.approval.gate != CARD_DONE_GATE
        || !store::work_package_spec::is_work_package_card_tx(&mut *conn, tenant, card_id)
            .await
            .map_err(|error| store_error(error, "approvals.decide"))?
    {
        return Ok(());
    }
    let waived = record
        .meta
        .get("evidence_waiver")
        .and_then(Value::as_str)
        .is_some_and(|reason| !reason.trim().is_empty());
    if waived {
        return Ok(());
    }
    let evidence = record
        .meta
        .get("evidence")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    ci_evidence::lock_tests_tx(&mut *conn, tenant, evidence)
        .await
        .map_err(|error| store_error(error, "approvals.decide"))?;
    let items: Vec<ScenarioEvidenceIn> = evidence
        .iter()
        .filter_map(|item| {
            let scenario = store::work_package_spec::evidence_scenario(item)?.to_owned();
            let (run_id, step_id, proof_id) =
                match store::work_package_spec::evidence_verification(item) {
                    (_, Some(step_id), None) => (None, Some(step_id), None),
                    (Some(run_id), None, None) => (Some(run_id), None, None),
                    (None, None, Some(proof_id)) => (None, None, Some(proof_id)),
                    _ => return None,
                };
            Some(ScenarioEvidenceIn {
                scenario,
                run_id,
                step_id,
                proof_id,
            })
        })
        .collect();
    resolve_scenario_evidence(&mut *conn, tenant, Some(card_id), &items)
        .await
        .map(|_| ())
        .map_err(|mut error| {
            if error.status == 422 {
                error.detail.push_str(
                    "; this gate cannot be approved: reject it and request a new one with \
                     evidence that proves the scenario",
                );
            }
            error
        })
}

/// Tell the approver whether the card records who made the work.
///
/// The store refuses the recorded maker's own approval. A card that records nobody passes that rule
/// unseen, so the gate says that nothing is known about the approver's independence.
async fn name_the_maker(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    evidence: &mut [Value],
) -> Result<(), ActionError> {
    let recorded = store::approval::card_records_maker_tx(conn, tenant, card_id)
        .await
        .map_err(|error| store_error(error, "approvals.request"))?;
    let maker = if recorded {
        "recorded: the maker cannot approve this card"
    } else {
        "not recorded: conveyor cannot say that the approver is independent of the maker"
    };
    for item in evidence.iter_mut().filter_map(Value::as_object_mut) {
        item.insert("maker".to_owned(), Value::from(maker));
    }
    Ok(())
}

/// The run or step a gate request cites for one scenario.
#[derive(Clone, Copy)]
enum CitedAttempt {
    Run(Uuid),
    Step(Uuid),
}

/// How the evidence of one scenario was obtained, in the words the approver reads.
mod basis {
    /// [`crate::ci_evidence::SCENARIO_ATTESTATION`] proves it.
    pub const CI: &str = "run by CI on the default branch";
    /// A scenario executor's own runner attempt proves it.
    pub const RUNNER: &str = "run by a runner job";
    /// A Lean certificate, which is checked over the scenario's text.
    pub const CERTIFICATE: &str = "a certificate over the scenario's text, not run";

    /// The basis of a step that proves its scenario.
    pub fn of_proof(action: &str) -> &'static str {
        if action == crate::ci_evidence::SCENARIO_ATTESTATION {
            CI
        } else {
            RUNNER
        }
    }
}

/// Why a step that carries the scenario key does not prove the scenario.
///
/// The order is how much each reason tells the reader: when several steps fail, the refusal
/// gives the greatest.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum NotProof {
    /// Another action's step that only declares the key.
    NotAnExecutor,
    /// An agent's word that it passed.
    AgentStatement,
    /// A command its caller chose, whatever it did.
    ChosenCommand,
    /// The dispatched attempt is another card's, or no card's.
    OtherCard,
    /// The dispatched attempt ran another scenario, or another text of this one.
    OtherScenario,
    /// The job the output names is not the executor's own kind.
    OtherJobKind,
    /// The CI result is for another card, work package, scenario or spec version.
    OtherCiRecord,
    /// The CI result is of a test that already closed another card.
    SharedTest,
    /// The CI result is of a repository whose CI the tenant does not believe.
    UntrustedRepository,
    /// The card's scenario is not the one in the work package's issue.
    DiffersFromIssue,
    /// The step names no job.
    NoJob,
    /// The step stores no complete CI result.
    NoCiRecord,
    /// The recorded output was replaced after the step wrote it.
    OutputEdited,
    /// The job has no attempt yet.
    NotStarted,
    /// The attempt is still going.
    Unfinished,
    /// The attempt ended without success.
    Failed,
    /// The attempt succeeded and wrote no report.
    NoReport,
}

impl NotProof {
    /// What the step shows, as a refusal says it.
    fn reason(self) -> &'static str {
        match self {
            Self::NotAnExecutor => {
                "the step ran an action that is not a scenario executor and only declares the \
                 scenario"
            }
            Self::AgentStatement => {
                "an agent step only states that the scenario passed, and a statement is never \
                 proof (owner ruling 2026-12-30)"
            }
            Self::ChosenCommand => {
                "the step ran a command its caller chose, and only a named test that ran and \
                 passed proves a scenario"
            }
            Self::OtherCard => "the step's runner job was not dispatched for this card",
            Self::OtherScenario => {
                "the step's runner job ran another scenario, or another version of this one"
            }
            Self::OtherJobKind => "the job the step names is not one its action dispatches",
            Self::OtherCiRecord => ci_evidence::Verdict::Elsewhere.reason(),
            Self::SharedTest => ci_evidence::Verdict::Shared.reason(),
            Self::UntrustedRepository => ci_evidence::Verdict::Untrusted.reason(),
            Self::DiffersFromIssue => ci_evidence::Verdict::DiffersFromIssue.reason(),
            Self::NoJob => "the step names no runner job",
            Self::NoCiRecord => ci_evidence::Verdict::NoRecord.reason(),
            Self::OutputEdited => ci_evidence::Verdict::Altered.reason(),
            Self::NotStarted => "the step's runner job has not started",
            Self::Unfinished => "the step's runner job has not finished",
            Self::Failed => "the step's runner job ran and did not succeed",
            Self::NoReport => "the step's runner job succeeded without the report it must write",
        }
    }
}

/// The reason a refusal gives; `None` means that no succeeded step carries the scenario key.
fn missing_reason(reason: Option<NotProof>) -> &'static str {
    reason.map_or(
        "no succeeded step carries the scenario key",
        NotProof::reason,
    )
}

/// What a card's steps show for one scenario.
enum ScenarioProof {
    /// This step proves it, on this basis.
    By(Uuid, &'static str),
    /// No step proves it.
    Missing(Option<NotProof>),
}

/// The first of `steps` that proves `scenario`, or why none does (SPEC_V2 §5.8, owner ruling
/// 2026-12-30; conveyor#4591).
///
/// A citation and the derivation are judged here alike, so naming a step by hand is never easier
/// than letting the gate find it; `cited` only narrows which steps count. Only a step's own keys
/// count: the run's plan is the caller's input to `runs.create`.
///
/// Requests and approvals come here. The `done` move and the read models project stored gates
/// through [`store::work_package_spec::verified_dod_tx`], so an approved gate is not re-judged.
async fn scenario_proof(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    steps: &[store::work_package_spec::SucceededStep],
    scenario: &conveyor_domain::work_package_spec::Scenario,
    cited: Option<CitedAttempt>,
) -> Result<ScenarioProof, ActionError> {
    let mut reason: Option<NotProof> = None;
    for step in steps {
        let named = match cited {
            None => true,
            Some(CitedAttempt::Run(run_id)) => step.run_id == run_id,
            Some(CitedAttempt::Step(step_id)) => step.step_id == step_id,
        };
        if !named || !step.scenario_keys.iter().any(|key| key == &scenario.key) {
            continue;
        }
        match step_proves_scenario(&mut *conn, tenant, card_id, step, scenario).await? {
            None => {
                return Ok(ScenarioProof::By(
                    step.step_id,
                    basis::of_proof(&step.action),
                ));
            }
            not_proof => reason = reason.max(not_proof),
        }
    }
    Ok(ScenarioProof::Missing(reason))
}

/// Derive one evidence object per acceptance scenario from the card's succeeded steps.
///
/// `None` means the card has no work-package spec — there is nothing to derive, and the
/// type-level Definition of Done applies. A spec scenario with no succeeded step that proves it
/// is refused by name (`422 work_package_evidence_unmet`), so the close gate cannot open on a
/// partial run.
///
/// Every returned object is `executed` evidence: a registered scenario executor's own runner
/// attempt proves its scenario. An agent step that recorded the scenario key only states that it
/// passed, so it is never evidence (SPEC_V2 §5.8, owner ruling 2026-12-30, conveyor#4591, which
/// replaces the amendment of 2026-12-15, conveyor#2691); the refusal says so.
async fn derive_scenario_evidence(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<Vec<Value>>, ActionError> {
    // §5.8 is the work package's rule. A card that merely holds a spec is not closed per
    // scenario, so there is nothing to derive and nothing to refuse when the request names no
    // evidence.
    if !store::work_package_spec::is_work_package_card_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| store_error(error, "approvals.request"))?
    {
        return Ok(None);
    }
    let Some(spec) = store::work_package_spec::get_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, card_id = %card_id, "approvals.request: read the spec");
            ActionError::internal()
        })?
    else {
        return Ok(None);
    };
    let scenarios = conveyor_domain::work_package_spec::validate(
        &conveyor_domain::work_package_spec::WorkPackageSpecIn {
            story_persona: spec.story_persona,
            story_action: spec.story_action,
            story_benefit: spec.story_benefit,
            feature: spec.feature,
            dor: spec.dor,
        },
    )
    .map_err(|error| crate::board::work_package_specs::unsupported_stored_spec(card_id, &error))?;
    let steps = store::work_package_spec::succeeded_steps_for_card_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| store_error(error, "approvals.request"))?;
    let mut evidence = Vec::with_capacity(scenarios.len());
    let mut missing = Vec::new();
    for scenario in &scenarios {
        match scenario_proof(&mut *conn, tenant, card_id, &steps, scenario, None).await? {
            ScenarioProof::By(step_id, basis) => {
                evidence
                    .push(json!({ "scenario": scenario.key, "step_id": step_id, "basis": basis }));
            }
            ScenarioProof::Missing(reason) => {
                missing.push(format!("{} ({})", scenario.key, missing_reason(reason)));
            }
        }
    }
    if !missing.is_empty() {
        return Err(ActionError::new(
            422,
            "work_package_evidence_unmet",
            format!(
                "the work package has scenario(s) with no succeeded step that proves them: {}",
                missing.join("; ")
            ),
        ));
    }
    Ok(Some(evidence))
}

/// Why a succeeded step is not **executed** evidence for `scenario`, or `None` when it is.
///
/// Executed evidence requires the scenario executor's own runner attempt (conveyor#1589, owner
/// 2026-12-06): a step's declaration is the workflow author's claim, and a succeeded in-process
/// action — a read-only `cards.get`, or a `publish.status` naming some other job — proves
/// nothing. The step's action must be registered as a scenario executor, its output must name
/// the job it dispatched, and that job's latest attempt must have succeeded carrying the
/// executor's report. Nothing else counts, an agent step's recorded keys included (owner ruling
/// 2026-12-30, conveyor#4591). The output must also be the one the step wrote:
/// `runs.checkpoints_edit` can replace it and name another job, and it is the only writer that
/// moves a step off version 1, so an edited step proves nothing.
///
/// A step that stores the result of a test CI ran has no attempt: [`ci_evidence::judge_tx`]
/// judges its output (conveyor#4596). The rest is about runner attempts.
///
/// The attempt's **instruction** is what the pod was told to run, so it is also the binding
/// (conveyor#1693): the instruction must name the executor's job kind, carry exactly this
/// card's scenario — `params.feature` equal to the scenario's selected feature and
/// `params.scenario` equal to its own name — and name this card in `params.card_id`. Two cards
/// can author byte-identical scenario text, so the text alone cannot tell their jobs apart; the
/// card id is what binds an attempt to this card rather than a sibling's. A job with no card id
/// (a raw-feature run), a job dispatched for another card, one that ran a sibling scenario, and a
/// scenario the card's spec does not declare all prove nothing. The report's bytes are not read
/// here — they live in object storage; under the runner contract a succeeded attempt that ran
/// exactly this scenario means the report records it passed.
async fn step_proves_scenario(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    step: &store::work_package_spec::SucceededStep,
    scenario: &conveyor_domain::work_package_spec::Scenario,
) -> Result<Option<NotProof>, ActionError> {
    let Some(executor) = crate::scenario_executor::for_action(&step.action) else {
        return Ok(Some(match step.action.as_str() {
            conveyor_domain::process::AGENT_STEP_ACTION => NotProof::AgentStatement,
            crate::verify::VERIFY_COMMAND => NotProof::ChosenCommand,
            _ => NotProof::NotAnExecutor,
        }));
    };
    if step.version != 1 {
        return Ok(Some(NotProof::OutputEdited));
    }
    let (job_kind, report) = match executor.proof {
        Proof::RunnerJob(job_kind, report) => (job_kind, report),
        Proof::CiRecord => {
            let verdict = ci_evidence::judge_tx(&mut *conn, tenant, card_id, step, scenario)
                .await
                .map_err(|error| store_error(error, "approvals.request"))?;
            return Ok(match verdict {
                ci_evidence::Verdict::Proves => None,
                ci_evidence::Verdict::NoRecord => Some(NotProof::NoCiRecord),
                ci_evidence::Verdict::Elsewhere => Some(NotProof::OtherCiRecord),
                ci_evidence::Verdict::Altered => Some(NotProof::OutputEdited),
                ci_evidence::Verdict::Shared => Some(NotProof::SharedTest),
                ci_evidence::Verdict::Untrusted => Some(NotProof::UntrustedRepository),
                ci_evidence::Verdict::DiffersFromIssue => Some(NotProof::DiffersFromIssue),
            });
        }
    };
    let Some(job_id) = step
        .output
        .as_ref()
        .and_then(|output| output.get("job_id"))
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
    else {
        return Ok(Some(NotProof::NoJob));
    };
    let Some(attempt) = store::runner::latest_tx(&mut *conn, tenant, job_id)
        .await
        .map_err(|error| store_error(error, "approvals.request"))?
    else {
        return Ok(Some(NotProof::NotStarted));
    };
    let instruction = &attempt.instruction;
    if instruction.get("kind").and_then(Value::as_str) != Some(job_kind) {
        return Ok(Some(NotProof::OtherJobKind));
    }
    let params = instruction.get("params");
    // The attempt is bound to the card that dispatched it: two cards can author byte-identical
    // scenario text, so the selected feature alone cannot tell their jobs apart (conveyor#1693
    // exec-foreign-card). A raw-feature run carries no card id and proves no card's scenario.
    let card = card_id.to_string();
    if params
        .and_then(|params| params.get("card_id"))
        .and_then(Value::as_str)
        != Some(card.as_str())
    {
        return Ok(Some(NotProof::OtherCard));
    }
    let bound_feature = params
        .and_then(|params| params.get("feature"))
        .and_then(Value::as_str);
    let bound_scenario = params
        .and_then(|params| params.get("scenario"))
        .and_then(Value::as_str);
    let selected = conveyor_domain::work_package_spec::selected_scenario_feature(scenario);
    if bound_feature != Some(selected.as_str()) || bound_scenario != Some(scenario.name.as_str()) {
        return Ok(Some(NotProof::OtherScenario));
    }
    match attempt.status.as_str() {
        "succeeded" => {}
        "dispatched" | "running" | "reported" => return Ok(Some(NotProof::Unfinished)),
        _ => return Ok(Some(NotProof::Failed)),
    }
    let reported = attempt
        .result
        .as_ref()
        .and_then(|result| result.get("artefacts"))
        .and_then(Value::as_array)
        .is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("name").and_then(Value::as_str) == Some(report))
        });
    Ok((!reported).then_some(NotProof::NoReport))
}

/// The gate an action passes before it reaches its effect.
///
/// SPEC_V2 §11.4: `destructive` = approval + dry-run; the tenant policy's decision count is the
/// only quorum (owner ruling 2026-12-04 removed the hard-coded two-human floor). The approval row is the
/// control-plane primitive this crate already owns; this function is the one place a handler
/// asks it, so `ops.k8s_restart`, `ops.k8s_scale` and `ops.k8s_rollback` cannot disagree about what an
/// approval authorises. It runs in the caller's transaction and **before any cluster call**.
/// A write action may declare its own `approval_target` and call this too (`tranches.review`,
/// `kata.adopt`): the gate is then that action's rule, not §11.4's.
///
/// Refused (403) when the id is absent, unknown in this tenant, not approved, opened for a
/// different action, or naming a different target. The target is the exact thing the call will
/// mutate (`namespace/deployment/name`, plus the replicas or revision where they matter), so an
/// approval for one deployment can never authorise another.
pub async fn require_approval_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &'static str,
    target: &str,
    approval_id: Option<Uuid>,
) -> Result<Uuid, ActionError> {
    approved_for_target_tx(tx, ctx.tenant, action, target, approval_id).await
}

/// [`require_approval_tx`] for a caller that has a tenant and no handler context.
pub(crate) async fn approved_for_target_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: &'static str,
    target: &str,
    approval_id: Option<Uuid>,
) -> Result<Uuid, ActionError> {
    let Some(id) = approval_id else {
        return Err(ActionError::new(
            403,
            "approval_required",
            format!(
                "{action} is gated: an approved approval for `{target}` must be named in `approval_id`"
            ),
        ));
    };
    let record = approval_by_id_tx(&mut *tx, tenant, action, id).await?;
    if record.approval.status != ApprovalStatus::Approved {
        return Err(ActionError::new(
            403,
            "approval_not_approved",
            format!(
                "approval {id} is {}; only an approved gate authorises {action}",
                record.approval.status.as_str()
            ),
        ));
    }
    assert_names_target_tx(&mut *tx, tenant, action, target, &record).await?;
    // v1-u5-copilot-gate-quorum: the tenant's policy row is the quorum floor for this action, and
    // this gate is the door a destructive call names. An approval opened at one decision under a
    // two-decision policy authorises nothing, whichever door opened it.
    let floor = match store::approval_policy::get(&mut *tx, tenant, action).await {
        Ok(Some(policy)) => policy.required_decisions,
        Ok(None) => 1,
        Err(error) => {
            tracing::error!(%error, action, "approvals: read the policy floor");
            return Err(ActionError::internal());
        }
    };
    if record.approval.required_decisions < floor {
        return Err(ActionError::new(
            403,
            "approval_below_policy",
            format!(
                "{action} needs an approval with at least {floor} decisions under the tenant policy; approval {id} has {}",
                record.approval.required_decisions
            ),
        ));
    }
    // conveyor#4616: a project or tranche closure rests on persons' decisions, or on an agent's
    // while the tenant gives this gate to its role (conveyor#4717). Read when the approval is
    // used, so an approval decided earlier is judged by it too.
    if store::approval::is_closure_gate(action)
        && !store::approval::approval_counts_tx(&mut *tx, tenant, id)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "approvals: read who approved the closure");
                ActionError::internal()
            })?
    {
        return Err(closure_person_required(format!(
            "approval {id} carries too few decisions by a person; {action} needs a person's \
             approval, unless the tenant gives it to an agent role. An approval given only under \
             a delegation does not count: request a new one for a person to decide"
        )));
    }
    require_standing_decisions_tx(&mut *tx, tenant, action, id).await?;
    // The tenant's policy row is the ONLY floor for this action (owner ruling 2026-12-04: the
    // former hard-coded two-human quorum was never approved and is removed). A policy that
    // requires more decisions still binds, because the floor is read live here; an absent row
    // means one decision.
    Ok(id)
}

/// The refusal of an approval whose decisions do not carry the action.
pub(crate) fn human_decision_required(detail: String) -> ActionError {
    ActionError::new(403, "human_decision_required", detail)
}

/// A decision that an agent took under the tenant's setting carries `action` only while the setting
/// gives the gate to the role it judged as (conveyor#4717). Read where the approval is used;
/// decisions by persons and under a delegation are not read again.
pub(crate) async fn require_standing_decisions_tx(
    conn: &mut PgConnection,
    tenant: store::TenantId,
    action: &str,
    approval_id: Uuid,
) -> Result<(), ActionError> {
    let stand = store::approval::agent_decisions_stand_tx(&mut *conn, tenant, approval_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "approvals: read whether the decisions stand");
            ActionError::internal()
        })?;
    if stand {
        return Ok(());
    }
    Err(human_decision_required(format!(
        "approval {approval_id} rests on a decision by an agent role that the tenant no longer \
         gives this gate to; {action} needs a new approval"
    )))
}

/// Whether approval `id`, in any status, was requested for `action` on exactly `target`.
pub(crate) async fn requested_for_target_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: &'static str,
    target: &str,
    id: Uuid,
) -> Result<(), ActionError> {
    let record = approval_by_id_tx(&mut *tx, tenant, action, id).await?;
    assert_names_target_tx(&mut *tx, tenant, action, target, &record).await
}

async fn approval_by_id_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: &str,
    id: Uuid,
) -> Result<store::approval::ApprovalRecord, ActionError> {
    store::approval::get_approval_tx(&mut *tx, tenant, id)
        .await
        .map_err(|error| approval_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                403,
                "approval_not_found",
                format!("no approval {id} in this tenant"),
            )
        })
}

/// Refuse an approval that was opened for another action or names another target.
async fn assert_names_target_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: &str,
    target: &str,
    record: &store::approval::ApprovalRecord,
) -> Result<(), ActionError> {
    let id = record.approval.id;
    if record.approval.gate != action {
        return Err(ActionError::new(
            403,
            "approval_wrong_action",
            format!(
                "approval {id} was opened for {:?}, not {action}",
                record.approval.gate
            ),
        ));
    }
    let meta = store::approval::approval_meta_tx(&mut *tx, tenant, id)
        .await
        .map_err(|error| approval_error(error, action))?
        .unwrap_or(Value::Null);
    let approved_target = meta
        .get("target")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if approved_target != target {
        return Err(ActionError::new(
            403,
            "approval_wrong_target",
            format!("approval {id} authorises {approved_target:?}, not {target:?}"),
        ));
    }
    Ok(())
}

/// The execution-time half of SPEC_V2 §5.4 (TOGAF AP-03): the actor invoking a destructive
/// action cannot be one of the approvers of the gate that authorises it.
///
/// `store::approval::record_decision_tx` already refuses the requester and the implementer as
/// approvers; without this check an approver who is not the requester can decide the gate and
/// then invoke the destructive action with its `approval_id`, both authorising and performing
/// the effect. The check reads the gate's recorded approving decisions: a non-approver executor
/// stays admitted, and a gate approved by distinct principals works as before (including the
/// `required_decisions >= 2` quorum).
///
/// Scope: the destructive-action boundary (`enforce_destructive_gate` and the broker's
/// destructive `tools.call` gate). Non-destructive approval_target gates (`kata.adopt`,
/// `tranches.review`, `approval_policies.set`) and the autonomy-ceiling approval read in
/// `invoke.rs` keep their existing separation checks and are not covered here.
pub(crate) async fn refuse_approver_execution_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
    approval_id: Uuid,
) -> Result<(), ActionError> {
    let decisions =
        store::approval::list_decisions_for_approvals_tx(&mut *tx, ctx.tenant, &[approval_id])
            .await
            .map_err(|error| approval_error(error, action))?;
    if decisions
        .iter()
        .any(|decision| decision.decision == "approve" && decision.approver_id == ctx.actor_id)
    {
        return Err(ActionError::new(
            403,
            "approver_cannot_execute",
            format!(
                "{action}: the actor who approved approval {approval_id} cannot invoke the \
                 destructive action that approval gates (SPEC_V2 §5.4): the executor cannot be \
                 an approver of the gate that judges its work; a different principal must \
                 execute it"
            ),
        ));
    }
    Ok(())
}

/// The destructive ops actions that carry the dry-run predecessor rule.
///
/// The four cluster writes and the incident mitigation wrapper. `ops.host_restart_unit` is a
/// host-unit verb outside this set; the dry-run check does not apply to it.
const OPS_CONTROLLED: &[&str] = &[
    "ops.k8s_restart",
    "ops.k8s_scale",
    "ops.k8s_rollback",
    "ops.k8s_flag_flip",
    "ops.mitigate",
];

/// The dry-run half of §6.5: the real call must follow a recorded dry run of the same action
/// and input.
///
/// The dry run is an `action_invocation` row with `outcome = 'ok'` whose `input_hash` is the
/// engine's canonical hash of the same input with `dry_run: true`. A dry run needs no
/// predecessor; `ops.mitigate` proves its inner verb (the write it executes), and a no-action
/// mitigation performs no write and needs no dry run.
async fn require_ops_dry_run_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
    input: &Value,
) -> Result<(), ActionError> {
    if input.get("dry_run").and_then(Value::as_bool) == Some(true) {
        return Ok(());
    }
    let (dry_action, dry_input) = if action == "ops.mitigate" {
        if input.get("no_action_required").and_then(Value::as_bool) == Some(true) {
            return Ok(());
        }
        let inner_action = input
            .get("action")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !inner_action.starts_with("ops.") {
            return Err(ActionError::new(
                403,
                "dry_run_required",
                "the mitigation's inner action is not an ops write, so no dry run can authorise it",
            ));
        }
        let inner = input.get("input").cloned().unwrap_or(Value::Null);
        (inner_action.to_owned(), with_dry_run(inner))
    } else {
        (action.to_owned(), with_dry_run(input.clone()))
    };
    let hash = conveyor_store::idempotency::request_hash(&dry_input);
    let found =
        store::actions::has_ok_invocation_with_hash_tx(&mut *tx, ctx.tenant, &dry_action, &hash)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the dry-run invocation");
                ActionError::internal()
            })?;
    if !found {
        return Err(ActionError::new(
            403,
            "dry_run_required",
            format!(
                "{dry_action} has no recorded dry run for this target; dry-run it before the real call"
            ),
        ));
    }
    Ok(())
}

/// The same input with `dry_run: true`, the body a dry run records.
fn with_dry_run(mut input: Value) -> Value {
    if let Some(map) = input.as_object_mut() {
        map.insert("dry_run".to_owned(), Value::Bool(true));
    }
    input
}

/// The target a gate will authorise, computed the way the invoke boundary will compute it.
///
/// Either the caller names the action **and** the input it will later invoke with — and the
/// action's own target function answers — or it names a literal target. Naming both is allowed
/// only when they agree; a gate whose target cannot match the call it was opened for authorises
/// nothing, and a caller that believes otherwise has a bug worth refusing here.
fn resolve_request_target(
    action: Option<&str>,
    input: Option<&Value>,
    literal: Option<String>,
) -> Result<Option<String>, ActionError> {
    let Some(action) = action else {
        return Ok(literal);
    };
    let spec = crate::registry::registry().get(action).ok_or_else(|| {
        invalid(
            "action",
            "invalid_value",
            format!("no action named {action:?}"),
        )
    })?;
    let Some(approval_target) = spec.approval_target else {
        return Err(invalid(
            "action",
            "invalid_value",
            format!("{action} declares no approval target, so a gate cannot authorise it"),
        ));
    };
    let Some(input) = input else {
        return Err(invalid(
            "input",
            "missing",
            "naming an action requires the input it will be invoked with",
        ));
    };
    let computed = (approval_target.compute)(input)
        .map_err(|detail| invalid("input", "invalid_value", &detail))?;
    if let Some(literal) = &literal
        && literal != &computed
    {
        return Err(invalid(
            "target",
            "invalid_value",
            format!("the target {literal:?} disagrees with the {action} target {computed:?}"),
        ));
    }
    Ok(Some(computed))
}

/// The destructive gate, enforced once at the invoke boundary (conveyor#282).
///
/// SPEC_V2 §11.4 says a destructive action runs only behind an approval; until #282 that rule was
/// kept by three handlers remembering to ask. They can forget, and most never asked at all. This
/// function is the one place the engine applies it, so a destructive action cannot be written
/// without a decision about its gate:
///
/// * `Effect::Read` / `Effect::Write` — nothing to gate, return immediately;
/// * `Effect::Destructive` **without** a declared target — ungated, and named in the burn-down
///   constant (`crates/actions/tests/destructive_gate.rs`) rather than silently ignored; #283
///   empties that list;
/// * `Effect::Destructive` **with** a target — compute the canonical target from the input the
///   caller actually sent, read this tenant's policy for the action, and either waive or demand
///   an approved approval naming exactly that target.
///
/// The policy read is the only way an un-approved destructive call is admitted, and a missing
/// policy row is `required` (see `store::approval_policy`). A `dry_run` passes this gate too: it
/// changes nothing, but it still answers with what a real call would do, and the §11.4 rule does
/// not carve dry runs out.
pub async fn enforce_destructive_gate(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    spec: &crate::spec::ActionSpec,
    input: &Value,
) -> Result<(), ActionError> {
    if spec.effect != crate::spec::Effect::Destructive {
        return Ok(());
    }
    let Some(approval_target) = spec.approval_target else {
        // Ungated by design until #283 declares its target; the burn-down test is the ledger.
        return Ok(());
    };
    let target = (approval_target.compute)(input).map_err(|detail| {
        ActionError::invalid_input(vec![crate::spec::FieldError {
            field: "input".to_owned(),
            code: "invalid_value".to_owned(),
            detail: format!("this action declares no approval target for this input: {detail}"),
        }])
    })?;
    let waived = store::approval_policy::waives(&mut *tx, ctx.tenant, &spec.name)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = %spec.name, "read approval policy");
            ActionError::internal()
        })?;
    // A policy row may waive the approval for a person. A machine still carries out a person's
    // approval when it closes a project (conveyor#4616).
    let closure_by_machine = store::approval::is_closure_gate(spec.static_name())
        && decider_kind_tx(&mut *tx, ctx).await? != DeciderKind::Human;
    if waived && !closure_by_machine {
        return Ok(());
    }
    let approval_id =
        require_approval_tx(tx, ctx, spec.static_name(), &target, ctx.approval_id).await?;
    refuse_approver_execution_tx(tx, ctx, spec.static_name(), approval_id).await?;
    if OPS_CONTROLLED.contains(&spec.static_name()) {
        require_ops_dry_run_tx(tx, ctx, spec.static_name(), input).await?;
    }
    Ok(())
}

/// Parse the decision vocabulary. The one set the server accepts is `DecisionKind::ALL`
/// (#2181 P1/P2/P3): approve, reject, rework and delegate.
fn parse_decision(raw: &str) -> Result<DecisionKind, ActionError> {
    DecisionKind::ALL
        .into_iter()
        .find(|kind| kind.as_str() == raw)
        .ok_or_else(|| {
            invalid(
                "decision",
                "invalid_value",
                "must be approve, reject, rework or delegate",
            )
        })
}

/// The decider kind for an authenticated caller (S06 decision 8).
///
/// Only `user` (a session) and `human` (the admin CLI acting for a named member) can be a
/// person. Everything else is a machine: an unclassifiable caller is recorded as `service`, never
/// as a person.
fn decider_kind(actor_kind: &str) -> DeciderKind {
    match actor_kind {
        "user" | "human" => DeciderKind::Human,
        "agent" => DeciderKind::Agent,
        // S06d: a connector's service account is a machine identity, not a deterministic rule.
        // The old mapping hid which transport answered; `service` is the honest value.
        _ => DeciderKind::Service,
    }
}

/// Who decides: [`decider_kind`], corrected by the kind the account is registered with.
///
/// A session of an account registered as an agent or service is that agent or service, on every
/// surface. The registered kind only takes the person away; it never turns a machine caller into
/// a person.
pub(crate) async fn decider_kind_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
) -> Result<DeciderKind, ActionError> {
    // An account on the agent-operated registration decides as an agent, whatever its stored
    // kind or the caller's actor kind. With a `delegation_ref` the decision is a rule, chosen by
    // the caller before this function runs.
    if store::approval::account_id_is_agent_operated(ctx.actor_id).map_err(|error| {
        tracing::error!(%error, action = ctx.action, "read the agent-operated accounts registration");
        ActionError::internal()
    })? {
        return Ok(DeciderKind::Agent);
    }
    let kind = decider_kind(&ctx.actor_kind);
    if kind != DeciderKind::Human {
        return Ok(kind);
    }
    let account = store::approval::app_user_principal_tx(&mut *conn, ctx.actor_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ctx.action, "read the registered account kind");
            ActionError::internal()
        })?;
    Ok(
        match account.as_ref().map(|account| account.kind.as_str()) {
            Some("human") => DeciderKind::Human,
            Some("agent") => DeciderKind::Agent,
            _ => DeciderKind::Service,
        },
    )
}

/// The refusal of an act that only a person may do, under the decision writer's own code.
pub(crate) fn person_only(action: &str, why: &str) -> ActionError {
    ActionError::new(403, "human_only_gate", format!("{action:?}: {why}"))
}

/// The refusal of a close that no person decided.
pub(crate) fn closure_person_required(detail: String) -> ActionError {
    ActionError::new(403, "closure_person_required", detail)
}

/// A store failure on the decide path.
///
/// Everything is [`approval_error`]'s, with one exception: `InvalidRequirement` (a zero
/// quorum) is a *schema-shaped* refusal of the gate, so it is `422`, not the `409` that means
/// "the state moved underneath you".
fn decide_error(error: store::ApprovalStoreError, action: &str) -> ActionError {
    match error {
        store::ApprovalStoreError::Illegal(ApprovalError::InvalidRequirement) => invalid(
            "required_decisions",
            "invalid_value",
            "a gate needs at least one decision",
        ),
        other => approval_error(other, action),
    }
}

/// A project-request store failure on the clarification-apply path.
///
/// The apply runs inside `approvals.decide`'s transaction, so a malformed answer is a `422`
/// naming the field, a missing request is a `404`, and every other failure refuses the
/// decision instead of committing a gate whose answer changed nothing.
fn project_request_error(
    error: store::project_request::ProjectRequestStoreError,
    action: &str,
) -> ActionError {
    use store::project_request::ProjectRequestStoreError as RequestError;
    match error {
        RequestError::NotFound => ActionError::resource_not_found("project request"),
        RequestError::Promoted { scope, .. } => ActionError::new(
            409,
            "conflict",
            format!("the project request was already promoted to {scope}"),
        ),
        RequestError::Stale { current } => ActionError::precondition(format!(
            "{action}: the project request moved to version {current}"
        )),
        RequestError::Locked { status } => ActionError::new(
            409,
            "conflict",
            format!("the project request is {status} and cannot be edited in its current status"),
        ),
        RequestError::Illegal { from, to } => ActionError::new(
            409,
            "conflict",
            format!("cannot move the project request from {from} to {to}"),
        ),
        RequestError::NotAccepted { status, stage } => ActionError::new(
            409,
            "conflict",
            format!(
                "cannot promote the project request: expected status approved and stage \
                 accepted, got status {status} and stage {stage}"
            ),
        ),
        RequestError::DefinitionPending => ActionError::new(
            409,
            "definition_pending",
            "the project request's definition approval is pending".to_owned(),
        ),
        RequestError::DefinitionNotApproved { status } => ActionError::new(
            409,
            "definition_not_approved",
            format!("the project request's definition approval is {status}, not approved"),
        ),
        RequestError::UnknownStatus(status) => invalid(
            "status",
            "invalid_value",
            format!("{status:?} is not one of draft, approved, rejected, promoted, expired"),
        ),
        RequestError::Invalid(issues) => ActionError::invalid_input(
            issues
                .into_iter()
                .map(|issue| crate::spec::FieldError {
                    field: issue.field,
                    code: issue.code,
                    detail: issue.detail,
                })
                .collect(),
        ),
        RequestError::Project(error) => match error {
            store::project::ProjectStoreError::Parent(parent) => parent_error(parent, action),
            store::project::ProjectStoreError::NotFound => {
                ActionError::resource_not_found("project")
            }
            store::project::ProjectStoreError::Database(error) => store_error(error, action),
            other => {
                tracing::error!(%other, "clarification: project store failure");
                ActionError::internal()
            }
        },
        RequestError::Portfolio(error) => crate::portfolio::portfolio_error(error, action),
        RequestError::Deliverable(error) => match error {
            store::project_deliverable::DeliverableStoreError::Parent(parent) => {
                parent_error(parent, action)
            }
            store::project_deliverable::DeliverableStoreError::NotFound => {
                ActionError::resource_not_found("deliverable")
            }
            store::project_deliverable::DeliverableStoreError::NameConflict => ActionError::new(
                409,
                "conflict",
                "this project already has a deliverable with this name",
            ),
            store::project_deliverable::DeliverableStoreError::CapReached { limit } => invalid(
                "outputs",
                "invalid_value",
                format!("a project holds at most {limit} deliverables"),
            ),
            store::project_deliverable::DeliverableStoreError::VersionMismatch { .. } => {
                ActionError::internal()
            }
            store::project_deliverable::DeliverableStoreError::Database(error) => {
                store_error(error, action)
            }
        },
        RequestError::Approval(error) => approval_error(error, action),
        RequestError::Database(error) => store_error(error, action),
    }
}

/// Re-read the gate's read projection (the decision result carries no `created_at`).
///
/// `record_decision_tx` returns the domain value, which has no row timestamp; the output
/// document declares one. The read is BY ID — the primary key — never a windowed list: a
/// gate older than `list_approvals`' newest-200 projection was decided correctly and then
/// rolled back with `internal` because the re-read searched a page it could not be on
/// (measured 2026-12-11: 60 of 258 parentless `documents.publish` gates, #2156).
async fn reload_record(
    tx: &mut PgConnection,
    tenant: TenantId,
    approval: &Approval,
) -> Result<store::approval::ApprovalRecord, ActionError> {
    let record = store::approval::get_approval_tx(&mut *tx, tenant, approval.id)
        .await
        .map_err(|error| approval_error(error, "approvals.decide"))?;
    match record {
        Some(record) => Ok(record),
        None => {
            // A gate written in this transaction is visible to this transaction; not finding
            // it means the projection and the write disagree, which is a bug, not a 404.
            tracing::error!(
                approval = %approval.id,
                "the decided gate is absent from its own read projection"
            );
            Err(ActionError::internal())
        }
    }
}

/// Append the terminal `approval.*` event in the decision's transaction (CONTRACT §7).
///
/// The topic is the approval's own aggregate topic (S06 §5.6); the payload carries the run so
/// a `run:{id}` subscriber can correlate without a second read.
async fn emit_terminal(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    approval: &Approval,
    event_type: &'static str,
) -> Result<(), ActionError> {
    let payload = serde_json::json!({
        "approval_id": approval.id,
        "run_id": approval.run_id,
        "actor": ctx.actor_id,
    });
    events::append_raw_event(
        conn,
        ctx,
        &RawEvent {
            topic: format!("approval:{}", approval.id),
            board_id: None,
            aggregate_type: "approval",
            aggregate_id: approval.id,
            event_type,
            payload,
            data: Value::Null,
            prev_data: Value::Null,
        },
    )
    .await
}

/// Move the run behind a decided gate, tolerating a run that is no longer waiting.
///
/// `Ok(false)` means a concurrent `runs.cancel` (or `run.reap`/`approval.expire`) settled the
/// run first. The gate's own decision is still valid and must not be rolled back because the
/// run moved — the two are separate aggregates and the gate's record is the approver's, not
/// the run's.
///
/// A gate may also name a run that still waits in the queue. Approving it starts that run, so the
/// capabilities the run names are active here too; while one is not, the decision is recorded and
/// the run stays queued.
async fn settle_run(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    run_id: Uuid,
    to: RunStatus,
) -> Result<bool, ActionError> {
    if to == RunStatus::Running {
        match store::run::ensure_queued_run_may_start_tx(&mut *conn, tenant, run_id).await {
            // `false` is the usual case: the run waits for this gate and continues.
            Ok(_) => {}
            Err(store::RunStoreError::CapabilityNotActive { .. }) => return Ok(false),
            Err(error) => {
                tracing::error!(%error, "check the queued run behind a decided gate");
                return Err(ActionError::internal());
            }
        }
    }
    match store::run::transition_run_tx(conn, tenant, run_id, to).await {
        Ok(_) => Ok(true),
        Err(
            store::RunStoreError::Illegal(_)
            | store::RunStoreError::RunAbandoned
            | store::RunStoreError::NotFound,
        ) => Ok(false),
        Err(error) => {
            tracing::error!(%error, "resolve the run behind a decided gate");
            Err(ActionError::internal())
        }
    }
}

/// A rejection withdraws the run: the gate was its only blocker and the domain has no
/// `waiting_approval → failed` edge, so the run is cancelled and announced on its own topic.
///
/// An ask-linked run also gets its terminal failure answer (`approval.rejected`) in this same
/// transaction; the write-back is keyed on the run id, so a notice written while parked remains
/// and a duplicate decision can never add a second answer. A write-back failure rolls the
/// rejection back rather than leaving a cancelled run with no answer.
async fn cancel_run_for_rejection(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    run_id: Uuid,
    approval_id: Uuid,
) -> Result<(), ActionError> {
    if settle_run(conn, ctx.tenant, run_id, RunStatus::Cancelled).await? {
        emit_run_event(
            conn,
            ctx,
            run_id,
            "run.cancelled",
            serde_json::json!({ "run_id": run_id, "reason": "approval rejected" }),
        )
        .await?;
        crate::executor::write_back_ask_failure_tx(
            conn,
            ctx.tenant,
            run_id,
            "approval.rejected",
            &format!("approval {approval_id} was rejected"),
        )
        .await
        .map_err(|failure| {
            tracing::error!(
                run = %run_id,
                approval = %approval_id,
                error = %failure.detail,
                retryable = failure.retryable,
                "write back the rejected-approval failure answer"
            );
            ActionError::internal()
        })?;
    }
    Ok(())
}

/// `run.cancelled` on the run's own aggregate topic (CONTRACT §7).
async fn emit_run_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    run_id: Uuid,
    event_type: &'static str,
    payload: Value,
) -> Result<(), ActionError> {
    events::append_raw_event(
        conn,
        ctx,
        &RawEvent {
            topic: format!("run:{run_id}"),
            board_id: None,
            aggregate_type: "run",
            aggregate_id: run_id,
            event_type,
            payload,
            data: Value::Null,
            prev_data: Value::Null,
        },
    )
    .await?;
    // D78 / conveyor#1259 P2: the tenant-wide presence pointer commits with the run event.
    super::presence::publish_from_event_tx(conn, ctx.tenant, run_id, event_type).await
}

/// Map one stored gate onto the wire document.
pub fn approval_out(record: &store::approval::ApprovalRecord) -> ApprovalOut {
    let approval = &record.approval;
    ApprovalOut {
        id: approval.id.to_string(),
        run_id: approval.run_id.map(|id| id.to_string()),
        card_id: approval.card_id.map(|id| id.to_string()),
        project_id: approval.project_id.map(|id| id.to_string()),
        eval_id: record.eval_id.map(|id| id.to_string()),
        gate: approval.gate.clone(),
        kind: approval.kind.clone(),
        status: approval.status.as_str().to_owned(),
        target: record
            .meta
            .get("target")
            .and_then(Value::as_str)
            .map(str::to_owned),
        description: record
            .meta
            .get("description")
            .and_then(Value::as_str)
            .map(str::to_owned),
        proposed_answer: record
            .meta
            .get("proposed_answer")
            .and_then(Value::as_str)
            .map(str::to_owned),
        // The store's writer reads `meta->>'requires_answer' = 'true'` (text), so the projection
        // accepts the string form too: a screen and the writer must never disagree about whether
        // the gate needs an answer, or the screen invites a decision the writer refuses.
        requires_answer: record
            .meta
            .get("requires_answer")
            .is_some_and(|value| value.as_bool() == Some(true) || value.as_str() == Some("true")),
        allowed_decisions: record.meta.get("allowed_decisions").cloned(),
        proposed_input: record.meta.get("proposed_input").cloned(),
        evidence: record
            .meta
            .get("evidence")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        requested_by: record.requested_by.map(|id| id.to_string()),
        requested_by_label: record.requested_by_label.clone(),
        required_decisions: approval.required_decisions,
        approvals: approval.approvals,
        expires_at: approval.expires_at,
        version: i64::try_from(approval.version.get()).unwrap_or(i64::MAX),
        created_at: record.created_at,
        decisions: Vec::new(),
    }
}

/// Read every decision for a page of gates, grouped by gate id.
///
/// One query for the whole page: the cockpit and the run detail both render the history, and a
/// per-gate read would be N+1 on every list.
pub(crate) async fn decisions_by_approval(
    conn: &mut PgConnection,
    tenant: TenantId,
    approvals: &[store::approval::ApprovalRecord],
) -> Result<std::collections::HashMap<Uuid, Vec<ApprovalDecisionOut>>, ActionError> {
    let ids: Vec<Uuid> = approvals.iter().map(|row| row.approval.id).collect();
    let decisions = store::approval::list_decisions_for_approvals_tx(&mut *conn, tenant, &ids)
        .await
        .map_err(|error| approval_error(error, "approvals.list"))?;
    let mut grouped: std::collections::HashMap<Uuid, Vec<ApprovalDecisionOut>> =
        std::collections::HashMap::new();
    for decision in decisions {
        // Display name, else a recorded email, else the principal id: an agent-kind machine
        // principal has no email, and a fabricated address would be a claim the row lacks.
        let approver = decision.approver_label();
        grouped
            .entry(decision.approval_id)
            .or_default()
            .push(ApprovalDecisionOut {
                approver_id: decision.approver_id.to_string(),
                approver,
                decision: decision.decision,
                note: decision.note,
                decided_by_kind: decision.decided_by_kind,
                via: decision.via,
                decided_at: decision.decided_at,
            });
    }
    Ok(grouped)
}

/// The publication gate a derived artefact passes (T16, SPEC_V2 §5.6 "Gates").
///
/// A gate over one released version, not over a run: the target is the row id the approval must
/// name, the gate name is the publishing action's own name, and the approval must carry **at
/// least one decision that counts** (`store::approval::counts_as_authorised_tx`): a person's, or
/// an agent's under the tenant's setting that gives this gate to an agent role. Any other agent,
/// rule or triage decision is recorded evidence. The gate is always `required`: a policy row may
/// name who decides it, a person or an agent role, never a waiver. The requester-cannot-decide
/// rule is enforced by the store's one decision writer, so this function never re-checks it.
pub async fn require_human_gate_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    gate: &'static str,
    target: Uuid,
) -> Result<Option<Uuid>, ActionError> {
    let waived = store::approval_policy::waives(&mut *tx, ctx.tenant, gate)
        .await
        .map_err(|error| {
            tracing::error!(%error, gate, "read the tenant's publication policy");
            ActionError::internal()
        })?;
    if waived {
        return Ok(None);
    }
    let Some(id) = ctx.approval_id else {
        return Err(ActionError::new(
            403,
            "approval_required",
            format!(
                "{gate} on a derived artefact needs an approved approval for {target} named in `approval_id`"
            ),
        ));
    };
    let record = store::approval::get_approval_tx(&mut *tx, ctx.tenant, id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the publication approval");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                403,
                "approval_not_found",
                format!("no approval {id} in this tenant"),
            )
        })?;
    if record.approval.status != ApprovalStatus::Approved {
        return Err(ActionError::new(
            403,
            "approval_not_approved",
            format!(
                "approval {id} is {}; only an approved gate releases the artefact",
                record.approval.status
            ),
        ));
    }
    if record.approval.gate != gate {
        return Err(ActionError::new(
            403,
            "approval_wrong_action",
            format!(
                "approval {id} was opened for {:?}, not {gate}",
                record.approval.gate
            ),
        ));
    }
    let meta = store::approval::approval_meta_tx(&mut *tx, ctx.tenant, id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the publication approval's target");
            ActionError::internal()
        })?
        .unwrap_or(Value::Null);
    let approved_target = meta
        .get("target")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if approved_target != target.to_string() {
        return Err(ActionError::new(
            403,
            "approval_wrong_target",
            format!("approval {id} authorises {approved_target:?}, not {target}"),
        ));
    }
    let decisions = store::approval::list_decisions_for_approvals_tx(&mut *tx, ctx.tenant, &[id])
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the publication approval's decisions");
            ActionError::internal()
        })?;
    // The account decides too: a decision stored before its account was registered as an agent does
    // not count (conveyor#4616).
    let mut authorised = false;
    for decision in decisions
        .iter()
        .filter(|decision| decision.decision == "approve")
    {
        authorised = authorised
            || store::approval::counts_as_authorised_tx(
                &mut *tx,
                ctx.tenant,
                gate,
                decision.approver_id,
                &decision.decided_by_kind,
                decision.via.as_ref(),
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the publication approver's account");
                ActionError::internal()
            })?;
    }
    if !authorised {
        return Err(human_decision_required(format!(
            "approval {id} carries no human approval decision; a gate on a derived artefact is a person's act"
        )));
    }
    require_standing_decisions_tx(&mut *tx, ctx.tenant, gate, id).await?;
    Ok(Some(id))
}

// ── the gate vocabulary (P8) ────────────────────────────────────────────────────────────

/// The global approval-gate vocabulary: every gate any tenant uses, its SAFe value boundary and
/// how many approving decisions it requires. Read-only reference data; an unknown gate is
/// auto-registered as boundary `other` by the database trigger at insert time.
#[crate::action(
    name = "gate_kinds.list",
    version = 1,
    kind = "internal",
    scopes = ["approvals:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gate_kinds_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: EmptyIn,
) -> Result<Page<GateKindOut>, ActionError> {
    let records = store::approval::list_gate_kinds_tx(&mut *tx)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    Ok(Page {
        items: records
            .iter()
            .map(|record| GateKindOut {
                key: record.key.clone(),
                boundary: record.boundary.clone(),
                required_decisions: record.required_decisions,
                description: record.description.clone(),
            })
            .collect(),
        next_cursor: None,
    })
}
