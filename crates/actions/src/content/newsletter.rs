#![forbid(unsafe_code)]
//! CONTENT WP4 (conveyor#2944) — the newsletter issue spec, preview/QA and the approval-gated
//! send.
//!
//! * `content.newsletter_preview` validates the newsletter issue (`subject`, explicit
//!   `recipients` or an `audience_rule`, `plain_text`, optional `html_body`, `consent_policy` and
//!   `caveats`) on a `site.page_spec/2` with `channel: newsletter`, renders the preview through
//!   the existing render path and records a `content.qa_report/1` document bound to the issue
//!   version.
//! * `content.newsletter_send` composes the existing approval primitive and the existing
//!   single-recipient `email.send`: it requires a current distinct-reviewer approval for the issue
//!   version, an approved recipient set, the tenant consent policy and the server-side
//!   `email_suppression` check (zero network calls when suppressed), then calls `email.send` once
//!   per recipient. There is no new transport and no bulk or automatic send path.

use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::document::{DocumentRecord, NewDocument};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, Authority, HandlerCtx, InvokeRequest};

use super::common;

/// The document metadata key carrying a newsletter issue.
pub const NEWSLETTER_ISSUE_KEY: &str = "newsletter_issue";
/// The newsletter issue schema marker.
pub const NEWSLETTER_ISSUE_SCHEMA: &str = "content.newsletter_issue/1";
/// The QA report metadata key.
pub const QA_REPORT_KEY: &str = "qa_report";
/// The QA report schema marker.
pub const QA_REPORT_SCHEMA: &str = "content.qa_report/1";
/// The approval gate newsletter sends are recorded under.
pub const NEWSLETTER_SEND_GATE: &str = "content.newsletter_send";
/// The default QA runner profile named on the preview report.
pub const DEFAULT_QA_PROFILE: &str = "content.newsletter.preview";
/// The existing single-recipient send action composed once per recipient.
pub const EMAIL_SEND_ACTION: &str = "email.send";
/// The preview QA path recorded on the report: the actual registered preview action, not an
/// unregistered runner profile.
pub const QA_RUNNER_PROFILE: &str = "content.newsletter_preview";

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    common::invalid(field, code, detail)
}

/// The stored `content.newsletter_issue/1` issue.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewsletterIssue {
    /// The schema marker.
    pub schema: String,
    /// The owning tenant slug.
    pub tenant: String,
    /// The issue subject line.
    pub subject: String,
    /// The explicit recipient list.
    #[serde(default)]
    pub recipients: Vec<String>,
    /// The audience rule when recipients are not listed explicitly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience_rule: Option<String>,
    /// The plain-text body.
    pub plain_text: String,
    /// The optional HTML body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    /// The tenant consent policy.
    pub consent_policy: String,
    /// The issue caveats.
    #[serde(default)]
    pub caveats: Vec<String>,
}

/// The draft shape accepted from `meta.newsletter_issue` or an inline issue.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct NewsletterIssueDraft {
    #[serde(default)]
    schema: Option<String>,
    #[serde(default)]
    tenant: Option<String>,
    #[serde(default)]
    subject: Option<String>,
    #[serde(default)]
    recipients: Option<Vec<String>>,
    #[serde(default, alias = "audience", alias = "recipient_rule")]
    audience_rule: Option<String>,
    #[serde(default, alias = "body", alias = "text_body", alias = "text")]
    plain_text: Option<String>,
    #[serde(default, alias = "html")]
    html_body: Option<String>,
    #[serde(default, alias = "consent")]
    consent_policy: Option<String>,
    #[serde(default)]
    caveats: Option<Vec<String>>,
}

/// Normalise and validate one recipient email address.
fn normalize_address(raw: &str, field: &str) -> Result<String, ActionError> {
    let trimmed = raw.trim();
    let lower = trimmed.to_lowercase();
    if lower.is_empty()
        || lower.len() > 254
        || lower.chars().any(char::is_whitespace)
        || lower.chars().any(char::is_control)
    {
        return Err(invalid(
            field,
            "invalid_address",
            "must be an email address of at most 254 characters",
        ));
    }
    let mut parts = lower.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(invalid(
            field,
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
            field,
            "invalid_address",
            "must be an email address whose domain has a dot",
        ));
    }
    Ok(lower)
}

