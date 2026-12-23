#![forbid(unsafe_code)]
//! Wave E.3 (WP-M1) — the sales pricing-basis, proposal and contract action family (local
//! build-out per the owner ruling of 2026-12-22; no live writes are claimed).
//!
//! The dedicated family over the governed document store (`document` + `revision`), the
//! approval store (`approval` + `approval_decision`), the approved strategy claims
//! (`strategy_claim`) and the governed email send (`email.send` + `email_suppression`):
//!
//! * `pricing.basis_create|basis_get|basis_list` — a pricing basis is recorded only from a
//!   governed document that is active, published and carries a person-approved
//!   `documents.publish` gate for `document/<id>` (the gate id recorded in the document's
//!   `meta.gate`); the basis pins the document id + version and the approving person;
//! * `proposal.create|get|list|submit|send` — a proposal stores its governed document and
//!   revision and cites only strategy claims that satisfy the same person-approved contract as
//!   `strategy.claim_use` (`strategy.claim.approve` gate for `strategy_claim/<id>`; an
//!   unapproved claim is refused `409 claim_unapproved` with no row written). Every priced
//!   line references an approved pricing basis and pins its governed document id + version;
//!   `proposal.submit` opens an `approvals.*` gate (`proposal.approve`, target
//!   `proposal/<id>`) decided by a distinct human (the approval store refuses the requester);
//! * `contract.create|get|list|submit|send` — a contract stores its governed document and
//!   revision; `contract.submit` opens an `approvals.*` gate (`contract.approve`, target
//!   `contract/<id>`) with a distinct human approver (self-approval refused); no electronic
//!   signature is claimed and `e_signature_claimed` is pinned false;
//! * sending a proposal or contract goes through the existing `email.send` action (the `email`
//!   dispatch seam on `ctx.pool`) after the recipient is normalised and checked against
//!   `email_suppression`: a suppressed address is refused `422 recipient_suppressed` before any
//!   send row or external call.
//!
//! Every write is transaction-scoped, every id is resolved in the caller's tenant before a
//! write, and a refusal leaves no row behind.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{approval_error, invalid, store_error};
use crate::documents::{DOCUMENT_CREATED, document_error, emit_document_event};
use crate::invoke::{ActionError, Authority, HandlerCtx, InvokeRequest};
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

/// The approval gate a governed pricing-basis document is published under.
pub const PRICING_BASIS_DOC_GATE: &str = "documents.publish";
/// The approval gate a strategy claim is approved under (`strategy.claim_use`'s contract).
pub const CLAIM_APPROVE_GATE: &str = "strategy.claim.approve";
/// The `meta.target` prefix for a strategy claim gate.
pub const CLAIM_TARGET_PREFIX: &str = "strategy_claim/";
/// The approval gate a sales proposal is submitted under.
pub const PROPOSAL_APPROVE_GATE: &str = "proposal.approve";
/// The `meta.target` prefix for a proposal gate.
pub const PROPOSAL_TARGET_PREFIX: &str = "proposal/";
/// The approval gate a sales contract is submitted under.
pub const CONTRACT_APPROVE_GATE: &str = "contract.approve";
/// The `meta.target` prefix for a contract gate.
pub const CONTRACT_TARGET_PREFIX: &str = "contract/";

// ── shared helpers ────────────────────────────────────────────────────────────────────────

pub(crate) fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

pub(crate) fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub(crate) fn require_non_blank(field: &str, raw: &str) -> Result<String, ActionError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(invalid(field, "required", "must not be empty"));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn optional_trimmed(raw: Option<String>) -> Option<String> {
    raw.map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn normalize_currency(raw: &str) -> Result<String, ActionError> {
    let code = raw.trim().to_ascii_uppercase();
    if code.chars().count() != 3 || !code.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(invalid(
            "currency",
            "invalid_value",
            "currency must be a 3-letter ISO 4217 code",
        ));
    }
    Ok(code)
}

fn normalize_recipient(raw: &str) -> Result<String, ActionError> {
    let trimmed = raw.trim();
    let lower = trimmed.to_lowercase();
    if lower.is_empty()
        || lower.len() > 254
        || lower.chars().any(char::is_whitespace)
        || lower.chars().any(char::is_control)
    {
        return Err(invalid(
            "to",
            "invalid_address",
            "must be an email address of at most 254 characters",
        ));
    }
    let mut parts = lower.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(invalid(
            "to",
            "invalid_address",
            "must be an email address with one '@'",
        ));
    };
    if local.is_empty()
        || domain.is_empty()
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || domain.contains("..")
    {
        return Err(invalid(
            "to",
            "invalid_address",
            "must be an email address whose domain has a dot",
        ));
    }
    Ok(lower)
}

fn object_or_empty(field: &str, raw: Value) -> Result<Value, ActionError> {
    match raw {
        Value::Null => Ok(json!({})),
        value if value.is_object() => Ok(value),
        _ => Err(invalid(field, "invalid_value", "must be a JSON object")),
    }
}

fn validate_body(body: &str) -> Result<(), ActionError> {
    if body.trim().is_empty() {
        return Err(invalid("body", "required", "must not be empty"));
    }
    if body.len() > crate::documents::MAX_OUTPUT_BYTES {
        return Err(ActionError::new(
            413,
            "payload_too_large",
            format!(
                "the document body is {} bytes; the cap is {}",
                body.len(),
                crate::documents::MAX_OUTPUT_BYTES
            ),
        ));
    }
    Ok(())
}

fn document_version_of(record: &store::document::DocumentRecord) -> i64 {
    i64::try_from(record.version.get()).unwrap_or(i64::MAX)
}

pub(crate) fn decode_cursor(
    raw: Option<&str>,
) -> Result<Option<(DateTime<Utc>, Uuid)>, ActionError> {
    match raw {
        None => Ok(None),
        Some(raw) => store::actions::decode_time_cursor(raw)
            .map(Some)
            .ok_or_else(|| {
                invalid(
                    "cursor",
                    "invalid_cursor",
                    "not a cursor this service issued",
                )
            }),
    }
}

pub(crate) fn proposals_error(
    error: store::proposals::ProposalsStoreError,
    action: &str,
) -> ActionError {
    use store::proposals::ProposalsStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::BasisExists => ActionError::new(
            409,
            "pricing_basis_exists",
            "a pricing basis already exists for this governed document version",
        ),
    }
}

pub(crate) fn pricing_basis_unapproved(basis_id: Uuid) -> ActionError {
    ActionError::new(
        409,
        "pricing_basis_unapproved",
        format!(
            "pricing basis {basis_id} is not approved for use; an approved pricing-basis \
             governed document at its pinned version is required"
        ),
    )
}

pub(crate) fn proposal_not_approved(proposal_id: Uuid) -> ActionError {
    ActionError::new(
        409,
        "proposal_not_approved",
        format!(
            "proposal {proposal_id} has no approved human approval for its current governed \
             document; submit it and have a distinct person approve it"
        ),
    )
}

pub(crate) fn contract_not_approved(contract_id: Uuid) -> ActionError {
    ActionError::new(
        409,
        "contract_not_approved",
        format!(
            "contract {contract_id} has no approved human approval for its current governed \
             document; submit it and have a distinct person approve it"
        ),
    )
}

fn proposal_document_stale(proposal_id: Uuid) -> ActionError {
    ActionError::new(
        409,
        "proposal_document_stale",
        format!(
            "the governed document of proposal {proposal_id} moved after the proposal was \
             recorded; create a new proposal for the new version"
        ),
    )
}

