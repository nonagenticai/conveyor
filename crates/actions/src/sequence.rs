#![forbid(unsafe_code)]
//! WP-M4 (C2 demand generation) — local newsletter/nurture sequence action family.
//!
//! Seven actions over the existing capture, lead, email, suppression and action-invocation
//! primitives; no second scheduler, queue, conversation store or email transport:
//!
//! * `sequence.create` / `sequence.get` / `sequence.list` — a sequence with its status and cap
//!   settings (`max_steps`, `max_sends_per_enrollment`, `max_sends_per_day`,
//!   `min_hours_between_steps`); `sequence.get` returns the sequence with its ordered steps.
//! * `sequence.add_step` — one ordered step: an `email` step naming an active governed
//!   `email_template` document key, or an `action` step naming an existing registered action and
//!   its JSON input. The step cap (`max_steps`) and the position uniqueness are enforced; a
//!   `sequence.*` action is refused as a step (no recursion).
//! * `sequence.enroll` — enrolls a lead card (from a `lead` row or a `lead`/`crm_lead` card) into
//!   an active sequence. A lead without recorded consent is refused `422 lead_consent_required`
//!   and writes no enrollment row; the email address is normalised and required. Consent and
//!   address are the card's, by `store::lead_handover::lead_contact_tx`.
//! * `sequence.run_step` — executes the next pending step for an enrollment. Every outbound
//!   step re-checks the lead's live consent, checks `email_suppression` server-side, enforces
//!   the sequence caps (`max_sends_per_enrollment`, `max_sends_per_day`,
//!   `min_hours_between_steps`, the step's `delay_hours`) and then dispatches the step through
//!   the existing action invocation seam: an `email` step dispatches `email.send` (which owns
//!   sender configuration, alignment, transport and usage metering), an `action` step dispatches
//!   its named registered action; both nested calls run one depth deeper through
//!   `invoke_with_build`. A refused step records its named outcome (`outcome = 'refused'`) in
//!   `demand_sequence_step_execution` before returning the typed refusal; a succeeded step
//!   records the execution row with the nested `action_invocation` (and `email_send`) id and
//!   advances the enrollment. The action invocation ledger records and names every refusal.
//! * `sequence.status` — draft -> active/paused/archived, active -> paused/archived, paused ->
//!   active/archived; archived is terminal.
//!
//! Every id is resolved in the caller's tenant before a write; a refused enrollment or step
//! leaves no enrollment/success row behind.

use chrono::{DateTime, Duration, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, Authority, HandlerCtx, InvokeOutcome, InvokeRequest};
use crate::lead::normalize_address;
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

/// The default maximum number of steps in a sequence.
pub const DEFAULT_MAX_STEPS: i32 = 10;
/// The ceiling on `max_steps` (matches the migration CHECK).
pub const MAX_STEPS_CEILING: i32 = 50;
/// The default per-enrollment executed-step cap.
pub const DEFAULT_MAX_SENDS_PER_ENROLLMENT: i32 = 3;
/// The ceiling on `max_sends_per_enrollment` (matches the migration CHECK).
pub const MAX_SENDS_PER_ENROLLMENT_CEILING: i32 = 50;
/// The default rolling-24-hour per-sequence executed-step cap.
pub const DEFAULT_MAX_SENDS_PER_DAY: i32 = 100;
/// The ceiling on `max_sends_per_day` (matches the migration CHECK).
pub const MAX_SENDS_PER_DAY_CEILING: i32 = 100_000;
/// The ceiling on `min_hours_between_steps` and a step's `delay_hours`.
pub const MAX_HOURS: i32 = 8760;
/// The maximum length of a sequence name.
pub const MAX_NAME_LEN: usize = 200;
/// The maximum length of an email template reference.
pub const MAX_TEMPLATE_REF_LEN: usize = 200;
/// The maximum length of an action name.
pub const MAX_ACTION_NAME_LEN: usize = 128;
/// The maximum serialized size of a step input object.
pub const MAX_STEP_INPUT_BYTES: usize = 64 * 1024;
/// The rolling window the daily cap counts, in hours.
pub const DAILY_CAP_WINDOW_HOURS: i32 = 24;

/// `sequence.create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SequenceCreateIn {
    /// The sequence name.
    pub name: String,
    /// The initial status: `draft` (default), `active` or `paused`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The cap on the number of steps; default 10, maximum 50.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_steps: Option<i32>,
    /// The cap on executed steps per enrollment; default 3, maximum 50.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_sends_per_enrollment: Option<i32>,
    /// The cap on executed steps per sequence per rolling 24 hours; default 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_sends_per_day: Option<i32>,
    /// The minimum hours between two steps of one enrollment; default 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_hours_between_steps: Option<i32>,
}

/// One sequence row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SequenceOut {
    /// The sequence id.
    pub id: Uuid,
    /// The sequence name.
    pub name: String,
    /// `draft | active | paused | archived`.
    pub status: String,
    /// The cap on the number of steps.
    pub max_steps: i32,
    /// The cap on executed steps per enrollment.
    pub max_sends_per_enrollment: i32,
    /// The cap on executed steps per sequence per rolling 24 hours.
    pub max_sends_per_day: i32,
    /// The minimum hours between two steps of one enrollment.
    pub min_hours_between_steps: i32,
    /// The row version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last write instant.
    pub updated_at: DateTime<Utc>,
}

