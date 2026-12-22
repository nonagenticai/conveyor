#![forbid(unsafe_code)]
//! WP-PRICE — deterministic pricing quote snapshots, versioned proposal/contract document
//! templates and non-e-signature acceptance events (local build-out; preflight pending,
//! live-pending; no live writes are claimed).
//!
//! * `pricing.quote_compute|quote_get|quote_list` — compute an immutable quote snapshot from
//!   lines and an approved `pricing_basis` pinned to its governed document id + version, with
//!   deterministic integer minor-unit arithmetic (no float) and explicit subtotal, discount,
//!   tax and total cents;
//! * `pricing.template_set|template_get|template_list` — versioned proposal/contract document
//!   templates: a new set appends an immutable version (`base_version` pins the expected
//!   current version), `template_get` reads a specific or the current version;
//! * `proposal.accept|acceptance_get|acceptance_list` and
//!   `contract.accept|acceptance_get|acceptance_list` — record and read a non-electronic-
//!   signature acceptance event for a proposal/contract. An acceptance is recorded only by an
//!   active human member of the tenant (`403 acceptance_requires_person` for any machine
//!   principal), only for the current subject row version (`409
//!   proposal_version_superseded` / `contract_version_superseded` for a superseded version),
//!   only against an approved distinct-human approval gate for the current governed document
//!   (`409 proposal_not_approved` / `contract_not_approved` otherwise), and at most once
//!   (`409 proposal_already_accepted` / `contract_already_accepted`). The event pins the
//!   governed document's terms snapshot and its sha256, the gate and human decision row, and
//!   `e_signature_claimed` is always false: an acceptance is never an electronic signature.
//!
//! No existing pricing/proposal/contract action is changed. Every write is transaction-scoped,
//! every id is resolved in the caller's tenant before a write, and a refusal leaves no row
//! behind.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::documents::document_error;
use crate::invoke::{ActionError, HandlerCtx};
use crate::proposals::{
    CONTRACT_APPROVE_GATE, CONTRACT_TARGET_PREFIX, PROPOSAL_APPROVE_GATE, PROPOSAL_TARGET_PREFIX,
    approved_document_for_gate_tx, contract_not_approved, decode_cursor, optional_trimmed,
    proposal_not_approved, proposals_error, recorded_actor, require_approved_pricing_basis_tx,
    require_non_blank, sha256_hex,
};
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

// ── shared helpers ────────────────────────────────────────────────────────────────────────

fn pricing_error(error: store::pricing::PricingStoreError, action: &str) -> ActionError {
    use store::pricing::PricingStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::AcceptanceAlreadyExists => ActionError::new(
            409,
            "acceptance_exists",
            "an acceptance event already exists for this subject",
        ),
        E::SubjectVersionSuperseded => ActionError::new(
            409,
            "subject_version_superseded",
            "the subject version moved; re-read it and accept the current version",
        ),
        E::TemplateVersionConflict => ActionError::new(
            409,
            "template_version_conflict",
            "the template version changed concurrently; re-read it and retry",
        ),
    }
}

fn quote_math_error(error: store::pricing::PricingMathError) -> ActionError {
    use store::pricing::PricingMathError as E;
    match error {
        E::EmptyLines => invalid("lines", "required", "a quote needs at least one line"),
        E::InvalidQuantity => invalid("lines", "invalid_value", "quantity must be at least 1"),
        E::NonPositiveUnitAmount => invalid(
            "lines",
            "invalid_value",
            "unit_amount_cents must be positive",
        ),
        E::LineOverflow | E::SubtotalOverflow | E::TotalOverflow => {
            invalid("lines", "invalid_value", "the quote total overflows")
        }
        E::DiscountBpsOutOfRange => invalid(
            "discount_bps",
            "invalid_value",
            "discount_bps must be between 0 and 10000",
        ),
        E::TaxBpsOutOfRange => invalid(
            "tax_bps",
            "invalid_value",
            "tax_bps must be between 0 and 10000",
        ),
    }
}

fn is_sha256_hex(raw: &str) -> bool {
    raw.len() == 64
        && raw
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn normalize_template_kind(raw: &str) -> Result<String, ActionError> {
    let kind = raw.trim().to_ascii_lowercase();
    if !matches!(kind.as_str(), "proposal" | "contract") {
        return Err(invalid(
            "template_kind",
            "invalid_value",
            "template_kind must be proposal or contract",
        ));
    }
    Ok(kind)
}

fn normalize_template_key(raw: &str) -> Result<String, ActionError> {
    let key = raw.trim();
    if key.is_empty() {
        return Err(invalid("template_key", "required", "must not be empty"));
    }
    let mut chars = key.chars();
    let Some(first) = chars.next() else {
        return Err(invalid("template_key", "required", "must not be empty"));
    };
    if !first.is_ascii_lowercase()
        || key.len() > 100
        || !chars.all(|ch| {
            ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '_' | '.' | '-')
        })
    {
        return Err(invalid(
            "template_key",
            "invalid_value",
            "template_key must match ^[a-z][a-z0-9_.-]{0,99}$",
        ));
    }
    Ok(key.to_owned())
}

fn require_person_actor(ctx: &HandlerCtx, action: &str) -> Result<(), ActionError> {
    if ctx.actor_kind != "user" || ctx.actor_id.is_nil() {
        return Err(ActionError::new(
            403,
            "acceptance_requires_person",
            format!(
                "{action}: a person's acceptance is required, not a {} principal's; no \
                 acceptance row is written",
                ctx.actor_kind
            ),
        ));
    }
    Ok(())
}

