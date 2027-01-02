//! A request body that records whether the route asked for it, and one in-process request.

use std::convert::Infallible;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::body::{Body, Bytes};
use serde_json::Value;
use tower::ServiceExt;

const PIECE: usize = 16 * 1024;

/// A body of `pieces` pieces of 16 KiB, made on demand, and whether any piece was asked for.
pub fn watched(pieces: usize) -> (Body, Arc<AtomicBool>) {
    let polled = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&polled);
    let pieces = (0..pieces).map(move |_| {
        seen.store(true, Ordering::SeqCst);
        Ok::<_, Infallible>(Bytes::from_static(&[b' '; PIECE]))
    });
    (Body::from_stream(tokio_stream::iter(pieces)), polled)
}

/// One `POST` through the served router, without a socket between the body and the route.
pub async fn post(
    state: &conveyor_api::AppState,
    path: &str,
    headers: &[(&str, &str)],
    body: Body,
) -> (u16, Value) {
    let mut request = axum::http::Request::post(path);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let response = conveyor_api::app(state.clone())
        .oneshot(request.body(body).expect("the request"))
        .await
        .expect("the route answers");
    let status = response.status().as_u16();
    let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024)
        .await
        .expect("the answer");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}
