#![forbid(unsafe_code)]
//! The Telegram adapter (S06d) — deliberately thin.
//!
//! It authenticates the Bot API secret-token header, reads the `Update` shape and posts
//! `sendMessage`. Everything else — the service identity, the grant check, the command
//! grammar, multicast, retries, the delivery state — is core. The bot token and the inbound
//! secret are **tenant secrets named in the binding config**, so a tenant configures its own
//! bot through the web UI; there is no deployment-wide token or webhook secret.

use std::collections::BTreeMap;

use http::HeaderMap;
use schemars::Schema;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use super::{Capabilities, ConnectorSpec, Identity, Inbound, SendFuture, SendOutcome, SendRequest};
use crate::channel::CONNECTOR_DEFAULT_ACTIONS;

/// The header Telegram sends when the webhook was registered with a secret token.
pub const SECRET_TOKEN_HEADER: &str = "x-telegram-bot-api-secret-token";

/// The Bot API base when the binding does not override it (tests point it at a stub).
pub const DEFAULT_API_BASE: &str = "https://api.telegram.org";

/// The public origin used to build a binding's webhook URL when the binding does not override
/// it. The URL scheme is unchanged: `<base>/api/channels/{binding_id}/inbound`.
pub const DEFAULT_PUBLIC_BASE: &str = "https://conveyor.nonagentic.ai";

/// Telegram requires `secret_token` to be 16–256 characters from `[A-Za-z0-9_-]` (the estate's
/// minimum is 16).
pub const MIN_WEBHOOK_SECRET_CHARS: usize = 16;

/// One Telegram binding's config. Secret fields hold **names**, never values.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The chat this binding answers, as Telegram reports it (a string to allow the `-100…` ids).
    pub chat_id: String,
    /// The forum topic, when the chat is a forum.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topic_id: Option<i64>,
    /// The name of the sealed secret holding the bot token.
    pub bot_token_secret: String,
    /// The name of the sealed secret Telegram echoes in the secret-token header.
    pub incoming_secret: String,
    /// The Bot API base; defaults to [`DEFAULT_API_BASE`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_base: Option<String>,
    /// The public origin used to build the webhook URL; defaults to [`DEFAULT_PUBLIC_BASE`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_base_url: Option<String>,
    /// The bot's Telegram user id, learned from `getMe` when the binding is created or updated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// The binding's identity map: the platform sender reference (`tg:<id>`, exactly as
    /// [`Inbound::sender_ref`] spells it) to the tenant principal it stands for. A decision
    /// from a sender not named here is refused; the bot's service account never stands in for
    /// a person (S06 §7 / W2).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub senders: BTreeMap<String, Uuid>,
    /// The senders allowed to drive ANY command on this binding (`tg:<id>` or the bare numeric
    /// id). `Some([])` admits nobody. When the field is absent, the keys of `senders` are the
    /// allow-list; when both are absent/empty, nobody is allowed.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_user_ids"
    )]
    pub allowed_user_ids: Option<Vec<String>>,
}

/// Accept both `["7619636015"]` and `[7619636015]` for `allowed_user_ids`.
fn deserialize_user_ids<'de, D>(deserializer: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let raw = Option::<Vec<Value>>::deserialize(deserializer)?;
    Ok(raw.map(|values| {
        values
            .into_iter()
            .filter_map(|value| match value {
                Value::String(text) => Some(text.trim().to_owned()),
                Value::Number(number) => Some(number.to_string()),
                _ => None,
            })
            .filter(|value| !value.is_empty())
            .collect()
    }))
}

/// The subset of the Bot API `Update` this adapter reads.
#[derive(Clone, Debug, Default, Deserialize)]
struct Update {
    #[serde(default)]
    update_id: Option<i64>,
    #[serde(default)]
    message: Option<Message>,
    #[serde(default)]
    callback_query: Option<CallbackQuery>,
}

#[derive(Clone, Debug, Deserialize)]
struct CallbackQuery {
    #[serde(default)]
    from: Option<From>,
    #[serde(default)]
    message: Option<Message>,
}

