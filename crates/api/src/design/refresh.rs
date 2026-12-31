//! The background refresh behind the public design view (#4600).
//!
//! One task per process owns the view. Requests read its result and never build, so a client
//! that disconnects cancels nothing and any number of requests cost one build.
//!
//! **Freshness.** Every [`Pace::check_every`] the task runs one cheap check. A rebuild starts when
//! the tenant's newest event moved and [`Pace::min_interval`] has passed since the last build
//! ended, or when the view is [`Pace::rebuild_after`] old. With a build that takes `B`, a change
//! that writes an event is visible after at most `2 B + min_interval + check_every`. A change
//! that writes none, or whose event the marker misses, waits for the age instead: at most
//! `2 B + rebuild_after + check_every`. A failed or discarded build adds its own time to both.
//!
//! **Withdrawal.** The same check asks whether every row the view shows is still public. One that
//! is not drops the view: requests then wait for a build that has read the withdrawal. A view is
//! served only while its last good check is younger than [`Pace::check_bound`], so a check that
//! is slow or fails closes the window instead of extending it. A finished build is checked
//! before it is served, because a row can be withdrawn while the build runs.
//!
//! Each withdrawal therefore costs the readers one build. When rows that a running build has
//! read are withdrawn all the time, no build is ever served.
//!
//! **Failure.** A failed build keeps the last view, marked stale, until its data is
//! [`Pace::max_age`] old. After that nothing is served until a build succeeds.

use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::{MissedTickBehavior, timeout, timeout_at};

/// The task's intervals and bounds.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pace {
    /// How often the served view is checked against the database.
    pub check_every: Duration,
    /// How long one check may take.
    pub check_timeout: Duration,
    /// A view is served only while its last good check is younger than this: the longest the
    /// origin can serve a withdrawn row.
    pub check_bound: Duration,
    /// The pause between the end of one build and a rebuild for changed data.
    pub min_interval: Duration,
    /// A view this old is rebuilt even when no event says that its data changed.
    pub rebuild_after: Duration,
    /// The pause after a failed build.
    pub retry_after: Duration,
    /// How long one build may take.
    pub build_timeout: Duration,
    /// A view whose data is this old is not served.
    pub max_age: Duration,
    /// How long a request waits when there is no view to serve.
    pub wait: Duration,
}

/// The production pace. The proxy in front gives up at 100 s, so a waiting request answers
/// before that.
pub(super) const PACE: Pace = Pace {
    check_every: Duration::from_secs(10),
    check_timeout: Duration::from_secs(10),
    check_bound: Duration::from_secs(30),
    min_interval: Duration::from_secs(120),
    rebuild_after: Duration::from_secs(600),
    retry_after: Duration::from_secs(30),
    build_timeout: Duration::from_secs(300),
    max_age: Duration::from_secs(900),
    wait: Duration::from_secs(90),
};

/// Why there is no view to serve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reason {
    /// The configured slug names no tenant.
    UnknownTenant,
    /// The database could not be read, or not in time.
    Database,
    /// The first view, or the one after a withdrawal, is still being built.
    Building,
}

/// The change marker of [`conveyor_store::public_rows::PublicCheck`].
pub(super) type Marker = (i64, i64);

/// What a check found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Checked {
    /// A row the view shows is no longer public.
    pub withdrawn: bool,
    /// The change marker now; a view built at another marker is out of date.
    pub marker: Marker,
}

/// Where views come from. The routes use the database; the tests drive the task directly.
pub(super) trait Source: Send + Sync + 'static {
    /// One built view.
    type View: Send + Sync + 'static;
    /// Build a view and name the change marker read before it.
    fn build(&self) -> impl Future<Output = Result<(Self::View, Marker), Reason>> + Send;
    /// Check a view against the data as it is now.
    fn check(&self, view: &Self::View) -> impl Future<Output = Result<Checked, Reason>> + Send;
}

/// A view that may be served.
struct Held<V> {
    view: Arc<V>,
    marker: Marker,
    /// When the build that read this data started.
    read_at: Instant,
    /// When the last check that found nothing withdrawn started.
    checked_at: Instant,
}

/// What requests see.
struct Slot<V> {
    held: Option<Held<V>>,
    building: bool,
    /// The outcome of the last build, when it failed.
    failure: Option<Reason>,
}

