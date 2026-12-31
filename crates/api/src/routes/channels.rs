//! `POST /api/channels/{binding_id}/inbound` — the one inbound path for every connector (S06d).
//!
//! This is a **channel callback**, not a bearer route: the connector authenticates with its
//! per-binding secret (from `channel_binding.config`, resolved from the sealed `secret` store),
//! so there is no `Caller` and no licence gate. The path names a binding, never a tenant; a
//! binding belongs to exactly one active tenant.
//!
//! The route does four things and nothing else: resolve the binding, ask the adapter to
//! authenticate and parse, hand the text/structured command to the shared grammar, and invoke
//! with the channel's service identity + tenant grants. **No authorization lives here** — the
//! same `invoke` gate the web and MCP use decides, so a reply cannot carry a capability the
//! tenant-admin did not grant.
//!
//! **Everything a well-formed-but-uninteresting update can do is `200`.** Telegram and most
//! gateways retry a non-2xx indefinitely, so a message for another chat, a no-op command or a
//! business refusal is acknowledged and dropped. Only a `5xx` asks for a retry, because only a
//! `5xx` means the action may not have been recorded. Unknown, inactive and wrong-kind bindings
//! answer the same `401` as a wrong secret, so the route is not a binding-existence oracle; a
//! per-binding token bucket answers `429` with `Retry-After`.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

use axum::Json;
use axum::body::Bytes;
use axum::extract::rejection::BytesRejection;
use axum::extract::{FromRequest, Path, Request, State};
use axum::http::StatusCode;
use conveyor_actions::channel::connectors;
use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::{ChannelAuthority, Role};
use conveyor_store as store;
use serde::Serialize;
use serde_json::{Value, json};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::{ApiError, ProblemDetail};
use crate::memory::{Claim, Holder, Unparsed};
use crate::state::AppState;

/// The transport limit of an inbound update. Telegram updates are small (64 KiB media is fetched
/// separately); a gateway's `{action, input}` envelope still fits comfortably.
pub const MAX_INBOUND_BODY_BYTES: usize = 256 * 1024;

/// The per-binding inbound token bucket: a burst of 20 updates, refilled at 2 per second.
pub const INBOUND_BUCKET_CAPACITY: f64 = 20.0;
/// Tokens added per second, per binding.
pub const INBOUND_REFILL_PER_SECOND: f64 = 2.0;

/// An in-process, per-binding token bucket for the inbound channel route.
///
/// A map entry is created on first use and pruned after 10 minutes of inactivity when the map
/// grows past a small bound, so an attacker probing random binding ids cannot grow it without
/// limit. The limiter is per process; a restart resets every bucket.
#[derive(Default)]
pub struct InboundRateLimiter {
    buckets: Mutex<HashMap<Uuid, Bucket>>,
}

struct Bucket {
    tokens: f64,
    updated: Instant,
}

impl InboundRateLimiter {
    /// A fresh limiter.
    pub fn new() -> Self {
        Self::default()
    }

    /// Consume one token for `binding_id`, or return the `Retry-After` seconds to wait.
    pub fn check(&self, binding_id: Uuid) -> Result<(), u64> {
        let now = Instant::now();
        let mut buckets = self
            .buckets
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if buckets.len() >= 4096 && !buckets.contains_key(&binding_id) {
            buckets.retain(|_, bucket| now.duration_since(bucket.updated).as_secs() < 600);
            if buckets.len() >= 4096 {
                // Probing thousands of distinct ids cannot grow memory without bound; a reset
                // under an active flood is preferable to an OOM.
                buckets.clear();
            }
        }
        let bucket = buckets.entry(binding_id).or_insert_with(|| Bucket {
            tokens: INBOUND_BUCKET_CAPACITY,
            updated: now,
        });
        let elapsed = now.duration_since(bucket.updated).as_secs_f64();
        bucket.tokens =
            (bucket.tokens + elapsed * INBOUND_REFILL_PER_SECOND).min(INBOUND_BUCKET_CAPACITY);
        bucket.updated = now;
        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            Ok(())
        } else {
            let wait = ((1.0 - bucket.tokens) / INBOUND_REFILL_PER_SECOND)
                .ceil()
                .max(1.0) as u64;
            Err(wait)
        }
    }
}

