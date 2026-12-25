#![forbid(unsafe_code)]
//! Demand-generation sequences (WP-M4, migration `0254_demand_sequences.sql`).
//!
//! Four tables and the typed reads/writes the `sequence.*` actions use:
//!
//! * `demand_sequence` — a sequence with its status and cap settings;
//! * `demand_sequence_step` — one ordered email or action step of a sequence;
//! * `demand_sequence_enrollment` — one lead/contact enrolled in a sequence, its state and the
//!   next pending step position;
//! * `demand_sequence_step_execution` — the append-only step-execution record (succeeded and
//!   refused outcomes, the nested action invocation and the email send id when one was sent).
//!
//! Every table carries RLS ENABLE + FORCE on `app_current_tenant()` (migration 0254) and every
//! query here also binds `tenant_id` explicitly.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

const SEQUENCE_COLUMNS: &str = "id, name, status, max_steps, max_sends_per_enrollment, \
                                max_sends_per_day, min_hours_between_steps, version, created_by, \
                                created_at, updated_at";
const STEP_COLUMNS: &str = "id, sequence_id, position, delay_hours, step_kind, \
                            email_template_ref, action_name, step_input, created_by, created_at";
const ENROLLMENT_COLUMNS: &str = "id, sequence_id, lead_id, card_id, email, state, \
                                  next_step_position, last_step_at, step_count, version, \
                                  created_by, created_at, updated_at";
const EXECUTION_COLUMNS: &str = "id, sequence_id, enrollment_id, step_id, step_position, \
                                 outcome, outcome_code, action_name, action_invocation_id, \
                                 email_send_id, detail, created_by, created_at";

/// One `demand_sequence` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SequenceRecord {
    /// Row id.
    pub id: Uuid,
    /// The sequence name, unique per tenant.
    pub name: String,
    /// `draft | active | paused | archived`.
    pub status: String,
    /// Cap on the number of steps in the sequence.
    pub max_steps: i32,
    /// Cap on executed steps per enrollment.
    pub max_sends_per_enrollment: i32,
    /// Cap on executed steps per sequence in a rolling 24 hours.
    pub max_sends_per_day: i32,
    /// Minimum hours between two steps of one enrollment.
    pub min_hours_between_steps: i32,
    /// Row version.
    pub version: i64,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last write instant.
    pub updated_at: DateTime<Utc>,
}

/// A sequence to insert.
#[derive(Clone, Debug)]
pub struct NewSequence<'a> {
    /// The sequence name.
    pub name: &'a str,
    /// `draft | active | paused`.
    pub status: &'a str,
    /// Cap on the number of steps.
    pub max_steps: i32,
    /// Cap on executed steps per enrollment.
    pub max_sends_per_enrollment: i32,
    /// Cap on executed steps per sequence per rolling 24 hours.
    pub max_sends_per_day: i32,
    /// Minimum hours between two steps of one enrollment.
    pub min_hours_between_steps: i32,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

/// Insert one sequence row.
pub async fn insert_sequence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewSequence<'_>,
) -> Result<SequenceRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO demand_sequence
             (tenant_id, name, status, max_steps, max_sends_per_enrollment,
              max_sends_per_day, min_hours_between_steps, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {SEQUENCE_COLUMNS}"
    );
    sqlx::query_as::<_, SequenceRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.name)
        .bind(new.status)
        .bind(new.max_steps)
        .bind(new.max_sends_per_enrollment)
        .bind(new.max_sends_per_day)
        .bind(new.min_hours_between_steps)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Read one sequence row in the caller's tenant.
pub async fn get_sequence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<SequenceRecord>, sqlx::Error> {
    let sql =
        format!("SELECT {SEQUENCE_COLUMNS} FROM demand_sequence WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as::<_, SequenceRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Read one sequence row by its tenant-unique name.
pub async fn get_sequence_by_name_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    name: &str,
) -> Result<Option<SequenceRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {SEQUENCE_COLUMNS} FROM demand_sequence
          WHERE tenant_id = $1 AND name = $2"
    );
    sqlx::query_as::<_, SequenceRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(name)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of the caller's sequences, newest first.