/// The answer to one look at the slot.
enum Look<V> {
    Serve(Arc<V>, bool),
    Wait,
    Refuse(Reason),
}

impl<V> Slot<V> {
    fn look(&self, pace: &Pace) -> Look<V> {
        if let Some(held) = &self.held
            && held.checked_at.elapsed() < pace.check_bound
            && held.read_at.elapsed() < pace.max_age
        {
            return Look::Serve(Arc::clone(&held.view), self.failure.is_some());
        }
        if self.building || (self.held.is_none() && self.failure.is_none()) {
            return Look::Wait;
        }
        Look::Refuse(self.failure.unwrap_or(Reason::Database))
    }
}

/// The view of one process and the task that refreshes it.
pub(super) struct Refresher<V> {
    slot: watch::Sender<Slot<V>>,
    task: std::sync::Mutex<Option<JoinHandle<()>>>,
}

impl<V: Send + Sync + 'static> Refresher<V> {
    pub(super) fn new() -> Self {
        Self {
            slot: watch::Sender::new(Slot {
                held: None,
                building: false,
                failure: None,
            }),
            task: std::sync::Mutex::new(None),
        }
    }

    /// Start the task unless it runs. A task that ended by a panic is started again.
    pub(super) fn start<S: Source<View = V>>(&self, pace: Pace, source: impl FnOnce() -> S) {
        let mut task = self
            .task
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if task.as_ref().is_none_or(JoinHandle::is_finished) {
            *task = Some(tokio::spawn(run(
                Arc::new(source()),
                self.slot.clone(),
                pace,
            )));
        }
    }

    /// Whether the task was ever started.
    pub(super) fn started(&self) -> bool {
        self.task
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
    }

    /// The view to serve and whether its last refresh failed. Waits at most [`Pace::wait`], and
    /// only when there is no view that may be served.
    pub(super) async fn view(&self, pace: &Pace) -> Result<(Arc<V>, bool), Reason> {
        let deadline = tokio::time::Instant::now() + pace.wait;
        let mut slot = self.slot.subscribe();
        loop {
            let look = slot.borrow_and_update().look(pace);
            match look {
                Look::Serve(view, stale) => return Ok((view, stale)),
                Look::Refuse(reason) => return Err(reason),
                Look::Wait => {}
            }
            if !matches!(timeout_at(deadline, slot.changed()).await, Ok(Ok(()))) {
                return Err(Reason::Building);
            }
        }
    }
}

/// A build in flight: when it started and its own task.
type Build<V> = (Instant, JoinHandle<Result<(V, Marker), Reason>>);

async fn run<S: Source>(source: Arc<S>, slot: watch::Sender<Slot<S::View>>, pace: Pace) {
    let mut build: Option<Build<S::View>> = None;
    let mut not_before = Instant::now();
    let mut changed = false;
    let mut tick = tokio::time::interval(pace.check_every);
    tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        let held = slot
            .borrow()
            .held
            .as_ref()
            .map(|held| held.read_at.elapsed());
        let due = held.is_none_or(|age| changed || age >= pace.rebuild_after);
        if build.is_none() && due && Instant::now() >= not_before {
            let source = Arc::clone(&source);
            // Its own task: a panic in a build is a failed build, and the checks go on meanwhile.
            let task = tokio::spawn(async move {
                timeout(pace.build_timeout, source.build())
                    .await
                    .unwrap_or(Err(Reason::Database))
            });
            build = Some((Instant::now(), task));
            slot.send_modify(|slot| slot.building = true);
        }
        tokio::select! {
            (read_at, built) = finished(&mut build), if build.is_some() => {
                build = None;
                let outcome = match built {
                    Ok((view, marker)) => admit(&*source, view, marker, read_at, &pace).await,
                    Err(reason) => Err(Some(reason)),
                };
                // A build overtaken by a withdrawal is not a failure, and readers wait for the next.
                let pause = match &outcome {
                    Ok(_) => pace.min_interval,
                    Err(None) => Duration::ZERO,
                    Err(Some(_)) => pace.retry_after,
                };
                not_before = Instant::now() + pause;
                changed = false;
                slot.send_modify(|slot| {
                    slot.building = false;
                    match outcome {
                        Ok(held) => {
                            slot.held = Some(held);
                            slot.failure = None;
                        }
                        Err(reason) => slot.failure = reason,
                    }
                });
            }
            _ = tick.tick() => {
                if let Some(now) = recheck(&*source, &slot, &pace).await {
                    changed = now.changed;
                    if now.withdrawn {
                        not_before = Instant::now();
                    }
                }
            }
        }
    }
}

