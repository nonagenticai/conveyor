//! How long a paid call may go on without its caller, and how every paid call ends when the router
//! stops.
//!
//! A paid call outlives its caller so that the provider's own figures are booked. That is bounded
//! three ways: per licence, by the life of the call's reservation, and by the router's shutdown.
//! A call ended by one of them is booked like any other, never dropped. Calls on the shared budget
//! are not touched.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;

use crate::provider::progress::Progress;

/// How many abandoned paid calls one licence may have running in this process. One more is ended
/// at once.
pub const ABANDONED_PER_LICENCE: usize = 4;

/// What a paid reserve asks billing to hold for: the longest it accepts, because a hold that lapses
/// under a running call lets the licence spend the same tokens twice.
pub const HOLD_SECONDS: i64 = 600;

/// An abandoned call ends this long after its reserve, so it is booked while its hold still stands.
pub(crate) const ABANDONED_LIFETIME: Duration = Duration::from_secs(590);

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
    pub fn with_lifetime(lifetime: Duration) -> Self {
        Self {
            lifetime,
            ..Self::default()
        }
    }

    pub(crate) fn lifetime(&self) -> Duration {
        self.lifetime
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

    /// Resolves when this call must end without its answer: the router stops, or its caller left
    /// and no provider is working on it, its licence has enough abandoned calls already, or `until`
    /// passed.
    pub(crate) async fn must_stop(
        &self,
        licence: &str,
        mut progress: watch::Receiver<Progress>,
        until: Instant,
    ) {
        let abandoned = async {
            let _ = progress.wait_for(|progress| progress.abandoned).await;
            let Some(_slot) = self.take_slot(licence) else {
                return;
            };
            let idle = async {
                let _ = progress.wait_for(Progress::may_stop).await;
            };
            tokio::select! {
                () = idle => {}
                () = tokio::time::sleep_until(until) => {}
            }
        };
        tokio::select! {
            () = self.closed() => {}
            () = abandoned => {}
        }
    }

    fn take_slot(&self, licence: &str) -> Option<AbandonedSlot> {
        let mut abandoned = self.abandoned.lock().expect("abandoned calls lock");
        let running = abandoned.entry(licence.to_owned()).or_default();
        if *running >= ABANDONED_PER_LICENCE {
            return None;
        }
        *running += 1;
        Some(AbandonedSlot {
            calls: self.clone(),
            licence: licence.to_owned(),
        })
    }
}

struct AbandonedSlot {
    calls: PaidCalls,
    licence: String,
}

impl Drop for AbandonedSlot {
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

    /// A call at a provider whose caller left.
    fn abandoned() -> watch::Sender<Progress> {
        let progress = watch::channel(Progress::default()).0;
        progress.send_modify(|progress| {
            progress.contacted = true;
            progress.abandoned = true;
        });
        progress
    }

    async fn stops<F: Future<Output = ()>>(call: F) -> bool {
        tokio::time::timeout(Duration::from_millis(200), call)
            .await
            .is_ok()
    }

    #[tokio::test]
    async fn an_abandoned_call_ends_with_its_hold_and_a_waited_for_one_does_not() {
        let calls = PaidCalls::default();
        let soon = || Instant::now() + Duration::from_millis(20);
        assert!(stops(calls.must_stop("a", abandoned().subscribe(), soon())).await);

        let waited_for = watch::channel(Progress::default()).0;
        assert!(!stops(calls.must_stop("a", waited_for.subscribe(), soon())).await);
        assert!(ABANDONED_LIFETIME < Duration::from_secs(HOLD_SECONDS as u64));
    }

    #[tokio::test]
    async fn a_licence_at_its_limit_holds_up_no_other_licence_and_gets_its_slots_back() {
        let calls = PaidCalls::default();
        let later = Instant::now() + Duration::from_secs(60);
        let running: Vec<_> = (0..ABANDONED_PER_LICENCE)
            .map(|_| calls.take_slot("a").expect("a free slot"))
            .collect();
        assert!(stops(calls.must_stop("a", abandoned().subscribe(), later)).await);
        assert!(!stops(calls.must_stop("b", abandoned().subscribe(), later)).await);

        drop(running);
        assert!(!stops(calls.must_stop("a", abandoned().subscribe(), later)).await);
        assert!(calls.abandoned.lock().expect("lock").is_empty());
    }

    #[tokio::test]
    async fn closing_ends_every_call_also_one_that_starts_later() {
        let calls = PaidCalls::default();
        let later = Instant::now() + Duration::from_secs(60);
        let waited_for = watch::channel(Progress::default()).0;
        let open = calls.must_stop("a", waited_for.subscribe(), later);
        calls.close();
        assert!(stops(open).await);
        assert!(stops(calls.must_stop("a", waited_for.subscribe(), later)).await);
    }
}
