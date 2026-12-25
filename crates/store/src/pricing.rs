#![forbid(unsafe_code)]
//! WP-PRICE — deterministic pricing quote snapshots, versioned proposal/contract document
//! templates and non-e-signature acceptance records (migration 0260).
//!
//! The pricing engine math is pure integer arithmetic in minor units plus basis points, never
//! floating point:
//!
//!   * `line_total_cents = quantity * unit_amount_cents` (both positive, overflow refused);
//!   * `subtotal_cents = sum(line_total_cents)`;
//!   * `discount_cents = floor((subtotal_cents * discount_bps + 5000) / 10000)` (half-up);
//!   * `tax_cents = floor(((subtotal_cents - discount_cents) * tax_bps + 5000) / 10000)`;
//!   * `total_cents = subtotal_cents - discount_cents + tax_cents`.
//!
//! A `sales_quote` row is an immutable computation snapshot pinned to an approved `pricing_basis`
//! and its governed document id + version; its `sales_quote_line` rows are immutable. A
//! `sales_document_template` is a versioned proposal/contract document template; the latest
//! version for a `(template_kind, template_key)` is the current template and a new version is a
//! new immutable row. A `sales_proposal_acceptance` / `sales_contract_acceptance` row is an
//! append-only non-e-signature acceptance event: pinned to the subject row version and governed
//! document version, recorded by an active human member of the tenant against the approved
//! human decision, with the accepted terms snapshot + sha256 hash and `e_signature_claimed`
//! pinned false by the schema.
//!
//! Every query takes the caller's tenant explicitly and binds `tenant_id`, on top of the
//! ENABLE + FORCE row-level security policy (`migrations/0260_pricing_acceptance.sql`). This
//! module is transaction-only (`_tx`): the action layer opens the scoped transaction and every
//! write and its audit rows commit together.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// Failures that are more than a database error.
#[derive(Debug, thiserror::Error)]
pub enum PricingStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// An acceptance event already exists for this proposal/contract.
    #[error("an acceptance event already exists for this subject")]
    AcceptanceAlreadyExists,
    /// The subject row moved (version or document version changed) before the acceptance
    /// could be recorded; the caller is holding a superseded version.
    #[error("the subject version moved; the acceptance event was not recorded")]
    SubjectVersionSuperseded,
    /// A concurrent writer recorded the same template version first.
    #[error("the template version changed concurrently")]
    TemplateVersionConflict,
}

fn constraint_is(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .and_then(|database| database.constraint())
        .is_some_and(|name| name == constraint)
}

// ── deterministic pricing math (no float) ────────────────────────────────────────────────

/// Why the pricing math refused an input.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PricingMathError {
    /// A quote needs at least one line.
    #[error("a quote needs at least one line")]
    EmptyLines,
    /// A line quantity must be at least 1.
    #[error("line quantity must be at least 1")]
    InvalidQuantity,
    /// A line unit amount must be positive (zero and negative are refused).
    #[error("line unit_amount_cents must be positive")]
    NonPositiveUnitAmount,
    /// One line total overflows the minor-unit range.
    #[error("the line total overflows")]
    LineOverflow,
    /// The subtotal overflows the minor-unit range.
    #[error("the subtotal overflows")]
    SubtotalOverflow,
    /// A discount rate is outside 0..=10000 basis points.
    #[error("discount_bps must be between 0 and 10000")]
    DiscountBpsOutOfRange,
    /// A tax rate is outside 0..=10000 basis points.
    #[error("tax_bps must be between 0 and 10000")]
    TaxBpsOutOfRange,
    /// The grand total overflows the minor-unit range.
    #[error("the total overflows")]
    TotalOverflow,
}

/// One line amount fed to the pricing engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuoteLineAmount {
    /// Quantity; at least 1.
    pub quantity: i32,
    /// Unit price in minor units; strictly positive.
    pub unit_amount_cents: i64,
}

/// Explicit computed totals of a pricing computation snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuoteTotals {
    /// Sum of the line totals in minor units.
    pub subtotal_cents: i64,
    /// Discount rate in basis points (0..=10000).
    pub discount_bps: i16,
    /// Discount amount in minor units.
    pub discount_cents: i64,
    /// Tax rate in basis points (0..=10000).
    pub tax_bps: i16,
    /// Tax amount in minor units.
    pub tax_cents: i64,
    /// Grand total in minor units.
    pub total_cents: i64,
}