#[derive(Clone, Debug, Deserialize)]
struct Message {
    chat: Chat,
    #[serde(default)]
    message_thread_id: Option<i64>,
    #[serde(default)]
    from: Option<From>,
    #[serde(default)]
    text: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct Chat {
    id: i64,
}

#[derive(Clone, Debug, Deserialize)]
struct From {
    #[serde(default)]
    id: Option<i64>,
}

/// The config may be parsed by the transport (webhook repair) as well as this adapter.
pub fn parse_config(config: &Value) -> Result<Config, String> {
    serde_json::from_value(config.clone()).map_err(|error| error.to_string())
}

fn validate(config: &Value) -> Result<(), String> {
    parse_config(config).map(|_| ())
}

fn schema() -> Schema {
    schemars::schema_for!(Config)
}

fn authenticate(headers: &HeaderMap, config: &Value, secrets: &BTreeMap<String, String>) -> bool {
    let Ok(config) = parse_config(config) else {
        return false;
    };
    let Some(expected) = secrets.get(&config.incoming_secret) else {
        return false;
    };
    let Some(provided) = headers
        .get(SECRET_TOKEN_HEADER)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    constant_time_eq(provided.as_bytes(), expected.as_bytes())
}

/// A message belongs to this binding only when its chat (and configured forum topic) match.
fn binding_message<'a>(config: &Config, message: &'a Message) -> Option<&'a Message> {
    if message.chat.id.to_string() != config.chat_id {
        return None;
    }
    if let Some(topic) = config.topic_id
        && message.message_thread_id != Some(topic)
    {
        return None;
    }
    Some(message)
}

fn parse(body: &[u8], config: &Value) -> Option<Inbound> {
    let config = parse_config(config).ok()?;
    let update = serde_json::from_slice::<Update>(body).ok()?;
    let idempotency_key = update.update_id.map(|id| format!("telegram:{id}"));
    let request_id = update.update_id.map(|id| format!("telegram-update-{id}"));
    if let Some(callback) = update.callback_query {
        // A callback is only meaningful for this binding when it targets the configured chat
        // and topic. It has no command grammar consumer today, so it is an explicit no-op
        // (the core still applies the sender allow-list and logs it).
        callback
            .message
            .as_ref()
            .and_then(|m| binding_message(&config, m))?;
        let sender_ref = callback
            .from
            .and_then(|from| from.id)
            .map(|id| format!("tg:{id}"));
        return Some(Inbound {
            sender_ref,
            text: None,
            structured: None,
            idempotency_key,
            request_id,
            callback: true,
        });
    }
    let message = update
        .message
        .as_ref()
        .and_then(|m| binding_message(&config, m))?;
    let sender_ref = message
        .from
        .as_ref()
        .and_then(|from| from.id)
        .map(|id| format!("tg:{id}"));
    let text = message.text.clone()?;
    Some(Inbound {
        sender_ref,
        text: Some(text),
        structured: None,
        idempotency_key,
        request_id,
        callback: false,
    })
}

/// The binding's sender → tenant principal map, keyed by the `tg:<id>` reference the adapter
/// puts on [`Inbound::sender_ref`]. No map entry means no attributable person.
fn sender_principal(config: &Value, sender_ref: Option<&str>) -> Option<Uuid> {
    let config = parse_config(config).ok()?;
    let sender_ref = sender_ref?;
    config.senders.get(sender_ref).copied()
}

/// Normalise a Telegram user reference (`tg:99`, `99`) to its numeric id.
fn user_id(reference: &str) -> &str {
    reference.strip_prefix("tg:").unwrap_or(reference)
}

/// Whether the sender is on the binding's allow-list. `allowed_user_ids` when present (an
/// explicit empty list admits nobody); otherwise the keys of the legacy `senders` map.
fn sender_allowed(config: &Value, sender_ref: Option<&str>) -> bool {
    let Ok(config) = parse_config(config) else {
        return false;
    };
    let Some(sender_ref) = sender_ref else {
        return false;
    };
    let id = user_id(sender_ref);
    match &config.allowed_user_ids {
        Some(allowed) => allowed.iter().any(|entry| user_id(entry) == id),
        None => config.senders.keys().any(|entry| user_id(entry) == id),
    }
}