fn proposal_version_superseded(proposal_id: Uuid, expected: i64, current: i64) -> ActionError {
    ActionError::new(
        409,
        "proposal_version_superseded",
        format!(
            "proposal {proposal_id} is at version {current}; expected_version {expected} is \
             superseded; re-read the proposal and accept the current version"
        ),
    )
}

fn contract_version_superseded(contract_id: Uuid, expected: i64, current: i64) -> ActionError {
    ActionError::new(
        409,
        "contract_version_superseded",
        format!(
            "contract {contract_id} is at version {current}; expected_version {expected} is \
             superseded; re-read the contract and accept the current version"
        ),
    )
}

fn proposal_already_accepted(proposal_id: Uuid) -> ActionError {
    ActionError::new(
        409,
        "proposal_already_accepted",
        format!("proposal {proposal_id} already has a recorded acceptance event"),
    )
}

fn contract_already_accepted(contract_id: Uuid) -> ActionError {
    ActionError::new(
        409,
        "contract_already_accepted",
        format!("contract {contract_id} already has a recorded acceptance event"),
    )
}

fn template_version_conflict(kind: &str, key: &str, expected: i64, current: i64) -> ActionError {
    ActionError::new(
        409,
        "template_version_conflict",
        format!(
            "template {kind}/{key} is at version {current}, not base_version {expected}; \
             re-read the template and retry"
        ),
    )
}

// ── pricing.quote_* ───────────────────────────────────────────────────────────────────────

/// One line as `pricing.quote_compute` accepts it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QuoteLineIn {
    /// What the line covers.
    pub description: String,
    /// Quantity; at least 1.
    pub quantity: i32,
    /// Unit price in minor units (cents); strictly positive.
    pub unit_amount_cents: i64,
}

/// `pricing.quote_compute` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QuoteComputeIn {
    /// The approved pricing basis the quote is priced against.
    pub pricing_basis_id: Uuid,
    /// The pricing-basis governed document version to pin; the basis's pinned version when
    /// absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis_version: Option<i64>,
    /// The quote title; the pricing basis title when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Discount rate in basis points (0..=10000); 0 when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount_bps: Option<i32>,
    /// Tax rate in basis points (0..=10000); 0 when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_bps: Option<i32>,
    /// The proposal the quote is linked to, when one is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal_id: Option<Uuid>,
    /// The contract the quote is linked to, when one is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<Uuid>,
    /// The opportunity the quote is linked to, when one is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opportunity_id: Option<Uuid>,
    /// The priced lines; at least one, each with positive quantity and unit amount.
    #[serde(default)]
    pub lines: Vec<QuoteLineIn>,
}

/// One priced line of a quote snapshot.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QuoteLineOut {
    /// Row id.
    pub id: Uuid,
    /// The 1-based position among the quote's lines.
    pub position: i16,
    /// What the line covers.
    pub description: String,
    /// Quantity.
    pub quantity: i32,
    /// Unit price in minor units.
    pub unit_amount_cents: i64,
    /// Quantity × unit price in minor units.
    pub line_total_cents: i64,
}

/// A deterministic quote snapshot with its explicit totals and lines.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QuoteOut {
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
    /// The priced lines, in position order.
    pub lines: Vec<QuoteLineOut>,
    /// The recording principal, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// `pricing.quote_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QuoteGetIn {
    /// The quote id.
    pub quote_id: Uuid,
}

/// `pricing.quote_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QuoteListIn {
    /// Filter to quotes priced against one pricing basis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pricing_basis_id: Option<Uuid>,
    /// Filter to quotes linked to one proposal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal_id: Option<Uuid>,
    /// Filter to quotes linked to one contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<Uuid>,
    /// Filter to quotes linked to one opportunity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opportunity_id: Option<Uuid>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

fn quote_out(
    record: store::pricing::QuoteRecord,
    lines: Vec<store::pricing::QuoteLineRecord>,
) -> QuoteOut {
    QuoteOut {
        id: record.id,
        title: record.title,
        pricing_basis_id: record.pricing_basis_id,
        basis_document_id: record.basis_document_id,
        basis_document_version: record.basis_document_version,
        proposal_id: record.proposal_id,
        contract_id: record.contract_id,
        opportunity_id: record.opportunity_id,
        currency: record.currency,
        discount_bps: record.discount_bps,
        tax_bps: record.tax_bps,
        subtotal_cents: record.subtotal_cents,
        discount_cents: record.discount_cents,
        tax_cents: record.tax_cents,
        total_cents: record.total_cents,
        line_count: record.line_count,
        content_hash: record.content_hash,
        lines: lines
            .into_iter()
            .map(|line| QuoteLineOut {
                id: line.id,
                position: line.position,
                description: line.description,
                quantity: line.quantity,
                unit_amount_cents: line.unit_amount_cents,
                line_total_cents: line.line_total_cents,
            })
            .collect(),
        created_by: record.created_by,
        created_at: record.created_at,
    }
}

