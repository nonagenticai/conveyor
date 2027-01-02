//! SIGTERM (Kubernetes) or Ctrl-C — one implementation for every role.
//!
//! [`signal`] is one-shot: it hears a signal only while its future is alive, so it fits a caller
//! that holds ONE such future for the whole life of its work (`serve`, the relays). A loop that
//! creates a new one per pass misses every signal that arrives in between, and once a listener has
//! existed the default "terminate" action is gone too. The worker therefore uses [`Stop`], which
//! listens from the start of the process and remembers what it heard.

use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;

/// Resolve when the process is asked to stop.
pub async fn signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = term => {},
    }
    tracing::info!("shutdown signal received");
}

/// A stop request that is remembered: it can be asked for at any moment, and every clone sees the
/// same moment, so all limits count from the signal itself.
#[derive(Clone, Debug)]
pub struct Stop {
    at: watch::Receiver<Option<Instant>>,
}

impl Stop {
    /// Listen for SIGTERM and Ctrl-C from now on.
    ///
    /// The SIGTERM handler is installed before this returns. A process that cannot install it
    /// must not start: it could then only be killed.
    pub fn listen() -> std::io::Result<Self> {
        let (tx, at) = watch::channel(None);
        #[cfg(unix)]
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
        tokio::spawn(async move {
            let ctrl_c = async {
                if tokio::signal::ctrl_c().await.is_err() {
                    std::future::pending::<()>().await;
                }
            };
            #[cfg(unix)]
            let term = async {
                term.recv().await;
            };
            #[cfg(not(unix))]
            let term = std::future::pending::<()>();
            tokio::select! {
                () = ctrl_c => {},
                () = term => {},
            }
            tracing::info!("shutdown signal received");
            tx.send_replace(Some(Instant::now()));
        });
        Ok(Self { at })
    }

    /// A stop that never comes, for a caller that drives single ticks itself.
    pub fn never() -> Self {
        let (_, at) = watch::channel(None);
        Self { at }
    }

    /// True once the process has been asked to stop.
    pub fn requested(&self) -> bool {
        self.at.borrow().is_some()
    }

    /// Resolve when the process is asked to stop, at once when that has already happened.
    pub async fn wait(&self) {
        let mut at = self.at.clone();
        let requested = at.wait_for(|at| at.is_some()).await.is_ok();
        if !requested {
            // The sender is gone without a request: this stop never comes.
            std::future::pending::<()>().await;
        }
    }

    /// Resolve `limit` after the stop request.
    pub async fn past(&self, limit: Duration) {
        self.wait().await;
        let at = *self.at.borrow();
        if let Some(at) = at {
            tokio::time::sleep_until(at + limit).await;
        }
    }

    /// Pause for `pause`, or until the stop request; true when the process must stop.
    pub async fn within(&self, pause: Duration) -> bool {
        tokio::time::timeout(pause, self.wait()).await.is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_request_made_while_nobody_waits_is_remembered() {
        let (tx, at) = watch::channel(None);
        let stop = Stop { at };
        assert!(!stop.requested());
        assert!(!stop.within(Duration::from_millis(1)).await);

        tx.send_replace(Some(Instant::now()));
        drop(tx);

        assert!(stop.requested());
        assert!(stop.within(Duration::from_secs(5)).await);
        stop.past(Duration::ZERO).await;
    }

    #[tokio::test]
    async fn a_stop_that_never_comes_does_not_resolve() {
        let stop = Stop::never();
        assert!(!stop.requested());
        assert!(!stop.within(Duration::from_millis(5)).await);
    }
}