fn validate_issue(raw: &Value, tenant_slug: &str) -> Result<NewsletterIssue, ActionError> {
    let draft: NewsletterIssueDraft = serde_json::from_value(raw.clone()).map_err(|error| {
        invalid(
            NEWSLETTER_ISSUE_KEY,
            "invalid_newsletter_issue",
            format!("the newsletter issue does not match the required shape: {error}"),
        )
    })?;
    if let Some(schema) = draft.schema.as_deref()
        && !schema.trim().is_empty()
        && schema.trim() != NEWSLETTER_ISSUE_SCHEMA
    {
        return Err(invalid(
            "newsletter_issue.schema",
            "invalid_value",
            format!("the newsletter issue schema must be {NEWSLETTER_ISSUE_SCHEMA:?}"),
        ));
    }
    let mut errors: Vec<crate::spec::FieldError> = Vec::new();
    let subject = draft
        .subject
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    if subject.is_empty() {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.subject".to_owned(),
            code: "required".to_owned(),
            detail: "a newsletter issue needs a subject".to_owned(),
        });
    } else if subject.len() > 998 {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.subject".to_owned(),
            code: "invalid_value".to_owned(),
            detail: "the subject must be at most 998 characters".to_owned(),
        });
    }
    let mut recipients = Vec::new();
    if let Some(list) = draft.recipients.as_ref() {
        for (index, raw) in list.iter().enumerate() {
            match normalize_address(raw, &format!("newsletter_issue.recipients[{index}]")) {
                Ok(address) => {
                    if !recipients.contains(&address) {
                        recipients.push(address);
                    }
                }
                Err(error) => errors.extend(error.errors),
            }
        }
    }
    let audience_rule = draft
        .audience_rule
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if recipients.is_empty() && audience_rule.is_none() {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.recipients".to_owned(),
            code: "required".to_owned(),
            detail: "a newsletter issue needs recipients or an audience_rule".to_owned(),
        });
    }
    let plain_text = draft
        .plain_text
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    if plain_text.is_empty() {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.plain_text".to_owned(),
            code: "required".to_owned(),
            detail: "a newsletter issue needs a plain-text body".to_owned(),
        });
    } else if plain_text.len() > 256 * 1024 {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.plain_text".to_owned(),
            code: "too_large".to_owned(),
            detail: "the plain-text body must be at most 256 KiB".to_owned(),
        });
    }
    let html_body = draft
        .html_body
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if let Some(html) = html_body.as_ref()
        && html.len() > 512 * 1024
    {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.html_body".to_owned(),
            code: "too_large".to_owned(),
            detail: "the HTML body must be at most 512 KiB".to_owned(),
        });
    }
    let consent_policy = draft
        .consent_policy
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    if consent_policy.is_empty() {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.consent_policy".to_owned(),
            code: "required".to_owned(),
            detail: "a newsletter issue needs a consent policy".to_owned(),
        });
    }
    let mut caveats = draft.caveats.unwrap_or_default();
    for (index, caveat) in caveats.iter_mut().enumerate() {
        let trimmed = caveat.trim().to_owned();
        if trimmed.is_empty() {
            errors.push(crate::spec::FieldError {
                field: format!("newsletter_issue.caveats[{index}]"),
                code: "required".to_owned(),
                detail: "a caveat cannot be empty".to_owned(),
            });
        }
        *caveat = trimmed;
    }
    if !errors.is_empty() {
        return Err(ActionError::invalid_input(errors));
    }
    Ok(NewsletterIssue {
        schema: NEWSLETTER_ISSUE_SCHEMA.to_owned(),
        tenant: tenant_slug.to_owned(),
        subject,
        recipients,
        audience_rule,
        plain_text,
        html_body,
        consent_policy,
        caveats,
    })
}

fn require_newsletter_spec(spec_document: &DocumentRecord) -> Result<(), ActionError> {
    let Some(spec) = spec_document.meta.get("page_spec") else {
        return Err(invalid(
            "document_id",
            "not_a_newsletter_spec",
            "the issue document carries no meta.page_spec",
        ));
    };
    let schema = spec
        .get("schema")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if schema != crate::site::page_spec::PAGE_SPEC_SCHEMA_V2 {
        return Err(invalid(
            "document_id",
            "not_a_newsletter_spec",
            format!("the issue needs a {schema} site.page_spec/2 document"),
        ));
    }
    let channel = spec
        .get("channel")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if channel != "newsletter" {
        return Err(invalid(
            "document_id",
            "channel_mismatch",
            format!("the newsletter channel requires channel `newsletter`, not {channel:?}"),
        ));
    }
    Ok(())
}

