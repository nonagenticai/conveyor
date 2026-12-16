//! IRM-4.3: the non-blocking provider status snapshot reports capacity, free slots and waiters.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::provider::Provider;
use conveyor_inference_router::provider::openai::OpenAiProvider;
use serde_json::{Value, json};
use tokio::sync::Notify;

struct BlockingStub {
    arrived: Notify,
    release: Notify,
    calls: AtomicUsize,
}

async fn blocking_handler(
    State(stub): State<Arc<BlockingStub>>,
    Json(_body): Json<Value>,
) -> Response {
    let call = stub.calls.fetch_add(1, Ordering::SeqCst);
    if call == 0 {
        stub.arrived.notify_one();
        stub.release.notified().await;
    }
    Json(json!({
        "id": "chatcmpl-status",
        "model": "status-model",
        "served_model": "status-model",
        "choices": [{"index": 0, "message": {"role": "assistant", "content": "ok"}, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
    }))
    .into_response()
}

async fn start_blocking_stub() -> (std::net::SocketAddr, Arc<BlockingStub>) {
    let stub = Arc::new(BlockingStub {
        arrived: Notify::new(),
        release: Notify::new(),
        calls: AtomicUsize::new(0),
    });
    let app = Router::new()
        .route("/v1/chat/completions", post(blocking_handler))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    (address, stub)
}

/// @verify=IRM-4.3
#[tokio::test]
async fn status_reports_capacity_available_and_waiters() {
    let (address, stub) = start_blocking_stub().await;
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: status-provider\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: status-model\n    max_concurrent: 1\ndefault_chain: [status-provider]\n"
    ))
    .expect("catalog");
    let provider = Arc::new(
        OpenAiProvider::new(
            catalog.provider("status-provider").expect("provider entry"),
            Duration::from_secs(2),
        )
        .expect("provider"),
    );

    let initial = Provider::status(provider.as_ref());
    assert_eq!(initial.capacity, Some(1));
    assert_eq!(initial.available_slots, Some(1));
    assert_eq!(initial.waiters, 0);
    assert_eq!(initial.success_total, 0);
    assert_eq!(initial.error_total, 0);

    let request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "status-model",
        "messages": [{"role": "user", "content": "hold the slot"}],
        "max_tokens": 8
    }))
    .expect("request");

    // Hold the only slot: the stub blocks before answering.
    let first_provider = Arc::clone(&provider);
    let first_request = request.clone();
    let first = tokio::spawn(async move {
        Provider::complete(first_provider.as_ref(), &first_request, None).await
    });
    tokio::time::timeout(Duration::from_secs(2), stub.arrived.notified())
        .await
        .expect("the first completion reached the stub");

    let held = Provider::status(provider.as_ref());
    assert_eq!(held.capacity, Some(1));
    assert_eq!(held.available_slots, Some(0));
    assert_eq!(held.waiters, 0);

    // One more caller waits for the held slot.
    let second_provider = Arc::clone(&provider);
    let second_request = request.clone();
    let second = tokio::spawn(async move {
        Provider::complete(second_provider.as_ref(), &second_request, None).await
    });
    let mut waiting = None;
    for _ in 0..500 {
        let snapshot = Provider::status(provider.as_ref());
        if snapshot.waiters == 1 {
            waiting = Some(snapshot);
            break;
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let waiting = waiting.expect("the second completion must wait for the held slot");
    assert_eq!(waiting.capacity, Some(1));
    assert_eq!(waiting.available_slots, Some(0));
    assert_eq!(waiting.waiters, 1);

    // Cancelling the waiter decrements the waiter count.
    second.abort();
    let _ = second.await;
    let mut cleared = false;
    for _ in 0..500 {
        if Provider::status(provider.as_ref()).waiters == 0 {
            cleared = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    assert!(
        cleared,
        "a cancelled waiter must decrement the waiter count"
    );

    // Releasing the held slot restores capacity and books one passive success.
    stub.release.notify_one();
    let first_result = tokio::time::timeout(Duration::from_secs(2), first)
        .await
        .expect("the first completion finished")
        .expect("task");
    assert!(first_result.is_ok());
    let after = Provider::status(provider.as_ref());
    assert_eq!(after.capacity, Some(1));
    assert_eq!(after.available_slots, Some(1));
    assert_eq!(after.waiters, 0);
    assert_eq!(after.success_total, 1);
    assert_eq!(after.error_total, 0);
}
