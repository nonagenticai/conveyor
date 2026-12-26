//! R3 of the research capability (`docs/plans/research-capability/README.md` §4.3 item 5;
//! tracking issue #3423): the typed observation.
//!
//! A `research_observation` is one extracted value — `subject`, `field`, `value` — resolved to
//! the exact `research_evidence` row it came from, optionally under a `protocol_version`. Its
//! content is written once with a canonical `content_hash` and never edited (the runtime role
//! keeps UPDATE on the lifecycle columns only; the `research_observation_immutable` trigger
//! refuses a content rewrite or an illegal transition). The lifecycle is
//! `proposed -> accepted | rejected` and `accepted -> superseded`:
//!
//! * acceptance is the approved `research.observation.accept` gate — `approvals.decide` calls
//!   [`apply_observation_accept_tx`] in its own transaction, so an observation is never
//!   accepted without an approval decision that names the human decider;
//! * rejection is the direct `research.observation_reject` act on a proposed row;
//! * supersession is the approved `research.observation.supersede` gate — a correction is a
//!   new accepted observation and the gate flips the prior accepted row to `superseded`,
//!   naming its successor and the approval.
//!
//! The table is tenant-scoped with forced RLS; every query also binds `tenant_id` explicitly.

use crate::research_bitemporal::BitemporalInterval;
use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a research observation read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchObservationStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the observation model refuses (`observation_invalid`).
    #[error("observation_invalid: {0}")]
    Invalid(&'static str),
    /// Only a proposed observation can be accepted or rejected.
    #[error("observation_not_proposed: the observation is {0}, not proposed")]
    NotProposed(String),
    /// A supersession needs both the superseded row and its successor to be accepted.
    #[error(
        "observation_supersede_requires_accepted: the {role} observation is {state}, not accepted"
    )]
    SupersedeRequiresAccepted {
        /// Which side of the supersession is refused (`superseded` or `successor`).
        role: &'static str,
        /// The state the row is in.
        state: String,
    },
    /// A row cannot supersede itself.
    #[error(
        "observation_supersede_same_row: the successor must differ from the superseded observation"
    )]
    SupersedeSameRow,
}

/// One `research_observation` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchObservationRow {
    /// Row id.
    pub id: Uuid,
    /// The protocol version the observation was extracted under, when anchored to one.
    pub protocol_version_id: Option<Uuid>,
    /// The evidence location the observation came from.
    pub evidence_id: Uuid,
    /// The subject the observation is about (a research object identity).
    pub subject: String,
    /// The field name the value is recorded under.
    pub field: String,
    /// The extracted value.
    pub value: Value,
    /// SHA-256 of the canonical observation content.
    pub content_hash: String,
    /// `proposed | accepted | rejected | superseded`.
    pub state: String,
    /// Who proposed the observation.
    pub proposed_by: Option<Uuid>,
    /// `user | agent | service`.
    pub proposed_by_kind: String,
    /// Who accepted the observation (the gate's human decider).
    pub accepted_by: Option<Uuid>,
    /// When the acceptance was applied.
    pub accepted_at: Option<DateTime<Utc>>,
    /// The approval row that accepted the observation.
    pub approval_id: Option<Uuid>,
    /// Who rejected the observation.
    pub rejected_by: Option<Uuid>,
    /// When the observation was rejected.
    pub rejected_at: Option<DateTime<Utc>>,
    /// Why the observation was rejected.
    pub rejection_reason: String,
    /// The prior observation this row corrects, when recorded at proposal.
    pub supersedes_id: Option<Uuid>,
    /// The accepted observation that supersedes this row, once the supersede gate is approved.
    pub superseded_by: Option<Uuid>,
    /// When the supersession was applied.
    pub superseded_at: Option<DateTime<Utc>>,
    /// The approval row that approved the supersession.
    pub supersede_approval_id: Option<Uuid>,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
    /// Start of the valid-time interval (`[valid_from, valid_to)`, R20-N).
    pub valid_from: DateTime<Utc>,
    /// End of the valid-time interval, when closed (R20-N).
    pub valid_to: Option<DateTime<Utc>>,
    /// Start of the knowledge-time interval (`[known_from, known_to)`, R20-N).
    pub known_from: DateTime<Utc>,
    /// End of the knowledge-time interval, when closed (R20-N).
    pub known_to: Option<DateTime<Utc>>,
}