/// Compute and persist a deterministic pricing quote snapshot from lines + an approved pricing
/// basis.
///
/// The basis must be approved, active/published at its pinned governed document version
/// (`409 pricing_basis_unapproved` otherwise) and match a supplied `basis_version`
/// (`409 pricing_basis_version_mismatch` otherwise). Lines require quantity >= 1 and
/// `unit_amount_cents > 0`; discount and tax are basis points 0..=10000 with integer half-up
/// rounding. The quote and its lines are immutable snapshots; a refusal writes no row.
#[crate::action(
    name = "pricing.quote_compute",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pricing_quote_compute(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QuoteComputeIn,
) -> Result<HandlerOutput<QuoteOut>, ActionError> {
    let action = "pricing.quote_compute";
    let basis =
        store::proposals::get_pricing_basis_tx(&mut *tx, ctx.tenant, input.pricing_basis_id)
            .await
            .map_err(|error| proposals_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such pricing basis"))?;
    if let Some(basis_version) = input.basis_version
        && basis_version != basis.document_version
    {
        return Err(ActionError::new(
            409,
            "pricing_basis_version_mismatch",
            format!(
                "pricing basis {} pins governed document version {}, not {basis_version}",
                basis.id, basis.document_version
            ),
        ));
    }
    require_approved_pricing_basis_tx(&mut *tx, ctx.tenant, &basis, action).await?;
    if let Some(proposal_id) = input.proposal_id
        && store::proposals::get_proposal_tx(&mut *tx, ctx.tenant, proposal_id)
            .await
            .map_err(|error| proposals_error(error, action))?
            .is_none()
    {
        return Err(ActionError::resource_not_found("such proposal"));
    }
    if let Some(contract_id) = input.contract_id
        && store::proposals::get_contract_tx(&mut *tx, ctx.tenant, contract_id)
            .await
            .map_err(|error| proposals_error(error, action))?
            .is_none()
    {
        return Err(ActionError::resource_not_found("such contract"));
    }
    if let Some(opportunity_id) = input.opportunity_id
        && store::sales_pipeline::get_opportunity_tx(&mut *tx, ctx.tenant, opportunity_id)
            .await
            .map_err(|error| store_error(error, action))?
            .is_none()
    {
        return Err(ActionError::resource_not_found("such opportunity"));
    }
    let discount_bps = input.discount_bps.unwrap_or(0);
    if !(0..=10_000).contains(&discount_bps) {
        return Err(invalid(
            "discount_bps",
            "invalid_value",
            "discount_bps must be between 0 and 10000",
        ));
    }
    let tax_bps = input.tax_bps.unwrap_or(0);
    if !(0..=10_000).contains(&tax_bps) {
        return Err(invalid(
            "tax_bps",
            "invalid_value",
            "tax_bps must be between 0 and 10000",
        ));
    }
    if input.lines.is_empty() {
        return Err(invalid(
            "lines",
            "required",
            "a quote needs at least one line",
        ));
    }
    struct ResolvedLine {
        description: String,
        quantity: i32,
        unit_amount_cents: i64,
        line_total_cents: i64,
    }
    let mut resolved = Vec::with_capacity(input.lines.len());
    let mut amounts = Vec::with_capacity(input.lines.len());
    for (index, line) in input.lines.iter().enumerate() {
        let description =
            require_non_blank(&format!("lines[{index}].description"), &line.description)?;
        if line.quantity < 1 {
            return Err(invalid(
                &format!("lines[{index}].quantity"),
                "invalid_value",
                "quantity must be at least 1",
            ));
        }
        if line.unit_amount_cents <= 0 {
            return Err(invalid(
                &format!("lines[{index}].unit_amount_cents"),
                "invalid_value",
                "unit_amount_cents must be positive",
            ));
        }
        let line_total_cents =
            store::pricing::line_total_cents(line.quantity, line.unit_amount_cents)
                .map_err(quote_math_error)?;
        resolved.push(ResolvedLine {
            description,
            quantity: line.quantity,
            unit_amount_cents: line.unit_amount_cents,
            line_total_cents,
        });
        amounts.push(store::pricing::QuoteLineAmount {
            quantity: line.quantity,
            unit_amount_cents: line.unit_amount_cents,
        });
    }
    let totals = store::pricing::compute_quote_totals(&amounts, discount_bps, tax_bps)
        .map_err(quote_math_error)?;
    let title = match input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => value.to_owned(),
        None => basis.title.clone(),
    };
    let title = require_non_blank("title", &title)?;
    let line_count = i32::try_from(resolved.len())
        .map_err(|_| invalid("lines", "too_many", "too many quote lines"))?;
    let mut canonical = format!(
        "sales_quote:v1|basis={}|doc={}@{}|currency={}|discount_bps={}|tax_bps={}|subtotal={}|\
         discount={}|tax={}|total={}",
        basis.id,
        basis.document_id,
        basis.document_version,
        basis.currency,
        totals.discount_bps,
        totals.tax_bps,
        totals.subtotal_cents,
        totals.discount_cents,
        totals.tax_cents,
        totals.total_cents
    );
    for (index, line) in resolved.iter().enumerate() {
        canonical.push_str(&format!(
            "|line:{}:{}:{}:{}:{}",
            index + 1,
            line.description,
            line.quantity,
            line.unit_amount_cents,
            line.line_total_cents
        ));
    }
    let content_hash = sha256_hex(&canonical);
    let quote_id = Uuid::now_v7();
    let quote = store::pricing::insert_quote_tx(
        &mut *tx,
        ctx.tenant,
        &store::pricing::NewQuote {
            id: quote_id,
            title,
            pricing_basis_id: basis.id,
            basis_document_id: basis.document_id,
            basis_document_version: basis.document_version,
            proposal_id: input.proposal_id,
            contract_id: input.contract_id,
            opportunity_id: input.opportunity_id,
            currency: basis.currency.clone(),
            discount_bps: totals.discount_bps,
            tax_bps: totals.tax_bps,
            subtotal_cents: totals.subtotal_cents,
            discount_cents: totals.discount_cents,
            tax_cents: totals.tax_cents,
            total_cents: totals.total_cents,
            line_count,
            content_hash,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| pricing_error(error, action))?;
    for (index, line) in resolved.into_iter().enumerate() {
        let position = i16::try_from(index + 1)
            .map_err(|_| invalid("lines", "too_many", "too many quote lines"))?;
        let _ = store::pricing::insert_quote_line_tx(
            &mut *tx,
            ctx.tenant,
            &store::pricing::NewQuoteLine {
                quote_id: quote.id,
                position,
                description: line.description,
                quantity: line.quantity,
                unit_amount_cents: line.unit_amount_cents,
                line_total_cents: line.line_total_cents,
            },
        )
        .await
        .map_err(|error| pricing_error(error, action))?;
    }
    let lines = store::pricing::list_quote_lines_tx(&mut *tx, ctx.tenant, quote.id)
        .await
        .map_err(|error| pricing_error(error, action))?;
    Ok(HandlerOutput::created(quote_out(quote, lines)))
}

/// Read one pricing quote snapshot with its explicit totals and lines.
#[crate::action(
    name = "pricing.quote_get",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pricing_quote_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QuoteGetIn,
) -> Result<HandlerOutput<QuoteOut>, ActionError> {
    let action = "pricing.quote_get";
    let record = store::pricing::get_quote_tx(&mut *tx, ctx.tenant, input.quote_id)
        .await
        .map_err(|error| pricing_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such quote"))?;
    let lines = store::pricing::list_quote_lines_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| pricing_error(error, action))?;
    Ok(HandlerOutput::ok(quote_out(record, lines)))
}

