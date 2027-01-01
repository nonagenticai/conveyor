//! How long a paid call may go on without its caller, and how every paid call ends when the router
//! stops.
//!
//! A paid call outlives its caller so that the provider's own figures are booked. What a licence
//! leaves running is limited at the door: while it has [`ABANDONED_PER_LICENCE`] such calls, its
//! next paid call is refused. A call that was let in is only cut short at the end of its
//! reservation or of the router, and is booked then. Calls on the shared budget are not touched.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;

use crate::provider::progress::Progress;

/// While a licence has this many abandoned paid calls running in this process, it gets no new one.
pub const ABANDONED_PER_LICENCE: usize = 4;
/// The limit to come.
pub const CALLS_PER_LICENCE: usize = 16;

/// What a paid reserve asks billing to hold for: the longest it accepts, because a hold that lapses
/// under a running call lets the licence spend the same tokens twice.
pub const HOLD_SECONDS: i64 = 600;

/// An abandoned call ends this long after its reserve, so it is booked while its hold still stands.
const ABANDONED_LIFETIME: Duration = Duration::from_secs(590);

/// How long open paid calls may go on after the stop signal. The deployment's termination grace
/// period must be longer, or the process is killed before they are booked.
pub const SHUTDOWN_DRAIN: Duration = Duration::from_secs(840);

#[derive(Clone)]
pub struct PaidCalls {
    abandoned: Arc<Mutex<HashMap<String, usize>>>,
    closing: watch::Sender<bool>,
    lifetime: Duration,
}

impl Default for PaidCalls {
    fn default() -> Self {
        Self {
            abandoned: Arc::default(),
            closing: watch::channel(false).0,
            lifetime: ABANDONED_LIFETIME,
        }
    }
}

impl PaidCalls {
    /// Bounds whose abandoned calls end `lifetime` after their reserve.
    pub fn with_limits(_attempts_end: Duration, call_ends: Duration) -> Self {
        Self::with_lifetime(call_ends)
    }

    /// How many paid calls `licence` has open: not counted yet.
    pub fn open_calls(&self, _licence: &str) -> usize {
        0
    }

    pub fn with_lifetime(lifetime: Duration) -> Self {
        Self {
            lifetime,
            ..Self::default()
        }
    }

    /// End every open paid call now, and each later one as it starts.
    pub fn close(&self) {
        self.closing.send_replace(true);
    }

    /// Resolves once [`Self::close`] was called.
    pub fn closed(&self) -> impl Future<Output = ()> + Send + use<> {
        let mut closing = self.closing.subscribe();
        async move {
            if closing.wait_for(|closing| *closing).await.is_err() {
                std::future::pending::<()>().await;
            }
        }
    }

    pub(crate) fn is_closed(&self) -> bool {
        *self.closing.borrow()
    }

    /// Whether `licence` left so many paid calls running that it gets no new one.
    pub(crate) fn at_limit(&self, licence: &str) -> bool {
        let abandoned = self.abandoned.lock().expect("abandoned calls lock");
        abandoned
            .get(licence)
            .is_some_and(|running| *running >= ABANDONED_PER_LICENCE)
    }

    /// Resolves when this call must end without its answer: the router stops, or its caller left
    /// and either no provider is working on it or the reservation made at `reserved_at` runs out.
    pub(crate) async fn must_stop(
        &self,
        licence: &str,
        mut progress: watch::Receiver<Progress>,
        reserved_at: Instant,
    ) -> Stopped {
        let left = async {
            let _ = progress.wait_for(|progress| progress.abandoned).await;
            let _running = self.count(licence);
            let idle = async {
                let _ = progress.wait_for(Progress::may_stop).await;
            };
            tokio::select! {
                () = idle => {}
                () = tokio::time::sleep_until(reserved_at + self.lifetime) => {}
            }
        };
        tokio::select! {
            () = self.closed() => Stopped::RouterStops,
            () = left => Stopped::CallerLeft,
        }
    }

    fn count(&self, licence: &str) -> Abandoned {
        let mut abandoned = self.abandoned.lock().expect("abandoned calls lock");
        *abandoned.entry(licence.to_owned()).or_default() += 1;
        Abandoned {
            calls: self.clone(),
            licence: licence.to_owned(),
        }
    }
}

/// Why a paid call ended without its answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stopped {
    CallerLeft,
    RouterStops,
}

/// One abandoned call that is still running.
struct Abandoned {
    calls: PaidCalls,
    licence: String,
}

impl Drop for Abandoned {
    fn drop(&mut self) {
        let mut abandoned = self.calls.abandoned.lock().expect("abandoned calls lock");
        if let Some(running) = abandoned.get_mut(&self.licence) {
            *running -= 1;
            if *running == 0 {
                abandoned.remove(&self.licence);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A call at a provider whose caller left. It goes on for as long as this is held.
    fn abandoned() -> watch::Sender<Progress> {
        let progress = watch::channel(Progress::default()).0;
        progress.send_modify(|progress| {
            progress.contacted = true;
            progress.abandoned = true;
        });
        progress
    }

    async fn stops<F: Future<Output = Stopped>>(call: F) -> Option<Stopped> {
        tokio::time::timeout(Duration::from_millis(200), call)
            .await
            .ok()
    }

    #[tokio::test]
    async fn an_abandoned_call_ends_with_its_hold_and_a_waited_for_one_does_not() {
        let calls = PaidCalls::with_lifetime(Duration::from_millis(20));
        let left = abandoned();
        let call = calls.must_stop("a", left.subscribe(), Instant::now());
        assert_eq!(stops(call).await, Some(Stopped::CallerLeft));

        let waited_for = watch::channel(Progress::default()).0;
        let call = calls.must_stop("a", waited_for.subscribe(), Instant::now());
        assert_eq!(stops(call).await, None);
        assert!(ABANDONED_LIFETIME < Duration::from_secs(HOLD_SECONDS as u64));
    }

    #[tokio::test]
    async fn a_licence_at_its_limit_holds_up_no_other_licence_and_cuts_no_call_short() {
        let calls = PaidCalls::default();
        let running: Vec<_> = (0..ABANDONED_PER_LICENCE)
            .map(|_| {
                assert!(!calls.at_limit("a"));
                calls.count("a")
            })
            .collect();
        assert!(calls.at_limit("a"));
        assert!(!calls.at_limit("b"));
        // One that was let in before still runs on.
        let left = abandoned();
        let call = calls.must_stop("a", left.subscribe(), Instant::now());
        assert_eq!(stops(call).await, None);

        drop(running);
        assert!(!calls.at_limit("a"));
        assert!(calls.abandoned.lock().expect("lock").is_empty());
    }

    #[tokio::test]
    async fn closing_ends_every_call_also_one_that_starts_later() {
        let calls = PaidCalls::default();
        let waited_for = watch::channel(Progress::default()).0;
        let open = calls.must_stop("a", waited_for.subscribe(), Instant::now());
        calls.close();
        assert_eq!(stops(open).await, Some(Stopped::RouterStops));
        let later = calls.must_stop("a", waited_for.subscribe(), Instant::now());
        assert_eq!(stops(later).await, Some(Stopped::RouterStops));
    }
}