fn issue_plan_sha(issue: &NewsletterIssue, issue_version: u64) -> String {
    common::content_hash(&json!({
        "schema": NEWSLETTER_ISSUE_SCHEMA,
        "issue_version": issue_version,
        "subject": issue.subject,
        "recipients": issue.recipients,
        "audience_rule": issue.audience_rule,
        "plain_text": issue.plain_text,
        "html_body": issue.html_body,
        "consent_policy": issue.consent_policy,
        "caveats": issue.caveats,
    }))
}

fn escape_html_text(text: &str, line_breaks: bool) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            '\n' if line_breaks => escaped.push_str("<br>"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn preview_html(issue: &NewsletterIssue) -> String {
    if let Some(html) = issue.html_body.as_ref() {
        return html.clone();
    }
    format!(
        "<article><h1>{}</h1><div>{}</div></article>",
        escape_html_text(&issue.subject, false),
        escape_html_text(&issue.plain_text, true)
    )
}

fn html_has_unsafe_construct(html: &str) -> bool {
    let lower = html.to_ascii_lowercase();
    [
        "<script",
        "<iframe",
        "<object",
        "<embed",
        "javascript:",
        "onerror=",
        "onload=",
        "onclick=",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Validate and canonicalise `meta.newsletter_issue` for a newsletter document. The schema and
/// tenant are written server-side and the issue must satisfy the closed issue contract.
pub(crate) async fn prepare_newsletter_issue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    meta: &mut Value,
) -> Result<(), ActionError> {
    let Some(raw) = meta.get(NEWSLETTER_ISSUE_KEY).cloned() else {
        return Ok(());
    };
    let tenant_slug = common::tenant_slug_tx(&mut *conn, tenant).await?;
    let issue = validate_issue(&raw, &tenant_slug)?;
    let canonical = serde_json::to_value(&issue).map_err(|_| ActionError::internal())?;
    if let Value::Object(map) = meta {
        map.insert(NEWSLETTER_ISSUE_KEY.to_owned(), canonical);
    }
    Ok(())
}

/// Server-side recipient-set approval binding target (issue, plan sha and exact recipient set).
pub fn recipient_set_hash(recipients: &[String], audience_rule: Option<&str>) -> String {
    let mut sorted: Vec<String> = recipients.to_vec();
    sorted.sort();
    sorted.dedup();
    common::content_hash(&json!({
        "recipients": sorted,
        "audience_rule": audience_rule,
    }))
}

/// The approval target for `content.newsletter_send`: binds the issue id, plan sha (which binds
/// the issue version) and the exact normalised recipient set (and audience rule, when used).
pub fn newsletter_send_target(
    issue_id: Uuid,
    plan_sha: &str,
    recipients: &[String],
    audience_rule: Option<&str>,
) -> String {
    format!(
        "newsletter_issue/{issue_id}/{plan_sha}/{}",
        recipient_set_hash(recipients, audience_rule)
    )
}

fn newsletter_recipient_idempotency_key(
    issue_id: Uuid,
    issue_version: u64,
    plan_sha: &str,
    recipient: &str,
) -> String {
    let digest = common::content_hash(&json!(recipient));
    format!(
        "content.newsletter_send:{issue_id}:{issue_version}:{}:{digest}",
        &plan_sha[..plan_sha.len().min(16)]
    )
}

// ── content.newsletter_preview ───────────────────────────────────────────────────────────

/// `content.newsletter_preview` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewsletterPreviewIn {
    /// The newsletter issue + spec document, when stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// An inline newsletter issue (mutually exclusive with `document_id`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<Value>,
    /// Optional QA runner profile override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runner_profile: Option<String>,
}

/// One deterministic preview QA check.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PreviewCheckOut {
    /// The check name.
    pub name: String,
    /// Whether the check passed.
    pub ok: bool,
    /// A short detail.
    pub detail: String,
}

/// `content.newsletter_preview` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct NewsletterPreviewOut {
    /// The issue document id, when stored.
    pub issue_document_id: Option<String>,
    /// The issue version the QA report binds.
    pub issue_version: u64,
    /// The issue plan sha the QA report binds.
    pub issue_plan_sha: String,
    /// The recorded `content.qa_report/1` document id.
    pub qa_report_document_id: String,
    /// The QA report schema marker.
    pub qa_report_schema: String,
    /// The QA runner profile.
    pub profile: String,
    /// The QA status (`pass`).
    pub status: String,
    /// The deterministic checks.
    pub checks: Vec<PreviewCheckOut>,
    /// The rendered plain-text preview.
    pub preview_text: String,
    /// The rendered HTML preview.
    pub preview_html: String,
    /// Whether this call created the QA report document.
    pub created: bool,
}

