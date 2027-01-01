//! How many paid calls a licence may have open, how long each of them may take, and how every one
//! ends when the router stops.
//!
//! A paid call outlives its caller so that the provider's own figures are booked, so what bounds a
//! licence is the number of calls it has open, with or without a caller. A call takes its place
//! before its reserve and gives it back once it is booked. Calls on the shared budget are not
//! touched.
//!
//! The limits of one call count from just before its reserve, and each leaves room for the next:
//! its provider attempts end, then the call itself is cut short, then billing lets the hold go.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;

use crate::provider::progress::Progress;

/// How many paid calls one licence may have open in this process. An agent tool runs about ten
/// sub-agents next to its main turn; this leaves room for a second, smaller session.
pub const CALLS_PER_LICENCE: usize = 16;

/// What a paid reserve asks billing to hold for: the longest it accepts, because a hold that lapses
/// under a running call lets the licence spend the same tokens twice.
pub const HOLD_SECONDS: i64 = 600;

/// No provider attempt of a call goes on longer than this after the reserve, whichever hop it is.
const ATTEMPTS_END: Duration = Duration::from_secs(580);

/// A call that is still open this long after its reserve is cut short, and booked while its hold
/// still stands.
const CALL_ENDS: Duration = Duration::from_secs(590);

/// How long open paid calls may go on after the stop signal, unless the configuration says less.
/// The deployment kills the process after 900 seconds; the minute between is for booking them and
/// for writing out the queues.
pub const SHUTDOWN_DRAIN: Duration = Duration::from_secs(840);

/// The longest wait a refused call is told. A place mostly frees up sooner than the limits above
/// say, and common clients ignore a longer wait and retry at once.
const LONGEST_RETRY_AFTER_SECONDS: u64 = 60;

#[derive(Clone)]
pub struct PaidCalls {
    /// When each open call was reserved, per licence.
    open: Arc<Mutex<HashMap<String, Vec<Instant>>>>,
    closing: watch::Sender<bool>,
    attempts_end: Duration,
    call_ends: Duration,
}

impl Default for PaidCalls {
    fn default() -> Self {
        Self::with_limits(ATTEMPTS_END, CALL_ENDS)
    }
}

impl PaidCalls {
    /// Bounds of which a call's attempts end `attempts_end` after its reserve, and the call itself
    /// `call_ends` after it.
    pub fn with_limits(attempts_end: Duration, call_ends: Duration) -> Self {
        Self {
            open: Arc::default(),
            closing: watch::channel(false).0,
            attempts_end,
            call_ends,
        }
    }

    /// End every open paid call now, and each later one as it starts.
    pub fn close(&self) {
        self.closing.send_replace(true);
    }

    /// How many paid calls `licence` has open.
    pub fn open_calls(&self, licence: &str) -> usize {
        let open = self.open.lock().expect("open calls lock");
        open.get(licence).map_or(0, Vec::len)
    }

    /// Take a place for a call that is reserved at `reserved_at`. The error is the number of
    /// seconds after which a licence without a free place may try again: by then its oldest call
    /// has ended, unless that is more than a minute away.
    pub(crate) fn enter(&self, licence: &str, reserved_at: Instant) -> Result<OpenCall, u64> {
        let mut open = self.open.lock().expect("open calls lock");
        let calls = open.entry(licence.to_owned()).or_default();
        if calls.len() >= CALLS_PER_LICENCE {
            let oldest = calls.iter().min().copied().unwrap_or(reserved_at);
            let left = (oldest + self.call_ends).saturating_duration_since(Instant::now());
            let seconds = left.as_secs_f64().ceil() as u64;
            return Err(seconds.clamp(1, LONGEST_RETRY_AFTER_SECONDS));
        }
        calls.push(reserved_at);
        Ok(OpenCall {
            calls: self.clone(),
            licence: licence.to_owned(),
            reserved_at,
        })
    }
}

/// Why a paid call ended without its answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stopped {
    CallerLeft,
    RouterStops,
    OutOfTime,
}

/// The place of one open paid call, given back when this is dropped.
pub(crate) struct OpenCall {
    calls: PaidCalls,
    licence: String,
    reserved_at: Instant,
}

impl std::fmt::Debug for OpenCall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenCall").finish_non_exhaustive()
    }
}

impl OpenCall {
    /// When the last provider attempt of this call ends.
    pub(crate) fn attempts_end(&self) -> Instant {
        self.reserved_at + self.calls.attempts_end
    }