/// One page of pricing quote snapshots, newest first.
#[crate::action(
    name = "pricing.quote_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pricing_quote_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QuoteListIn,
) -> Result<Page<QuoteOut>, ActionError> {
    let action = "pricing.quote_list";
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = decode_cursor(input.page.cursor.as_deref())?;
    let mut rows = store::pricing::list_quotes_tx(
        &mut *tx,
        ctx.tenant,
        input.pricing_basis_id,
        input.proposal_id,
        input.contract_id,
        input.opportunity_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| pricing_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let lines = store::pricing::list_quote_lines_tx(&mut *tx, ctx.tenant, row.id)
            .await
            .map_err(|error| pricing_error(error, action))?;
        items.push(quote_out(row, lines));
    }
    Ok(Page { items, next_cursor })
}

// ── pricing.template_* ────────────────────────────────────────────────────────────────────

/// `pricing.template_set` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TemplateSetIn {
    /// The template key (`^[a-z][a-z0-9_.-]{0,99}$`).
    pub template_key: String,
    /// The template kind: `proposal` or `contract`.
    pub template_kind: String,
    /// The template title.
    pub title: String,
    /// The inline body template; mutually exclusive with `document_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_template: Option<String>,
    /// The governed document that carries the template; mutually exclusive with
    /// `body_template`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// The governed document version to pin; its current version when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_version: Option<i64>,
    /// The current version the caller read before appending; refused as superseded when it
    /// does not match (`409 template_version_conflict`). `0` expects a new key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_version: Option<i64>,
}

/// One immutable proposal/contract document template version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TemplateOut {
    /// Row id.
    pub id: Uuid,
    /// The template key.
    pub template_key: String,
    /// `proposal | contract`.
    pub template_kind: String,
    /// The template version; the highest version for a key is the current template.
    pub version: i64,
    /// The template title.
    pub title: String,
    /// The inline body template, when inline.
    pub body_template: Option<String>,
    /// The governed document id, when document-backed.
    pub document_id: Option<Uuid>,
    /// The governed document version pinned, when document-backed.
    pub document_version: Option<i64>,
    /// Sha256 of the template content (lowercase hex).
    pub content_hash: String,
    /// The recording principal, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// `pricing.template_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TemplateGetIn {
    /// Read one template version by row id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_id: Option<Uuid>,
    /// Read a template by key (requires `template_kind`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_key: Option<String>,
    /// The template kind (`proposal` or `contract`); required with `template_key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_kind: Option<String>,
    /// The exact version to read; the current (highest) version when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
}

/// `pricing.template_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TemplateListIn {
    /// Filter by template kind (`proposal` or `contract`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_kind: Option<String>,
    /// Filter by template key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_key: Option<String>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

fn template_out(record: store::pricing::TemplateRecord) -> TemplateOut {
    TemplateOut {
        id: record.id,
        template_key: record.template_key,
        template_kind: record.template_kind,
        version: record.version,
        title: record.title,
        body_template: record.body_template,
        document_id: record.document_id,
        document_version: record.document_version,
        content_hash: record.content_hash,
        created_by: record.created_by,
        created_at: record.created_at,
    }
}

