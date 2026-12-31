//! Telegram binding identity, uniqueness and webhook repair.

use crate::support;

use std::sync::{Arc, Mutex};

use axum::Json;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::any;
use serde_json::{Value, json};
use uuid::Uuid;

const BOT_ID: i64 = 8426842546;

struct BotStub {
    base: String,
    set_webhooks: Arc<Mutex<Vec<Value>>>,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for BotStub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn bot_stub() -> BotStub {
    let set_webhooks = Arc::new(Mutex::new(Vec::new()));
    let seen = set_webhooks.clone();
    let app = axum::Router::new().fallback(any(move |request: axum::extract::Request| {
        let seen = seen.clone();
        async move {
            let path = request.uri().path().to_owned();
            let bytes = axum::body::to_bytes(request.into_body(), 1024 * 1024)
                .await
                .unwrap_or_default();
            let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
            if path.contains("bad:token") {
                return (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({"ok": false, "error_code": 401, "description": "Unauthorized"})),
                )
                    .into_response();
            }
            if path.ends_with("/getMe") {
                return Json(json!({
                    "ok": true,
                    "result": {"id": BOT_ID, "is_bot": true, "username": "stub_bot"}
                }))
                .into_response();
            }
            if path.ends_with("/setWebhook") {
                seen.lock().expect("webhooks").push(body);
                return Json(json!({"ok": true, "result": true})).into_response();
            }
            if path.ends_with("/getWebhookInfo") {
                let url = seen
                    .lock()
                    .expect("webhooks")
                    .last()
                    .and_then(|body| body.get("url").cloned())
                    .unwrap_or(Value::Null);
                return Json(json!({
                    "ok": true,
                    "result": {
                        "url": url,
                        "pending_update_count": 3,
                        "last_error_date": null,
                        "last_error_message": null
                    }
                }))
                .into_response();
            }
            Json(json!({"ok": false, "description": "unknown method"})).into_response()
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let addr = listener.local_addr().expect("local addr");
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    BotStub {
        base: format!("http://{addr}"),
        set_webhooks,
        task,
    }
}

async fn create_secret(running: &support::Running, token: &str, name: &str, value: &str) {
    let (status, body) = running
        .invoke(
            "secrets.create",
            token,
            json!({"name": name, "value": value}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
}

fn telegram_config(api_base: &str, public_base: &str, token_secret: &str, incoming: &str) -> Value {
    json!({
        "chat_id": "42",
        "bot_token_secret": token_secret,
        "incoming_secret": incoming,
        "api_base": api_base,
        "public_base_url": public_base,
        "allowed_user_ids": ["99"]
    })
}

/// Create the two telegram secrets and bind the default route for `tenant_id`.
async fn seed_and_bind(
    running: &support::Running,
    tenant_id: Uuid,
    api_base: &str,
    public_base: &str,
    incoming: &str,
) -> String {
    create_secret(running, "dev:alice", "bot-token", "123:token").await;
    create_secret(running, "dev:alice", "incoming", incoming).await;
    let (status, body) = running
        .invoke(
            "channels.bind",
            "dev:alice",
            json!({
                "tenant_id": tenant_id,
                "channel_kind": "telegram",
                "route_key": "default",
                "config": telegram_config(api_base, public_base, "bot-token", "incoming")
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    body["output"]["id"]
        .as_str()
        .expect("binding id")
        .to_owned()
}

/// @verify=TGCH.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn binding_learns_its_bot_identity_and_cannot_share_it() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let stub = bot_stub().await;
    let running = support::Running::start(&pg).await;

    for (token, name, value) in [
        ("dev:alice", "bot-token", "123:token"),
        ("dev:alice", "bad-token", "bad:token"),
        ("dev:alice", "incoming", "inbound-secret-0123456789"),
        ("dev:bob", "bob-bot-token", "456:token"),
        ("dev:bob", "incoming", "inbound-secret-0123456789"),
    ] {
        create_secret(&running, token, name, value).await;
    }

    // A token Telegram refuses is rejected at bind time.
    let (status, body) = running
        .invoke(
            "channels.bind",
            "dev:alice",
            json!({
                "tenant_id": alice.tenant_id,
                "channel_kind": "telegram",
                "route_key": "bad",
                "config": telegram_config(&stub.base, "https://conveyor.example.test", "bad-token", "incoming")
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["type"], "telegram_bot_invalid",
        "the bind refused the token Telegram rejected: {body}"
    );

    // A valid token is validated with getMe and its bot id is stored as external_id.
    let (status, body) = running
        .invoke(
            "channels.bind",
            "dev:alice",
            json!({
                "tenant_id": alice.tenant_id,
                "channel_kind": "telegram",
                "route_key": "default",
                "config": telegram_config(&stub.base, "https://conveyor.example.test", "bot-token", "incoming")
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["config"]["external_id"],
        BOT_ID.to_string(),
        "getMe bot id stored on the binding"
    );

    // A second tenant binding the same bot is refused globally (409), naming the bot.
    let (status, body) = running
        .invoke(
            "channels.bind",
            "dev:bob",
            json!({
                "tenant_id": bob.tenant_id,
                "channel_kind": "telegram",
                "route_key": "default",
                "config": telegram_config(&stub.base, "https://conveyor.example.test", "bob-bot-token", "incoming")
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"], "telegram_bot_already_bound",
        "the conflict is named, not a generic tenant duplicate: {body}"
    );
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&BOT_ID.to_string()),
        "the conflict names the bot id: {body}"
    );
}

/// @verify=TGCH.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn webhook_repair_registers_the_binding_and_reports_health() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = bot_stub().await;
    let running = support::Running::start(&pg).await;

    let incoming = "inbound-secret-0123456789";
    assert!(incoming.chars().count() >= 16);
    let binding_id = seed_and_bind(
        &running,
        alice.tenant_id,
        &stub.base,
        "https://conveyor.example.test",
        incoming,
    )
    .await;

    let (status, body) = running
        .invoke(
            "channels.webhook_repair",
            "dev:alice",
            json!({"binding_id": binding_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    let expected_url = format!("https://conveyor.example.test/api/channels/{binding_id}/inbound");
    assert_eq!(output["external_id"], BOT_ID.to_string(), "{body}");
    assert_eq!(output["webhook_url"], expected_url, "{body}");
    assert_eq!(output["set_webhook"], true, "{body}");
    assert_eq!(output["webhook_info"]["url"], expected_url, "{body}");
    assert_eq!(output["webhook_info"]["pending_update_count"], 3, "{body}");
    assert_eq!(output["webhook_info"]["healthy"], true, "{body}");

    let calls = stub.set_webhooks.lock().expect("webhooks");
    assert_eq!(calls.len(), 1, "setWebhook called once");
    assert_eq!(calls[0]["url"], expected_url);
    assert_eq!(calls[0]["secret_token"], incoming);
    assert_eq!(calls[0]["drop_pending_updates"], false);
    assert_eq!(
        calls[0]["allowed_updates"],
        json!(["message", "callback_query"])
    );
    let _: Uuid = Uuid::parse_str(&binding_id).expect("uuid binding id");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn webhook_repair_rejects_a_short_or_malformed_incoming_secret() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = bot_stub().await;
    let running = support::Running::start(&pg).await;

    let binding_id = seed_and_bind(
        &running,
        alice.tenant_id,
        &stub.base,
        "https://conveyor.example.test",
        "short",
    )
    .await;
    let (status, body) = running
        .invoke(
            "channels.webhook_repair",
            "dev:alice",
            json!({"binding_id": binding_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "telegram_webhook_secret_invalid", "{body}");

    // A malformed (space/punctuation) value is refused the same way.
    create_secret(
        &running,
        "dev:alice",
        "bad-incoming",
        "bad secret value!0123",
    )
    .await;
    let (status, body) = running
        .invoke(
            "channels.bind",
            "dev:alice",
            json!({
                "tenant_id": alice.tenant_id,
                "channel_kind": "telegram",
                "route_key": "default",
                "config": telegram_config(
                    &stub.base,
                    "https://conveyor.example.test",
                    "bot-token",
                    "bad-incoming"
                )
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "channels.webhook_repair",
            "dev:alice",
            json!({"binding_id": binding_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "telegram_webhook_secret_invalid", "{body}");
    assert!(
        stub.set_webhooks.lock().expect("webhooks").is_empty(),
        "no setWebhook was attempted with an invalid secret"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn webhook_repair_rejects_a_non_https_or_non_origin_public_base() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = bot_stub().await;
    let running = support::Running::start(&pg).await;

    let binding_id = seed_and_bind(
        &running,
        alice.tenant_id,
        &stub.base,
        "https://conveyor.example.test",
        "inbound-secret-0123456789",
    )
    .await;
    for bad in [
        "http://127.0.0.1:8080",
        "https://127.0.0.1",
        "https://conveyor.svc.cluster.local",
        "https://conveyor.example.test/base",
        "https://conveyor.example.test/?x=1",
        "https://user:pass@conveyor.example.test",
    ] {
        let (status, body) = running
            .invoke(
                "channels.bind",
                "dev:alice",
                json!({
                    "tenant_id": alice.tenant_id,
                    "channel_kind": "telegram",
                    "route_key": "default",
                    "config": telegram_config(
                        &stub.base,
                        bad,
                        "bot-token",
                        "incoming"
                    )
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{bad}: {body}");
        let (status, body) = running
            .invoke(
                "channels.webhook_repair",
                "dev:alice",
                json!({"binding_id": binding_id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{bad}: {body}");
        assert_eq!(body["type"], "channel_public_base_invalid", "{bad}: {body}");
    }
    assert!(
        stub.set_webhooks.lock().expect("webhooks").is_empty(),
        "no setWebhook was attempted with a bad public base"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn webhook_repair_refuses_a_foreign_tenant() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let stub = bot_stub().await;
    let running = support::Running::start(&pg).await;

    let binding_id = seed_and_bind(
        &running,
        alice.tenant_id,
        &stub.base,
        "https://conveyor.example.test",
        "inbound-secret-0123456789",
    )
    .await;
    let (status, body) = running
        .invoke(
            "channels.webhook_repair",
            "dev:bob",
            json!({"binding_id": binding_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert!(
        stub.set_webhooks.lock().expect("webhooks").is_empty(),
        "another tenant cannot register this binding"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn webhook_repair_reports_a_bot_identity_mismatch() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = bot_stub().await;
    let running = support::Running::start(&pg).await;

    let binding_id = seed_and_bind(
        &running,
        alice.tenant_id,
        &stub.base,
        "https://conveyor.example.test",
        "inbound-secret-0123456789",
    )
    .await;
    let binding_uuid = Uuid::parse_str(&binding_id).expect("uuid");
    let (_, mut binding) = conveyor_store::channel::find_binding_by_id(&pg.owner, binding_uuid)
        .await
        .expect("read binding")
        .expect("binding exists");
    binding.config["external_id"] = json!("999");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope");
    conveyor_store::channel::upsert_binding_tx(
        &mut tx,
        alice.tenant,
        &conveyor_store::channel::NewChannelBinding {
            channel_kind: "telegram".to_owned(),
            route_key: "default".to_owned(),
            config: binding.config,
            active: true,
        },
    )
    .await
    .expect("rebind with a mismatched identity");
    tx.commit().await.expect("commit");

    let (status, body) = running
        .invoke(
            "channels.webhook_repair",
            "dev:alice",
            json!({"binding_id": binding_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "telegram_bot_mismatch", "{body}");
    assert!(
        stub.set_webhooks.lock().expect("webhooks").is_empty(),
        "no setWebhook for a mismatched bot identity"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn webhook_repair_refuses_to_take_another_bindings_bot() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let stub = bot_stub().await;
    let running = support::Running::start(&pg).await;

    // Tenant A owns the bot.
    let _ = seed_and_bind(
        &running,
        alice.tenant_id,
        &stub.base,
        "https://conveyor.example.test",
        "inbound-secret-0123456789",
    )
    .await;
    // Tenant B has a binding with no external_id yet (as a legacy binding would), using a token
    // for the same bot; repair must fail on the global index, naming the bot.
    create_secret(&running, "dev:bob", "bob-bot-token", "456:token").await;
    create_secret(&running, "dev:bob", "incoming", "inbound-secret-0123456789").await;
    let mut tx = conveyor_store::begin_scoped(&pg.owner, bob.tenant)
        .await
        .expect("scope");
    let binding = conveyor_store::channel::upsert_binding_tx(
        &mut tx,
        bob.tenant,
        &conveyor_store::channel::NewChannelBinding {
            channel_kind: "telegram".to_owned(),
            route_key: "default".to_owned(),
            config: json!({
                "chat_id": "42",
                "bot_token_secret": "bob-bot-token",
                "incoming_secret": "incoming",
                "api_base": stub.base,
                "public_base_url": "https://conveyor.example.test",
                "allowed_user_ids": ["99"]
            }),
            active: true,
        },
    )
    .await
    .expect("bind tenant B");
    tx.commit().await.expect("commit");

    let (status, body) = running
        .invoke(
            "channels.webhook_repair",
            "dev:bob",
            json!({"binding_id": binding.id.to_string()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "telegram_bot_already_bound", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&BOT_ID.to_string()),
        "the conflict names the bot id: {body}"
    );
    assert!(
        stub.set_webhooks.lock().expect("webhooks").is_empty(),
        "no setWebhook for a bot already bound elsewhere"
    );
}
