#![forbid(unsafe_code)]
//! The governance ERP register store (conveyor#3355).
//!
//! Six tenant-scoped resources — parties, contracts, commitments, invoices, payments and
//! deliveries — over the six tables `0243_erp_register.sql` creates. Every function is `_tx`:
//! the caller has already opened a tenant-scoped transaction and binds the tenant explicitly
//! (CONTRACT §2). Every mutation is a create or a version-guarded update
//! (`UPDATE … WHERE id = $2 AND version = $expected`); a missing row is [`ErpStoreError::NotFound`]
//! and a stale version is [`ErpStoreError::Stale`], while a state-guard refusal is
//! [`ErpStoreError::InvalidState`] and an input refusal is [`ErpStoreError::InvalidInput`].
//!
//! A single-column FK does not enforce tenancy (CONTRACT §2): every optional link (party,
//! programme, project, document, WBS node, project deliverable, contract, commitment, invoice)
//! is resolved inside the caller's tenant before a write, and `master_entity_id` is resolved
//! against the global `master_entity` register (whose primary key is the text `entity`).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// Why an ERP store operation failed.
#[derive(Debug, thiserror::Error)]
pub enum ErpStoreError {
    /// The database refused the statement.
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    /// No row with that id exists in the caller's tenant.
    #[error("not found")]
    NotFound,
    /// The input is outside the resource's vocabulary or range.
    #[error("invalid input: {0}")]
    InvalidInput(String),
    /// The row's lifecycle state does not allow the transition or modification.
    #[error("invalid state: {0}")]
    InvalidState(String),
    /// The row changed since it was read (optimistic version guard).
    #[error("stale version: {0}")]
    Stale(String),
}

const PARTY_COLS: &str = "id, tenant_id, kind, name, contact_name, contact_email, \
                          master_entity_id, extra, version, created_at, updated_at";
const CONTRACT_COLS: &str = "id, tenant_id, party_id, title, terms_version, status, \
                             programme_id, project_id, document_id, extra, version, \
                             created_at, updated_at";
const COMMITMENT_COLS: &str = "id, tenant_id, contract_id, title, programme_id, project_id, \
                               wbs_node_id, lines, total_amount_minor, currency, status, extra, \
                               version, created_at, updated_at";
const INVOICE_COLS: &str = "id, tenant_id, contract_id, commitment_id, direction, amount_minor, \
                            currency, status, issued_at, due_at, paid_at, extra, version, \
                            created_at, updated_at, sales_contract_acceptance_id";
const PAYMENT_COLS: &str = "id, tenant_id, direction, amount_minor, currency, status, refund_of, \
                            paid_at, method, reference, contract_id, commitment_id, invoice_id, \
                            extra, version, created_at, updated_at";
const DELIVERY_COLS: &str = "id, tenant_id, title, programme_id, project_id, \
                             project_deliverable_id, status, accepted_at, notes, extra, version, \
                             created_at, updated_at";

// ── rows ────────────────────────────────────────────────────────────────────────────────

/// One `erp_party` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ErpPartyRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// `supplier | customer | partner`.
    pub kind: String,
    /// Display name.
    pub name: String,
    /// Contact person, when recorded.
    pub contact_name: Option<String>,
    /// Contact email, when recorded.
    pub contact_email: Option<String>,
    /// Optional link into the global `master_entity` register (its text `entity` key).
    pub master_entity_id: Option<String>,
    /// Caller-owned extension document.
    pub extra: Value,
    /// Row version.
    pub version: i64,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
}

/// One `erp_contract` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ErpContractRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// Optional party.
    pub party_id: Option<Uuid>,
    /// Contract title.
    pub title: String,
    /// Terms version.
    pub terms_version: i32,
    /// `draft | active | closed | cancelled`.
    pub status: String,
    /// Optional programme link.
    pub programme_id: Option<Uuid>,
    /// Optional project link.
    pub project_id: Option<Uuid>,
    /// Optional document link (the existing `document` row, never a copy).
    pub document_id: Option<Uuid>,
    /// Caller-owned extension document.
    pub extra: Value,
    /// Row version.
    pub version: i64,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
}

/// One `erp_commitment` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ErpCommitmentRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The contract this commitment sits under.
    pub contract_id: Uuid,
    /// Commitment title.
    pub title: String,
    /// Optional programme link.
    pub programme_id: Option<Uuid>,
    /// Optional project link.
    pub project_id: Option<Uuid>,
    /// Optional WBS node link.
    pub wbs_node_id: Option<Uuid>,
    /// Structured line set.
    pub lines: Value,
    /// Total amount in the currency's minor unit.
    pub total_amount_minor: i64,
    /// Three-letter currency code.
    pub currency: String,
    /// `open | cancelled | paid | closed`.
    pub status: String,
    /// Caller-owned extension document.
    pub extra: Value,
    /// Row version.
    pub version: i64,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
}

/// One `erp_invoice` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ErpInvoiceRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// Optional contract link.
    pub contract_id: Option<Uuid>,
    /// Optional commitment link.
    pub commitment_id: Option<Uuid>,
    /// `payable | receivable`.
    pub direction: String,
    /// Amount in the currency's minor unit.
    pub amount_minor: i64,
    /// Three-letter currency code.
    pub currency: String,
    /// `draft | issued | paid | void`.
    pub status: String,
    /// Issued timestamp.
    pub issued_at: Option<DateTime<Utc>>,
    /// Due timestamp.
    pub due_at: Option<DateTime<Utc>>,
    /// Paid timestamp.
    pub paid_at: Option<DateTime<Utc>>,
    /// Caller-owned extension document.
    pub extra: Value,
    /// Row version.
    pub version: i64,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
    /// The accepted sales contract acceptance this invoice was generated from, when bridged.
    pub sales_contract_acceptance_id: Option<Uuid>,
}

/// One `erp_payment` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ErpPaymentRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// `payable | receivable`.
    pub direction: String,
    /// Amount in the currency's minor unit.
    pub amount_minor: i64,
    /// Three-letter currency code.
    pub currency: String,
    /// `pending | captured | failed | cancelled`.
    pub status: String,
    /// The captured payment a refund reverses, when this row is a refund.
    pub refund_of: Option<Uuid>,
    /// Paid timestamp.
    pub paid_at: Option<DateTime<Utc>>,
    /// Payment method, when recorded.
    pub method: Option<String>,
    /// Payment reference, when recorded.
    pub reference: Option<String>,
    /// Optional contract link.
    pub contract_id: Option<Uuid>,
    /// Optional commitment link.
    pub commitment_id: Option<Uuid>,
    /// Optional invoice link.
    pub invoice_id: Option<Uuid>,
    /// Caller-owned extension document.
    pub extra: Value,
    /// Row version.
    pub version: i64,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
}

/// One `erp_delivery` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ErpDeliveryRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// Delivery title.
    pub title: String,
    /// Optional programme link.
    pub programme_id: Option<Uuid>,
    /// Optional project link.
    pub project_id: Option<Uuid>,
    /// Optional existing project deliverable link.
    pub project_deliverable_id: Option<Uuid>,
    /// `pending | accepted | rejected | problem`.
    pub status: String,
    /// Accepted timestamp.
    pub accepted_at: Option<DateTime<Utc>>,
    /// Acceptance notes.
    pub notes: String,
    /// Caller-owned extension document.
    pub extra: Value,
    /// Row version.
    pub version: i64,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
}

// ── validation helpers ──────────────────────────────────────────────────────────────────

fn non_blank(field: &str, value: &str) -> Result<String, ErpStoreError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ErpStoreError::InvalidInput(format!(
            "{field} must not be blank"
        )));
    }
    Ok(trimmed.to_owned())
}