pub async fn list_sequences_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<SequenceRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {SEQUENCE_COLUMNS} FROM demand_sequence
          WHERE tenant_id = $1
            AND ($2::timestamptz IS NULL OR (created_at, id) < ($2::timestamptz, $3::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $4"
    );
    sqlx::query_as::<_, SequenceRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Replace one sequence's status, bumping its version.
pub async fn set_sequence_status_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    status: &str,
) -> Result<Option<SequenceRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE demand_sequence
            SET status = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {SEQUENCE_COLUMNS}"
    );
    sqlx::query_as::<_, SequenceRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(status)
        .fetch_optional(&mut *conn)
        .await
}

/// One `demand_sequence_step` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SequenceStepRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning sequence.
    pub sequence_id: Uuid,
    /// Step order within the sequence (1-based, unique per sequence).
    pub position: i32,
    /// Delay in hours after the previous step (or after enrollment for the first step).
    pub delay_hours: i32,
    /// `email | action`.
    pub step_kind: String,
    /// The email template key for an `email` step.
    pub email_template_ref: Option<String>,
    /// The registered action name for an `action` step.
    pub action_name: Option<String>,
    /// The action input for an `action` step (always a JSON object).
    pub step_input: Value,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// A sequence step to insert.
#[derive(Clone, Debug)]
pub struct NewSequenceStep<'a> {
    /// The owning sequence.
    pub sequence_id: Uuid,
    /// Step order within the sequence.
    pub position: i32,
    /// Delay in hours after the previous step.
    pub delay_hours: i32,
    /// `email | action`.
    pub step_kind: &'a str,
    /// The email template key for an `email` step.
    pub email_template_ref: Option<&'a str>,
    /// The registered action name for an `action` step.
    pub action_name: Option<&'a str>,
    /// The action input for an `action` step.
    pub step_input: &'a Value,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

/// Insert one ordered sequence step.
pub async fn insert_sequence_step_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewSequenceStep<'_>,
) -> Result<SequenceStepRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO demand_sequence_step
             (tenant_id, sequence_id, position, delay_hours, step_kind,
              email_template_ref, action_name, step_input, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING {STEP_COLUMNS}"
    );
    sqlx::query_as::<_, SequenceStepRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.sequence_id)
        .bind(new.position)
        .bind(new.delay_hours)
        .bind(new.step_kind)
        .bind(new.email_template_ref)
        .bind(new.action_name)
        .bind(new.step_input)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Read one sequence step by id in the caller's tenant.
pub async fn get_sequence_step_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    sequence_id: Uuid,
    id: Uuid,
) -> Result<Option<SequenceStepRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {STEP_COLUMNS} FROM demand_sequence_step
          WHERE tenant_id = $1 AND sequence_id = $2 AND id = $3"
    );
    sqlx::query_as::<_, SequenceStepRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(sequence_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Every step of a sequence in ascending position order.
pub async fn list_sequence_steps_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    sequence_id: Uuid,
) -> Result<Vec<SequenceStepRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {STEP_COLUMNS} FROM demand_sequence_step
          WHERE tenant_id = $1 AND sequence_id = $2
          ORDER BY position ASC, id ASC"
    );
    sqlx::query_as::<_, SequenceStepRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(sequence_id)
        .fetch_all(&mut *conn)
        .await
}

/// Number of steps currently attached to a sequence.
pub async fn count_sequence_steps_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    sequence_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*)::bigint FROM demand_sequence_step
          WHERE tenant_id = $1 AND sequence_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(sequence_id)
    .fetch_one(&mut *conn)
    .await
}

/// The highest step position of a sequence, or 0 when it has no steps.
pub async fn max_sequence_step_position_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    sequence_id: Uuid,
) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE(MAX(position), 0)::int FROM demand_sequence_step
          WHERE tenant_id = $1 AND sequence_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(sequence_id)
    .fetch_one(&mut *conn)
    .await
}

