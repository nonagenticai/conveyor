#![forbid(unsafe_code)]
//! The Telegram adapter (S06d) — deliberately thin.
//!
//! It authenticates the Bot API secret-token header, reads the `Update` shape and posts
//! `sendMessage`. Everything else — the service identity, the grant check, the command
//! grammar, multicast, retries, the delivery state — is core. The bot token and the inbound
//! secret are **tenant secrets named in the binding config**, so a tenant configures its own
//! bot through the web UI; there is no deployment-wide token or webhook secret.

use std::borrow::Cow;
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
    /// The binding's identity map: the platform sender reference (`tg:<id>`, exactly as
    /// [`Inbound::sender_ref`] spells it) to the tenant principal it stands for. A decision
    /// from a sender not named here is refused; the bot's service account never stands in for
    /// a person (S06 §7 / W2).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub senders: BTreeMap<String, Uuid>,
}

/// The subset of the Bot API `Update` this adapter reads.
#[derive(Clone, Debug, Default, Deserialize)]
struct Update {
    #[serde(default)]
    update_id: Option<i64>,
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

fn parse_config(config: &Value) -> Result<Config, String> {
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

fn parse(body: &[u8], config: &Value) -> Option<Inbound> {
    let config = parse_config(config).ok()?;
    let update = serde_json::from_slice::<Update>(body).ok()?;
    let message = update.message?;
    // The binding names the chat (and forum topic) it answers. Anything else is not this
    // binding's message: consumed, no action.
    if message.chat.id.to_string() != config.chat_id {
        return None;
    }
    if let Some(topic) = config.topic_id
        && message.message_thread_id != Some(topic)
    {
        return None;
    }
    let sender_ref = message
        .from
        .and_then(|from| from.id)
        .map(|id| format!("tg:{id}"));
    let text = message.text?;
    Some(Inbound {
        sender_ref,
        text: Some(text),
        structured: None,
        idempotency_key: update.update_id.map(|id| format!("telegram:{id}")),
        request_id: update.update_id.map(|id| format!("telegram-update-{id}")),
    })
}

/// The binding's sender → tenant principal map, keyed by the `tg:<id>` reference the adapter
/// puts on [`Inbound::sender_ref`]. No map entry means no attributable person.
fn sender_principal(config: &Value, sender_ref: Option<&str>) -> Option<Uuid> {
    let config = parse_config(config).ok()?;
    let sender_ref = sender_ref?;
    config.senders.get(sender_ref).copied()
}

/// The longest text `sendMessage` takes. Telegram measures a text in UTF-16 code units; that
/// count is never below the number of characters, so a text within it fits either way.
const MAX_TEXT_UNITS: usize = 4096;

/// A first or last line longer than this is ordinary text, not a heading or an instruction.
const MAX_FRAME_UNITS: usize = 512;

fn utf16_units(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Whether a first or last line is kept whatever else is left out.
fn is_frame(line: &str) -> bool {
    utf16_units(line) <= MAX_FRAME_UNITS
}

/// Whether a line names one id of a list: `- <uuid>: ...`.
fn is_id_line(line: &str) -> bool {
    line.strip_prefix("- ")
        .and_then(|rest| rest.split_once(": "))
        .is_some_and(|(id, _)| Uuid::parse_str(id).is_ok())
}

/// The start of `line` within `units`, cut at a blank so no word or character is split; `None`
/// when not even its first word fits.
fn cut_at_blank(line: &str, units: usize) -> Option<&str> {
    let mut used = 0;
    let mut end = None;
    for (index, c) in line.char_indices() {
        if used > units {
            break;
        }
        if c.is_whitespace() && index > 0 {
            end = Some(index);
        }
        used += c.len_utf16();
    }
    end.map(|end| &line[..end])
}

/// What the reader of a shortened text must know: how much of it is missing.
fn incomplete_notice(ids_left_out: usize, ids: usize, text_left_out: bool) -> String {
    if ids_left_out == 0 {
        return "INCOMPLETE MESSAGE: part of the text is not shown here. Read the full text in \
                the app."
            .to_owned();
    }
    let other = if text_left_out {
        " Other text is left out too."
    } else {
        ""
    };
    format!(
        "INCOMPLETE MESSAGE: {ids_left_out} of {ids} ids are not shown here. Read the full list \
         in the app before you decide.{other}"
    )
}

/// `text` as Telegram takes it: unchanged when it fits, otherwise shortened between its first line
/// and its last, which says how to answer. The notice that it is incomplete stands before the
/// shortened part and again directly before the last line. An id's line is shown whole or not at
/// all.
fn fit_text(text: &str) -> Cow<'_, str> {
    if utf16_units(text) <= MAX_TEXT_UNITS {
        return Cow::Borrowed(text);
    }
    // The text is longer than two such lines, so something is always left between them.
    let mut middle: Vec<&str> = text.lines().collect();
    let last = middle.pop_if(|line| is_frame(line));
    let first = middle.first().copied().filter(|line| is_frame(line));
    if first.is_some() {
        middle.remove(0);
    }
    let ids = middle.iter().filter(|line| is_id_line(line)).count();

    // Every line costs its text and one line break; the longest notice is reserved twice.
    let longest_notice = utf16_units(&incomplete_notice(ids, ids, true))
        .max(utf16_units(&incomplete_notice(0, 0, false)));
    let frame: usize = first
        .iter()
        .chain(&last)
        .map(|line| utf16_units(line) + 1)
        .sum();
    let mut room = MAX_TEXT_UNITS - frame - 2 * (longest_notice + 1);
    let mut shown: Vec<Cow<'_, str>> = Vec::new();
    let mut whole = 0;
    for line in &middle {
        let cost = utf16_units(line) + 1;
        if cost > room {
            // The line break and the ellipsis with its blank take three units.
            if !is_id_line(line)
                && let Some(start) = cut_at_blank(line, room.saturating_sub(3))
            {
                shown.push(Cow::Owned(format!("{start} …")));
            }
            break;
        }
        room -= cost;
        shown.push(Cow::Borrowed(line));
        whole += 1;
    }
    let left_out = &middle[whole..];
    let ids_left_out = left_out.iter().filter(|line| is_id_line(line)).count();
    let notice = incomplete_notice(ids_left_out, ids, left_out.len() > ids_left_out);

    let mut lines: Vec<&str> = Vec::new();
    lines.extend(first);
    lines.push(&notice);
    lines.extend(shown.iter().map(|line| &**line));
    lines.push(&notice);
    lines.extend(last);
    Cow::Owned(lines.join("\n"))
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
            &fit_text(&request.text),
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
    instructions: "Create a bot with BotFather, store its token as a secret, and register this \
                   binding's inbound URL with `setWebhook` using the same secret-token value. \
                   The bot answers the one chat/topic named here.",
    validate,
    authenticate,
    parse,
    sender_principal,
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
}