fn check_party_kind(value: &str) -> Result<String, ErpStoreError> {
    match value.trim() {
        kind @ ("supplier" | "customer" | "partner") => Ok(kind.to_owned()),
        other => Err(ErpStoreError::InvalidInput(format!(
            "kind {other:?} must be supplier, customer or partner"
        ))),
    }
}

fn check_direction(value: &str) -> Result<String, ErpStoreError> {
    match value.trim() {
        direction @ ("payable" | "receivable") => Ok(direction.to_owned()),
        other => Err(ErpStoreError::InvalidInput(format!(
            "direction {other:?} must be payable or receivable"
        ))),
    }
}

fn check_currency(value: &str) -> Result<String, ErpStoreError> {
    let trimmed = value.trim();
    if trimmed.len() == 3 && trimmed.bytes().all(|byte| byte.is_ascii_uppercase()) {
        Ok(trimmed.to_owned())
    } else {
        Err(ErpStoreError::InvalidInput(format!(
            "currency {value:?} must be a three-letter uppercase code"
        )))
    }
}

fn check_extra(value: &Value) -> Result<Value, ErpStoreError> {
    if value.is_null() {
        Ok(json!({}))
    } else if value.is_object() {
        Ok(value.clone())
    } else {
        Err(ErpStoreError::InvalidInput(
            "extra must be a JSON object".to_owned(),
        ))
    }
}

fn check_lines(value: &Value) -> Result<Value, ErpStoreError> {
    if value.is_null() {
        Ok(json!([]))
    } else if value.is_array() {
        Ok(value.clone())
    } else {
        Err(ErpStoreError::InvalidInput(
            "lines must be a JSON array".to_owned(),
        ))
    }
}

fn optional_trimmed(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}

/// Resolve one optional parent id inside the caller's tenant. A foreign or missing parent is
/// an input refusal, never a silent cross-tenant link (CONTRACT §2).
async fn require_ref_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    table: &'static str,
    id: Uuid,
    field: &str,
) -> Result<(), ErpStoreError> {
    let sql = match table {
        "programme" => "SELECT 1 FROM programme WHERE tenant_id = $1 AND id = $2",
        "project" => "SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2",
        "document" => "SELECT 1 FROM document WHERE tenant_id = $1 AND id = $2",
        "wbs_node" => "SELECT 1 FROM wbs_node WHERE tenant_id = $1 AND id = $2",
        "project_deliverable" => {
            "SELECT 1 FROM project_deliverable WHERE tenant_id = $1 AND id = $2"
        }
        "erp_party" => "SELECT 1 FROM erp_party WHERE tenant_id = $1 AND id = $2",
        "erp_contract" => "SELECT 1 FROM erp_contract WHERE tenant_id = $1 AND id = $2",
        "erp_commitment" => "SELECT 1 FROM erp_commitment WHERE tenant_id = $1 AND id = $2",
        "erp_invoice" => "SELECT 1 FROM erp_invoice WHERE tenant_id = $1 AND id = $2",
        _ => {
            return Err(ErpStoreError::InvalidInput(format!(
                "unknown parent table {table}"
            )));
        }
    };
    let found: Option<i32> = sqlx::query_scalar(sql)
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    if found.is_none() {
        return Err(ErpStoreError::InvalidInput(format!(
            "{field} does not name a row in this tenant"
        )));
    }
    Ok(())
}

/// Resolve an optional `master_entity_id` against the global text-keyed register.
async fn require_master_entity_tx(
    conn: &mut PgConnection,
    entity: &str,
    field: &str,
) -> Result<(), ErpStoreError> {
    let found: Option<i32> = sqlx::query_scalar("SELECT 1 FROM master_entity WHERE entity = $1")
        .bind(entity)
        .fetch_optional(&mut *conn)
        .await?;
    if found.is_none() {
        return Err(ErpStoreError::InvalidInput(format!(
            "{field} {entity:?} is not an entry in the master entity register"
        )));
    }
    Ok(())
}

