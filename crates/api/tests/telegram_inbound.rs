//! Telegram inbound hardening: sender allow-list, body cap, per-binding rate limit, uniform
//! auth refusal (no existence oracle) and explicit callback_query handling.

use crate::support;

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::Json;
use axum::routing::any;
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

const CHAT_ID: i64 = 42;
const BOT_TOKEN_SECRET: &str = "telegram-bot-token";
const INCOMING_SECRET: &str = "telegram-incoming";
const INCOMING_VALUE: &str = "inbound-s3cret";

struct Stub {
    base: String,
    hits: Arc<AtomicUsize>,
    bodies: Arc<Mutex<Vec<Value>>>,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn stub() -> Stub {
    let hits = Arc::new(AtomicUsize::new(0));
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let seen = hits.clone();
    let kept = bodies.clone();
    let app = axum::Router::new().fallback(any(move |Json(body): Json<Value>| {
        let seen = seen.clone();
        let kept = kept.clone();
        async move {
            seen.fetch_add(1, Ordering::SeqCst);
            kept.lock().expect("bodies").push(body);
            Json(json!({"ok": true}))
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let addr = listener.local_addr().expect("local addr");
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    Stub {
        base: format!("http://{addr}"),
        hits,
        bodies,
        task,
    }
}

struct Served {
    base: String,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Served {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn serve(pg: &support::Pg) -> Served {
    let state = conveyor_api::AppState::connect(support::config(pg))
        .await
        .expect("the app state");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind an ephemeral port");
    let addr = listener.local_addr().expect("local addr");
    let app = conveyor_api::app(state);
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    Served {
        base: format!("http://{addr}"),
        task,
    }
}

struct Fixture {
    tenant: TenantId,
    tenant_id: Uuid,
    binding_id: Uuid,
    principal: Uuid,
    stub: Stub,
}

async fn fixture(pg: &support::Pg, allowed: Value) -> Fixture {
    let stub = stub().await;
    let seeded = support::seed(pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("seed the catalogue");

    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        BOT_TOKEN_SECRET,
        b"123:token",
        "tenant",
    )
    .await
    .expect("bot token secret");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        INCOMING_SECRET,
        INCOMING_VALUE.as_bytes(),
        "tenant",
    )
    .await
    .expect("incoming secret");
    let binding = conveyor_store::channel::upsert_binding_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::channel::NewChannelBinding {
            channel_kind: "telegram".to_owned(),
            route_key: "default".to_owned(),
            config: json!({
                "chat_id": CHAT_ID.to_string(),
                "bot_token_secret": BOT_TOKEN_SECRET,
                "incoming_secret": INCOMING_SECRET,
                "api_base": stub.base,
                "senders": {"tg:99": seeded.user_id},
                "allowed_user_ids": allowed,
            }),
            active: true,
        },
    )
    .await
    .expect("bind the telegram route");
    conveyor_store::channel::ensure_service_account_tx(&mut tx, seeded.tenant, "telegram")
        .await
        .expect("provision the connector identity");
    tx.commit().await.expect("commit");
    Fixture {
        tenant: seeded.tenant,
        tenant_id: seeded.tenant_id,
        binding_id: binding.id,
        principal: seeded.user_id,
        stub,
    }
}

async fn post_headers(
    served: &Served,
    binding_id: Uuid,
    secret: Option<&str>,
    body: Value,
) -> (u16, HashMap<String, String>, Value) {
    let bytes = serde_json::to_vec(&body).expect("json");
    post_raw(served, binding_id, secret, bytes).await
}

async fn post_raw(
    served: &Served,
    binding_id: Uuid,
    secret: Option<&str>,
    bytes: Vec<u8>,
) -> (u16, HashMap<String, String>, Value) {
    let client = reqwest::Client::new();
    let mut request = client
        .post(format!("{}/api/channels/{binding_id}/inbound", served.base))
        .header("content-type", "application/json")
        .body(bytes);
    if let Some(secret) = secret {
        request = request.header("x-telegram-bot-api-secret-token", secret);
    }
    let response = request.send().await.expect("inbound request");
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str().to_owned(), value.to_owned()))
        })
        .collect();
    let body = response.json().await.unwrap_or(Value::Null);
    (status, headers, body)
}

async fn post(
    served: &Served,
    binding_id: Uuid,
    secret: Option<&str>,
    body: Value,
) -> (u16, Value) {
    let (status, _, body) = post_headers(served, binding_id, secret, body).await;
    (status, body)
}

fn message_from(update_id: i64, from: i64, text: &str) -> Value {
    json!({
        "update_id": update_id,
        "message": {"chat": {"id": CHAT_ID}, "from": {"id": from}, "text": text}
    })
}

fn callback_from(update_id: i64, from: i64, data: &str) -> Value {
    json!({
        "update_id": update_id,
        "callback_query": {
            "id": "cb-1",
            "from": {"id": from},
            "message": {"chat": {"id": CHAT_ID}},
            "data": data
        }
    })
}

fn last_reply(fixture: &Fixture) -> String {
    fixture
        .stub
        .bodies
        .lock()
        .expect("bodies")
        .last()
        .and_then(|body| body.get("text"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// @verify=TGCH.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sender_outside_the_allow_list_is_refused_for_every_command() {
    let pg = support::Pg::fresh().await;
    let fixture = fixture(&pg, json!(["99"])).await;
    let served = serve(&pg).await;

    let (status, _) = post(
        &served,
        fixture.binding_id,
        Some(INCOMING_VALUE),
        message_from(1, 100, "create A project from the chat"),
    )
    .await;
    assert_eq!(status, 200, "a refusal is acknowledged, not retried");
    assert!(
        last_reply(&fixture).contains("channel_sender_not_allowed"),
        "the refusal reached the sender: {:?}",
        last_reply(&fixture)
    );
    let projects: i64 = sqlx::query_scalar("SELECT count(*) FROM project WHERE tenant_id = $1")
        .bind(fixture.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count projects");
    assert_eq!(projects, 0, "the non-allow-listed sender created nothing");
    let _ = fixture.principal;
}

/// @verify=TGCH.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_empty_allow_list_refuses_every_sender() {
    let pg = support::Pg::fresh().await;
    let fixture = fixture(&pg, json!([])).await;
    let served = serve(&pg).await;

    let (status, _) = post(
        &served,
        fixture.binding_id,
        Some(INCOMING_VALUE),
        message_from(1, 99, "/help"),
    )
    .await;
    assert_eq!(status, 200);
    assert!(
        last_reply(&fixture).contains("channel_sender_not_allowed"),
        "empty allow-list refuses even the senders-mapped id: {:?}",
        last_reply(&fixture)
    );
    assert_eq!(
        fixture.stub.hits.load(Ordering::SeqCst),
        1,
        "only the refusal was sent; no help text ran"
    );
    let _ = fixture.tenant;
}

/// @verify=TGCH.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_oversized_inbound_body_is_refused() {
    let pg = support::Pg::fresh().await;
    let fixture = fixture(&pg, json!(["99"])).await;
    let served = serve(&pg).await;

    let limit = conveyor_api::routes::channels::MAX_INBOUND_BODY_BYTES;
    assert_eq!(limit, 256 * 1024);
    let mut body = message_from(1, 99, "/help").to_string();
    body.push_str(&" ".repeat(limit + 1 - body.len()));
    let (status, _, answer) = post_raw(
        &served,
        fixture.binding_id,
        Some(INCOMING_VALUE),
        body.into_bytes(),
    )
    .await;
    assert_eq!(status, 413, "{answer}");
    assert_eq!(answer["type"], "update_too_large", "{answer}");
    assert_eq!(
        fixture.stub.hits.load(Ordering::SeqCst),
        0,
        "an oversized body invoked nothing"
    );
    let _ = fixture.tenant;
}

/// @verify=TGCH.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_flooding_binding_is_rate_limited_with_retry_after() {
    let pg = support::Pg::fresh().await;
    let fixture = fixture(&pg, json!(["99"])).await;
    let served = serve(&pg).await;

    let mut limited = None;
    for update_id in 1..=60 {
        let (status, headers, answer) = post_headers(
            &served,
            fixture.binding_id,
            Some(INCOMING_VALUE),
            message_from(update_id, 99, "/help"),
        )
        .await;
        if status == 429 {
            limited = Some((headers, answer));
            break;
        }
        assert_eq!(status, 200, "before the bucket is exhausted: {answer}");
    }
    let (headers, answer) = limited.expect("the per-binding token bucket answered 429");
    assert_eq!(answer["type"], "rate_limited", "{answer}");
    let retry_after: u64 = headers
        .get("retry-after")
        .expect("Retry-After header")
        .parse()
        .expect("integer seconds");
    assert!(retry_after >= 1, "Retry-After must be at least one second");
    let _ = fixture.tenant;
}

/// @verify=TGCH.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_binding_is_not_an_existence_oracle() {
    let pg = support::Pg::fresh().await;
    let fixture = fixture(&pg, json!(["99"])).await;
    let served = serve(&pg).await;

