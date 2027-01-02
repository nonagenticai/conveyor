#![forbid(unsafe_code)]
//! Connector administration: kinds, bindings, the authorization matrix, and the Telegram
//! transport (S06 §5.2, S06d).
//!
//! The binding is per `(tenant, channel_kind, route_key)` and holds **non-secret** config plus
//! the **names** of sealed tenant secrets. `channels.bind` validates the config against the
//! connector's own schema and refuses a name that does not exist, so a binding is usable when it
//! is created rather than failing at the first message. `channels.kinds` exposes the same schema
//! to the web UI: onboarding a gateway that speaks the JSON envelope is a binding, not a deploy.
//!
//! `channels.policy_*` is the tenant-admin's grant matrix. It mirrors `roles.policy_*`: absent
//! row = compiled default, the stored set is exactly what the admin submitted. The machine floor
//! (`machine_forbidden`) is enforced here as a refusal to store, and again at invocation, so a
//! stored row can never widen a channel past it.
//!
//! **The Telegram send lives here, not in the worker.** It is an HTTP call with a deadline,
//! exactly like [`crate::board::webhooks::deliver_once`], and keeping it beside the channel
//! actions means the Bot API's wire shape has one owner.

use std::collections::BTreeMap;
use std::time::Duration;

use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::channel::{ChannelBindingRecord, NewChannelBinding};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::channel::{command, connectors};
use crate::invoke::{ActionError, HandlerCtx};
use crate::service_endpoint::destination;
use crate::service_endpoint::probe::{ClientError, guarded_client};
use crate::spec::{ActionKind, HandlerOutput};

use super::invalid;
use super::views::{
    ChannelBindIn, ChannelBindingAdminOut, ChannelBindingOut, ChannelGetIn, ChannelIdentityOut,
    ChannelKindOut, ChannelKindsOut, ChannelListIn, ChannelListOut, ChannelPolicyAction,
    ChannelPolicyBinding, ChannelPolicyChannel, ChannelPolicyEntryIn, ChannelPolicyGroup,
    ChannelPolicyResetIn, ChannelPolicySetIn, ChannelPolicyView, ChannelTestIn, ChannelTestOut,
    ChannelUnbindIn, ChannelWebhookHealthOut, ChannelWebhookRepairIn, ChannelWebhookRepairOut,
};

/// The Bot API base the transport posts to unless a binding config overrides it.
pub const DEFAULT_TELEGRAM_API_BASE: &str = connectors::telegram::DEFAULT_API_BASE;

/// How long one Telegram Bot API request may take before the attempt is a failure.
pub const TELEGRAM_SEND_TIMEOUT: Duration = Duration::from_secs(10);

/// The longest Telegram `description` echoed into `delivery.last_error`.
pub const TELEGRAM_ERROR_CHARS: usize = 200;

/// Telegram's `sendMessage` text limit, in UTF-16 code units.
pub const TELEGRAM_MESSAGE_LIMIT: usize = 4096;

/// How many attempts one chunk may make on a 429/5xx answer.
pub const TELEGRAM_SEND_ATTEMPTS: usize = 3;

/// The largest `retry_after` the send will sleep through; a longer one is returned as a
/// retryable failure so the delivery's own backoff retries it later.
pub const TELEGRAM_MAX_RETRY_AFTER_SECS: u64 = 30;

/// How long the public-route check of `channels.webhook_repair` may take, both requests together.
const WEBHOOK_ROUTE_TIMEOUT: Duration = Duration::from_secs(5);

// ── kinds ───────────────────────────────────────────────────────────────────────────────

/// The connector kinds this build serves, with the schema and defaults the UI renders.
#[crate::action(
    name = "channels.kinds",
    version = 1,
    kind = "internal",
    scopes = ["channels:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn channels_kinds(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    _input: crate::views::EmptyIn,
) -> Result<ChannelKindsOut, ActionError> {
    Ok(ChannelKindsOut {
        kinds: connectors::all().iter().map(kind_out).collect(),
    })
}

fn kind_out(spec: &connectors::ConnectorSpec) -> ChannelKindOut {
    ChannelKindOut {
        kind: spec.kind.to_owned(),
        label: spec.label.to_owned(),
        can_send: spec.capabilities.can_send,
        can_receive: spec.capabilities.can_receive,
        identity: match spec.capabilities.identity {
            connectors::Identity::Provisioned => "provisioned",
            connectors::Identity::Credential => "credential",
            connectors::Identity::Human => "human",
        }
        .to_owned(),
        config_schema: serde_json::to_value((spec.config_schema)()).unwrap_or(Value::Null),
        secret_fields: spec.secret_fields.iter().map(|s| (*s).to_owned()).collect(),
        default_actions: spec
            .default_actions
            .iter()
            .map(|s| (*s).to_owned())
            .collect(),
        instructions: spec.instructions.to_owned(),
    }
}

// ── bindings ────────────────────────────────────────────────────────────────────────────

