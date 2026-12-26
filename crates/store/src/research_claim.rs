//! R3 of the research capability (`docs/plans/research-capability/README.md` §4.3 item 6;
//! tracking issue #3423): the typed claim, its evidence links and the interpretation ceiling.
//!
//! A `research_claim` is a typed assertion — `finding | recommendation | interpretation |
//! mapping | hypothesis` — with its `assertion_basis` (`evidence` or `expert_assertion` +
//! required `basis_text`) and a nullable `interpretation_state` (`machine_proposed |
//! non_authoritative_summary | authoritative`). Its content is written once with a canonical
//! `content_hash` and never edited: the runtime role keeps UPDATE on the lifecycle columns
//! only and the `research_claim_immutable` trigger refuses a content rewrite or an illegal
//! transition. The lifecycle is `proposed -> accepted | rejected` and `accepted -> superseded`.
//!
//! Evidence links (`research_claim_evidence`, `supports | refutes | context`) attach to a
//! `proposed` claim only; once the claim leaves `proposed` its evidence set is frozen (the
//! `research_claim_evidence_frozen` trigger and [`claim_link_evidence_tx`]).
//!
//! Acceptance is the human-only `research.claim.accept` gate and enforces the **interpretation
//! ceiling**: the effective ceiling is the ceiling of the project's pinned
//! `research_profile_version` (`definition.interpretation_ceiling`, default
//! `machine_proposed` when the project is unpinned), hard-capped at `machine_proposed` while
//! the legal-governance authority seat is vacant. The seat is the tenant's active `position`
//! holding an allowed `position_authority` row for `research.interpretation_accept` at
//! decision class `approve`; its `holder_user_id` is the seated holder. An interpretation
//! above `machine_proposed` is accepted only when a seated holder with that authority decides
//! the gate ([`approver_holds_interpretation_authority_tx`]).
//!
//! Supersession is the separate human-only `research.claim.supersede` gate: a correction is a
//! new accepted claim and the gate flips the prior accepted row to `superseded`, naming its
//! successor and the approval.
//!
//! The tables are tenant-scoped with forced RLS; every query also binds `tenant_id`
//! explicitly.

use crate::research_bitemporal::BitemporalInterval;
use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// The closed claim-kind vocabulary — the migration's CHECK.
pub const CLAIM_KINDS: [&str; 5] = [
    "finding",
    "recommendation",
    "interpretation",
    "mapping",
    "hypothesis",
];
/// The closed assertion-basis vocabulary.
pub const ASSERTION_BASES: [&str; 2] = ["evidence", "expert_assertion"];
/// The interpretation-state ladder, lowest first.
pub const INTERPRETATION_STATES: [&str; 3] = [
    "machine_proposed",
    "non_authoritative_summary",
    "authoritative",
];
/// The ceiling every unpinned project gets — and the vacancy cap while the seat is vacant.
pub const DEFAULT_INTERPRETATION_CEILING: &str = "machine_proposed";
/// The position-authority action the legal-governance seat holds.
pub const INTERPRETATION_AUTHORITY_ACTION: &str = "research.interpretation_accept";
/// The position-authority decision class the interpretation decision belongs to.
pub const INTERPRETATION_AUTHORITY_CLASS: &str = "approve";
/// The closed claim-evidence relation vocabulary.
pub const CLAIM_EVIDENCE_RELATIONS: [&str; 3] = ["supports", "refutes", "context"];

/// The rank of an interpretation state on the ceiling ladder; `None` for an unknown value.
pub fn interpretation_rank(state: &str) -> Option<u8> {
    INTERPRETATION_STATES
        .iter()
        .position(|known| *known == state)
        .map(|index| u8::try_from(index).unwrap_or(u8::MAX))
}

