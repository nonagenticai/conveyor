//! The question a person answers when the model was not sure what kind of thing an idea is
//! (conveyor#4714).
//!
//! It is an ordinary approval (§6.6 rule 3): the answer is the approving decision's note, and the
//! one decision writer applies the separation of duties, the person-only default and "answered
//! once". A project's question is the `project.clarify` gate; a request's question reuses
//! [`crate::project_request::CLARIFY_GATE`]. `meta.question_kind` tells either apart from every
//! other approval, so a request may hold this question and one ordinary clarification.
//!
//! One question is pending per subject: whoever opens, answers or withdraws it holds the subject's
//! row lock first ([`lock_subject_tx`]).

use conveyor_domain::{DeciderKind, Decision, TenantId};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::approval::{ApprovalStoreError, NewApproval, app_user_principal_tx, insert_approval_tx};
use crate::project_request::{CLARIFY_GATE, CLARIFY_KIND};

/// The gate and kind of the question about a project's type.
pub const PROJECT_GATE: &str = "project.clarify";

/// What a type question is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    /// A project without a type.
    Project(Uuid),
    /// A request whose kind is unsure.
    Request(Uuid),
}

impl Subject {
    /// The row the question is about.
    pub fn id(self) -> Uuid {
        match self {
            Self::Project(id) | Self::Request(id) => id,
        }
    }

    /// The approval's gate and kind.
    pub fn gate(self) -> &'static str {
        match self {
            Self::Project(_) => PROJECT_GATE,
            Self::Request(_) => CLARIFY_GATE,
        }
    }

    /// `meta.question_kind`.
    pub fn question_kind(self) -> &'static str {
        match self {
            Self::Project(_) => "project_type",
            Self::Request(_) => "request_type",
        }
    }

    fn id_field(self) -> &'static str {
        match self {
            Self::Project(_) => "project_id",
            Self::Request(_) => "project_request_id",
        }
    }

    fn target(self) -> String {
        match self {
            Self::Project(id) => format!("project:{id}"),
            Self::Request(id) => format!("project_request:{id}"),
        }
    }

    /// The subject a stored approval asks about, or `None` when it is not a type question.
    pub fn of(kind: &str, meta: &Value) -> Option<Self> {
        let question = meta.get("question_kind")?.as_str()?;
        let id = |field: &str| Uuid::parse_str(meta.get(field)?.as_str()?).ok();
        match (kind, question) {
            (PROJECT_GATE, "project_type") => id("project_id").map(Self::Project),
            (CLARIFY_KIND, "request_type") => id("project_request_id").map(Self::Request),
            _ => None,
        }
    }
}

/// Who may answer or decline a type question: a person, through an active account that is
/// registered as a person. No delegation and no policy row changes that.
///
/// This is the one place with that rule, so a tenant's own setting (conveyor#4717) replaces it here.
pub async fn may_answer_tx(
    conn: &mut PgConnection,
    decision: &Decision,
) -> Result<bool, ApprovalStoreError> {
    Ok(decision.decided_by_kind == DeciderKind::Human
        && app_user_principal_tx(&mut *conn, decision.approver_id)
            .await?
            .is_some_and(|account| account.active && account.kind == "human"))
}

/// The newest type question about a subject.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct TypeQuestion {
    /// The approval.
    pub id: Uuid,
    /// The approval's status.
    pub status: String,
    /// The approval's document.
    pub meta: Value,
}

/// Lock the row a question is about, before the question itself.
pub async fn lock_subject_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject: Subject,
) -> Result<(), sqlx::Error> {
    match subject {
        Subject::Project(id) => lock_project_tx(conn, tenant, id).await,
        Subject::Request(id) => {
            sqlx::query(
                "SELECT 1 FROM project_request WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
            )
            .bind(tenant.as_uuid())
            .bind(id)
            .execute(&mut *conn)
            .await?;
            Ok(())
        }
    }
}

/// Lock a project's row, so one caller at a time decides whether to ask about it.
pub async fn lock_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// The newest question about a subject, whatever its status.
pub async fn latest_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject: Subject,
) -> Result<Option<TypeQuestion>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, status, meta FROM approval
          WHERE tenant_id = $1 AND kind = $2 AND meta->>'question_kind' = $3 AND meta->>$4 = $5
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(subject.gate())
    .bind(subject.question_kind())
    .bind(subject.id_field())
    .bind(subject.id().to_string())
    .fetch_optional(&mut *conn)
    .await
}

/// Open the question. The caller holds the subject's row lock and saw no pending question.
///
/// `description` is the question as one text, for a channel that shows text; `shown` holds the same
/// words in parts, for a screen that shows the choices as buttons.
///
/// `requested_by` is the machine that raised it, which may then never answer it; `None` when a
/// person's own idea raised it, because that person is the one who knows the answer.
pub async fn open_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject: Subject,
    requested_by: Option<Uuid>,
    description: &str,
    shown: &Value,
    choices: &Value,
) -> Result<Uuid, ApprovalStoreError> {
    let mut new = NewApproval::new(subject.gate(), subject.gate());
    if let Subject::Project(id) = subject {
        new.project_id = Some(id);
    }
    new.requested_by = requested_by;
    let mut meta = json!({
        "requires_answer": true,
        "question_kind": subject.question_kind(),
        "description": description,
        "shown": shown,
        "choices": choices,
        "target": subject.target(),
    });
    meta[subject.id_field()] = json!(subject.id().to_string());
    new.meta = meta;
    Ok(insert_approval_tx(&mut *conn, tenant, &new).await?.id)
}