/// Bind one connector route to the calling tenant.
///
/// The upsert is keyed on `(tenant_id, channel_kind, route_key)`, so a replayed bind replaces
/// the config and stays one row. The config is validated by the connector's own schema, every
/// declared secret **name** is checked to exist, and a provisioned kind gets its per-tenant
/// service identity in the same transaction.
#[crate::action(
    name = "channels.bind",
    version = 1,
    kind = "internal",
    scopes = ["channels:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn channels_bind(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ChannelBindIn,
) -> Result<ChannelBindingAdminOut, ActionError> {
    let action = "channels.bind";
    ensure_own_tenant(action, input.tenant_id, ctx.tenant)?;
    let Some(spec) = connectors::find(&input.channel_kind) else {
        return Err(invalid(
            "channel_kind",
            "invalid_value",
            format!(
                "unknown connector kind {:?}; this build serves {}",
                input.channel_kind,
                connectors::all()
                    .iter()
                    .map(|c| c.kind)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
    };
    let mut config = input.config.unwrap_or_else(empty_object);
    (spec.validate)(&config).map_err(|detail| {
        invalid(
            "config",
            "invalid_value",
            format!("{}: {detail}", input.channel_kind),
        )
    })?;
    for name in connectors::secret_names(spec, &config) {
        let exists = store::secret::exists_named_tx(&mut *tx, ctx.tenant, &name)
            .await
            .map_err(|error| store_error(error, action))?;
        if !exists {
            return Err(invalid(
                "config",
                "secret_not_found",
                format!(
                    "the secret {name:?} does not exist in this tenant; create it first in Secrets"
                ),
            ));
        }
    }
    // A Telegram binding proves its bot token with `getMe` and records the bot id as
    // `external_id`; the unique index on (telegram, external_id) then keeps one active binding
    // per bot across every tenant.
    let mut telegram_bot_id: Option<String> = None;
    if spec.kind == conveyor_domain::channel::TELEGRAM {
        let telegram = connectors::telegram::parse_config(&config).map_err(|detail| {
            invalid(
                "config",
                "invalid_value",
                format!("{}: {detail}", input.channel_kind),
            )
        })?;
        let secrets = connectors::resolve_secrets_tx(&mut *tx, ctx.tenant, spec, &config)
            .await
            .map_err(|error| {
                tracing::warn!(%error, action, "resolve the telegram binding secrets");
                ActionError::new(
                    422,
                    "channel_secret_unreadable",
                    format!("{action}: the binding's named secrets could not be read"),
                )
            })?;
        let token = secrets
            .get(&telegram.bot_token_secret)
            .cloned()
            .unwrap_or_default();
        if !store::secret::is_raw_bearer(&token) {
            return Err(ActionError::new(
                422,
                "telegram_bot_invalid",
                format!("{action}: the bot token secret is not a raw token"),
            ));
        }
        let api_base = telegram
            .api_base
            .as_deref()
            .unwrap_or(DEFAULT_TELEGRAM_API_BASE);
        let identity = telegram_get_me(api_base, &token)
            .await
            .map_err(|error| telegram_error(action, "telegram_bot_invalid", error))?;
        config["external_id"] = json!(identity.id);
        telegram_bot_id = Some(identity.id);
    }
    if spec.capabilities.identity == connectors::Identity::Provisioned {
        store::channel::ensure_service_account_tx(&mut *tx, ctx.tenant, spec.kind)
            .await
            .map_err(|error| store_error(error, action))?;
    }
    let binding = store::channel::upsert_binding_tx(
        &mut *tx,
        ctx.tenant,
        &NewChannelBinding {
            channel_kind: input.channel_kind,
            route_key: input.route_key,
            config,
            active: true,
        },
    )
    .await
    .map_err(|error| {
        if let store::ChannelStoreError::Database(database) = &error
            && let Some(bot_id) = telegram_bot_id.as_deref()
            && let Some(named) = telegram_bot_conflict(database, action, bot_id)
        {
            return named;
        }
        channel_error(error, action)
    })?;
    binding_admin_out(&mut *tx, ctx.tenant, &binding).await
}

/// Read one binding.
#[crate::action(
    name = "channels.get",
    version = 1,
    kind = "internal",
    scopes = ["channels:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn channels_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ChannelGetIn,
) -> Result<ChannelBindingAdminOut, ActionError> {
    let binding = store::channel::get_binding_tx(&mut *tx, ctx.tenant, input.binding_id)
        .await
        .map_err(|error| store_error(error, "channels.get"))?
        .ok_or_else(|| ActionError::resource_not_found("such channel binding"))?;
    binding_admin_out(&mut *tx, ctx.tenant, &binding).await
}

/// Every binding of the tenant.
#[crate::action(
    name = "channels.list",
    version = 1,
    kind = "internal",
    scopes = ["channels:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn channels_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: ChannelListIn,
) -> Result<ChannelListOut, ActionError> {
    let rows = store::channel::list_bindings_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, "channels.list"))?;
    let mut bindings = Vec::with_capacity(rows.len());
    for row in &rows {
        bindings.push(binding_admin_out(&mut *tx, ctx.tenant, row).await?);
    }
    Ok(ChannelListOut { bindings })
}

/// `channels.unbind`'s approval target: what the gate authorises, computed from the input alone.
fn target_channels_unbind(input: &ChannelUnbindIn) -> Result<String, String> {
    Ok(format!(
        "channel/{}/{}/{}/unbind",
        input.tenant_id, input.channel_kind, input.route_key
    ))
}

/// Remove one channel route from the calling tenant.
#[crate::action(
    name = "channels.unbind",
    version = 1,
    kind = "internal",
    scopes = ["channels:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_channels_unbind",
)]
async fn channels_unbind(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ChannelUnbindIn,
) -> Result<HandlerOutput<()>, ActionError> {
    let action = "channels.unbind";
    ensure_own_tenant(action, input.tenant_id, ctx.tenant)?;
    let deleted = store::channel::delete_binding_tx(
        &mut *tx,
        ctx.tenant,
        &input.channel_kind,
        &input.route_key,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    if !deleted {
        return Err(ActionError::resource_not_found("channel binding"));
    }
    Ok(HandlerOutput::no_content(()))
}

/// Queue one test message through a binding's real transport.
///
/// The test is the delivery itself: the row is sent by the ordinary `delivery.send` job, so the
/// UI proves the whole path (config, secret, adapter) rather than a bypass that could succeed
/// while the real path fails.
#[crate::action(
    name = "channels.test",
    version = 1,
    kind = "internal",
    scopes = ["channels:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn channels_test(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ChannelTestIn,
) -> Result<ChannelTestOut, ActionError> {
    let action = "channels.test";
    let binding = store::channel::get_binding_tx(&mut *tx, ctx.tenant, input.binding_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such channel binding"))?;
    let Some(spec) = connectors::find(&binding.channel_kind) else {
        return Err(ActionError::new(
            409,
            "channel_unavailable",
            format!(
                "{action}: this build does not serve connector kind {:?}",
                binding.channel_kind
            ),
        ));
    };
    if !spec.capabilities.can_send {
        return Err(ActionError::new(
            422,
            "channel_sendless",
            format!(
                "{action}: connector kind {:?} does not send; its interactions are read through \
                 the app itself",
                binding.channel_kind
            ),
        ));
    }
    if !binding.active {
        return Err(ActionError::new(
            409,
            "channel_inactive",
            format!("{action}: the binding is inactive"),
        ));
    }
    let message = store::delivery::insert_message_tx(
        &mut *tx,
        ctx.tenant,
        &store::delivery::NewMessage {
            channel_kind: binding.channel_kind.clone(),
            sender_id: None,
            kind: "channel-test".to_owned(),
            body: "Conveyor connector test: this binding is configured correctly.".to_owned(),
            meta: json!({ "binding_id": binding.id }),
            correlation_id: None,
        },
    )
    .await
    .map_err(|error| delivery_error(error, action))?;
    let recipient = format!("binding:{}", binding.id);
    let inserted = store::delivery::insert_delivery_tx(
        &mut *tx,
        ctx.tenant,
        &store::delivery::NewDelivery::new(message.id, &binding.channel_kind, &recipient),
    )
    .await
    .map_err(|error| delivery_error(error, action))?;
    store::delivery::enqueue_delivery_send_tx(&mut *tx, ctx.tenant, inserted.delivery.id, None)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(ChannelTestOut {
        message_id: message.id.to_string(),
        delivery_id: inserted.delivery.id.to_string(),
    })
}

/// Register a Telegram binding's webhook and report its health.
///
/// The token is validated with `getMe` (and the bot id recorded as `external_id`), the binding's
/// public webhook URL is proved to reach this binding and registered with `setWebhook` using the
/// incoming secret as Telegram's `secret_token`, and `getWebhookInfo` reports what Telegram
/// actually holds.
#[crate::action(
    name = "channels.webhook_repair",
    version = 1,
    kind = "internal",
    scopes = ["channels:write"],
    idempotent = false,
    timeout_ms = 45000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn channels_webhook_repair(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ChannelWebhookRepairIn,
) -> Result<ChannelWebhookRepairOut, ActionError> {
    let action = "channels.webhook_repair";
    let binding = store::channel::get_binding_tx(&mut *tx, ctx.tenant, input.binding_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such channel binding"))?;
    if binding.channel_kind != conveyor_domain::channel::TELEGRAM {
        return Err(ActionError::new(
            422,
            "channel_kind_unsupported",
            format!("{action}: only a telegram binding has a webhook to repair"),
        ));
    }
    if !binding.active {
        return Err(ActionError::new(
            409,
            "channel_inactive",
            format!("{action}: the binding is inactive"),
        ));
    }
    let Some(spec) = connectors::find(&binding.channel_kind) else {
        return Err(ActionError::new(
            409,
            "channel_unavailable",
            format!(
                "{action}: this build does not serve connector kind {:?}",
                binding.channel_kind
            ),
        ));
    };
    let secrets = connectors::resolve_secrets_tx(&mut *tx, ctx.tenant, spec, &binding.config)
        .await
        .map_err(|error| {
            tracing::warn!(%error, action, binding = %binding.id, "resolve the telegram binding secrets");
            ActionError::new(
                422,
                "channel_secret_missing",
                format!("{action}: the binding's named secrets could not be resolved"),
            )
        })?;
    let telegram = connectors::telegram::parse_config(&binding.config).map_err(|detail| {
        ActionError::new(422, "channel_config_invalid", format!("{action}: {detail}"))
    })?;
    let token = secrets
        .get(&telegram.bot_token_secret)
        .cloned()
        .unwrap_or_default();
    if !store::secret::is_raw_bearer(&token) {
        return Err(ActionError::new(
            422,
            "telegram_bot_invalid",
            format!("{action}: the bot token secret is not a raw token"),
        ));
    }
    let api_base = telegram
        .api_base
        .as_deref()
        .unwrap_or(DEFAULT_TELEGRAM_API_BASE);
    let identity = telegram_get_me(api_base, &token)
        .await
        .map_err(|error| telegram_error(action, "telegram_bot_invalid", error))?;
    if let Some(existing) = telegram.external_id.as_deref()
        && existing != identity.id
    {
        return Err(ActionError::new(
            422,
            "telegram_bot_mismatch",
            format!(
                "{action}: the token belongs to bot {} but the binding records {existing}",
                identity.id
            ),
        ));
    }
    // Persist the learned bot identity; the global unique index refuses another active
    // binding of the same bot.
    let mut config = binding.config.clone();
    config["external_id"] = json!(identity.id);
    let updated = store::channel::upsert_binding_tx(
        &mut *tx,
        ctx.tenant,
        &NewChannelBinding {
            channel_kind: binding.channel_kind.clone(),
            route_key: binding.route_key.clone(),
            config,
            active: binding.active,
        },
    )
    .await
    .map_err(|error| {
        if let store::ChannelStoreError::Database(database) = &error
            && let Some(named) = telegram_bot_conflict(database, action, &identity.id)
        {
            return named;
        }
        channel_error(error, action)
    })?;

    let incoming_secret = secrets
        .get(&telegram.incoming_secret)
        .cloned()
        .unwrap_or_default();
    validate_webhook_secret(&incoming_secret).map_err(|reason| {
        ActionError::new(
            422,
            "telegram_webhook_secret_invalid",
            format!("{action}: {reason}"),
        )
    })?;
    let raw_public_base = telegram
        .public_base_url
        .as_deref()
        .unwrap_or(connectors::telegram::DEFAULT_PUBLIC_BASE);
    let public_base = validate_public_base_url(raw_public_base).map_err(|reason| {
        ActionError::new(
            422,
            "channel_public_base_invalid",
            format!("{action}: {reason}"),
        )
    })?;
    let webhook_path = telegram_webhook_path(updated.id);
    let webhook_url = format!("{public_base}{webhook_path}");
    let route_url = format!("{}{webhook_path}", route_base(&public_base, api_base));
    verify_webhook_route(action, &route_url, &incoming_secret).await?;
    telegram_set_webhook(api_base, &token, &webhook_url, &incoming_secret)
        .await
        .map_err(|error| telegram_error(action, "telegram_webhook_invalid", error))?;
    let info = telegram_get_webhook_info(api_base, &token)
        .await
        .map_err(|error| telegram_error(action, "telegram_webhook_invalid", error))?;
    let healthy =
        info.url.as_deref() == Some(webhook_url.as_str()) && info.last_error_message.is_none();
    Ok(ChannelWebhookRepairOut {
        binding_id: updated.id.to_string(),
        external_id: identity.id,
        bot_username: identity.username,
        webhook_url,
        set_webhook: true,
        webhook_info: ChannelWebhookHealthOut {
            url: info.url,
            pending_update_count: info.pending_update_count,
            last_error_date: info.last_error_date,
            last_error_message: info.last_error_message,
            healthy,
        },
    })
}

/// Prove that the public webhook URL reaches this binding before Telegram is pointed at it.
///
/// The channel ingress acknowledges a binding it has no route for with `200` and drops the update,
/// so an unrouted webhook would look healthy while every message is lost. An empty update (a no-op
/// for the inbound route, with no `update_id` to de-duplicate) is posted twice: unsigned, which a
/// routed binding refuses with `401`, then with the binding's incoming secret, which only this
/// binding's inbound route accepts with `200`. The secret is sent only after the unsigned refusal,
/// and to the URL Telegram would send it to. Every other answer, a redirect, a transport failure
/// or a timeout refuses the repair.
async fn verify_webhook_route(action: &str, url: &str, secret: &str) -> Result<(), ActionError> {
    let check = async {
        let client = guarded_client(url, Some(WEBHOOK_ROUTE_TIMEOUT))
            .await
            .map_err(|error| match error {
                ClientError::Refused(refusal) => {
                    format!("{}: {}", refusal.reason_code, refusal.detail)
                }
                ClientError::Unreachable(detail) => detail,
            })?;
        let unsigned = post_empty_update(&client, url, None).await?;
        if unsigned != 401 {
            return Ok::<(u16, Option<u16>), String>((unsigned, None));
        }
        let signed = post_empty_update(&client, url, Some(secret)).await?;
        Ok((unsigned, Some(signed)))
    };
    let answers = tokio::time::timeout(WEBHOOK_ROUTE_TIMEOUT, check)
        .await
        .unwrap_or_else(|_| Err(format!("no answer within {WEBHOOK_ROUTE_TIMEOUT:?}")));
    let unrouted = |reason: &str| {
        ActionError::new(
            409,
            "channel_webhook_unrouted",
            format!(
                "{action}: {reason}; add this binding's route to the channel ingress, then \
                 repair again. The webhook was not changed"
            ),
        )
    };
    let unverified = |reason: String| {
        ActionError::new(
            503,
            "channel_webhook_unverified",
            format!(
                "{action}: the public webhook URL could not be verified ({reason}). The webhook \
                 was not changed"
            ),
        )
    };
    match answers {
        Ok((401, Some(200))) => Ok(()),
        Ok((200, _)) => Err(unrouted(
            "the public webhook URL acknowledges updates without delivering them to this binding",
        )),
        Ok((401, Some(401))) => Err(unrouted(
            "the public webhook URL refuses this binding's incoming secret, so it reaches \
             something else",
        )),
        Ok((unsigned, signed)) => Err(unverified(format!(
            "it answered {}",
            signed.unwrap_or(unsigned)
        ))),
        Err(reason) => Err(unverified(reason)),
    }
}

/// POST one empty update, with the secret-token header when `secret` is given; the answer's status.
async fn post_empty_update(
    client: &reqwest::Client,
    url: &str,
    secret: Option<&str>,
) -> Result<u16, String> {
    let mut request = client.post(url).json(&json!({}));
    if let Some(secret) = secret {
        request = request.header(connectors::telegram::SECRET_TOKEN_HEADER, secret);
    }
    request
        .send()
        .await
        .map(|response| response.status().as_u16())
        .map_err(|error| format!("the request failed: {}", error.without_url()))
}

/// The origin the route check calls: the public origin being registered. Only a test or debug build
/// with the loopback hatch open, whose Bot API is itself a loopback stub, asks that stub instead,
/// so no test calls a real public host.
fn route_base<'a>(public_base: &'a str, api_base: &'a str) -> &'a str {
    if destination::loopback_hatch_enabled() && api_base.starts_with("http://127.0.0.1:") {
        api_base.trim_end_matches('/')
    } else {
        public_base
    }
}

/// Telegram's `secret_token` must be 16–256 characters from `[A-Za-z0-9_-]`.
fn validate_webhook_secret(secret: &str) -> Result<(), String> {
    if secret.chars().count() < connectors::telegram::MIN_WEBHOOK_SECRET_CHARS {
        return Err(format!(
            "the incoming secret must be at least {} characters for Telegram's secret_token",
            connectors::telegram::MIN_WEBHOOK_SECRET_CHARS
        ));
    }
    if secret.chars().count() > 256 {
        return Err("the incoming secret must be at most 256 characters".to_owned());
    }
    if !secret
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
    {
        return Err(
            "the incoming secret may contain only letters, digits, '_' and '-' for Telegram's \
             secret_token"
                .to_owned(),
        );
    }
    Ok(())
}

/// A Telegram binding's public base URL must be an `https` origin only: no userinfo, path,
/// query or fragment, and no loopback or in-cluster host. The webhook URL is built by
/// concatenating the origin with `/api/telegram/webhook/{id}`, so anything else would produce a
/// malformed or unreachable webhook.
fn validate_public_base_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    let url = reqwest::Url::parse(trimmed)
        .map_err(|error| format!("the public base URL is not a valid URL: {error}"))?;
    if url.scheme() != "https" {
        return Err("the public base URL must be an https origin".to_owned());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("the public base URL must not carry userinfo".to_owned());
    }
    if url.query().is_some() {
        return Err("the public base URL must not carry a query string".to_owned());
    }
    if url.fragment().is_some() {
        return Err("the public base URL must not carry a fragment".to_owned());
    }
    if url.path() != "/" && !url.path().is_empty() {
        return Err("the public base URL must be an origin with no path".to_owned());
    }
    let Some(host) = url.host_str() else {
        return Err("the public base URL must name a host".to_owned());
    };
    let host_bare = host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host);
    let host_lower = host_bare.trim_end_matches('.').to_ascii_lowercase();
    let loopback = host_lower == "localhost"
        || host_lower
            .parse::<std::net::IpAddr>()
            .is_ok_and(|address| address.is_loopback());
    let in_cluster = host_lower == "svc"
        || host_lower.ends_with(".svc")
        || host_lower.ends_with(".svc.cluster.local");
    if loopback || in_cluster {
        return Err(
            "the public base URL must be a public host, not loopback or in-cluster".to_owned(),
        );
    }
    Ok(trimmed.trim_end_matches('/').to_owned())
}

/// The admin projection of one binding, including secret presence (never a value).
async fn binding_admin_out(
    conn: &mut PgConnection,
    tenant: TenantId,
    binding: &ChannelBindingRecord,
) -> Result<ChannelBindingAdminOut, ActionError> {
    let spec = connectors::find(&binding.channel_kind);
    let mut secrets_set = BTreeMap::new();
    if let Some(spec) = spec {
        for name in connectors::secret_names(spec, &binding.config) {
            let exists = store::secret::exists_named_tx(&mut *conn, tenant, &name)
                .await
                .map_err(|error| store_error(error, "channels.bind"))?;
            secrets_set.insert(name, exists);
        }
    }
    Ok(ChannelBindingAdminOut {
        id: binding.id.to_string(),
        tenant_id: tenant.to_string(),
        channel_kind: binding.channel_kind.clone(),
        route_key: binding.route_key.clone(),
        config: binding.config.clone(),
        active: binding.active,
        inbound_url: spec
            .filter(|spec| spec.capabilities.can_receive)
            .map(|_| inbound_url(binding.id)),
        secrets_set,
    })
}

/// The generic inbound path the UI shows the operator.
pub fn inbound_url(binding_id: Uuid) -> String {
    format!("/api/channels/{binding_id}/inbound")
}

/// The path Telegram calls on the shared channel ingress, which forwards it to [`inbound_url`].
fn telegram_webhook_path(binding_id: Uuid) -> String {
    format!("/api/telegram/webhook/{binding_id}")
}

// ── the grant matrix ────────────────────────────────────────────────────────────────────

/// The tenant's channel authorization matrix: compiled defaults, stored overrides, and the
/// floor — in one document the screen renders.
#[crate::action(
    name = "channels.policy_get",
    version = 1,
    kind = "internal",
    scopes = ["channels:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn channels_policy_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: crate::views::EmptyIn,
) -> Result<ChannelPolicyView, ActionError> {
    policy_view(&mut *tx, ctx.tenant).await
}

/// Replace one machine kind's grant overrides.
#[crate::action(
    name = "channels.policy_set",
    version = 1,
    kind = "internal",
    scopes = ["channels:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn channels_policy_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ChannelPolicySetIn,
) -> Result<ChannelPolicyView, ActionError> {
    let spec = machine_kind(&input.channel_kind, "channels.policy_set")?;
    let mut entries: Vec<(&str, bool)> = Vec::with_capacity(input.entries.len());
    let mut seen = std::collections::BTreeSet::new();
    for ChannelPolicyEntryIn { action, allowed } in &input.entries {
        let Some(spec_action) = crate::registry().get(action) else {
            return Err(invalid(
                "action",
                "invalid_value",
                format!("unknown action {action:?}"),
            ));
        };
        if !seen.insert(spec_action.name.as_ref()) {
            return Err(invalid(
                "action",
                "duplicate",
                format!("{action:?} appears more than once in this submission"),
            ));
        }
        if let Some(reason) = denial(spec_action) {
            return Err(invalid(
                "action",
                "not_grantable",
                format!("{action:?} cannot be granted to a machine channel: {reason}"),
            ));
        }
        entries.push((spec_action.name.as_ref(), *allowed));
    }
    store::rbac::set_channel_policy_tx(&mut *tx, ctx.tenant, spec.kind, &entries)
        .await
        .map_err(|error| store_error(error, "channels.policy_set"))?;
    policy_view(&mut *tx, ctx.tenant).await
}

/// Delete one machine kind's overrides; the compiled defaults apply again.
#[crate::action(
    name = "channels.policy_reset",
    version = 1,
    kind = "internal",
    scopes = ["channels:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn channels_policy_reset(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ChannelPolicyResetIn,
) -> Result<ChannelPolicyView, ActionError> {
    let spec = machine_kind(&input.channel_kind, "channels.policy_reset")?;
    store::rbac::reset_channel_policy_tx(&mut *tx, ctx.tenant, spec.kind)
        .await
        .map_err(|error| store_error(error, "channels.policy_reset"))?;
    policy_view(&mut *tx, ctx.tenant).await
}

fn machine_kind(
    kind: &str,
    action: &str,
) -> Result<&'static connectors::ConnectorSpec, ActionError> {
    let Some(spec) = connectors::find(kind) else {
        return Err(invalid(
            "channel_kind",
            "invalid_value",
            format!("unknown connector kind {kind:?}"),
        ));
    };
    if spec.capabilities.identity == connectors::Identity::Human {
        return Err(invalid(
            "channel_kind",
            "invalid_value",
            format!("{action}: the web channel uses the human role policy, not channel grants"),
        ));
    }
    Ok(spec)
}

