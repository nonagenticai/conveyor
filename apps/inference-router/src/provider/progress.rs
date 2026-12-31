//! How far one paid call has come, for the settlement of a call whose caller left before dispatch
//! could report an attempt.
//!
//! The record rides a task local, so the provider that sends the request can mark it without
//! every signature on the way carrying it. A call on the shared budget has none and every function
//! here does nothing.

use std::future::Future;

use tokio::sync::watch;

#[derive(Clone, Debug, Default)]
pub struct Progress {
    /// The attempt under way, by the name its cost event carries.
    pub provider: Option<String>,
    /// That attempt's request went out. False while it waits for a concurrency slot.
    pub contacted: bool,
    /// The caller left.
    pub abandoned: bool,
    /// The caller left and the next attempt was not started for it.
    stopped: bool,
}

impl Progress {
    /// Nobody waits for the answer and no provider is working on one.
    pub fn may_stop(&self) -> bool {
        self.stopped || (self.abandoned && !self.contacted)
    }
}

tokio::task_local! {
    static PROGRESS: watch::Sender<Progress>;
}

/// Run `dispatch` with its attempts recorded in `progress`.
pub async fn record<F: Future>(progress: watch::Sender<Progress>, dispatch: F) -> F::Output {
    PROGRESS.scope(progress, dispatch).await
}

/// An attempt at `provider` begins. For a caller that left, it never does.
pub async fn begin(provider: &str) {
    let abandoned = PROGRESS.try_with(|progress| {
        progress.send_modify(|state| {
            if state.abandoned {
                state.stopped = true;
            } else {
                state.provider = Some(provider.to_owned());
                state.contacted = false;
            }
        });
        progress.borrow().abandoned
    });
    if abandoned.unwrap_or(false) {
        std::future::pending::<()>().await;
    }
}

/// The current attempt's request goes out now.
pub fn contact() {
    let _ = PROGRESS.try_with(|progress| progress.send_modify(|state| state.contacted = true));
}