/// Why a research claim read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchClaimStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the claim model refuses (`claim_invalid`).
    #[error("claim_invalid: {0}")]
    Invalid(&'static str),
    /// Only a proposed claim can be accepted or rejected.
    #[error("claim_not_proposed: the claim is {0}, not proposed")]
    NotProposed(String),
    /// A claim with `assertion_basis = 'evidence'` needs at least one evidence link.
    #[error("claim_without_evidence: the claim names no evidence and is not an expert assertion")]
    WithoutEvidence,
    /// The claim's interpretation state sits above the effective ceiling.
    #[error("interpretation_ceiling: {state} is above the effective ceiling {ceiling}")]
    AboveCeiling {
        /// The claim's interpretation state.
        state: String,
        /// The effective ceiling in force.
        ceiling: String,
        /// True when the legal-governance authority seat has no holder.
        seat_vacant: bool,
    },
    /// The claim has left `proposed`; its evidence set is frozen.
    #[error("claim_evidence_frozen: the claim is {0}; a correction is a superseding claim")]
    EvidenceFrozen(String),
    /// A supersession needs both the superseded row and its successor to be accepted.
    #[error("claim_supersede_requires_accepted: the {role} claim is {state}, not accepted")]
    SupersedeRequiresAccepted {
        /// Which side of the supersession is refused (`superseded` or `successor`).
        role: &'static str,
        /// The state the row is in.
        state: String,
    },
    /// A claim cannot supersede itself.
    #[error("claim_supersede_same_row: the successor must differ from the superseded claim")]
    SupersedeSameRow,
    /// The claim has no resolvable evidence and is not an expert assertion.
    #[error("claim_unresolved_evidence: {0}")]
    UnresolvedEvidence(&'static str),
}

/// One `research_claim` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchClaimRow {
    /// Row id.
    pub id: Uuid,
    /// The protocol version the claim was made under, when anchored to one.
    pub protocol_version_id: Option<Uuid>,
    /// `finding | recommendation | interpretation | mapping | hypothesis`.
    pub kind: String,
    /// The claim's statement.
    pub statement: String,
    /// `evidence | expert_assertion`.
    pub assertion_basis: String,
    /// The expert basis when `assertion_basis = 'expert_assertion'`.
    pub basis_text: String,
    /// `machine_proposed | non_authoritative_summary | authoritative | NULL`.
    pub interpretation_state: Option<String>,
    /// SHA-256 of the canonical claim content.
    pub content_hash: String,
    /// `proposed | accepted | rejected | superseded`.
    pub state: String,
    /// Who proposed the claim.
    pub proposed_by: Option<Uuid>,
    /// `user | agent | service`.
    pub proposed_by_kind: String,
    /// Who accepted the claim (the gate's human decider).
    pub accepted_by: Option<Uuid>,
    /// When the acceptance was applied.
    pub accepted_at: Option<DateTime<Utc>>,
    /// The approval row that accepted the claim.
    pub approval_id: Option<Uuid>,
    /// Who rejected the claim.
    pub rejected_by: Option<Uuid>,
    /// When the claim was rejected.
    pub rejected_at: Option<DateTime<Utc>>,
    /// Why the claim was rejected.
    pub rejection_reason: String,
    /// The prior claim this row corrects, when recorded at proposal.
    pub supersedes_id: Option<Uuid>,
    /// The accepted claim that supersedes this row, once the supersede gate is approved.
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

/// One `research_claim_evidence` link row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchClaimEvidenceRow {
    /// Row id.
    pub id: Uuid,
    /// The claim the link attaches to.
    pub claim_id: Uuid,
    /// The evidence location the claim cites.
    pub evidence_id: Uuid,
    /// `supports | refutes | context`.
    pub relation: String,
    /// The linker's note.
    pub note: String,
    /// Who linked the evidence.
    pub created_by: Option<Uuid>,
    /// Link instant.
    pub created_at: DateTime<Utc>,
}

/// A claim reference used by the reverse half of a trace.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchClaimRef {
    /// Row id.
    pub id: Uuid,
    /// The claim kind.
    pub kind: String,
    /// The claim state.
    pub state: String,
    /// The claim statement.
    pub statement: String,
}

