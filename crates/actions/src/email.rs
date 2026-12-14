#![forbid(unsafe_code)]
//! `email.send` — governed outbound mail through the tenant's Microsoft 365 sender config
//! (#2377 U3; D12 ruling 11).
//!
//! **Governed.** The sender configuration is a row in `email_sender`: the provider
//! (`microsoft365` for v1), From identity, aligned `sending_domain`, Microsoft Graph API base
//! and a sealed `secret` reference for the bearer credential. The credential is opened in the
//! caller's transaction and never returned, logged or stored.
//!
//! **Alignment.** SPF, DKIM and DMARC must all align on the sender's Microsoft 365 domain: the
//! action refuses (`sender_domain_misaligned`) a sender whose From address is not on
//! `sending_domain`, records the alignment expectation on the send row, and returns it in the
//! output so a caller can assert it.
//!
//! **Suppression.** The recipient is normalised (trimmed, lower-case) and checked against
//! `email_suppression` server-side before any transport call: a suppressed address is refused
//! `422 recipient_suppressed` with zero network calls and zero usage rows.
//!
//! **Metering.** Every successful send writes exactly one `email_send` row and exactly one
//! `usage_event` row (`kind = "email_send"`, `subject = email_send.id`) in the same transaction.
//!
//! **Transport seam.** [`EmailTransport`] is the send seam; [`GraphEmailTransport`] posts the
//! Microsoft Graph `sendMail` request to the sender config's `api_base`. Tests point `api_base`
//! at a local HTTP stub and assert the request from the stub's record.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};

/// The `usage_event.kind` one send writes.
pub const EMAIL_USAGE_KIND: &str = "email_send";
/// The Microsoft Graph API root a sender uses unless its config names another.
pub const DEFAULT_GRAPH_API_BASE: &str = "https://graph.microsoft.com/v1.0";
/// The provider spelling for the Microsoft 365 sender.
pub const MICROSOFT_365_PROVIDER: &str = "microsoft365";
/// The alignment expectation every send records and enforces.
pub const ALIGNMENT_EXPECTATION: &str = "SPF, DKIM and DMARC must all align on the sender's Microsoft 365 domain: the Return-Path domain and DKIM d= are the sending domain, and the From address is on that same domain";

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

fn normalize_address(raw: &str, field: &str) -> Result<String, ActionError> {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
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

/// `email.send` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EmailSendIn {
    /// The sender config to use; absent picks the tenant's first active sender.
    #[serde(default)]
    pub sender_id: Option<Uuid>,
    /// The single recipient address (normalised before suppression check and send).
    pub to: String,
    /// The subject line.
    pub subject: String,
    /// The plain-text body.
    pub body: String,
    /// An optional HTML body; when present it is the body Microsoft Graph sends.
    #[serde(default)]
    pub html_body: Option<String>,
    /// An optional Reply-To override; absent uses the sender config's Reply-To.
    #[serde(default)]
    pub reply_to: Option<String>,
    /// Additional JSON metadata stored on the send row (object, at most 16 KiB).
    #[serde(default)]
    pub metadata: Option<Value>,
}

/// The SPF/DKIM/DMARC alignment expectation recorded with a send.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EmailAlignmentOut {
    /// The domain SPF must align on (Return-Path / envelope sender).
    pub spf_domain: String,
    /// The domain DKIM must align on (`d=<domain>`).
    pub dkim_domain: String,
    /// The domain DMARC must align on (`_dmarc.<domain>`).
    pub dmarc_domain: String,
    /// The written expectation the send enforces.
    pub expectation: String,
}

