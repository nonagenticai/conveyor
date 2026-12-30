#![forbid(unsafe_code)]
//! CONTENT WP4 — shared plumbing for the channel adapters, delivery lane, newsletter gate and
//! video-input hand-off (conveyor#2944).
//!
//! The helpers here keep the WP4 modules consistent with the WP1 content core: typed 422 field
//! errors, tenant-scoped document reads (body bytes or object bytes through the document store),
//! the repository credential seam and outbox event emission.

use chrono::Utc;
use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::document::DocumentRecord;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::github::{GitHub, RepoRef};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;

/// A typed 422 input error with one field error.
pub fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// A typed 422 refusal carrying both the stable code and one field error.
pub fn unprocessable(field: &str, code: &'static str, detail: impl Into<String>) -> ActionError {
    let detail = detail.into();
    ActionError::new(422, code, detail.clone()).with_errors(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail,
    }])
}

/// A 409 refusal with a stable code.
pub fn conflict(code: &'static str, detail: impl Into<String>) -> ActionError {
    ActionError::new(409, code, detail)
}

/// The recorded actor: a nil UUID (service actor) writes no `created_by`/`updated_by`.
pub fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

/// A document version as the wire i64.
pub fn version_i64(version: conveyor_domain::Version) -> i64 {
    i64::try_from(version.get()).unwrap_or(i64::MAX)
}

/// A trimmed, non-empty string or a typed 422 `required`.
pub fn clean_required(field: &str, value: &str) -> Result<String, ActionError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid(field, "required", "must not be empty"));
    }
    Ok(trimmed.to_owned())
}

/// Lowercase hex sha256.
pub fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Whether `value` is a lowercase 64-hex SHA-256 digest.
pub fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .chars()
            .all(|ch| ch.is_ascii_digit() || ('a'..='f').contains(&ch))
}

/// Canonical content SHA-256 (the same canonical JSON projection the content core uses).
pub fn content_hash(value: &Value) -> String {
    conveyor_domain::compare::content_hash(value)
}

/// The tenant slug for a tenant id.
pub async fn tenant_slug_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<String, ActionError> {
    store::tenants::slug_by_id_tx(&mut *conn, tenant.as_uuid())
        .await
        .map_err(|error| {
            tracing::error!(%error, "content: read the tenant slug");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)
}

/// One document by id, mapped through the document store.
pub async fn load_document_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    action: &str,
) -> Result<DocumentRecord, ActionError> {
    store::document::get_document_tx(&mut *conn, tenant, id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such document"))
}

/// One active document by id, or a typed 422 naming the field.
pub async fn load_active_document_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    field: &str,
    action: &str,
) -> Result<DocumentRecord, ActionError> {
    let record = load_document_tx(&mut *conn, tenant, id, action).await?;
    if record.status != "active" {
        return Err(invalid(
            field,
            "not_active",
            format!("document {id} is not an active document in this tenant"),
        ));
    }
    Ok(record)
}

/// A document's raw bytes: the markdown body when stored textually, else the stored object bytes.
pub async fn document_bytes_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    action: &str,
) -> Result<(DocumentRecord, Vec<u8>), ActionError> {
    let record = load_document_tx(&mut *conn, tenant, id, action).await?;
    if record.status != "active" {
        return Err(invalid(
            "document_id",
            "not_active",
            format!("document {id} is not an active document in this tenant"),
        ));
    }
    if let Some(body) = record.body.as_ref() {
        let bytes = body.as_bytes().to_vec();
        return Ok((record, bytes));
    }
    if record.object_key.is_some() {
        let loaded = crate::documents::actions::fetch_bytes(&mut *conn, tenant, id, action).await?;
        return Ok((record, loaded.bytes));
    }
    Err(invalid(
        "document_id",
        "no_content",
        format!("document {id} carries neither a text body nor stored bytes"),
    ))
}

/// The repository row's GitHub client and parsed slug. The write credential is the repository's
/// sealed secret — a raw token or the JSON App credential, checked against the row's
/// `installation_ref`; it never appears in input, output or an error detail.
pub async fn open_repository_github_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    api_base: &str,
    action: &'static str,
) -> Result<(RepoRef, GitHub), ActionError> {
    let repository = store::repository::get_repository_tx(&mut *conn, tenant, repository_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "read repository");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("such repository"))?;
    let secret_id = repository.credential_secret_id.ok_or_else(|| {
        ActionError::new(
            422,
            "publish_not_configured",
            "this repository has no credential secret; add a fine-grained GitHub write token",
        )
    })?;
    let repo = RepoRef::parse(&repository.url).ok_or_else(|| {
        ActionError::new(
            422,
            "publish_not_configured",
            "the delivery target must be a GitHub repository URL",
        )
    })?;
    let credential = store::secret::open_tx(&mut *conn, tenant, secret_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "open the credential");
            ActionError::new(
                503,
                "publish_credential_unavailable",
                "the repository credential cannot be opened",
            )
        })?;
    let credential = String::from_utf8(credential)
        .map_err(|_| {
            ActionError::new(
                422,
                "publish_not_configured",
                "the repository credential is not a UTF-8 token",
            )
        })?
        .trim()
        .to_owned();
    if credential.is_empty() {
        return Err(ActionError::new(
            422,
            "publish_not_configured",
            "the repository credential is empty",
        ));
    }
    let github = GitHub::with_credential(
        &credential,
        api_base,
        repository.installation_ref.as_deref(),
    )
    .map_err(|error| crate::blog::github_failure(action, error))?;
    Ok((repo, github))
}