/// Why an action is closed to every machine channel, or `None` when it is grantable.
pub fn denial(spec: &crate::spec::ActionSpec) -> Option<&'static str> {
    if spec.kind == ActionKind::Workflow {
        return Some("workflow action");
    }
    // The whole MACHINE_DENIED_SCOPES list, through the same helper the runtime floor
    // (`ActionSpec::machine_forbidden`) calls, so the reporting path cannot understate the
    // floor: measured 2026-12-22, `lessons.review` reported `grantable=true denial=-` in the
    // admin matrix while the runtime refused the action (D36 requires a person's review).
    if spec
        .scopes
        .iter()
        .any(|scope| crate::channel::is_denied_scope(scope.as_str()))
    {
        return Some("human sign-off");
    }
    if crate::channel::is_denied_action(&spec.name) {
        return Some("person-only");
    }
    let resource = crate::channel::resource_of(&spec.name);
    if resource == "workflows" {
        return Some("workflow authoring");
    }
    if spec.tenancy == crate::spec::Tenancy::Platform {
        return Some("platform");
    }
    if crate::channel::is_denied_resource(resource) {
        return Some("administration");
    }
    None
}

async fn policy_view(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<ChannelPolicyView, ActionError> {
    let bindings = store::channel::list_bindings_tx(&mut *conn, tenant)
        .await
        .map_err(|error| store_error(error, "channels.policy_get"))?;
    let mut channels = Vec::new();
    for spec in connectors::machine_kinds() {
        let overrides = store::rbac::channel_policy_tx(conn, tenant, spec.kind)
            .await
            .map_err(|error| store_error(error, "channels.policy_get"))?;
        let kind_bindings: Vec<ChannelPolicyBinding> = bindings
            .iter()
            .filter(|binding| binding.channel_kind == spec.kind)
            .map(|binding| ChannelPolicyBinding {
                route_key: binding.route_key.clone(),
                active: binding.active,
                inbound_url: spec
                    .capabilities
                    .can_receive
                    .then(|| inbound_url(binding.id)),
            })
            .collect();
        let identity = match spec.capabilities.identity {
            connectors::Identity::Provisioned => {
                let found = store::channel::service_account_tx(&mut *conn, tenant, spec.kind)
                    .await
                    .map_err(|error| store_error(error, "channels.policy_get"))?;
                found.map(|user_id| ChannelIdentityOut {
                    user_id: user_id.to_string(),
                    subject: store::channel::service_subject(tenant, spec.kind),
                    display_name: format!("{} connector", spec.kind),
                })
            }
            connectors::Identity::Credential | connectors::Identity::Human => None,
        };
        channels.push(ChannelPolicyChannel {
            channel_kind: spec.kind.to_owned(),
            label: spec.label.to_owned(),
            bound: kind_bindings.iter().any(|binding| binding.active),
            bindings: kind_bindings,
            identity,
            groups: matrix(spec, &overrides),
        });
    }
    Ok(ChannelPolicyView { channels })
}

/// One machine channel kind's admin matrix, after the reporting floor.
pub fn matrix(
    connector: &connectors::ConnectorSpec,
    overrides: &BTreeMap<String, bool>,
) -> Vec<ChannelPolicyGroup> {
    let mut groups: BTreeMap<&'static str, Vec<ChannelPolicyAction>> = BTreeMap::new();
    for spec in crate::registry().iter() {
        if spec.kind == ActionKind::Workflow {
            continue;
        }
        let denial = denial(spec);
        let grantable = denial.is_none();
        let default = connector.default_actions.contains(&spec.name.as_ref());
        let overridden = overrides.contains_key(spec.name.as_ref());
        let allowed = grantable
            && overrides
                .get(spec.name.as_ref())
                .copied()
                .unwrap_or(default);
        groups
            .entry(crate::channel::resource_of(&spec.name))
            .or_default()
            .push(ChannelPolicyAction {
                action: spec.name.to_string(),
                default: grantable && default,
                allowed,
                overridden,
                grantable,
                denial: denial.map(str::to_owned),
            });
    }
    groups
        .into_iter()
        .map(|(resource, actions)| ChannelPolicyGroup {
            resource: resource.to_owned(),
            actions,
        })
        .collect()
}

// ── helpers ─────────────────────────────────────────────────────────────────────────────

/// S06 ships no cross-tenant binding path (CONTRACT §9): the body's tenant must be the
/// caller's, and anything else is refused before a row is read or written.
fn ensure_own_tenant(action: &str, named: Uuid, tenant: TenantId) -> Result<(), ActionError> {
    if named == tenant.as_uuid() {
        return Ok(());
    }
    Err(ActionError::new(
        403,
        "forbidden",
        format!(
            "{action}: a channel binding is written only in the caller's own tenant; \
             S06 ships no cross-tenant impersonation path"
        ),
    ))
}

fn empty_object() -> Value {
    Value::Object(serde_json::Map::new())
}

/// The original minimal projection, kept for callers that only need the row.
#[allow(dead_code)]
fn binding_out(tenant: TenantId, row: &ChannelBindingRecord) -> ChannelBindingOut {
    ChannelBindingOut {
        id: row.id.to_string(),
        tenant_id: tenant.to_string(),
        channel_kind: row.channel_kind.clone(),
        route_key: row.route_key.clone(),
        config: row.config.clone(),
        active: row.active,
    }
}

fn channel_error(error: store::ChannelStoreError, action: &str) -> ActionError {
    match error {
        store::ChannelStoreError::Parent(parent) => super::parent_error(parent, action),
        store::ChannelStoreError::Database(error) => store_error(error, action),
    }
}

fn delivery_error(error: store::delivery::DeliveryStoreError, action: &str) -> ActionError {
    tracing::error!(%error, action, "delivery store failure");
    ActionError::internal()
}

fn store_error(error: sqlx::Error, action: &str) -> ActionError {
    if let Some(database) = error.as_database_error()
        && database.is_unique_violation()
    {
        return ActionError::new(
            409,
            "conflict",
            format!("{action:?} would create a duplicate row in this tenant"),
        );
    }
    tracing::error!(%error, action, "store failure");
    ActionError::internal()
}

/// The global Telegram-bot uniqueness index (migration 0339).
const TELEGRAM_BOT_UNIQUENESS_INDEX: &str = "channel_binding_telegram_bot_uniqueness";

/// Map a violation of the global Telegram-bot index to a named 409 that names the bot id.
fn telegram_bot_conflict(error: &sqlx::Error, action: &str, bot_id: &str) -> Option<ActionError> {
    let database = error.as_database_error()?;
    if database.is_unique_violation()
        && database.constraint() == Some(TELEGRAM_BOT_UNIQUENESS_INDEX)
    {
        return Some(ActionError::new(
            409,
            "telegram_bot_already_bound",
            format!("{action}: Telegram bot {bot_id} is already bound to another active binding"),
        ));
    }
    None
}

/// The command help text for a channel authority; used by the inbound route.
pub fn help_text(authority: &conveyor_auth::ChannelAuthority) -> String {
    command::help_text(authority)
}

// ── the Telegram transport ──────────────────────────────────────────────────────────────

/// What one `sendMessage` attempt did.
#[derive(Clone, Debug)]
pub struct TelegramSendOutcome {
    /// True only for a 2xx answer from the Bot API.
    pub ok: bool,
    /// The HTTP status, when the API answered at all (a timeout has none).
    pub status_code: Option<u16>,
    /// Why the attempt failed, already safe to store in `delivery.last_error`.
    pub error: Option<String>,
}

/// Split a reply into chunks within Telegram's 4096 UTF-16-code-unit message limit.
///
/// A break prefers the last whitespace inside the chunk, never splits a scalar value (and so
/// never a surrogate pair), and preserves the original text apart from the chunk boundaries.
pub fn split_telegram_text(text: &str) -> Vec<String> {
    if text.is_empty() {
        return vec![String::new()];
    }
    let mut chunks = Vec::new();
    let mut current = String::new();
    let mut units = 0usize;
    let mut last_break: Option<usize> = None;
    for ch in text.chars() {
        let ch_units = ch.len_utf16();
        if units + ch_units > TELEGRAM_MESSAGE_LIMIT && !current.is_empty() {
            if let Some(split_at) = last_break.filter(|&byte| byte > 0 && byte < current.len()) {
                let rest = current.split_off(split_at);
                chunks.push(current);
                current = rest;
            } else {
                chunks.push(std::mem::take(&mut current));
            }
            if current.encode_utf16().count() + ch_units > TELEGRAM_MESSAGE_LIMIT
                && !current.is_empty()
            {
                chunks.push(std::mem::take(&mut current));
            }
            units = current.encode_utf16().count();
            last_break = current
                .char_indices()
                .filter_map(|(index, c)| c.is_whitespace().then_some(index + c.len_utf8()))
                .next_back();
        }
        current.push(ch);
        units += ch_units;
        if ch.is_whitespace() {
            last_break = Some(current.len());
        }
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

/// One Bot API method call's failure, with the token URL already stripped.
#[derive(Clone, Debug)]
pub struct TelegramCallError {
    /// The HTTP status, when Telegram answered at all.
    pub status: Option<u16>,
    /// A token-free description.
    pub detail: String,
    /// Telegram's `retry_after`, when present.
    pub retry_after: Option<u64>,
}

/// The `getMe` bot identity.
#[derive(Clone, Debug)]
pub struct TelegramBotIdentity {
    /// The bot's numeric user id, as a string.
    pub id: String,
    /// The bot's `@username`, when reported.
    pub username: Option<String>,
}

/// The subset of `getWebhookInfo` this service reports.
#[derive(Clone, Debug, Default)]
pub struct TelegramWebhookInfo {
    /// The URL Telegram reports as registered.
    pub url: Option<String>,
    /// Updates still waiting for delivery.
    pub pending_update_count: i64,
    /// Unix timestamp of the last delivery error.
    pub last_error_date: Option<i64>,
    /// The last delivery error message.
    pub last_error_message: Option<String>,
}

fn telegram_http_client() -> Result<reqwest::Client, TelegramCallError> {
    reqwest::Client::builder()
        .timeout(TELEGRAM_SEND_TIMEOUT)
        .build()
        .map_err(|error| TelegramCallError {
            status: None,
            detail: format!(
                "the HTTP client could not be built: {}",
                error.without_url()
            ),
            retry_after: None,
        })
}

/// POST/GET one Bot API method. No error path echoes the URL or token.
async fn telegram_call(
    api_base: &str,
    token: &str,
    method: &str,
    payload: Option<&Value>,
) -> Result<Value, TelegramCallError> {
    if !conveyor_auth::url::is_secure_service_url(api_base) {
        return Err(TelegramCallError {
            status: None,
            detail: "the telegram api base is not https; refusing to send a bot token in \
                     cleartext"
                .to_owned(),
            retry_after: None,
        });
    }
    let client = telegram_http_client()?;
    let url = format!("{}/bot{token}/{method}", api_base.trim_end_matches('/'));
    let request = match payload {
        Some(body) => client.post(&url).json(body),
        None => client.get(&url),
    };
    let response = match tokio::time::timeout(TELEGRAM_SEND_TIMEOUT, request.send()).await {
        Err(_) => {
            return Err(TelegramCallError {
                status: None,
                detail: format!("the telegram api did not answer within {TELEGRAM_SEND_TIMEOUT:?}"),
                retry_after: None,
            });
        }
        Ok(Err(error)) => {
            return Err(TelegramCallError {
                status: None,
                detail: format!("the telegram api request failed: {}", error.without_url()),
                retry_after: None,
            });
        }
        Ok(Ok(response)) => response,
    };
    let status = response.status();
    let retry_header = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<u64>().ok());
    let text = response.text().await.unwrap_or_default();
    let parsed = serde_json::from_str::<Value>(&text).ok();
    if status.is_success()
        && parsed
            .as_ref()
            .and_then(|value| value.get("ok"))
            .and_then(Value::as_bool)
            == Some(true)
    {
        return Ok(parsed.unwrap_or(Value::Null));
    }
    let description = parsed
        .as_ref()
        .and_then(|value| value.get("description").and_then(Value::as_str))
        .unwrap_or_default()
        .chars()
        .take(TELEGRAM_ERROR_CHARS)
        .collect::<String>();
    let retry_after = parsed
        .as_ref()
        .and_then(|value| {
            value
                .pointer("/parameters/retry_after")
                .and_then(Value::as_u64)
        })
        .or(retry_header);
    let detail = if description.is_empty() {
        format!("the telegram api answered {status}")
    } else {
        format!("the telegram api answered {status}: {description}")
    };
    Err(TelegramCallError {
        status: Some(status.as_u16()),
        detail,
        retry_after,
    })
}

fn telegram_error(
    action: &str,
    refused_code: &'static str,
    error: TelegramCallError,
) -> ActionError {
    match error.status {
        Some(status) if (400..500).contains(&status) && status != 429 => {
            ActionError::new(422, refused_code, format!("{action}: {}", error.detail))
        }
        _ => ActionError::new(
            503,
            "telegram_api_unavailable",
            format!("{action}: {}", error.detail),
        ),
    }
}

/// Validate a bot token with `getMe` and return the bot identity.
pub async fn telegram_get_me(
    api_base: &str,
    token: &str,
) -> Result<TelegramBotIdentity, TelegramCallError> {
    let value = telegram_call(api_base, token, "getMe", None).await?;
    let result = value.get("result").cloned().unwrap_or(Value::Null);
    let id = result
        .get("id")
        .and_then(connectors::telegram::scalar_string)
        .ok_or_else(|| TelegramCallError {
            status: None,
            detail: "the telegram api getMe returned no bot id".to_owned(),
            retry_after: None,
        })?;
    let username = result
        .get("username")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Ok(TelegramBotIdentity { id, username })
}

/// Register `url` with Telegram, using the binding's incoming secret as `secret_token`.
pub async fn telegram_set_webhook(
    api_base: &str,
    token: &str,
    url: &str,
    secret_token: &str,
) -> Result<(), TelegramCallError> {
    let body = json!({
        "url": url,
        "secret_token": secret_token,
        "allowed_updates": ["message", "callback_query"],
        "drop_pending_updates": false,
    });
    telegram_call(api_base, token, "setWebhook", Some(&body))
        .await
        .map(|_| ())
}

/// Read `getWebhookInfo` health for the bot.
pub async fn telegram_get_webhook_info(
    api_base: &str,
    token: &str,
) -> Result<TelegramWebhookInfo, TelegramCallError> {
    let value = telegram_call(api_base, token, "getWebhookInfo", None).await?;
    let result = value.get("result").cloned().unwrap_or(Value::Null);
    Ok(TelegramWebhookInfo {
        url: result
            .get("url")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
        pending_update_count: result
            .get("pending_update_count")
            .and_then(Value::as_i64)
            .unwrap_or(0),
        last_error_date: result.get("last_error_date").and_then(Value::as_i64),
        last_error_message: result
            .get("last_error_message")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

/// POST one `sendMessage` to the Bot API, chunked at 4096 UTF-16 code units.
///
/// The request carries the message body and the binding's chat/topic references; the bot
/// token is a path segment, so **no failure path may echo the URL** — the error strings below
/// are built from `reqwest::Error::without_url()` and the API's own `description`, which is
/// what makes them safe to persist in `delivery.last_error`. A chunk that answers 429 or 5xx
/// is retried up to [`TELEGRAM_SEND_ATTEMPTS`] times, honouring `retry_after` (capped at
/// [`TELEGRAM_MAX_RETRY_AFTER_SECS`]); each attempt respects the 10 s request timeout.
pub async fn send_telegram_message(
    api_base: &str,
    token: &str,
    chat_id: &str,
    message_thread_id: Option<i64>,
    text: &str,
) -> TelegramSendOutcome {
    // The bot token is a PATH segment here, so the base must be an encrypted channel: an
    // `http` base would put the credential itself on the wire. Refuse before building the
    // URL rather than concatenate a scheme we cannot verify.
    if !conveyor_auth::url::is_secure_service_url(api_base) {
        return TelegramSendOutcome {
            ok: false,
            status_code: None,
            error: Some(
                "the telegram api base is not https; refusing to send a bot token in cleartext"
                    .to_owned(),
            ),
        };
    }
    let client = match reqwest::Client::builder()
        .timeout(TELEGRAM_SEND_TIMEOUT)
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            return TelegramSendOutcome {
                ok: false,
                status_code: None,
                error: Some(format!(
                    "the HTTP client could not be built: {}",
                    error.without_url()
                )),
            };
        }
    };
    let url = format!("{}/bot{token}/sendMessage", api_base.trim_end_matches('/'));
    let mut last_status = None;
    for chunk in split_telegram_text(text) {
        let mut body = serde_json::Map::new();
        body.insert("chat_id".to_owned(), json!(chat_id));
        body.insert("text".to_owned(), json!(chunk));
        if let Some(thread) = message_thread_id {
            body.insert("message_thread_id".to_owned(), json!(thread));
        }
        let mut attempt = 0;
        loop {
            attempt += 1;
            let outcome =
                tokio::time::timeout(TELEGRAM_SEND_TIMEOUT, client.post(&url).json(&body).send())
                    .await;
            match outcome {
                Err(_) => {
                    return TelegramSendOutcome {
                        ok: false,
                        status_code: None,
                        error: Some(format!(
                            "the telegram api did not answer within {TELEGRAM_SEND_TIMEOUT:?}"
                        )),
                    };
                }
                Ok(Err(error)) => {
                    return TelegramSendOutcome {
                        ok: false,
                        status_code: None,
                        error: Some(format!(
                            "the telegram api request failed: {}",
                            error.without_url()
                        )),
                    };
                }
                Ok(Ok(response)) => {
                    let status = response.status();
                    if status.is_success() {
                        last_status = Some(status.as_u16());
                        break;
                    }
                    let retry_header = response
                        .headers()
                        .get(reqwest::header::RETRY_AFTER)
                        .and_then(|value| value.to_str().ok())
                        .and_then(|value| value.trim().parse::<u64>().ok());
                    let response_body = response.text().await.unwrap_or_default();
                    let parsed = serde_json::from_str::<Value>(&response_body).ok();
                    let description = parsed
                        .as_ref()
                        .and_then(|value| value.get("description").and_then(Value::as_str))
                        .unwrap_or_default()
                        .chars()
                        .take(TELEGRAM_ERROR_CHARS)
                        .collect::<String>();
                    let retry_after = parsed
                        .as_ref()
                        .and_then(|value| {
                            value
                                .pointer("/parameters/retry_after")
                                .and_then(Value::as_u64)
                        })
                        .or(retry_header);
                    let detail = if description.is_empty() {
                        format!("the telegram api answered {status}")
                    } else {
                        format!("the telegram api answered {status}: {description}")
                    };
                    let retryable = status.as_u16() == 429 || status.is_server_error();
                    if retryable
                        && attempt < TELEGRAM_SEND_ATTEMPTS
                        && retry_after.is_none_or(|wait| wait <= TELEGRAM_MAX_RETRY_AFTER_SECS)
                    {
                        if let Some(wait) = retry_after.filter(|wait| *wait > 0) {
                            tokio::time::sleep(Duration::from_secs(wait)).await;
                        }
                        continue;
                    }
                    return TelegramSendOutcome {
                        ok: false,
                        status_code: Some(status.as_u16()),
                        error: Some(detail),
                    };
                }
            }
        }
    }
    TelegramSendOutcome {
        ok: true,
        status_code: last_status.or(Some(200)),
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mismatched_tenant_is_refused_before_any_write() {
        let tenant = TenantId::from_uuid(uuid::Uuid::now_v7()).expect("non-nil tenant");
        assert!(ensure_own_tenant("channels.bind", tenant.as_uuid(), tenant).is_ok());
        let other = uuid::Uuid::now_v7();
        let error = ensure_own_tenant("channels.bind", other, tenant).expect_err("refused");
        assert_eq!(error.status, 403);
    }

    #[test]
    fn the_inbound_path_names_the_binding() {
        let id = Uuid::now_v7();
        assert_eq!(inbound_url(id), format!("/api/channels/{id}/inbound"));
        assert_eq!(
            telegram_webhook_path(id),
            format!("/api/telegram/webhook/{id}")
        );
    }

    #[test]
    fn the_route_check_calls_the_public_origin_for_a_real_bot_api() {
        for api_base in [DEFAULT_TELEGRAM_API_BASE, "https://telegram.example.test"] {
            assert_eq!(
                route_base("https://channels.example.test", api_base),
                "https://channels.example.test"
            );
        }
    }

    #[tokio::test]
    async fn a_cleartext_telegram_base_is_refused_before_the_token_is_placed_in_a_url() {
        let outcome = send_telegram_message(
            "http://telegram.example.com",
            "bot-token",
            "42",
            None,
            "hello",
        )
        .await;
        assert!(!outcome.ok);
        assert_eq!(outcome.status_code, None, "no request was sent");
        let error = outcome.error.expect("a refusal reason");
        assert!(error.contains("not https"), "{error}");
        assert!(
            !error.contains("bot-token"),
            "the refusal must not echo the token"
        );
    }

    #[test]
    fn the_webhook_secret_and_public_base_validators_are_strict() {
        let max = "b".repeat(256);
        let too_long = "a".repeat(257);
        for valid in [
            "0123456789abcdef",          // exactly 16
            "A-Z_a-z-0-9_-secret-token", // allowed charset
            max.as_str(),
        ] {
            assert!(validate_webhook_secret(valid).is_ok(), "{valid:?}");
        }
        for invalid in [
            "",
            "short",
            "0123456789abcde",
            "0123456789abcdef!",
            "has space in secret",
            too_long.as_str(),
        ] {
            assert!(validate_webhook_secret(invalid).is_err(), "{invalid:?}");
        }

        assert_eq!(
            validate_public_base_url("https://conveyor.nonagentic.ai").expect("valid"),
            "https://conveyor.nonagentic.ai"
        );
        assert_eq!(
            validate_public_base_url("https://conveyor.example.test/").expect("valid"),
            "https://conveyor.example.test"
        );
        assert_eq!(
            validate_public_base_url("https://conveyor.example.test:8443").expect("valid"),
            "https://conveyor.example.test:8443"
        );
        for invalid in [
            "http://conveyor.example.test",
            "http://127.0.0.1:8080",
            "https://127.0.0.1",
            "https://[::1]",
            "https://localhost",
            "https://conveyor.svc",
            "https://conveyor.nonagentic.svc.cluster.local",
            "https://conveyor.example.test/api",
            "https://conveyor.example.test/path/",
            "https://conveyor.example.test/?x=1",
            "https://conveyor.example.test/#frag",
            "https://user:pass@conveyor.example.test",
            "https://user@conveyor.example.test",
            "conveyor.example.test",
            "ftp://conveyor.example.test",
        ] {
            assert!(
                validate_public_base_url(invalid).is_err(),
                "{invalid:?} must be refused"
            );
        }
    }
}
