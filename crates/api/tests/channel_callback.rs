//! The order of checks on the channel callback: the binding's caller first, then the body.

use crate::{support, watched_body};

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Json;
use axum::routing::any;
use serde_json::json;
use uuid::Uuid;

const SECRET_HEADER: &str = "x-telegram-bot-api-secret-token";
const INCOMING_VALUE: &str = "inbound-s3cret";
const CHAT_ID: i64 = 42;

/// A stub Bot API: any path answers 200 and counts a hit.
async fn stub() -> (String, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&hits);
    let app = axum::Router::new().fallback(any(move || {
        let seen = Arc::clone(&seen);
        async move {
            seen.fetch_add(1, Ordering::SeqCst);
            Json(json!({"ok": true}))
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let addr = listener.local_addr().expect("local addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{addr}"), hits)
}

/// An active telegram binding whose replies go to `api_base`.
async fn binding(pg: &support::Pg, api_base: &str) -> Uuid {
    let seeded = support::seed(pg, "dev-a", "alice", "Alice").await;
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope");
    for (name, value) in [
        ("telegram-bot-token", "123:token"),
        ("telegram-incoming", INCOMING_VALUE),
    ] {
        conveyor_store::secret::create_secret_tx(
            &mut tx,
            seeded.tenant,
            name,
            value.as_bytes(),
            "tenant",
        )
        .await
        .expect("a binding secret");
    }
    let binding = conveyor_store::channel::upsert_binding_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::channel::NewChannelBinding {
            channel_kind: "telegram".to_owned(),
            route_key: "default".to_owned(),
            config: json!({
                "chat_id": CHAT_ID.to_string(),
                "bot_token_secret": "telegram-bot-token",
                "incoming_secret": "telegram-incoming",
                "api_base": api_base,
                "senders": {"tg:99": seeded.user_id},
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
    binding.id
}

/// @verify=CALLBACK.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_update_is_read_only_from_the_bindings_own_caller() {
    let pg = support::Pg::fresh().await;
    let (api_base, hits) = stub().await;
    let binding_id = binding(&pg, &api_base).await;
    let state = conveyor_api::AppState::connect(support::config(&pg))
        .await
        .expect("the app state");
    let bound = format!("/api/channels/{binding_id}/inbound");
    let unknown = format!("/api/channels/{}/inbound", Uuid::now_v7());

    for (case, path, headers, expected) in [
        ("no secret", &bound, vec![], 401),
        (
            "another secret",
            &bound,
            vec![(SECRET_HEADER, "other")],
            401,
        ),
        (
            "an unknown binding",
            &unknown,
            vec![(SECRET_HEADER, INCOMING_VALUE)],
            200,
        ),
    ] {
        let (body, polled) = watched_body::watched(1024);
        let (status, answer) = watched_body::post(&state, path, &headers, body).await;
        assert_eq!(status, expected, "{case}: {answer}");
        assert!(!polled.load(Ordering::SeqCst), "{case}: the body was read");
    }

    // The binding's own caller is read, up to the route's limit.
    let secret = [(SECRET_HEADER, INCOMING_VALUE)];
    let limit = conveyor_api::routes::channels::MAX_INBOUND_BODY_BYTES;
    let mut update = json!({
        "update_id": 21,
        "message": {"chat": {"id": CHAT_ID}, "from": {"id": 99}, "text": "/help"}
    })
    .to_string();
    update.push_str(&" ".repeat(limit - update.len()));
    let (status, answer) = watched_body::post(&state, &bound, &secret, update.clone().into()).await;
    assert_eq!(status, 200, "{answer}");
    assert!(hits.load(Ordering::SeqCst) >= 1, "the update was handled");
    update.push(' ');
    let (status, answer) = watched_body::post(&state, &bound, &secret, update.into()).await;
    assert_eq!(status, 413, "{answer}");
    assert_eq!(answer["type"], "update_too_large", "{answer}");
}