fn contract_document_stale(contract_id: Uuid) -> ActionError {
    ActionError::new(
        409,
        "contract_document_stale",
        format!(
            "the governed document of contract {contract_id} moved after the contract was \
             recorded; create a new contract for the new version"
        ),
    )
}

/// The approval state a proposal or contract read derives from its approval row.
struct ApprovalView {
    status: Option<String>,
    approved: bool,
}

async fn approval_view_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Option<Uuid>,
    action: &str,
) -> Result<ApprovalView, ActionError> {
    let Some(approval_id) = approval_id else {
        return Ok(ApprovalView {
            status: None,
            approved: false,
        });
    };
    let record = store::approval::get_approval_tx(&mut *conn, tenant, approval_id)
        .await
        .map_err(|error| approval_error(error, action))?;
    let Some(record) = record else {
        return Ok(ApprovalView {
            status: None,
            approved: false,
        });
    };
    let status = record.approval.status.as_str().to_owned();
    let human: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM approval_decision
              WHERE tenant_id = $1 AND approval_id = $2
                AND decision = 'approve' AND decided_by_kind = 'human'
         )",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(ApprovalView {
        approved: status == "approved" && human,
        status: Some(status),
    })
}

/// Resolve the governed document behind a gate approval.
///
/// The arguments are the approval identity and the three gate coordinates the caller already
/// holds; grouping them would add a struct every call site has to build for no second use.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn approved_document_for_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    document_id: Uuid,
    document_version: i64,
    approval_id: Uuid,
    gate: &str,
    target: &str,
    action: &str,
) -> Result<Option<store::document::DocumentRecord>, ActionError> {
    let record = store::approval::get_approval_tx(&mut *conn, tenant, approval_id)
        .await
        .map_err(|error| approval_error(error, action))?;
    let Some(record) = record else {
        return Ok(None);
    };
    if record.approval.status.as_str() != "approved" {
        return Ok(None);
    }
    let human: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM approval_decision
              WHERE tenant_id = $1 AND approval_id = $2
                AND decision = 'approve' AND decided_by_kind = 'human'
         )",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    if !human {
        return Ok(None);
    }
    let document = store::document::get_document_tx(&mut *conn, tenant, document_id)
        .await
        .map_err(|error| document_error(error, action))?;
    let Some(document) = document else {
        return Ok(None);
    };
    if document.status != "active" || document_version_of(&document) != document_version {
        return Ok(None);
    }
    let fresh = store::approval::approved_for_target_tx(
        &mut *conn,
        tenant,
        gate,
        target,
        document.updated_at,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    if fresh != Some(approval_id) {
        return Ok(None);
    }
    Ok(Some(document))
}

/// One row of `strategy_claim` read for the claim approval contract.
#[derive(sqlx::FromRow)]
struct ClaimApprovalRow {
    status: String,
    approval_id: Option<Uuid>,
    approved_by: Option<Uuid>,
    approved_version: Option<i64>,
    approved_at: Option<DateTime<Utc>>,
    version: i64,
    updated_at: DateTime<Utc>,
}

/// Enforce the same person-approved contract as `strategy.claim_use`: the claim is approved,
/// its approving gate is the latest approved `strategy.claim.approve` gate for
/// `strategy_claim/<id>` opened at or after the claim's last write, a human approved it, and
/// its source document is still active and published in this tenant.
async fn require_approved_claim_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    claim_id: Uuid,
    action: &str,
) -> Result<(), ActionError> {
    let row: Option<ClaimApprovalRow> = sqlx::query_as(
        "SELECT status, approval_id, approved_by, approved_version, approved_at, version,
                updated_at
           FROM strategy_claim
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(claim_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    let Some(row) = row else {
        return Err(ActionError::resource_not_found("such strategy claim"));
    };
    let unapproved = || {
        ActionError::new(
            409,
            "claim_unapproved",
            format!("claim {claim_id} is not approved for use"),
        )
    };
    let approved = row.status == "approved"
        && row.approval_id.is_some()
        && row.approved_by.is_some()
        && row.approved_at.is_some()
        && row.approved_version == Some(row.version);
    if !approved {
        return Err(unapproved());
    }
    let Some(approval_id) = row.approval_id else {
        return Err(unapproved());
    };
    let target = format!("{CLAIM_TARGET_PREFIX}{claim_id}");
    let found = store::approval::approved_for_target_tx(
        &mut *conn,
        tenant,
        CLAIM_APPROVE_GATE,
        &target,
        row.updated_at,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    if found != Some(approval_id) {
        return Err(unapproved());
    }
    let human: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM approval_decision
              WHERE tenant_id = $1 AND approval_id = $2
                AND decision = 'approve' AND decided_by_kind = 'human'
         )",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    if !human {
        return Err(unapproved());
    }
    let source_published: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
               FROM strategy_claim c
               JOIN document d
                 ON d.tenant_id = c.tenant_id AND d.id = c.source_document_id
              WHERE c.tenant_id = $1 AND c.id = $2
                AND d.status = 'active' AND d.published_at IS NOT NULL
         )",
    )
    .bind(tenant.as_uuid())
    .bind(claim_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    if !source_published {
        return Err(unapproved());
    }
    Ok(())
}

/// A governed pricing basis holds only while its document is active, published, at the pinned
/// version, and carries the recorded person-approved `documents.publish` gate for
/// `document/<id>`. The gate id is the one `documents.publish` merged into `document.meta.gate`
/// when it moved the row into the public window.
pub(crate) async fn require_approved_pricing_basis_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    basis: &store::proposals::PricingBasisRecord,
    action: &str,
) -> Result<(), ActionError> {
    let (Some(approval_id), Some(approved_by)) = (basis.approval_id, basis.approved_by) else {
        return Err(pricing_basis_unapproved(basis.id));
    };
    if basis.status != "approved" || basis.approved_at.is_none() {
        return Err(pricing_basis_unapproved(basis.id));
    }
    let document = store::document::get_document_tx(&mut *conn, tenant, basis.document_id)
        .await
        .map_err(|error| document_error(error, action))?;
    let Some(document) = document else {
        return Err(pricing_basis_unapproved(basis.id));
    };
    if document.status != "active"
        || document.published_at.is_none()
        || document_version_of(&document) != basis.document_version
    {
        return Err(pricing_basis_unapproved(basis.id));
    }
    let recorded_gate = document
        .meta
        .get("gate")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok());
    if recorded_gate != Some(approval_id) {
        return Err(pricing_basis_unapproved(basis.id));
    }
    let record = store::approval::get_approval_tx(&mut *conn, tenant, approval_id)
        .await
        .map_err(|error| approval_error(error, action))?;
    let Some(record) = record else {
        return Err(pricing_basis_unapproved(basis.id));
    };
    let target = format!("document/{}", basis.document_id);
    let target_matches = record.meta.get("target").and_then(Value::as_str) == Some(target.as_str());
    if record.approval.gate != PRICING_BASIS_DOC_GATE
        || record.approval.status.as_str() != "approved"
        || !target_matches
    {
        return Err(pricing_basis_unapproved(basis.id));
    }
    let human: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM approval_decision
              WHERE tenant_id = $1 AND approval_id = $2 AND approver_id = $3
                AND decision = 'approve' AND decided_by_kind = 'human'
         )",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .bind(approved_by)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    if !human {
        return Err(pricing_basis_unapproved(basis.id));
    }
    Ok(())
}