    let (existing_status, existing_body) = post(
        &served,
        fixture.binding_id,
        Some("wrong-secret"),
        message_from(1, 99, "/help"),
    )
    .await;
    let unknown = Uuid::now_v7();
    let (unknown_status, unknown_body) = post(
        &served,
        unknown,
        Some("wrong-secret"),
        message_from(1, 99, "/help"),
    )
    .await;
    assert_eq!(existing_status, 401);
    assert_eq!(
        unknown_status, existing_status,
        "unknown and wrong-secret bindings must answer identically"
    );
    assert_eq!(unknown_body["type"], existing_body["type"]);
    assert_eq!(unknown_body["detail"], existing_body["detail"]);
    let _ = fixture.tenant;
}

/// @verify=TGCH.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_callback_query_is_a_clean_no_op_and_obeys_the_allow_list() {
    let pg = support::Pg::fresh().await;
    let fixture = fixture(&pg, json!(["99"])).await;
    let served = serve(&pg).await;

    // An allowed sender's callback is acknowledged as a clean no-op with no reply or action.
    let (status, body) = post(
        &served,
        fixture.binding_id,
        Some(INCOMING_VALUE),
        callback_from(10, 99, "ea1:fr:a:01900000-0000-7000-8000-000000000001"),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(fixture.stub.hits.load(Ordering::SeqCst), 0);
    let projects: i64 = sqlx::query_scalar("SELECT count(*) FROM project WHERE tenant_id = $1")
        .bind(fixture.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count projects");
    assert_eq!(projects, 0);

    // A callback from a non-allow-listed sender is refused with the same message.
    let (status, _) = post(
        &served,
        fixture.binding_id,
        Some(INCOMING_VALUE),
        callback_from(11, 100, "ea1:fr:a:01900000-0000-7000-8000-000000000001"),
    )
    .await;
    assert_eq!(status, 200);
    assert!(
        last_reply(&fixture).contains("channel_sender_not_allowed"),
        "the callback refusal reached the sender: {:?}",
        last_reply(&fixture)
    );

    // A callback for another chat is consumed silently.
    let foreign = json!({
        "update_id": 12,
        "callback_query": {
            "from": {"id": 99},
            "message": {"chat": {"id": 7}},
            "data": "x"
        }
    });
    let (status, _) = post(&served, fixture.binding_id, Some(INCOMING_VALUE), foreign).await;
    assert_eq!(status, 200);
    let _ = fixture.tenant;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_webhook_binding_enforces_allowed_senders() {
    let pg = support::Pg::fresh().await;
    let stub = stub().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("seed the catalogue");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "hook-in",
        b"in-token",
        "tenant",
    )
    .await
    .expect("incoming secret");
    let binding = conveyor_store::channel::upsert_binding_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::channel::NewChannelBinding {
            channel_kind: "webhook".to_owned(),
            route_key: "default".to_owned(),
            config: json!({
                "endpoint_url": stub.base,
                "incoming_secret": "hook-in",
                "senders": {
                    "alice": seeded.user_id,
                    "bob": seeded.user_id
                },
                "allowed_senders": ["alice"]
            }),
            active: true,
        },
    )
    .await
    .expect("bind webhook");
    conveyor_store::channel::ensure_service_account_tx(&mut tx, seeded.tenant, "webhook")
        .await
        .expect("provision webhook identity");
    tx.commit().await.expect("commit");
    let served = serve(&pg).await;

    let post_webhook = |sender: &'static str, text: &'static str| {
        let url = format!("{}/api/channels/{}/inbound", served.base, binding.id);
        let client = reqwest::Client::new();
        async move {
            let response = client
                .post(url)
                .header("authorization", "Bearer in-token")
                .json(&json!({"id": "evt", "sender": sender, "text": text}))
                .send()
                .await
                .expect("inbound request");
            response.status().as_u16()
        }
    };

    // bob is in `senders` (the legacy fallback would allow him) but not in `allowed_senders`.
    assert_eq!(post_webhook("bob", "create Bob project").await, 200);
    let reply = stub
        .bodies
        .lock()
        .expect("bodies")
        .last()
        .and_then(|body| body.get("text"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    assert!(
        reply.contains("channel_sender_not_allowed"),
        "the webhook refusal reached the gateway: {reply:?}"
    );
    let projects: i64 = sqlx::query_scalar("SELECT count(*) FROM project WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count projects");
    assert_eq!(projects, 0, "bob created nothing");

    // alice is on the allow-list and the command runs.
    assert_eq!(post_webhook("alice", "create Alice project").await, 200);
    let projects: i64 = sqlx::query_scalar("SELECT count(*) FROM project WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count projects");
    assert_eq!(projects, 1, "alice's allowed command ran");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn inactive_and_unsupported_bindings_answer_like_a_wrong_secret() {
    let pg = support::Pg::fresh().await;
    let fixture = fixture(&pg, json!(["99"])).await;
    let served = serve(&pg).await;

    let (_, wrong_body) = post(
        &served,
        fixture.binding_id,
        Some("wrong"),
        message_from(1, 99, "/help"),
    )
    .await;

    // Inactive binding: 200 no-op before, now the same 401 as a wrong secret.
    let (_, binding) = conveyor_store::channel::find_binding_by_id(&pg.owner, fixture.binding_id)
        .await
        .expect("read binding")
        .expect("binding exists");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, fixture.tenant)
        .await
        .expect("scope");
    conveyor_store::channel::upsert_binding_tx(
        &mut tx,
        fixture.tenant,
        &conveyor_store::channel::NewChannelBinding {
            channel_kind: "telegram".to_owned(),
            route_key: binding.route_key.clone(),
            config: binding.config.clone(),
            active: false,
        },
    )
    .await
    .expect("deactivate binding");
    tx.commit().await.expect("commit");
    let (status, body) = post(
        &served,
        fixture.binding_id,
        Some(INCOMING_VALUE),
        message_from(2, 99, "/help"),
    )
    .await;
    assert_eq!(status, 401, "{body}");
    assert_eq!(body["type"], wrong_body["type"]);
    assert_eq!(body["detail"], wrong_body["detail"]);

    // A receive-less kind (`web`) and an unknown kind both answer the same 401.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, fixture.tenant)
        .await
        .expect("scope");
    let web = conveyor_store::channel::upsert_binding_tx(
        &mut tx,
        fixture.tenant,
        &conveyor_store::channel::NewChannelBinding {
            channel_kind: "web".to_owned(),
            route_key: "default".to_owned(),
            config: json!({}),
            active: true,
        },
    )
    .await
    .expect("bind web");
    let mystery = conveyor_store::channel::upsert_binding_tx(
        &mut tx,
        fixture.tenant,
        &conveyor_store::channel::NewChannelBinding {
            channel_kind: "mystery".to_owned(),
            route_key: "default".to_owned(),
            config: json!({}),
            active: true,
        },
    )
    .await
    .expect("bind unknown kind");
    tx.commit().await.expect("commit");

    for id in [web.id, mystery.id] {
        let (status, body) = post(&served, id, None, json!({"update_id": 3})).await;
        assert_eq!(status, 401, "{body}");
        assert_eq!(body["type"], wrong_body["type"]);
        assert_eq!(body["detail"], wrong_body["detail"]);
    }
}

fn update_with_message(update_id: i64, message: Value) -> Value {
    json!({"update_id": update_id, "message": message})
}

async fn project_count(pg: &support::Pg, tenant_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM project WHERE tenant_id = $1")
        .bind(tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count projects")
}

/// Another bot's message is a sender like any other: its own id is not on the allow-list.
/// @verify=TGATTR.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_message_from_another_bot_is_refused() {
    let pg = support::Pg::fresh().await;
    let fixture = fixture(&pg, json!(["99"])).await;
    let served = serve(&pg).await;

    let (status, _) = post(
        &served,
        fixture.binding_id,
        Some(INCOMING_VALUE),
        update_with_message(
            1,
            json!({
                "chat": {"id": CHAT_ID},
                "from": {"id": 500, "is_bot": true},
                "text": "create a project from a bot"
            }),
        ),
    )
    .await;
    assert_eq!(status, 200, "a refusal is acknowledged, not retried");
    assert!(
        last_reply(&fixture).contains("channel_sender_not_allowed"),
        "the bot sender was refused: {:?}",
        last_reply(&fixture)
    );
    assert_eq!(project_count(&pg, fixture.tenant_id).await, 0);
}

/// A forwarded message's sender is the user who forwarded it: an allowed forwarder may run a
/// command, a non-allowed forwarder is refused even when the original author was allowed.
/// @verify=TGATTR.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_forwarded_message_takes_its_sender_from_the_forwarding_user() {
    let pg = support::Pg::fresh().await;
    let fixture = fixture(&pg, json!(["99"])).await;
    let served = serve(&pg).await;

    let origin = json!({
        "type": "user",
        "date": 1_800_000_000,
        "sender_user": {"id": 99, "is_bot": false}
    });
    // 100 forwarded the allowed user's message: the forwarder is not allow-listed.
    let (status, _) = post(
        &served,
        fixture.binding_id,
        Some(INCOMING_VALUE),
        update_with_message(
            1,
            json!({
                "chat": {"id": CHAT_ID},
                "from": {"id": 100},
                "forward_origin": origin,
                "text": "create a forwarded project"
            }),
        ),
    )
    .await;
    assert_eq!(status, 200);
    assert!(
        last_reply(&fixture).contains("channel_sender_not_allowed"),
        "a non-allowed forwarder is refused: {:?}",
        last_reply(&fixture)
    );
    assert_eq!(project_count(&pg, fixture.tenant_id).await, 0);

    // The allowed user forwarding their own message is allowed: the sender is 99.
    let (status, _) = post(
        &served,
        fixture.binding_id,
        Some(INCOMING_VALUE),
        update_with_message(
            2,
            json!({
                "chat": {"id": CHAT_ID},
                "from": {"id": 99},
                "forward_origin": origin,
                "text": "create a project forwarded by the allowed sender"
            }),
        ),
    )
    .await;
    assert_eq!(status, 200);
    assert!(
        last_reply(&fixture).contains("ok projects.create"),
        "the allowed forwarder ran the command: {:?}",
        last_reply(&fixture)
    );
    assert_eq!(project_count(&pg, fixture.tenant_id).await, 1);
}

/// A post made as an anonymous administrator arrives as GroupAnonymousBot; it is not allow-listed.
/// @verify=TGATTR.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_anonymous_administrator_post_is_refused() {
    let pg = support::Pg::fresh().await;
    let fixture = fixture(&pg, json!(["99"])).await;
    let served = serve(&pg).await;

    let (status, _) = post(
        &served,
        fixture.binding_id,
        Some(INCOMING_VALUE),
        update_with_message(
            1,
            json!({
                "chat": {"id": CHAT_ID},
                "from": {"id": 1087968824, "is_bot": true},
                "sender_chat": {"id": CHAT_ID, "type": "supergroup"},
                "text": "create an anonymous project"
            }),
        ),
    )
    .await;
    assert_eq!(status, 200);
    assert!(
        last_reply(&fixture).contains("channel_sender_not_allowed"),
        "an anonymous administrator is refused: {:?}",
        last_reply(&fixture)
    );
    assert_eq!(project_count(&pg, fixture.tenant_id).await, 0);
}

