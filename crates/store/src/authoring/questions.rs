#![forbid(unsafe_code)]
//! Authoring questions: first-class blocking doubts (migration 0240, issue #3353 P2).
//!
//! A doubt raised while authoring an intake is an `authoring_question` row whose decision is an
//! ordinary `approval` row (kind/gate `authoring.question`, `meta.requires_answer = true`). The
//! approval's `requested_by` is the principal that asked the question — never the person who
//! answers it, so the existing separation rule keeps the requester from deciding their own
//! question. The answer written by `approvals.decide` is applied back to the question in the
//! same transaction (`apply_question_answer_for_approval_tx`). A waiver is recorded on the row
//! and is never a delete.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, FromRow, PgConnection};
use uuid::Uuid;

use super::{AuthoringError, AuthoringStoreError};
use crate::approval::{NewApproval, get_approval_tx, insert_approval_tx};

/// The `approval.kind` / `approval.gate` an authoring question opens with.
pub const QUESTION_GATE: &str = "authoring.question";
/// The maximum number of simultaneously open (`asked`) questions on one intake.
pub const MAX_OPEN_QUESTIONS: i64 = 5;

const COLUMNS: &str = "id, intake_id, conversation_id, field, prompt, blocking, state, answer, \
    approval_id, answered_by, answered_at, version, created_by, created_at, updated_at";

/// One authoring question as stored.
#[derive(Clone, Debug, FromRow)]
pub struct QuestionRecord {
    /// The row id.
    pub id: Uuid,
    /// The intake the doubt is about.
    pub intake_id: Uuid,
    /// The conversation that raised/received it, when any.
    pub conversation_id: Option<Uuid>,
    /// The field the doubt concerns.
    pub field: String,
    /// The question asked of the human.
    pub prompt: String,
    /// Whether an open question blocks `authoring.review`.
    pub blocking: bool,
    /// `asked`, `answered` or `waived`.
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
    /// Who asked it.
    pub created_by: Option<Uuid>,
    /// Insert time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One intake's questions, oldest first; `state` is an optional exact filter.
pub async fn question_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    intake_id: Uuid,
    state: Option<&str>,
) -> Result<Vec<QuestionRecord>, AuthoringStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM authoring_question
          WHERE tenant_id = $1 AND intake_id = $2
            AND ($3::text IS NULL OR state = $3)
          ORDER BY created_at ASC, id ASC"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(intake_id)
        .bind(state)
        .fetch_all(&mut *conn)
        .await?)
}

/// The ids of the blocking questions on `intake_id` that are still `asked`, oldest first.
pub async fn open_blocking_question_ids_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    intake_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM authoring_question
          WHERE tenant_id = $1 AND intake_id = $2 AND blocking AND state = 'asked'
          ORDER BY created_at ASC, id ASC",
    )
    .bind(tenant.as_uuid())
    .bind(intake_id)
    .fetch_all(&mut *conn)
    .await
}

/// How many questions on `intake_id` are still `asked`.
pub async fn open_question_count_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    intake_id: Uuid,
) -> Result<i64, AuthoringStoreError> {
    Ok(sqlx::query_scalar(
        "SELECT count(*) FROM authoring_question
          WHERE tenant_id = $1 AND intake_id = $2 AND state = 'asked'",
    )
    .bind(tenant.as_uuid())
    .bind(intake_id)
    .fetch_one(&mut *conn)
    .await?)
}

