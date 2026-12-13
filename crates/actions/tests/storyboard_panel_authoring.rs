//! #2433 P2 — per-panel authoring: a lock-versioned rewrite and a generated, attached image.
//!
//! `cargo test -p conveyor-actions --test storyboard_panel_authoring`.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::extract::State;
use axum::http::HeaderMap;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn key(prefix: &str) -> String {
    format!("{prefix}-{}", Uuid::now_v7().simple())
}

fn tiny_png() -> Vec<u8> {
    vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// One local stand-in for the estate image host, recording the one request it served.
struct ImageHost {
    base: String,
    hits: Arc<AtomicUsize>,
    body: Arc<std::sync::Mutex<Option<Value>>>,
    task: tokio::task::JoinHandle<()>,
}

impl ImageHost {
    async fn start() -> ImageHost {
        #[derive(Clone)]
        struct State_ {
            hits: Arc<AtomicUsize>,
            body: Arc<std::sync::Mutex<Option<Value>>>,
        }
        async fn image(
            State(state): State<State_>,
            _headers: HeaderMap,
            axum::Json(body): axum::Json<Value>,
        ) -> axum::Json<Value> {
            state.hits.fetch_add(1, Ordering::SeqCst);
            *state
                .body
                .lock()
                .unwrap_or_else(|poison| poison.into_inner()) = Some(body);
            axum::Json(json!({
                "data": [{"b64_json": base64(&tiny_png())}],
                "created": 1,
                "size": "512x512",
            }))
        }
        let hits = Arc::new(AtomicUsize::new(0));
        let body = Arc::new(std::sync::Mutex::new(None));
        let state = State_ {
            hits: hits.clone(),
            body: body.clone(),
        };
        let app = axum::Router::new()
            .route("/v1/images/generations", axum::routing::post(image))
            .with_state(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the image stub");
        let addr = listener.local_addr().expect("the image stub's address");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        ImageHost {
            base: format!("http://{addr}"),
            hits,
            body,
            task,
        }
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    fn body(&self) -> Value {
        self.body
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
            .unwrap_or(Value::Null)
    }
}

impl Drop for ImageHost {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// The tenant's registered destination is the only host the transport dials.
async fn register_image_destination(pg: &support::Pg, tenant: Uuid, base: &str) {
    sqlx::query(
        "ALTER TABLE tenant_service_endpoint
         DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape",
    )
    .execute(&pg.super_pool)
    .await
    .expect("drop the https-only shape for the loopback stub");
    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
         VALUES ($1, 'image_gen', $2)
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = excluded.destination_url",
    )
    .bind(tenant)
    .bind(base)
    .execute(&pg.super_pool)
    .await
    .expect("register the tenant image destination");
}

async fn create_board(running: &support::Running, board_key: &str) -> Value {
    let (status, body) = running
        .invoke(
            "storyboards.create",
            TOKEN,
            json!({
                "key": board_key,
                "title": "Two panels",
                "scenes": [{
                    "title": "One",
                    "panels": [
                        {"action_description": "first", "duration_seconds": 2.0},
                        {"action_description": "second", "duration_seconds": 2.0}
                    ]
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    body["output"].clone()
}

async fn get_board(running: &support::Running, id: &str) -> Value {
    let (status, body) = running
        .invoke(
            "storyboards.get",
            TOKEN,
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    body["output"].clone()
}

/// A rewrite under the panel's lock changes only that panel and advances its lock; a stale lock
/// is refused and mutates nothing.
// @verify=STB.P2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn panel_rewrite_is_lock_versioned() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let board = create_board(&running, &key("rewrite")).await;
    let id = board["id"].as_str().expect("the board id").to_owned();
    let panels = board["scenes"][0]["panels"]
        .as_array()
        .expect("the panels")
        .clone();
    let first = panels[0]["id"].as_str().expect("panel one").to_owned();
    let second = panels[1]["id"].as_str().expect("panel two").to_owned();
    assert_eq!(panels[0]["lock_version"], json!(1));

    // A stale lock refuses the call and changes no panel.
    let (status, body) = running
        .invoke(
            "storyboards.panel_rewrite",
            TOKEN,
            json!({"id": id, "panel_id": first, "instruction": "a close-up", "lock_version": 99}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("storyboard.version_mismatch"), "{body}");
    assert_eq!(body["current"]["id"], json!(id), "{body}");
    let after_stale = get_board(&running, &id).await;
    assert_eq!(after_stale["scenes"], board["scenes"], "nothing changed");

    // The current lock lands: only the addressed panel changes, and its lock advances.
    let (status, body) = running
        .invoke(
            "storyboards.panel_rewrite",
            TOKEN,
            json!({
                "id": id,
                "panel_id": first,
                "instruction": "the lantern lifts into frame",
                "lock_version": 1,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rewritten = body["output"].clone();
    assert_eq!(
        rewritten["scenes"][0]["panels"][0]["action_description"],
        json!("the lantern lifts into frame")
    );
    assert_eq!(
        rewritten["scenes"][0]["panels"][0]["lock_version"],
        json!(2)
    );
    assert_eq!(
        rewritten["scenes"][0]["panels"][1]["action_description"],
        json!("second"),
        "the other panel is untouched"
    );
    assert_eq!(
        rewritten["scenes"][0]["panels"][1]["lock_version"],
        json!(1)
    );

    // The old lock is now stale and the board is unchanged by the refusal.
    let (status, body) = running
        .invoke(
            "storyboards.panel_rewrite",
            TOKEN,
            json!({"id": id, "panel_id": first, "instruction": "late edit", "lock_version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    let after = get_board(&running, &id).await;
    assert_eq!(after["scenes"], rewritten["scenes"]);

    let _ = second;
    running.shutdown().await;
}

/// A panel image is generated through the tenant's one provider transport, stored, and attached
/// to exactly the addressed panel with the producing job id; a stale lock refuses before the
/// render is spent.
// @verify=STB.P2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn panel_image_is_generated_and_attached() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = ImageHost::start().await;
    register_image_destination(&pg, seeded.tenant_id, &host.base).await;
    let running = support::Running::start(&pg).await;

    let board = create_board(&running, &key("image")).await;
    let id = board["id"].as_str().expect("the board id").to_owned();
    let panels = board["scenes"][0]["panels"]
        .as_array()
        .expect("the panels")
        .clone();
    let first = panels[0]["id"].as_str().expect("panel one").to_owned();
    let second = panels[1]["id"].as_str().expect("panel two").to_owned();

    let (status, body) = running
        .invoke(
            "storyboards.panel_image",
            TOKEN,
            json!({
                "id": id,
                "panel_id": first,
                "prompt": "a lighthouse at dusk",
                "size": "512x512",
                "seed": 7,
                "lock_version": 1,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(host.hits(), 1, "one render, one charge");
    assert_eq!(host.body()["prompt"], json!("a lighthouse at dusk"));
    assert_eq!(host.body()["size"], json!("512x512"));
    assert_eq!(host.body()["seed"], json!(7));

    let generated = body["output"].clone();
    let image = &generated["scenes"][0]["panels"][0]["image"];
    assert!(
        image.is_object(),
        "the addressed panel gains an image: {generated}"
    );
    assert!(
        image["job_id"].is_string(),
        "the record carries the job id: {image}"
    );
    assert!(
        image["document_id"].is_string(),
        "the record carries the stored document: {image}"
    );
    assert_eq!(image["content_type"], json!("image/png"));
    assert!(
        generated["scenes"][0]["panels"][1]["image"].is_null(),
        "no other panel gains the image: {generated}"
    );

    // A read agrees, and the image hangs off the addressed panel only.
    let read = get_board(&running, &id).await;
    assert_eq!(
        read["scenes"][0]["panels"][0]["image"],
        image.clone(),
        "reading the board shows the same image"
    );
    assert!(read["scenes"][0]["panels"][1]["image"].is_null());

    // The panel lock advanced with the attach; a stale submit is refused before any render.
    assert_eq!(
        read["scenes"][0]["panels"][0]["lock_version"],
        json!(2),
        "the panel lock advances"
    );
    let (status, body) = running
        .invoke(
            "storyboards.panel_image",
            TOKEN,
            json!({"id": id, "panel_id": first, "prompt": "late", "lock_version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("storyboard.version_mismatch"), "{body}");
    assert_eq!(host.hits(), 1, "a stale submit spends nothing");

    let _ = second;
    running.shutdown().await;
}