/// One observation to propose.
#[derive(Clone, Debug)]
pub struct NewResearchObservation {
    /// The protocol version to anchor the observation to, if any.
    pub protocol_version_id: Option<Uuid>,
    /// The evidence location the observation comes from.
    pub evidence_id: Uuid,
    /// The subject the observation is about.
    pub subject: String,
    /// The field name the value is recorded under.
    pub field: String,
    /// The extracted value.
    pub value: Value,
    /// The prior observation this row corrects, if any.
    pub supersedes_id: Option<Uuid>,
    /// Free metadata (a JSON object).
    pub meta: Value,
    /// The proposing actor.
    pub proposed_by: Option<Uuid>,
    /// `user | agent | service`.
    pub proposed_by_kind: String,
    /// The bitemporal interval the assertion is recorded under (`R20-N`).
    pub bitemporal: BitemporalInterval,
}

const OBSERVATION_COLUMNS: &str = "id, protocol_version_id, evidence_id, subject, field, value, \
                                   content_hash, state, proposed_by, proposed_by_kind, \
                                   accepted_by, accepted_at, approval_id, rejected_by, \
                                   rejected_at, rejection_reason, supersedes_id, superseded_by, \
                                   superseded_at, supersede_approval_id, meta, version, \
                                   created_at, updated_at, valid_from, valid_to, known_from, \
                                   known_to";

/// The canonical content hash of an observation: the fields that are immutable once written
/// (the subject and field as stored — trimmed).
pub fn observation_content_hash(input: &NewResearchObservation) -> String {
    content_hash(&json!({
        "protocol_version_id": input.protocol_version_id,
        "evidence_id": input.evidence_id,
        "subject": input.subject.trim(),
        "field": input.field.trim(),
        "value": input.value,
        "supersedes_id": input.supersedes_id,
    }))
}