fn send(request: SendRequest) -> SendFuture {
    Box::pin(async move {
        let Ok(config) = parse_config(&request.config) else {
            return SendOutcome::failed(None, "the telegram binding config is invalid");
        };
        let Some(token) = request.secrets.get(&config.bot_token_secret) else {
            return SendOutcome::failed(None, "the telegram bot token secret is missing");
        };
        // The config may name any tenant secret, including the GitHub App credential.
        if !conveyor_store::secret::is_raw_bearer(token) {
            return SendOutcome::failed(
                None,
                "the telegram bot token secret is not a raw token; a JSON or PEM credential is \
                 never sent",
            );
        }
        let api_base = config.api_base.as_deref().unwrap_or(DEFAULT_API_BASE);
        let outcome = crate::control::channels::send_telegram_message(
            api_base,
            token,
            &config.chat_id,
            config.topic_id,
            &request.text,
        )
        .await;
        if outcome.ok {
            SendOutcome::ok(outcome.status_code.unwrap_or(200))
        } else {
            SendOutcome::failed(
                outcome.status_code,
                outcome
                    .error
                    .unwrap_or_else(|| "the telegram send failed".to_owned()),
            )
        }
    })
}

/// Compare two byte strings without an early exit on the first differing byte.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut difference = 0u8;
    for (left, right) in a.iter().zip(b.iter()) {
        difference |= left ^ right;
    }
    difference == 0
}

/// A JSON scalar as the string Telegram's numbers and a binding's config both reduce to.
pub fn scalar_string(value: &Value) -> Option<String> {
    match value {
        Value::String(raw) => Some(raw.clone()),
        Value::Number(raw) => Some(raw.to_string()),
        _ => None,
    }
}