/// One claim to propose.
#[derive(Clone, Debug)]
pub struct NewResearchClaim {
    /// The protocol version to anchor the claim to, if any.
    pub protocol_version_id: Option<Uuid>,
    /// `finding | recommendation | interpretation | mapping | hypothesis`.
    pub kind: String,
    /// The claim's statement.
    pub statement: String,
    /// `evidence | expert_assertion`.
    pub assertion_basis: String,
    /// The expert basis when `assertion_basis = 'expert_assertion'`.
    pub basis_text: String,
    /// The interpretation state, when the claim makes one.
    pub interpretation_state: Option<String>,
    /// The prior claim this row corrects, if any.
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

/// One evidence link to add to a proposed claim.
#[derive(Clone, Debug)]
pub struct NewClaimEvidenceLink {
    /// The claim the link attaches to.
    pub claim_id: Uuid,
    /// The evidence location the claim cites.
    pub evidence_id: Uuid,
    /// `supports | refutes | context`.
    pub relation: String,
    /// The linker's note.
    pub note: String,
    /// The linking actor.
    pub created_by: Option<Uuid>,
}

/// The interpretation authority in force for one claim.
#[derive(Clone, Debug)]
pub struct InterpretationAuthority {
    /// The pinned profile version that set the ceiling, when the project is pinned.
    pub profile_version_id: Option<Uuid>,
    /// The ceiling the pinned profile declares (`machine_proposed` when unpinned).
    pub profile_ceiling: String,
    /// The active legal-governance seat holding `research.interpretation_accept`, if any.
    pub seat_position_id: Option<Uuid>,
    /// The seat's holder, when the seat is seated.
    pub seat_holder_user_id: Option<Uuid>,
    /// The effective ceiling: the profile ceiling, capped at `machine_proposed` while vacant.
    pub effective_ceiling: String,
}

/// The acceptance pre-check result: the claim and the authority that was checked.
#[derive(Clone, Debug)]
pub struct ClaimAcceptCheck {
    /// The proposed claim.
    pub claim: ResearchClaimRow,
    /// The interpretation authority in force.
    pub authority: InterpretationAuthority,
}

const CLAIM_COLUMNS: &str = "id, protocol_version_id, kind, statement, assertion_basis, \
                             basis_text, interpretation_state, content_hash, state, proposed_by, \
                             proposed_by_kind, accepted_by, accepted_at, approval_id, rejected_by, \
                             rejected_at, rejection_reason, supersedes_id, superseded_by, \
                             superseded_at, supersede_approval_id, meta, version, created_at, \
                             updated_at, valid_from, valid_to, known_from, known_to";

const LINK_COLUMNS: &str = "id, claim_id, evidence_id, relation, note, created_by, created_at";

/// The canonical content hash of a claim: the fields that are immutable once written.
pub fn claim_content_hash(input: &NewResearchClaim) -> String {
    content_hash(&json!({
        "protocol_version_id": input.protocol_version_id,
        "kind": input.kind,
        "statement": input.statement.trim(),
        "assertion_basis": input.assertion_basis,
        "basis_text": input.basis_text.trim(),
        "interpretation_state": input.interpretation_state,
        "supersedes_id": input.supersedes_id,
    }))
}

fn map_protocol_error(
    error: crate::research_protocol::ResearchProtocolStoreError,
) -> ResearchClaimStoreError {
    use crate::research_protocol::ResearchProtocolStoreError as E;
    match error {
        E::Database(error) => ResearchClaimStoreError::Database(error),
        E::NotFound(what) => ResearchClaimStoreError::NotFound(what),
        _ => ResearchClaimStoreError::Invalid(
            "the claim's protocol version cannot be read as a locked or draft version",
        ),
    }
}

fn map_profile_error(
    error: crate::research_profile::ResearchProfileStoreError,
) -> ResearchClaimStoreError {
    use crate::research_profile::ResearchProfileStoreError as E;
    match error {
        E::Database(error) => ResearchClaimStoreError::Database(error),
        E::NotFound(what) => ResearchClaimStoreError::NotFound(what),
        _ => ResearchClaimStoreError::Invalid("the pinned research profile version cannot be read"),
    }
}

/// Propose one claim in the caller's tenant.
///
/// The protocol version (when named) and the superseded claim (when named) must exist in this
/// tenant — a cross-tenant id is `NotFound`, never a silent link. The claim starts `proposed`:
/// it is accepted only through the `research.claim.accept` approval gate, which enforces the
/// interpretation ceiling.
pub async fn claim_propose_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchClaim,
) -> Result<ResearchClaimRow, ResearchClaimStoreError> {
    if !CLAIM_KINDS.contains(&input.kind.as_str()) {
        return Err(ResearchClaimStoreError::Invalid(
            "kind is finding, recommendation, interpretation, mapping or hypothesis",
        ));
    }
    let statement = input.statement.trim();
    if statement.is_empty() {
        return Err(ResearchClaimStoreError::Invalid(
            "statement must not be empty",
        ));
    }
    if !ASSERTION_BASES.contains(&input.assertion_basis.as_str()) {
        return Err(ResearchClaimStoreError::Invalid(
            "assertion_basis is evidence or expert_assertion",
        ));
    }
    let basis_text = input.basis_text.trim();
    if input.assertion_basis == "expert_assertion" && basis_text.is_empty() {
        return Err(ResearchClaimStoreError::Invalid(
            "an expert assertion carries its basis_text",
        ));
    }
    if let Some(state) = input.interpretation_state.as_deref()
        && interpretation_rank(state).is_none()
    {
        return Err(ResearchClaimStoreError::Invalid(
            "interpretation_state is machine_proposed, non_authoritative_summary or authoritative",
        ));
    }
    if input.kind == "interpretation" && input.interpretation_state.is_none() {
        return Err(ResearchClaimStoreError::Invalid(
            "an interpretation claim carries its interpretation_state",
        ));
    }
    if !(input.proposed_by_kind == "user"
        || input.proposed_by_kind == "agent"
        || input.proposed_by_kind == "service")
    {
        return Err(ResearchClaimStoreError::Invalid(
            "proposed_by_kind is user, agent or service",
        ));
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
            return Err(ResearchClaimStoreError::NotFound(
                "research protocol version",
            ));
        }
    }
    if let Some(supersedes_id) = input.supersedes_id {
        let exists: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM research_claim WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(supersedes_id)
                .fetch_optional(&mut *conn)
                .await?;
        if exists.is_none() {
            return Err(ResearchClaimStoreError::NotFound("research claim"));
        }
    }
    let hash = claim_content_hash(input);
    let interval = input
        .bitemporal
        .resolve(Utc::now())
        .map_err(ResearchClaimStoreError::Invalid)?;
    let sql = format!(
        "INSERT INTO research_claim
             (tenant_id, protocol_version_id, kind, statement, assertion_basis, basis_text,
              interpretation_state, content_hash, proposed_by, proposed_by_kind, supersedes_id,
              meta, valid_from, valid_to, known_from, known_to)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
         RETURNING {CLAIM_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.protocol_version_id)
        .bind(&input.kind)
        .bind(statement)
        .bind(&input.assertion_basis)
        .bind(basis_text)
        .bind(&input.interpretation_state)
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

/// Read one claim by id, in the caller's tenant.
pub async fn claim_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    claim_id: Uuid,
) -> Result<ResearchClaimRow, ResearchClaimStoreError> {
    let sql = format!(
        "SELECT {CLAIM_COLUMNS} FROM research_claim
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(claim_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchClaimStoreError::NotFound("research claim"))
}

/// List the tenant's claims, newest first, optionally narrowed by protocol version, state or
/// kind.
pub async fn claim_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Option<Uuid>,
    state: Option<&str>,
    kind: Option<&str>,
    limit: i64,
) -> Result<Vec<ResearchClaimRow>, ResearchClaimStoreError> {
    let sql = format!(
        "SELECT {CLAIM_COLUMNS} FROM research_claim
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR protocol_version_id = $2)
            AND ($3::text IS NULL OR state = $3)
            AND ($4::text IS NULL OR kind = $4)
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(state)
        .bind(kind)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Link one evidence location to a proposed claim.
///
/// The claim must still be `proposed` (its evidence set freezes once it leaves `proposed`),
/// the evidence row must exist in this tenant, and the relation is `supports | refutes |
/// context`. A repeated link is a unique violation the action layer maps to `409 conflict`.
pub async fn claim_link_evidence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewClaimEvidenceLink,
) -> Result<ResearchClaimEvidenceRow, ResearchClaimStoreError> {
    if !CLAIM_EVIDENCE_RELATIONS.contains(&input.relation.as_str()) {
        return Err(ResearchClaimStoreError::Invalid(
            "relation is supports, refutes or context",
        ));
    }
    let claim = claim_get_tx(&mut *conn, tenant, input.claim_id).await?;
    if claim.state != "proposed" {
        return Err(ResearchClaimStoreError::EvidenceFrozen(claim.state));
    }
    let evidence_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM research_evidence WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(input.evidence_id)
            .fetch_optional(&mut *conn)
            .await?;
    if evidence_exists.is_none() {
        return Err(ResearchClaimStoreError::NotFound("research evidence"));
    }
    let sql = format!(
        "INSERT INTO research_claim_evidence
             (tenant_id, claim_id, evidence_id, relation, note, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {LINK_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.claim_id)
        .bind(input.evidence_id)
        .bind(&input.relation)
        .bind(input.note.trim())
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Every evidence link of one claim, oldest first.
pub async fn claim_links_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    claim_id: Uuid,
) -> Result<Vec<ResearchClaimEvidenceRow>, ResearchClaimStoreError> {
    let sql = format!(
        "SELECT {LINK_COLUMNS} FROM research_claim_evidence
          WHERE tenant_id = $1 AND claim_id = $2
          ORDER BY created_at, id"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(claim_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// The pinned profile version's interpretation ceiling for a claim anchored to a protocol
/// version (through the protocol's project), and that version's id when the project is pinned.
async fn profile_interpretation_ceiling_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Option<Uuid>,
) -> Result<(Option<Uuid>, String), ResearchClaimStoreError> {
    let Some(version_id) = protocol_version_id else {
        return Ok((None, DEFAULT_INTERPRETATION_CEILING.to_owned()));
    };
    let version = crate::research_protocol::protocol_version_get_tx(&mut *conn, tenant, version_id)
        .await
        .map_err(map_protocol_error)?;
    let protocol =
        crate::research_protocol::protocol_get_tx(&mut *conn, tenant, version.protocol_id)
            .await
            .map_err(map_protocol_error)?;
    let Some(project_id) = protocol.project_id else {
        return Ok((None, DEFAULT_INTERPRETATION_CEILING.to_owned()));
    };
    let Some(pin) = crate::research_profile::profile_pin_get_tx(&mut *conn, tenant, project_id)
        .await
        .map_err(map_profile_error)?
    else {
        return Ok((None, DEFAULT_INTERPRETATION_CEILING.to_owned()));
    };
    let pinned =
        crate::research_profile::profile_version_get_tx(&mut *conn, tenant, pin.profile_version_id)
            .await
            .map_err(map_profile_error)?;
    let ceiling = pinned
        .definition
        .get("interpretation_ceiling")
        .and_then(Value::as_str)
        .filter(|value| interpretation_rank(value).is_some())
        .unwrap_or(DEFAULT_INTERPRETATION_CEILING)
        .to_owned();
    Ok((Some(pinned.id), ceiling))
}

/// The interpretation authority in force for a claim: the pinned profile ceiling, the
/// legal-governance seat, and the effective ceiling (the profile ceiling, capped at
/// `machine_proposed` while the seat is vacant).
///
/// The seat is the tenant's open or active (not closed) position holding an allowed
/// `position_authority` row for `research.interpretation_accept` at decision class `approve`,
/// preferring a seated seat when more than one exists (the same predicate
/// `position_decision_grant_tx` applies: a closed seat holds no authority, a vacant seat
/// refuses). No seat at all reads as vacant.
pub async fn interpretation_authority_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Option<Uuid>,
) -> Result<InterpretationAuthority, ResearchClaimStoreError> {
    let (profile_version_id, profile_ceiling) =
        profile_interpretation_ceiling_tx(&mut *conn, tenant, protocol_version_id).await?;
    let seat: Option<(Uuid, Option<Uuid>)> = sqlx::query_as(
        "SELECT p.id, p.holder_user_id
           FROM position p
          WHERE p.tenant_id = $1
            AND p.status <> 'closed'
            AND EXISTS (SELECT 1 FROM position_authority a
                         WHERE a.tenant_id = p.tenant_id
                           AND a.position_id = p.id
                           AND a.action = $2
                           AND a.decision_class = $3
                           AND a.allowed)
          ORDER BY (p.holder_user_id IS NULL), (p.status <> 'active'), p.created_at, p.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(INTERPRETATION_AUTHORITY_ACTION)
    .bind(INTERPRETATION_AUTHORITY_CLASS)
    .fetch_optional(&mut *conn)
    .await?;
    let (seat_position_id, seat_holder_user_id) = match seat {
        Some((position_id, holder)) => (Some(position_id), holder),
        None => (None, None),
    };
    let effective_ceiling = if seat_holder_user_id.is_none() {
        DEFAULT_INTERPRETATION_CEILING.to_owned()
    } else {
        profile_ceiling.clone()
    };
    Ok(InterpretationAuthority {
        profile_version_id,
        profile_ceiling,
        seat_position_id,
        seat_holder_user_id,
        effective_ceiling,
    })
}

/// Whether this approver is a seated holder of the legal-governance interpretation authority:
/// an open or active (not closed) position whose holder is the approver and which holds the
/// allowed `research.interpretation_accept` authority row (or, when the seat has no row for
/// the action, a live delegation of the `approve` class to the approver).
pub async fn approver_holds_interpretation_authority_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approver: Uuid,
) -> Result<bool, ResearchClaimStoreError> {
    let holds: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM position p
              WHERE p.tenant_id = $1
                AND p.status <> 'closed'
                AND p.holder_user_id = $2
                AND ( EXISTS (SELECT 1 FROM position_authority a
                               WHERE a.tenant_id = p.tenant_id
                                 AND a.position_id = p.id
                                 AND a.action = $3
                                 AND a.decision_class = $4
                                 AND a.allowed)
                   OR ( NOT EXISTS (SELECT 1 FROM position_authority a
                                     WHERE a.tenant_id = p.tenant_id
                                       AND a.position_id = p.id
                                       AND a.action = $3
                                       AND a.decision_class = $4)
                        AND EXISTS (SELECT 1 FROM position_delegation d
                                     WHERE d.tenant_id = p.tenant_id
                                       AND d.position_id = p.id
                                       AND d.to_user_id = $2
                                       AND d.authority_class = $4
                                       AND d.revoked_at IS NULL
                                       AND d.starts_at <= now()
                                       AND d.ends_at > now())))
         )",
    )
    .bind(tenant.as_uuid())
    .bind(approver)
    .bind(INTERPRETATION_AUTHORITY_ACTION)
    .bind(INTERPRETATION_AUTHORITY_CLASS)
    .fetch_one(&mut *conn)
    .await?;
    Ok(holds)
}