/// The first human approver of a `documents.publish` gate.
async fn publish_approver_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    action: &str,
) -> Result<Option<Uuid>, ActionError> {
    let approver: Option<Uuid> = sqlx::query_scalar(
        "SELECT approver_id
           FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2
            AND decision = 'approve' AND decided_by_kind = 'human'
          ORDER BY created_at, id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(approver)
}

/// Store a Markdown governed document (row + `created` revision + document event).
async fn create_governed_document_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    title: String,
    body: String,
    mut meta: Value,
    action: &str,
) -> Result<store::document::DocumentRecord, ActionError> {
    let content_hash = sha256_hex(&body);
    if !meta.is_object() {
        meta = json!({});
    }
    if let Some(object) = meta.as_object_mut() {
        object.insert("content_type".to_owned(), json!("text/markdown"));
        object.insert("size_bytes".to_owned(), json!(body.len() as i64));
        object.insert("sha256".to_owned(), json!(content_hash));
    }
    let document_id = Uuid::now_v7();
    let document = store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &store::document::NewDocument {
            id: document_id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title,
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(content_hash),
            body: Some(body),
            external_ref: None,
            meta,
            publishable: false,
            category: None,
            unit: None,
            created_by: recorded_actor(ctx.actor_id),
            updated_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| document_error(error, action))?;
    store::document::write_document_revision_tx(
        &mut *tx,
        ctx.tenant,
        &document,
        "created",
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| document_error(error, action))?;
    emit_document_event(
        &mut *tx,
        ctx,
        DOCUMENT_CREATED,
        document_id,
        json!({"id": document_id, "version": document.version.get(), "text": true}),
    )
    .await?;
    Ok(document)
}

/// The result of dispatching one governed send through `email.send`.
struct SentEmail {
    email_send_id: Uuid,
    to: String,
    subject: String,
    provider_message_id: Option<String>,
}

/// Check the recipient against `email_suppression`, then dispatch the message through the
/// existing `email.send` action so sender configuration, alignment, transport and usage
/// metering stay that action's contract.
#[allow(clippy::too_many_arguments)]
async fn send_governed_email_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    kind: &str,
    entity_id: Uuid,
    entity_version: i64,
    document_id: Uuid,
    document_version: i64,
    approval_id: Uuid,
    to: &str,
    subject: &str,
    body: &str,
    sender_id: Option<Uuid>,
    action: &str,
) -> Result<SentEmail, ActionError> {
    let suppressed: Option<String> = sqlx::query_scalar(
        "SELECT reason FROM email_suppression WHERE tenant_id = $1 AND address = $2",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(to)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    if let Some(reason) = suppressed {
        return Err(ActionError::new(
            422,
            "recipient_suppressed",
            format!("{to} is on the tenant's suppression list ({reason}); message not sent"),
        ));
    }
    let Some(pool) = ctx.pool.as_ref() else {
        return Err(ActionError::new(
            503,
            "email_send_unavailable",
            "this action requires the action engine to dispatch email.send",
        ));
    };
    // Reserve the governed row before the external side effect: the row lock serialises a
    // concurrent update so the version checked here cannot move before `mark_*_sent_tx`, and a
    // version that already moved is refused with the existing 412 before anything is sent.
    let label = match kind {
        "sales_proposal" => "proposal",
        "sales_contract" => "contract",
        _ => return Err(ActionError::internal()),
    };
    let locked_version: Option<i64> = if kind == "sales_proposal" {
        sqlx::query_scalar(
            "SELECT version FROM sales_proposal
              WHERE tenant_id = $1 AND id = $2
              FOR UPDATE",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(entity_id)
        .fetch_optional(&mut *tx)
        .await
    } else {
        sqlx::query_scalar(
            "SELECT version FROM sales_contract
              WHERE tenant_id = $1 AND id = $2
              FOR UPDATE",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(entity_id)
        .fetch_optional(&mut *tx)
        .await
    }
    .map_err(|error| store_error(error, action))?;
    if locked_version != Some(entity_version) {
        return Err(ActionError::new(
            412,
            "stale",
            format!("the {label} moved; re-read it and retry"),
        ));
    }
    let authority = match (ctx.channel.as_ref(), ctx.surface.as_ref()) {
        (Some(channel), _) => Authority::Channel(channel.clone()),
        (None, Some(surface)) => Authority::Surface(surface.clone()),
        (None, None) if ctx.actor_kind == "user" => Authority::Role,
        (None, None) => Authority::Internal,
    };
    let request = InvokeRequest {
        credential_alias: None,
        action: "email.send".to_owned(),
        input: json!({
            "sender_id": sender_id,
            "to": to,
            "subject": subject,
            "body": body,
            "metadata": {
                "kind": kind,
                "entity_id": entity_id,
                "document_id": document_id,
                "document_version": document_version,
                "approval_id": approval_id,
            }
        }),
        precondition: None,
        // Deterministic per (governed entity, version): a retry after this outer transaction
        // rolls back replays the committed `email.send` outcome instead of sending a second
        // message; a subsequent send at the next row version is a fresh key.
        idempotency_key: Some(format!("{action}:{entity_id}:v{entity_version}")),
        approval_id: None,
        actor_id: ctx.actor_id,
        actor_kind: ctx.actor_kind.clone(),
        role: ctx.role,
        policy: ctx.policy.clone(),
        authority,
        request_id: Some(format!("{action}:{entity_id}:email.send")),
        trace_id: None,
        depth: ctx.depth.saturating_add(1),
        app_key: ctx.app_key.clone(),
        usage: None,
    };
    let build = ctx.build.clone();
    let sources = ctx.sources.clone();
    let outcome = crate::invoke::invoke_with_build(
        pool,
        crate::registry::registry(),
        ctx.tenant,
        request,
        build,
        sources,
    )
    .await?;
    if !(200..300).contains(&outcome.status) {
        return Err(ActionError::new(
            502,
            "email_send_failed",
            format!(
                "email.send answered {} for {kind} {entity_id}",
                outcome.status
            ),
        ));
    }
    let payload = match outcome.body.get("output") {
        Some(output) => output.clone(),
        None => outcome.body.clone(),
    };
    let email_send_id = payload
        .get("id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| {
            ActionError::new(
                502,
                "email_send_failed",
                "email.send returned no send row id",
            )
        })?;
    let provider_message_id = payload
        .get("provider_message_id")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let sent_to = payload
        .get("to")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| to.to_owned());
    let sent_subject = payload
        .get("subject")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| subject.to_owned());
    Ok(SentEmail {
        email_send_id,
        to: sent_to,
        subject: sent_subject,
        provider_message_id,
    })
}

// ── pricing.basis_* ───────────────────────────────────────────────────────────────────────

/// `pricing.basis_create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PricingBasisCreateIn {
    /// The approved governed document that carries the pricing basis.
    pub document_id: Uuid,
    /// The governed document version to pin; the current version when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_version: Option<i64>,
    /// The basis title; the governed document's title when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The ISO 4217 currency code; USD when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Free-form notes about the basis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// One approved pricing basis.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PricingBasisOut {
    /// Row id.
    pub id: Uuid,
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
    /// The person-approved `documents.publish` gate.
    pub approval_id: Option<Uuid>,
    /// The approving person.
    pub approved_by: Option<Uuid>,
    /// When the approval was recorded.
    pub approved_at: Option<DateTime<Utc>>,
    /// Free-form notes.
    pub notes: Option<String>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// `pricing.basis_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PricingBasisGetIn {
    /// The pricing basis id.
    pub basis_id: Uuid,
}

