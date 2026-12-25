#![forbid(unsafe_code)]
//! Wave E.3 (WP-M1) — the sales pricing-basis, proposal and contract store (migration 0253).
//!
//! The dedicated local family for proposals, pricing and contracts:
//!
//!   * `pricing_basis` — an approved pricing basis pinned to a governed document id + version
//!     and the person-approved `documents.publish` gate that approved it;
//!   * `sales_proposal`, `sales_proposal_claim`, `sales_proposal_line` — a governed proposal
//!     document, the strategy claims it cites and its priced lines referencing a pricing basis;
//!   * `sales_contract` — a governed contract document behind an `approvals.*` gate, with
//!     `e_signature_claimed` pinned false.
//!
//! Every query takes the caller's tenant explicitly and binds `tenant_id`, on top of the
//! ENABLE + FORCE row-level security policy (`migrations/0253_proposals_pricing_contracts.sql`).
//! This module is transaction-only (`_tx`): the action layer opens the scoped transaction and
//! the write and its audit rows commit together.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// Failures that are more than a database error.
#[derive(Debug, thiserror::Error)]
pub enum ProposalsStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// A pricing basis already exists for this governed document version.
    #[error("a pricing basis already exists for this governed document version")]
    BasisExists,
}

fn constraint_is(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .and_then(|database| database.constraint())
        .is_some_and(|name| name == constraint)
}

// ── pricing_basis ─────────────────────────────────────────────────────────────────────────

/// One `pricing_basis` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PricingBasisRecord {
    /// Row id.
    pub id: Uuid,
    /// Basis title.
    pub title: String,
    /// The governed document carrying the pricing basis.
    pub document_id: Uuid,
    /// The governed document version this basis pins.
    pub document_version: i64,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// `draft | approved`.
    pub status: String,
    /// The person-approved `documents.publish` gate, when approved.
    pub approval_id: Option<Uuid>,
    /// The approving person, when approved.
    pub approved_by: Option<Uuid>,
    /// When the approval was recorded.
    pub approved_at: Option<DateTime<Utc>>,
    /// Free-form notes.
    pub notes: Option<String>,
    /// Row version.
    pub version: i64,
    /// The recording principal, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A pricing basis to insert.
#[derive(Clone, Debug)]
pub struct NewPricingBasis {
    /// Basis title.
    pub title: String,
    /// The governed document carrying the basis.
    pub document_id: Uuid,
    /// The governed document version pinned.
    pub document_version: i64,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// `draft | approved`.
    pub status: String,
    /// The approving `documents.publish` gate, when approved.
    pub approval_id: Option<Uuid>,
    /// The approving person, when approved.
    pub approved_by: Option<Uuid>,
    /// When the approval was recorded, when approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// Free-form notes.
    pub notes: Option<String>,
    /// The recording principal.
    pub created_by: Option<Uuid>,
}

const PRICING_BASIS_COLUMNS: &str = "id, title, document_id, document_version, currency, status, \
                                     approval_id, approved_by, approved_at, notes, version, \
                                     created_by, created_at, updated_at";

/// Insert one pricing basis row; one basis per governed document version in a tenant.
pub async fn insert_pricing_basis_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewPricingBasis,
) -> Result<PricingBasisRecord, ProposalsStoreError> {
    let sql = format!(
        "INSERT INTO pricing_basis
             (tenant_id, title, document_id, document_version, currency, status, approval_id,
              approved_by, approved_at, notes, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING {PRICING_BASIS_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&new.title)
        .bind(new.document_id)
        .bind(new.document_version)
        .bind(&new.currency)
        .bind(&new.status)
        .bind(new.approval_id)
        .bind(new.approved_by)
        .bind(new.approved_at)
        .bind(new.notes.as_deref())
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "pricing_basis_tenant_document_version_key") {
                ProposalsStoreError::BasisExists
            } else {
                ProposalsStoreError::Database(error)
            }
        })
}

