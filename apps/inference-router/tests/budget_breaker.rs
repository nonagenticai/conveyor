//! Budget-gate circuit breaker tests for issue #2850.

use std::time::Duration;

use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::billing::{BudgetGate, GateReason, HttpBudgetGate};
use conveyor_inference_router::config::GateMode;
use serde_json::json;

fn gate(base: String) -> HttpBudgetGate {
    HttpBudgetGate::new(base, Duration::from_millis(200), 60, GateMode::Enforce)
        .expect("gate")
        .with_breaker(2, Duration::from_secs(60))
}

async fn deny_stub() -> String {
    async fn handler() -> impl IntoResponse {
        (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({"detail": {"reason": "over_budget"}})),
        )
    }
    let app = Router::new().route("/api/budget/reserve", post(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    format!("http://{address}")
}

/// @verify=IRH-3.1
#[tokio::test]
async fn infra_failures_open_breaker_and_skip_reserve() {
    // Nothing listens on this port: every reserve is an infrastructure failure.
    let gate = gate("http://127.0.0.1:1".to_owned());
    let first = gate.reserve("tenant", 10).await;
    assert_eq!(first.reason, GateReason::Transport);
    let second = gate.reserve("tenant", 10).await;
    assert_eq!(second.reason, GateReason::Transport);
    let third = gate.reserve("tenant", 10).await;
    assert_eq!(third.reason, GateReason::CircuitOpen);
}

/// @verify=IRH-3.2
#[tokio::test]
async fn explicit_deny_does_not_open_breaker() {
    let gate = gate(deny_stub().await);
    for _ in 0..5 {
        let decision = gate.reserve("tenant", 10).await;
        assert_eq!(decision.reason, GateReason::OverBudget);
    }
}