/// Append a new immutable version of a proposal/contract document template.
///
/// A template carries exactly one of an inline `body_template` or a governed `document_id`
/// (+ its pinned `document_version`); both or neither is refused (`422`). The new version is
/// the current version + 1; `base_version`, when supplied, must equal the current version or
/// the write is refused `409 template_version_conflict`. Nothing is edited in place.
#[crate::action(
    name = "pricing.template_set",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pricing_template_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TemplateSetIn,
) -> Result<HandlerOutput<TemplateOut>, ActionError> {
    let action = "pricing.template_set";
    let template_key = normalize_template_key(&input.template_key)?;
    let template_kind = normalize_template_kind(&input.template_kind)?;
    let title = require_non_blank("title", &input.title)?;
    if input.document_id.is_none() && input.document_version.is_some() {
        return Err(invalid(
            "document_version",
            "invalid_value",
            "document_version requires document_id",
        ));
    }
    let body_template = match input.body_template {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(invalid("body_template", "required", "must not be empty"));
            }
            if trimmed.len() > crate::documents::MAX_OUTPUT_BYTES {
                return Err(ActionError::new(
                    413,
                    "payload_too_large",
                    format!(
                        "the body template is {} bytes; the cap is {}",
                        trimmed.len(),
                        crate::documents::MAX_OUTPUT_BYTES
                    ),
                ));
            }
            Some(trimmed.to_owned())
        }
        None => None,
    };
    let document = match input.document_id {
        Some(document_id) => {
            let record = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
                .await
                .map_err(|error| document_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("such document"))?;
            if record.status != "active" {
                return Err(ActionError::new(
                    409,
                    "template_document_unapproved",
                    format!(
                        "document {document_id} is not an active governed document and cannot \
                         back a document template"
                    ),
                ));
            }
            let current_version = i64::try_from(record.version.get()).unwrap_or(i64::MAX);
            let pinned = input.document_version.unwrap_or(current_version);
            if pinned != current_version {
                return Err(ActionError::new(
                    409,
                    "template_document_version_mismatch",
                    format!("document {document_id} is at version {current_version}, not {pinned}"),
                ));
            }
            Some((document_id, pinned, record))
        }
        None => None,
    };
    let (body_template, document_id, document_version, source_document) =
        match (body_template, document) {
            (Some(body), None) => (Some(body), None, None, None),
            (None, Some((id, version, record))) => (None, Some(id), Some(version), Some(record)),
            _ => {
                return Err(invalid(
                    "body_template",
                    "invalid_value",
                    "provide exactly one of body_template or document_id",
                ));
            }
        };
    let content_hash = match (&body_template, &source_document) {
        (Some(body), _) => sha256_hex(body),
        (None, Some(record)) => match record.content_hash.as_deref() {
            Some(hash) if is_sha256_hex(hash) => hash.to_owned(),
            _ => match record.body.as_deref() {
                Some(body) if !body.trim().is_empty() => sha256_hex(body),
                _ => {
                    return Err(invalid(
                        "document_id",
                        "invalid_value",
                        "the governed document carries no body or sha256 content hash to template",
                    ));
                }
            },
        },
        (None, None) => {
            return Err(invalid(
                "body_template",
                "invalid_value",
                "provide exactly one of body_template or document_id",
            ));
        }
    };
    let current = store::pricing::current_template_version_tx(
        &mut *tx,
        ctx.tenant,
        &template_kind,
        &template_key,
    )
    .await
    .map_err(|error| pricing_error(error, action))?;
    if let Some(base) = input.base_version
        && base != current
    {
        return Err(template_version_conflict(
            &template_kind,
            &template_key,
            base,
            current,
        ));
    }
    let version = current.checked_add(1).ok_or_else(|| {
        ActionError::new(
            409,
            "template_version_conflict",
            "template version overflows",
        )
    })?;
    let record = store::pricing::insert_template_tx(
        &mut *tx,
        ctx.tenant,
        &store::pricing::NewTemplate {
            id: Uuid::now_v7(),
            template_key: template_key.clone(),
            template_kind: template_kind.clone(),
            version,
            title,
            body_template,
            document_id,
            document_version,
            content_hash,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| match error {
        store::pricing::PricingStoreError::TemplateVersionConflict => {
            template_version_conflict(&template_kind, &template_key, version, current)
        }
        other => pricing_error(other, action),
    })?;
    Ok(HandlerOutput::created(template_out(record)))
}

/// Read one proposal/contract document template version by id or by `(kind, key[, version])`.
#[crate::action(
    name = "pricing.template_get",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pricing_template_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TemplateGetIn,
) -> Result<HandlerOutput<TemplateOut>, ActionError> {
    let action = "pricing.template_get";
    let version = input.version;
    let record = match (input.template_id, input.template_key, input.template_kind) {
        (Some(template_id), None, None) => {
            if version.is_some() {
                return Err(invalid(
                    "version",
                    "invalid_value",
                    "version requires template_key and template_kind",
                ));
            }
            store::pricing::get_template_by_id_tx(&mut *tx, ctx.tenant, template_id)
                .await
                .map_err(|error| pricing_error(error, action))?
        }
        (None, Some(raw_key), Some(raw_kind)) => {
            let template_key = normalize_template_key(&raw_key)?;
            let template_kind = normalize_template_kind(&raw_kind)?;
            if let Some(version) = version
                && version < 1
            {
                return Err(invalid(
                    "version",
                    "invalid_value",
                    "version must be at least 1",
                ));
            }
            store::pricing::get_template_version_tx(
                &mut *tx,
                ctx.tenant,
                &template_kind,
                &template_key,
                version,
            )
            .await
            .map_err(|error| pricing_error(error, action))?
        }
        _ => {
            return Err(invalid(
                "template_key",
                "invalid_value",
                "provide either template_id or template_key with template_kind",
            ));
        }
    };
    let record = record.ok_or_else(|| ActionError::resource_not_found("such document template"))?;
    Ok(HandlerOutput::ok(template_out(record)))
}