/// `sequence.get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SequenceGetIn {
    /// The sequence id.
    pub sequence_id: Uuid,
}

/// `sequence.list` input: the shared pagination envelope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SequenceListIn {
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `sequence.status` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SequenceStatusIn {
    /// The sequence id.
    pub sequence_id: Uuid,
    /// The target status: `active`, `paused`, `archived` (or the current status as a no-op).
    pub status: String,
}

/// One ordered sequence step.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SequenceStepOut {
    /// The step id.
    pub id: Uuid,
    /// The owning sequence.
    pub sequence_id: Uuid,
    /// Step order within the sequence.
    pub position: i32,
    /// Delay in hours after the previous step (or enrollment for the first step).
    pub delay_hours: i32,
    /// `email | action`.
    pub step_kind: String,
    /// The email template key for an `email` step.
    pub email_template_ref: Option<String>,
    /// The registered action name for an `action` step.
    pub action_name: Option<String>,
    /// The action input for an `action` step.
    pub step_input: Value,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// `sequence.get` output: the sequence and its ordered steps.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SequenceDetailOut {
    /// The sequence row.
    pub sequence: SequenceOut,
    /// The ordered steps.
    pub steps: Vec<SequenceStepOut>,
}

/// `sequence.add_step` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SequenceAddStepIn {
    /// The sequence id.
    pub sequence_id: Uuid,
    /// The 1-based position; appended after the last step when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
    /// Delay in hours after the previous step; default 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delay_hours: Option<i32>,
    /// `email` (needs `email_template_ref`) or `action` (needs `action_name`).
    pub step_kind: String,
    /// The `meta.key` of an active governed `email_template` document for an `email` step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_template_ref: Option<String>,
    /// The registered action name for an `action` step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_name: Option<String>,
    /// The JSON object input for an `action` step; `{}` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step_input: Option<Value>,
}

/// `sequence.enroll` input: exactly one of `lead_id` or `card_id`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SequenceEnrollIn {
    /// The sequence id.
    pub sequence_id: Uuid,
    /// The `lead` row to enroll.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_id: Option<Uuid>,
    /// The `lead`/`crm_lead` card to enroll.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
}

/// One enrollment.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SequenceEnrollmentOut {
    /// The enrollment id.
    pub id: Uuid,
    /// The sequence.
    pub sequence_id: Uuid,
    /// The `lead` row when one backed the enrollment.
    pub lead_id: Option<Uuid>,
    /// The lead card.
    pub card_id: Uuid,
    /// The normalised email address.
    pub email: String,
    /// `active | completed | stopped | suppressed`.
    pub state: String,
    /// The next pending step position.
    pub next_step_position: i32,
    /// When the last step executed, when one has.
    pub last_step_at: Option<DateTime<Utc>>,
    /// Executed step count for the enrollment.
    pub step_count: i32,
    /// The row version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last write instant.
    pub updated_at: DateTime<Utc>,
}

/// `sequence.run_step` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SequenceRunStepIn {
    /// The enrollment whose next pending step runs.
    pub enrollment_id: Uuid,
}

/// One step-execution record.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SequenceExecutionOut {
    /// The execution row id.
    pub id: Uuid,
    /// The owning sequence.
    pub sequence_id: Uuid,
    /// The enrollment.
    pub enrollment_id: Uuid,
    /// The executed step.
    pub step_id: Uuid,
    /// The executed step position.
    pub step_position: i32,
    /// `succeeded | refused | failed`.
    pub outcome: String,
    /// The named refusal code when the outcome is `refused`.
    pub outcome_code: Option<String>,
    /// The dispatched action (`email.send` for an email step).
    pub action_name: Option<String>,
    /// The nested `action_invocation` row, when one was written.
    pub action_invocation_id: Option<Uuid>,
    /// The nested `email_send` row for an email step, when one was written.
    pub email_send_id: Option<Uuid>,
    /// A short detail.
    pub detail: Option<String>,
    /// Recording instant.
    pub created_at: DateTime<Utc>,
}

fn recorded_actor(ctx: &HandlerCtx) -> Option<Uuid> {
    if ctx.actor_kind == "service" {
        None
    } else {
        Some(ctx.actor_id)
    }
}