/// The next pending step at or after `min_position`, in ascending position order.
pub async fn next_sequence_step_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    sequence_id: Uuid,
    min_position: i32,
) -> Result<Option<SequenceStepRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {STEP_COLUMNS} FROM demand_sequence_step
          WHERE tenant_id = $1 AND sequence_id = $2 AND position >= $3
          ORDER BY position ASC, id ASC
          LIMIT 1"
    );
    sqlx::query_as::<_, SequenceStepRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(sequence_id)
        .bind(min_position)
        .fetch_optional(&mut *conn)
        .await
}

/// Whether a step exists after `position` in the sequence.
pub async fn has_sequence_step_after_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    sequence_id: Uuid,
    position: i32,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM demand_sequence_step
             WHERE tenant_id = $1 AND sequence_id = $2 AND position > $3
         )",
    )
    .bind(tenant.as_uuid())
    .bind(sequence_id)
    .bind(position)
    .fetch_one(&mut *conn)
    .await
}

/// One `demand_sequence_enrollment` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SequenceEnrollmentRecord {
    /// Row id.
    pub id: Uuid,
    /// The sequence the lead is enrolled in.
    pub sequence_id: Uuid,
    /// The `lead` row when the enrollment came from one.
    pub lead_id: Option<Uuid>,
    /// The lead card the enrollment is anchored to.
    pub card_id: Uuid,
    /// The normalised email address the steps address.
    pub email: String,
    /// `active | completed | stopped | suppressed`.
    pub state: String,
    /// The next pending step position.
    pub next_step_position: i32,
    /// When the last step executed, when one has.
    pub last_step_at: Option<DateTime<Utc>>,
    /// Executed step count for the enrollment.
    pub step_count: i32,
    /// Row version.
    pub version: i64,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last write instant.
    pub updated_at: DateTime<Utc>,
}

/// An enrollment to insert.
#[derive(Clone, Debug)]
pub struct NewSequenceEnrollment<'a> {
    /// The sequence.
    pub sequence_id: Uuid,
    /// The `lead` row, when the enrollment came from one.
    pub lead_id: Option<Uuid>,
    /// The lead card.
    pub card_id: Uuid,
    /// The normalised email address.
    pub email: &'a str,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

/// Insert one enrollment (first pending step position 1, state active).
pub async fn insert_sequence_enrollment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewSequenceEnrollment<'_>,
) -> Result<SequenceEnrollmentRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO demand_sequence_enrollment
             (tenant_id, sequence_id, lead_id, card_id, email, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {ENROLLMENT_COLUMNS}"
    );
    sqlx::query_as::<_, SequenceEnrollmentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.sequence_id)
        .bind(new.lead_id)
        .bind(new.card_id)
        .bind(new.email)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Read one enrollment by id in the caller's tenant.
pub async fn get_sequence_enrollment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<SequenceEnrollmentRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {ENROLLMENT_COLUMNS} FROM demand_sequence_enrollment
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as::<_, SequenceEnrollmentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// The enrollment of one card in one sequence, when one exists.
pub async fn get_enrollment_by_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    sequence_id: Uuid,
    card_id: Uuid,
) -> Result<Option<SequenceEnrollmentRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {ENROLLMENT_COLUMNS} FROM demand_sequence_enrollment
          WHERE tenant_id = $1 AND sequence_id = $2 AND card_id = $3"
    );
    sqlx::query_as::<_, SequenceEnrollmentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(sequence_id)
        .bind(card_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Advance one enrollment after a successful step: move the next pending position, count the
/// executed step, record the step instant and set the new state, bumping the version.
pub async fn advance_enrollment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    enrollment_id: Uuid,
    next_step_position: i32,
    state: &str,
) -> Result<Option<SequenceEnrollmentRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE demand_sequence_enrollment
            SET next_step_position = $3,
                step_count = step_count + 1,
                last_step_at = now(),
                state = $4,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {ENROLLMENT_COLUMNS}"
    );
    sqlx::query_as::<_, SequenceEnrollmentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(enrollment_id)
        .bind(next_step_position)
        .bind(state)
        .fetch_optional(&mut *conn)
        .await
}