/// Validate a newsletter issue, render its preview and record a `content.qa_report/1` document.
#[crate::action(
    name = "content.newsletter_preview",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_newsletter_preview(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: NewsletterPreviewIn,
) -> Result<NewsletterPreviewOut, ActionError> {
    let action = "content.newsletter_preview";
    let tenant_slug = common::tenant_slug_tx(&mut *tx, ctx.tenant).await?;
    let (document, raw_issue, issue_version, issue_doc_id) =
        match (input.document_id, input.issue.as_ref()) {
            (Some(document_id), None) => {
                let document = common::load_active_document_tx(
                    &mut *tx,
                    ctx.tenant,
                    document_id,
                    "document_id",
                    action,
                )
                .await?;
                require_newsletter_spec(&document)?;
                let Some(raw) = document.meta.get(NEWSLETTER_ISSUE_KEY).cloned() else {
                    return Err(invalid(
                        "document_id",
                        "not_a_newsletter_issue",
                        "the document carries no meta.newsletter_issue",
                    ));
                };
                (
                    Some(document.clone()),
                    raw,
                    document.version.get(),
                    Some(document.id),
                )
            }
            (None, Some(raw)) => (None, raw.clone(), 1, None),
            (Some(_), Some(_)) => {
                return Err(invalid(
                    "issue",
                    "invalid_value",
                    "provide exactly one of document_id or issue",
                ));
            }
            (None, None) => {
                return Err(invalid(
                    "document_id",
                    "required",
                    "provide a newsletter issue document_id or an inline issue",
                ));
            }
        };
    let issue = validate_issue(&raw_issue, &tenant_slug)?;
    let plan_sha = issue_plan_sha(&issue, issue_version);
    let profile = input
        .runner_profile
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| DEFAULT_QA_PROFILE.to_owned());
    let checks = vec![
        PreviewCheckOut {
            name: "subject".to_owned(),
            ok: !issue.subject.is_empty()
                && issue.subject.len() <= 998
                && !issue.subject.chars().any(char::is_control),
            detail: "subject present, bounded and free of control characters".to_owned(),
        },
        PreviewCheckOut {
            name: "recipient_rule".to_owned(),
            ok: (!issue.recipients.is_empty() || issue.audience_rule.is_some())
                && issue.recipients.iter().all(|address| {
                    normalize_address(address, "newsletter_issue.recipients").is_ok()
                }),
            detail: "recipients or audience rule present and valid".to_owned(),
        },
        PreviewCheckOut {
            name: "plain_text".to_owned(),
            ok: !issue.plain_text.is_empty() && issue.plain_text.len() <= 256 * 1024,
            detail: "plain-text body present and bounded".to_owned(),
        },
        PreviewCheckOut {
            name: "consent_policy".to_owned(),
            ok: !issue.consent_policy.is_empty() && issue.consent_policy.len() <= 1024,
            detail: "consent policy present and bounded".to_owned(),
        },
        PreviewCheckOut {
            name: "html_bounded".to_owned(),
            ok: issue
                .html_body
                .as_ref()
                .map(|html| html.len() <= 512 * 1024 && !html_has_unsafe_construct(html))
                .unwrap_or(true),
            detail: "optional HTML body is bounded and carries no active script or event handler"
                .to_owned(),
        },
    ];
    let status = if checks.iter().all(|check| check.ok) {
        "pass"
    } else {
        "fail"
    };
    if status != "pass" {
        return Err(ActionError::new(
            422,
            "newsletter_preview_failed",
            "the newsletter preview QA checks did not pass",
        ));
    }
    let preview_text = issue.plain_text.clone();
    let preview_html = preview_html(&issue);
    let qa_report = json!({
        "schema": QA_REPORT_SCHEMA,
        "page_plan_sha": plan_sha,
        "source_commit": issue_doc_id.map(|id| format!("issue:{id}@{issue_version}")),
        "profile": {
            "name": profile,
            "runner": QA_RUNNER_PROFILE,
            "render_path": "content.newsletter_preview",
        },
        "viewports": ["newsletter"],
        "checks": checks,
        "status": status,
        "caveats": issue.caveats,
        "issue_document_id": issue_doc_id.map(|id| id.to_string()),
        "issue_version": issue_version,
        "subject": issue.subject,
        "recipients": issue.recipients,
        "audience_rule": issue.audience_rule,
        "consent_policy": issue.consent_policy,
        "artifacts": [],
    });
    let qa_id = Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!(
            "conveyor:content.newsletter_preview:{}:{}:{issue_version}:{plan_sha}",
            ctx.tenant,
            issue_doc_id
                .map(|id| id.to_string())
                .unwrap_or_else(|| "inline".to_owned())
        )
        .as_bytes(),
    );
    let mut created = false;
    let qa_document_id = if let Some(existing) =
        store::document::get_document_tx(&mut *tx, ctx.tenant, qa_id)
            .await
            .map_err(|error| crate::documents::document_error(error, action))?
    {
        if existing.status == "active" {
            existing.id
        } else {
            return Err(ActionError::internal());
        }
    } else {
        let body = format!(
            "# Newsletter QA report\n\nSubject: {}\nIssue version: {issue_version}\nPage plan SHA: `{plan_sha}`\nStatus: {status}\n",
            issue.subject
        );
        let body_sha = crate::spec::sha256_hex(body.as_bytes());
        let actor = common::recorded_actor(ctx.actor_id);
        let mut meta_map = serde_json::Map::new();
        meta_map.insert("content_type".to_owned(), json!("text/markdown"));
        meta_map.insert("size_bytes".to_owned(), json!(body.len() as i64));
        meta_map.insert("sha256".to_owned(), json!(body_sha));
        meta_map.insert("schema".to_owned(), json!(QA_REPORT_SCHEMA));
        meta_map.insert("page_plan_sha".to_owned(), json!(plan_sha));
        meta_map.insert(QA_REPORT_KEY.to_owned(), qa_report);
        let new_document = NewDocument {
            id: qa_id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: format!("Newsletter QA report {}", issue.subject),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(body_sha),
            body: Some(body),
            external_ref: None,
            meta: Value::Object(meta_map),
            publishable: false,
            category: Some("content_qa_report".to_owned()),
            unit: None,
            created_by: actor,
            updated_by: actor,
        };
        let record = store::document::create_document_tx(&mut *tx, ctx.tenant, &new_document)
            .await
            .map_err(|error| crate::documents::document_error(error, action))?;
        common::write_revision_tx(&mut *tx, ctx.tenant, &record, "created", actor).await?;
        common::emit_created_tx(&mut *tx, &ctx, &record, QA_REPORT_SCHEMA).await?;
        created = true;
        record.id
    };
    let issue_document_id = document
        .as_ref()
        .map(|document| document.id.to_string())
        .or_else(|| issue_doc_id.map(|id| id.to_string()));
    Ok(NewsletterPreviewOut {
        issue_document_id,
        issue_version,
        issue_plan_sha: plan_sha,
        qa_report_document_id: qa_document_id.to_string(),
        qa_report_schema: QA_REPORT_SCHEMA.to_owned(),
        profile,
        status: "pass".to_owned(),
        checks,
        preview_text,
        preview_html,
        created,
    })
}