fn map_evidence_error(
    error: crate::research_evidence::ResearchEvidenceStoreError,
) -> ResearchClaimStoreError {
    use crate::research_evidence::ResearchEvidenceStoreError as E;
    match error {
        E::Database(error) => ResearchClaimStoreError::Database(error),
        E::NotFound(_) => ResearchClaimStoreError::UnresolvedEvidence(
            "a linked evidence row no longer exists in this tenant",
        ),
        E::Invalid(detail) => ResearchClaimStoreError::Invalid(detail),
        E::DocumentWithoutHash => ResearchClaimStoreError::UnresolvedEvidence(
            "a linked evidence document has no content hash to pin",
        ),
    }
}

/// Verify an `evidence`-basis claim's links: at least one evidence row and every linked row
/// still resolves to the content hash pinned at capture.
async fn verify_claim_evidence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    claim: &ResearchClaimRow,
) -> Result<(), ResearchClaimStoreError> {
    if claim.assertion_basis != "evidence" {
        return Ok(());
    }
    let evidence_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT evidence_id FROM research_claim_evidence
          WHERE tenant_id = $1 AND claim_id = $2
          ORDER BY evidence_id",
    )
    .bind(tenant.as_uuid())
    .bind(claim.id)
    .fetch_all(&mut *conn)
    .await?;
    if evidence_ids.is_empty() {
        return Err(ResearchClaimStoreError::WithoutEvidence);
    }
    for evidence_id in evidence_ids {
        let evidence = crate::research_evidence::evidence_get_tx(&mut *conn, tenant, evidence_id)
            .await
            .map_err(map_evidence_error)?;
        let resolution =
            crate::research_evidence::evidence_resolution_tx(&mut *conn, tenant, &evidence)
                .await
                .map_err(map_evidence_error)?;
        if !resolution.resolves {
            return Err(ResearchClaimStoreError::UnresolvedEvidence(
                "an evidence link no longer resolves to the hash pinned at capture",
            ));
        }
    }
    Ok(())
}