fn sequence_out(record: store::sequence::SequenceRecord) -> SequenceOut {
    SequenceOut {
        id: record.id,
        name: record.name,
        status: record.status,
        max_steps: record.max_steps,
        max_sends_per_enrollment: record.max_sends_per_enrollment,
        max_sends_per_day: record.max_sends_per_day,
        min_hours_between_steps: record.min_hours_between_steps,
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn step_out(record: store::sequence::SequenceStepRecord) -> SequenceStepOut {
    SequenceStepOut {
        id: record.id,
        sequence_id: record.sequence_id,
        position: record.position,
        delay_hours: record.delay_hours,
        step_kind: record.step_kind,
        email_template_ref: record.email_template_ref,
        action_name: record.action_name,
        step_input: record.step_input,
        created_at: record.created_at,
    }
}

fn enrollment_out(record: store::sequence::SequenceEnrollmentRecord) -> SequenceEnrollmentOut {
    SequenceEnrollmentOut {
        id: record.id,
        sequence_id: record.sequence_id,
        lead_id: record.lead_id,
        card_id: record.card_id,
        email: record.email,
        state: record.state,
        next_step_position: record.next_step_position,
        last_step_at: record.last_step_at,
        step_count: record.step_count,
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn execution_out(record: store::sequence::StepExecutionRecord) -> SequenceExecutionOut {
    SequenceExecutionOut {
        id: record.id,
        sequence_id: record.sequence_id,
        enrollment_id: record.enrollment_id,
        step_id: record.step_id,
        step_position: record.step_position,
        outcome: record.outcome,
        outcome_code: record.outcome_code,
        action_name: record.action_name,
        action_invocation_id: record.action_invocation_id,
        email_send_id: record.email_send_id,
        detail: record.detail,
        created_at: record.created_at,
    }
}

fn validate_caps(
    max_steps: Option<i32>,
    max_sends_per_enrollment: Option<i32>,
    max_sends_per_day: Option<i32>,
    min_hours_between_steps: Option<i32>,
) -> Result<(i32, i32, i32, i32), ActionError> {
    let max_steps = max_steps.unwrap_or(DEFAULT_MAX_STEPS);
    if !(1..=MAX_STEPS_CEILING).contains(&max_steps) {
        return Err(invalid(
            "max_steps",
            "invalid_value",
            format!("max_steps must be between 1 and {MAX_STEPS_CEILING}"),
        ));
    }
    let max_sends_per_enrollment =
        max_sends_per_enrollment.unwrap_or(DEFAULT_MAX_SENDS_PER_ENROLLMENT);
    if !(1..=MAX_SENDS_PER_ENROLLMENT_CEILING).contains(&max_sends_per_enrollment) {
        return Err(invalid(
            "max_sends_per_enrollment",
            "invalid_value",
            format!(
                "max_sends_per_enrollment must be between 1 and \
                 {MAX_SENDS_PER_ENROLLMENT_CEILING}"
            ),
        ));
    }
    let max_sends_per_day = max_sends_per_day.unwrap_or(DEFAULT_MAX_SENDS_PER_DAY);
    if !(1..=MAX_SENDS_PER_DAY_CEILING).contains(&max_sends_per_day) {
        return Err(invalid(
            "max_sends_per_day",
            "invalid_value",
            format!("max_sends_per_day must be between 1 and {MAX_SENDS_PER_DAY_CEILING}"),
        ));
    }
    let min_hours_between_steps = min_hours_between_steps.unwrap_or(0);
    if !(0..=MAX_HOURS).contains(&min_hours_between_steps) {
        return Err(invalid(
            "min_hours_between_steps",
            "invalid_value",
            format!("min_hours_between_steps must be between 0 and {MAX_HOURS}"),
        ));
    }
    Ok((
        max_steps,
        max_sends_per_enrollment,
        max_sends_per_day,
        min_hours_between_steps,
    ))
}

fn nested_authority(ctx: &HandlerCtx) -> Authority {
    match (ctx.channel.as_ref(), ctx.surface.as_ref()) {
        (Some(channel), _) => Authority::Channel(channel.clone()),
        (None, Some(surface)) => Authority::Surface(surface.clone()),
        (None, None) if ctx.actor_kind == "user" => Authority::Role,
        (None, None) => Authority::Internal,
    }
}

/// Whether the lead on a card may be contacted now, and at which address.
async fn lead_contact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    action: &str,
) -> Result<store::lead_handover::LeadContact, ActionError> {
    store::lead_handover::lead_contact_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such card"))
}

async fn dispatch_nested_action(
    ctx: &HandlerCtx,
    pool: &sqlx::PgPool,
    action_name: &str,
    input: Value,
    step_id: Uuid,
    idempotency_key: &str,
) -> Result<InvokeOutcome, ActionError> {
    let request = InvokeRequest {
        credential_alias: None,
        action: action_name.to_owned(),
        input,
        precondition: None,
        idempotency_key: Some(idempotency_key.to_owned()),
        approval_id: None,
        actor_id: ctx.actor_id,
        actor_kind: ctx.actor_kind.clone(),
        role: ctx.role,
        policy: ctx.policy.clone(),
        authority: nested_authority(ctx),
        request_id: Some(format!("{}:sequence_step:{step_id}", ctx.action)),
        trace_id: None,
        depth: ctx.depth.saturating_add(1),
        app_key: ctx.app_key.clone(),
        usage: ctx.usage.clone(),
    };
    crate::invoke::invoke_with_build(
        pool,
        crate::registry::registry(),
        ctx.tenant,
        request,
        ctx.build.clone(),
        ctx.sources.clone(),
    )
    .await
}

/// Record a refused step outcome in its own short scoped transaction so the refusal survives
/// the handler transaction's rollback. Best effort: the typed refusal is the caller's answer.
async fn record_refusal_outcome(
    ctx: &HandlerCtx,
    sequence_id: Uuid,
    enrollment_id: Uuid,
    step: &store::sequence::SequenceStepRecord,
    outcome_code: &str,
    detail: &str,
) {
    let Some(pool) = ctx.pool.as_ref() else {
        return;
    };
    let action_name = if step.step_kind == "email" {
        Some("email.send".to_owned())
    } else {
        step.action_name.clone()
    };
    let attempt: Result<(), sqlx::Error> = async {
        let mut refusal_tx = store::begin_scoped(pool, ctx.tenant).await?;
        store::sequence::insert_step_execution_tx(
            &mut refusal_tx,
            ctx.tenant,
            &store::sequence::NewStepExecution {
                sequence_id,
                enrollment_id,
                step_id: step.id,
                step_position: step.position,
                outcome: "refused",
                outcome_code: Some(outcome_code),
                action_name: action_name.as_deref(),
                action_invocation_id: None,
                email_send_id: None,
                detail: Some(detail),
                created_by: recorded_actor(ctx),
            },
        )
        .await?;
        refusal_tx.commit().await?;
        Ok(())
    }
    .await;
    if let Err(error) = attempt {
        tracing::warn!(%error, "sequence.run_step: record the refused step outcome");
    }
}

async fn refuse_step(
    ctx: &HandlerCtx,
    sequence_id: Uuid,
    enrollment_id: Uuid,
    step: &store::sequence::SequenceStepRecord,
    error: ActionError,
) -> ActionError {
    record_refusal_outcome(
        ctx,
        sequence_id,
        enrollment_id,
        step,
        error.code,
        &error.detail,
    )
    .await;
    error
}

/// Create one demand-generation sequence with its cap settings.
#[crate::action(
    name = "sequence.create",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sequence_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SequenceCreateIn,
) -> Result<HandlerOutput<SequenceOut>, ActionError> {
    let action = ctx.action;
    let name = input.name.trim().to_owned();
    if name.is_empty() || name.chars().count() > MAX_NAME_LEN {
        return Err(invalid(
            "name",
            "invalid_value",
            format!("name must be 1–{MAX_NAME_LEN} non-blank characters"),
        ));
    }
    let status = input
        .status
        .as_deref()
        .map(str::trim)
        .unwrap_or("draft")
        .to_owned();
    if !matches!(status.as_str(), "draft" | "active" | "paused") {
        return Err(invalid(
            "status",
            "invalid_value",
            "status must be draft, active or paused on creation",
        ));
    }
    let (max_steps, max_sends_per_enrollment, max_sends_per_day, min_hours_between_steps) =
        validate_caps(
            input.max_steps,
            input.max_sends_per_enrollment,
            input.max_sends_per_day,
            input.min_hours_between_steps,
        )?;
    if store::sequence::get_sequence_by_name_tx(&mut *tx, ctx.tenant, &name)
        .await
        .map_err(|error| store_error(error, action))?
        .is_some()
    {
        return Err(ActionError::new(
            409,
            "sequence_name_conflict",
            format!("a sequence named {name:?} already exists in this tenant"),
        ));
    }
    let record = store::sequence::insert_sequence_tx(
        &mut *tx,
        ctx.tenant,
        &store::sequence::NewSequence {
            name: &name,
            status: &status,
            max_steps,
            max_sends_per_enrollment,
            max_sends_per_day,
            min_hours_between_steps,
            created_by: recorded_actor(&ctx),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(sequence_out(record)))
}

/// Read one sequence with its ordered steps.
#[crate::action(
    name = "sequence.get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sequence_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SequenceGetIn,
) -> Result<HandlerOutput<SequenceDetailOut>, ActionError> {
    let action = ctx.action;
    let record = store::sequence::get_sequence_tx(&mut *tx, ctx.tenant, input.sequence_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such sequence"))?;
    let steps = store::sequence::list_sequence_steps_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::ok(SequenceDetailOut {
        sequence: sequence_out(record),
        steps: steps.into_iter().map(step_out).collect(),
    }))
}

/// One page of the caller's sequences, newest first.
#[crate::action(
    name = "sequence.list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sequence_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SequenceListIn,
) -> Result<Page<SequenceOut>, ActionError> {
    let action = ctx.action;
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows = store::sequence::list_sequences_tx(&mut *tx, ctx.tenant, cursor, limit + 1)
        .await
        .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(sequence_out).collect(),
        next_cursor,
    })
}