/// One page of proposal/contract document template versions, newest first.
#[crate::action(
    name = "pricing.template_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pricing_template_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TemplateListIn,
) -> Result<Page<TemplateOut>, ActionError> {
    let action = "pricing.template_list";
    let template_kind = match input.template_kind {
        Some(raw) => Some(normalize_template_kind(&raw)?),
        None => None,
    };
    let template_key = match input.template_key {
        Some(raw) => Some(normalize_template_key(&raw)?),
        None => None,
    };
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = decode_cursor(input.page.cursor.as_deref())?;
    let mut rows = store::pricing::list_templates_tx(
        &mut *tx,
        ctx.tenant,
        template_kind.as_deref(),
        template_key.as_deref(),
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| pricing_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(template_out).collect(),
        next_cursor,
    })
}

// ── proposal.accept / acceptance_* ────────────────────────────────────────────────────────

/// `proposal.accept` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalAcceptIn {
    /// The proposal id.
    pub proposal_id: Uuid,
    /// The proposal version the acceptor reviewed; must equal the current proposal row
    /// version or the acceptance is refused as superseded.
    pub expected_version: i64,
    /// An optional note recorded with the non-e-signature acceptance event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// `contract.accept` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractAcceptIn {
    /// The contract id.
    pub contract_id: Uuid,
    /// The contract version the acceptor reviewed; must equal the current contract row
    /// version or the acceptance is refused as superseded.
    pub expected_version: i64,
    /// An optional note recorded with the non-e-signature acceptance event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// One recorded non-e-signature acceptance event.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AcceptanceOut {
    /// Row id.
    pub id: Uuid,
    /// `proposal | contract`.
    pub subject_kind: String,
    /// The accepted proposal or contract id.
    pub subject_id: Uuid,
    /// The subject row version pinned at acceptance.
    pub subject_version: i64,
    /// The governed document id.
    pub document_id: Uuid,
    /// The governed document version pinned at acceptance.
    pub document_version: i64,
    /// The approved gate.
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
    /// Pinned false: an acceptance is never presented as an electronic signature.
    pub e_signature_claimed: bool,
}

/// `proposal.acceptance_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalAcceptanceGetIn {
    /// Read by acceptance row id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acceptance_id: Option<Uuid>,
    /// Read the acceptance event of one proposal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal_id: Option<Uuid>,
}

/// `contract.acceptance_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractAcceptanceGetIn {
    /// Read by acceptance row id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acceptance_id: Option<Uuid>,
    /// Read the acceptance event of one contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<Uuid>,
}

/// `proposal.acceptance_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalAcceptanceListIn {
    /// Filter to one proposal's acceptance event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal_id: Option<Uuid>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `contract.acceptance_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractAcceptanceListIn {
    /// Filter to one contract's acceptance event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<Uuid>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

fn proposal_acceptance_out(record: store::pricing::ProposalAcceptanceRecord) -> AcceptanceOut {
    AcceptanceOut {
        id: record.id,
        subject_kind: "proposal".to_owned(),
        subject_id: record.proposal_id,
        subject_version: record.proposal_version,
        document_id: record.document_id,
        document_version: record.document_version,
        approval_id: record.approval_id,
        decision_id: record.decision_id,
        accepted_by: record.accepted_by,
        accepted_by_kind: record.accepted_by_kind,
        accepted_by_role: record.accepted_by_role,
        accepted_at: record.accepted_at,
        terms_snapshot: record.terms_snapshot,
        content_hash: record.content_hash,
        note: record.note,
        e_signature_claimed: false,
    }
}

fn contract_acceptance_out(record: store::pricing::ContractAcceptanceRecord) -> AcceptanceOut {
    AcceptanceOut {
        id: record.id,
        subject_kind: "contract".to_owned(),
        subject_id: record.contract_id,
        subject_version: record.contract_version,
        document_id: record.document_id,
        document_version: record.document_version,
        approval_id: record.approval_id,
        decision_id: record.decision_id,
        accepted_by: record.accepted_by,
        accepted_by_kind: record.accepted_by_kind,
        accepted_by_role: record.accepted_by_role,
        accepted_at: record.accepted_at,
        terms_snapshot: record.terms_snapshot,
        content_hash: record.content_hash,
        note: record.note,
        e_signature_claimed: false,
    }
}