async fn stale_or_missing_party(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<ErpPartyRow, ErpStoreError> {
    match get_party_tx(&mut *conn, tenant, id).await? {
        Some(_) => Err(ErpStoreError::Stale(
            "the party changed since it was read".to_owned(),
        )),
        None => Err(ErpStoreError::NotFound),
    }
}

async fn stale_or_missing_contract(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<ErpContractRow, ErpStoreError> {
    match get_contract_tx(&mut *conn, tenant, id).await? {
        Some(_) => Err(ErpStoreError::Stale(
            "the contract changed since it was read".to_owned(),
        )),
        None => Err(ErpStoreError::NotFound),
    }
}

async fn stale_or_missing_commitment(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<ErpCommitmentRow, ErpStoreError> {
    match get_commitment_tx(&mut *conn, tenant, id).await? {
        Some(_) => Err(ErpStoreError::Stale(
            "the commitment changed since it was read".to_owned(),
        )),
        None => Err(ErpStoreError::NotFound),
    }
}

async fn stale_or_missing_invoice(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<ErpInvoiceRow, ErpStoreError> {
    match get_invoice_tx(&mut *conn, tenant, id).await? {
        Some(_) => Err(ErpStoreError::Stale(
            "the invoice changed since it was read".to_owned(),
        )),
        None => Err(ErpStoreError::NotFound),
    }
}

async fn stale_or_missing_payment(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<ErpPaymentRow, ErpStoreError> {
    match get_payment_tx(&mut *conn, tenant, id).await? {
        Some(_) => Err(ErpStoreError::Stale(
            "the payment changed since it was read".to_owned(),
        )),
        None => Err(ErpStoreError::NotFound),
    }
}

async fn stale_or_missing_delivery(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<ErpDeliveryRow, ErpStoreError> {
    match get_delivery_tx(&mut *conn, tenant, id).await? {
        Some(_) => Err(ErpStoreError::Stale(
            "the delivery changed since it was read".to_owned(),
        )),
        None => Err(ErpStoreError::NotFound),
    }
}

// ── erp_party ───────────────────────────────────────────────────────────────────────────

/// A new party.
pub struct NewErpParty {
    /// `supplier | customer | partner`.
    pub kind: String,
    /// Display name.
    pub name: String,
    /// Contact person.
    pub contact_name: Option<String>,
    /// Contact email.
    pub contact_email: Option<String>,
    /// Optional master entity key.
    pub master_entity_id: Option<String>,
    /// Extension document.
    pub extra: Value,
}

/// A party patch; absent fields keep their stored value.
pub struct ErpPartyPatch {
    /// New kind.
    pub kind: Option<String>,
    /// New name.
    pub name: Option<String>,
    /// New contact person.
    pub contact_name: Option<String>,
    /// New contact email.
    pub contact_email: Option<String>,
    /// New master entity key (an empty string clears it).
    pub master_entity_id: Option<String>,
    /// New extension document.
    pub extra: Option<Value>,
}

/// List the tenant's parties.
pub async fn list_parties_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: Option<&str>,
) -> Result<Vec<ErpPartyRow>, ErpStoreError> {
    let sql = format!(
        "SELECT {PARTY_COLS} FROM erp_party
          WHERE tenant_id = $1 AND ($2::text IS NULL OR kind = $2)
          ORDER BY created_at DESC, id DESC"
    );
    let rows = sqlx::query_as::<_, ErpPartyRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kind)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Read one party in the tenant.
pub async fn get_party_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ErpPartyRow>, ErpStoreError> {
    let sql = format!("SELECT {PARTY_COLS} FROM erp_party WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as::<_, ErpPartyRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Create one party.
pub async fn create_party_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewErpParty,
) -> Result<ErpPartyRow, ErpStoreError> {
    let kind = check_party_kind(&new.kind)?;
    let name = non_blank("name", &new.name)?;
    let extra = check_extra(&new.extra)?;
    let master_entity_id = optional_trimmed(new.master_entity_id.as_deref());
    if let Some(entity) = master_entity_id {
        require_master_entity_tx(&mut *conn, entity, "master_entity_id").await?;
    }
    let sql = format!(
        "INSERT INTO erp_party
             (tenant_id, kind, name, contact_name, contact_email, master_entity_id, extra)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {PARTY_COLS}"
    );
    let row = sqlx::query_as::<_, ErpPartyRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&kind)
        .bind(&name)
        .bind(&new.contact_name)
        .bind(&new.contact_email)
        .bind(master_entity_id)
        .bind(&extra)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Update one party, version-guarded.
pub async fn update_party_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    patch: &ErpPartyPatch,
) -> Result<ErpPartyRow, ErpStoreError> {
    let kind = match patch.kind.as_deref() {
        Some(value) => Some(check_party_kind(value)?),
        None => None,
    };
    let name = match patch.name.as_deref() {
        Some(value) => Some(non_blank("name", value)?),
        None => None,
    };
    let extra = match patch.extra.as_ref() {
        Some(value) => Some(check_extra(value)?),
        None => None,
    };
    let clear_entity = patch
        .master_entity_id
        .as_deref()
        .is_some_and(|value| value.trim().is_empty());
    let entity = optional_trimmed(patch.master_entity_id.as_deref());
    if let Some(entity) = entity {
        require_master_entity_tx(&mut *conn, entity, "master_entity_id").await?;
    }
    let sql = format!(
        "UPDATE erp_party SET
            kind = COALESCE($3, kind),
            name = COALESCE($4, name),
            contact_name = COALESCE($5, contact_name),
            contact_email = COALESCE($6, contact_email),
            master_entity_id = CASE WHEN $7 THEN NULL ELSE COALESCE($8, master_entity_id) END,
            extra = COALESCE($9, extra),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $10
          RETURNING {PARTY_COLS}"
    );
    let row = sqlx::query_as::<_, ErpPartyRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(kind)
        .bind(name)
        .bind(&patch.contact_name)
        .bind(&patch.contact_email)
        .bind(clear_entity)
        .bind(entity)
        .bind(&extra)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => stale_or_missing_party(&mut *conn, tenant, id).await,
    }
}

// ── erp_contract ────────────────────────────────────────────────────────────────────────

/// A new contract.
pub struct NewErpContract {
    /// Optional party.
    pub party_id: Option<Uuid>,
    /// Title.
    pub title: String,
    /// Terms version (`1` when absent).
    pub terms_version: Option<i32>,
    /// Optional programme.
    pub programme_id: Option<Uuid>,
    /// Optional project.
    pub project_id: Option<Uuid>,
    /// Optional existing document.
    pub document_id: Option<Uuid>,
    /// Extension document.
    pub extra: Value,
}

/// A contract patch; absent fields keep their stored value.
pub struct ErpContractPatch {
    /// New party.
    pub party_id: Option<Uuid>,
    /// New title.
    pub title: Option<String>,
    /// New terms version.
    pub terms_version: Option<i32>,
    /// New programme.
    pub programme_id: Option<Uuid>,
    /// New project.
    pub project_id: Option<Uuid>,
    /// New document.
    pub document_id: Option<Uuid>,
    /// New extension document.
    pub extra: Option<Value>,
}

/// List the tenant's contracts.
pub async fn list_contracts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Option<Uuid>,
    project_id: Option<Uuid>,
    party_id: Option<Uuid>,
) -> Result<Vec<ErpContractRow>, ErpStoreError> {
    let sql = format!(
        "SELECT {CONTRACT_COLS} FROM erp_contract
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR programme_id = $2)
            AND ($3::uuid IS NULL OR project_id = $3)
            AND ($4::uuid IS NULL OR party_id = $4)
          ORDER BY created_at DESC, id DESC"
    );
    let rows = sqlx::query_as::<_, ErpContractRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .bind(project_id)
        .bind(party_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Read one contract in the tenant.
pub async fn get_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ErpContractRow>, ErpStoreError> {
    let sql = format!("SELECT {CONTRACT_COLS} FROM erp_contract WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as::<_, ErpContractRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Create one contract.
pub async fn create_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewErpContract,
) -> Result<ErpContractRow, ErpStoreError> {
    let title = non_blank("title", &new.title)?;
    let terms_version = new.terms_version.unwrap_or(1);
    if terms_version < 1 {
        return Err(ErpStoreError::InvalidInput(
            "terms_version must be at least 1".to_owned(),
        ));
    }
    let extra = check_extra(&new.extra)?;
    if let Some(party_id) = new.party_id {
        require_ref_tx(&mut *conn, tenant, "erp_party", party_id, "party_id").await?;
    }
    if let Some(programme_id) = new.programme_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "programme",
            programme_id,
            "programme_id",
        )
        .await?;
    }
    if let Some(project_id) = new.project_id {
        require_ref_tx(&mut *conn, tenant, "project", project_id, "project_id").await?;
    }
    if let Some(document_id) = new.document_id {
        require_ref_tx(&mut *conn, tenant, "document", document_id, "document_id").await?;
    }
    let sql = format!(
        "INSERT INTO erp_contract
             (tenant_id, party_id, title, terms_version, programme_id, project_id, document_id,
              extra)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {CONTRACT_COLS}"
    );
    let row = sqlx::query_as::<_, ErpContractRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.party_id)
        .bind(&title)
        .bind(terms_version)
        .bind(new.programme_id)
        .bind(new.project_id)
        .bind(new.document_id)
        .bind(&extra)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

fn contract_is_open(status: &str) -> bool {
    matches!(status, "draft" | "active")
}

/// Update one contract; only an open (`draft | active`) contract may be modified.
pub async fn update_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    patch: &ErpContractPatch,
) -> Result<ErpContractRow, ErpStoreError> {
    let current = get_contract_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ErpStoreError::NotFound)?;
    if !contract_is_open(&current.status) {
        return Err(ErpStoreError::InvalidState(format!(
            "contract {id} is {}; only a draft or active contract can be modified",
            current.status
        )));
    }
    let title = match patch.title.as_deref() {
        Some(value) => Some(non_blank("title", value)?),
        None => None,
    };
    if let Some(terms_version) = patch.terms_version
        && terms_version < 1
    {
        return Err(ErpStoreError::InvalidInput(
            "terms_version must be at least 1".to_owned(),
        ));
    }
    let extra = match patch.extra.as_ref() {
        Some(value) => Some(check_extra(value)?),
        None => None,
    };
    if let Some(party_id) = patch.party_id {
        require_ref_tx(&mut *conn, tenant, "erp_party", party_id, "party_id").await?;
    }
    if let Some(programme_id) = patch.programme_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "programme",
            programme_id,
            "programme_id",
        )
        .await?;
    }
    if let Some(project_id) = patch.project_id {
        require_ref_tx(&mut *conn, tenant, "project", project_id, "project_id").await?;
    }
    if let Some(document_id) = patch.document_id {
        require_ref_tx(&mut *conn, tenant, "document", document_id, "document_id").await?;
    }
    let sql = format!(
        "UPDATE erp_contract SET
            party_id = COALESCE($3, party_id),
            title = COALESCE($4, title),
            terms_version = COALESCE($5, terms_version),
            programme_id = COALESCE($6, programme_id),
            project_id = COALESCE($7, project_id),
            document_id = COALESCE($8, document_id),
            extra = COALESCE($9, extra),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $10
          RETURNING {CONTRACT_COLS}"
    );
    let row = sqlx::query_as::<_, ErpContractRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.party_id)
        .bind(title)
        .bind(patch.terms_version)
        .bind(patch.programme_id)
        .bind(patch.project_id)
        .bind(patch.document_id)
        .bind(&extra)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => stale_or_missing_contract(&mut *conn, tenant, id).await,
    }
}