/// The acceptance pre-check: the claim exists, is `proposed`, names evidence (unless it is an
/// expert assertion), every linked evidence row still resolves to its captured hash, and its
/// interpretation state sits at or below the effective ceiling.
///
/// Run before opening the acceptance gate and again inside the gate's effect, so a refusal
/// names its own code (`claim_not_proposed`, `claim_without_evidence`,
/// `claim_unresolved_evidence`, `interpretation_ceiling`) instead of opening a gate whose
/// approval would fail.
pub async fn claim_accept_check_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    claim_id: Uuid,
) -> Result<ClaimAcceptCheck, ResearchClaimStoreError> {
    let claim = claim_get_tx(&mut *conn, tenant, claim_id).await?;
    if claim.state != "proposed" {
        return Err(ResearchClaimStoreError::NotProposed(claim.state));
    }
    verify_claim_evidence_tx(&mut *conn, tenant, &claim).await?;
    let authority =
        interpretation_authority_tx(&mut *conn, tenant, claim.protocol_version_id).await?;
    if let Some(state) = claim.interpretation_state.as_deref() {
        let state_rank = interpretation_rank(state).unwrap_or(u8::MAX);
        let ceiling_rank = interpretation_rank(&authority.effective_ceiling).unwrap_or(0);
        if state_rank > ceiling_rank {
            return Err(ResearchClaimStoreError::AboveCeiling {
                state: state.to_owned(),
                ceiling: authority.effective_ceiling.clone(),
                seat_vacant: authority.seat_holder_user_id.is_none(),
            });
        }
    }
    Ok(ClaimAcceptCheck { claim, authority })
}