/// `email.send` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EmailSendOut {
    /// The `email_send` row id (also the usage ledger subject).
    pub id: Uuid,
    /// The sender configuration used.
    pub sender_id: Uuid,
    /// The normalised From address.
    pub from: String,
    /// The normalised recipient.
    pub to: String,
    /// The subject sent.
    pub subject: String,
    /// The provider (`microsoft365`).
    pub provider: String,
    /// The provider's message id, when Microsoft Graph returned one.
    pub provider_message_id: Option<String>,
    /// When the send was recorded.
    pub created_at: DateTime<Utc>,
    /// The SPF/DKIM/DMARC alignment expectation applied to this send.
    pub alignment: EmailAlignmentOut,
}

/// One outbound message handed to the transport seam.
pub struct OutboundEmail {
    /// The Microsoft Graph API base from the sender config.
    pub api_base: String,
    /// The bearer credential opened from the sender's sealed secret.
    pub access_token: String,
    /// The normalised From address.
    pub from_address: String,
    /// The sender display name.
    pub from_name: String,
    /// The Reply-To address, when configured or overridden.
    pub reply_to: Option<String>,
    /// The normalised recipient.
    pub to_address: String,
    /// The subject line.
    pub subject: String,
    /// The plain-text body.
    pub text_body: String,
    /// The HTML body, when supplied.
    pub html_body: Option<String>,
}

/// What a successful transport send returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendReceipt {
    /// The provider's message id, when one was returned.
    pub provider_message_id: Option<String>,
}

/// A transport send failure (no credential material).
#[derive(Clone, Debug)]
pub struct SendFailure {
    /// The provider's HTTP status, when the request reached it.
    pub status: Option<u16>,
    /// A short, credential-free description.
    pub detail: String,
}

/// The send seam. `GraphEmailTransport` is the production implementation; a test can supply
/// another implementation to assert the request without a network call.
pub trait EmailTransport: Send + Sync {
    /// Send one message.
    fn send<'a>(
        &'a self,
        request: &'a OutboundEmail,
    ) -> Pin<Box<dyn Future<Output = Result<SendReceipt, SendFailure>> + Send + 'a>>;
}

/// The Microsoft 365 Graph `sendMail` transport.
#[derive(Clone, Copy, Debug, Default)]
pub struct GraphEmailTransport;

impl EmailTransport for GraphEmailTransport {
    fn send<'a>(
        &'a self,
        request: &'a OutboundEmail,
    ) -> Pin<Box<dyn Future<Output = Result<SendReceipt, SendFailure>> + Send + 'a>> {
        Box::pin(async move { self.deliver(request).await })
    }
}