/// The one connector declaration.
pub const SPEC: ConnectorSpec = ConnectorSpec {
    kind: conveyor_domain::channel::TELEGRAM,
    label: "Telegram",
    capabilities: Capabilities {
        can_send: true,
        can_receive: true,
        identity: Identity::Provisioned,
    },
    config_schema: schema,
    secret_fields: &["bot_token_secret", "incoming_secret"],
    default_actions: &CONNECTOR_DEFAULT_ACTIONS,
    instructions: "Create a bot with BotFather, store its token as a secret, and list the \
                   Telegram user ids allowed to drive this binding in `allowed_user_ids` (an \
                   empty list admits nobody). Binding validates the token with `getMe`; \
                   `channels.webhook_repair` registers the inbound URL with `setWebhook` using \
                   the incoming secret as `secret_token`. The bot answers the one chat/topic \
                   named here.",
    validate,
    authenticate,
    parse,
    sender_principal,
    sender_allowed,
    send,
};

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn config() -> Value {
        json!({
            "chat_id": "42",
            "bot_token_secret": "telegram-token",
            "incoming_secret": "telegram-incoming",
        })
    }

    #[tokio::test]
    async fn a_structured_bot_token_is_never_sent() {
        let outcome = send(SendRequest {
            config: config(),
            secrets: BTreeMap::from([(
                "telegram-token".to_owned(),
                r#"{"app_id":1,"private_key_pem":"KEY_MARKER"}"#.to_owned(),
            )]),
            text: "hello".to_owned(),
        })
        .await;
        assert!(!outcome.ok);
        let error = outcome.error.expect("a reason");
        assert!(error.contains("not a raw token"), "{error}");
        assert!(!error.contains("KEY_MARKER"), "{error}");
    }

    #[test]
    fn the_secret_token_header_is_compared_constant_time() {
        let secrets = BTreeMap::from([("telegram-incoming".to_owned(), "s3cret".to_owned())]);
        let mut headers = HeaderMap::new();
        headers.insert(SECRET_TOKEN_HEADER, "s3cret".parse().expect("header"));
        assert!(authenticate(&headers, &config(), &secrets));
        headers.insert(SECRET_TOKEN_HEADER, "s3cres".parse().expect("header"));
        assert!(!authenticate(&headers, &config(), &secrets));
        assert!(!constant_time_eq(b"", b"s3cret"));
    }

    #[test]
    fn only_the_bound_chat_and_topic_are_this_binding() {
        let body = json!({
            "update_id": 7,
            "message": {"chat": {"id": 42}, "text": "run 01900000-0000-7000-8000-000000000000"}
        });
        let inbound = parse(&serde_json::to_vec(&body).expect("json"), &config()).expect("parsed");
        assert_eq!(inbound.idempotency_key.as_deref(), Some("telegram:7"));
        assert!(inbound.text.is_some());

        let foreign = json!({"message": {"chat": {"id": 43}, "text": "approve x"}});
        assert!(parse(&serde_json::to_vec(&foreign).expect("json"), &config()).is_none());

        let mut forum = config();
        forum["topic_id"] = json!(9);
        let wrong_topic =
            json!({"message": {"chat": {"id": 42}, "message_thread_id": 8, "text": "help"}});
        assert!(parse(&serde_json::to_vec(&wrong_topic).expect("json"), &forum).is_none());
        let right_topic =
            json!({"message": {"chat": {"id": 42}, "message_thread_id": 9, "text": "help"}});
        assert!(parse(&serde_json::to_vec(&right_topic).expect("json"), &forum).is_some());
    }

    #[test]
    fn the_sender_is_audit_evidence_and_an_unknown_config_is_refused() {
        let body =
            json!({"message": {"chat": {"id": 42}, "from": {"id": 99}, "text": "approve 1"}});
        let inbound = parse(&serde_json::to_vec(&body).expect("json"), &config()).expect("parsed");
        assert_eq!(inbound.sender_ref.as_deref(), Some("tg:99"));
        assert!(validate(&json!({"chat_id": "42", "unexpected": true})).is_err());
    }

    #[test]
    fn a_callback_query_is_parsed_as_an_explicit_no_op() {
        let body = json!({
            "update_id": 8,
            "callback_query": {
                "id": "cb-1",
                "from": {"id": 99},
                "message": {"chat": {"id": 42}},
                "data": "ea1:fr:a:01900000-0000-7000-8000-000000000001"
            }
        });
        let inbound = parse(&serde_json::to_vec(&body).expect("json"), &config()).expect("parsed");
        assert!(inbound.callback);
        assert!(inbound.text.is_none());
        assert!(inbound.structured.is_none());
        assert_eq!(inbound.sender_ref.as_deref(), Some("tg:99"));
        assert_eq!(inbound.idempotency_key.as_deref(), Some("telegram:8"));

        let foreign = json!({
            "update_id": 9,
            "callback_query": {"from": {"id": 99}, "message": {"chat": {"id": 43}}, "data": "x"}
        });
        assert!(parse(&serde_json::to_vec(&foreign).expect("json"), &config()).is_none());
    }

    #[test]
    fn the_sender_allow_list_prefers_allowed_user_ids_and_defaults_to_senders() {
        let mut cfg = config();
        // Legacy binding: the senders map keys are the allow-list.
        cfg["senders"] = json!({"tg:99": Uuid::now_v7()});
        assert!(sender_allowed(&cfg, Some("tg:99")));
        assert!(sender_allowed(&cfg, Some("99")));
        assert!(!sender_allowed(&cfg, Some("tg:100")));
        assert!(!sender_allowed(&cfg, None));

        // Explicit list (bare or prefixed ids); an explicit empty list admits nobody.
        cfg["allowed_user_ids"] = json!([100, "tg:101"]);
        assert!(sender_allowed(&cfg, Some("tg:100")));
        assert!(sender_allowed(&cfg, Some("101")));
        assert!(!sender_allowed(&cfg, Some("tg:99")));

        cfg["allowed_user_ids"] = json!([]);
        assert!(!sender_allowed(&cfg, Some("tg:99")));
        assert!(!sender_allowed(&cfg, Some("tg:100")));

        // Absent allow-list and no senders map: nobody.
        assert!(!sender_allowed(&config(), Some("tg:99")));
    }

    /// A Bot API stub answering a scripted list of `(status, body)`, then 200 `{"ok": true}`.
    async fn send_stub(
        script: Vec<(u16, Value)>,
    ) -> (String, std::sync::Arc<std::sync::Mutex<Vec<Value>>>) {
        use std::collections::VecDeque;
        use std::sync::{Arc, Mutex};

        use axum::response::IntoResponse;

        let seen = Arc::new(Mutex::new(Vec::new()));
        let script = Arc::new(Mutex::new(VecDeque::from(script)));
        let app = axum::Router::new().fallback(axum::routing::any({
            let seen = seen.clone();
            move |axum::Json(body): axum::Json<Value>| {
                let seen = seen.clone();
                let script = script.clone();
                async move {
                    seen.lock().expect("bodies").push(body);
                    let next = script.lock().expect("script").pop_front();
                    match next {
                        Some((status, body)) => (
                            axum::http::StatusCode::from_u16(status).expect("status"),
                            axum::Json(body),
                        )
                            .into_response(),
                        None => axum::Json(json!({"ok": true})).into_response(),
                    }
                }
            }
        }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind stub");
        let addr = listener.local_addr().expect("local addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        (format!("http://{addr}"), seen)
    }

    /// @verify=TGCH.7
    #[tokio::test]
    async fn a_reply_is_chunked_at_the_telegram_limit() {
        let (base, seen) = send_stub(Vec::new()).await;
        let text = format!("{}{}", "a".repeat(4090), "😀".repeat(20));
        let outcome =
            crate::control::channels::send_telegram_message(&base, "123:token", "42", None, &text)
                .await;
        assert!(outcome.ok, "{:?}", outcome.error);
        let texts: Vec<String> = seen
            .lock()
            .expect("bodies")
            .iter()
            .filter_map(|body| body["text"].as_str().map(str::to_owned))
            .collect();
        assert!(
            texts.len() >= 2,
            "the long reply was split: {:?}",
            texts.len()
        );
        let limit = crate::control::channels::TELEGRAM_MESSAGE_LIMIT;
        for chunk in &texts {
            let units: usize = chunk.chars().map(char::len_utf16).sum();
            assert!(units <= limit, "a chunk exceeded the limit: {units}");
        }
        assert_eq!(texts.concat(), text, "the chunks preserve every character");
    }

    /// @verify=TGCH.8
    #[tokio::test]
    async fn a_rate_limited_or_failed_send_is_retried_honouring_retry_after() {
        let (base, seen) = send_stub(vec![
            (
                429,
                json!({
                    "ok": false,
                    "description": "Too Many Requests: retry after 1",
                    "parameters": {"retry_after": 1}
                }),
            ),
            (200, json!({"ok": true})),
        ])
        .await;
        let started = std::time::Instant::now();
        let outcome = crate::control::channels::send_telegram_message(
            &base,
            "123:token",
            "42",
            None,
            "hello",
        )
        .await;
        assert!(outcome.ok, "{:?}", outcome.error);
        assert!(
            started.elapsed() >= std::time::Duration::from_millis(800),
            "retry_after was honoured: {:?}",
            started.elapsed()
        );
        assert_eq!(seen.lock().expect("bodies").len(), 2);

        let (base, seen) = send_stub(vec![
            (500, json!({"ok": false, "description": "boom"})),
            (502, json!({"ok": false, "description": "boom"})),
            (200, json!({"ok": true})),
        ])
        .await;
        let outcome = crate::control::channels::send_telegram_message(
            &base,
            "123:token",
            "42",
            None,
            "hello",
        )
        .await;
        assert!(outcome.ok, "{:?}", outcome.error);
        assert_eq!(seen.lock().expect("bodies").len(), 3, "5xx retried");

        let (base, seen) = send_stub(vec![(
            400,
            json!({"ok": false, "description": "Bad Request: chat not found"}),
        )])
        .await;
        let outcome = crate::control::channels::send_telegram_message(
            &base,
            "123:token",
            "42",
            None,
            "hello",
        )
        .await;
        assert!(!outcome.ok);
        assert_eq!(
            seen.lock().expect("bodies").len(),
            1,
            "a business refusal is not retried"
        );

        // A retry_after above the 30 s cap is returned as a retryable failure without sleeping.
        let (base, seen) = send_stub(vec![
            (
                429,
                json!({
                    "ok": false,
                    "description": "Too Many Requests: retry after 31",
                    "parameters": {"retry_after": 31}
                }),
            ),
            (200, json!({"ok": true})),
        ])
        .await;
        let started = std::time::Instant::now();
        let outcome = crate::control::channels::send_telegram_message(
            &base,
            "123:token",
            "42",
            None,
            "hello",
        )
        .await;
        assert!(
            !outcome.ok,
            "an oversized retry_after is not retried inline"
        );
        assert_eq!(outcome.status_code, Some(429));
        assert!(
            started.elapsed() < std::time::Duration::from_secs(2),
            "the send did not sleep for the oversized retry_after: {:?}",
            started.elapsed()
        );
        assert_eq!(
            seen.lock().expect("bodies").len(),
            1,
            "no immediate retry for an oversized retry_after"
        );
    }
}