// ── content.newsletter_send ──────────────────────────────────────────────────────────────

/// The approved recipient set for a newsletter send.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApprovedRecipientSetIn {
    /// The recipients the set names.
    pub recipients: Vec<String>,
    /// Deprecated self-asserted flag; ignored, because the recipient set is approved
    /// server-side by the `content.newsletter_send` gate bound to the exact recipient hash.
    #[serde(default)]
    pub approved: bool,
    /// The audience rule the set was resolved under, when the issue uses one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience_rule: Option<String>,
}

/// `content.newsletter_send` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewsletterSendIn {
    /// The newsletter issue (+ spec) document.
    pub issue_document_id: Uuid,
    /// The passing `content.qa_report/1` document for this exact issue version and plan sha
    /// (required).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qa_report_document_id: Option<Uuid>,
    /// The approved recipient set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient_set: Option<ApprovedRecipientSetIn>,
    /// The approved `content.newsletter_send` gate id; omitted finds the current approved gate
    /// for the issue version, and a missing gate refuses the send.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_id: Option<Uuid>,
    /// The tenant consent state; must be `Some(true)` — absent or false refuses the send.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent_granted: Option<bool>,
    /// Optional sender config id passed to `email.send`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<Uuid>,
}

/// One sent recipient.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NewsletterSendResult {
    /// The normalised recipient.
    pub recipient: String,
    /// The `email_send` row id the existing `email.send` wrote.
    pub email_send_id: String,
}

