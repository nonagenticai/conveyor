//! #2738 F1 (P1) — `produce.film_storyboard`: an invalid spine is refused before any model call
//! is bought, and a valid spine stores a storyboard document through the shared document writer.

#[path = "support/mod.rs"]
mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::extract::State;
use serde_json::{Value, json};
use uuid::Uuid;

/// One test at a time: the inference destination is process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const INFERENCE_URL: &str = "CONVEYOR_EXTERNAL_INFERENCE_URL";

struct Stub {
    base: String,
    hits: Arc<AtomicUsize>,
}

async fn answer(
    State(hits): State<Arc<AtomicUsize>>,
    body: Option<axum::Json<Value>>,
) -> axum::Json<Value> {
    hits.fetch_add(1, Ordering::SeqCst);
    let user_turn = body
        .as_ref()
        .and_then(|axum::Json(body)| body.get("messages"))
        .and_then(Value::as_array)
        .and_then(|messages| {
            messages
                .iter()
                .rev()
                .find(|message| message.get("role").and_then(Value::as_str) == Some("user"))
        })
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let scenes: Vec<Value> = serde_json::from_str::<Value>(user_turn)
        .ok()
        .and_then(|request| request.get("scenes").and_then(Value::as_array).cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|scene| scene.get("id").and_then(Value::as_str).map(str::to_owned))
        .map(|id| {
            json!({
                "id": id,
                "visual": format!("visual for {id}"),
                "narration": format!("narration for {id}"),
            })
        })
        .collect();
    let content = json!({"scenes": scenes}).to_string();
    axum::Json(json!({
        "choices": [{
            "finish_reason": "stop",
            "message": {"role": "assistant", "content": content}
        }]
    }))
}

impl Stub {
    async fn start() -> Stub {
        let hits = Arc::new(AtomicUsize::new(0));
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(hits.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the inference stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            hits,
        }
    }

    fn calls(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

fn valid_scenes() -> Value {
    let spine = [
        ("B1", 8.0, "clip"),
        ("B2", 10.0, "slide"),
        ("B3", 8.0, "clip"),
        ("B4", 16.0, "clip"),
        ("B5", 8.0, "clip"),
        ("B6", 9.0, "still"),
        ("B7", 8.0, "clip"),
        ("B8", 8.0, "clip"),
    ];
    json!(
        spine
            .iter()
            .map(|&(id, seconds, kind)| json!({
                "id": id,
                "seconds": seconds,
                "kind": kind,
                "source": if kind == "clip" { Some("part-a") } else { None },
                "slide": if kind == "slide" { Some("S02") } else { None },
            }))
            .collect::<Vec<_>>()
    )
}

async fn document_count(pg: &support::Pg, tenant_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1")
        .bind(tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count stored documents")
}

// @verify=FST-1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn duplicate_and_zero_second_scenes_refused_before_model_call() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Stub::start().await;
    support::set_env(INFERENCE_URL, &stub.base);
    let running = support::Running::start(&pg).await;

    // A spine repeating B1 is refused with a field-scoped code and no model call.
    let (status, body) = running
        .invoke(
            "produce.film_storyboard",
            "dev:alice",
            json!({
                "brief": "the burger persona demo film",
                "target_duration_ms": 75_000,
                "scenes": [
                    {"id": "B1", "seconds": 8.0, "kind": "clip", "source": "part-a"},
                    {"id": "B1", "seconds": 10.0, "kind": "slide", "slide": "S02"}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "duplicate scene ids are refused: {body}");
    assert_eq!(body["errors"][0]["field"], "scenes[1].id", "{body}");
    assert_eq!(body["errors"][0]["code"], "duplicate_id", "{body}");
    assert!(
        body["errors"][0]["detail"].to_string().contains("B1"),
        "{body}"
    );
    assert_eq!(stub.calls(), 0, "no model call for a duplicate spine");
    assert_eq!(document_count(&pg, seeded.tenant_id).await, 0);

    // A zero-second scene is refused with a field-scoped code and no model call.
    let (status, body) = running
        .invoke(
            "produce.film_storyboard",
            "dev:alice",
            json!({
                "brief": "the burger persona demo film",
                "target_duration_ms": 75_000,
                "scenes": [
                    {"id": "B1", "seconds": 0.0, "kind": "clip", "source": "part-a"}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a zero-second scene is refused: {body}");
    assert_eq!(body["errors"][0]["field"], "scenes[0].seconds", "{body}");
    assert_eq!(body["errors"][0]["code"], "zero_duration", "{body}");
    assert_eq!(stub.calls(), 0, "no model call for a zero-second spine");
    assert_eq!(document_count(&pg, seeded.tenant_id).await, 0);

    // A valid spine buys one model call and stores the storyboard document.
    let (status, body) = running
        .invoke(
            "produce.film_storyboard",
            "dev:alice",
            json!({
                "brief": "the burger persona demo film",
                "target_duration_ms": 75_000,
                "scenes": valid_scenes(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the valid spine succeeds: {body}");
    assert_eq!(stub.calls(), 1, "one model call for the valid spine");
    assert_eq!(body["output"]["scene_count"], json!(8));
    assert_eq!(body["output"]["total_duration_ms"], json!(75_000));
    let document_id = Uuid::parse_str(
        body["output"]["document_id"]
            .as_str()
            .expect("the stored document id"),
    )
    .expect("the document id is a uuid");
    assert_eq!(document_count(&pg, seeded.tenant_id).await, 1);

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the document read");
    let loaded = conveyor_actions::documents::actions::fetch_bytes(
        &mut tx,
        seeded.tenant,
        document_id,
        "film_storyboard_test",
    )
    .await
    .expect("fetch the stored storyboard");
    tx.commit().await.expect("commit the document read");
    let stored: Value = serde_json::from_slice(&loaded.bytes).expect("the storyboard is JSON");
    assert_eq!(stored["schema"], "film.storyboard/1");
    assert_eq!(stored["total_duration_ms"], json!(75_000));
    let scenes = stored["scenes"].as_array().expect("the stored scenes");
    assert_eq!(scenes.len(), 8);
    assert_eq!(scenes[0]["id"], "B1");
    assert_eq!(scenes[0]["visual"], "visual for B1");
    assert_eq!(scenes[0]["narration"], "narration for B1");
}