/// `pricing.basis_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PricingBasisListIn {
    /// Filter to bases pinned to one governed document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

fn pricing_basis_out(record: store::proposals::PricingBasisRecord) -> PricingBasisOut {
    PricingBasisOut {
        id: record.id,
        title: record.title,
        document_id: record.document_id,
        document_version: record.document_version,
        currency: record.currency,
        status: record.status,
        approval_id: record.approval_id,
        approved_by: record.approved_by,
        approved_at: record.approved_at,
        notes: record.notes,
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// Record an approved pricing basis from an approved, published governed document and version.
///
/// The document must be active and published in the caller's tenant, at the pinned version,
/// and carry an approved `documents.publish` gate for `document/<id>` with a human approval
/// decision (`document.meta.gate` names the gate). An unapproved or unpublished document is
/// refused `409 pricing_basis_unapproved` and writes nothing.
#[crate::action(
    name = "pricing.basis_create",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pricing_basis_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PricingBasisCreateIn,
) -> Result<HandlerOutput<PricingBasisOut>, ActionError> {
    let action = "pricing.basis_create";
    let document = store::document::get_document_tx(&mut *tx, ctx.tenant, input.document_id)
        .await
        .map_err(|error| document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such document"))?;
    if document.status != "active" || document.published_at.is_none() {
        return Err(ActionError::new(
            409,
            "pricing_basis_unapproved",
            format!(
                "document {} is not an active, published governed document; a person-approved \
                 documents.publish gate is required before a pricing basis can be recorded",
                input.document_id
            ),
        ));
    }
    let current_version = document_version_of(&document);
    let pinned_version = input.document_version.unwrap_or(current_version);
    if pinned_version != current_version {
        return Err(invalid(
            "document_version",
            "version_mismatch",
            format!("the governed document is at version {current_version}, not {pinned_version}"),
        ));
    }
    let approval_id = document
        .meta
        .get("gate")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| {
            ActionError::new(
                409,
                "pricing_basis_unapproved",
                format!(
                    "document {} records no documents.publish gate; an approved \
                     documents.publish gate is required",
                    input.document_id
                ),
            )
        })?;
    let record = store::approval::get_approval_tx(&mut *tx, ctx.tenant, approval_id)
        .await
        .map_err(|error| approval_error(error, action))?;
    let target = format!("document/{}", input.document_id);
    let approved = record.as_ref().is_some_and(|record| {
        record.approval.gate == PRICING_BASIS_DOC_GATE
            && record.approval.status.as_str() == "approved"
            && record.meta.get("target").and_then(Value::as_str) == Some(target.as_str())
    });
    if !approved {
        return Err(ActionError::new(
            409,
            "pricing_basis_unapproved",
            format!(
                "document {} does not carry an approved documents.publish gate for {target}",
                input.document_id
            ),
        ));
    }
    let approved_by = publish_approver_tx(&mut *tx, ctx.tenant, approval_id, action)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "pricing_basis_unapproved",
                format!(
                    "the documents.publish gate {approval_id} for document {} carries no human \
                     approval decision",
                    input.document_id
                ),
            )
        })?;
    let title = match input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => value.to_owned(),
        None => document.title.trim().to_owned(),
    };
    let title = require_non_blank("title", &title)?;
    let currency = match input.currency.as_deref() {
        Some(raw) => normalize_currency(raw)?,
        None => "USD".to_owned(),
    };
    let inserted = store::proposals::insert_pricing_basis_tx(
        &mut *tx,
        ctx.tenant,
        &store::proposals::NewPricingBasis {
            title,
            document_id: input.document_id,
            document_version: pinned_version,
            currency,
            status: "approved".to_owned(),
            approval_id: Some(approval_id),
            approved_by: Some(approved_by),
            approved_at: Some(Utc::now()),
            notes: optional_trimmed(input.notes),
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| proposals_error(error, action))?;
    Ok(HandlerOutput::created(pricing_basis_out(inserted)))
}

/// Read one pricing basis.
#[crate::action(
    name = "pricing.basis_get",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pricing_basis_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PricingBasisGetIn,
) -> Result<HandlerOutput<PricingBasisOut>, ActionError> {
    let action = "pricing.basis_get";
    let record = store::proposals::get_pricing_basis_tx(&mut *tx, ctx.tenant, input.basis_id)
        .await
        .map_err(|error| proposals_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such pricing basis"))?;
    Ok(HandlerOutput::ok(pricing_basis_out(record)))
}

/// One page of pricing bases, newest first.
#[crate::action(
    name = "pricing.basis_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pricing_basis_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PricingBasisListIn,
) -> Result<Page<PricingBasisOut>, ActionError> {
    let action = "pricing.basis_list";
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = decode_cursor(input.page.cursor.as_deref())?;
    let mut rows = store::proposals::list_pricing_bases_tx(
        &mut *tx,
        ctx.tenant,
        input.document_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| proposals_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(pricing_basis_out).collect(),
        next_cursor,
    })
}

// ── proposal.* ────────────────────────────────────────────────────────────────────────────

/// One priced line as `proposal.create` accepts it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalLineIn {
    /// What the priced line covers.
    pub description: String,
    /// Quantity; at least 1.
    pub quantity: i32,
    /// Unit price in minor units (cents); zero or greater.
    pub unit_amount_cents: i64,
    /// The approved pricing basis the line references.
    pub pricing_basis_id: Uuid,
    /// The pricing-basis governed document version to pin; the basis's pinned version when
    /// absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis_version: Option<i64>,
}

/// `proposal.create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalCreateIn {
    /// The proposal title.
    pub title: String,
    /// The Markdown body stored as the governed proposal document.
    pub body: String,
    /// The opportunity the proposal belongs to, when linked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opportunity_id: Option<Uuid>,
    /// The ISO 4217 currency code; USD when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Strategy claims the proposal cites; each must be person-approved.
    #[serde(default)]
    pub claim_ids: Vec<Uuid>,
    /// Priced lines; each references an approved pricing basis and its version.
    #[serde(default)]
    pub lines: Vec<ProposalLineIn>,
}

/// One priced line of a proposal.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalLineOut {
    /// Row id.
    pub id: Uuid,
    /// The approved pricing basis referenced.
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
}

/// One cited strategy claim of a proposal.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalClaimOut {
    /// The cited strategy claim.
    pub claim_id: Uuid,
    /// The 1-based position among the proposal's claims.
    pub position: i16,
    /// The claim text, when visible in the tenant.
    pub text: Option<String>,
}

/// A sales proposal with its cited claims, priced lines and approval state.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalOut {
    /// Row id.
    pub id: Uuid,
    /// Proposal title.
    pub title: String,
    /// The governed proposal document.
    pub document_id: Uuid,
    /// The governed document version pinned.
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
    /// The approval row's derived status, when submitted.
    pub approval_status: Option<String>,
    /// Whether a distinct human approved the current governed document.
    pub approved: bool,
    /// When the proposal was sent.
    pub sent_at: Option<DateTime<Utc>>,
    /// The normalised recipient address, when sent.
    pub sent_to: Option<String>,
    /// The `email_send` row of the last send, when sent.
    pub email_send_id: Option<Uuid>,
    /// The cited strategy claims, in position order.
    pub claims: Vec<ProposalClaimOut>,
    /// The priced lines, in position order.
    pub lines: Vec<ProposalLineOut>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// `proposal.get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalGetIn {
    /// The proposal id.
    pub proposal_id: Uuid,
}