/// `content.newsletter_send` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct NewsletterSendOut {
    /// The issue document id.
    pub issue_document_id: String,
    /// The issue version sent.
    pub issue_version: u64,
    /// The issue plan sha.
    pub issue_plan_sha: String,
    /// The QA report document id, when one was named and checked.
    pub qa_report_document_id: Option<String>,
    /// The approving gate id.
    pub approval_id: String,
    /// The per-recipient sends through the existing `email.send`.
    pub sends: Vec<NewsletterSendResult>,
    /// How many recipients were sent to.
    pub sent_count: usize,
    /// The transport used (always the existing `email.send`).
    pub transport: String,
}

async fn require_newsletter_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    issue: &DocumentRecord,
    target: &str,
    approval_id: Option<Uuid>,
    action: &'static str,
) -> Result<Uuid, ActionError> {
    let state = store::approval::approved_target_state_tx(
        &mut *conn,
        tenant,
        NEWSLETTER_SEND_GATE,
        target,
        issue.updated_at,
    )
    .await
    .map_err(|error| {
        crate::control::approval_error(store::ApprovalStoreError::Database(error), action)
    })?;
    let Some(state) = state else {
        return Err(ActionError::new(
            409,
            "newsletter_not_approved",
            format!(
                "newsletter issue {} has no current approved `{NEWSLETTER_SEND_GATE}` gate for `{target}`; request and decide one after the latest version",
                issue.id
            ),
        ));
    };
    if let Some(requested) = approval_id
        && state.id != requested
    {
        return Err(ActionError::new(
            409,
            "newsletter_not_approved",
            format!(
                "approval {requested} is not the current approved gate for newsletter issue {}",
                issue.id
            ),
        ));
    }
    let approvers = common::human_approvers_tx(&mut *conn, tenant, state.id, action).await?;
    if approvers.is_empty() {
        return Err(ActionError::new(
            409,
            "newsletter_not_approved",
            format!(
                "approval {} has no human approving decision; a person must decide the newsletter send gate",
                state.id
            ),
        ));
    }
    let self_approved = approvers.iter().any(|approver| {
        Some(*approver) == issue.created_by
            || Some(*approver) == issue.updated_by
            || state.requested_by == Some(*approver)
    });
    if self_approved {
        return Err(ActionError::new(
            409,
            "self_approved",
            format!(
                "newsletter issue {} was approved by its author or requester; a distinct reviewer must decide the send gate",
                issue.id
            ),
        ));
    }
    Ok(state.id)
}