/// Compute one line total: `quantity * unit_amount_cents` in checked integer arithmetic.
/// Zero or negative quantities/unit amounts and overflow are refused.
pub fn line_total_cents(quantity: i32, unit_amount_cents: i64) -> Result<i64, PricingMathError> {
    if quantity < 1 {
        return Err(PricingMathError::InvalidQuantity);
    }
    if unit_amount_cents <= 0 {
        return Err(PricingMathError::NonPositiveUnitAmount);
    }
    let total = i128::from(quantity)
        .checked_mul(i128::from(unit_amount_cents))
        .ok_or(PricingMathError::LineOverflow)?;
    i64::try_from(total).map_err(|_| PricingMathError::LineOverflow)
}

/// Sum the line totals of a pricing computation (the proposal/contract line-total rule).
pub fn sum_line_totals_cents(lines: &[QuoteLineAmount]) -> Result<i64, PricingMathError> {
    if lines.is_empty() {
        return Err(PricingMathError::EmptyLines);
    }
    let mut total: i128 = 0;
    for line in lines {
        let line_total = line_total_cents(line.quantity, line.unit_amount_cents)?;
        total = total
            .checked_add(i128::from(line_total))
            .ok_or(PricingMathError::SubtotalOverflow)?;
    }
    i64::try_from(total).map_err(|_| PricingMathError::SubtotalOverflow)
}

/// Compute explicit deterministic totals from lines plus discount/tax basis points.
///
/// The rounding is half-up in integer minor units, matching the schema CHECK constraints in
/// `migrations/0260_pricing_acceptance.sql`; no floating-point value is used anywhere.
pub fn compute_quote_totals(
    lines: &[QuoteLineAmount],
    discount_bps: i32,
    tax_bps: i32,
) -> Result<QuoteTotals, PricingMathError> {
    if !(0..=10_000).contains(&discount_bps) {
        return Err(PricingMathError::DiscountBpsOutOfRange);
    }
    if !(0..=10_000).contains(&tax_bps) {
        return Err(PricingMathError::TaxBpsOutOfRange);
    }
    let subtotal = sum_line_totals_cents(lines)?;
    let subtotal_wide = i128::from(subtotal);
    let discount_wide = (subtotal_wide * i128::from(discount_bps) + 5_000) / 10_000;
    let discount = i64::try_from(discount_wide).map_err(|_| PricingMathError::TotalOverflow)?;
    let taxable_wide = subtotal_wide - i128::from(discount);
    let tax_wide = (taxable_wide * i128::from(tax_bps) + 5_000) / 10_000;
    let tax = i64::try_from(tax_wide).map_err(|_| PricingMathError::TotalOverflow)?;
    let total_wide = taxable_wide
        .checked_add(tax_wide)
        .ok_or(PricingMathError::TotalOverflow)?;
    let total = i64::try_from(total_wide).map_err(|_| PricingMathError::TotalOverflow)?;
    Ok(QuoteTotals {
        subtotal_cents: subtotal,
        discount_bps: i16::try_from(discount_bps)
            .map_err(|_| PricingMathError::DiscountBpsOutOfRange)?,
        discount_cents: discount,
        tax_bps: i16::try_from(tax_bps).map_err(|_| PricingMathError::TaxBpsOutOfRange)?,
        tax_cents: tax,
        total_cents: total,
    })
}

// ── sales_quote / sales_quote_line ───────────────────────────────────────────────────────

/// One `sales_quote` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct QuoteRecord {
    /// Row id.
    pub id: Uuid,
    /// Quote title.
    pub title: String,
    /// The approved pricing basis referenced.
    pub pricing_basis_id: Uuid,
    /// The pricing basis's governed document id.
    pub basis_document_id: Uuid,
    /// The pricing basis's governed document version.
    pub basis_document_version: i64,
    /// The linked proposal, when one is named.
    pub proposal_id: Option<Uuid>,
    /// The linked contract, when one is named.
    pub contract_id: Option<Uuid>,
    /// The linked opportunity, when one is named.
    pub opportunity_id: Option<Uuid>,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// Discount rate in basis points.
    pub discount_bps: i16,
    /// Tax rate in basis points.
    pub tax_bps: i16,
    /// Sum of the line totals in minor units.
    pub subtotal_cents: i64,
    /// Discount amount in minor units.
    pub discount_cents: i64,
    /// Tax amount in minor units.
    pub tax_cents: i64,
    /// Grand total in minor units.
    pub total_cents: i64,
    /// Number of lines in the snapshot.
    pub line_count: i32,
    /// Sha256 of the canonical computation content (lowercase hex).
    pub content_hash: String,
    /// The recording principal, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A quote snapshot to insert.