/// `proposal.list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalListIn {
    /// Filter to proposals linked to one opportunity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opportunity_id: Option<Uuid>,
    /// Filter by proposal status (`draft` or `pending_approval`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `proposal.submit` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalSubmitIn {
    /// The proposal id.
    pub proposal_id: Uuid,
    /// Evidence recorded with the approval gate.
    #[serde(default)]
    pub evidence: Value,
}

/// A submitted proposal gate.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalSubmitOut {
    /// The proposal id.
    pub proposal_id: Uuid,
    /// The governed proposal document.
    pub document_id: Uuid,
    /// The governed document version pinned.
    pub document_version: i64,
    /// The opened approval gate.
    pub approval_id: Uuid,
    /// The gate's status on submission.
    pub approval_status: String,
    /// The gate name (`proposal.approve`).
    pub gate: String,
    /// The gate target (`proposal/<id>`).
    pub target: String,
    /// Evidence recorded with the gate.
    pub evidence: Value,
}

/// `proposal.send` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalSendIn {
    /// The proposal id.
    pub proposal_id: Uuid,
    /// The recipient email address.
    pub to: String,
    /// The subject line; `Proposal: <title>` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// The plain-text body; the governed document body when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// The sender configuration to use; the tenant's active sender when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<Uuid>,
}

/// The result of sending a proposal through `email.send`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProposalSendOut {
    /// The proposal id.
    pub proposal_id: Uuid,
    /// The `email_send` row written by `email.send`.
    pub email_send_id: Uuid,
    /// The normalised recipient.
    pub to: String,
    /// The subject sent.
    pub subject: String,
    /// The approved approval gate.
    pub approval_id: Uuid,
    /// The governed proposal document.
    pub document_id: Uuid,
    /// The governed document version.
    pub document_version: i64,
    /// When the send was recorded on the proposal.
    pub sent_at: DateTime<Utc>,
    /// The provider message id, when Microsoft Graph returned one.
    pub provider_message_id: Option<String>,
}

async fn proposal_out_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    record: store::proposals::ProposalRecord,
    action: &str,
) -> Result<ProposalOut, ActionError> {
    let line_rows = store::proposals::list_proposal_lines_tx(&mut *conn, tenant, record.id)
        .await
        .map_err(|error| proposals_error(error, action))?;
    let claim_rows = store::proposals::list_proposal_claims_tx(&mut *conn, tenant, record.id)
        .await
        .map_err(|error| proposals_error(error, action))?;
    let view = approval_view_tx(&mut *conn, tenant, record.approval_id, action).await?;
    Ok(ProposalOut {
        id: record.id,
        title: record.title,
        document_id: record.document_id,
        document_version: record.document_version,
        opportunity_id: record.opportunity_id,
        currency: record.currency,
        total_cents: record.total_cents,
        status: record.status,
        approval_id: record.approval_id,
        approval_status: view.status,
        approved: view.approved,
        sent_at: record.sent_at,
        sent_to: record.sent_to,
        email_send_id: record.email_send_id,
        claims: claim_rows
            .into_iter()
            .map(|row| ProposalClaimOut {
                claim_id: row.claim_id,
                position: row.position,
                text: row.text,
            })
            .collect(),
        lines: line_rows
            .into_iter()
            .map(|row| ProposalLineOut {
                id: row.id,
                pricing_basis_id: row.pricing_basis_id,
                basis_document_id: row.basis_document_id,
                basis_document_version: row.basis_document_version,
                description: row.description,
                quantity: row.quantity,
                unit_amount_cents: row.unit_amount_cents,
                line_total_cents: row.line_total_cents,
            })
            .collect(),
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    })
}

/// Create a sales proposal and its governed document.
///
/// Every cited strategy claim must satisfy the same person-approved contract as
/// `strategy.claim_use` (`409 claim_unapproved` otherwise) and every priced line must
/// reference an approved pricing basis at its pinned governed document version
/// (`409 pricing_basis_unapproved` / `409 pricing_basis_version_mismatch` otherwise). A
/// refusal writes no proposal, document or line row.
#[crate::action(
    name = "proposal.create",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proposal_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProposalCreateIn,
) -> Result<HandlerOutput<ProposalOut>, ActionError> {
    let action = "proposal.create";
    let title = require_non_blank("title", &input.title)?;
    validate_body(&input.body)?;
    let currency = match input.currency.as_deref() {
        Some(raw) => normalize_currency(raw)?,
        None => "USD".to_owned(),
    };
    if let Some(opportunity_id) = input.opportunity_id
        && store::sales_pipeline::get_opportunity_tx(&mut *tx, ctx.tenant, opportunity_id)
            .await
            .map_err(|error| store_error(error, action))?
            .is_none()
    {
        return Err(ActionError::resource_not_found("such opportunity"));
    }
    let mut seen_claims = HashSet::new();
    for claim_id in &input.claim_ids {
        if !seen_claims.insert(*claim_id) {
            return Err(invalid(
                "claim_ids",
                "invalid_value",
                "claim_ids must not repeat",
            ));
        }
        require_approved_claim_tx(&mut *tx, ctx.tenant, *claim_id, action).await?;
    }
    struct ResolvedLine {
        pricing_basis_id: Uuid,
        basis_document_id: Uuid,
        basis_document_version: i64,
        description: String,
        quantity: i32,
        unit_amount_cents: i64,
        line_total_cents: i64,
    }
    let mut resolved = Vec::with_capacity(input.lines.len());
    let mut total_cents: i64 = 0;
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
        if line.unit_amount_cents < 0 {
            return Err(invalid(
                &format!("lines[{index}].unit_amount_cents"),
                "invalid_value",
                "unit_amount_cents must be zero or greater",
            ));
        }
        let line_total_cents = i64::from(line.quantity)
            .checked_mul(line.unit_amount_cents)
            .ok_or_else(|| {
                invalid(
                    &format!("lines[{index}]"),
                    "invalid_value",
                    "the line total overflows",
                )
            })?;
        total_cents = total_cents
            .checked_add(line_total_cents)
            .ok_or_else(|| invalid("lines", "invalid_value", "the proposal total overflows"))?;
        let basis =
            store::proposals::get_pricing_basis_tx(&mut *tx, ctx.tenant, line.pricing_basis_id)
                .await
                .map_err(|error| proposals_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("such pricing basis"))?;
        if let Some(basis_version) = line.basis_version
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
        resolved.push(ResolvedLine {
            pricing_basis_id: basis.id,
            basis_document_id: basis.document_id,
            basis_document_version: basis.document_version,
            description,
            quantity: line.quantity,
            unit_amount_cents: line.unit_amount_cents,
            line_total_cents,
        });
    }
    let proposal_id = Uuid::now_v7();
    let meta = json!({
        "kind": "sales_proposal",
        "proposal_id": proposal_id,
        "opportunity_id": input.opportunity_id,
        "currency": currency.clone(),
        "claim_ids": input.claim_ids.iter().map(|id| id.to_string()).collect::<Vec<_>>(),
        "line_count": resolved.len() as i64,
        "total_cents": total_cents,
    });
    let document =
        create_governed_document_tx(&mut *tx, &ctx, title.clone(), input.body, meta, action)
            .await?;
    let document_version = document_version_of(&document);
    let proposal = store::proposals::insert_proposal_tx(
        &mut *tx,
        ctx.tenant,
        &store::proposals::NewProposal {
            id: proposal_id,
            title,
            document_id: document.id,
            document_version,
            opportunity_id: input.opportunity_id,
            currency,
            total_cents,
            status: "draft".to_owned(),
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| proposals_error(error, action))?;
    for (index, claim_id) in input.claim_ids.iter().enumerate() {
        let position = i16::try_from(index + 1)
            .map_err(|_| invalid("claim_ids", "too_many", "too many cited claims"))?;
        store::proposals::insert_proposal_claim_tx(
            &mut *tx,
            ctx.tenant,
            proposal.id,
            *claim_id,
            position,
        )
        .await
        .map_err(|error| proposals_error(error, action))?;
    }
    for (index, line) in resolved.into_iter().enumerate() {
        let position = i16::try_from(index + 1)
            .map_err(|_| invalid("lines", "too_many", "too many priced lines"))?;
        let _ = store::proposals::insert_proposal_line_tx(
            &mut *tx,
            ctx.tenant,
            &store::proposals::NewProposalLine {
                proposal_id: proposal.id,
                position,
                pricing_basis_id: line.pricing_basis_id,
                basis_document_id: line.basis_document_id,
                basis_document_version: line.basis_document_version,
                description: line.description,
                quantity: line.quantity,
                unit_amount_cents: line.unit_amount_cents,
                line_total_cents: line.line_total_cents,
            },
        )
        .await
        .map_err(|error| proposals_error(error, action))?;
    }
    Ok(HandlerOutput::created(
        proposal_out_tx(&mut *tx, ctx.tenant, proposal, action).await?,
    ))
}