/// Move a contract between its allowed lifecycle states (`draft -> active|closed|cancelled`,
/// `active -> closed|cancelled`); `closed` and `cancelled` are terminal.
pub async fn transition_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    target: &str,
    expected_version: i64,
) -> Result<ErpContractRow, ErpStoreError> {
    let current = get_contract_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ErpStoreError::NotFound)?;
    let allowed = matches!(
        (current.status.as_str(), target),
        ("draft", "active")
            | ("draft", "closed")
            | ("active", "closed")
            | ("draft", "cancelled")
            | ("active", "cancelled")
    );
    if !allowed {
        return Err(ErpStoreError::InvalidState(format!(
            "contract {id} is {} and cannot move to {target}",
            current.status
        )));
    }
    let sql = format!(
        "UPDATE erp_contract SET status = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $4
          RETURNING {CONTRACT_COLS}"
    );
    let row = sqlx::query_as::<_, ErpContractRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(target)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => stale_or_missing_contract(&mut *conn, tenant, id).await,
    }
}

// ── erp_commitment ──────────────────────────────────────────────────────────────────────

/// A new commitment.
pub struct NewErpCommitment {
    /// Parent contract.
    pub contract_id: Uuid,
    /// Title.
    pub title: String,
    /// Optional programme.
    pub programme_id: Option<Uuid>,
    /// Optional project.
    pub project_id: Option<Uuid>,
    /// Optional WBS node.
    pub wbs_node_id: Option<Uuid>,
    /// Structured lines.
    pub lines: Value,
    /// Total in minor units.
    pub total_amount_minor: i64,
    /// Three-letter currency.
    pub currency: Option<String>,
    /// Extension document.
    pub extra: Value,
}

/// A commitment patch; absent fields keep their stored value.
pub struct ErpCommitmentPatch {
    /// New contract.
    pub contract_id: Option<Uuid>,
    /// New title.
    pub title: Option<String>,
    /// New programme.
    pub programme_id: Option<Uuid>,
    /// New project.
    pub project_id: Option<Uuid>,
    /// New WBS node.
    pub wbs_node_id: Option<Uuid>,
    /// New lines.
    pub lines: Option<Value>,
    /// New total.
    pub total_amount_minor: Option<i64>,
    /// New currency.
    pub currency: Option<String>,
    /// New extension document.
    pub extra: Option<Value>,
}

/// List the tenant's commitments.
pub async fn list_commitments_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    contract_id: Option<Uuid>,
    programme_id: Option<Uuid>,
    project_id: Option<Uuid>,
    status: Option<&str>,
) -> Result<Vec<ErpCommitmentRow>, ErpStoreError> {
    let sql = format!(
        "SELECT {COMMITMENT_COLS} FROM erp_commitment
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR contract_id = $2)
            AND ($3::uuid IS NULL OR programme_id = $3)
            AND ($4::uuid IS NULL OR project_id = $4)
            AND ($5::text IS NULL OR status = $5)
          ORDER BY created_at DESC, id DESC"
    );
    let rows = sqlx::query_as::<_, ErpCommitmentRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(contract_id)
        .bind(programme_id)
        .bind(project_id)
        .bind(status)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Read one commitment in the tenant.
pub async fn get_commitment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ErpCommitmentRow>, ErpStoreError> {
    let sql =
        format!("SELECT {COMMITMENT_COLS} FROM erp_commitment WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as::<_, ErpCommitmentRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Create one commitment.
pub async fn create_commitment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewErpCommitment,
) -> Result<ErpCommitmentRow, ErpStoreError> {
    let title = non_blank("title", &new.title)?;
    let lines = check_lines(&new.lines)?;
    let extra = check_extra(&new.extra)?;
    if new.total_amount_minor < 0 {
        return Err(ErpStoreError::InvalidInput(
            "total_amount_minor must not be negative".to_owned(),
        ));
    }
    let currency = check_currency(new.currency.as_deref().unwrap_or("EUR"))?;
    require_ref_tx(
        &mut *conn,
        tenant,
        "erp_contract",
        new.contract_id,
        "contract_id",
    )
    .await?;
    if let Some(programme_id) = new.programme_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "programme",
            programme_id,
            "programme_id",
        )
        .await?;
    }
    if let Some(project_id) = new.project_id {
        require_ref_tx(&mut *conn, tenant, "project", project_id, "project_id").await?;
    }
    if let Some(wbs_node_id) = new.wbs_node_id {
        require_ref_tx(&mut *conn, tenant, "wbs_node", wbs_node_id, "wbs_node_id").await?;
    }
    let sql = format!(
        "INSERT INTO erp_commitment
             (tenant_id, contract_id, title, programme_id, project_id, wbs_node_id, lines,
              total_amount_minor, currency, extra)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING {COMMITMENT_COLS}"
    );
    let row = sqlx::query_as::<_, ErpCommitmentRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.contract_id)
        .bind(&title)
        .bind(new.programme_id)
        .bind(new.project_id)
        .bind(new.wbs_node_id)
        .bind(&lines)
        .bind(new.total_amount_minor)
        .bind(&currency)
        .bind(&extra)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

fn commitment_is_open(status: &str) -> bool {
    status == "open"
}

/// Update one commitment; only an `open` commitment may be modified.
pub async fn update_commitment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    patch: &ErpCommitmentPatch,
) -> Result<ErpCommitmentRow, ErpStoreError> {
    let current = get_commitment_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ErpStoreError::NotFound)?;
    if !commitment_is_open(&current.status) {
        return Err(ErpStoreError::InvalidState(format!(
            "commitment {id} is {}; only an open commitment can be modified",
            current.status
        )));
    }
    let title = match patch.title.as_deref() {
        Some(value) => Some(non_blank("title", value)?),
        None => None,
    };
    let lines = match patch.lines.as_ref() {
        Some(value) => Some(check_lines(value)?),
        None => None,
    };
    let extra = match patch.extra.as_ref() {
        Some(value) => Some(check_extra(value)?),
        None => None,
    };
    if let Some(total) = patch.total_amount_minor
        && total < 0
    {
        return Err(ErpStoreError::InvalidInput(
            "total_amount_minor must not be negative".to_owned(),
        ));
    }
    let currency = match patch.currency.as_deref() {
        Some(value) => Some(check_currency(value)?),
        None => None,
    };
    if let Some(contract_id) = patch.contract_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "erp_contract",
            contract_id,
            "contract_id",
        )
        .await?;
    }
    if let Some(programme_id) = patch.programme_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "programme",
            programme_id,
            "programme_id",
        )
        .await?;
    }
    if let Some(project_id) = patch.project_id {
        require_ref_tx(&mut *conn, tenant, "project", project_id, "project_id").await?;
    }
    if let Some(wbs_node_id) = patch.wbs_node_id {
        require_ref_tx(&mut *conn, tenant, "wbs_node", wbs_node_id, "wbs_node_id").await?;
    }
    let sql = format!(
        "UPDATE erp_commitment SET
            contract_id = COALESCE($3, contract_id),
            title = COALESCE($4, title),
            programme_id = COALESCE($5, programme_id),
            project_id = COALESCE($6, project_id),
            wbs_node_id = COALESCE($7, wbs_node_id),
            lines = COALESCE($8, lines),
            total_amount_minor = COALESCE($9, total_amount_minor),
            currency = COALESCE($10, currency),
            extra = COALESCE($11, extra),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $12
          RETURNING {COMMITMENT_COLS}"
    );
    let row = sqlx::query_as::<_, ErpCommitmentRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.contract_id)
        .bind(title)
        .bind(patch.programme_id)
        .bind(patch.project_id)
        .bind(patch.wbs_node_id)
        .bind(lines)
        .bind(patch.total_amount_minor)
        .bind(currency)
        .bind(&extra)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => stale_or_missing_commitment(&mut *conn, tenant, id).await,
    }
}

