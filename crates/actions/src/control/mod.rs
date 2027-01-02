#![forbid(unsafe_code)]
//! The control plane's action surface: claims, runs, approvals, andon, messages, notifications
//! and channels (S06).
//!
//! Every action is one `#[action]` declaration in [`cards`], [`runs`], [`approvals`],
//! [`andon`], [`messages`] or [`channels`]; the registry, the OpenAPI operation, the MCP tool
//! and the invocation route are projections of it (S04 §5.1). Nothing here speaks SQL
//! directly — the queries live in `crates/store` (CONTRACT §1) — and every id is resolved in
//! the caller's tenant before a write, because a single-column FK does not enforce tenancy
//! (CONTRACT §2).
//!
//! **Wave A ships the skeleton.** The six family files declare no actions yet; wave B fills
//! them against the store primitives (`renew_card_tx`, `sweep_expired_leases_tx`,
//! `fail_run_tx`, `list_runs_tx`, `live_run_for_card_tx`, `reap_dead_runs_tx`, `open_gate_tx`,
//! `void_pending_for_run_tx`, `list_approvals_tx`, `gauge_snapshot`) and the documents in
//! [`views`]. The mappers below are the one place a store failure becomes an RFC 9457
//! problem, so every family refuses the same way.

use std::str::FromStr;

use conveyor_domain::{RunError, Version};
use conveyor_store as store;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;

pub mod andon;
pub mod approvals;
pub mod cards;
pub mod channels;
// conveyor#2671: `runs.context_get` — the recorded compiled-context manifest.
pub mod context;
pub mod messages;
// #282: the tenant's decision about how one destructive action is gated.
pub mod policies;
// conveyor#1259 P2 (D78): the tenant's live-run presence read and its stream pointer.
pub mod presence;
pub mod run_create;
// conveyor#2359 P4: the tenant's per-step fail-closed gate.
pub mod run_gate;
pub mod runs;
pub mod views;

pub use views::*;

/// A store failure: a unique violation is `409`, everything else a scrubbed `500`.
pub fn store_error(error: sqlx::Error, action: &str) -> ActionError {
    if let Some(database) = error.as_database_error()
        && database.is_unique_violation()
    {
        return ActionError::new(
            409,
            "conflict",
            format!("{action:?} would create a duplicate row in this tenant"),
        );
    }
    tracing::error!(%error, action, "store failure");
    ActionError::internal()
}

/// A parent id that did not resolve in this tenant is a `404`, never an FK violation.
pub fn parent_error(error: store::ParentError, _action: &str) -> ActionError {
    match error {
        store::ParentError::NotFound { .. } => ActionError::resource_not_found("such parent"),
        store::ParentError::Database(error) => store_error(error, _action),
    }
}

/// [`store_error`] for the card queries the claim actions use.
pub fn card_error(error: store::CardStoreError, action: &str) -> ActionError {
    match error {
        store::CardStoreError::Database(error) => store_error(error, action),
        store::CardStoreError::Parent(parent) => parent_error(parent, action),
        store::CardStoreError::ListNotFound => ActionError::resource_not_found("such list"),
        store::CardStoreError::ParentCardOnAnotherBoard => invalid(
            "parent_card_id",
            "invalid_value",
            "the parent card is on another board",
        ),
        feature @ store::CardStoreError::Feature(_) => {
            crate::board::cards::card_store_error(feature, action)
        }
    }
}

/// Record who started a run that a process, a workflow or the GTM engine just made: the account
/// that called, and never the account a service acts for (conveyor#4717).
pub(crate) async fn record_starter_tx(
    tx: &mut sqlx::PgConnection,
    ctx: &HandlerCtx,
    run_id: uuid::Uuid,
    action: &str,
) -> Result<(), ActionError> {
    let account = (ctx.actor_kind != "service" && !ctx.actor_id.is_nil()).then_some(ctx.actor_id);
    store::run::record_run_starter_tx(&mut *tx, ctx.tenant, run_id, account)
        .await
        .map_err(|error| run_error(error, action))
}