/// Read one sales proposal with its cited claims, priced lines and approval state.
#[crate::action(
    name = "proposal.get",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proposal_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProposalGetIn,
) -> Result<HandlerOutput<ProposalOut>, ActionError> {
    let action = "proposal.get";
    let record = store::proposals::get_proposal_tx(&mut *tx, ctx.tenant, input.proposal_id)
        .await
        .map_err(|error| proposals_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such proposal"))?;
    Ok(HandlerOutput::ok(
        proposal_out_tx(&mut *tx, ctx.tenant, record, action).await?,
    ))
}

/// One page of sales proposals, newest first.
#[crate::action(
    name = "proposal.list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proposal_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProposalListIn,
) -> Result<Page<ProposalOut>, ActionError> {
    let action = "proposal.list";
    let status = optional_trimmed(input.status);
    if let Some(status) = status.as_deref()
        && !matches!(status, "draft" | "pending_approval")
    {
        return Err(invalid(
            "status",
            "invalid_value",
            "status must be draft or pending_approval",
        ));
    }
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = decode_cursor(input.page.cursor.as_deref())?;
    let mut rows = store::proposals::list_proposals_tx(
        &mut *tx,
        ctx.tenant,
        input.opportunity_id,
        status.as_deref(),
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| proposals_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(proposal_out_tx(&mut *tx, ctx.tenant, row, action).await?);
    }
    Ok(Page { items, next_cursor })
}

/// Submit a sales proposal for person approval.
///
/// Re-checks that every cited strategy claim is still person-approved and every priced line's
/// pricing basis still holds, then opens one `proposal.approve` gate for `proposal/<id>` through
/// the approval store. The requester cannot decide the gate (`approvals.decide` refuses the
/// requester) and a machine decision is refused (human-only default).
#[crate::action(
    name = "proposal.submit",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proposal_submit(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProposalSubmitIn,
) -> Result<HandlerOutput<ProposalSubmitOut>, ActionError> {
    let action = "proposal.submit";
    let evidence = object_or_empty("evidence", input.evidence)?;
    let proposal = store::proposals::get_proposal_tx(&mut *tx, ctx.tenant, input.proposal_id)
        .await
        .map_err(|error| proposals_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such proposal"))?;
    if proposal.approval_id.is_some() || proposal.status != "draft" {
        return Err(ActionError::new(
            409,
            "proposal_already_submitted",
            format!(
                "the proposal already carries a gate or is {}; a new submission needs a new \
                 draft proposal",
                proposal.status
            ),
        ));
    }
    let document = store::document::get_document_tx(&mut *tx, ctx.tenant, proposal.document_id)
        .await
        .map_err(|error| document_error(error, action))?
        .ok_or_else(|| proposal_document_stale(proposal.id))?;
    if document.status != "active" || document_version_of(&document) != proposal.document_version {
        return Err(proposal_document_stale(proposal.id));
    }
    let claims = store::proposals::list_proposal_claims_tx(&mut *tx, ctx.tenant, proposal.id)
        .await
        .map_err(|error| proposals_error(error, action))?;
    for claim in claims {
        require_approved_claim_tx(&mut *tx, ctx.tenant, claim.claim_id, action).await?;
    }
    let lines = store::proposals::list_proposal_lines_tx(&mut *tx, ctx.tenant, proposal.id)
        .await
        .map_err(|error| proposals_error(error, action))?;
    for line in lines {
        let basis =
            store::proposals::get_pricing_basis_tx(&mut *tx, ctx.tenant, line.pricing_basis_id)
                .await
                .map_err(|error| proposals_error(error, action))?
                .ok_or_else(|| pricing_basis_unapproved(line.pricing_basis_id))?;
        if basis.document_id != line.basis_document_id
            || basis.document_version != line.basis_document_version
        {
            return Err(pricing_basis_unapproved(line.pricing_basis_id));
        }
        require_approved_pricing_basis_tx(&mut *tx, ctx.tenant, &basis, action).await?;
    }
    let target = format!("{PROPOSAL_TARGET_PREFIX}{}", proposal.id);
    let approval = store::approval::insert_approval_tx(
        &mut *tx,
        ctx.tenant,
        &store::approval::NewApproval {
            run_id: None,
            card_id: None,
            project_id: None,
            eval_id: None,
            gate: PROPOSAL_APPROVE_GATE.to_owned(),
            kind: "gate".to_owned(),
            required_decisions: 1,
            requested_by: recorded_actor(ctx.actor_id),
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({
                "target": target,
                "description": format!(
                    "Approve the sales proposal {} ({})",
                    proposal.id, proposal.title
                ),
                "proposal_id": proposal.id,
                "document_id": proposal.document_id,
                "document_version": proposal.document_version,
                "evidence": evidence.clone(),
            }),
        },
    )
    .await
    .map_err(|error| approval_error(error, action))?;
    let updated = store::proposals::update_proposal_submitted_tx(
        &mut *tx,
        ctx.tenant,
        proposal.id,
        proposal.version,
        approval.id,
    )
    .await
    .map_err(|error| proposals_error(error, action))?
    .ok_or_else(|| ActionError::new(412, "stale", "the proposal moved; re-read it and retry"))?;
    Ok(HandlerOutput::created(ProposalSubmitOut {
        proposal_id: updated.id,
        document_id: updated.document_id,
        document_version: updated.document_version,
        approval_id: approval.id,
        approval_status: approval.status.as_str().to_owned(),
        gate: PROPOSAL_APPROVE_GATE.to_owned(),
        target,
        evidence,
    }))
}

/// Send an approved sales proposal through the governed `email.send` action.
///
/// The proposal must carry a human-approved `proposal.approve` gate for its current governed
/// document (`409 proposal_not_approved` otherwise). The recipient is normalised and checked
/// against `email_suppression` before `email.send` is dispatched: a suppressed address is
/// refused `422 recipient_suppressed` with no send row written.
#[crate::action(
    name = "proposal.send",
    version = 1,
    kind = "internal",
    scopes = ["documents:write", "messages:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "send",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proposal_send(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProposalSendIn,
) -> Result<HandlerOutput<ProposalSendOut>, ActionError> {
    let action = "proposal.send";
    let proposal = store::proposals::get_proposal_tx(&mut *tx, ctx.tenant, input.proposal_id)
        .await
        .map_err(|error| proposals_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such proposal"))?;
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
    let to = normalize_recipient(&input.to)?;
    let subject = match input
        .subject
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => value.to_owned(),
        None => format!("Proposal: {}", proposal.title),
    };
    let body = match input
        .body
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => value.to_owned(),
        None => document.body.clone().unwrap_or_default(),
    };
    if body.trim().is_empty() {
        return Err(invalid(
            "body",
            "required",
            "the proposal document has no body to send",
        ));
    }
    let sent = send_governed_email_tx(
        &mut *tx,
        &ctx,
        "sales_proposal",
        proposal.id,
        proposal.version,
        proposal.document_id,
        proposal.document_version,
        approval_id,
        &to,
        &subject,
        &body,
        input.sender_id,
        action,
    )
    .await?;
    let updated = store::proposals::mark_proposal_sent_tx(
        &mut *tx,
        ctx.tenant,
        proposal.id,
        proposal.version,
        &sent.to,
        sent.email_send_id,
    )
    .await
    .map_err(|error| proposals_error(error, action))?
    .ok_or_else(|| ActionError::new(412, "stale", "the proposal moved; re-read it and retry"))?;
    Ok(HandlerOutput::created(ProposalSendOut {
        proposal_id: proposal.id,
        email_send_id: sent.email_send_id,
        to: sent.to,
        subject: sent.subject,
        approval_id,
        document_id: proposal.document_id,
        document_version: proposal.document_version,
        sent_at: updated.sent_at.unwrap_or(updated.updated_at),
        provider_message_id: sent.provider_message_id,
    }))
}