#[derive(Clone, Debug)]
pub struct NewQuote {
    /// Row id, minted by the action so lines can reference it.
    pub id: Uuid,
    /// Quote title.
    pub title: String,
    /// The approved pricing basis.
    pub pricing_basis_id: Uuid,
    /// The basis's governed document id.
    pub basis_document_id: Uuid,
    /// The basis's governed document version.
    pub basis_document_version: i64,
    /// The linked proposal.
    pub proposal_id: Option<Uuid>,
    /// The linked contract.
    pub contract_id: Option<Uuid>,
    /// The linked opportunity.
    pub opportunity_id: Option<Uuid>,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// Discount rate in basis points.
    pub discount_bps: i16,
    /// Tax rate in basis points.
    pub tax_bps: i16,
    /// Subtotal in minor units.
    pub subtotal_cents: i64,
    /// Discount in minor units.
    pub discount_cents: i64,
    /// Tax in minor units.
    pub tax_cents: i64,
    /// Grand total in minor units.
    pub total_cents: i64,
    /// Line count.
    pub line_count: i32,
    /// Canonical content hash.
    pub content_hash: String,
    /// The recording principal.
    pub created_by: Option<Uuid>,
}

const QUOTE_COLUMNS: &str = "id, title, pricing_basis_id, basis_document_id, \
                             basis_document_version, proposal_id, contract_id, opportunity_id, \
                             currency, discount_bps, tax_bps, subtotal_cents, discount_cents, \
                             tax_cents, total_cents, line_count, content_hash, created_by, \
                             created_at";