/// Read-only GitHub client from the tenant's sealed `github.token` secret (public-link metadata).
/// The secret is a raw token or the JSON App credential.
pub async fn tenant_github_read_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    api_base: &str,
    action: &'static str,
) -> Result<GitHub, ActionError> {
    let credential = store::secret::open_named_tx(&mut *conn, tenant, "github.token")
        .await
        .map_err(|_| {
            ActionError::new(
                503,
                "github_unconfigured",
                format!("{action}: the tenant has no github.token secret"),
            )
        })?;
    let credential = String::from_utf8(credential)
        .map_err(|_| {
            ActionError::new(
                422,
                "github_unconfigured",
                format!("{action}: the github.token secret is not a UTF-8 token"),
            )
        })?
        .trim()
        .to_owned();
    if credential.is_empty() {
        return Err(ActionError::new(
            503,
            "github_unconfigured",
            format!("{action}: the tenant has no github.token secret"),
        ));
    }
    GitHub::with_credential(&credential, api_base, None)
        .map_err(|error| crate::blog::github_failure(action, error))
}

/// Append one outbox event inside the caller's transaction.
pub async fn append_event_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    event_type: &str,
    aggregate_type: &str,
    aggregate_id: Uuid,
    payload: Value,
) -> Result<(), ActionError> {
    let event = store::NewEvent {
        topic: format!("{aggregate_type}:{aggregate_id}"),
        event_type: event_type.to_owned(),
        aggregate_type: aggregate_type.to_owned(),
        aggregate_id,
        payload,
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append(&mut *conn, tenant, &event)
        .await
        .map_err(|error| {
            tracing::error!(%error, event_type, "content: append event");
            ActionError::internal()
        })?;
    Ok(())
}

/// Record one revision for a freshly created or updated content document.
pub async fn write_revision_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    record: &DocumentRecord,
    label: &str,
    actor: Option<Uuid>,
) -> Result<(), ActionError> {
    store::document::write_document_revision_tx(&mut *conn, tenant, record, label, actor)
        .await
        .map_err(|error| crate::documents::document_error(error, "content"))?;
    Ok(())
}

/// Emit a standard `document.created` event for a content record with its schema marker.
pub async fn emit_created_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    record: &DocumentRecord,
    schema: &str,
) -> Result<(), ActionError> {
    crate::documents::emit_document_event(
        &mut *conn,
        ctx,
        crate::documents::DOCUMENT_CREATED,
        record.id,
        json!({
            "id": record.id,
            "version": record.version.get(),
            "schema": schema,
        }),
    )
    .await
}

/// Emit a standard `document.updated` event for a content record with its schema marker.
pub async fn emit_updated_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    record: &DocumentRecord,
    schema: &str,
) -> Result<(), ActionError> {
    crate::documents::emit_document_event(
        &mut *conn,
        ctx,
        crate::documents::DOCUMENT_UPDATED,
        record.id,
        json!({
            "id": record.id,
            "version": record.version.get(),
            "schema": schema,
        }),
    )
    .await
}

/// Document metadata keys written only by content governance actions; `documents.compose`,
/// `documents.create`, `documents.update` and `documents.revision_restore` must never let a
/// caller create or rewrite them.
pub const SERVER_OWNED_META_KEYS: [&str; 6] = [
    "page_plan",
    "qa_report",
    "content_delivery",
    "content_delivery_sha256",
    "video_input_pack",
    "newsletter_issue",
];
/// Metadata keys that must never be authored or rewritten through the generic documents family;
/// `newsletter_issue` is validated and canonicalised by `prepare_newsletter_issue_tx` instead.
pub const PROTECTED_DOCUMENT_META_KEYS: [&str; 5] = [
    "page_plan",
    "qa_report",
    "content_delivery",
    "content_delivery_sha256",
    "video_input_pack",
];

/// Whether a metadata key is guarded by content governance.
pub fn is_protected_meta_key(key: &str) -> bool {
    SERVER_OWNED_META_KEYS.contains(&key)
}

/// Whether a metadata key may never be created or changed through the generic document family.
pub fn is_server_owned_meta_key(key: &str) -> bool {
    PROTECTED_DOCUMENT_META_KEYS.contains(&key)
}

/// The persons who approved one gate, ordered deterministically.
///
/// A person is an account registered as one (`app_user.kind = 'human'`), the rule
/// `store::approval::approved_by_persons_tx` answers with yes or no. The decision's own label is
/// not enough: an account registered as an agent afterwards no longer counts.
pub async fn human_approvers_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    action: &'static str,
) -> Result<Vec<Uuid>, ActionError> {
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT d.approver_id FROM approval_decision d
           JOIN app_user u ON u.id = d.approver_id
          WHERE d.tenant_id = $1 AND d.approval_id = $2
            AND d.decision = 'approve' AND d.decided_by_kind = 'human'
            AND u.kind = 'human'
          ORDER BY d.created_at, d.approver_id",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, action, "read the gate's human approving decisions");
        ActionError::internal()
    })?;
    Ok(rows.into_iter().map(|(approver,)| approver).collect())
}

/// The current UTC timestamp as an RFC 3339 string.
pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}