/// The build in flight, when it ends. Safe to drop and call again.
async fn finished<V>(build: &mut Option<Build<V>>) -> (Instant, Result<(V, Marker), Reason>) {
    let Some((read_at, task)) = build else {
        return std::future::pending().await;
    };
    let read_at = *read_at;
    match task.await {
        Ok(built) => (read_at, built),
        Err(error) => {
            tracing::error!(%error, "the public view build stopped");
            (read_at, Err(Reason::Database))
        }
    }
}

/// Check a finished build before it is served. `Err(None)` is a build that was overtaken by a
/// withdrawal: not a failure, and the next build reads it.
async fn admit<S: Source>(
    source: &S,
    view: S::View,
    marker: Marker,
    read_at: Instant,
    pace: &Pace,
) -> Result<Held<S::View>, Option<Reason>> {
    let checked_at = Instant::now();
    match timeout(pace.check_timeout, source.check(&view)).await {
        Ok(Ok(checked)) if !checked.withdrawn => Ok(Held {
            view: Arc::new(view),
            marker,
            read_at,
            checked_at,
        }),
        Ok(Ok(_)) => {
            tracing::warn!("a row was withdrawn while the public view was built; building again");
            Err(None)
        }
        Ok(Err(reason)) => Err(Some(reason)),
        Err(_) => Err(Some(Reason::Database)),
    }
}

/// What a check of the held view means for the next build.
struct Rechecked {
    changed: bool,
    withdrawn: bool,
}