/// Add one ordered step to a sequence.
#[crate::action(
    name = "sequence.add_step",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sequence_add_step(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SequenceAddStepIn,
) -> Result<HandlerOutput<SequenceStepOut>, ActionError> {
    let action = ctx.action;
    let sequence = store::sequence::get_sequence_tx(&mut *tx, ctx.tenant, input.sequence_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such sequence"))?;
    if sequence.status == "archived" {
        return Err(ActionError::new(
            409,
            "sequence_archived",
            format!("sequence {} is archived; no step can be added", sequence.id),
        ));
    }
    let step_kind = input.step_kind.trim().to_owned();
    if !matches!(step_kind.as_str(), "email" | "action") {
        return Err(invalid(
            "step_kind",
            "invalid_value",
            "step_kind must be email or action",
        ));
    }
    let delay_hours = input.delay_hours.unwrap_or(0);
    if !(0..=MAX_HOURS).contains(&delay_hours) {
        return Err(invalid(
            "delay_hours",
            "invalid_value",
            format!("delay_hours must be between 0 and {MAX_HOURS}"),
        ));
    }
    let existing = store::sequence::count_sequence_steps_tx(&mut *tx, ctx.tenant, sequence.id)
        .await
        .map_err(|error| store_error(error, action))?;
    if existing >= i64::from(sequence.max_steps) {
        return Err(ActionError::new(
            429,
            "sequence_max_steps_exceeded",
            format!(
                "sequence {} already has {existing} step(s); the cap is {}",
                sequence.id, sequence.max_steps
            ),
        ));
    }
    let steps = store::sequence::list_sequence_steps_tx(&mut *tx, ctx.tenant, sequence.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let position = match input.position {
        Some(position) => position,
        None => {
            store::sequence::max_sequence_step_position_tx(&mut *tx, ctx.tenant, sequence.id)
                .await
                .map_err(|error| store_error(error, action))?
                + 1
        }
    };
    if position < 1 || position > sequence.max_steps {
        return Err(invalid(
            "position",
            "invalid_value",
            format!(
                "position must be between 1 and {} (the sequence max_steps cap)",
                sequence.max_steps
            ),
        ));
    }
    if steps.iter().any(|step| step.position == position) {
        return Err(ActionError::new(
            409,
            "sequence_step_position_taken",
            format!(
                "sequence {} already has a step at position {position}",
                sequence.id
            ),
        ));
    }
    let step_input = match input.step_input {
        None => json!({}),
        Some(value) => {
            if !value.is_object() {
                return Err(invalid(
                    "step_input",
                    "invalid_value",
                    "step_input must be a JSON object",
                ));
            }
            let bytes = serde_json::to_vec(&value)
                .map(|bytes| bytes.len())
                .unwrap_or(usize::MAX);
            if bytes > MAX_STEP_INPUT_BYTES {
                return Err(invalid(
                    "step_input",
                    "too_large",
                    format!("step_input must be at most {MAX_STEP_INPUT_BYTES} bytes"),
                ));
            }
            value
        }
    };
    let (email_template_ref, action_name) = if step_kind == "email" {
        let reference = input
            .email_template_ref
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_owned();
        if reference.is_empty() || reference.chars().count() > MAX_TEMPLATE_REF_LEN {
            return Err(invalid(
                "email_template_ref",
                "required",
                format!(
                    "an email step needs a 1–{MAX_TEMPLATE_REF_LEN} character email_template_ref"
                ),
            ));
        }
        if input
            .action_name
            .as_deref()
            .is_some_and(|raw| !raw.trim().is_empty())
        {
            return Err(invalid(
                "action_name",
                "invalid_value",
                "an email step must not name an action_name",
            ));
        }
        let template = store::sequence::find_email_template_tx(&mut *tx, ctx.tenant, &reference)
            .await
            .map_err(|error| store_error(error, action))?;
        let Some(template) = template else {
            return Err(ActionError::new(
                422,
                "email_template_missing",
                format!(
                    "no active email_template document with key {reference:?} exists in this tenant"
                ),
            ));
        };
        let subject = template.subject.unwrap_or_default();
        let body = template.body.unwrap_or_default();
        if subject.trim().is_empty() || body.trim().is_empty() {
            return Err(ActionError::new(
                422,
                "email_template_invalid",
                format!(
                    "email template {reference:?} must carry non-blank meta.subject and \
                     meta.body"
                ),
            ));
        }
        (Some(reference), None)
    } else {
        let name = input
            .action_name
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_owned();
        if name.is_empty() || name.chars().count() > MAX_ACTION_NAME_LEN {
            return Err(invalid(
                "action_name",
                "required",
                format!("an action step needs a 1–{MAX_ACTION_NAME_LEN} character action_name"),
            ));
        }
        if input
            .email_template_ref
            .as_deref()
            .is_some_and(|raw| !raw.trim().is_empty())
        {
            return Err(invalid(
                "email_template_ref",
                "invalid_value",
                "an action step must not name an email_template_ref",
            ));
        }
        if name.starts_with("sequence.") {
            return Err(invalid(
                "action_name",
                "action_not_allowed",
                "a sequence step cannot invoke the sequence family",
            ));
        }
        if crate::registry::registry().get(&name).is_none() {
            return Err(ActionError::new(
                422,
                "action_unknown",
                format!("no action {name:?} is registered"),
            ));
        }
        (None, Some(name))
    };
    let created = store::sequence::insert_sequence_step_tx(
        &mut *tx,
        ctx.tenant,
        &store::sequence::NewSequenceStep {
            sequence_id: sequence.id,
            position,
            delay_hours,
            step_kind: &step_kind,
            email_template_ref: email_template_ref.as_deref(),
            action_name: action_name.as_deref(),
            step_input: &step_input,
            created_by: recorded_actor(&ctx),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(step_out(created)))
}

/// Change one sequence's status along the closed transition set.
#[crate::action(
    name = "sequence.status",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sequence_status(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SequenceStatusIn,
) -> Result<HandlerOutput<SequenceOut>, ActionError> {
    let action = ctx.action;
    let target = input.status.trim().to_owned();
    if !matches!(target.as_str(), "draft" | "active" | "paused" | "archived") {
        return Err(invalid(
            "status",
            "invalid_value",
            "status must be draft, active, paused or archived",
        ));
    }
    let sequence = store::sequence::get_sequence_tx(&mut *tx, ctx.tenant, input.sequence_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such sequence"))?;
    if sequence.status == target {
        return Ok(HandlerOutput::ok(sequence_out(sequence)));
    }
    if sequence.status == "archived" {
        return Err(ActionError::new(
            409,
            "sequence_archived",
            format!(
                "sequence {} is archived; its status is terminal",
                sequence.id
            ),
        ));
    }
    let allowed = matches!(
        (sequence.status.as_str(), target.as_str()),
        ("draft", "active")
            | ("draft", "archived")
            | ("active", "paused")
            | ("active", "archived")
            | ("paused", "active")
            | ("paused", "archived")
    );
    if !allowed {
        return Err(ActionError::new(
            409,
            "sequence_status_transition_refused",
            format!(
                "cannot move sequence {} from {} to {}",
                sequence.id, sequence.status, target
            ),
        ));
    }
    let updated =
        store::sequence::set_sequence_status_tx(&mut *tx, ctx.tenant, sequence.id, &target)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(ActionError::internal)?;
    Ok(HandlerOutput::ok(sequence_out(updated)))
}

/// Enroll one consented lead or lead card into an active sequence.
#[crate::action(
    name = "sequence.enroll",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sequence_enroll(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SequenceEnrollIn,
) -> Result<HandlerOutput<SequenceEnrollmentOut>, ActionError> {
    let action = ctx.action;
    let sequence = store::sequence::get_sequence_tx(&mut *tx, ctx.tenant, input.sequence_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such sequence"))?;
    if sequence.status != "active" {
        return Err(ActionError::new(
            409,
            "sequence_not_active",
            format!(
                "sequence {} is {}; enroll only into an active sequence",
                sequence.id, sequence.status
            ),
        ));
    }
    let (lead_id, card_id) = match (input.lead_id, input.card_id) {
        (Some(lead_id), None) => {
            let lead = store::sequence::get_lead_for_enrollment_tx(&mut *tx, ctx.tenant, lead_id)
                .await
                .map_err(|error| store_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("such lead"))?;
            if store::card::get_card_record_tx(&mut *tx, ctx.tenant, lead.card_id)
                .await
                .map_err(|error| store_error(error, action))?
                .is_none()
            {
                return Err(ActionError::resource_not_found("such card"));
            }
            (Some(lead.id), lead.card_id)
        }
        (None, Some(card_id)) => {
            let card = store::card::get_card_record_tx(&mut *tx, ctx.tenant, card_id)
                .await
                .map_err(|error| store_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("such card"))?;
            if !crate::lead_handover::LEAD_CARD_TYPES.contains(&card.card_type_code.as_str()) {
                return Err(ActionError::new(
                    422,
                    "not_a_lead",
                    "the card must be of type lead or crm_lead",
                ));
            }
            let lead = store::campaign::get_lead_by_card_tx(&mut *tx, ctx.tenant, card_id)
                .await
                .map_err(|error| store_error(error, action))?;
            (lead.map(|lead| lead.id), card_id)
        }
        _ => {
            return Err(invalid(
                "lead_id",
                "invalid_value",
                "supply exactly one of lead_id or card_id",
            ));
        }
    };
    let contact = lead_contact_tx(&mut *tx, ctx.tenant, card_id, action).await?;
    if !contact.consent {
        return Err(ActionError::new(
            422,
            "lead_consent_required",
            "the lead has no recorded consent to contact; enrollment refused and no row written",
        ));
    }
    let email_raw = contact.address.unwrap_or_default();
    if email_raw.trim().is_empty() {
        return Err(ActionError::new(
            422,
            "lead_email_required",
            "the lead has no email address to enroll",
        ));
    }
    let email = normalize_address(&email_raw).map_err(|_| {
        ActionError::new(
            422,
            "invalid_address",
            "the lead email address is not a valid email address",
        )
    })?;
    // A suppressed or erased address is refused before any row is written: a re-enquiry with
    // consent cannot put the erased address back into an enrollment (#4773).
    if store::lead_handover::is_suppressed_tx(&mut *tx, ctx.tenant, &email)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(ActionError::new(
            422,
            "recipient_suppressed",
            "the lead may not be contacted (suppression list); enrollment refused and no row written",
        ));
    }
    if store::sequence::get_enrollment_by_card_tx(&mut *tx, ctx.tenant, sequence.id, card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .is_some()
    {
        return Err(ActionError::new(
            409,
            "sequence_already_enrolled",
            format!(
                "card {card_id} is already enrolled in sequence {}",
                sequence.id
            ),
        ));
    }
    let enrollment = store::sequence::insert_sequence_enrollment_tx(
        &mut *tx,
        ctx.tenant,
        &store::sequence::NewSequenceEnrollment {
            sequence_id: sequence.id,
            lead_id,
            card_id,
            email: &email,
            created_by: recorded_actor(&ctx),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(enrollment_out(enrollment)))
}

/// Execute the next pending step of one enrollment.
#[crate::action(
    name = "sequence.run_step",
    version = 1,
    kind = "internal",
    scopes = ["cards:write", "messages:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "send",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sequence_run_step(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SequenceRunStepIn,
) -> Result<HandlerOutput<SequenceExecutionOut>, ActionError> {
    let action = ctx.action;
    let lock_key = format!(
        "sequence:enrollment:{}:{}",
        ctx.tenant.as_uuid(),
        input.enrollment_id
    );
    store::sequence::lock_enrollment_tx(&mut *tx, &lock_key)
        .await
        .map_err(|error| store_error(error, action))?;
    let enrollment =
        store::sequence::get_sequence_enrollment_tx(&mut *tx, ctx.tenant, input.enrollment_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such enrollment"))?;
    let sequence = store::sequence::get_sequence_tx(&mut *tx, ctx.tenant, enrollment.sequence_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such sequence"))?;
    if sequence.status != "active" {
        return Err(ActionError::new(
            409,
            "sequence_not_active",
            format!(
                "sequence {} is {}; only an active sequence runs a step",
                sequence.id, sequence.status
            ),
        ));
    }
    if enrollment.state != "active" {
        return Err(ActionError::new(
            409,
            "sequence_enrollment_not_active",
            format!(
                "enrollment {} is {}; no step runs",
                enrollment.id, enrollment.state
            ),
        ));
    }
    let Some(step) = store::sequence::next_sequence_step_tx(
        &mut *tx,
        ctx.tenant,
        sequence.id,
        enrollment.next_step_position,
    )
    .await
    .map_err(|error| store_error(error, action))?
    else {
        return Err(ActionError::new(
            409,
            "sequence_no_pending_step",
            format!("enrollment {} has no pending step", enrollment.id),
        ));
    };

    // Cap and frequency enforcement: every refusal is a named typed outcome and is recorded.
    if let Some(last_step_at) = enrollment.last_step_at
        && sequence.min_hours_between_steps > 0
        && Utc::now().signed_duration_since(last_step_at)
            < Duration::hours(i64::from(sequence.min_hours_between_steps))
    {
        let error = ActionError::new(
            429,
            "sequence_step_frequency_cap",
            format!(
                "sequence {} allows at most one step per {} hour(s) for an enrollment",
                sequence.id, sequence.min_hours_between_steps
            ),
        );
        return Err(refuse_step(&ctx, sequence.id, enrollment.id, &step, error).await);
    }
    if step.delay_hours > 0 {
        let reference = enrollment.last_step_at.unwrap_or(enrollment.created_at);
        if Utc::now().signed_duration_since(reference)
            < Duration::hours(i64::from(step.delay_hours))
        {
            let error = ActionError::new(
                429,
                "sequence_step_delay_pending",
                format!(
                    "step {} of sequence {} waits {} hour(s) after the previous step",
                    step.position, sequence.id, step.delay_hours
                ),
            );
            return Err(refuse_step(&ctx, sequence.id, enrollment.id, &step, error).await);
        }
    }
    if enrollment.step_count >= sequence.max_sends_per_enrollment {
        let error = ActionError::new(
            429,
            "sequence_enrollment_send_cap",
            format!(
                "enrollment {} already executed {} step(s); the per-enrollment cap is {}",
                enrollment.id, enrollment.step_count, sequence.max_sends_per_enrollment
            ),
        );
        return Err(refuse_step(&ctx, sequence.id, enrollment.id, &step, error).await);
    }
    let recent = store::sequence::count_recent_succeeded_executions_tx(
        &mut *tx,
        ctx.tenant,
        sequence.id,
        DAILY_CAP_WINDOW_HOURS,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    if recent >= i64::from(sequence.max_sends_per_day) {
        let error = ActionError::new(
            429,
            "sequence_daily_send_cap",
            format!(
                "sequence {} already executed {recent} step(s) in the last \
                 {DAILY_CAP_WINDOW_HOURS} hours; the daily cap is {}",
                sequence.id, sequence.max_sends_per_day
            ),
        );
        return Err(refuse_step(&ctx, sequence.id, enrollment.id, &step, error).await);
    }

    // Consent is re-checked live before any step runs (a withdrawn consent stops the sequence).
    let contact = lead_contact_tx(&mut *tx, ctx.tenant, enrollment.card_id, action).await?;
    if !contact.consent {
        let error = ActionError::new(
            422,
            "lead_consent_required",
            "the lead's consent to contact is not recorded; the sequence step is refused",
        );
        return Err(refuse_step(&ctx, sequence.id, enrollment.id, &step, error).await);
    }

    let Some(pool) = ctx.pool.as_ref() else {
        return Err(ActionError::new(
            503,
            "sequence_dispatch_unavailable",
            "this action requires the action engine to dispatch the step",
        ));
    };

    let (dispatched_action, dispatch_input, is_email_step) = if step.step_kind == "email" {
        // The address may have changed since the enrollment: the card's address is used, and a
        // suppression of either one stops the step.
        let Ok(recipient) = normalize_address(contact.address.as_deref().unwrap_or_default())
        else {
            let error = ActionError::new(
                422,
                "lead_email_required",
                "the lead has no valid email address now; the sequence step is refused",
            );
            return Err(refuse_step(&ctx, sequence.id, enrollment.id, &step, error).await);
        };
        if store::lead_handover::is_suppressed_tx(&mut *tx, ctx.tenant, &recipient)
            .await
            .map_err(|error| store_error(error, action))?
            || store::lead_handover::is_suppressed_tx(&mut *tx, ctx.tenant, &enrollment.email)
                .await
                .map_err(|error| store_error(error, action))?
        {
            let error = ActionError::new(
                422,
                "recipient_suppressed",
                "the lead may not be contacted (suppression list); step refused and nothing sent",
            );
            return Err(refuse_step(&ctx, sequence.id, enrollment.id, &step, error).await);
        }
        let template_ref = step.email_template_ref.as_deref().unwrap_or("");
        let template = store::sequence::find_email_template_tx(&mut *tx, ctx.tenant, template_ref)
            .await
            .map_err(|error| store_error(error, action))?;
        let Some(template) = template else {
            let error = ActionError::new(
                422,
                "email_template_missing",
                format!(
                    "no active email_template document with key {template_ref:?} exists in this \
                     tenant"
                ),
            );
            return Err(refuse_step(&ctx, sequence.id, enrollment.id, &step, error).await);
        };
        let subject = template.subject.unwrap_or_default();
        let body = template.body.unwrap_or_default();
        if subject.trim().is_empty() || body.trim().is_empty() {
            let error = ActionError::new(
                422,
                "email_template_invalid",
                "the email template lacks a non-blank subject or body",
            );
            return Err(refuse_step(&ctx, sequence.id, enrollment.id, &step, error).await);
        }
        let input = json!({
            "to": recipient,
            "subject": subject,
            "body": body,
            "html_body": template.html_body,
            "metadata": {
                "kind": "sequence_step",
                "sequence_id": sequence.id,
                "sequence_step_id": step.id,
                "enrollment_id": enrollment.id,
                "step_position": step.position,
            }
        });
        ("email.send".to_owned(), input, true)
    } else {
        let Some(action_name) = step.action_name.as_deref() else {
            return Err(ActionError::internal());
        };
        if action_name.starts_with("sequence.")
            || crate::registry::registry().get(action_name).is_none()
        {
            let error = ActionError::new(
                422,
                "action_not_allowed",
                format!("action step {action_name:?} is not an allowed registered action"),
            );
            return Err(refuse_step(&ctx, sequence.id, enrollment.id, &step, error).await);
        }
        (action_name.to_owned(), step.step_input.clone(), false)
    };

    // Deterministic per (sequence, enrollment, enrollment version, step): a retry after this
    // outer transaction rolls back replays the committed nested outcome instead of repeating
    // the side effect; the next enrollment version/step yields a new key.
    let idempotency_key = format!(
        "sequence.run_step:{}:{}:v{}:step:{}:pos:{}",
        sequence.id, enrollment.id, enrollment.version, step.id, step.position
    );
    let outcome = match dispatch_nested_action(
        &ctx,
        pool,
        &dispatched_action,
        dispatch_input,
        step.id,
        &idempotency_key,
    )
    .await
    {
        Ok(outcome) => outcome,
        Err(error) => {
            let code = error.code;
            let detail = error.detail.clone();
            record_refusal_outcome(&ctx, sequence.id, enrollment.id, &step, code, &detail).await;
            return Err(error);
        }
    };
    if !(200..300).contains(&outcome.status) {
        let error = ActionError::new(
            502,
            "sequence_step_failed",
            format!(
                "{} answered {} for sequence step {}",
                dispatched_action, outcome.status, step.id
            ),
        );
        return Err(refuse_step(&ctx, sequence.id, enrollment.id, &step, error).await);
    }
    let email_send_id = if is_email_step {
        let raw = outcome
            .body
            .get("output")
            .and_then(|output| output.get("id"))
            .and_then(Value::as_str);
        let Some(raw) = raw else {
            let error = ActionError::new(
                502,
                "sequence_send_missing",
                "email.send returned no send row id",
            );
            return Err(refuse_step(&ctx, sequence.id, enrollment.id, &step, error).await);
        };
        Some(Uuid::parse_str(raw).map_err(|_| ActionError::internal())?)
    } else {
        None
    };

    // A replay writes no new `action_invocation` row (its `invocation_id` is `None`); cite the
    // original row recorded under the same deterministic key so the execution still names it.
    let action_invocation_id = match outcome.invocation_id {
        Some(id) => Some(id),
        None => store::actions::find_invocation_by_key(
            &mut *tx,
            ctx.tenant,
            &dispatched_action,
            &idempotency_key,
        )
        .await
        .map_err(|error| store_error(error, action))?,
    };
    let execution = store::sequence::insert_step_execution_tx(
        &mut *tx,
        ctx.tenant,
        &store::sequence::NewStepExecution {
            sequence_id: sequence.id,
            enrollment_id: enrollment.id,
            step_id: step.id,
            step_position: step.position,
            outcome: "succeeded",
            outcome_code: None,
            action_name: Some(dispatched_action.as_str()),
            action_invocation_id,
            email_send_id,
            detail: None,
            created_by: recorded_actor(&ctx),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let has_more = store::sequence::has_sequence_step_after_tx(
        &mut *tx,
        ctx.tenant,
        sequence.id,
        step.position,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let next_state = if has_more { "active" } else { "completed" };
    store::sequence::advance_enrollment_tx(
        &mut *tx,
        ctx.tenant,
        enrollment.id,
        step.position + 1,
        next_state,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(ActionError::internal)?;
    Ok(HandlerOutput::created(execution_out(execution)))
}