/// A channel post carries no `from`; with no sender reference the allow-list refuses it.
/// @verify=TGATTR.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_channel_post_without_a_sender_is_refused() {
    let pg = support::Pg::fresh().await;
    let fixture = fixture(&pg, json!(["99"])).await;
    let served = serve(&pg).await;

    let (status, _) = post(
        &served,
        fixture.binding_id,
        Some(INCOMING_VALUE),
        update_with_message(
            1,
            json!({
                "chat": {"id": CHAT_ID},
                "sender_chat": {"id": -1001234567890_i64, "type": "channel"},
                "text": "create a project from a channel post"
            }),
        ),
    )
    .await;
    assert_eq!(status, 200);
    assert!(
        last_reply(&fixture).contains("channel_sender_not_allowed"),
        "a sender-less channel post is refused: {:?}",
        last_reply(&fixture)
    );
    assert_eq!(project_count(&pg, fixture.tenant_id).await, 0);
}

/// The audit record of an action that came in through a channel names the sender who gave it.
/// @verify=TGATTR.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_channel_command_records_the_sender_in_the_audit_event() {
    let pg = support::Pg::fresh().await;
    let fixture = fixture(&pg, json!(["99"])).await;
    let served = serve(&pg).await;

    let (status, _) = post(
        &served,
        fixture.binding_id,
        Some(INCOMING_VALUE),
        update_with_message(
            1,
            json!({
                "chat": {"id": CHAT_ID},
                "from": {"id": 99},
                "text": "create a project with an attributed sender"
            }),
        ),
    )
    .await;
    assert_eq!(status, 200);
    assert!(last_reply(&fixture).contains("ok projects.create"));

    let attributed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_event
          WHERE action = 'projects.create'
            AND details->>'channel_sender' = 'tg:99'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the audit event");
    assert_eq!(
        attributed, 1,
        "the action record names the sender who gave the command"
    );
}
