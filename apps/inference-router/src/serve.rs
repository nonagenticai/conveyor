//! Serving until the stop signal, and ending the paid calls that are still open then.

use std::future::Future;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::TcpListener;

use crate::state::AppState;

/// Serve until `stop` resolves and every connection has ended. A paid call that is still open
/// `paid_drain` after `stop` is ended and booked; so is, once the connections are gone, every paid
/// call whose caller left. Wait for `AppState::stream_tasks` afterwards: it writes the bookings.
pub async fn serve<F>(
    listener: TcpListener,
    state: AppState,
    stop: F,
    paid_drain: Duration,
) -> std::io::Result<()>
where
    F: Future<Output = ()> + Send + 'static,
{
    let paid_calls = state.paid_calls().clone();
    let draining = paid_calls.clone();
    let served = axum::serve(
        listener,
        crate::router::router(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        stop.await;
        tokio::spawn(async move {
            tokio::time::sleep(paid_drain).await;
            draining.close();
        });
    })
    .await;
    paid_calls.close();
    served
}