/// Raise one question on an open intake and open its `authoring.question` approval.
///
/// The bound (`MAX_OPEN_QUESTIONS` open questions per intake) and the open-intake rule are
/// enforced here inside the caller's transaction; the question row and the approval row are
/// written together. The approval carries `meta.requires_answer = true`, the question id, the
/// intake id, the field, prompt and blocking flag, and its `requested_by` is the asking
/// principal (the seat agent or person), never the intended answerer.
#[allow(clippy::too_many_arguments)] // one argument per column of the row it writes
pub async fn question_ask_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: Uuid,
    intake_id: Uuid,
    conversation_id: Option<Uuid>,
    field: &str,
    prompt: &str,
    blocking: bool,
) -> Result<QuestionRecord, AuthoringStoreError> {
    let intake_status: Option<String> =
        sqlx::query_scalar("SELECT status FROM authoring_intake WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(intake_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(intake_status) = intake_status else {
        return Err(AuthoringStoreError::NotFound("authoring intake"));
    };
    if intake_status != "open" {
        return Err(AuthoringError::IntakeClosed.into());
    }
    if let Some(conversation_id) = conversation_id {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM conversation WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(conversation_id)
        .fetch_one(&mut *conn)
        .await?;
        if !exists {
            return Err(AuthoringStoreError::NotFound("conversation"));
        }
    }
    let open = open_question_count_tx(&mut *conn, tenant, intake_id).await?;
    if open >= MAX_OPEN_QUESTIONS {
        return Err(AuthoringError::TooManyQuestions {
            max: MAX_OPEN_QUESTIONS,
        }
        .into());
    }
    let field = field.trim();
    let prompt = prompt.trim();
    if field.is_empty() || prompt.is_empty() {
        return Err(AuthoringError::PayloadInvalid {
            kind: "authoring_question".to_owned(),
            detail: "field and prompt must not be blank".to_owned(),
        }
        .into());
    }
    let id = Uuid::now_v7();
    let insert_sql = format!(
        "INSERT INTO authoring_question
             (id, tenant_id, intake_id, conversation_id, field, prompt, blocking, state,
              created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'asked', $8)
         RETURNING {COLUMNS}"
    );
    let _created: QuestionRecord = sqlx::query_as(AssertSqlSafe(insert_sql))
        .bind(id)
        .bind(tenant.as_uuid())
        .bind(intake_id)
        .bind(conversation_id)
        .bind(field)
        .bind(prompt)
        .bind(blocking)
        .bind(actor)
        .fetch_one(&mut *conn)
        .await?;

    let mut new = NewApproval::new(QUESTION_GATE, QUESTION_GATE);
    new.requested_by = Some(actor);
    new.meta = json!({
        "requires_answer": true,
        "description": prompt,
        "intake_id": intake_id.to_string(),
        "question_id": id.to_string(),
        "field": field,
        "prompt": prompt,
        "blocking": blocking,
        "target": format!("authoring_question:{id}"),
    });
    let approval = insert_approval_tx(&mut *conn, tenant, &new).await?;

    let update_sql = format!(
        "UPDATE authoring_question
            SET approval_id = $3
          WHERE tenant_id = $1 AND id = $2
          RETURNING {COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(update_sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(approval.id)
        .fetch_one(&mut *conn)
        .await?)
}

/// Record a human answer directly on an `asked` question.
pub async fn question_answer_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: Uuid,
    question_id: Uuid,
    answer: &str,
) -> Result<QuestionRecord, AuthoringStoreError> {
    let answer = answer.trim();
    if answer.is_empty() {
        return Err(AuthoringError::AnswerMissing.into());
    }
    let current = lock_question_tx(&mut *conn, tenant, question_id).await?;
    if current.state != "asked" {
        return Err(AuthoringError::QuestionNotOpen {
            state: current.state,
        }
        .into());
    }
    let sql = format!(
        "UPDATE authoring_question
            SET state = 'answered', answer = $3, answered_by = $4, answered_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(question_id)
        .bind(answer)
        .bind(actor)
        .fetch_one(&mut *conn)
        .await?)
}

/// Record a human waiver on an `asked` question. A waiver is recorded on the row, never deleted;
/// an already-waived question is returned unchanged so a retry is idempotent.
pub async fn question_waive_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: Uuid,
    question_id: Uuid,
    reason: Option<&str>,
) -> Result<QuestionRecord, AuthoringStoreError> {
    let current = lock_question_tx(&mut *conn, tenant, question_id).await?;
    if current.state == "waived" {
        return Ok(current);
    }
    if current.state != "asked" {
        return Err(AuthoringError::QuestionNotOpen {
            state: current.state,
        }
        .into());
    }
    let reason = reason
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let sql = format!(
        "UPDATE authoring_question
            SET state = 'waived', answer = $3, answered_by = $4, answered_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(question_id)
        .bind(reason)
        .bind(actor)
        .fetch_one(&mut *conn)
        .await?)
}

/// Apply the answer recorded on an `authoring.question` approval to its question.
///
/// Called by `approvals.decide` in the decision's own transaction when the approval resolved as
/// an approve. The answer is the decision's `note` (or `item_decisions.answer`); a missing
/// answer is a typed refusal. A question already settled is returned unchanged (idempotent).
pub async fn apply_question_answer_for_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    fallback_actor: Uuid,
) -> Result<Option<QuestionRecord>, AuthoringStoreError> {
    let approval = get_approval_tx(&mut *conn, tenant, approval_id)
        .await?
        .ok_or(AuthoringStoreError::NotFound("approval"))?;
    if approval.approval.kind != QUESTION_GATE {
        return Err(AuthoringError::ApprovalNotQuestion.into());
    }
    #[derive(Debug, FromRow)]
    struct DecisionRow {
        decision: String,
        note: String,
        item_decisions: Option<Value>,
        approver_id: Uuid,
    }
    let decision: Option<DecisionRow> = sqlx::query_as(
        "SELECT decision, note, item_decisions, approver_id
           FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(decision) = decision else {
        return Ok(None);
    };
    if decision.decision != "approve" {
        return Ok(None);
    }
    let answer = match decision.note.trim() {
        "" => decision
            .item_decisions
            .as_ref()
            .and_then(|value| value.get("answer"))
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
            .to_owned(),
        note => note.to_owned(),
    };
    if answer.is_empty() {
        return Err(AuthoringError::AnswerMissing.into());
    }
    let question_id = match approval
        .meta
        .get("question_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
    {
        Some(id) => id,
        None => {
            let id: Option<Uuid> = sqlx::query_scalar(
                "SELECT id FROM authoring_question
                  WHERE tenant_id = $1 AND approval_id = $2
                  ORDER BY created_at DESC, id DESC LIMIT 1",
            )
            .bind(tenant.as_uuid())
            .bind(approval_id)
            .fetch_optional(&mut *conn)
            .await?;
            id.ok_or(AuthoringError::ApprovalNotQuestion)?
        }
    };
    let current = lock_question_tx(&mut *conn, tenant, question_id).await?;
    if current.state != "asked" {
        return Ok(Some(current));
    }
    let answered_by = if decision.approver_id.is_nil() {
        fallback_actor
    } else {
        decision.approver_id
    };
    let sql = format!(
        "UPDATE authoring_question
            SET state = 'answered', answer = $3, answered_by = $4, answered_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {COLUMNS}"
    );
    let row: QuestionRecord = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(question_id)
        .bind(&answer)
        .bind(answered_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(Some(row))
}

async fn lock_question_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<QuestionRecord, AuthoringStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM authoring_question
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AuthoringStoreError::NotFound("authoring question"))
}