// ── contract.* ────────────────────────────────────────────────────────────────────────────

/// `contract.create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractCreateIn {
    /// The contract title.
    pub title: String,
    /// The Markdown body stored as the governed contract document.
    pub body: String,
    /// The proposal the contract follows, when linked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal_id: Option<Uuid>,
    /// The opportunity the contract belongs to, when linked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opportunity_id: Option<Uuid>,
    /// The ISO 4217 currency code; USD when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The contract value in minor units (cents); zero or greater.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_cents: Option<i64>,
}

/// A sales contract with its approval state and send linkage.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractOut {
    /// Row id.
    pub id: Uuid,
    /// Contract title.
    pub title: String,
    /// The governed contract document.
    pub document_id: Uuid,
    /// The governed document version pinned.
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
    /// The approval row's derived status, when submitted.
    pub approval_status: Option<String>,
    /// Whether a distinct human approved the current governed document.
    pub approved: bool,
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
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// `contract.get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractGetIn {
    /// The contract id.
    pub contract_id: Uuid,
}

/// `contract.list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractListIn {
    /// Filter to contracts linked to one proposal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal_id: Option<Uuid>,
    /// Filter to contracts linked to one opportunity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opportunity_id: Option<Uuid>,
    /// Filter by contract status (`draft` or `pending_approval`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `contract.submit` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractSubmitIn {
    /// The contract id.
    pub contract_id: Uuid,
    /// Evidence recorded with the approval gate.
    #[serde(default)]
    pub evidence: Value,
}

/// A submitted contract gate.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractSubmitOut {
    /// The contract id.
    pub contract_id: Uuid,
    /// The linked proposal, when one is named.
    pub proposal_id: Option<Uuid>,
    /// The governed contract document.
    pub document_id: Uuid,
    /// The governed document version pinned.
    pub document_version: i64,
    /// The opened approval gate.
    pub approval_id: Uuid,
    /// The gate's status on submission.
    pub approval_status: String,
    /// The gate name (`contract.approve`).
    pub gate: String,
    /// The gate target (`contract/<id>`).
    pub target: String,
    /// Evidence recorded with the gate.
    pub evidence: Value,
    /// Pinned false: no electronic signature is claimed.
    pub e_signature_claimed: bool,
}

/// `contract.send` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractSendIn {
    /// The contract id.
    pub contract_id: Uuid,
    /// The recipient email address.
    pub to: String,
    /// The subject line; `Contract: <title>` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// The plain-text body; the governed document body when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// The sender configuration to use; the tenant's active sender when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<Uuid>,
}

/// The result of sending a contract through `email.send`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractSendOut {
    /// The contract id.
    pub contract_id: Uuid,
    /// The `email_send` row written by `email.send`.
    pub email_send_id: Uuid,
    /// The normalised recipient.
    pub to: String,
    /// The subject sent.
    pub subject: String,
    /// The approved approval gate.
    pub approval_id: Uuid,
    /// The governed contract document.
    pub document_id: Uuid,
    /// The governed document version.
    pub document_version: i64,
    /// When the send was recorded on the contract.
    pub sent_at: DateTime<Utc>,
    /// The provider message id, when Microsoft Graph returned one.
    pub provider_message_id: Option<String>,
    /// Pinned false: no electronic signature is claimed.
    pub e_signature_claimed: bool,
}

async fn contract_out_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    record: store::proposals::ContractRecord,
    action: &str,
) -> Result<ContractOut, ActionError> {
    let view = approval_view_tx(&mut *conn, tenant, record.approval_id, action).await?;
    Ok(ContractOut {
        id: record.id,
        title: record.title,
        document_id: record.document_id,
        document_version: record.document_version,
        proposal_id: record.proposal_id,
        opportunity_id: record.opportunity_id,
        currency: record.currency,
        amount_cents: record.amount_cents,
        status: record.status,
        approval_id: record.approval_id,
        approval_status: view.status,
        approved: view.approved,
        e_signature_claimed: record.e_signature_claimed,
        sent_at: record.sent_at,
        sent_to: record.sent_to,
        email_send_id: record.email_send_id,
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    })
}