/// [`store_error`] for the run queries.
///
/// A transition the domain refuses is a `409`: the state moved underneath the caller, and
/// CONTRACT §3 asks for the current state in the problem body rather than a precondition
/// failure (a run's lifecycle is not version-addressed by the client).
pub fn run_error(error: store::RunStoreError, action: &str) -> ActionError {
    match error {
        store::RunStoreError::NotFound => ActionError::resource_not_found("such run"),
        store::RunStoreError::LiveRunExists => ActionError::new(
            409,
            "conflict",
            format!("{action:?}: the card already has a live run"),
        ),
        store::RunStoreError::RepeatExhausted {
            failures,
            window_secs,
        } => ActionError::new(
            409,
            "run_repeat_exhausted",
            format!(
                "{action}: the card already has {failures} terminal failed runs of this process \
                 in the last {window_secs}s; a repeat is refused until the window closes or a \
                 different process is named"
            ),
        ),
        store::RunStoreError::Illegal(illegal) => run_illegal(illegal),
        // MECH.3.2: an abandoned run is terminal and refuses every later transition with its own
        // stable refusal code.
        store::RunStoreError::RunAbandoned => ActionError::new(
            409,
            "run_abandoned",
            format!("{action}: the run was abandoned and refuses later transitions"),
        ),
        store::RunStoreError::UnknownStatus(raw) => {
            tracing::error!(status = %raw, "a stored run.status is outside the six the domain knows");
            ActionError::internal()
        }
        store::RunStoreError::ParentNotLive => ActionError::new(
            409,
            "run.parent_not_live",
            "the parent run is not live; a child may only start under a live parent",
        ),
        store::RunStoreError::ChildCardMismatch => invalid(
            "card_id",
            "invalid_value",
            "a child run must be on its parent's card",
        ),
        store::RunStoreError::DepthExceeded => ActionError::new(
            422,
            "run.depth_exceeded",
            "the run tree is at most 3 levels deep",
        ),
        store::RunStoreError::ChildWithoutStep => invalid(
            "step_id",
            "required",
            "a child run must name the step that started it",
        ),
        store::RunStoreError::ChildStepAmbiguous => invalid(
            "workflow_step_id",
            "invalid_value",
            "a child names either step_id (a process parent) or workflow_step_id (a workflow \
             parent), not both",
        ),
        store::RunStoreError::StepNotFound => ActionError::resource_not_found("such step"),
        store::RunStoreError::LiveChildExists => ActionError::new(
            409,
            "run.child_already_live",
            "this parent step already has a live child run",
        ),
        store::RunStoreError::ChildAttemptExists => ActionError::new(
            409,
            "run.child_attempt_exists",
            "this parent step already has a run at that attempt",
        ),
        store::RunStoreError::JobBindingStale {
            binding_hash,
            requested_hash,
        } => ActionError::new(
            409,
            "job_binding_stale",
            format!(
                "the binding pins release {binding_hash} but the run requested {requested_hash}; \
                 publish a new release and bind it"
            ),
        ),
        store::RunStoreError::ReleaseWithoutBinding => invalid(
            "release_hash",
            "binding_required",
            "a run that names a release must name the job binding that pins it",
        ),
        // v1-w1a-5 (SPEC_V2 §4.4): job work cannot exist without the binding and release pin
        // it executes under.
        store::RunStoreError::BindingRequired => invalid(
            "job_binding_id",
            "binding_required",
            "a job run must name the job binding (and its pinned release) it executes under",
        ),
        // v1-p5-5 (SPEC_V2 §5.1): the card is the work package a job run executes.
        store::RunStoreError::CardRequired => invalid(
            "card_id",
            "card_required",
            "a job run must name the card whose work package it executes",
        ),
        store::RunStoreError::UnknownKind(raw) => {
            tracing::error!(kind = %raw, "a stored run.kind is outside the four the store knows");
            ActionError::internal()
        }
        store::RunStoreError::CapabilityNotActive { id, status } => ActionError::new(
            409,
            "capability_not_ready",
            format!(
                "{action}: capability {id} is {status}, not active; publish it before work starts \
                 on it"
            ),
        ),
        store::RunStoreError::ExecutorMismatch => ActionError::new(
            409,
            "executor_mismatch",
            "the run already executes under a different capability or agent than its binding names",
        ),
        store::RunStoreError::BindingNotFound => ActionError::resource_not_found("such binding"),
        // T16: a retired/draft binding or a stale pin is the caller's refusal, not an internal
        // failure — the same `409 job_binding_stale` the organisation family answers.
        store::RunStoreError::Organisation(error)
            if matches!(
                error.as_ref(),
                conveyor_store::organisation::OrganisationStoreError::StaleRelease { .. }
            ) =>
        {
            let conveyor_store::organisation::OrganisationStoreError::StaleRelease {
                binding_hash,
                requested_hash,
            } = *error
            else {
                unreachable!("guarded by the match arm above")
            };
            ActionError::new(
                409,
                "job_binding_stale",
                format!(
                    "the binding pins release {binding_hash} but the run requested {requested_hash}; \
                     publish a new release and bind it"
                ),
            )
        }
        // #3356 P4: applying a withdrawn (or pin-conflicting) release through a binding is the
        // named refusal, not an internal failure.
        store::RunStoreError::Organisation(error)
            if matches!(
                error.as_ref(),
                conveyor_store::organisation::OrganisationStoreError::ReleaseWithdrawn { .. }
                    | conveyor_store::organisation::OrganisationStoreError::PinConflict { .. }
            ) =>
        {
            match *error {
                conveyor_store::organisation::OrganisationStoreError::ReleaseWithdrawn { id } => {
                    ActionError::new(
                        409,
                        "release_withdrawn",
                        format!(
                            "release_withdrawn: release {id} is withdrawn; it cannot be applied"
                        ),
                    )
                }
                conveyor_store::organisation::OrganisationStoreError::PinConflict {
                    release_id,
                    conflicts,
                } => {
                    let detail = match release_id {
                        Some(id) => {
                            format!("release_pin_conflict: release {id} has conflicting pins")
                        }
                        None => "release_pin_conflict: the release pins conflict".to_owned(),
                    };
                    let errors = conflicts
                        .into_iter()
                        .map(|conflict| FieldError {
                            field: conflict.pin,
                            code: conflict.kind,
                            detail: conflict.detail,
                        })
                        .collect();
                    ActionError::new(409, "release_pin_conflict", detail).with_errors(errors)
                }
                _ => unreachable!("guarded by the match arm above"),
            }
        }
        store::RunStoreError::Organisation(error) => {
            tracing::error!(%error, action, "the organisation spine refused the run's binding");
            ActionError::internal()
        }
        store::RunStoreError::Parent(parent) => parent_error(parent, action),
        // The run's own bookkeeping (its step skip / descendant sweep) refused. The action layer
        // never names this directly, so it is an internal failure, not a caller's mistake.
        store::RunStoreError::Process(error) => {
            tracing::error!(%error, action, "the run's step bookkeeping failed");
            ActionError::internal()
        }
        // S21 step 6: the terminal attempt row could not be written; the whole transition rolls
        // back with it (one transaction), so this is a database failure, not a business refusal.
        store::RunStoreError::Memory(error) => {
            tracing::error!(%error, action, "the run's terminal memory row failed");
            ActionError::internal()
        }
        store::RunStoreError::Database(error) => store_error(error, action),
    }
}