/// The framework's own refusal of a body, as a problem document.
fn unreadable(rejection: BytesRejection) -> ApiError {
    if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "update_too_large",
            format!("an update is limited to {MAX_INBOUND_BODY_BYTES} bytes"),
        );
    }
    ApiError::bad_request(rejection.body_text())
}

/// One inbound acknowledgement. Always `200` unless the platform must retry.
#[derive(Clone, Serialize, ToSchema)]
pub struct InboundAck {
    /// Always `true`: the update was consumed (it may have been a no-op).
    pub ok: bool,
    /// The invocation's status, when the reply reached an action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
}

/// One inbound connector callback.
#[utoipa::path(
    post,
    path = "/api/channels/{binding_id}/inbound",
    tag = "channels",
    params(("binding_id" = Uuid, Path, description = "The channel binding this route represents")),
    request_body = inline(Value),
    responses(
        (status = 200, description = "Consumed; an unrecognised reply is a no-op", body = InboundAck),
        (status = 401, description = "The per-binding inbound credential is missing or wrong", body = ProblemDetail),
        (status = 413, description = "The update body exceeds the inbound size limit", body = ProblemDetail),
        (status = 429, description = "The binding's inbound rate limit is exhausted", body = ProblemDetail),
        (status = 503, description = "The binding is not configured (secret or identity missing)", body = ProblemDetail)
    )
)]
pub async fn channel_inbound(
    State(state): State<AppState>,
    Path(binding_id): Path<Uuid>,
    claim: axum::Extension<Claim>,
    request: Request,
) -> Result<Json<InboundAck>, ApiError> {
    if let Err(retry_after) = state.channel_rate.check(binding_id) {
        tracing::warn!(binding = %binding_id, retry_after, "an inbound update exceeded the binding's rate limit");
        return Err(ApiError::too_many_requests(retry_after));
    }
    // Every unresolved binding (unknown, inactive, unknown kind, receive-less) answers the same
    // 401 as a wrong secret: the route must not be an existence oracle. The body is not read.
    let unauthorized =
        || ApiError::unauthorized("the channel inbound credential is missing or does not match");
    let Some((tenant, binding)) = store::channel::find_binding_by_id(&state.pool, binding_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, binding = %binding_id, "resolve the channel binding");
            ApiError::internal("the channel binding could not be read")
        })?
    else {
        tracing::info!(binding = %binding_id, "an inbound update named an unknown binding; refused without reading the body");
        return Err(unauthorized());
    };
    if !binding.active {
        tracing::info!(binding = %binding_id, "an inbound update named an inactive binding; refused without reading the body");
        return Err(unauthorized());
    }
    let Some(spec) = connectors::find(&binding.channel_kind) else {
        tracing::warn!(binding = %binding_id, kind = %binding.channel_kind, "this build does not serve the binding's connector kind");
        return Err(unauthorized());
    };
    if !spec.capabilities.can_receive {
        tracing::info!(binding = %binding_id, kind = %binding.channel_kind, "the connector does not receive; refused without reading the body");
        return Err(unauthorized());
    }

    // Resolve the binding's secrets and authenticate in one tenant-scoped read.
    let mut tx = store::begin_scoped(&state.pool, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "begin the inbound channel transaction");
            ApiError::internal("the channel binding could not be read")
        })?;
    let secrets = match connectors::resolve_secrets_tx(&mut tx, tenant, spec, &binding.config).await
    {
        Ok(secrets) => secrets,
        Err(error) => {
            tracing::error!(binding = %binding_id, %error, "resolve the connector secrets");
            return Err(ApiError::service_unavailable(
                "the channel binding is not fully configured; retry once it is",
            ));
        }
    };
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, "commit the inbound channel read");
        ApiError::internal("the channel binding could not be read")
    })?;
    if !(spec.authenticate)(request.headers(), &binding.config, &secrets) {
        return Err(unauthorized());
    }

    // Read only now that the caller is known.
    claim.attribute(Holder::Tenant(tenant.as_uuid()));
    let body = Bytes::from_request(request, &state)
        .await
        .map_err(unreadable)?;
    match claim.admit(&body) {
        Ok(()) => {}
        Err(Unparsed::NoRoom) => return Err(ApiError::overloaded()),
        // The gateway would send the same update again, so it is acknowledged like any other
        // update that cannot be read.
        Err(Unparsed::Values(detail)) => {
            tracing::warn!(binding = %binding_id, detail, "an inbound update was not read");
            return Ok(Json(ack(None)));
        }
    }
    let Some(inbound) = (spec.parse)(&body, &binding.config) else {
        tracing::info!(binding = %binding_id, "an inbound update was consumed as a no-op");
        return Ok(Json(ack(None)));
    };

    // The binding's sender allow-list gates EVERY inbound command, not only approvals. An
    // absent or empty allow-list admits nobody. A refusal is acknowledged (200) so the platform
    // does not retry, and the sender is told why when the channel can reply.
    if !(spec.sender_allowed)(&binding.config, inbound.sender_ref.as_deref()) {
        tracing::warn!(
            binding = %binding_id,
            sender = ?inbound.sender_ref,
            callback = inbound.callback,
            "an inbound update came from a sender outside the binding's allow-list"
        );
        let text = "refused 403 channel_sender_not_allowed: this sender is not on this \
                    binding's allow-list; no action was taken"
            .to_owned();
        reply(spec, &binding.config, &secrets, text, binding_id).await;
        return Ok(Json(ack(None)));
    }

    // A platform callback is parsed explicitly and allow-listed above; no connector consumes
    // callbacks yet, so it is a clean no-op recorded in the audit log.
    if inbound.callback {
        tracing::info!(
            binding = %binding_id,
            sender = ?inbound.sender_ref,
            update = ?inbound.idempotency_key,
            "a platform callback was authenticated and allow-listed; no callback consumer is configured, acknowledged as a no-op"
        );
        return Ok(Json(ack(None)));
    }

    // The tenant's current grants, read per message so a revocation applies immediately.
    let overrides = store::rbac::channel_policy_for(&state.pool, tenant, spec.kind)
        .await
        .map_err(|error| {
            tracing::error!(%error, binding = %binding_id, "read the channel grants");
            ApiError::internal("the channel authorization could not be read")
        })?;
    let authority = ChannelAuthority::new(spec.kind, inbound.sender_ref.clone(), overrides);

    let (action, input) = match resolve_command(&inbound, &authority) {
        Resolved::Invoke { action, input } => (action, input),
        Resolved::Help => {
            reply(
                spec,
                &binding.config,
                &secrets,
                conveyor_actions::channel::command::help_text(&authority),
                binding_id,
            )
            .await;
            return Ok(Json(ack(None)));
        }
        Resolved::NoOp => return Ok(Json(ack(None))),
    };

    // S06 §7 (W2): a decision-bearing command is attributed to the sender's mapped tenant
    // principal, never to the connector's service account — a machine named as the approver is
    // the attribution gap this closes. An unmapped or revoked sender is refused BEFORE the
    // invoke, so no decision row is written. Every other command still acts as the service
    // account; the channel grant set and the machine floor are unchanged, and `ctx.channel`
    // stays `Some` on this path, so an eval gate remains closed to every channel.
    let (actor_id, actor_kind) = if action == "approvals.decide" {
        let Some(principal) =
            (spec.sender_principal)(&binding.config, inbound.sender_ref.as_deref())
        else {
            let text = "refused 403 channel_sender_unmapped: this sender is not mapped to a \
                        tenant principal; no decision was recorded"
                .to_owned();
            reply(spec, &binding.config, &secrets, text, binding_id).await;
            return Ok(Json(ack(None)));
        };
        let mut tx = store::begin_scoped(&state.pool, tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, "begin the sender membership read");
                ApiError::internal("the channel identity could not be read")
            })?;
        let member = store::actions::member_get(&mut tx, principal)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the sender's membership");
                ApiError::internal("the channel identity could not be read")
            })?;
        tx.commit().await.map_err(|error| {
            tracing::error!(%error, "commit the sender membership read");
            ApiError::internal("the channel identity could not be read")
        })?;
        if member.is_none() {
            let text = "refused 403 channel_sender_revoked: this sender's tenant membership is \
                        not active; no decision was recorded"
                .to_owned();
            reply(spec, &binding.config, &secrets, text, binding_id).await;
            return Ok(Json(ack(None)));
        }
        (principal, "user".to_owned())
    } else {
        // A provisioned connector acts as its tenant service account. A missing membership is an
        // operator error: retrying cannot conjure it, but a 200 would silently drop the reply, so
        // answer 503 and let the operator see it.
        let Some(service_user) = store::channel::service_account(&state.pool, tenant, spec.kind)
            .await
            .map_err(|error| {
                tracing::error!(%error, binding = %binding_id, "resolve the channel identity");
                ApiError::internal("the channel identity could not be read")
            })?
        else {
            tracing::error!(binding = %binding_id, kind = %spec.kind, "the channel service identity is absent");
            return Err(ApiError::service_unavailable(
                "the channel service identity is not provisioned; re-bind the connector",
            ));
        };
        (service_user, "service".to_owned())
    };

    let request = InvokeRequest {
        credential_alias: None,
        action: action.clone(),
        input,
        precondition: None,
        idempotency_key: inbound
            .idempotency_key
            .as_ref()
            .map(|key| format!("channel:{binding_id}:{key}")),
        approval_id: None,
        actor_id,
        actor_kind,
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Channel(authority),
        request_id: inbound.request_id.clone(),
        trace_id: None,
        depth: 0,
        app_key: state.config.app_key.clone(),
        usage: None,
    };
    let reply_text = match invoke(&state.pool, registry(), tenant, request).await {
        Ok(outcome) => {
            let body = outcome.body.get("output").cloned().unwrap_or(Value::Null);
            format!("ok {action}: {}", summarize(&body))
        }
        // A business refusal is an outcome, not a webhook failure: acknowledge it so the
        // platform does not retry, and tell the sender what happened when it can receive.
        Err(error) if (400..500).contains(&error.status) => {
            format!("refused {} {}: {}", error.status, error.code, error.detail)
        }
        // Only a server-side failure may mean the reply was not recorded.
        Err(error) => {
            tracing::error!(binding = %binding_id, action = %action, status = error.status, code = error.code, "the channel reply could not be recorded");
            return Err(ApiError::service_unavailable(
                "the channel reply could not be recorded; retry the update",
            ));
        }
    };
    reply(spec, &binding.config, &secrets, reply_text, binding_id).await;
    Ok(Json(ack(Some(200))))
}