    /// Why this call ends, if it ends now.
    pub(crate) fn why_now(&self) -> Stopped {
        if *self.calls.closing.borrow() {
            Stopped::RouterStops
        } else if self.out_of_time() {
            Stopped::OutOfTime
        } else {
            Stopped::CallerLeft
        }
    }

    pub(crate) fn out_of_time(&self) -> bool {
        Instant::now() >= self.attempts_end()
    }

    /// Resolves when this call must end, whoever waits for it: the router stops, or its time is up.
    /// It does not keep the place taken.
    pub(crate) fn must_end(&self) -> impl Future<Output = Stopped> + Send + use<> {
        let mut closing = self.calls.closing.subscribe();
        let call_ends = self.reserved_at + self.calls.call_ends;
        async move {
            let closed = async {
                if closing.wait_for(|closing| *closing).await.is_err() {
                    std::future::pending::<()>().await;
                }
            };
            tokio::select! {
                biased;
                () = closed => Stopped::RouterStops,
                () = tokio::time::sleep_until(call_ends) => Stopped::OutOfTime,
            }
        }
    }

    /// Resolves when this call must end without its answer: as [`Self::must_end`], or its caller
    /// left and no provider is working on it.
    pub(crate) async fn must_stop(&self, mut progress: watch::Receiver<Progress>) -> Stopped {
        let idle = async {
            let _ = progress.wait_for(Progress::may_stop).await;
        };
        tokio::select! {
            why = self.must_end() => why,
            () = idle => Stopped::CallerLeft,
        }
    }
}

impl Drop for OpenCall {
    fn drop(&mut self) {
        let mut open = self.calls.open.lock().expect("open calls lock");
        if let Some(calls) = open.get_mut(&self.licence) {
            if let Some(place) = calls.iter().position(|at| *at == self.reserved_at) {
                calls.swap_remove(place);
            }
            if calls.is_empty() {
                open.remove(&self.licence);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOON: Duration = Duration::from_millis(20);
    const LATE: Duration = Duration::from_secs(60);

    async fn stops<F: Future<Output = Stopped>>(call: F) -> Option<Stopped> {
        tokio::time::timeout(Duration::from_millis(200), call)
            .await
            .ok()
    }

    /// A call at a provider. It goes on for as long as this is held.
    fn working(abandoned: bool) -> watch::Sender<Progress> {
        let progress = watch::channel(Progress::default()).0;
        progress.send_modify(|progress| {
            progress.contacted = true;
            progress.abandoned = abandoned;
        });
        progress
    }

    #[tokio::test]
    async fn every_call_ends_with_its_time_also_one_that_is_waited_for() {
        for abandoned in [false, true] {
            let progress = working(abandoned);
            let call = PaidCalls::with_limits(SOON, SOON).enter("a", Instant::now());
            let call = call.expect("a place");
            assert_eq!(
                stops(call.must_stop(progress.subscribe())).await,
                Some(Stopped::OutOfTime)
            );
            let call = PaidCalls::default().enter("a", Instant::now());
            let call = call.expect("a place");
            assert_eq!(stops(call.must_stop(progress.subscribe())).await, None);
        }
        assert!(ATTEMPTS_END < CALL_ENDS);
        assert!(CALL_ENDS < Duration::from_secs(HOLD_SECONDS as u64));
        assert!(CALL_ENDS < SHUTDOWN_DRAIN);
    }

    #[test]
    fn a_licence_without_a_free_place_is_told_when_to_come_back() {
        for (limit, expected) in [(LATE * 10, 60), (Duration::from_secs(5), 5), (SOON, 1)] {
            let calls = PaidCalls::with_limits(limit, limit);
            let now = Instant::now();
            let mut places: Vec<_> = (0..CALLS_PER_LICENCE)
                .map(|_| calls.enter("a", now).expect("a place"))
                .collect();
            assert_eq!(calls.enter("a", now).err(), Some(expected));
            assert!(calls.enter("b", now).is_ok());

            places.pop();
            assert!(calls.enter("a", now).is_ok());
            drop(places);
            assert!(calls.open.lock().expect("lock").is_empty());
        }
    }

    #[tokio::test]
    async fn closing_ends_every_call_also_one_that_starts_later() {
        let calls = PaidCalls::default();
        let waited_for = working(false);
        let open = calls.enter("a", Instant::now()).expect("a place");
        calls.close();
        assert_eq!(
            stops(open.must_stop(waited_for.subscribe())).await,
            Some(Stopped::RouterStops)
        );
        let later = calls.enter("a", Instant::now()).expect("a place");
        assert_eq!(stops(later.must_end()).await, Some(Stopped::RouterStops));
        assert_eq!(later.why_now(), Stopped::RouterStops);
    }
}