impl GraphEmailTransport {
    async fn deliver(&self, request: &OutboundEmail) -> Result<SendReceipt, SendFailure> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|error| SendFailure {
                status: None,
                detail: format!("client: {error}"),
            })?;
        let url = format!(
            "{}/users/{}/sendMail",
            request.api_base.trim_end_matches('/'),
            request.from_address
        );
        let (content_type, content) = match &request.html_body {
            Some(html) => ("HTML", html.as_str()),
            None => ("Text", request.text_body.as_str()),
        };
        let mut message = json!({
            "subject": request.subject,
            "body": {"contentType": content_type, "content": content},
            "toRecipients": [{"emailAddress": {"address": request.to_address}}],
            "from": {"emailAddress": {"address": request.from_address, "name": request.from_name}},
        });
        if let Some(reply_to) = &request.reply_to {
            message["replyTo"] = json!([{"emailAddress": {"address": reply_to}}]);
        }
        let payload = json!({"message": message, "saveToSentItems": true});
        let response = client
            .post(&url)
            .bearer_auth(&request.access_token)
            .json(&payload)
            .send()
            .await
            .map_err(|error| SendFailure {
                status: None,
                detail: format!("transport: {error}"),
            })?;
        let status = response.status().as_u16();
        let body = response.text().await.unwrap_or_default();
        if !(200..300).contains(&status) {
            let snippet: String = body.chars().take(512).collect();
            return Err(SendFailure {
                status: Some(status),
                detail: format!("Microsoft Graph answered {status}: {snippet}"),
            });
        }
        let provider_message_id = serde_json::from_str::<Value>(&body)
            .ok()
            .and_then(|value| value.get("id").and_then(Value::as_str).map(str::to_owned));
        Ok(SendReceipt {
            provider_message_id,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct SenderRow {
    id: Uuid,
    provider: String,
    from_address: String,
    from_name: String,
    reply_to: Option<String>,
    sending_domain: String,
    api_base: String,
    credential_secret_id: Uuid,
    is_active: bool,
}

/// Send one governed email through the tenant's Microsoft 365 sender.
#[crate::action(
    name = "email.send",
    version = 1,
    kind = "internal",
    scopes = ["messages:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "send",
    confirm = "none",
    tenancy = "tenant"
)]
async fn email_send(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EmailSendIn,
) -> Result<HandlerOutput<EmailSendOut>, ActionError> {
    let action = "email.send";
    let to = normalize_address(&input.to, "to")?;
    let subject = input.subject.trim();
    if subject.is_empty() || subject.len() > 998 {
        return Err(invalid(
            "subject",
            "invalid_value",
            "subject must be 1–998 non-blank characters",
        ));
    }
    let subject = subject.to_owned();
    if input.body.trim().is_empty() {
        return Err(invalid("body", "required", "the body must not be empty"));
    }
    if input.body.len() > 256 * 1024 {
        return Err(invalid(
            "body",
            "too_large",
            "the text body must be at most 256 KiB",
        ));
    }
    if let Some(html) = &input.html_body
        && html.len() > 512 * 1024
    {
        return Err(invalid(
            "html_body",
            "too_large",
            "the HTML body must be at most 512 KiB",
        ));
    }
    let metadata = match &input.metadata {
        None => json!({}),
        Some(value @ Value::Object(_)) => {
            let bytes = serde_json::to_vec(value)
                .map(|bytes| bytes.len())
                .unwrap_or(usize::MAX);
            if bytes > 16 * 1024 {
                return Err(invalid(
                    "metadata",
                    "too_large",
                    "metadata must be at most 16 KiB when serialized",
                ));
            }
            value.clone()
        }
        Some(_) => {
            return Err(invalid(
                "metadata",
                "invalid_value",
                "metadata must be a JSON object",
            ));
        }
    };

    let sender_result: Result<Option<SenderRow>, sqlx::Error> =
        if let Some(sender_id) = input.sender_id {
            sqlx::query_as(
                "SELECT id, provider, from_address, from_name, reply_to, sending_domain,
                        api_base, credential_secret_id, is_active
                   FROM email_sender
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(sender_id)
            .fetch_optional(&mut *tx)
            .await
        } else {
            sqlx::query_as(
                "SELECT id, provider, from_address, from_name, reply_to, sending_domain,
                        api_base, credential_secret_id, is_active
                   FROM email_sender
                  WHERE tenant_id = $1 AND is_active = true
                  ORDER BY created_at, id
                  LIMIT 1",
            )
            .bind(ctx.tenant.as_uuid())
            .fetch_optional(&mut *tx)
            .await
        };
    let sender = sender_result.map_err(|error| {
        tracing::error!(%error, action, "read the email sender config");
        ActionError::internal()
    })?;
    let sender = sender.ok_or_else(|| {
        if input.sender_id.is_some() {
            ActionError::resource_not_found("email sender")
        } else {
            ActionError::new(
                422,
                "email_sender_not_configured",
                "this tenant has no active Microsoft 365 sender config",
            )
        }
    })?;
    if sender.provider.as_str() != MICROSOFT_365_PROVIDER {
        return Err(ActionError::new(
            422,
            "email_provider_unsupported",
            format!(
                "sender provider {:?} is not supported; v1 outbound uses {}",
                sender.provider, MICROSOFT_365_PROVIDER
            ),
        ));
    }
    if !sender.is_active {
        return Err(ActionError::new(
            422,
            "email_sender_inactive",
            "the named email sender config is inactive",
        ));
    }

    let from = sender.from_address.trim().to_ascii_lowercase();
    let sending_domain = sender.sending_domain.trim().to_ascii_lowercase();
    let from_domain = from
        .rsplit_once('@')
        .map(|(_, domain)| domain)
        .unwrap_or("");
    if from_domain.is_empty() || from_domain != sending_domain.as_str() {
        return Err(ActionError::new(
            422,
            "sender_domain_misaligned",
            format!(
                "From address {from} is not on sending domain {sending_domain}; {}",
                ALIGNMENT_EXPECTATION
            ),
        ));
    }
    let reply_to = match input
        .reply_to
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(raw) => Some(normalize_address(raw, "reply_to")?),
        None => sender
            .reply_to
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
    };

    let suppressed: Option<String> = sqlx::query_scalar(
        "SELECT reason FROM email_suppression WHERE tenant_id = $1 AND address = $2",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&to)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, action, "email.send: check suppression");
        ActionError::internal()
    })?;
    if let Some(reason) = suppressed {
        return Err(ActionError::new(
            422,
            "recipient_suppressed",
            format!("{to} is on the tenant's suppression list ({reason}); message not sent"),
        ));
    }

    let credential = store::secret::open_tx(&mut *tx, ctx.tenant, sender.credential_secret_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "email.send: open the sender credential");
            ActionError::new(
                503,
                "email_credential_unavailable",
                "the Microsoft 365 sender credential cannot be opened",
            )
        })?;
    let access_token = String::from_utf8(credential)
        .map_err(|_| {
            ActionError::new(
                422,
                "email_sender_unconfigured",
                "the sender credential is not a UTF-8 token",
            )
        })?
        .trim()
        .to_owned();
    if access_token.is_empty() {
        return Err(ActionError::new(
            422,
            "email_sender_unconfigured",
            "the sender credential is empty",
        ));
    }

    let outbound = OutboundEmail {
        api_base: sender.api_base.clone(),
        access_token,
        from_address: from.clone(),
        from_name: sender.from_name.clone(),
        reply_to: reply_to.clone(),
        to_address: to.clone(),
        subject: subject.clone(),
        text_body: input.body.clone(),
        html_body: input.html_body.clone(),
    };
    let transport = GraphEmailTransport;
    let receipt = transport.send(&outbound).await.map_err(|failure| {
        tracing::warn!(
            status = ?failure.status,
            action,
            "email.send: Microsoft 365 send failed"
        );
        ActionError::new(
            502,
            "email_send_failed",
            format!(
                "the Microsoft 365 sender refused the message: {}",
                failure.detail
            ),
        )
    })?;

    let alignment = EmailAlignmentOut {
        spf_domain: sending_domain.clone(),
        dkim_domain: sending_domain.clone(),
        dmarc_domain: sending_domain,
        expectation: ALIGNMENT_EXPECTATION.to_owned(),
    };
    let alignment_value = serde_json::to_value(&alignment).unwrap_or(Value::Null);

    let (id, created_at): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO email_send
             (tenant_id, sender_id, to_address, subject, body_text, body_html,
              provider_message_id, alignment, metadata)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING id, created_at",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(sender.id)
    .bind(&to)
    .bind(&subject)
    .bind(&input.body)
    .bind(input.html_body.as_deref())
    .bind(receipt.provider_message_id.as_deref())
    .bind(&alignment_value)
    .bind(&metadata)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, action, "email.send: record the send");
        ActionError::internal()
    })?;

    store::usage::record_usage_tx(&mut *tx, ctx.tenant, EMAIL_USAGE_KIND, &id.to_string(), 1)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "email.send: record usage");
            ActionError::internal()
        })?;

    Ok(HandlerOutput::created(EmailSendOut {
        id,
        sender_id: sender.id,
        from,
        to,
        subject,
        provider: sender.provider,
        provider_message_id: receipt.provider_message_id,
        created_at,
        alignment,
    }))
}