/// Best-effort acknowledgement to the sender. The action has committed; a failed reply must
/// not make the platform re-send and duplicate the work.
async fn reply(
    spec: &connectors::ConnectorSpec,
    config: &Value,
    secrets: &std::collections::BTreeMap<String, String>,
    text: String,
    binding_id: Uuid,
) {
    let outcome = (spec.send)(connectors::SendRequest {
        config: config.clone(),
        secrets: secrets.clone(),
        text,
    })
    .await;
    if !outcome.ok {
        tracing::warn!(binding = %binding_id, error = ?outcome.error, "the channel acknowledgement could not be sent");
    }
}

enum Resolved {
    Invoke { action: String, input: Value },
    Help,
    NoOp,
}

/// The shared grammar: structured command, or text, or help/no-op.
fn resolve_command(inbound: &connectors::Inbound, _authority: &ChannelAuthority) -> Resolved {
    if let Some(structured) = &inbound.structured {
        let Some(action) = structured.get("action").and_then(Value::as_str) else {
            return Resolved::NoOp;
        };
        let input = structured
            .get("input")
            .cloned()
            .unwrap_or_else(|| json!({}));
        if !input.is_object() {
            return Resolved::NoOp;
        }
        return Resolved::Invoke {
            action: action.to_owned(),
            input,
        };
    }
    let Some(text) = inbound.text.as_deref() else {
        return Resolved::NoOp;
    };
    match conveyor_actions::channel::command::parse(text) {
        conveyor_actions::channel::command::Parsed::Command { action, input } => {
            Resolved::Invoke { action, input }
        }
        conveyor_actions::channel::command::Parsed::Help => Resolved::Help,
        conveyor_actions::channel::command::Parsed::NoOp => Resolved::NoOp,
    }
}

fn summarize(body: &Value) -> String {
    for key in ["id", "run_id", "project_id", "approval_id"] {
        if let Some(value) = body.get(key).and_then(Value::as_str) {
            return format!("{key}={value}");
        }
    }
    if let Some(status) = body.get("status").and_then(Value::as_str) {
        return status.to_owned();
    }
    "done".to_owned()
}

fn ack(status: Option<u16>) -> InboundAck {
    InboundAck { ok: true, status }
}