/// Insert one immutable quote snapshot row.
pub async fn insert_quote_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewQuote,
) -> Result<QuoteRecord, PricingStoreError> {
    let sql = format!(
        "INSERT INTO sales_quote
             (id, tenant_id, title, pricing_basis_id, basis_document_id, basis_document_version,
              proposal_id, contract_id, opportunity_id, currency, discount_bps, tax_bps,
              subtotal_cents, discount_cents, tax_cents, total_cents, line_count, content_hash,
              created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17,
                 $18, $19)
         RETURNING {QUOTE_COLUMNS}"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(new.id)
        .bind(tenant.as_uuid())
        .bind(&new.title)
        .bind(new.pricing_basis_id)
        .bind(new.basis_document_id)
        .bind(new.basis_document_version)
        .bind(new.proposal_id)
        .bind(new.contract_id)
        .bind(new.opportunity_id)
        .bind(&new.currency)
        .bind(new.discount_bps)
        .bind(new.tax_bps)
        .bind(new.subtotal_cents)
        .bind(new.discount_cents)
        .bind(new.tax_cents)
        .bind(new.total_cents)
        .bind(new.line_count)
        .bind(&new.content_hash)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// One `sales_quote_line` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct QuoteLineRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning quote.
    pub quote_id: Uuid,
    /// The 1-based position among the quote's lines.
    pub position: i16,
    /// Line description.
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

/// A quote line to insert.
#[derive(Clone, Debug)]
pub struct NewQuoteLine {
    /// The owning quote.
    pub quote_id: Uuid,
    /// The 1-based position.
    pub position: i16,
    /// Line description.
    pub description: String,
    /// Quantity.
    pub quantity: i32,
    /// Unit price in minor units.
    pub unit_amount_cents: i64,
    /// Quantity × unit price in minor units.
    pub line_total_cents: i64,
}

const QUOTE_LINE_COLUMNS: &str = "id, quote_id, position, description, quantity, \
                                  unit_amount_cents, line_total_cents, created_at";

/// Insert one immutable quote line.
pub async fn insert_quote_line_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewQuoteLine,
) -> Result<QuoteLineRecord, PricingStoreError> {
    let sql = format!(
        "INSERT INTO sales_quote_line
             (tenant_id, quote_id, position, description, quantity, unit_amount_cents,
              line_total_cents)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {QUOTE_LINE_COLUMNS}"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.quote_id)
        .bind(new.position)
        .bind(&new.description)
        .bind(new.quantity)
        .bind(new.unit_amount_cents)
        .bind(new.line_total_cents)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one quote snapshot in the caller's tenant.
pub async fn get_quote_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<QuoteRecord>, PricingStoreError> {
    let sql = format!("SELECT {QUOTE_COLUMNS} FROM sales_quote WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// One keyset page of quote snapshots, newest first.
///
/// The filters are independent optional ANDs plus the keyset cursor and limit; a filter struct
/// would be one more place to forget a field.
#[allow(clippy::too_many_arguments)]
pub async fn list_quotes_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    pricing_basis_id: Option<Uuid>,
    proposal_id: Option<Uuid>,
    contract_id: Option<Uuid>,
    opportunity_id: Option<Uuid>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<QuoteRecord>, PricingStoreError> {
    let sql = format!(
        "SELECT {QUOTE_COLUMNS}
           FROM sales_quote
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR pricing_basis_id = $2)
            AND ($3::uuid IS NULL OR proposal_id = $3)
            AND ($4::uuid IS NULL OR contract_id = $4)
            AND ($5::uuid IS NULL OR opportunity_id = $5)
            AND ($6::timestamptz IS NULL OR (created_at, id) < ($6, $7))
          ORDER BY created_at DESC, id DESC
          LIMIT $8"
    );
    let rows = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(pricing_basis_id)
        .bind(proposal_id)
        .bind(contract_id)
        .bind(opportunity_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Every line of one quote snapshot in position order.
pub async fn list_quote_lines_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    quote_id: Uuid,
) -> Result<Vec<QuoteLineRecord>, PricingStoreError> {
    let sql = format!(
        "SELECT {QUOTE_LINE_COLUMNS}
           FROM sales_quote_line
          WHERE tenant_id = $1 AND quote_id = $2
          ORDER BY position, id"
    );
    let rows = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(quote_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

// ── sales_document_template ──────────────────────────────────────────────────────────────

/// One `sales_document_template` row (one immutable version).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct TemplateRecord {
    /// Row id.
    pub id: Uuid,
    /// The template key (unique per tenant per kind).
    pub template_key: String,
    /// `proposal | contract`.
    pub template_kind: String,
    /// The template version; the highest version for a key is the current template.
    pub version: i64,
    /// The template title.
    pub title: String,
    /// The inline body template, when the template is inline.
    pub body_template: Option<String>,
    /// The governed document carrying the template, when document-backed.
    pub document_id: Option<Uuid>,
    /// The governed document version pinned, when document-backed.
    pub document_version: Option<i64>,
    /// Sha256 of the template body/document content (lowercase hex).
    pub content_hash: String,
    /// The recording principal, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A new template version to insert.
#[derive(Clone, Debug)]
pub struct NewTemplate {
    /// Row id, minted by the action.
    pub id: Uuid,
    /// The template key.
    pub template_key: String,
    /// `proposal | contract`.
    pub template_kind: String,
    /// The new version.
    pub version: i64,
    /// The template title.
    pub title: String,
    /// The inline body template, when inline.
    pub body_template: Option<String>,
    /// The governed document id, when document-backed.
    pub document_id: Option<Uuid>,
    /// The governed document version pinned, when document-backed.
    pub document_version: Option<i64>,
    /// The content hash.
    pub content_hash: String,
    /// The recording principal.
    pub created_by: Option<Uuid>,
}

const TEMPLATE_COLUMNS: &str = "id, template_key, template_kind, version, title, body_template, \
                                document_id, document_version, content_hash, created_by, \
                                created_at";

/// The current (highest) version number for a template key, or 0 when none exists yet.
pub async fn current_template_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    template_kind: &str,
    template_key: &str,
) -> Result<i64, PricingStoreError> {
    let current: Option<i64> = sqlx::query_scalar(
        "SELECT MAX(version)
           FROM sales_document_template
          WHERE tenant_id = $1 AND template_kind = $2 AND template_key = $3",
    )
    .bind(tenant.as_uuid())
    .bind(template_kind)
    .bind(template_key)
    .fetch_one(&mut *conn)
    .await?;
    Ok(current.unwrap_or(0))
}

/// Insert one immutable template version row.
pub async fn insert_template_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewTemplate,
) -> Result<TemplateRecord, PricingStoreError> {
    let sql = format!(
        "INSERT INTO sales_document_template
             (id, tenant_id, template_key, template_kind, version, title, body_template,
              document_id, document_version, content_hash, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING {TEMPLATE_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(new.id)
        .bind(tenant.as_uuid())
        .bind(&new.template_key)
        .bind(&new.template_kind)
        .bind(new.version)
        .bind(&new.title)
        .bind(new.body_template.as_deref())
        .bind(new.document_id)
        .bind(new.document_version)
        .bind(&new.content_hash)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "sales_document_template_version_key") {
                PricingStoreError::TemplateVersionConflict
            } else {
                PricingStoreError::Database(error)
            }
        })
}

/// Read one template version by row id in the caller's tenant.
pub async fn get_template_by_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<TemplateRecord>, PricingStoreError> {
    let sql = format!(
        "SELECT {TEMPLATE_COLUMNS} FROM sales_document_template
          WHERE tenant_id = $1 AND id = $2"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one template version by `(kind, key)`: the exact version when `version` is named, or
/// the current (highest) version when it is absent.
pub async fn get_template_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    template_kind: &str,
    template_key: &str,
    version: Option<i64>,
) -> Result<Option<TemplateRecord>, PricingStoreError> {
    let sql = format!(
        "SELECT {TEMPLATE_COLUMNS}
           FROM sales_document_template
          WHERE tenant_id = $1 AND template_kind = $2 AND template_key = $3
            AND ($4::bigint IS NULL OR version = $4)
          ORDER BY version DESC
          LIMIT 1"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(template_kind)
        .bind(template_key)
        .bind(version)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// One keyset page of template versions, newest first.
pub async fn list_templates_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    template_kind: Option<&str>,
    template_key: Option<&str>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<TemplateRecord>, PricingStoreError> {
    let sql = format!(
        "SELECT {TEMPLATE_COLUMNS}
           FROM sales_document_template
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR template_kind = $2)
            AND ($3::text IS NULL OR template_key = $3)
            AND ($4::timestamptz IS NULL OR (created_at, id) < ($4, $5))
          ORDER BY created_at DESC, id DESC
          LIMIT $6"
    );
    let rows = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(template_kind)
        .bind(template_key)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

// ── default template seed (`seed/sales-templates.json`) ──────────────────────────────────

/// The committed default proposal/contract templates, embedded at compile time so a deployment
/// carries them even when `seed/` is absent from the image.
const SALES_TEMPLATES_SEED: &str = include_str!("../../../seed/sales-templates.json");

#[derive(Debug, Deserialize)]
struct SalesTemplateSeedDocument {
    version: i32,
    #[serde(default)]
    templates: Vec<SalesTemplateSeedRow>,
}

#[derive(Debug, Deserialize)]
struct SalesTemplateSeedRow {
    template_key: String,
    template_kind: String,
    title: String,
    body_template: String,
}

/// Failures seeding or parsing the committed default template catalogue.
#[derive(Debug, thiserror::Error)]
pub enum TemplateSeedError {
    /// The database refused a template read or insert.
    #[error(transparent)]
    Store(#[from] PricingStoreError),
    /// The embedded seed document is malformed (a build-time constant).
    #[error("seed/sales-templates.json is invalid: {0}")]
    Document(String),
    /// A seed row carries an invalid key, kind, title or blank body.
    #[error("seed/sales-templates.json row {0:?} is invalid: {1}")]
    Row(String, String),
}

fn seed_template_key_valid(key: &str) -> bool {
    let mut chars = key.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_lowercase())
        && key.len() <= 100
        && chars.all(|ch| {
            ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '_' | '.' | '-')
        })
}

fn seed_content_hash(body: &str) -> String {
    let digest = Sha256::digest(body.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Install the committed default proposal/contract templates (`proposal.default` and
/// `contract.default`, version 1) into one tenant, idempotently.
///
/// The embedded `seed/sales-templates.json` is the seed source. A `(template_kind, template_key)`
/// that already has any version in the tenant is skipped, so a tenant's own edits or appended
/// versions are never overwritten. Returns the number of version-1 rows inserted.
pub async fn seed_sales_templates_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<u32, TemplateSeedError> {
    let document: SalesTemplateSeedDocument = serde_json::from_str(SALES_TEMPLATES_SEED)
        .map_err(|error| TemplateSeedError::Document(error.to_string()))?;
    if document.version != 1 {
        return Err(TemplateSeedError::Document(format!(
            "unsupported version {}",
            document.version
        )));
    }
    let mut inserted = 0u32;
    for row in document.templates {
        if !seed_template_key_valid(&row.template_key) {
            return Err(TemplateSeedError::Row(
                row.template_key,
                "template_key must match ^[a-z][a-z0-9_.-]{0,99}$".to_owned(),
            ));
        }
        if !matches!(row.template_kind.as_str(), "proposal" | "contract") {
            return Err(TemplateSeedError::Row(
                row.template_key,
                "template_kind must be proposal or contract".to_owned(),
            ));
        }
        if row.title.trim().is_empty() {
            return Err(TemplateSeedError::Row(
                row.template_key,
                "title must not be empty".to_owned(),
            ));
        }
        if row.body_template.trim().is_empty() {
            return Err(TemplateSeedError::Row(
                row.template_key,
                "body_template must not be empty".to_owned(),
            ));
        }
        let current =
            current_template_version_tx(conn, tenant, &row.template_kind, &row.template_key)
                .await?;
        if current > 0 {
            continue;
        }
        let content_hash = seed_content_hash(&row.body_template);
        insert_template_tx(
            conn,
            tenant,
            &NewTemplate {
                id: Uuid::now_v7(),
                template_key: row.template_key,
                template_kind: row.template_kind,
                version: 1,
                title: row.title,
                body_template: Some(row.body_template),
                document_id: None,
                document_version: None,
                content_hash,
                created_by: None,
            },
        )
        .await?;
        inserted += 1;
    }
    Ok(inserted)
}

// ── acceptance / person / decision helpers ───────────────────────────────────────────────

/// The active human membership role of `user_id` in the caller's tenant, if any.
pub async fn person_membership_role_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: Uuid,
) -> Result<Option<String>, PricingStoreError> {
    let role: Option<String> = sqlx::query_scalar(
        "SELECT m.role
           FROM membership m
           JOIN app_user u ON u.id = m.user_id
          WHERE m.tenant_id = $1 AND m.user_id = $2
            AND u.kind = 'human' AND u.status = 'active'",
    )
    .bind(tenant.as_uuid())
    .bind(user_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(role)
}

/// The id of the first human approval decision (`decision = 'approve'`,
/// `decided_by_kind = 'human'`) on an approval gate in the caller's tenant.
pub async fn human_approval_decision_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<Uuid>, PricingStoreError> {
    let decision_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id
           FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2
            AND decision = 'approve' AND decided_by_kind = 'human'
          ORDER BY created_at, id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(decision_id)
}

// ── sales_proposal_acceptance ────────────────────────────────────────────────────────────

/// One `sales_proposal_acceptance` row (a non-e-signature acceptance event).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ProposalAcceptanceRecord {
    /// Row id.
    pub id: Uuid,
    /// The accepted proposal.
    pub proposal_id: Uuid,
    /// The proposal row version pinned at acceptance.
    pub proposal_version: i64,
    /// The governed document id.
    pub document_id: Uuid,
    /// The governed document version pinned at acceptance.
    pub document_version: i64,
    /// The approved proposal gate.
    pub approval_id: Uuid,
    /// The human approval decision row.
    pub decision_id: Uuid,
    /// The accepting person.
    pub accepted_by: Uuid,
    /// Pinned `human`: an acceptance is recorded by a person.
    pub accepted_by_kind: String,
    /// The accepting person's tenant membership role snapshot.
    pub accepted_by_role: String,
    /// When the acceptance was recorded.
    pub accepted_at: DateTime<Utc>,
    /// The accepted terms snapshot (the governed document body at the pinned version).
    pub terms_snapshot: String,
    /// Sha256 of the terms snapshot (lowercase hex).
    pub content_hash: String,
    /// Optional note.
    pub note: Option<String>,
    /// Pinned false: no electronic signature is claimed.
    pub e_signature_claimed: bool,
}

/// A proposal acceptance event to insert.
#[derive(Clone, Debug)]
pub struct NewProposalAcceptance {
    /// The accepted proposal.
    pub proposal_id: Uuid,
    /// The current proposal row version being accepted.
    pub proposal_version: i64,
    /// The governed document id.
    pub document_id: Uuid,
    /// The governed document version pinned.
    pub document_version: i64,
    /// The approved proposal gate.
    pub approval_id: Uuid,
    /// The human approval decision row.
    pub decision_id: Uuid,
    /// The accepting person.
    pub accepted_by: Uuid,
    /// The accepting person's membership role.
    pub accepted_by_role: String,
    /// The accepted terms snapshot.
    pub terms_snapshot: String,
    /// Sha256 of the terms snapshot.
    pub content_hash: String,
    /// Optional note.
    pub note: Option<String>,
}

const PROPOSAL_ACCEPTANCE_COLUMNS: &str = "id, proposal_id, proposal_version, document_id, \
                                           document_version, approval_id, decision_id, \
                                           accepted_by, accepted_by_kind, accepted_by_role, \
                                           accepted_at, terms_snapshot, content_hash, note, \
                                           e_signature_claimed";

/// Record one proposal acceptance event only if the proposal is still at the pinned version,
/// document version and approval gate; returns `Ok(None)` when the proposal moved (superseded).
pub async fn insert_proposal_acceptance_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewProposalAcceptance,
) -> Result<Option<ProposalAcceptanceRecord>, PricingStoreError> {
    let sql = format!(
        "INSERT INTO sales_proposal_acceptance
             (tenant_id, proposal_id, proposal_version, document_id, document_version,
              approval_id, decision_id, accepted_by, accepted_by_kind, accepted_by_role,
              terms_snapshot, content_hash, note, e_signature_claimed)
         SELECT $1, p.id, p.version, p.document_id, p.document_version, p.approval_id, $2, $3,
                'human', $4, $5, $6, $7, false
           FROM sales_proposal p
          WHERE p.tenant_id = $1 AND p.id = $8
            AND p.version = $9
            AND p.document_id = $10
            AND p.document_version = $11
            AND p.approval_id = $12
         RETURNING {PROPOSAL_ACCEPTANCE_COLUMNS}"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.decision_id)
        .bind(new.accepted_by)
        .bind(&new.accepted_by_role)
        .bind(&new.terms_snapshot)
        .bind(&new.content_hash)
        .bind(new.note.as_deref())
        .bind(new.proposal_id)
        .bind(new.proposal_version)
        .bind(new.document_id)
        .bind(new.document_version)
        .bind(new.approval_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "sales_proposal_acceptance_proposal_key") {
                PricingStoreError::AcceptanceAlreadyExists
            } else {
                PricingStoreError::Database(error)
            }
        })?;
    Ok(row)
}

/// Read one proposal acceptance by row id in the caller's tenant.
pub async fn get_proposal_acceptance_by_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ProposalAcceptanceRecord>, PricingStoreError> {
    let sql = format!(
        "SELECT {PROPOSAL_ACCEPTANCE_COLUMNS} FROM sales_proposal_acceptance
          WHERE tenant_id = $1 AND id = $2"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Read the acceptance event of one proposal in the caller's tenant.
pub async fn get_proposal_acceptance_by_proposal_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    proposal_id: Uuid,
) -> Result<Option<ProposalAcceptanceRecord>, PricingStoreError> {
    let sql = format!(
        "SELECT {PROPOSAL_ACCEPTANCE_COLUMNS} FROM sales_proposal_acceptance
          WHERE tenant_id = $1 AND proposal_id = $2"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(proposal_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// One keyset page of proposal acceptance events, newest first.
pub async fn list_proposal_acceptances_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    proposal_id: Option<Uuid>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<ProposalAcceptanceRecord>, PricingStoreError> {
    let sql = format!(
        "SELECT {PROPOSAL_ACCEPTANCE_COLUMNS}
           FROM sales_proposal_acceptance
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR proposal_id = $2)
            AND ($3::timestamptz IS NULL OR (accepted_at, id) < ($3, $4))
          ORDER BY accepted_at DESC, id DESC
          LIMIT $5"
    );
    let rows = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(proposal_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

// ── sales_contract_acceptance ────────────────────────────────────────────────────────────

/// One `sales_contract_acceptance` row (a non-e-signature acceptance event).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ContractAcceptanceRecord {
    /// Row id.
    pub id: Uuid,
    /// The accepted contract.
    pub contract_id: Uuid,
    /// The contract row version pinned at acceptance.
    pub contract_version: i64,
    /// The governed document id.
    pub document_id: Uuid,
    /// The governed document version pinned at acceptance.
    pub document_version: i64,
    /// The approved contract gate.
    pub approval_id: Uuid,
    /// The human approval decision row.
    pub decision_id: Uuid,
    /// The accepting person.
    pub accepted_by: Uuid,
    /// Pinned `human`: an acceptance is recorded by a person.
    pub accepted_by_kind: String,
    /// The accepting person's tenant membership role snapshot.
    pub accepted_by_role: String,
    /// When the acceptance was recorded.
    pub accepted_at: DateTime<Utc>,
    /// The accepted terms snapshot (the governed document body at the pinned version).
    pub terms_snapshot: String,
    /// Sha256 of the terms snapshot (lowercase hex).
    pub content_hash: String,
    /// Optional note.
    pub note: Option<String>,
    /// Pinned false: no electronic signature is claimed.
    pub e_signature_claimed: bool,
}

/// A contract acceptance event to insert.
#[derive(Clone, Debug)]
pub struct NewContractAcceptance {
    /// The accepted contract.
    pub contract_id: Uuid,
    /// The current contract row version being accepted.
    pub contract_version: i64,
    /// The governed document id.
    pub document_id: Uuid,
    /// The governed document version pinned.
    pub document_version: i64,
    /// The approved contract gate.
    pub approval_id: Uuid,
    /// The human approval decision row.
    pub decision_id: Uuid,
    /// The accepting person.
    pub accepted_by: Uuid,
    /// The accepting person's membership role.
    pub accepted_by_role: String,
    /// The accepted terms snapshot.
    pub terms_snapshot: String,
    /// Sha256 of the terms snapshot.
    pub content_hash: String,
    /// Optional note.
    pub note: Option<String>,
}

const CONTRACT_ACCEPTANCE_COLUMNS: &str = "id, contract_id, contract_version, document_id, \
                                           document_version, approval_id, decision_id, \
                                           accepted_by, accepted_by_kind, accepted_by_role, \
                                           accepted_at, terms_snapshot, content_hash, note, \
                                           e_signature_claimed";

/// Record one contract acceptance event only if the contract is still at the pinned version,
/// document version and approval gate; returns `Ok(None)` when the contract moved (superseded).
pub async fn insert_contract_acceptance_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewContractAcceptance,
) -> Result<Option<ContractAcceptanceRecord>, PricingStoreError> {
    let sql = format!(
        "INSERT INTO sales_contract_acceptance
             (tenant_id, contract_id, contract_version, document_id, document_version,
              approval_id, decision_id, accepted_by, accepted_by_kind, accepted_by_role,
              terms_snapshot, content_hash, note, e_signature_claimed)
         SELECT $1, c.id, c.version, c.document_id, c.document_version, c.approval_id, $2, $3,
                'human', $4, $5, $6, $7, false
           FROM sales_contract c
          WHERE c.tenant_id = $1 AND c.id = $8
            AND c.version = $9
            AND c.document_id = $10
            AND c.document_version = $11
            AND c.approval_id = $12
         RETURNING {CONTRACT_ACCEPTANCE_COLUMNS}"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.decision_id)
        .bind(new.accepted_by)
        .bind(&new.accepted_by_role)
        .bind(&new.terms_snapshot)
        .bind(&new.content_hash)
        .bind(new.note.as_deref())
        .bind(new.contract_id)
        .bind(new.contract_version)
        .bind(new.document_id)
        .bind(new.document_version)
        .bind(new.approval_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "sales_contract_acceptance_contract_key") {
                PricingStoreError::AcceptanceAlreadyExists
            } else {
                PricingStoreError::Database(error)
            }
        })?;
    Ok(row)
}

/// Read one contract acceptance by row id in the caller's tenant.
pub async fn get_contract_acceptance_by_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ContractAcceptanceRecord>, PricingStoreError> {
    let sql = format!(
        "SELECT {CONTRACT_ACCEPTANCE_COLUMNS} FROM sales_contract_acceptance
          WHERE tenant_id = $1 AND id = $2"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Read the acceptance event of one contract in the caller's tenant.
pub async fn get_contract_acceptance_by_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    contract_id: Uuid,
) -> Result<Option<ContractAcceptanceRecord>, PricingStoreError> {
    let sql = format!(
        "SELECT {CONTRACT_ACCEPTANCE_COLUMNS} FROM sales_contract_acceptance
          WHERE tenant_id = $1 AND contract_id = $2"
    );
    let row = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(contract_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// One keyset page of contract acceptance events, newest first.
pub async fn list_contract_acceptances_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    contract_id: Option<Uuid>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<ContractAcceptanceRecord>, PricingStoreError> {
    let sql = format!(
        "SELECT {CONTRACT_ACCEPTANCE_COLUMNS}
           FROM sales_contract_acceptance
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR contract_id = $2)
            AND ($3::timestamptz IS NULL OR (accepted_at, id) < ($3, $4))
          ORDER BY accepted_at DESC, id DESC
          LIMIT $5"
    );
    let rows = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(contract_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}