/// Create a sales contract and its governed document. No electronic signature is claimed:
/// `e_signature_claimed` is pinned false on every row.
#[crate::action(
    name = "contract.create",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contract_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractCreateIn,
) -> Result<HandlerOutput<ContractOut>, ActionError> {
    let action = "contract.create";
    let title = require_non_blank("title", &input.title)?;
    validate_body(&input.body)?;
    let currency = match input.currency.as_deref() {
        Some(raw) => normalize_currency(raw)?,
        None => "USD".to_owned(),
    };
    let amount_cents = input.amount_cents.unwrap_or(0);
    if amount_cents < 0 {
        return Err(invalid(
            "amount_cents",
            "invalid_value",
            "amount_cents must be zero or greater",
        ));
    }
    if let Some(proposal_id) = input.proposal_id
        && store::proposals::get_proposal_tx(&mut *tx, ctx.tenant, proposal_id)
            .await
            .map_err(|error| proposals_error(error, action))?
            .is_none()
    {
        return Err(ActionError::resource_not_found("such proposal"));
    }
    if let Some(opportunity_id) = input.opportunity_id
        && store::sales_pipeline::get_opportunity_tx(&mut *tx, ctx.tenant, opportunity_id)
            .await
            .map_err(|error| store_error(error, action))?
            .is_none()
    {
        return Err(ActionError::resource_not_found("such opportunity"));
    }
    let contract_id = Uuid::now_v7();
    let meta = json!({
        "kind": "sales_contract",
        "contract_id": contract_id,
        "proposal_id": input.proposal_id,
        "opportunity_id": input.opportunity_id,
        "currency": currency.clone(),
        "amount_cents": amount_cents,
        "e_signature_claimed": false,
    });
    let document =
        create_governed_document_tx(&mut *tx, &ctx, title.clone(), input.body, meta, action)
            .await?;
    let document_version = document_version_of(&document);
    let contract = store::proposals::insert_contract_tx(
        &mut *tx,
        ctx.tenant,
        &store::proposals::NewContract {
            id: contract_id,
            title,
            document_id: document.id,
            document_version,
            proposal_id: input.proposal_id,
            opportunity_id: input.opportunity_id,
            currency,
            amount_cents,
            status: "draft".to_owned(),
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| proposals_error(error, action))?;
    Ok(HandlerOutput::created(
        contract_out_tx(&mut *tx, ctx.tenant, contract, action).await?,
    ))
}

/// Read one sales contract with its derived approval state.
#[crate::action(
    name = "contract.get",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contract_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractGetIn,
) -> Result<HandlerOutput<ContractOut>, ActionError> {
    let action = "contract.get";
    let record = store::proposals::get_contract_tx(&mut *tx, ctx.tenant, input.contract_id)
        .await
        .map_err(|error| proposals_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such contract"))?;
    Ok(HandlerOutput::ok(
        contract_out_tx(&mut *tx, ctx.tenant, record, action).await?,
    ))
}

/// One page of sales contracts, newest first.
#[crate::action(
    name = "contract.list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contract_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractListIn,
) -> Result<Page<ContractOut>, ActionError> {
    let action = "contract.list";
    let status = optional_trimmed(input.status);
    if let Some(status) = status.as_deref()
        && !matches!(status, "draft" | "pending_approval")
    {
        return Err(invalid(
            "status",
            "invalid_value",
            "status must be draft or pending_approval",
        ));
    }
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = decode_cursor(input.page.cursor.as_deref())?;
    let mut rows = store::proposals::list_contracts_tx(
        &mut *tx,
        ctx.tenant,
        input.proposal_id,
        input.opportunity_id,
        status.as_deref(),
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| proposals_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(contract_out_tx(&mut *tx, ctx.tenant, row, action).await?);
    }
    Ok(Page { items, next_cursor })
}

/// Submit a sales contract for person approval through `approvals.*`.
///
/// Opens one `contract.approve` gate for `contract/<id>` through the approval store; the gate
/// is decided through `approvals.decide` by a distinct human (the store refuses the requester
/// and refuses a machine decision on the human-only default). No electronic signature is
/// claimed: `e_signature_claimed` stays false.
#[crate::action(
    name = "contract.submit",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contract_submit(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractSubmitIn,
) -> Result<HandlerOutput<ContractSubmitOut>, ActionError> {
    let action = "contract.submit";
    let evidence = object_or_empty("evidence", input.evidence)?;
    let contract = store::proposals::get_contract_tx(&mut *tx, ctx.tenant, input.contract_id)
        .await
        .map_err(|error| proposals_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such contract"))?;
    if contract.approval_id.is_some() || contract.status != "draft" {
        return Err(ActionError::new(
            409,
            "contract_already_submitted",
            format!(
                "the contract already carries a gate or is {}; a new submission needs a new \
                 draft contract",
                contract.status
            ),
        ));
    }
    let document = store::document::get_document_tx(&mut *tx, ctx.tenant, contract.document_id)
        .await
        .map_err(|error| document_error(error, action))?
        .ok_or_else(|| contract_document_stale(contract.id))?;
    if document.status != "active" || document_version_of(&document) != contract.document_version {
        return Err(contract_document_stale(contract.id));
    }
    let target = format!("{CONTRACT_TARGET_PREFIX}{}", contract.id);
    let approval = store::approval::insert_approval_tx(
        &mut *tx,
        ctx.tenant,
        &store::approval::NewApproval {
            run_id: None,
            card_id: None,
            project_id: None,
            eval_id: None,
            gate: CONTRACT_APPROVE_GATE.to_owned(),
            kind: "gate".to_owned(),
            required_decisions: 1,
            requested_by: recorded_actor(ctx.actor_id),
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({
                "target": target,
                "description": format!(
                    "Approve the sales contract {} ({})",
                    contract.id, contract.title
                ),
                "contract_id": contract.id,
                "proposal_id": contract.proposal_id,
                "document_id": contract.document_id,
                "document_version": contract.document_version,
                "e_signature_claimed": false,
                "evidence": evidence.clone(),
            }),
        },
    )
    .await
    .map_err(|error| approval_error(error, action))?;
    let updated = store::proposals::update_contract_submitted_tx(
        &mut *tx,
        ctx.tenant,
        contract.id,
        contract.version,
        approval.id,
    )
    .await
    .map_err(|error| proposals_error(error, action))?
    .ok_or_else(|| ActionError::new(412, "stale", "the contract moved; re-read it and retry"))?;
    Ok(HandlerOutput::created(ContractSubmitOut {
        contract_id: updated.id,
        proposal_id: updated.proposal_id,
        document_id: updated.document_id,
        document_version: updated.document_version,
        approval_id: approval.id,
        approval_status: approval.status.as_str().to_owned(),
        gate: CONTRACT_APPROVE_GATE.to_owned(),
        target,
        evidence,
        e_signature_claimed: updated.e_signature_claimed,
    }))
}

/// Send an approved sales contract through the governed `email.send` action.
///
/// The contract must carry a human-approved `contract.approve` gate for its current governed
/// document (`409 contract_not_approved` otherwise); the recipient is checked against
/// `email_suppression` first (`422 recipient_suppressed`). No electronic signature is claimed.
#[crate::action(
    name = "contract.send",
    version = 1,
    kind = "internal",
    scopes = ["documents:write", "messages:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "send",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contract_send(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractSendIn,
) -> Result<HandlerOutput<ContractSendOut>, ActionError> {
    let action = "contract.send";
    let contract = store::proposals::get_contract_tx(&mut *tx, ctx.tenant, input.contract_id)
        .await
        .map_err(|error| proposals_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such contract"))?;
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
    let to = normalize_recipient(&input.to)?;
    let subject = match input
        .subject
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => value.to_owned(),
        None => format!("Contract: {}", contract.title),
    };
    let body = match input
        .body
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => value.to_owned(),
        None => document.body.clone().unwrap_or_default(),
    };
    if body.trim().is_empty() {
        return Err(invalid(
            "body",
            "required",
            "the contract document has no body to send",
        ));
    }
    let sent = send_governed_email_tx(
        &mut *tx,
        &ctx,
        "sales_contract",
        contract.id,
        contract.version,
        contract.document_id,
        contract.document_version,
        approval_id,
        &to,
        &subject,
        &body,
        input.sender_id,
        action,
    )
    .await?;
    let updated = store::proposals::mark_contract_sent_tx(
        &mut *tx,
        ctx.tenant,
        contract.id,
        contract.version,
        &sent.to,
        sent.email_send_id,
    )
    .await
    .map_err(|error| proposals_error(error, action))?
    .ok_or_else(|| ActionError::new(412, "stale", "the contract moved; re-read it and retry"))?;
    Ok(HandlerOutput::created(ContractSendOut {
        contract_id: contract.id,
        email_send_id: sent.email_send_id,
        to: sent.to,
        subject: sent.subject,
        approval_id,
        document_id: contract.document_id,
        document_version: contract.document_version,
        sent_at: updated.sent_at.unwrap_or(updated.updated_at),
        provider_message_id: sent.provider_message_id,
        e_signature_claimed: updated.e_signature_claimed,
    }))
}
