#![forbid(unsafe_code)]
//! First-class blocking authoring doubts (issue #3353 P2).
//!
//! `authoring.questions` reads an intake's questions, `authoring.ask` lets the seat assistant
//! raise one bounded question (which opens one `approval` row of kind/gate
//! `authoring.question`), and the human-scoped `authoring.answer` / `authoring.waive` settle it
//! directly. The approval's decision is applied back through the `approvals.decide` hook in
//! `control::approvals`. A waiver is recorded, never deleted.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

use super::{authoring_error, require_human};
use store::authoring::questions::QuestionRecord;

/// One authoring question as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QuestionOut {
    /// The row id.
    pub id: Uuid,
    /// The intake the doubt belongs to.
    pub intake_id: Uuid,
    /// The conversation that raised/received it, when any.
    pub conversation_id: Option<Uuid>,
    /// The field the doubt concerns.
    pub field: String,
    /// The question asked.
    pub prompt: String,
    /// Whether an open question blocks `authoring.review`.
    pub blocking: bool,
    /// `asked | answered | waived`.
    pub state: String,
    /// The recorded answer (or waiver reason), when settled.
    pub answer: Option<String>,
    /// The `approval` row that carries the decision, when one was opened.
    pub approval_id: Option<Uuid>,
    /// Who answered or waived it.
    pub answered_by: Option<Uuid>,
    /// When it was answered or waived.
    pub answered_at: Option<DateTime<Utc>>,
    /// The change counter.
    pub version: i64,
    /// Insert time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

fn question_out(record: &QuestionRecord) -> QuestionOut {
    QuestionOut {
        id: record.id,
        intake_id: record.intake_id,
        conversation_id: record.conversation_id,
        field: record.field.clone(),
        prompt: record.prompt.clone(),
        blocking: record.blocking,
        state: record.state.clone(),
        answer: record.answer.clone(),
        approval_id: record.approval_id,
        answered_by: record.answered_by,
        answered_at: record.answered_at,
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// `authoring.questions` — an intake's questions, oldest first.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthoringQuestionsIn {
    /// The intake whose questions are listed.
    pub intake_id: Uuid,
    /// Optional exact-match state filter (`asked`, `answered`, `waived`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `authoring.ask` — raise one blocking (or non-blocking) doubt.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthoringAskIn {
    /// The intake the doubt is about.
    pub intake_id: Uuid,
    /// The conversation that raised it, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<Uuid>,
    /// The field the doubt concerns; `general` when absent/blank.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// The question text.
    #[serde(alias = "question")]
    pub prompt: String,
    /// Whether an open question blocks review (default true).
    #[serde(default = "default_blocking")]
    pub blocking: bool,
}

fn default_blocking() -> bool {
    true
}

/// `authoring.answer` — a human answers one open question directly.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthoringAnswerIn {
    /// The question to answer.
    #[serde(alias = "id")]
    pub question_id: Uuid,
    /// The answer text.
    pub answer: String,
}

/// `authoring.waive` — a human records a waiver for one open question.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthoringWaiveIn {
    /// The question to waive.
    #[serde(alias = "id")]
    pub question_id: Uuid,
    /// Optional waiver reason (recorded on the row).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// List an intake's questions.
#[crate::action(
    name = "authoring.questions",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn authoring_questions(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthoringQuestionsIn,
) -> Result<Page<QuestionOut>, ActionError> {
    let records = store::authoring::questions::question_list_tx(
        &mut *tx,
        ctx.tenant,
        input.intake_id,
        input.state.as_deref(),
    )
    .await
    .map_err(|error| authoring_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(question_out).collect(),
        next_cursor: None,
    })
}

/// Raise one authoring doubt and open its `authoring.question` approval.
#[crate::action(
    name = "authoring.ask",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn authoring_ask(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthoringAskIn,
) -> Result<HandlerOutput<QuestionOut>, ActionError> {
    let field = input
        .field
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("general");
    let record = store::authoring::questions::question_ask_tx(
        &mut *tx,
        ctx.tenant,
        ctx.actor_id,
        input.intake_id,
        input.conversation_id,
        field,
        &input.prompt,
        input.blocking,
    )
    .await
    .map_err(|error| authoring_error(error, ctx.action))?;
    Ok(HandlerOutput::created(question_out(&record)))
}

/// Answer one open authoring question as a human.
#[crate::action(
    name = "authoring.answer",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn authoring_answer(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthoringAnswerIn,
) -> Result<HandlerOutput<QuestionOut>, ActionError> {
    require_human(&ctx, ctx.action)?;
    let record = store::authoring::questions::question_answer_tx(
        &mut *tx,
        ctx.tenant,
        ctx.actor_id,
        input.question_id,
        &input.answer,
    )
    .await
    .map_err(|error| authoring_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(question_out(&record)))
}

/// Record a human waiver for one open authoring question. The row is kept.
#[crate::action(
    name = "authoring.waive",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn authoring_waive(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthoringWaiveIn,
) -> Result<HandlerOutput<QuestionOut>, ActionError> {
    require_human(&ctx, ctx.action)?;
    let record = store::authoring::questions::question_waive_tx(
        &mut *tx,
        ctx.tenant,
        ctx.actor_id,
        input.question_id,
        input.reason.as_deref(),
    )
    .await
    .map_err(|error| authoring_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(question_out(&record)))
}