/// Reject one proposed claim: `proposed -> rejected`, naming the rejecter and the reason.
pub async fn claim_reject_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    claim_id: Uuid,
    rejected_by: Option<Uuid>,
    reason: &str,
) -> Result<ResearchClaimRow, ResearchClaimStoreError> {
    let claim = claim_get_tx(&mut *conn, tenant, claim_id).await?;
    if claim.state != "proposed" {
        return Err(ResearchClaimStoreError::NotProposed(claim.state));
    }
    if rejected_by.is_none() {
        return Err(ResearchClaimStoreError::Invalid(
            "a rejection names the rejecting member",
        ));
    }
    let sql = format!(
        "UPDATE research_claim
            SET state = 'rejected',
                rejected_by = $3,
                rejected_at = now(),
                rejection_reason = $4,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND state = 'proposed'
         RETURNING {CLAIM_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(claim_id)
        .bind(rejected_by)
        .bind(reason.trim())
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchClaimStoreError::NotFound("research claim"))?;
    Ok(row)
}

/// Apply an approved acceptance to one claim. Called inside `approvals.decide`'s transaction;
/// a failed effect rolls the decision back.
///
/// An already-accepted row is returned unchanged (a no-op); any other settled state is refused
/// — an accepted claim is never re-accepted and a rejected or superseded row is history.
pub async fn apply_claim_accept_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    claim_id: Uuid,
    approval_id: Uuid,
    approver: Option<Uuid>,
) -> Result<ResearchClaimRow, ResearchClaimStoreError> {
    let claim = claim_get_tx(&mut *conn, tenant, claim_id).await?;
    if claim.state == "accepted" {
        return Ok(claim);
    }
    if claim.state != "proposed" {
        return Err(ResearchClaimStoreError::NotProposed(claim.state));
    }
    if approver.is_none() {
        return Err(ResearchClaimStoreError::Invalid(
            "an acceptance names the accepting member",
        ));
    }
    // Re-verify the evidence at the gate's effect: the target may have changed since the gate
    // was opened.
    verify_claim_evidence_tx(&mut *conn, tenant, &claim).await?;
    let sql = format!(
        "UPDATE research_claim
            SET state = 'accepted',
                accepted_by = $3,
                accepted_at = now(),
                approval_id = $4,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND state = 'proposed'
         RETURNING {CLAIM_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(claim_id)
        .bind(approver)
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchClaimStoreError::NotProposed("settled".to_owned()))?;
    Ok(row)
}

/// Check that one claim can supersede another: both rows exist, they differ, and both are
/// `accepted` (the correction must itself have passed its acceptance gate).
pub async fn claim_supersede_check_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    claim_id: Uuid,
    successor_id: Uuid,
) -> Result<(ResearchClaimRow, ResearchClaimRow), ResearchClaimStoreError> {
    let old = claim_get_tx(&mut *conn, tenant, claim_id).await?;
    if old.state != "accepted" {
        return Err(ResearchClaimStoreError::SupersedeRequiresAccepted {
            role: "superseded",
            state: old.state,
        });
    }
    if claim_id == successor_id {
        return Err(ResearchClaimStoreError::SupersedeSameRow);
    }
    let successor = claim_get_tx(&mut *conn, tenant, successor_id).await?;
    if successor.state != "accepted" {
        return Err(ResearchClaimStoreError::SupersedeRequiresAccepted {
            role: "successor",
            state: successor.state,
        });
    }
    Ok((old, successor))
}