/// Cancel an open commitment. A cancelled, paid or closed commitment is terminal.
pub async fn cancel_commitment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
) -> Result<ErpCommitmentRow, ErpStoreError> {
    transition_commitment_tx(conn, tenant, id, "cancelled", expected_version).await
}

/// Settle an open commitment to `paid`. A cancelled, paid or closed commitment is terminal.
pub async fn settle_commitment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
) -> Result<ErpCommitmentRow, ErpStoreError> {
    transition_commitment_tx(conn, tenant, id, "paid", expected_version).await
}

async fn transition_commitment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    target: &str,
    expected_version: i64,
) -> Result<ErpCommitmentRow, ErpStoreError> {
    let current = get_commitment_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ErpStoreError::NotFound)?;
    if !commitment_is_open(&current.status) {
        return Err(ErpStoreError::InvalidState(format!(
            "commitment {id} is {} and cannot move to {target}",
            current.status
        )));
    }
    let sql = format!(
        "UPDATE erp_commitment SET status = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $4
          RETURNING {COMMITMENT_COLS}"
    );
    let row = sqlx::query_as::<_, ErpCommitmentRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(target)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => stale_or_missing_commitment(&mut *conn, tenant, id).await,
    }
}

// ── erp_invoice ─────────────────────────────────────────────────────────────────────────

/// A new invoice.
pub struct NewErpInvoice {
    /// Optional contract.
    pub contract_id: Option<Uuid>,
    /// Optional commitment.
    pub commitment_id: Option<Uuid>,
    /// `payable | receivable`.
    pub direction: String,
    /// Amount in minor units.
    pub amount_minor: i64,
    /// Three-letter currency.
    pub currency: Option<String>,
    /// Issued timestamp.
    pub issued_at: Option<DateTime<Utc>>,
    /// Due timestamp.
    pub due_at: Option<DateTime<Utc>>,
    /// Extension document.
    pub extra: Value,
}

/// An invoice patch; absent fields keep their stored value.
pub struct ErpInvoicePatch {
    /// New contract.
    pub contract_id: Option<Uuid>,
    /// New commitment.
    pub commitment_id: Option<Uuid>,
    /// New direction.
    pub direction: Option<String>,
    /// New amount.
    pub amount_minor: Option<i64>,
    /// New currency.
    pub currency: Option<String>,
    /// New issued timestamp.
    pub issued_at: Option<DateTime<Utc>>,
    /// New due timestamp.
    pub due_at: Option<DateTime<Utc>>,
    /// New extension document.
    pub extra: Option<Value>,
}

/// List the tenant's invoices.
pub async fn list_invoices_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    contract_id: Option<Uuid>,
    commitment_id: Option<Uuid>,
    direction: Option<&str>,
    status: Option<&str>,
) -> Result<Vec<ErpInvoiceRow>, ErpStoreError> {
    let sql = format!(
        "SELECT {INVOICE_COLS} FROM erp_invoice
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR contract_id = $2)
            AND ($3::uuid IS NULL OR commitment_id = $3)
            AND ($4::text IS NULL OR direction = $4)
            AND ($5::text IS NULL OR status = $5)
          ORDER BY created_at DESC, id DESC"
    );
    let rows = sqlx::query_as::<_, ErpInvoiceRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(contract_id)
        .bind(commitment_id)
        .bind(direction)
        .bind(status)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Read one invoice in the tenant.
pub async fn get_invoice_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ErpInvoiceRow>, ErpStoreError> {
    let sql = format!("SELECT {INVOICE_COLS} FROM erp_invoice WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as::<_, ErpInvoiceRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Create one invoice.
pub async fn create_invoice_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewErpInvoice,
) -> Result<ErpInvoiceRow, ErpStoreError> {
    let direction = check_direction(&new.direction)?;
    if new.amount_minor <= 0 {
        return Err(ErpStoreError::InvalidInput(
            "amount_minor must be positive".to_owned(),
        ));
    }
    let currency = check_currency(new.currency.as_deref().unwrap_or("EUR"))?;
    let extra = check_extra(&new.extra)?;
    if let Some(contract_id) = new.contract_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "erp_contract",
            contract_id,
            "contract_id",
        )
        .await?;
    }
    if let Some(commitment_id) = new.commitment_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "erp_commitment",
            commitment_id,
            "commitment_id",
        )
        .await?;
    }
    let sql = format!(
        "INSERT INTO erp_invoice
             (tenant_id, contract_id, commitment_id, direction, amount_minor, currency,
              issued_at, due_at, extra)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING {INVOICE_COLS}"
    );
    let row = sqlx::query_as::<_, ErpInvoiceRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.contract_id)
        .bind(new.commitment_id)
        .bind(&direction)
        .bind(new.amount_minor)
        .bind(&currency)
        .bind(new.issued_at)
        .bind(new.due_at)
        .bind(&extra)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Why the sales-acceptance → ERP invoice bridge refused (beyond a generic ERP store error).