/// Record which choice the person's words named, on the question itself.
pub async fn record_answer_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    choice: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE approval SET meta = meta || jsonb_build_object('answer_key', $3::text)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .bind(choice)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Withdraw the pending question about a subject that no longer needs an answer, returning the
/// ids the caller announces.
pub async fn void_pending_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject: Subject,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE approval
            SET status = 'voided', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND kind = $2 AND meta->>'question_kind' = $3 AND meta->>$4 = $5
            AND status = 'pending'
        RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(subject.gate())
    .bind(subject.question_kind())
    .bind(subject.id_field())
    .bind(subject.id().to_string())
    .fetch_all(&mut *conn)
    .await
}

/// Give a draft request the answered kind. `false` when the request is no longer a draft.
pub async fn set_request_type_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    request_id: Uuid,
    choice: &str,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "UPDATE project_request
            SET payload = CASE WHEN jsonb_typeof(payload) = 'object'
                               THEN payload || jsonb_build_object('classification', $3::text)
                               ELSE payload END,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'draft'",
    )
    .bind(tenant.as_uuid())
    .bind(request_id)
    .bind(choice)
    .execute(&mut *conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Lock the request with this `external_ref`, when there is one: an answer that is being given is
/// then finished or not started when the re-post reads it.
pub async fn lock_request_by_ref_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    external_ref: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "SELECT 1 FROM project_request WHERE tenant_id = $1 AND external_ref = $2 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(external_ref)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The kind of request a person already answered for this `external_ref`, so a re-post keeps it.
pub async fn answered_request_type_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    external_ref: &str,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT a.meta->>'answer_key'
           FROM project_request r
           JOIN approval a ON a.tenant_id = r.tenant_id AND a.kind = $3
                          AND a.meta->>'project_request_id' = r.id::text
          WHERE r.tenant_id = $1 AND r.external_ref = $2
            AND a.status = 'approved' AND a.meta->>'question_kind' = 'request_type'
            AND a.meta->>'answer_key' IS NOT NULL
          ORDER BY a.created_at DESC, a.id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(external_ref)
    .bind(CLARIFY_KIND)
    .fetch_optional(&mut *conn)
    .await
}

/// Where an idea was asked to land; a repeat with another place is another project.
#[derive(Clone, Copy, Debug)]
pub struct Placement<'a> {
    /// The project key the caller named.
    pub project_key: Option<&'a str>,
    /// The programme.
    pub programme_id: Option<Uuid>,
    /// The portfolio.
    pub portfolio_id: Option<Uuid>,
    /// The tranche.
    pub tranche_id: Option<Uuid>,
    /// The parent project.
    pub parent_project_id: Option<Uuid>,
}

/// The draft this person's same idea already made, when its type is or was a person's to decide.
///
/// Takes a transaction-scoped lock on the idea first, so two copies of one call cannot both find
/// nothing and each create a draft.
pub async fn asked_draft_for_intent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    owner: Uuid,
    intent: &str,
    place: Placement<'_>,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 4714))")
        .bind(format!("{}:{owner}:{intent}", tenant.as_uuid()))
        .execute(&mut *conn)
        .await?;
    sqlx::query_scalar(
        "SELECT p.id FROM project p
          WHERE p.tenant_id = $1 AND p.owner_user_id = $2 AND p.status = 'draft'
            AND p.meta->>'intent' = $3
            AND ($4::text IS NULL OR upper(p.key) = upper(btrim($4)))
            AND p.programme_id IS NOT DISTINCT FROM $5
            AND ($6::uuid IS NULL OR p.portfolio_id = $6)
            AND p.tranche_id IS NOT DISTINCT FROM $7
            AND p.parent_project_id IS NOT DISTINCT FROM $8
            AND (p.project_type_code IS NULL
                 OR EXISTS (SELECT 1 FROM approval a
                             WHERE a.tenant_id = p.tenant_id AND a.project_id = p.id
                               AND a.kind = $9))
          ORDER BY p.created_at DESC, p.id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(owner)
    .bind(intent)
    .bind(place.project_key)
    .bind(place.programme_id)
    .bind(place.portfolio_id)
    .bind(place.tranche_id)
    .bind(place.parent_project_id)
    .bind(PROJECT_GATE)
    .fetch_optional(&mut *conn)
    .await
}

/// Give a project that still has no type the answered one. `false` when it already has a type or
/// is over.
pub async fn set_project_type_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    code: &str,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "UPDATE project
            SET project_type_code = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND project_type_code IS NULL
            AND status NOT IN ('closed', 'archived')",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(code)
    .execute(&mut *conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_type_question_has_a_subject() {
        let id = Uuid::from_u128(7);
        let project = json!({"question_kind": "project_type", "project_id": id.to_string()});
        let request =
            json!({"question_kind": "request_type", "project_request_id": id.to_string()});
        assert_eq!(
            Subject::of(PROJECT_GATE, &project),
            Some(Subject::Project(id))
        );
        assert_eq!(
            Subject::of(CLARIFY_KIND, &request),
            Some(Subject::Request(id))
        );
        // An ordinary clarification, another gate and a crossed pair are not type questions.
        let ordinary = json!({"project_request_id": id.to_string(), "missing_fields": ["size"]});
        assert_eq!(Subject::of(CLARIFY_KIND, &ordinary), None);
        assert_eq!(Subject::of("change", &project), None);
        assert_eq!(Subject::of(CLARIFY_KIND, &project), None);
    }
}