/// Apply an approved supersession: the accepted claim becomes `superseded`, naming its
/// successor and the approval. Called inside `approvals.decide`'s transaction.
pub async fn apply_claim_supersede_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    claim_id: Uuid,
    successor_id: Uuid,
    approval_id: Uuid,
) -> Result<ResearchClaimRow, ResearchClaimStoreError> {
    claim_supersede_check_tx(&mut *conn, tenant, claim_id, successor_id).await?;
    let sql = format!(
        "UPDATE research_claim
            SET state = 'superseded',
                superseded_by = $3,
                superseded_at = now(),
                supersede_approval_id = $4,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND state = 'accepted'
         RETURNING {CLAIM_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(claim_id)
        .bind(successor_id)
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchClaimStoreError::NotFound("research claim"))?;
    Ok(row)
}

/// The other claims that cite any of the given evidence rows (the reverse half of a trace).
pub async fn claims_citing_evidence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    evidence_ids: &[Uuid],
    exclude_claim_id: Uuid,
    limit: i64,
) -> Result<Vec<ResearchClaimRef>, ResearchClaimStoreError> {
    if evidence_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as(
        "SELECT DISTINCT c.id, c.kind, c.state, c.statement
           FROM research_claim_evidence e
           JOIN research_claim c
             ON c.tenant_id = e.tenant_id AND c.id = e.claim_id
          WHERE e.tenant_id = $1
            AND e.evidence_id = ANY($2)
            AND e.claim_id <> $3
          ORDER BY c.id
          LIMIT $4",
    )
    .bind(tenant.as_uuid())
    .bind(evidence_ids)
    .bind(exclude_claim_id)
    .bind(limit)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

// ── R20-Q — contradiction reporting and Chain-of-Verification (S17) ──────────────────────

/// One reported contradiction: two accepted claims of one protocol version whose evidence
/// links point at the same evidence row with opposite polarity (`supports` vs `refutes`).
#[derive(Clone, Debug)]
pub struct ContradictionPair {
    /// The evidence row both claims cite.
    pub evidence_id: Uuid,
    /// The accepted claim whose link supports the evidence.
    pub supporting_claim_id: Uuid,
    /// The accepted claim whose link refutes the evidence.
    pub refuting_claim_id: Uuid,
    /// The supporting claim's statement.
    pub supporting_statement: String,
    /// The refuting claim's statement.
    pub refuting_statement: String,
    /// The supporting claim's content hash.
    pub supporting_hash: String,
    /// The refuting claim's content hash.
    pub refuting_hash: String,
}

/// The closed verification-item shape: each item is an object `{question, answer, locators}`
/// with a non-empty `question`, a string `answer` and an array of locators (strings or
/// objects). Returns the validation detail when malformed.
pub fn validate_verification_items(items: &Value) -> Result<(), &'static str> {
    let Some(rows) = items.as_array() else {
        return Err("items must be a JSON array of {question, answer, locators}");
    };
    if rows.is_empty() {
        return Err("at least one verification item is required");
    }
    if rows.len() > 200 {
        return Err("at most 200 verification items per run");
    }
    for item in rows {
        let Some(object) = item.as_object() else {
            return Err("each verification item must be a JSON object");
        };
        let question = object
            .get("question")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        if question.is_empty() {
            return Err("each verification item needs a non-empty question");
        }
        if !object.get("answer").is_some_and(Value::is_string) {
            return Err("each verification item needs a string answer");
        }
        match object.get("locators") {
            Some(Value::Array(locators))
                if locators
                    .iter()
                    .all(|locator| locator.is_string() || locator.is_object()) => {}
            _ => return Err("each verification item needs a locators array of strings or objects"),
        }
    }
    Ok(())
}

/// One `research_verification_run` row (R20-Q; append-only): a Chain-of-Verification pass over
/// a hash-pinned evidence set.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchVerificationRunRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the pass belongs to.
    pub protocol_version_id: Uuid,
    /// `[{question, answer, locators}]`.
    pub items: Value,
    /// The evidence ids the pass read.
    pub evidence_ids: Vec<Uuid>,
    /// The canonical hash of the pinned evidence set (`[{id, content_hash}]`, sorted by id).
    pub evidence_set_hash: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const VERIFICATION_RUN_COLUMNS: &str = "id, tenant_id, project_id, protocol_version_id, items, \
                                        evidence_ids, evidence_set_hash, created_by, \
                                        created_by_kind, created_at";

/// The input of [`verification_run_create_tx`].
#[derive(Clone, Debug)]
pub struct NewVerificationRun {
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the pass belongs to.
    pub protocol_version_id: Uuid,
    /// `[{question, answer, locators}]`.
    pub items: Value,
    /// The evidence ids the pass read.
    pub evidence_ids: Vec<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
}

/// Report the accepted claims of one protocol version that support and refute the same
/// evidence row (R20-Q, S17): every pair links to its evidence id once, ordered by evidence
/// id then claim ids, at most `limit` (clamped 1..=200).
pub async fn contradictions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    limit: i64,
) -> Result<Vec<ContradictionPair>, ResearchClaimStoreError> {
    let limit = limit.clamp(1, 200);
    let rows: Vec<(Uuid, Uuid, Uuid, String, String, String, String)> = sqlx::query_as(
        "SELECT a.evidence_id, ca.id, cb.id, ca.statement, cb.statement, ca.content_hash,
                cb.content_hash
           FROM research_claim_evidence a
           JOIN research_claim_evidence b
             ON b.tenant_id = a.tenant_id
            AND b.evidence_id = a.evidence_id
            AND b.relation = 'refutes'
            AND b.claim_id <> a.claim_id
           JOIN research_claim ca
             ON ca.tenant_id = a.tenant_id AND ca.id = a.claim_id
            AND ca.state = 'accepted' AND ca.protocol_version_id = $2
           JOIN research_claim cb
             ON cb.tenant_id = b.tenant_id AND cb.id = b.claim_id
            AND cb.state = 'accepted' AND cb.protocol_version_id = $2
          WHERE a.tenant_id = $1 AND a.relation = 'supports'
          GROUP BY a.evidence_id, ca.id, cb.id, ca.statement, cb.statement, ca.content_hash,
                   cb.content_hash
          ORDER BY a.evidence_id, ca.id, cb.id
          LIMIT $3",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .bind(limit)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(
                evidence_id,
                supporting_claim_id,
                refuting_claim_id,
                supporting_statement,
                refuting_statement,
                supporting_hash,
                refuting_hash,
            )| ContradictionPair {
                evidence_id,
                supporting_claim_id,
                refuting_claim_id,
                supporting_statement,
                refuting_statement,
                supporting_hash,
                refuting_hash,
            },
        )
        .collect())
}