#[derive(Debug, thiserror::Error)]
pub enum AcceptanceInvoiceError {
    /// A generic ERP store failure (database, missing row, invalid input, state, stale version).
    #[error(transparent)]
    Erp(#[from] ErpStoreError),
    /// No `sales_contract_acceptance` row with that id exists in the caller's tenant.
    #[error("no such contract acceptance in this tenant")]
    AcceptanceNotFound,
    /// The acceptance's `sales_contract` row is missing (the acceptance FK normally prevents it).
    #[error("no such sales contract in this tenant")]
    SalesContractNotFound,
    /// `sales_contract.amount_cents` is zero, so no positive ERP invoice amount can be derived.
    #[error("sales contract {0} has amount_cents <= 0")]
    SalesContractAmountZero(Uuid),
    /// An ERP invoice already exists for this acceptance event.
    #[error("invoice {invoice_id} already exists for acceptance {acceptance_id}")]
    InvoiceExists {
        /// The existing invoice id.
        invoice_id: Uuid,
        /// The acceptance event the existing invoice already bills.
        acceptance_id: Uuid,
    },
    /// The caller supplied an `erp_contract_id` that is not in this tenant.
    #[error("no such ERP contract in this tenant")]
    ErpContractNotFound(Uuid),
    /// The caller supplied an `erp_contract_id` whose status is not `active`.
    #[error("ERP contract {0} is not active")]
    ErpContractNotActive(Uuid),
}

impl From<sqlx::Error> for AcceptanceInvoiceError {
    fn from(error: sqlx::Error) -> Self {
        Self::Erp(ErpStoreError::Database(error))
    }
}

fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// `erp.invoice_from_acceptance`'s store input.
pub struct NewInvoiceFromAcceptance {
    /// The accepted `sales_contract_acceptance` event to bill.
    pub acceptance_id: Uuid,
    /// Issued timestamp; `None` means now.
    pub issued_at: Option<DateTime<Utc>>,
    /// Due timestamp.
    pub due_at: DateTime<Utc>,
    /// Existing active ERP contract to invoice against; `None` creates a draft one.
    pub erp_contract_id: Option<Uuid>,
}

/// The bridge result: the created invoice and the ERP contract it is against.
pub struct InvoiceFromAcceptanceResult {
    /// The created draft receivable invoice.
    pub invoice: ErpInvoiceRow,
    /// The ERP contract the invoice is against (existing or created in the same transaction).
    pub erp_contract_id: Uuid,
    /// Whether this call created the ERP contract.
    pub erp_contract_created: bool,
}

/// Create a draft receivable ERP invoice from an accepted sales contract, in the caller's
/// transaction.
///
/// Policy: `amount_minor` is `sales_contract.amount_cents`, `currency` is
/// `sales_contract.currency`, `direction` is `receivable`. When `erp_contract_id` is given it
/// must be an `active` contract in the caller's tenant; otherwise a `draft` `erp_contract` is
/// created from the sales contract title with the acceptance provenance in `extra`. The invoice
/// `extra` carries the acceptance provenance (`sales_contract_id`, `sales_contract_acceptance_id`,
/// `acceptance_content_hash`, `document_id`, `document_version`, `terms_snapshot_sha256`).
///
/// One invoice per acceptance (whatever its status, including void): the pre-check and the
/// unique key both answer [`AcceptanceInvoiceError::InvoiceExists`] carrying the existing
/// invoice id.
pub async fn create_invoice_from_acceptance_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewInvoiceFromAcceptance,
) -> Result<InvoiceFromAcceptanceResult, AcceptanceInvoiceError> {
    let acceptance =
        crate::pricing::get_contract_acceptance_by_id_tx(&mut *conn, tenant, new.acceptance_id)
            .await
            .map_err(|error| match error {
                crate::pricing::PricingStoreError::Database(error) => {
                    AcceptanceInvoiceError::Erp(ErpStoreError::Database(error))
                }
                other => AcceptanceInvoiceError::Erp(ErpStoreError::InvalidInput(format!(
                    "reading the contract acceptance: {other}"
                ))),
            })?
            .ok_or(AcceptanceInvoiceError::AcceptanceNotFound)?;
    let sales_contract =
        crate::proposals::get_contract_tx(&mut *conn, tenant, acceptance.contract_id)
            .await
            .map_err(|error| match error {
                crate::proposals::ProposalsStoreError::Database(error) => {
                    AcceptanceInvoiceError::Erp(ErpStoreError::Database(error))
                }
                other => AcceptanceInvoiceError::Erp(ErpStoreError::InvalidInput(format!(
                    "reading the sales contract: {other}"
                ))),
            })?
            .ok_or(AcceptanceInvoiceError::SalesContractNotFound)?;

    let existing: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM erp_invoice WHERE tenant_id = $1 AND sales_contract_acceptance_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(acceptance.id)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(invoice_id) = existing {
        return Err(AcceptanceInvoiceError::InvoiceExists {
            invoice_id,
            acceptance_id: acceptance.id,
        });
    }

    if sales_contract.amount_cents <= 0 {
        return Err(AcceptanceInvoiceError::SalesContractAmountZero(
            sales_contract.id,
        ));
    }

    let (erp_contract_id, erp_contract_created) = match new.erp_contract_id {
        Some(contract_id) => {
            let contract = get_contract_tx(&mut *conn, tenant, contract_id)
                .await?
                .ok_or(AcceptanceInvoiceError::ErpContractNotFound(contract_id))?;
            if contract.status != "active" {
                return Err(AcceptanceInvoiceError::ErpContractNotActive(contract_id));
            }
            (contract.id, false)
        }
        None => {
            let contract_extra = json!({
                "sales_contract_id": sales_contract.id,
                "sales_contract_acceptance_id": acceptance.id,
                "acceptance_content_hash": acceptance.content_hash,
                "source": "sales_acceptance",
            });
            let contract = create_contract_tx(
                &mut *conn,
                tenant,
                &NewErpContract {
                    party_id: None,
                    title: sales_contract.title.clone(),
                    terms_version: None,
                    programme_id: None,
                    project_id: None,
                    document_id: None,
                    extra: contract_extra,
                },
            )
            .await?;
            (contract.id, true)
        }
    };

    let currency = check_currency(&sales_contract.currency)?;
    let terms_snapshot_sha256 = sha256_hex(&acceptance.terms_snapshot);
    let invoice_extra = json!({
        "sales_contract_id": sales_contract.id,
        "sales_contract_acceptance_id": acceptance.id,
        "acceptance_content_hash": acceptance.content_hash,
        "document_id": acceptance.document_id,
        "document_version": acceptance.document_version,
        "terms_snapshot_sha256": terms_snapshot_sha256,
    });
    let issued_at = new.issued_at.unwrap_or_else(Utc::now);
    let sql = format!(
        "INSERT INTO erp_invoice
             (tenant_id, contract_id, direction, amount_minor, currency, issued_at, due_at,
              extra, sales_contract_acceptance_id)
         VALUES ($1, $2, 'receivable', $3, $4, $5, $6, $7, $8)
         ON CONFLICT (tenant_id, sales_contract_acceptance_id) DO NOTHING
         RETURNING {INVOICE_COLS}"
    );
    let inserted = sqlx::query_as::<_, ErpInvoiceRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(erp_contract_id)
        .bind(sales_contract.amount_cents)
        .bind(&currency)
        .bind(issued_at)
        .bind(new.due_at)
        .bind(&invoice_extra)
        .bind(acceptance.id)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(invoice) = inserted else {
        let existing: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM erp_invoice
              WHERE tenant_id = $1 AND sales_contract_acceptance_id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(acceptance.id)
        .fetch_optional(&mut *conn)
        .await?;
        return Err(match existing {
            Some(invoice_id) => AcceptanceInvoiceError::InvoiceExists {
                invoice_id,
                acceptance_id: acceptance.id,
            },
            None => AcceptanceInvoiceError::Erp(ErpStoreError::InvalidState(
                "the invoice insert conflicted without an existing acceptance invoice".to_owned(),
            )),
        });
    };
    Ok(InvoiceFromAcceptanceResult {
        invoice,
        erp_contract_id,
        erp_contract_created,
    })
}

fn invoice_is_open(status: &str) -> bool {
    matches!(status, "draft" | "issued")
}

/// Update one invoice; only a `draft | issued` invoice may be modified.
pub async fn update_invoice_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    patch: &ErpInvoicePatch,
) -> Result<ErpInvoiceRow, ErpStoreError> {
    let current = get_invoice_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ErpStoreError::NotFound)?;
    if !invoice_is_open(&current.status) {
        return Err(ErpStoreError::InvalidState(format!(
            "invoice {id} is {}; only a draft or issued invoice can be modified",
            current.status
        )));
    }
    let direction = match patch.direction.as_deref() {
        Some(value) => Some(check_direction(value)?),
        None => None,
    };
    if let Some(amount) = patch.amount_minor
        && amount <= 0
    {
        return Err(ErpStoreError::InvalidInput(
            "amount_minor must be positive".to_owned(),
        ));
    }
    let currency = match patch.currency.as_deref() {
        Some(value) => Some(check_currency(value)?),
        None => None,
    };
    let extra = match patch.extra.as_ref() {
        Some(value) => Some(check_extra(value)?),
        None => None,
    };
    if let Some(contract_id) = patch.contract_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "erp_contract",
            contract_id,
            "contract_id",
        )
        .await?;
    }
    if let Some(commitment_id) = patch.commitment_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "erp_commitment",
            commitment_id,
            "commitment_id",
        )
        .await?;
    }
    let sql = format!(
        "UPDATE erp_invoice SET
            contract_id = COALESCE($3, contract_id),
            commitment_id = COALESCE($4, commitment_id),
            direction = COALESCE($5, direction),
            amount_minor = COALESCE($6, amount_minor),
            currency = COALESCE($7, currency),
            issued_at = COALESCE($8, issued_at),
            due_at = COALESCE($9, due_at),
            extra = COALESCE($10, extra),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $11
          RETURNING {INVOICE_COLS}"
    );
    let row = sqlx::query_as::<_, ErpInvoiceRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.contract_id)
        .bind(patch.commitment_id)
        .bind(direction)
        .bind(patch.amount_minor)
        .bind(currency)
        .bind(patch.issued_at)
        .bind(patch.due_at)
        .bind(&extra)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => stale_or_missing_invoice(&mut *conn, tenant, id).await,
    }
}