/// A refused run transition (`409`, CONTRACT §3).
pub fn run_illegal(error: RunError) -> ActionError {
    ActionError::new(409, "conflict", error.to_string())
}

/// Refuse a process step or workflow node that names the project closure gate. Neither can open
/// it (`ApprovalStoreError::ClosureGateReserved`), so its run could only fail there.
pub(crate) fn refuse_closure_gate_kind(
    gate_kind: Option<&str>,
    action: &str,
) -> Result<(), ActionError> {
    match gate_kind.map(str::trim) {
        Some(gate) if gate == store::approval::PROJECT_CLOSURE_GATE => Err(approval_error(
            store::ApprovalStoreError::ClosureGateReserved {
                gate: gate.to_owned(),
            },
            action,
        )),
        _ => Ok(()),
    }
}

/// [`store_error`] for the approval queries.
///
/// Both unique violations are `409`: `uq_appr_pending` (a second pending gate for one
/// `(run, gate)`) and `(approval_id, approver_id)` (one person deciding twice — the guarantee
/// dual control rests on).
pub fn approval_error(error: store::ApprovalStoreError, action: &str) -> ActionError {
    match error {
        store::ApprovalStoreError::Conflict => ActionError::new(
            409,
            "conflict",
            format!("{action:?}: a pending approval already exists for this (run, gate)"),
        ),
        store::ApprovalStoreError::AlreadyDecided => ActionError::new(
            409,
            "conflict",
            format!("{action:?}: this approver already decided this approval"),
        ),
        store::ApprovalStoreError::NotFound => ActionError::resource_not_found("such approval"),
        store::ApprovalStoreError::Illegal(illegal) => {
            ActionError::new(409, "conflict", illegal.to_string())
        }
        // A gate that requires an answer refuses an empty one as a typed input error: the caller
        // can fix it by sending the answer, unlike a state conflict.
        store::ApprovalStoreError::AnswerMissing => invalid(
            "note",
            "missing",
            "this gate requires an answer; a decision with no note answers nothing",
        ),
        store::ApprovalStoreError::Vocabulary { what, value } => {
            tracing::error!(what, value = %value, "a stored approval value is outside the domain");
            ActionError::internal()
        }
        store::ApprovalStoreError::Parent(parent) => parent_error(parent, action),
        store::ApprovalStoreError::Run(error) => run_error(error, action),
        store::ApprovalStoreError::HumanOnlyGate { gate } => ActionError::new(
            403,
            "human_only_gate",
            format!("{action:?}: gate {gate:?} must be decided by a human, not a machine"),
        ),
        error @ store::ApprovalStoreError::NoMakerRecorded { .. } => {
            ActionError::new(403, "human_only_gate", format!("{action:?}: {error}"))
        }
        error @ store::ApprovalStoreError::ClosureGateReserved { .. } => {
            ActionError::new(422, "closure_gate_internal", format!("{action:?}: {error}"))
        }
        store::ApprovalStoreError::ExecutorGateHumanOnly => ActionError::new(
            403,
            "executor_gate_requires_human",
            format!("{action:?}: an executor gate must be decided by a person"),
        ),
        store::ApprovalStoreError::EvalScopeRequired => ActionError::new(
            403,
            "eval_signoff_scope_required",
            format!(
                "{action:?}: deciding an eval sign-off requires the evals:approve scope, \
                 not approvals:write alone"
            ),
        ),
        store::ApprovalStoreError::ImplementerCannotDecide => ActionError::new(
            403,
            "implementer_cannot_decide",
            format!(
                "{action:?}: the implementing principal of a development project, or the \
                 recorded maker of the work, cannot decide the gate that judges its own work \
                 (SPEC_V2 §5.4); the gate stays pending for a different principal"
            ),
        ),
        error @ store::ApprovalStoreError::ChecksNotProven { .. } => ActionError::new(
            409,
            "development_checks_not_proven",
            format!("{action:?}: {error}; a person can decide it"),
        ),
        store::ApprovalStoreError::GateDeciderIsStarter => ActionError::new(
            403,
            "gate_decider_is_starter",
            format!(
                "{action:?}: the person who started the run cannot decide a delivery gate \
                 opened on that run; the gate stays pending for a different principal"
            ),
        ),
        store::ApprovalStoreError::CardDoneLayaNotAccepted { outcome } => {
            let code = if outcome == "refused" {
                "card_done_laya_refused"
            } else {
                "card_done_laya_not_accepted"
            };
            ActionError::new(
                422,
                code,
                format!(
                    "{action:?}: the work package's laya gate has not accepted this close \
                     (outcome {outcome}); a human approval cannot override a laya refusal"
                ),
            )
        }
        store::ApprovalStoreError::CardDoneReviewerRequired => ActionError::new(
            422,
            "card_done_reviewer_missing",
            format!(
                "{action:?}: a work package card_done gate needs at least one independent \
                 reviewer agent's approve decision before a human can close it"
            ),
        ),
        store::ApprovalStoreError::CardDoneReviewerNotIndependent => ActionError::new(
            403,
            "card_done_reviewer_not_independent",
            format!(
                "{action:?}: only an independent reviewer agent (not the requester, builder, \
                 PM, developer or QA) may record a card_done recommendation"
            ),
        ),
        store::ApprovalStoreError::CardDoneBuilderCannotDecide => ActionError::new(
            403,
            "card_done_builder_cannot_decide",
            format!(
                "{action:?}: the card's builder (its assignee or creator) cannot decide its \
                 card_done gate"
            ),
        ),
        store::ApprovalStoreError::CardDoneHumanRequired => ActionError::new(
            403,
            "card_done_human_required",
            format!("{action:?}: a card_done gate must be decided by a human principal"),
        ),
        store::ApprovalStoreError::CardDoneRoleExcluded => ActionError::new(
            403,
            "card_done_role_excluded",
            format!(
                "{action:?}: a human holding an excluded work-package role (PM, developer, QA, \
                 …) cannot decide a card_done gate"
            ),
        ),
        store::ApprovalStoreError::WorkPackageGateMeetingUnsupported => ActionError::new(
            422,
            "work_package_card_done_gate",
            format!(
                "{action:?}: a work-package card_done gate is decided through its close chain \
                 (laya, reviewer agent, human), not a meeting"
            ),
        ),
        store::ApprovalStoreError::DevelopmentGateMeetingUnsupported => ActionError::new(
            422,
            "development_gate_meeting_unsupported",
            format!(
                "{action:?}: a development gate is decided through approvals.decide, not a meeting"
            ),
        ),
        store::ApprovalStoreError::CoachAskMeetingUnsupported => ActionError::new(
            422,
            "coach_ask_meeting_unsupported",
            format!(
                "{action:?}: a coach question is answered through approvals.decide, not a meeting"
            ),
        ),
        store::ApprovalStoreError::Database(error) => store_error(error, action),
    }
}