/// Record a Chain-of-Verification pass: the questions, answers and locators, with the
/// evidence set pinned by its canonical hash (`[{id, content_hash}]`, sorted by id). The
/// protocol version must belong to the project and every evidence id must exist in the
/// tenant (duplicates collapse to one pinned id, sorted).
pub async fn verification_run_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewVerificationRun,
) -> Result<ResearchVerificationRunRow, ResearchClaimStoreError> {
    if !["user", "agent", "service"].contains(&input.created_by_kind.as_str()) {
        return Err(ResearchClaimStoreError::Invalid(
            "created_by_kind is user, agent or service",
        ));
    }
    if let Err(detail) = validate_verification_items(&input.items) {
        return Err(ResearchClaimStoreError::Invalid(detail));
    }
    let version_exists: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM research_protocol_version v
           JOIN research_protocol p ON p.tenant_id = v.tenant_id AND p.id = v.protocol_id
          WHERE v.tenant_id = $1 AND v.id = $2 AND p.project_id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(input.protocol_version_id)
    .bind(input.project_id)
    .fetch_optional(&mut *conn)
    .await?;
    if version_exists.is_none() {
        return Err(ResearchClaimStoreError::NotFound(
            "research protocol version",
        ));
    }
    let mut evidence_ids: Vec<Uuid> = input.evidence_ids.clone();
    evidence_ids.sort();
    evidence_ids.dedup();
    if evidence_ids.len() > 500 {
        return Err(ResearchClaimStoreError::Invalid(
            "at most 500 evidence ids per verification run",
        ));
    }
    let mut pinned: Vec<(Uuid, String)> = Vec::with_capacity(evidence_ids.len());
    for evidence_id in &evidence_ids {
        let hash: Option<String> = sqlx::query_scalar(
            "SELECT content_hash FROM research_evidence WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(evidence_id)
        .fetch_optional(&mut *conn)
        .await?;
        let Some(hash) = hash else {
            return Err(ResearchClaimStoreError::NotFound("research evidence"));
        };
        pinned.push((*evidence_id, hash));
    }
    let evidence_set_hash = content_hash(&json!(
        pinned
            .iter()
            .map(|(id, hash)| json!({"id": id, "content_hash": hash}))
            .collect::<Vec<_>>()
    ));
    let sql = format!(
        "INSERT INTO research_verification_run
             (tenant_id, project_id, protocol_version_id, items, evidence_ids, evidence_set_hash,
              created_by, created_by_kind)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {VERIFICATION_RUN_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(input.protocol_version_id)
        .bind(&input.items)
        .bind(&evidence_ids)
        .bind(&evidence_set_hash)
        .bind(input.created_by)
        .bind(&input.created_by_kind)
        .fetch_one(&mut *conn)
        .await?)
}

/// Read one verification run of this tenant.
pub async fn verification_run_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<ResearchVerificationRunRow>, ResearchClaimStoreError> {
    let sql = format!(
        "SELECT {VERIFICATION_RUN_COLUMNS} FROM research_verification_run
          WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List one protocol version's verification runs, newest first.
pub async fn verification_run_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    limit: i64,
) -> Result<Vec<ResearchVerificationRunRow>, ResearchClaimStoreError> {
    let limit = limit.clamp(1, 200);
    let sql = format!(
        "SELECT {VERIFICATION_RUN_COLUMNS} FROM research_verification_run
          WHERE tenant_id = $1 AND protocol_version_id = $2
          ORDER BY created_at DESC, id DESC
          LIMIT $3"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await
        .map_err(ResearchClaimStoreError::from)
}

/// List claims with an optional transaction-time `as_of` and valid-time `valid_at` filter:
/// both windows are half-open (`from <= t < to`), R20-N.
#[allow(clippy::too_many_arguments)]
pub async fn claim_list_as_of_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Option<Uuid>,
    state: Option<&str>,
    kind: Option<&str>,
    as_of: Option<DateTime<Utc>>,
    valid_at: Option<DateTime<Utc>>,
    limit: i64,
) -> Result<Vec<ResearchClaimRow>, ResearchClaimStoreError> {
    let sql = format!(
        "SELECT {CLAIM_COLUMNS} FROM research_claim
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR protocol_version_id = $2)
            AND ($3::text IS NULL OR state = $3)
            AND ($4::text IS NULL OR kind = $4)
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
        .bind(state)
        .bind(kind)
        .bind(as_of)
        .bind(valid_at)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}