/// Transition an invoice: `issue` (`draft -> issued`), `pay` (`issued -> paid`) or `void`
/// (`draft | issued -> void`). `paid` and `void` are terminal.
pub async fn transition_invoice_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    target: &str,
    expected_version: i64,
) -> Result<ErpInvoiceRow, ErpStoreError> {
    let current = get_invoice_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ErpStoreError::NotFound)?;
    let allowed = matches!(
        (current.status.as_str(), target),
        ("draft", "issued") | ("issued", "paid") | ("draft", "void") | ("issued", "void")
    );
    if !allowed {
        return Err(ErpStoreError::InvalidState(format!(
            "invoice {id} is {} and cannot move to {target}",
            current.status
        )));
    }
    let sql = format!(
        "UPDATE erp_invoice SET
            status = $3,
            issued_at = CASE WHEN $3 = 'issued' THEN COALESCE(issued_at, now()) ELSE issued_at END,
            paid_at = CASE WHEN $3 = 'paid' THEN COALESCE(paid_at, now()) ELSE paid_at END,
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $4
          RETURNING {INVOICE_COLS}"
    );
    let row = sqlx::query_as::<_, ErpInvoiceRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(target)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => stale_or_missing_invoice(&mut *conn, tenant, id).await,
    }
}

// ── erp_payment ─────────────────────────────────────────────────────────────────────────

/// A new payment.
pub struct NewErpPayment {
    /// `payable | receivable`.
    pub direction: String,
    /// Amount in minor units.
    pub amount_minor: i64,
    /// Three-letter currency.
    pub currency: Option<String>,
    /// Optional method.
    pub method: Option<String>,
    /// Optional reference.
    pub reference: Option<String>,
    /// Optional contract.
    pub contract_id: Option<Uuid>,
    /// Optional commitment.
    pub commitment_id: Option<Uuid>,
    /// Optional invoice.
    pub invoice_id: Option<Uuid>,
    /// Extension document.
    pub extra: Value,
}

/// A payment patch; absent fields keep their stored value.
pub struct ErpPaymentPatch {
    /// New method.
    pub method: Option<String>,
    /// New reference.
    pub reference: Option<String>,
    /// New extension document.
    pub extra: Option<Value>,
}

/// List the tenant's payments.
pub async fn list_payments_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    direction: Option<&str>,
    status: Option<&str>,
    refund_of: Option<Uuid>,
) -> Result<Vec<ErpPaymentRow>, ErpStoreError> {
    let sql = format!(
        "SELECT {PAYMENT_COLS} FROM erp_payment
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR direction = $2)
            AND ($3::text IS NULL OR status = $3)
            AND ($4::uuid IS NULL OR refund_of = $4)
          ORDER BY created_at DESC, id DESC"
    );
    let rows = sqlx::query_as::<_, ErpPaymentRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(direction)
        .bind(status)
        .bind(refund_of)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Read one payment in the tenant.
pub async fn get_payment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ErpPaymentRow>, ErpStoreError> {
    let sql = format!("SELECT {PAYMENT_COLS} FROM erp_payment WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as::<_, ErpPaymentRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Create one pending payment.
pub async fn create_payment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewErpPayment,
) -> Result<ErpPaymentRow, ErpStoreError> {
    let direction = check_direction(&new.direction)?;
    if new.amount_minor <= 0 {
        return Err(ErpStoreError::InvalidInput(
            "amount_minor must be positive".to_owned(),
        ));
    }
    let currency = check_currency(new.currency.as_deref().unwrap_or("EUR"))?;
    let extra = check_extra(&new.extra)?;
    if let Some(contract_id) = new.contract_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "erp_contract",
            contract_id,
            "contract_id",
        )
        .await?;
    }
    if let Some(commitment_id) = new.commitment_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "erp_commitment",
            commitment_id,
            "commitment_id",
        )
        .await?;
    }
    if let Some(invoice_id) = new.invoice_id {
        require_ref_tx(&mut *conn, tenant, "erp_invoice", invoice_id, "invoice_id").await?;
    }
    let sql = format!(
        "INSERT INTO erp_payment
             (tenant_id, direction, amount_minor, currency, method, reference, contract_id,
              commitment_id, invoice_id, extra)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING {PAYMENT_COLS}"
    );
    let row = sqlx::query_as::<_, ErpPaymentRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&direction)
        .bind(new.amount_minor)
        .bind(&currency)
        .bind(&new.method)
        .bind(&new.reference)
        .bind(new.contract_id)
        .bind(new.commitment_id)
        .bind(new.invoice_id)
        .bind(&extra)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Update one pending payment's non-amount fields; a captured, failed or cancelled payment is
/// terminal.
pub async fn update_payment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    patch: &ErpPaymentPatch,
) -> Result<ErpPaymentRow, ErpStoreError> {
    let current = get_payment_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ErpStoreError::NotFound)?;
    if current.status != "pending" {
        return Err(ErpStoreError::InvalidState(format!(
            "payment {id} is {}; only a pending payment can be modified",
            current.status
        )));
    }
    let extra = match patch.extra.as_ref() {
        Some(value) => Some(check_extra(value)?),
        None => None,
    };
    let sql = format!(
        "UPDATE erp_payment SET
            method = COALESCE($3, method),
            reference = COALESCE($4, reference),
            extra = COALESCE($5, extra),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $6
          RETURNING {PAYMENT_COLS}"
    );
    let row = sqlx::query_as::<_, ErpPaymentRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(&patch.method)
        .bind(&patch.reference)
        .bind(&extra)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => stale_or_missing_payment(&mut *conn, tenant, id).await,
    }
}

/// Capture a pending payment; any other state is terminal.
pub async fn capture_payment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
) -> Result<ErpPaymentRow, ErpStoreError> {
    let current = get_payment_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ErpStoreError::NotFound)?;
    if current.status != "pending" {
        return Err(ErpStoreError::InvalidState(format!(
            "payment {id} is {} and cannot be captured",
            current.status
        )));
    }
    let sql = format!(
        "UPDATE erp_payment SET status = 'captured', paid_at = COALESCE(paid_at, now()),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {PAYMENT_COLS}"
    );
    let row = sqlx::query_as::<_, ErpPaymentRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => stale_or_missing_payment(&mut *conn, tenant, id).await,
    }
}

/// Cancel a pending payment; any other state is terminal.
pub async fn cancel_payment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
) -> Result<ErpPaymentRow, ErpStoreError> {
    let current = get_payment_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ErpStoreError::NotFound)?;
    if current.status != "pending" {
        return Err(ErpStoreError::InvalidState(format!(
            "payment {id} is {} and cannot be cancelled",
            current.status
        )));
    }
    let sql = format!(
        "UPDATE erp_payment SET status = 'cancelled', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {PAYMENT_COLS}"
    );
    let row = sqlx::query_as::<_, ErpPaymentRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => stale_or_missing_payment(&mut *conn, tenant, id).await,
    }
}