/// Propose one observation in the caller's tenant.
///
/// The evidence row, the protocol version (when named) and the superseded observation (when
/// named) must exist in this tenant — a cross-tenant id is `NotFound`, never a silent link.
/// The observation starts `proposed`: it is accepted only through the
/// `research.observation.accept` approval gate.
pub async fn observation_propose_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchObservation,
) -> Result<ResearchObservationRow, ResearchObservationStoreError> {
    let subject = input.subject.trim();
    if subject.is_empty() {
        return Err(ResearchObservationStoreError::Invalid(
            "subject must not be empty",
        ));
    }
    let field = input.field.trim();
    if field.is_empty() {
        return Err(ResearchObservationStoreError::Invalid(
            "field must not be empty",
        ));
    }
    if !(input.proposed_by_kind == "user"
        || input.proposed_by_kind == "agent"
        || input.proposed_by_kind == "service")
    {
        return Err(ResearchObservationStoreError::Invalid(
            "proposed_by_kind is user, agent or service",
        ));
    }
    let evidence_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM research_evidence WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(input.evidence_id)
            .fetch_optional(&mut *conn)
            .await?;
    if evidence_exists.is_none() {
        return Err(ResearchObservationStoreError::NotFound("research evidence"));
    }
    if let Some(protocol_version_id) = input.protocol_version_id {
        let exists: Option<i32> = sqlx::query_scalar(
            "SELECT 1 FROM research_protocol_version WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .fetch_optional(&mut *conn)
        .await?;
        if exists.is_none() {
            return Err(ResearchObservationStoreError::NotFound(
                "research protocol version",
            ));
        }
    }
    if let Some(supersedes_id) = input.supersedes_id {
        let exists: Option<i32> = sqlx::query_scalar(
            "SELECT 1 FROM research_observation WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(supersedes_id)
        .fetch_optional(&mut *conn)
        .await?;
        if exists.is_none() {
            return Err(ResearchObservationStoreError::NotFound(
                "research observation",
            ));
        }
    }
    let hash = observation_content_hash(input);
    let interval = input
        .bitemporal
        .resolve(Utc::now())
        .map_err(ResearchObservationStoreError::Invalid)?;
    let sql = format!(
        "INSERT INTO research_observation
             (tenant_id, protocol_version_id, evidence_id, subject, field, value, content_hash,
              proposed_by, proposed_by_kind, supersedes_id, meta, valid_from, valid_to,
              known_from, known_to)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
         RETURNING {OBSERVATION_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.protocol_version_id)
        .bind(input.evidence_id)
        .bind(subject)
        .bind(field)
        .bind(&input.value)
        .bind(&hash)
        .bind(input.proposed_by)
        .bind(&input.proposed_by_kind)
        .bind(input.supersedes_id)
        .bind(&input.meta)
        .bind(interval.valid_from)
        .bind(interval.valid_to)
        .bind(interval.known_from)
        .bind(interval.known_to)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one observation by id, in the caller's tenant.
pub async fn observation_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    observation_id: Uuid,
) -> Result<ResearchObservationRow, ResearchObservationStoreError> {
    let sql = format!(
        "SELECT {OBSERVATION_COLUMNS} FROM research_observation
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(observation_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchObservationStoreError::NotFound(
            "research observation",
        ))
}

/// List the tenant's observations, newest first, optionally narrowed by protocol version,
/// evidence or state.
pub async fn observation_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Option<Uuid>,
    evidence_id: Option<Uuid>,
    state: Option<&str>,
    limit: i64,
) -> Result<Vec<ResearchObservationRow>, ResearchObservationStoreError> {
    let sql = format!(
        "SELECT {OBSERVATION_COLUMNS} FROM research_observation
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR protocol_version_id = $2)
            AND ($3::uuid IS NULL OR evidence_id = $3)
            AND ($4::text IS NULL OR state = $4)
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(evidence_id)
        .bind(state)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

fn map_evidence_error(
    error: crate::research_evidence::ResearchEvidenceStoreError,
) -> ResearchObservationStoreError {
    use crate::research_evidence::ResearchEvidenceStoreError as E;
    match error {
        E::Database(error) => ResearchObservationStoreError::Database(error),
        E::NotFound(_) => ResearchObservationStoreError::Invalid(
            "the observation's evidence row no longer exists in this tenant",
        ),
        E::Invalid(detail) => ResearchObservationStoreError::Invalid(detail),
        E::DocumentWithoutHash => ResearchObservationStoreError::Invalid(
            "the observation's evidence document has no content hash to pin",
        ),
    }
}

/// Verify the observation's evidence row still resolves to the hash pinned at capture.
async fn verify_observation_evidence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    observation: &ResearchObservationRow,
) -> Result<(), ResearchObservationStoreError> {
    let evidence =
        crate::research_evidence::evidence_get_tx(&mut *conn, tenant, observation.evidence_id)
            .await
            .map_err(map_evidence_error)?;
    let resolution =
        crate::research_evidence::evidence_resolution_tx(&mut *conn, tenant, &evidence)
            .await
            .map_err(map_evidence_error)?;
    if !resolution.resolves {
        return Err(ResearchObservationStoreError::Invalid(
            "the evidence no longer resolves to the hash pinned at capture",
        ));
    }
    Ok(())
}

/// Whether one observation is acceptable: the row exists, is `proposed`, and its evidence row
/// still resolves to the hash pinned at capture.
///
/// Read before opening the acceptance gate, so a request for a settled row or unresolvable
/// evidence is refused with its own code instead of opening a gate whose approval would fail.
pub async fn observation_accept_check_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    observation_id: Uuid,
) -> Result<ResearchObservationRow, ResearchObservationStoreError> {
    let observation = observation_get_tx(&mut *conn, tenant, observation_id).await?;
    if observation.state != "proposed" {
        return Err(ResearchObservationStoreError::NotProposed(
            observation.state,
        ));
    }
    verify_observation_evidence_tx(&mut *conn, tenant, &observation).await?;
    Ok(observation)
}

/// Reject one proposed observation: `proposed -> rejected`, naming the rejecter and the reason.
pub async fn observation_reject_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    observation_id: Uuid,
    rejected_by: Option<Uuid>,
    reason: &str,
) -> Result<ResearchObservationRow, ResearchObservationStoreError> {
    // Rejection only needs a proposed row: an observation whose evidence no longer resolves
    // must still be rejectable.
    let observation = observation_get_tx(&mut *conn, tenant, observation_id).await?;
    if observation.state != "proposed" {
        return Err(ResearchObservationStoreError::NotProposed(
            observation.state,
        ));
    }
    if rejected_by.is_none() {
        return Err(ResearchObservationStoreError::Invalid(
            "a rejection names the rejecting member",
        ));
    }
    let sql = format!(
        "UPDATE research_observation
            SET state = 'rejected',
                rejected_by = $3,
                rejected_at = now(),
                rejection_reason = $4,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND state = 'proposed'
         RETURNING {OBSERVATION_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(observation_id)
        .bind(rejected_by)
        .bind(reason.trim())
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchObservationStoreError::NotFound(
            "research observation",
        ))?;
    Ok(row)
}

/// Apply an approved acceptance to one observation. Called inside `approvals.decide`'s
/// transaction; a failed effect rolls the decision back.
///
/// An already-accepted row is returned unchanged (a no-op); any other settled state is refused
/// — an accepted observation is never re-accepted and a rejected or superseded row is history.
pub async fn apply_observation_accept_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    observation_id: Uuid,
    approval_id: Uuid,
    approver: Option<Uuid>,
) -> Result<ResearchObservationRow, ResearchObservationStoreError> {
    let observation = observation_get_tx(&mut *conn, tenant, observation_id).await?;
    if observation.state == "accepted" {
        return Ok(observation);
    }
    if observation.state != "proposed" {
        return Err(ResearchObservationStoreError::NotProposed(
            observation.state,
        ));
    }
    if approver.is_none() {
        return Err(ResearchObservationStoreError::Invalid(
            "an acceptance names the accepting member",
        ));
    }
    // Re-verify the evidence at the gate's effect: the target may have changed since the gate
    // was opened.
    verify_observation_evidence_tx(&mut *conn, tenant, &observation).await?;
    let sql = format!(
        "UPDATE research_observation
            SET state = 'accepted',
                accepted_by = $3,
                accepted_at = now(),
                approval_id = $4,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND state = 'proposed'
         RETURNING {OBSERVATION_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(observation_id)
        .bind(approver)
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchObservationStoreError::NotProposed(
            "settled".to_owned(),
        ))?;
    Ok(row)
}

/// Check that one observation can supersede another: both rows exist, they differ, and both
/// are `accepted` (the correction must itself have passed its acceptance gate).
pub async fn observation_supersede_check_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    observation_id: Uuid,
    successor_id: Uuid,
) -> Result<(ResearchObservationRow, ResearchObservationRow), ResearchObservationStoreError> {
    let old = observation_get_tx(&mut *conn, tenant, observation_id).await?;
    if old.state != "accepted" {
        return Err(ResearchObservationStoreError::SupersedeRequiresAccepted {
            role: "superseded",
            state: old.state,
        });
    }
    if observation_id == successor_id {
        return Err(ResearchObservationStoreError::SupersedeSameRow);
    }
    let successor = observation_get_tx(&mut *conn, tenant, successor_id).await?;
    if successor.state != "accepted" {
        return Err(ResearchObservationStoreError::SupersedeRequiresAccepted {
            role: "successor",
            state: successor.state,
        });
    }
    Ok((old, successor))
}

/// Apply an approved supersession: the accepted observation becomes `superseded`, naming its
/// successor and the approval. Called inside `approvals.decide`'s transaction.
pub async fn apply_observation_supersede_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    observation_id: Uuid,
    successor_id: Uuid,
    approval_id: Uuid,
) -> Result<ResearchObservationRow, ResearchObservationStoreError> {
    observation_supersede_check_tx(&mut *conn, tenant, observation_id, successor_id).await?;
    let sql = format!(
        "UPDATE research_observation
            SET state = 'superseded',
                superseded_by = $3,
                superseded_at = now(),
                supersede_approval_id = $4,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND state = 'accepted'
         RETURNING {OBSERVATION_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(observation_id)
        .bind(successor_id)
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchObservationStoreError::NotFound(
            "research observation",
        ))?;
    Ok(row)
}

/// List observations with an optional transaction-time `as_of` and valid-time `valid_at`
/// filter: both windows are half-open (`from <= t < to`), R20-N.
#[allow(clippy::too_many_arguments)]
pub async fn observation_list_as_of_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Option<Uuid>,
    evidence_id: Option<Uuid>,
    state: Option<&str>,
    as_of: Option<DateTime<Utc>>,
    valid_at: Option<DateTime<Utc>>,
    limit: i64,
) -> Result<Vec<ResearchObservationRow>, ResearchObservationStoreError> {
    let sql = format!(
        "SELECT {OBSERVATION_COLUMNS} FROM research_observation
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR protocol_version_id = $2)
            AND ($3::uuid IS NULL OR evidence_id = $3)
            AND ($4::text IS NULL OR state = $4)
            AND ($5::timestamptz IS NULL
                 OR (known_from <= $5 AND (known_to IS NULL OR $5 < known_to)))
            AND ($6::timestamptz IS NULL
                 OR (valid_from <= $6 AND (valid_to IS NULL OR $6 < valid_to)))
          ORDER BY created_at DESC, id DESC
          LIMIT $7"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(evidence_id)
        .bind(state)
        .bind(as_of)
        .bind(valid_at)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}