/// Read one pricing basis row in the caller's tenant.
pub async fn get_pricing_basis_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<PricingBasisRecord>, ProposalsStoreError> {
    let sql = format!(
        "SELECT {PRICING_BASIS_COLUMNS} FROM pricing_basis WHERE tenant_id = $1 AND id = $2"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// One keyset page of pricing bases, newest first.
pub async fn list_pricing_bases_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    document_id: Option<Uuid>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<PricingBasisRecord>, ProposalsStoreError> {
    let sql = format!(
        "SELECT {PRICING_BASIS_COLUMNS}
           FROM pricing_basis
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR document_id = $2)
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3, $4))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    let rows = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(document_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

// ── sales_proposal ────────────────────────────────────────────────────────────────────────

/// One `sales_proposal` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ProposalRecord {
    /// Row id.
    pub id: Uuid,
    /// Proposal title.
    pub title: String,
    /// The governed proposal document.
    pub document_id: Uuid,
    /// The governed document version the proposal pins.
    pub document_version: i64,
    /// The linked opportunity, when one is named.
    pub opportunity_id: Option<Uuid>,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// The sum of the priced line totals in minor units.
    pub total_cents: i64,
    /// `draft | pending_approval`.
    pub status: String,
    /// The proposal approval gate, when submitted.
    pub approval_id: Option<Uuid>,
    /// When the proposal was sent.
    pub sent_at: Option<DateTime<Utc>>,
    /// The normalised recipient address, when sent.
    pub sent_to: Option<String>,
    /// The `email_send` row of the last send, when sent.
    pub email_send_id: Option<Uuid>,
    /// Row version.
    pub version: i64,
    /// The recording principal, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A proposal to insert.
#[derive(Clone, Debug)]
pub struct NewProposal {
    /// Row id (minted by the action so the governed document's metadata can name it).
    pub id: Uuid,
    /// Proposal title.
    pub title: String,
    /// The governed proposal document.
    pub document_id: Uuid,
    /// The governed document version pinned.
    pub document_version: i64,
    /// The linked opportunity.
    pub opportunity_id: Option<Uuid>,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// The sum of priced line totals.
    pub total_cents: i64,
    /// The starting status.
    pub status: String,
    /// The recording principal.
    pub created_by: Option<Uuid>,
}

const PROPOSAL_COLUMNS: &str = "id, title, document_id, document_version, opportunity_id, \
                                currency, total_cents, status, approval_id, sent_at, sent_to, \
                                email_send_id, version, created_by, created_at, updated_at";

/// Insert one sales proposal row.
pub async fn insert_proposal_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewProposal,
) -> Result<ProposalRecord, ProposalsStoreError> {
    let sql = format!(
        "INSERT INTO sales_proposal
             (id, tenant_id, title, document_id, document_version, opportunity_id, currency,
              total_cents, status, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING {PROPOSAL_COLUMNS}"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(new.id)
        .bind(tenant.as_uuid())
        .bind(&new.title)
        .bind(new.document_id)
        .bind(new.document_version)
        .bind(new.opportunity_id)
        .bind(&new.currency)
        .bind(new.total_cents)
        .bind(&new.status)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one sales proposal row in the caller's tenant.
pub async fn get_proposal_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ProposalRecord>, ProposalsStoreError> {
    let sql =
        format!("SELECT {PROPOSAL_COLUMNS} FROM sales_proposal WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// One keyset page of sales proposals, newest first.
pub async fn list_proposals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    opportunity_id: Option<Uuid>,
    status: Option<&str>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<ProposalRecord>, ProposalsStoreError> {
    let sql = format!(
        "SELECT {PROPOSAL_COLUMNS}
           FROM sales_proposal
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR opportunity_id = $2)
            AND ($3::text IS NULL OR status = $3)
            AND ($4::timestamptz IS NULL OR (created_at, id) < ($4, $5))
          ORDER BY created_at DESC, id DESC
          LIMIT $6"
    );
    let rows = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(opportunity_id)
        .bind(status)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Move a draft proposal onto its approval gate at the caller's expected version.
pub async fn update_proposal_submitted_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    approval_id: Uuid,
) -> Result<Option<ProposalRecord>, ProposalsStoreError> {
    let sql = format!(
        "UPDATE sales_proposal
            SET status = 'pending_approval', approval_id = $4, version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3 AND status = 'draft'
            AND approval_id IS NULL
          RETURNING {PROPOSAL_COLUMNS}"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Record a successful send on the proposal row at the caller's expected version.
pub async fn mark_proposal_sent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    to: &str,
    email_send_id: Uuid,
) -> Result<Option<ProposalRecord>, ProposalsStoreError> {
    let sql = format!(
        "UPDATE sales_proposal
            SET sent_at = now(), sent_to = $4, email_send_id = $5, version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {PROPOSAL_COLUMNS}"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .bind(to)
        .bind(email_send_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// One `sales_proposal_claim` row joined to its claim text.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ProposalClaimRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning proposal.
    pub proposal_id: Uuid,
    /// The cited strategy claim.
    pub claim_id: Uuid,
    /// The 1-based position among the proposal's claims.
    pub position: i16,
    /// The claim text, when the claim is visible in the tenant.
    pub text: Option<String>,
}

/// Insert one cited claim row.
pub async fn insert_proposal_claim_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    proposal_id: Uuid,
    claim_id: Uuid,
    position: i16,
) -> Result<(), ProposalsStoreError> {
    sqlx::query(
        "INSERT INTO sales_proposal_claim (tenant_id, proposal_id, claim_id, position)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(proposal_id)
    .bind(claim_id)
    .bind(position)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Every cited claim of one proposal in position order.
pub async fn list_proposal_claims_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    proposal_id: Uuid,
) -> Result<Vec<ProposalClaimRecord>, ProposalsStoreError> {
    let rows = sqlx::query_as(
        "SELECT c.id, c.proposal_id, c.claim_id, c.position, sc.text
           FROM sales_proposal_claim c
           LEFT JOIN strategy_claim sc
             ON sc.tenant_id = c.tenant_id AND sc.id = c.claim_id
          WHERE c.tenant_id = $1 AND c.proposal_id = $2
          ORDER BY c.position, c.id",
    )
    .bind(tenant.as_uuid())
    .bind(proposal_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// One `sales_proposal_line` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ProposalLineRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning proposal.
    pub proposal_id: Uuid,
    /// The 1-based position among the proposal's lines.
    pub position: i16,
    /// The approved pricing basis the line references.
    pub pricing_basis_id: Uuid,
    /// The pricing basis's governed document id.
    pub basis_document_id: Uuid,
    /// The pricing basis's pinned governed document version.
    pub basis_document_version: i64,
    /// What the priced line covers.
    pub description: String,
    /// Quantity.
    pub quantity: i32,
    /// Unit price in minor units.
    pub unit_amount_cents: i64,
    /// Quantity × unit price in minor units.
    pub line_total_cents: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A priced line to insert.
#[derive(Clone, Debug)]
pub struct NewProposalLine {
    /// The owning proposal.
    pub proposal_id: Uuid,
    /// The 1-based position.
    pub position: i16,
    /// The approved pricing basis.
    pub pricing_basis_id: Uuid,
    /// The basis's governed document id.
    pub basis_document_id: Uuid,
    /// The basis's pinned governed document version.
    pub basis_document_version: i64,
    /// The line description.
    pub description: String,
    /// Quantity.
    pub quantity: i32,
    /// Unit price in minor units.
    pub unit_amount_cents: i64,
    /// Quantity × unit price.
    pub line_total_cents: i64,
}

const PROPOSAL_LINE_COLUMNS: &str = "id, proposal_id, position, pricing_basis_id, \
                                     basis_document_id, basis_document_version, description, \
                                     quantity, unit_amount_cents, line_total_cents, created_at";

/// Insert one priced proposal line.
pub async fn insert_proposal_line_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewProposalLine,
) -> Result<ProposalLineRecord, ProposalsStoreError> {
    let sql = format!(
        "INSERT INTO sales_proposal_line
             (tenant_id, proposal_id, position, pricing_basis_id, basis_document_id,
              basis_document_version, description, quantity, unit_amount_cents,
              line_total_cents)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING {PROPOSAL_LINE_COLUMNS}"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.proposal_id)
        .bind(new.position)
        .bind(new.pricing_basis_id)
        .bind(new.basis_document_id)
        .bind(new.basis_document_version)
        .bind(&new.description)
        .bind(new.quantity)
        .bind(new.unit_amount_cents)
        .bind(new.line_total_cents)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Every priced line of one proposal in position order.
pub async fn list_proposal_lines_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    proposal_id: Uuid,
) -> Result<Vec<ProposalLineRecord>, ProposalsStoreError> {
    let sql = format!(
        "SELECT {PROPOSAL_LINE_COLUMNS}
           FROM sales_proposal_line
          WHERE tenant_id = $1 AND proposal_id = $2
          ORDER BY position, id"
    );
    let rows = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(proposal_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

// ── sales_contract ────────────────────────────────────────────────────────────────────────

/// One `sales_contract` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ContractRecord {
    /// Row id.
    pub id: Uuid,
    /// Contract title.
    pub title: String,
    /// The governed contract document.
    pub document_id: Uuid,
    /// The governed document version the contract pins.
    pub document_version: i64,
    /// The linked proposal, when one is named.
    pub proposal_id: Option<Uuid>,
    /// The linked opportunity, when one is named.
    pub opportunity_id: Option<Uuid>,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// The contract value in minor units.
    pub amount_cents: i64,
    /// `draft | pending_approval`.
    pub status: String,
    /// The contract approval gate, when submitted.
    pub approval_id: Option<Uuid>,
    /// Pinned false: no electronic signature is claimed.
    pub e_signature_claimed: bool,
    /// When the contract was sent.
    pub sent_at: Option<DateTime<Utc>>,
    /// The normalised recipient address, when sent.
    pub sent_to: Option<String>,
    /// The `email_send` row of the last send, when sent.
    pub email_send_id: Option<Uuid>,
    /// Row version.
    pub version: i64,
    /// The recording principal, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A contract to insert.
#[derive(Clone, Debug)]
pub struct NewContract {
    /// Row id (minted by the action so the governed document's metadata can name it).
    pub id: Uuid,
    /// Contract title.
    pub title: String,
    /// The governed contract document.
    pub document_id: Uuid,
    /// The governed document version pinned.
    pub document_version: i64,
    /// The linked proposal.
    pub proposal_id: Option<Uuid>,
    /// The linked opportunity.
    pub opportunity_id: Option<Uuid>,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// The contract value in minor units.
    pub amount_cents: i64,
    /// The starting status.
    pub status: String,
    /// The recording principal.
    pub created_by: Option<Uuid>,
}

const CONTRACT_COLUMNS: &str = "id, title, document_id, document_version, proposal_id, \
                                opportunity_id, currency, amount_cents, status, approval_id, \
                                e_signature_claimed, sent_at, sent_to, email_send_id, version, \
                                created_by, created_at, updated_at";

/// Insert one sales contract row (`e_signature_claimed` stays the schema default false).
pub async fn insert_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewContract,
) -> Result<ContractRecord, ProposalsStoreError> {
    let sql = format!(
        "INSERT INTO sales_contract
             (id, tenant_id, title, document_id, document_version, proposal_id, opportunity_id,
              currency, amount_cents, status, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING {CONTRACT_COLUMNS}"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(new.id)
        .bind(tenant.as_uuid())
        .bind(&new.title)
        .bind(new.document_id)
        .bind(new.document_version)
        .bind(new.proposal_id)
        .bind(new.opportunity_id)
        .bind(&new.currency)
        .bind(new.amount_cents)
        .bind(&new.status)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one sales contract row in the caller's tenant.
pub async fn get_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ContractRecord>, ProposalsStoreError> {
    let sql =
        format!("SELECT {CONTRACT_COLUMNS} FROM sales_contract WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// One keyset page of sales contracts, newest first.
pub async fn list_contracts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    proposal_id: Option<Uuid>,
    opportunity_id: Option<Uuid>,
    status: Option<&str>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<ContractRecord>, ProposalsStoreError> {
    let sql = format!(
        "SELECT {CONTRACT_COLUMNS}
           FROM sales_contract
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR proposal_id = $2)
            AND ($3::uuid IS NULL OR opportunity_id = $3)
            AND ($4::text IS NULL OR status = $4)
            AND ($5::timestamptz IS NULL OR (created_at, id) < ($5, $6))
          ORDER BY created_at DESC, id DESC
          LIMIT $7"
    );
    let rows = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(proposal_id)
        .bind(opportunity_id)
        .bind(status)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Move a draft contract onto its approval gate at the caller's expected version.
pub async fn update_contract_submitted_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    approval_id: Uuid,
) -> Result<Option<ContractRecord>, ProposalsStoreError> {
    let sql = format!(
        "UPDATE sales_contract
            SET status = 'pending_approval', approval_id = $4, version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3 AND status = 'draft'
            AND approval_id IS NULL
          RETURNING {CONTRACT_COLUMNS}"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Record a successful send on the contract row at the caller's expected version.
pub async fn mark_contract_sent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    to: &str,
    email_send_id: Uuid,
) -> Result<Option<ContractRecord>, ProposalsStoreError> {
    let sql = format!(
        "UPDATE sales_contract
            SET sent_at = now(), sent_to = $4, email_send_id = $5, version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {CONTRACT_COLUMNS}"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .bind(to)
        .bind(email_send_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}