/// [`store_error`] for the andon writes.
pub fn andon_error(error: store::AndonStoreError, action: &str) -> ActionError {
    match error {
        store::AndonStoreError::Parent(parent) => parent_error(parent, action),
        // The model's `(kind, id)` invariant, checked by the store; the actions also check it
        // before the write so a bad scope names the field (issue #1258 P2).
        store::AndonStoreError::Scope(detail) => invalid("scope", "invalid_value", detail),
        store::AndonStoreError::Database(error) => store_error(error, action),
    }
}

/// A 422 on one field.
pub fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// The `ETag` of a row whose `version` column was read as `i64`.
pub fn etag_of(raw: i64) -> String {
    let version = Version::new(u64::try_from(raw).unwrap_or(1)).unwrap_or(Version::INITIAL);
    version.etag()
}

/// The precondition a claim requires (CONTRACT §3): `cards.claim` replaces the card's claim
/// state, so it needs `If-Match`; absence is a `412`, never a blind claim.
pub fn require_precondition_with(
    ctx: &HandlerCtx,
    action: &str,
    current: serde_json::Value,
) -> Result<Version, ActionError> {
    match ctx.version {
        // A version is a positive integer. Coercing `0` or a negative value to `1` would let
        // `If-Match: "-1"` satisfy the precondition on every row still at version 1 — a bogus
        // precondition would GRANT a write instead of refusing it. A malformed value is the
        // same refusal as a missing one: `412` with the current representation.
        Some(raw) if raw > 0 => Ok(Version::new(raw as u64).unwrap_or(Version::INITIAL)),
        Some(raw) => Err(ActionError::precondition_with(
            current,
            format!("{action}: If-Match must be a positive version number, got {raw}"),
        )),
        // An opaque ETag was received where the row has a version: unusable, not absent.
        None if ctx.if_match.is_some() => Err(ActionError::precondition_with(
            current,
            format!(
                "{action}: a version was received but cannot be used: it must be a positive \
                 version number, not an opaque ETag"
            ),
        )),
        None => Err(ActionError::precondition_with(
            current,
            format!("{action} replaces an existing row: If-Match (or `_version`) is required"),
        )),
    }
}

/// Parse a run status from the wire (`runs.list`'s filter).
pub fn parse_run_status(raw: &str) -> Result<conveyor_domain::RunStatus, ActionError> {
    conveyor_domain::RunStatus::from_str(raw).map_err(|_| {
        invalid(
            "status",
            "invalid_value",
            "must be queued, running, waiting_approval, succeeded, failed or cancelled",
        )
    })
}