/// Create a pending refund row against a captured payment.
///
/// Only a captured payment can be refunded, and the refund is bounded by the captured amount;
/// another currency is refused. The new row's `refund_of` names the original payment.
#[allow(clippy::too_many_arguments)]
pub async fn refund_payment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    original_id: Uuid,
    amount_minor: i64,
    currency: Option<&str>,
    method: Option<&str>,
    reference: Option<&str>,
    extra: &Value,
) -> Result<ErpPaymentRow, ErpStoreError> {
    if amount_minor <= 0 {
        return Err(ErpStoreError::InvalidInput(
            "amount_minor must be positive".to_owned(),
        ));
    }
    let original = get_payment_tx(&mut *conn, tenant, original_id)
        .await?
        .ok_or(ErpStoreError::NotFound)?;
    if original.status != "captured" {
        return Err(ErpStoreError::InvalidState(format!(
            "payment {original_id} is {}; only a captured payment can be refunded",
            original.status
        )));
    }
    if amount_minor > original.amount_minor {
        return Err(ErpStoreError::InvalidInput(format!(
            "refund amount {amount_minor} exceeds the captured payment amount {}",
            original.amount_minor
        )));
    }
    if let Some(currency) = currency {
        let currency = check_currency(currency)?;
        if currency != original.currency {
            return Err(ErpStoreError::InvalidInput(format!(
                "refund currency {currency} does not match the captured payment currency {}",
                original.currency
            )));
        }
    }
    let extra = check_extra(extra)?;
    let sql = format!(
        "INSERT INTO erp_payment
             (tenant_id, direction, amount_minor, currency, status, refund_of, method, reference,
              contract_id, commitment_id, invoice_id, extra)
         VALUES ($1, $2, $3, $4, 'pending', $5, $6, $7, $8, $9, $10, $11)
         RETURNING {PAYMENT_COLS}"
    );
    let row = sqlx::query_as::<_, ErpPaymentRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&original.direction)
        .bind(amount_minor)
        .bind(&original.currency)
        .bind(original.id)
        .bind(method)
        .bind(reference)
        .bind(original.contract_id)
        .bind(original.commitment_id)
        .bind(original.invoice_id)
        .bind(&extra)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

// ── erp_delivery ────────────────────────────────────────────────────────────────────────

/// A new delivery acceptance row.
pub struct NewErpDelivery {
    /// Title.
    pub title: String,
    /// Optional programme.
    pub programme_id: Option<Uuid>,
    /// Optional project.
    pub project_id: Option<Uuid>,
    /// Optional existing project deliverable.
    pub project_deliverable_id: Option<Uuid>,
    /// Notes.
    pub notes: Option<String>,
    /// Extension document.
    pub extra: Value,
}

/// A delivery patch; absent fields keep their stored value.
pub struct ErpDeliveryPatch {
    /// New title.
    pub title: Option<String>,
    /// New programme.
    pub programme_id: Option<Uuid>,
    /// New project.
    pub project_id: Option<Uuid>,
    /// New project deliverable.
    pub project_deliverable_id: Option<Uuid>,
    /// New notes.
    pub notes: Option<String>,
    /// New extension document.
    pub extra: Option<Value>,
}

/// List the tenant's deliveries.
pub async fn list_deliveries_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Option<Uuid>,
    project_id: Option<Uuid>,
    status: Option<&str>,
) -> Result<Vec<ErpDeliveryRow>, ErpStoreError> {
    let sql = format!(
        "SELECT {DELIVERY_COLS} FROM erp_delivery
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR programme_id = $2)
            AND ($3::uuid IS NULL OR project_id = $3)
            AND ($4::text IS NULL OR status = $4)
          ORDER BY created_at DESC, id DESC"
    );
    let rows = sqlx::query_as::<_, ErpDeliveryRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .bind(project_id)
        .bind(status)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Read one delivery in the tenant.
pub async fn get_delivery_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ErpDeliveryRow>, ErpStoreError> {
    let sql = format!("SELECT {DELIVERY_COLS} FROM erp_delivery WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as::<_, ErpDeliveryRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Create one pending delivery acceptance.
pub async fn create_delivery_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewErpDelivery,
) -> Result<ErpDeliveryRow, ErpStoreError> {
    let title = non_blank("title", &new.title)?;
    let extra = check_extra(&new.extra)?;
    if let Some(programme_id) = new.programme_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "programme",
            programme_id,
            "programme_id",
        )
        .await?;
    }
    if let Some(project_id) = new.project_id {
        require_ref_tx(&mut *conn, tenant, "project", project_id, "project_id").await?;
    }
    if let Some(deliverable_id) = new.project_deliverable_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "project_deliverable",
            deliverable_id,
            "project_deliverable_id",
        )
        .await?;
    }
    let sql = format!(
        "INSERT INTO erp_delivery
             (tenant_id, title, programme_id, project_id, project_deliverable_id, notes, extra)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {DELIVERY_COLS}"
    );
    let row = sqlx::query_as::<_, ErpDeliveryRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&title)
        .bind(new.programme_id)
        .bind(new.project_id)
        .bind(new.project_deliverable_id)
        .bind(new.notes.as_deref().unwrap_or(""))
        .bind(&extra)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Update one delivery; only a `pending` delivery may be modified.
pub async fn update_delivery_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    patch: &ErpDeliveryPatch,
) -> Result<ErpDeliveryRow, ErpStoreError> {
    let current = get_delivery_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ErpStoreError::NotFound)?;
    if current.status != "pending" {
        return Err(ErpStoreError::InvalidState(format!(
            "delivery {id} is {}; only a pending delivery can be modified",
            current.status
        )));
    }
    let title = match patch.title.as_deref() {
        Some(value) => Some(non_blank("title", value)?),
        None => None,
    };
    let extra = match patch.extra.as_ref() {
        Some(value) => Some(check_extra(value)?),
        None => None,
    };
    if let Some(programme_id) = patch.programme_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "programme",
            programme_id,
            "programme_id",
        )
        .await?;
    }
    if let Some(project_id) = patch.project_id {
        require_ref_tx(&mut *conn, tenant, "project", project_id, "project_id").await?;
    }
    if let Some(deliverable_id) = patch.project_deliverable_id {
        require_ref_tx(
            &mut *conn,
            tenant,
            "project_deliverable",
            deliverable_id,
            "project_deliverable_id",
        )
        .await?;
    }
    let sql = format!(
        "UPDATE erp_delivery SET
            title = COALESCE($3, title),
            programme_id = COALESCE($4, programme_id),
            project_id = COALESCE($5, project_id),
            project_deliverable_id = COALESCE($6, project_deliverable_id),
            notes = COALESCE($7, notes),
            extra = COALESCE($8, extra),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $9
          RETURNING {DELIVERY_COLS}"
    );
    let row = sqlx::query_as::<_, ErpDeliveryRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(title)
        .bind(patch.programme_id)
        .bind(patch.project_id)
        .bind(patch.project_deliverable_id)
        .bind(&patch.notes)
        .bind(&extra)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => stale_or_missing_delivery(&mut *conn, tenant, id).await,
    }
}

/// Transition a pending delivery to `accepted`, `rejected` or `problem`; the three are terminal.
pub async fn transition_delivery_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    target: &str,
    notes: Option<&str>,
    expected_version: i64,
) -> Result<ErpDeliveryRow, ErpStoreError> {
    if !matches!(target, "accepted" | "rejected" | "problem") {
        return Err(ErpStoreError::InvalidInput(format!(
            "delivery target {target:?} must be accepted, rejected or problem"
        )));
    }
    let current = get_delivery_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ErpStoreError::NotFound)?;
    if current.status != "pending" {
        return Err(ErpStoreError::InvalidState(format!(
            "delivery {id} is {} and cannot move to {target}",
            current.status
        )));
    }
    let sql = format!(
        "UPDATE erp_delivery SET
            status = $3,
            accepted_at = CASE WHEN $3 = 'accepted' THEN COALESCE(accepted_at, now())
                               ELSE accepted_at END,
            notes = COALESCE($4, notes),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $5
          RETURNING {DELIVERY_COLS}"
    );
    let row = sqlx::query_as::<_, ErpDeliveryRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(target)
        .bind(notes)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => stale_or_missing_delivery(&mut *conn, tenant, id).await,
    }
}