/// Record a non-electronic-signature acceptance event for a proposal.
///
/// Requires an authenticated person actor who is an active human member of the tenant
/// (`403 acceptance_requires_person` for a machine principal or non-member), the current
/// proposal version (`409 proposal_version_superseded` for a superseded version), an approved
/// distinct-human `proposal.approve` gate for the current governed document (`409
/// proposal_not_approved` otherwise) and no earlier acceptance (`409
/// proposal_already_accepted`). The event pins the governed document terms snapshot + sha256
/// and the approval/decision reference, and `e_signature_claimed` is always false: this is
/// not an electronic signature.
#[crate::action(
    name = "proposal.accept",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proposal_accept(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProposalAcceptIn,
) -> Result<HandlerOutput<AcceptanceOut>, ActionError> {
    let action = "proposal.accept";
    require_person_actor(&ctx, action)?;
    if input.expected_version < 1 {
        return Err(invalid(
            "expected_version",
            "invalid_value",
            "expected_version must be at least 1",
        ));
    }
    let accepted_by_role =
        store::pricing::person_membership_role_tx(&mut *tx, ctx.tenant, ctx.actor_id)
            .await
            .map_err(|error| pricing_error(error, action))?
            .ok_or_else(|| {
                ActionError::new(
                    403,
                    "acceptance_requires_person",
                    format!(
                        "{action}: accepted_by must be an active human member of this tenant; no \
                         acceptance row is written"
                    ),
                )
            })?;
    let proposal = store::proposals::get_proposal_tx(&mut *tx, ctx.tenant, input.proposal_id)
        .await
        .map_err(|error| proposals_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such proposal"))?;
    if proposal.version != input.expected_version {
        return Err(proposal_version_superseded(
            proposal.id,
            input.expected_version,
            proposal.version,
        ));
    }
    let approval_id = proposal
        .approval_id
        .ok_or_else(|| proposal_not_approved(proposal.id))?;
    let target = format!("{PROPOSAL_TARGET_PREFIX}{}", proposal.id);
    let document = approved_document_for_gate_tx(
        &mut *tx,
        ctx.tenant,
        proposal.document_id,
        proposal.document_version,
        approval_id,
        PROPOSAL_APPROVE_GATE,
        &target,
        action,
    )
    .await?
    .ok_or_else(|| proposal_not_approved(proposal.id))?;
    let terms_snapshot = document.body.unwrap_or_default();
    if terms_snapshot.trim().is_empty() {
        return Err(ActionError::new(
            409,
            "proposal_not_approved",
            format!(
                "proposal {} has no governed document terms at its pinned version to accept",
                proposal.id
            ),
        ));
    }
    let content_hash = sha256_hex(&terms_snapshot);
    let decision_id = store::pricing::human_approval_decision_tx(&mut *tx, ctx.tenant, approval_id)
        .await
        .map_err(|error| pricing_error(error, action))?
        .ok_or_else(|| proposal_not_approved(proposal.id))?;
    let note = optional_trimmed(input.note);
    match store::pricing::insert_proposal_acceptance_tx(
        &mut *tx,
        ctx.tenant,
        &store::pricing::NewProposalAcceptance {
            proposal_id: proposal.id,
            proposal_version: proposal.version,
            document_id: proposal.document_id,
            document_version: proposal.document_version,
            approval_id,
            decision_id,
            accepted_by: ctx.actor_id,
            accepted_by_role,
            terms_snapshot,
            content_hash,
            note,
        },
    )
    .await
    {
        Ok(Some(record)) => Ok(HandlerOutput::created(proposal_acceptance_out(record))),
        Ok(None) => Err(proposal_version_superseded(
            proposal.id,
            input.expected_version,
            proposal.version,
        )),
        Err(store::pricing::PricingStoreError::AcceptanceAlreadyExists) => {
            Err(proposal_already_accepted(proposal.id))
        }
        Err(error) => Err(pricing_error(error, action)),
    }
}

/// Read a proposal's non-e-signature acceptance event by acceptance id or proposal id.
#[crate::action(
    name = "proposal.acceptance_get",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proposal_acceptance_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProposalAcceptanceGetIn,
) -> Result<HandlerOutput<AcceptanceOut>, ActionError> {
    let action = "proposal.acceptance_get";
    let record = match (input.acceptance_id, input.proposal_id) {
        (Some(acceptance_id), None) => {
            store::pricing::get_proposal_acceptance_by_id_tx(&mut *tx, ctx.tenant, acceptance_id)
                .await
                .map_err(|error| pricing_error(error, action))?
        }
        (None, Some(proposal_id)) => store::pricing::get_proposal_acceptance_by_proposal_tx(
            &mut *tx,
            ctx.tenant,
            proposal_id,
        )
        .await
        .map_err(|error| pricing_error(error, action))?,
        _ => {
            return Err(invalid(
                "proposal_id",
                "invalid_value",
                "provide exactly one of acceptance_id or proposal_id",
            ));
        }
    };
    let record =
        record.ok_or_else(|| ActionError::resource_not_found("such proposal acceptance"))?;
    Ok(HandlerOutput::ok(proposal_acceptance_out(record)))
}

/// One page of proposal acceptance events, newest first.
#[crate::action(
    name = "proposal.acceptance_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proposal_acceptance_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProposalAcceptanceListIn,
) -> Result<Page<AcceptanceOut>, ActionError> {
    let action = "proposal.acceptance_list";
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = decode_cursor(input.page.cursor.as_deref())?;
    let mut rows = store::pricing::list_proposal_acceptances_tx(
        &mut *tx,
        ctx.tenant,
        input.proposal_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| pricing_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.accepted_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(proposal_acceptance_out).collect(),
        next_cursor,
    })
}

// ── contract.accept / acceptance_* ────────────────────────────────────────────────────────