/// Send one approved newsletter issue through the existing single-recipient `email.send`.
#[crate::action(
    name = "content.newsletter_send",
    version = 1,
    kind = "internal",
    scopes = ["messages:write", "documents:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "send",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_newsletter_send(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: NewsletterSendIn,
) -> Result<NewsletterSendOut, ActionError> {
    let action = "content.newsletter_send";
    let document = common::load_active_document_tx(
        &mut *tx,
        ctx.tenant,
        input.issue_document_id,
        "issue_document_id",
        action,
    )
    .await?;
    require_newsletter_spec(&document)?;
    let Some(raw_issue) = document.meta.get(NEWSLETTER_ISSUE_KEY).cloned() else {
        return Err(invalid(
            "issue_document_id",
            "not_a_newsletter_issue",
            "the document carries no meta.newsletter_issue",
        ));
    };
    let tenant_slug = common::tenant_slug_tx(&mut *tx, ctx.tenant).await?;
    let issue = validate_issue(&raw_issue, &tenant_slug)?;
    let issue_version = document.version.get();
    let plan_sha = issue_plan_sha(&issue, issue_version);

    // A passing QA report is required and must bind this exact issue document version and plan.
    let Some(qa_id) = input.qa_report_document_id else {
        return Err(ActionError::new(
            422,
            "qa_report_required",
            "content.newsletter_send requires a passing content.qa_report/1 document bound to this issue version",
        ));
    };
    let qa_document = common::load_active_document_tx(
        &mut *tx,
        ctx.tenant,
        qa_id,
        "qa_report_document_id",
        action,
    )
    .await?;
    let qa = qa_document
        .meta
        .get(QA_REPORT_KEY)
        .cloned()
        .ok_or_else(|| {
            ActionError::new(
                422,
                "qa_report_not_passing",
                "the named QA report document carries no meta.qa_report",
            )
        })?;
    let schema = qa.get("schema").and_then(Value::as_str).unwrap_or_default();
    let status = qa.get("status").and_then(Value::as_str).unwrap_or_default();
    let qa_sha = qa
        .get("page_plan_sha")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let qa_issue_doc = qa
        .get("issue_document_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let qa_issue_version = qa.get("issue_version").and_then(Value::as_u64);
    let qa_checks_ok = qa
        .get("checks")
        .and_then(Value::as_array)
        .filter(|checks| !checks.is_empty())
        .is_some_and(|checks| {
            checks.iter().all(|check| {
                check.get("ok").and_then(Value::as_bool) == Some(true)
                    || check
                        .get("status")
                        .and_then(Value::as_str)
                        .map(|status| {
                            status.eq_ignore_ascii_case("pass") || status.eq_ignore_ascii_case("ok")
                        })
                        .unwrap_or(false)
            })
        });
    if schema != QA_REPORT_SCHEMA
        || status != "pass"
        || qa_sha != plan_sha
        || qa_issue_doc != document.id.to_string()
        || qa_issue_version != Some(issue_version)
        || !qa_checks_ok
    {
        return Err(ActionError::new(
            422,
            "qa_report_not_passing",
            format!(
                "the QA report must be a passing {QA_REPORT_SCHEMA} bound to issue {} version {issue_version} and plan sha {plan_sha}, with every recorded check passing",
                document.id
            ),
        ));
    }

    // Consent policy and tenant consent state: consent must be explicitly granted.
    if issue.consent_policy.trim().is_empty() {
        return Err(invalid(
            "consent_policy",
            "required",
            "the newsletter issue names no consent policy",
        ));
    }
    if input.consent_granted != Some(true) {
        return Err(ActionError::new(
            422,
            "consent_required",
            "the tenant consent state must be explicitly granted (consent_granted: true) and does not permit this newsletter send",
        ));
    }

    // Recipient set: normalised and bound to the issue's declared recipients or audience rule.
    // The `recipient_set.approved` flag is never trusted; the approval gate below is the
    // server-side approval and is bound to the exact recipient set hash.
    let Some(set) = input.recipient_set.as_ref() else {
        return Err(ActionError::new(
            422,
            "recipient_set_required",
            "content.newsletter_send requires an approved recipient set",
        ));
    };
    let mut recipients: Vec<String> = Vec::new();
    for (index, raw) in set.recipients.iter().enumerate() {
        let address = normalize_address(raw, &format!("recipient_set.recipients[{index}]"))?;
        if !recipients.contains(&address) {
            recipients.push(address);
        }
    }
    if recipients.is_empty() {
        return Err(invalid(
            "recipient_set.recipients",
            "required",
            "the approved recipient set is empty",
        ));
    }
    let set_rule = set
        .audience_rule
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(issue_rule) = issue.audience_rule.as_deref() {
        if set_rule != Some(issue_rule) {
            return Err(ActionError::new(
                422,
                "recipient_set_mismatch",
                "the recipient set's audience rule does not match the issue's audience rule",
            ));
        }
    } else if set_rule.is_some() {
        return Err(ActionError::new(
            422,
            "recipient_set_mismatch",
            "the recipient set names an audience rule the issue does not declare",
        ));
    }
    if !issue.recipients.is_empty() {
        let mut declared = issue.recipients.clone();
        declared.sort();
        let mut requested = recipients.clone();
        requested.sort();
        if declared != requested {
            return Err(ActionError::new(
                422,
                "recipient_set_mismatch",
                "the approved recipient set does not match the issue's declared recipients",
            ));
        }
    } else if issue.audience_rule.is_none() {
        return Err(ActionError::new(
            422,
            "recipient_set_mismatch",
            "the issue declares neither recipients nor an audience rule",
        ));
    }

    // Current distinct human approval bound to this issue version, plan sha and recipient set.
    let target = newsletter_send_target(
        document.id,
        &plan_sha,
        &recipients,
        issue.audience_rule.as_deref(),
    );
    let approval_id = require_newsletter_approval_tx(
        &mut *tx,
        ctx.tenant,
        &document,
        &target,
        input.approval_id,
        action,
    )
    .await?;

    // Server-side suppression pre-check: any suppressed recipient refuses the whole send with
    // zero network calls and zero send rows.
    for address in &recipients {
        let suppressed: Option<String> = sqlx::query_scalar(
            "SELECT reason FROM email_suppression WHERE tenant_id = $1 AND address = $2",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(address)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "content.newsletter_send: check suppression");
            ActionError::internal()
        })?;
        if let Some(reason) = suppressed {
            return Err(ActionError::new(
                422,
                "recipient_suppressed",
                format!(
                    "{address} is on the tenant's suppression list ({reason}); message not sent"
                ),
            ));
        }
    }

    // Compose the existing single-recipient `email.send` once per recipient. Each recipient gets
    // a deterministic idempotency key (a retry after a partial failure replays settled sends
    // instead of duplicating them) and its own durable outbox row written in a separate short
    // transaction, so partial progress is recorded even if a later recipient fails.
    let pool = ctx.pool.as_ref().ok_or_else(ActionError::internal)?.clone();
    let mut sends: Vec<NewsletterSendResult> = Vec::with_capacity(recipients.len());
    for recipient in &recipients {
        let idempotency_key =
            newsletter_recipient_idempotency_key(document.id, issue_version, &plan_sha, recipient);
        let mut email_input = json!({
            "to": recipient,
            "subject": issue.subject,
            "body": issue.plain_text,
            "html_body": issue.html_body,
            "metadata": {
                "newsletter_issue_document_id": document.id.to_string(),
                "newsletter_issue_version": issue_version,
                "issue_plan_sha": plan_sha,
            },
        });
        if let Some(sender_id) = input.sender_id {
            email_input["sender_id"] = json!(sender_id);
        }
        let request = InvokeRequest {
            action: EMAIL_SEND_ACTION.to_owned(),
            input: email_input,
            precondition: None,
            idempotency_key: Some(idempotency_key.clone()),
            approval_id: None,
            actor_id: ctx.actor_id,
            actor_kind: ctx.actor_kind.clone(),
            role: ctx.role,
            policy: ctx.policy.clone(),
            authority: Authority::Internal,
            request_id: Some(format!(
                "content.newsletter_send:{}:{recipient}",
                document.id
            )),
            trace_id: None,
            depth: ctx.depth.saturating_add(1),
            app_key: ctx.app_key.clone(),
            usage: None,
            credential_alias: None,
        };
        let outcome =
            crate::invoke::invoke(&pool, crate::registry::registry(), ctx.tenant, request)
                .await
                .map_err(|error| {
                    tracing::warn!(
                        action,
                        recipient,
                        status = error.status,
                        code = error.code,
                        "content.newsletter_send: email.send refused"
                    );
                    error
                })?;
        let email_send_id = outcome
            .body
            .get("output")
            .and_then(|output| output.get("id"))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(ActionError::internal)?;
        // Durable per-recipient bookkeeping outside the handler's parent transaction: a later
        // recipient's failure cannot roll back the record of an already-sent message.
        let mut side = store::begin_scoped(&pool, ctx.tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "begin the per-recipient send ledger transaction");
                ActionError::internal()
            })?;
        common::append_event_tx(
            &mut *side,
            ctx.tenant,
            "newsletter.recipient_sent",
            "newsletter",
            document.id,
            json!({
                "issue_document_id": document.id,
                "issue_version": issue_version,
                "issue_plan_sha": plan_sha,
                "approval_id": approval_id,
                "recipient": recipient,
                "email_send_id": email_send_id,
                "idempotency_key": idempotency_key,
                "transport": EMAIL_SEND_ACTION,
            }),
        )
        .await?;
        side.commit().await.map_err(|error| {
            tracing::error!(%error, action, "commit the per-recipient send ledger row");
            ActionError::internal()
        })?;
        sends.push(NewsletterSendResult {
            recipient: recipient.clone(),
            email_send_id,
        });
    }
    common::append_event_tx(
        &mut *tx,
        ctx.tenant,
        "newsletter.sent",
        "newsletter",
        document.id,
        json!({
            "issue_document_id": document.id,
            "issue_version": issue_version,
            "issue_plan_sha": plan_sha,
            "approval_id": approval_id,
            "recipients": recipients,
            "sends": sends,
            "transport": EMAIL_SEND_ACTION,
        }),
    )
    .await?;
    Ok(NewsletterSendOut {
        issue_document_id: document.id.to_string(),
        issue_version,
        issue_plan_sha: plan_sha,
        qa_report_document_id: input.qa_report_document_id.map(|id| id.to_string()),
        approval_id: approval_id.to_string(),
        sent_count: sends.len(),
        sends,
        transport: EMAIL_SEND_ACTION.to_owned(),
    })
}
