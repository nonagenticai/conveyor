//! How far one paid call has come, for the settlement of a call whose caller left before dispatch
//! could report an attempt.
//!
//! The record rides a task local, so the provider that sends the request can mark it without
//! every signature on the way carrying it. A call on the shared budget has none and every function
//! here does nothing.

use std::future::Future;
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;

use crate::routing::ProviderAttempt;

#[derive(Clone, Debug, Default)]
pub struct Progress {
    /// The attempts that ended, without their bodies.
    pub finished: Vec<ProviderAttempt>,
    /// The attempt under way, by the name its cost event carries.
    pub provider: Option<String>,
    /// The policy hop of the attempt under way; `None` outside a tenant policy.
    pub hop: Option<i16>,
    /// The latest attempt's request went out. False while it waits for a concurrency slot.
    pub contacted: bool,
    /// The caller left.
    pub abandoned: bool,
    /// When the last attempt must have ended; `None` for no limit.
    pub attempts_end: Option<Instant>,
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

/// The next attempt is the one of policy hop `index`.
pub fn at_hop(index: i16) {
    let _ = PROGRESS.try_with(|progress| progress.send_modify(|state| state.hop = Some(index)));
}

/// The connection was refused: the request never went out after all.
pub fn unreached() {
    let _ = PROGRESS.try_with(|progress| progress.send_modify(|state| state.contacted = false));
}

/// How long the attempts of this paid call may still take. `None` is no limit, as for every call
/// nothing is recorded for.
pub fn time_left() -> Option<Duration> {
    let end = PROGRESS.try_with(|progress| progress.borrow().attempts_end);
    end.ok()
        .flatten()
        .map(|end| end.saturating_duration_since(Instant::now()))
}

/// Whether the current attempt's request went out. False for a call nothing is recorded for.
pub fn contacted() -> bool {
    PROGRESS
        .try_with(|progress| progress.borrow().contacted)
        .unwrap_or(false)
}

/// The attempt under way ended as `attempt`.
pub fn finish(attempt: &ProviderAttempt) {
    let _ = PROGRESS.try_with(|progress| {
        progress.send_modify(|state| {
            state.provider = None;
            state.finished.push(ProviderAttempt {
                bodies: None,
                ..attempt.clone()
            });
        });
    });
}

/// The attempt that just ended, now with its policy hop.
pub fn attribute(attempt: &ProviderAttempt) {
    let _ = PROGRESS.try_with(|progress| {
        progress.send_modify(|state| {
            if let Some(finished) = state.finished.last_mut() {
                finished.credential_id = attempt.credential_id;
                finished.hop_index = attempt.hop_index;
                finished.hop_reason = attempt.hop_reason;
            }
        });
    });
}