/// Record a non-electronic-signature acceptance event for a contract.
///
/// Requires an authenticated person actor who is an active human member of the tenant
/// (`403 acceptance_requires_person` for a machine principal or non-member), the current
/// contract version (`409 contract_version_superseded` for a superseded version), an approved
/// distinct-human `contract.approve` gate for the current governed document (`409
/// contract_not_approved` otherwise) and no earlier acceptance (`409 contract_already_accepted`).
/// The event pins the governed document terms snapshot + sha256 and the approval/decision
/// reference, and `e_signature_claimed` is always false: this is not an electronic signature.
#[crate::action(
    name = "contract.accept",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contract_accept(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractAcceptIn,
) -> Result<HandlerOutput<AcceptanceOut>, ActionError> {
    let action = "contract.accept";
    require_person_actor(&ctx, action)?;
    if input.expected_version < 1 {
        return Err(invalid(
            "expected_version",
            "invalid_value",
            "expected_version must be at least 1",
        ));
    }
    let accepted_by_role =
        store::pricing::person_membership_role_tx(&mut *tx, ctx.tenant, ctx.actor_id)
            .await
            .map_err(|error| pricing_error(error, action))?
            .ok_or_else(|| {
                ActionError::new(
                    403,
                    "acceptance_requires_person",
                    format!(
                        "{action}: accepted_by must be an active human member of this tenant; no \
                         acceptance row is written"
                    ),
                )
            })?;
    let contract = store::proposals::get_contract_tx(&mut *tx, ctx.tenant, input.contract_id)
        .await
        .map_err(|error| proposals_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such contract"))?;
    if contract.version != input.expected_version {
        return Err(contract_version_superseded(
            contract.id,
            input.expected_version,
            contract.version,
        ));
    }
    let approval_id = contract
        .approval_id
        .ok_or_else(|| contract_not_approved(contract.id))?;
    let target = format!("{CONTRACT_TARGET_PREFIX}{}", contract.id);
    let document = approved_document_for_gate_tx(
        &mut *tx,
        ctx.tenant,
        contract.document_id,
        contract.document_version,
        approval_id,
        CONTRACT_APPROVE_GATE,
        &target,
        action,
    )
    .await?
    .ok_or_else(|| contract_not_approved(contract.id))?;
    let terms_snapshot = document.body.unwrap_or_default();
    if terms_snapshot.trim().is_empty() {
        return Err(ActionError::new(
            409,
            "contract_not_approved",
            format!(
                "contract {} has no governed document terms at its pinned version to accept",
                contract.id
            ),
        ));
    }
    let content_hash = sha256_hex(&terms_snapshot);
    let decision_id = store::pricing::human_approval_decision_tx(&mut *tx, ctx.tenant, approval_id)
        .await
        .map_err(|error| pricing_error(error, action))?
        .ok_or_else(|| contract_not_approved(contract.id))?;
    let note = optional_trimmed(input.note);
    match store::pricing::insert_contract_acceptance_tx(
        &mut *tx,
        ctx.tenant,
        &store::pricing::NewContractAcceptance {
            contract_id: contract.id,
            contract_version: contract.version,
            document_id: contract.document_id,
            document_version: contract.document_version,
            approval_id,
            decision_id,
            accepted_by: ctx.actor_id,
            accepted_by_role,
            terms_snapshot,
            content_hash,
            note,
        },
    )
    .await
    {
        Ok(Some(record)) => Ok(HandlerOutput::created(contract_acceptance_out(record))),
        Ok(None) => Err(contract_version_superseded(
            contract.id,
            input.expected_version,
            contract.version,
        )),
        Err(store::pricing::PricingStoreError::AcceptanceAlreadyExists) => {
            Err(contract_already_accepted(contract.id))
        }
        Err(error) => Err(pricing_error(error, action)),
    }
}

/// Read a contract's non-e-signature acceptance event by acceptance id or contract id.
#[crate::action(
    name = "contract.acceptance_get",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contract_acceptance_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractAcceptanceGetIn,
) -> Result<HandlerOutput<AcceptanceOut>, ActionError> {
    let action = "contract.acceptance_get";
    let record = match (input.acceptance_id, input.contract_id) {
        (Some(acceptance_id), None) => {
            store::pricing::get_contract_acceptance_by_id_tx(&mut *tx, ctx.tenant, acceptance_id)
                .await
                .map_err(|error| pricing_error(error, action))?
        }
        (None, Some(contract_id)) => store::pricing::get_contract_acceptance_by_contract_tx(
            &mut *tx,
            ctx.tenant,
            contract_id,
        )
        .await
        .map_err(|error| pricing_error(error, action))?,
        _ => {
            return Err(invalid(
                "contract_id",
                "invalid_value",
                "provide exactly one of acceptance_id or contract_id",
            ));
        }
    };
    let record =
        record.ok_or_else(|| ActionError::resource_not_found("such contract acceptance"))?;
    Ok(HandlerOutput::ok(contract_acceptance_out(record)))
}

/// One page of contract acceptance events, newest first.
#[crate::action(
    name = "contract.acceptance_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contract_acceptance_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractAcceptanceListIn,
) -> Result<Page<AcceptanceOut>, ActionError> {
    let action = "contract.acceptance_list";
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = decode_cursor(input.page.cursor.as_deref())?;
    let mut rows = store::pricing::list_contract_acceptances_tx(
        &mut *tx,
        ctx.tenant,
        input.contract_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| pricing_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.accepted_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(contract_acceptance_out).collect(),
        next_cursor,
    })
}