/// Check the held view. A withdrawal drops it at once; a failed check changes nothing, so the
/// view closes when [`Pace::check_bound`] passes.
async fn recheck<S: Source>(
    source: &S,
    slot: &watch::Sender<Slot<S::View>>,
    pace: &Pace,
) -> Option<Rechecked> {
    let (view, marker, read_at) = {
        let slot = slot.borrow();
        let held = slot.held.as_ref()?;
        (Arc::clone(&held.view), held.marker, held.read_at)
    };
    if read_at.elapsed() >= pace.max_age {
        tracing::error!("the public view could not be refreshed in time and is closed");
        slot.send_modify(|slot| slot.held = None);
        return None;
    }
    let checked_at = Instant::now();
    let checked = match timeout(pace.check_timeout, source.check(&view)).await {
        Ok(Ok(checked)) => checked,
        Ok(Err(_)) | Err(_) => {
            tracing::warn!("the public view could not be checked");
            return None;
        }
    };
    slot.send_modify(|slot| {
        if checked.withdrawn {
            tracing::info!("a row of the public view was withdrawn; the view is dropped");
            slot.held = None;
            slot.failure = None;
        } else if let Some(held) = slot.held.as_mut() {
            held.checked_at = checked_at;
        }
    });
    Some(Rechecked {
        changed: checked.marker != marker,
        withdrawn: checked.withdrawn,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};

    use tokio::sync::Semaphore;

    use super::*;

    /// A database the test controls. A view is the marker it was built at.
    struct Fake {
        builds: AtomicUsize,
        /// Each build takes one permit, so the test decides when it ends.
        gate: Semaphore,
        build_fails: AtomicBool,
        marker: AtomicI64,
        /// Views built at a marker below this one show a withdrawn row.
        withdrawn_below: AtomicI64,
        check: Mutex<Option<Reason>>,
    }

    impl Fake {
        fn new(permits: usize) -> Arc<Self> {
            Arc::new(Self {
                builds: AtomicUsize::new(0),
                gate: Semaphore::new(permits),
                build_fails: AtomicBool::new(false),
                marker: AtomicI64::new(1),
                withdrawn_below: AtomicI64::new(0),
                check: Mutex::new(None),
            })
        }

        fn builds(&self) -> usize {
            self.builds.load(Ordering::SeqCst)
        }
    }

    impl Source for Arc<Fake> {
        type View = i64;

        async fn build(&self) -> Result<(i64, Marker), Reason> {
            self.builds.fetch_add(1, Ordering::SeqCst);
            let marker = self.marker.load(Ordering::SeqCst);
            self.gate.acquire().await.expect("the gate").forget();
            if self.build_fails.load(Ordering::SeqCst) {
                return Err(Reason::Database);
            }
            Ok((marker, (marker, 0)))
        }

        async fn check(&self, view: &i64) -> Result<Checked, Reason> {
            if let Some(reason) = *self.check.lock().expect("the check") {
                return Err(reason);
            }
            Ok(Checked {
                withdrawn: *view < self.withdrawn_below.load(Ordering::SeqCst),
                marker: (self.marker.load(Ordering::SeqCst), 0),
            })
        }
    }

    /// Quick checks; every bound is far away unless a test moves it.
    fn pace() -> Pace {
        Pace {
            check_every: Duration::from_millis(10),
            check_timeout: Duration::from_secs(5),
            check_bound: Duration::from_secs(60),
            min_interval: Duration::ZERO,
            rebuild_after: Duration::from_secs(60),
            retry_after: Duration::from_millis(10),
            build_timeout: Duration::from_secs(60),
            max_age: Duration::from_secs(60),
            wait: Duration::from_secs(30),
        }
    }

    fn started(fake: &Arc<Fake>, pace: Pace) -> Arc<Refresher<i64>> {
        let refresher = Arc::new(Refresher::new());
        refresher.start(pace, || Arc::clone(fake));
        refresher
    }

    async fn until(what: &str, mut done: impl FnMut() -> bool) {
        for _ in 0..3_000 {
            if done() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("timed out waiting until {what}");
    }

    /// What a request gets without waiting.
    fn now(refresher: &Refresher<i64>, pace: &Pace) -> Option<i64> {
        match refresher.slot.borrow().look(pace) {
            Look::Serve(view, _) => Some(*view),
            Look::Wait | Look::Refuse(_) => None,
        }
    }

    /// @verify=DVIEW.1
    #[tokio::test]
    async fn concurrent_cold_requests_cause_one_build() {
        let fake = Fake::new(0);
        let refresher = Arc::new(Refresher::new());
        let requests: Vec<_> = (0..50)
            .map(|_| {
                let (fake, refresher) = (Arc::clone(&fake), Arc::clone(&refresher));
                tokio::spawn(async move {
                    refresher.start(pace(), || fake);
                    refresher.view(&pace()).await
                })
            })
            .collect();
        until("the build started", || fake.builds() == 1).await;
        fake.gate.add_permits(10);
        for request in requests {
            let (view, stale) = request.await.expect("the request").expect("a view");
            assert_eq!((*view, stale), (1, false));
        }
        assert_eq!(fake.builds(), 1, "every request was answered by one build");
    }

    /// @verify=DVIEW.2
    #[tokio::test]
    async fn a_disconnected_client_does_not_cancel_the_build() {
        let fake = Fake::new(0);
        let refresher = started(&fake, pace());
        let client = tokio::spawn({
            let refresher = Arc::clone(&refresher);
            async move { refresher.view(&pace()).await.map(|(view, _)| *view) }
        });
        until("the build started", || fake.builds() == 1).await;
        client.abort();
        assert!(client.await.expect_err("aborted").is_cancelled());

        fake.gate.add_permits(1);
        let (view, _) = refresher.view(&pace()).await.expect("the next request");
        assert_eq!(*view, 1);
        assert_eq!(fake.builds(), 1, "the abandoned build is the one served");
    }

    /// @verify=DVIEW.3
    #[tokio::test]
    async fn the_last_good_view_is_served_while_a_refresh_runs() {
        let fake = Fake::new(1);
        let refresher = started(&fake, pace());
        refresher.view(&pace()).await.expect("the first view");

        fake.marker.store(2, Ordering::SeqCst);
        until("the refresh started", || fake.builds() == 2).await;
        assert_eq!(now(&refresher, &pace()), Some(1), "no wait, the old view");

        fake.gate.add_permits(1);
        until("the new view is served", || {
            now(&refresher, &pace()) == Some(2)
        })
        .await;
    }

    /// The changed marker alone does not start a build before the minimum interval, and an
    /// unchanged one starts none at all.
    #[tokio::test]
    async fn a_change_waits_for_the_minimum_interval() {
        let unchanged = Fake::new(10);
        let quiet = started(&unchanged, pace());
        quiet.view(&pace()).await.expect("a view");

        let slow = Pace {
            min_interval: Duration::from_secs(60),
            ..pace()
        };
        let changed = Fake::new(10);
        let busy = started(&changed, slow);
        busy.view(&slow).await.expect("a view");
        changed.marker.store(2, Ordering::SeqCst);

        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(unchanged.builds(), 1, "nothing changed");
        assert_eq!(changed.builds(), 1, "the interval has not passed");
    }

    /// @verify=DFRESH.9 @verify=DVIEW.4
    #[tokio::test]
    async fn a_cold_request_waits_for_a_bounded_time() {
        let short = Pace {
            wait: Duration::from_millis(50),
            ..pace()
        };
        let fake = Fake::new(0);
        let refresher = started(&fake, short);
        let answer = timeout(Duration::from_secs(10), refresher.view(&short))
            .await
            .expect("the wait is bounded");
        assert_eq!(answer.expect_err("no view yet"), Reason::Building);
        fake.gate.add_permits(1);
        refresher.view(&pace()).await.expect("the build went on");
        assert_eq!(fake.builds(), 1);
    }

    /// @verify=DVIEW.6
    #[tokio::test]
    async fn a_withdrawal_holds_while_the_rebuild_fails() {
        let fake = Fake::new(1_000);
        let refresher = started(&fake, pace());
        refresher.view(&pace()).await.expect("the first view");

        // A failing refresh alone keeps the last view, marked stale.
        fake.build_fails.store(true, Ordering::SeqCst);
        fake.marker.store(2, Ordering::SeqCst);
        until("the refresh failed", || {
            refresher.slot.borrow().failure.is_some()
        })
        .await;
        let (view, stale) = refresher.view(&pace()).await.expect("the last good view");
        assert_eq!((*view, stale), (1, true));

        // A withdrawal ends that, although no build has succeeded since.
        fake.withdrawn_below.store(2, Ordering::SeqCst);
        until("the view is dropped", || now(&refresher, &pace()).is_none()).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(now(&refresher, &pace()), None, "it does not come back");

        fake.build_fails.store(false, Ordering::SeqCst);
        until("a view without the row is served", || {
            now(&refresher, &pace()) == Some(2)
        })
        .await;
    }

    /// A build that read a row before its withdrawal is never served.
    #[tokio::test]
    async fn a_build_overtaken_by_a_withdrawal_is_discarded() {
        let fake = Fake::new(0);
        // The next build starts at once: a pause here would outlast the test.
        let slow = Pace {
            retry_after: Duration::from_secs(600),
            ..pace()
        };
        let refresher = started(&fake, slow);
        until("the build read its data", || fake.builds() == 1).await;
        fake.marker.store(2, Ordering::SeqCst);
        fake.withdrawn_below.store(2, Ordering::SeqCst);
        fake.gate.add_permits(10);
        let (view, _) = refresher.view(&pace()).await.expect("a view");
        assert_eq!(*view, 2, "the first view served is the second build");
        assert_eq!(fake.builds(), 2);
    }

    /// @verify=DFRESH.5 @verify=DVIEW.7
    #[tokio::test]
    async fn a_view_that_cannot_be_checked_or_refreshed_expires() {
        // The checks stop answering.
        let checks = Pace {
            check_bound: Duration::from_secs(1),
            ..pace()
        };
        let fake = Fake::new(1);
        let refresher = started(&fake, checks);
        refresher.view(&checks).await.expect("the first view");
        *fake.check.lock().expect("the check") = Some(Reason::Database);
        until("the unchecked view is closed", || {
            now(&refresher, &checks).is_none()
        })
        .await;
        assert_eq!(
            refresher.view(&checks).await.expect_err("closed"),
            Reason::Database
        );
        // The same view is good again once a check says so.
        *fake.check.lock().expect("the check") = None;
        until("the view is served again", || {
            now(&refresher, &checks) == Some(1)
        })
        .await;

        // The checks answer and the refresh keeps failing.
        let ages = Pace {
            max_age: Duration::from_secs(1),
            rebuild_after: Duration::from_millis(50),
            ..pace()
        };
        let fake = Fake::new(1_000);
        let refresher = started(&fake, ages);
        refresher.view(&ages).await.expect("the first view");
        fake.build_fails.store(true, Ordering::SeqCst);
        until("the old view is closed", || {
            now(&refresher, &ages).is_none()
        })
        .await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(now(&refresher, &ages), None, "it does not come back");
    }
}