/// One `lead` row read for enrollment/consent checks (the columns the sequence family needs).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct EnrollmentLeadRecord {
    /// The lead row id.
    pub id: Uuid,
    /// The lead card.
    pub card_id: Uuid,
    /// The contact email, when recorded.
    pub email: Option<String>,
    /// Whether consent to contact is recorded.
    pub consent_to_contact: bool,
}

/// Read one lead row in the caller's tenant.
pub async fn get_lead_for_enrollment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    lead_id: Uuid,
) -> Result<Option<EnrollmentLeadRecord>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, card_id, email, consent_to_contact
           FROM lead
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(lead_id)
    .fetch_optional(&mut *conn)
    .await
}

/// One active `email_template` document resolved by its `meta.key`.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct EmailTemplateRecord {
    /// The template document id.
    pub document_id: Uuid,
    /// The subject template.
    pub subject: Option<String>,
    /// The plain-text body template.
    pub body: Option<String>,
    /// The optional HTML body template.
    pub html_body: Option<String>,
}

/// Resolve the newest active `email_template` document carrying `meta.key = template_ref`.
pub async fn find_email_template_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    template_ref: &str,
) -> Result<Option<EmailTemplateRecord>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id AS document_id,
                meta->>'subject' AS subject,
                meta->>'body' AS body,
                meta->>'html_body' AS html_body
           FROM document
          WHERE tenant_id = $1
            AND status = 'active'
            AND meta->>'kind' = 'email_template'
            AND meta->>'key' = $2
          ORDER BY updated_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(template_ref)
    .fetch_optional(&mut *conn)
    .await
}

/// One `demand_sequence_step_execution` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct StepExecutionRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning sequence.
    pub sequence_id: Uuid,
    /// The enrollment the step ran for.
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
    /// A short credential-free detail.
    pub detail: Option<String>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Recording instant.
    pub created_at: DateTime<Utc>,
}

/// A step execution to append.
#[derive(Clone, Debug)]
pub struct NewStepExecution<'a> {
    /// The owning sequence.
    pub sequence_id: Uuid,
    /// The enrollment.
    pub enrollment_id: Uuid,
    /// The executed step.
    pub step_id: Uuid,
    /// The executed step position.
    pub step_position: i32,
    /// `succeeded | refused | failed`.
    pub outcome: &'a str,
    /// The named refusal code for a refused outcome.
    pub outcome_code: Option<&'a str>,
    /// The dispatched action name.
    pub action_name: Option<&'a str>,
    /// The nested `action_invocation` row.
    pub action_invocation_id: Option<Uuid>,
    /// The nested `email_send` row.
    pub email_send_id: Option<Uuid>,
    /// A short detail.
    pub detail: Option<&'a str>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

/// Append one step-execution record.
pub async fn insert_step_execution_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewStepExecution<'_>,
) -> Result<StepExecutionRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO demand_sequence_step_execution
             (tenant_id, sequence_id, enrollment_id, step_id, step_position, outcome,
              outcome_code, action_name, action_invocation_id, email_send_id, detail,
              created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         RETURNING {EXECUTION_COLUMNS}"
    );
    sqlx::query_as::<_, StepExecutionRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.sequence_id)
        .bind(new.enrollment_id)
        .bind(new.step_id)
        .bind(new.step_position)
        .bind(new.outcome)
        .bind(new.outcome_code)
        .bind(new.action_name)
        .bind(new.action_invocation_id)
        .bind(new.email_send_id)
        .bind(new.detail)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Count the succeeded step executions of a sequence in the last `hours` hours.
pub async fn count_recent_succeeded_executions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    sequence_id: Uuid,
    hours: i32,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*)::bigint
           FROM demand_sequence_step_execution
          WHERE tenant_id = $1
            AND sequence_id = $2
            AND outcome = 'succeeded'
            AND created_at > now() - ($3::int * interval '1 hour')",
    )
    .bind(tenant.as_uuid())
    .bind(sequence_id)
    .bind(hours)
    .fetch_one(&mut *conn)
    .await
}

/// Take the transaction-scoped advisory lock that serialises step execution of one enrollment.
pub async fn lock_enrollment_tx(conn: &mut PgConnection, key: &str) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(key)
        .execute(&mut *conn)
        .await?;
    Ok(())
}
