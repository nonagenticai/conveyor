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
//! A reader who asks for a public row that the view does not have yet shortens that
//! ([`Refresher::want`]): the next build then does not wait for [`Pace::min_interval`], so the row
//! is visible after at most `2 B`. Only a view read before the row was seen public is replaced
//! early, so any number of requests for one row cost one early build. Rows that appear one after
//! another do not cause builds without a pause: an early build follows another one after
//! [`Pace::retry_after`], which makes the bound `2 B + retry_after + check_every` for them.
//!
//! **Withdrawal.** Every request asks the database, after it arrived and before it is answered,
//! whether every row the view shows is still public ([`Refresher::current`]). One that is not
//! drops the whole view: requests then wait for a build that has read the withdrawal, and get an
//! error when it fails. A check that fails or is slow refuses that request. Each server asks for
//! itself, so there is no message that one of them can miss.
//!
//! The whole view goes, not one row: the files are finished text, and a row can stand in several
//! sections, titles and counts of one file. Cutting it out cannot be shown to be complete.
//!
//! Each withdrawal therefore costs the readers one build. A build that has read a row which is
//! then withdrawn runs to its end and is discarded, so at worst that is the rest of one build and
//! one more. Several withdrawals during one build lead to one rebuild. When the rebuild is
//! overtaken too, it counts as a failed build, with its pause.
//!
//! **Failure.** A failed build keeps the last view, marked stale, until its data is
//! [`Pace::max_age`] old. After that nothing is served until a build succeeds.

use std::future::Future;
use std::sync::{Arc, Weak};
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
    /// The pause between the end of one build and a rebuild for changed data.
    pub min_interval: Duration,
    /// A view this old is rebuilt even when no event says that its data changed.
    pub rebuild_after: Duration,
    /// The pause after a failed build, and between two early ones.
    pub retry_after: Duration,
    /// How long one build may take.
    pub build_timeout: Duration,
    /// A view whose data is this old is not served.
    pub max_age: Duration,
    /// How long a request waits when there is no view to serve.
    pub wait: Duration,
}

/// The production pace. The proxy in front gives up at 100 s, so a request that waits and then
/// checks answers before that.
pub(super) const PACE: Pace = Pace {
    check_every: Duration::from_secs(10),
    check_timeout: Duration::from_secs(10),
    min_interval: Duration::from_secs(120),
    rebuild_after: Duration::from_secs(600),
    retry_after: Duration::from_secs(30),
    build_timeout: Duration::from_secs(300),
    max_age: Duration::from_secs(900),
    wait: Duration::from_secs(85),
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

/// The change marker of [`conveyor_store::public_rows::marker_tx`].
pub(super) type Marker = (i64, i64);

/// Where views come from. The routes use the database; the tests drive the task directly.
pub(super) trait Source: Send + Sync + 'static {
    /// One built view.
    type View: Send + Sync + 'static;
    /// Build a view and name the change marker read before it.
    fn build(&self) -> impl Future<Output = Result<(Self::View, Marker), Reason>> + Send;
    /// Whether anything the view shows is withdrawn or withheld now.
    fn withdrawn(&self, view: &Self::View) -> impl Future<Output = Result<bool, Reason>> + Send;
    /// The change marker now; a view built at another marker is out of date.
    fn marker(&self, view: &Self::View) -> impl Future<Output = Result<Marker, Reason>> + Send;
}

/// A view that may be served.
struct Held<V> {
    view: Arc<V>,
    marker: Marker,
    /// When the build that read this data started.
    read_at: Instant,
}

/// What requests see.
struct Slot<V> {
    held: Option<Held<V>>,
    building: bool,
    /// The outcome of the last build, when it failed.
    failure: Option<Reason>,
    /// A reader wants a view that was read after this moment ([`Refresher::want`]).
    wanted: Option<Instant>,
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

/// Drop `view`, unless another one replaced it. With no view and no failure the task builds at
/// once and requests wait for it.
fn withdraw<V>(slot: &watch::Sender<Slot<V>>, view: &Arc<V>) {
    slot.send_if_modified(|slot| {
        let held = slot.held.as_ref();
        if !held.is_some_and(|held| Arc::ptr_eq(&held.view, view)) {
            return false;
        }
        tracing::info!("a row of the public view was withdrawn; the view is dropped");
        slot.held = None;
        slot.failure = None;
        true
    });
}

/// The view of one process and the task that refreshes it.
pub(super) struct Refresher<V> {
    slot: watch::Sender<Slot<V>>,
    task: std::sync::Mutex<Option<JoinHandle<()>>>,
    /// The view the last request check found good, and when that check started.
    good: Arc<tokio::sync::Mutex<(Weak<V>, Instant)>>,
}

impl<V: Send + Sync + 'static> Refresher<V> {
    pub(super) fn new() -> Self {
        Self {
            slot: watch::Sender::new(Slot {
                held: None,
                building: false,
                failure: None,
                wanted: None,
            }),
            task: std::sync::Mutex::new(None),
            good: Arc::new(tokio::sync::Mutex::new((Weak::new(), Instant::now()))),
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

    /// Ask for a view that is read after `moment`, without the pause that follows a good build. A
    /// view that is newer already settles it, and a failed build keeps its pause.
    pub(super) fn want(&self, moment: Instant) {
        self.slot.send_if_modified(|slot| {
            let later = slot.wanted < Some(moment);
            if later {
                slot.wanted = Some(moment);
            }
            later
        });
    }

    /// The view to serve and whether its last refresh failed. Nothing in it was withdrawn when
    /// this was called.
    pub(super) async fn current<S: Source<View = V> + Clone>(
        &self,
        pace: &Pace,
        source: &S,
    ) -> Result<(Arc<V>, bool), Reason> {
        let deadline = tokio::time::Instant::now() + pace.wait;
        loop {
            let (view, stale) = self.held_by(deadline, pace).await?;
            let good = timeout(pace.check_timeout, self.is_good(&view, source, pace));
            if good.await.unwrap_or(Err(Reason::Database))? {
                return Ok((view, stale));
            }
        }
    }

    /// Whether nothing in `view` is withdrawn, by a check that started after this call. A view with
    /// a withdrawn row is dropped before the next check can start. One check runs at a time; the
    /// requests that wait for it share the next one, so a crowd of visitors costs one database
    /// connection, and a view that is gone by then needs no check. The check is its own task:
    /// visitors who leave neither stop it nor start another one beside it.
    async fn is_good<S: Source<View = V> + Clone>(
        &self,
        view: &Arc<V>,
        source: &S,
        pace: &Pace,
    ) -> Result<bool, Reason> {
        let asked = Instant::now();
        let mut good = Arc::clone(&self.good).lock_owned().await;
        if good.1 >= asked && std::ptr::eq(good.0.as_ptr(), Arc::as_ptr(view)) {
            return Ok(true);
        }
        if !self.holds(view) {
            return Ok(false);
        }
        let slot = self.slot.clone();
        let (view, source, limit) = (Arc::clone(view), source.clone(), pace.check_timeout);
        let check = tokio::spawn(async move {
            let started = Instant::now();
            let withdrawn = timeout(limit, source.withdrawn(&view))
                .await
                .unwrap_or(Err(Reason::Database))?;
            if withdrawn {
                withdraw(&slot, &view);
            } else {
                *good = (Arc::downgrade(&view), started);
            }
            Ok::<_, Reason>(!withdrawn)
        });
        check.await.unwrap_or(Err(Reason::Database))
    }

    /// Whether `view` is still the one to serve.
    fn holds(&self, view: &Arc<V>) -> bool {
        let slot = self.slot.borrow();
        slot.held
            .as_ref()
            .is_some_and(|held| Arc::ptr_eq(&held.view, view))
    }

    /// The view that is held, or the one that is held before `deadline`.
    async fn held_by(
        &self,
        deadline: tokio::time::Instant,
        pace: &Pace,
    ) -> Result<(Arc<V>, bool), Reason> {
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
    let mut early_from = not_before;
    let mut early_build = false;
    let mut changed = false;
    let mut overtaken = false;
    let mut seen = slot.subscribe();
    let mut tick = tokio::time::interval(pace.check_every);
    tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        let (held, failed, wanted) = {
            let slot = seen.borrow_and_update();
            let held = slot.held.as_ref().map(|held| held.read_at);
            (held, slot.failure.is_some(), slot.wanted)
        };
        let early = held.is_some() && wanted > held && Instant::now() >= early_from;
        // With nothing to serve, or with a reader who wants a newer view, the pause counts only
        // after a failure.
        let rested = Instant::now() >= not_before || (!failed && (held.is_none() || early));
        let due = rested
            && held
                .is_none_or(|read_at| changed || early || read_at.elapsed() >= pace.rebuild_after);
        if build.is_none() && due {
            let source = Arc::clone(&source);
            let read_at = Instant::now();
            // Its own task: a panic in a build is a failed build, and the checks go on meanwhile.
            let task = tokio::spawn(async move {
                timeout(pace.build_timeout, source.build())
                    .await
                    .unwrap_or(Err(Reason::Database))
            });
            build = Some((read_at, task));
            early_build = early;
            slot.send_modify(|slot| slot.building = true);
        }
        tokio::select! {
            (read_at, built) = finished(&mut build), if build.is_some() => {
                build = None;
                let outcome = match built {
                    Ok((view, marker)) => admit(&*source, view, marker, read_at, &pace).await,
                    Err(reason) => Err(Some(reason)),
                };
                // A build overtaken by a withdrawal is not a failure, and readers wait for the
                // next. A second one in a row is, so that builds never follow without a pause.
                let again = matches!(outcome, Err(None));
                let outcome = match outcome {
                    Err(None) if overtaken => Err(Some(Reason::Building)),
                    outcome => outcome,
                };
                overtaken = again;
                let pause = match &outcome {
                    Ok(_) => pace.min_interval,
                    Err(None) => Duration::ZERO,
                    Err(Some(_)) => pace.retry_after,
                };
                not_before = Instant::now() + pause;
                if early_build {
                    early_from = Instant::now() + pace.retry_after;
                }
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
                    changed = now;
                }
            }
            // A request dropped the view.
            Ok(()) = seen.changed() => {}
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
    match timeout(pace.check_timeout, source.withdrawn(&view)).await {
        Ok(Ok(false)) => Ok(Held {
            view: Arc::new(view),
            marker,
            read_at,
        }),
        Ok(Ok(true)) => {
            tracing::warn!("a row was withdrawn while the public view was built; building again");
            Err(None)
        }
        Ok(Err(reason)) => Err(Some(reason)),
        Err(_) => Err(Some(Reason::Database)),
    }
}

/// Check the held view without a visitor: whether its data changed, `None` when that is unknown. A
/// withdrawal drops the view, so its rebuild does not wait for a request.
async fn recheck<S: Source>(
    source: &S,
    slot: &watch::Sender<Slot<S::View>>,
    pace: &Pace,
) -> Option<bool> {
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
    let checks =
        async { Ok::<_, Reason>((source.withdrawn(&view).await?, source.marker(&view).await?)) };
    match timeout(pace.check_timeout, checks).await {
        Ok(Ok((withdrawn, now))) => {
            if withdrawn {
                withdraw(slot, &view);
            }
            Some(now != marker)
        }
        Ok(Err(_)) | Err(_) => {
            tracing::warn!("the public view could not be checked");
            None
        }
    }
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
        checks: AtomicUsize,
        build_panics: AtomicBool,
        running: AtomicUsize,
        most_running: AtomicUsize,
    }

    /// Counts a build until it ends or is dropped.
    struct Running<'a>(&'a Fake);

    impl<'a> Running<'a> {
        fn new(fake: &'a Fake) -> Self {
            let now = fake.running.fetch_add(1, Ordering::SeqCst) + 1;
            fake.most_running.fetch_max(now, Ordering::SeqCst);
            Self(fake)
        }
    }

    impl Drop for Running<'_> {
        fn drop(&mut self) {
            self.0.running.fetch_sub(1, Ordering::SeqCst);
        }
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
                checks: AtomicUsize::new(0),
                build_panics: AtomicBool::new(false),
                running: AtomicUsize::new(0),
                most_running: AtomicUsize::new(0),
            })
        }

        fn builds(&self) -> usize {
            self.builds.load(Ordering::SeqCst)
        }
    }

    impl Source for Arc<Fake> {
        type View = i64;

        async fn build(&self) -> Result<(i64, Marker), Reason> {
            let _running = Running::new(self);
            self.builds.fetch_add(1, Ordering::SeqCst);
            let marker = self.marker.load(Ordering::SeqCst);
            self.gate.acquire().await.expect("the gate").forget();
            assert!(
                !self.build_panics.load(Ordering::SeqCst),
                "the build panics"
            );
            if self.build_fails.load(Ordering::SeqCst) {
                return Err(Reason::Database);
            }
            Ok((marker, (marker, 0)))
        }

        async fn withdrawn(&self, view: &i64) -> Result<bool, Reason> {
            self.checks.fetch_add(1, Ordering::SeqCst);
            let withdrawn = *view < self.withdrawn_below.load(Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(5)).await;
            match *self.check.lock().expect("the check") {
                Some(reason) => Err(reason),
                None => Ok(withdrawn),
            }
        }

        async fn marker(&self, _: &i64) -> Result<Marker, Reason> {
            Ok((self.marker.load(Ordering::SeqCst), 0))
        }
    }

    /// Quick checks; every bound is far away unless a test moves it.
    fn pace() -> Pace {
        Pace {
            check_every: Duration::from_millis(10),
            check_timeout: Duration::from_secs(5),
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
                    refresher.start(pace(), || Arc::clone(&fake));
                    refresher.current(&pace(), &fake).await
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
            let (fake, refresher) = (Arc::clone(&fake), Arc::clone(&refresher));
            async move {
                refresher
                    .current(&pace(), &fake)
                    .await
                    .map(|(view, _)| *view)
            }
        });
        until("the build started", || fake.builds() == 1).await;
        client.abort();
        assert!(client.await.expect_err("aborted").is_cancelled());

        fake.gate.add_permits(1);
        let (view, _) = refresher
            .current(&pace(), &fake)
            .await
            .expect("the next request");
        assert_eq!(*view, 1);
        assert_eq!(fake.builds(), 1, "the abandoned build is the one served");
    }

    /// @verify=DVIEW.3
    #[tokio::test]
    async fn the_last_good_view_is_served_while_a_refresh_runs() {
        let fake = Fake::new(1);
        let refresher = started(&fake, pace());
        refresher
            .current(&pace(), &fake)
            .await
            .expect("the first view");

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
        quiet.current(&pace(), &unchanged).await.expect("a view");

        let slow = Pace {
            min_interval: Duration::from_secs(60),
            ..pace()
        };
        let changed = Fake::new(10);
        let busy = started(&changed, slow);
        busy.current(&slow, &changed).await.expect("a view");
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
        let answer = timeout(Duration::from_secs(10), refresher.current(&short, &fake))
            .await
            .expect("the wait is bounded");
        assert_eq!(answer.expect_err("no view yet"), Reason::Building);
        fake.gate.add_permits(1);
        refresher
            .current(&pace(), &fake)
            .await
            .expect("the build went on");
        assert_eq!(fake.builds(), 1);
    }

    /// @verify=DFRESH.10 — the task checks once in ten minutes here, so only the request itself can
    /// see the withdrawal. The build fails too; the answer is an error, never the old view.
    #[tokio::test]
    async fn the_next_request_sees_a_withdrawal_and_its_rebuild_fails() {
        let rare = Pace {
            check_every: Duration::from_secs(600),
            retry_after: Duration::from_secs(600),
            ..pace()
        };
        let fake = Fake::new(1_000);
        let refresher = started(&fake, rare);
        refresher
            .current(&rare, &fake)
            .await
            .expect("the first view");
        tokio::time::sleep(Duration::from_millis(50)).await;

        fake.build_fails.store(true, Ordering::SeqCst);
        fake.withdrawn_below.store(2, Ordering::SeqCst);
        for _ in 0..3 {
            assert_eq!(
                refresher
                    .current(&rare, &fake)
                    .await
                    .expect_err("withdrawn"),
                Reason::Database
            );
        }
        assert_eq!(fake.builds(), 2, "the request woke the task once");
    }

    /// @verify=DFRESH.13 — a crowd shares the checks, and every request is still covered by one that
    /// started after it arrived.
    #[tokio::test]
    async fn a_crowd_of_requests_shares_its_checks() {
        let rare = Pace {
            check_every: Duration::from_secs(600),
            ..pace()
        };
        let fake = Fake::new(1_000);
        let refresher = started(&fake, rare);
        refresher
            .current(&rare, &fake)
            .await
            .expect("the first view");
        tokio::time::sleep(Duration::from_millis(50)).await;

        let before = fake.checks.load(Ordering::SeqCst);
        let mut crowd = tokio::task::JoinSet::new();
        for _ in 0..100 {
            let (fake, refresher) = (Arc::clone(&fake), Arc::clone(&refresher));
            crowd.spawn(async move { refresher.current(&rare, &fake).await.map(|_| ()) });
        }
        while let Some(answer) = crowd.join_next().await {
            answer.expect("the request").expect("a view");
        }
        let checks = fake.checks.load(Ordering::SeqCst) - before;
        assert!(
            (1..=10).contains(&checks),
            "{checks} checks for 100 requests"
        );

        let before = fake.checks.load(Ordering::SeqCst);
        refresher.current(&rare, &fake).await.expect("a view");
        assert_eq!(fake.checks.load(Ordering::SeqCst), before + 1);
    }

    /// @verify=DFRESH.25 — the view is withdrawn while a crowd asks: the check of one request drops
    /// it, and the requests behind it do not check it again.
    #[tokio::test]
    async fn a_crowd_checks_a_withdrawn_view_once() {
        let rare = Pace {
            check_every: Duration::from_secs(600),
            wait: Duration::from_millis(200),
            ..pace()
        };
        let fake = Fake::new(1);
        let refresher = started(&fake, rare);
        refresher
            .current(&pace(), &fake)
            .await
            .expect("the first view");
        tokio::time::sleep(Duration::from_millis(50)).await;

        // No permit is left, so no other view replaces the withdrawn one.
        fake.withdrawn_below.store(2, Ordering::SeqCst);
        let before = fake.checks.load(Ordering::SeqCst);
        let mut crowd = tokio::task::JoinSet::new();
        for _ in 0..100 {
            let (fake, refresher) = (Arc::clone(&fake), Arc::clone(&refresher));
            crowd.spawn(async move { refresher.current(&rare, &fake).await.map(|_| ()) });
        }
        while let Some(answer) = crowd.join_next().await {
            assert_eq!(
                answer.expect("the request").expect_err("withdrawn"),
                Reason::Building
            );
        }
        assert_eq!(fake.checks.load(Ordering::SeqCst) - before, 1);
    }

    /// @verify=DFRESH.21 — a crowd wants a newer view: one build starts without the pause, and the
    /// same wish starts no other one, neither while that build runs nor after it.
    #[tokio::test]
    async fn a_wanted_view_is_built_once_without_the_pause() {
        let slow = Pace {
            min_interval: Duration::from_secs(600),
            ..pace()
        };
        let fake = Fake::new(1);
        let refresher = started(&fake, slow);
        refresher
            .current(&slow, &fake)
            .await
            .expect("the first view");
        let moment = Instant::now();
        let crowd = || (0..100).for_each(|_| refresher.want(moment));
        crowd();
        until("the early build started", || fake.builds() == 2).await;
        crowd();
        fake.marker.store(2, Ordering::SeqCst);
        fake.gate.add_permits(10);
        until("the early build ended", || {
            !refresher.slot.borrow().building
        })
        .await;
        crowd();
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(fake.builds(), 2, "one build for the crowd");
        assert_eq!(fake.most_running.load(Ordering::SeqCst), 1);

        // A later moment is another wish. A view read before it does not settle it, so the one
        // whose build is under way is followed by one more.
        fake.gate.forget_permits(10);
        refresher.want(Instant::now());
        until("the next early build started", || fake.builds() == 3).await;
        refresher.want(Instant::now());
        fake.gate.add_permits(10);
        until("the build after it started", || fake.builds() == 4).await;
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(fake.builds(), 4);
        assert_eq!(fake.most_running.load(Ordering::SeqCst), 1);
    }

    /// @verify=DFRESH.21 — new rows are wanted one after another: the second early build waits for a
    /// pause after the first.
    #[tokio::test]
    async fn early_builds_keep_a_pause_between_them() {
        let slow = Pace {
            min_interval: Duration::from_secs(600),
            retry_after: Duration::from_secs(600),
            ..pace()
        };
        let fake = Fake::new(1_000);
        let refresher = started(&fake, slow);
        refresher
            .current(&slow, &fake)
            .await
            .expect("the first view");
        refresher.want(Instant::now());
        until("the early build ended", || {
            fake.builds() == 2 && !refresher.slot.borrow().building
        })
        .await;
        for _ in 0..20 {
            refresher.want(Instant::now());
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(fake.builds(), 2);

        // A withdrawal does not wait for it.
        fake.marker.store(2, Ordering::SeqCst);
        fake.withdrawn_below.store(2, Ordering::SeqCst);
        let (view, _) = refresher.current(&slow, &fake).await.expect("a view");
        assert_eq!((*view, fake.builds()), (2, 3));
    }

    /// @verify=DFRESH.21 — the pause after a failed build holds for a wanted view too.
    #[tokio::test]
    async fn a_wanted_view_waits_after_a_failed_build() {
        let slow = Pace {
            min_interval: Duration::from_secs(600),
            retry_after: Duration::from_secs(600),
            ..pace()
        };
        let fake = Fake::new(1_000);
        let refresher = started(&fake, slow);
        refresher
            .current(&slow, &fake)
            .await
            .expect("the first view");
        fake.build_fails.store(true, Ordering::SeqCst);
        refresher.want(Instant::now());
        until("the early build failed", || {
            refresher.slot.borrow().failure.is_some()
        })
        .await;
        for _ in 0..20 {
            refresher.want(Instant::now());
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(fake.builds(), 2);
    }

    /// @verify=DFRESH.15 — a build that panics and a build that takes too long are failed builds. The
    /// next one starts after the pause, and never beside another.
    #[tokio::test]
    async fn a_build_that_panics_or_hangs_is_followed_by_another() {
        let short = Pace {
            build_timeout: Duration::from_millis(100),
            ..pace()
        };
        let fake = Fake::new(1);
        fake.build_panics.store(true, Ordering::SeqCst);
        let refresher = started(&fake, short);
        assert_eq!(
            refresher.current(&short, &fake).await.expect_err("a panic"),
            Reason::Database
        );
        // No permit is left, so every build from here hangs until its limit.
        fake.build_panics.store(false, Ordering::SeqCst);
        until("two builds ran into the limit", || fake.builds() >= 4).await;
        assert!(now(&refresher, &short).is_none());
        fake.gate.add_permits(1);
        until("a view is served", || now(&refresher, &short) == Some(1)).await;
        assert_eq!(fake.most_running.load(Ordering::SeqCst), 1);
    }

    /// @verify=DFRESH.16 — three withdrawals while one build runs lead to one rebuild after it.
    #[tokio::test]
    async fn withdrawals_during_a_build_cause_one_rebuild() {
        let fake = Fake::new(1);
        let refresher = started(&fake, pace());
        refresher
            .current(&pace(), &fake)
            .await
            .expect("the first view");
        fake.marker.store(2, Ordering::SeqCst);
        until("the refresh started", || fake.builds() == 2).await;

        let brief = Pace {
            wait: Duration::from_millis(50),
            ..pace()
        };
        for withdrawal in 3..6 {
            fake.marker.store(withdrawal, Ordering::SeqCst);
            fake.withdrawn_below.store(withdrawal, Ordering::SeqCst);
            assert_eq!(
                refresher
                    .current(&brief, &fake)
                    .await
                    .expect_err("withdrawn"),
                Reason::Building
            );
        }
        assert_eq!(fake.builds(), 2, "the running build goes on");
        fake.gate.add_permits(10);
        let (view, _) = refresher.current(&pace(), &fake).await.expect("a view");
        assert_eq!(*view, 5);
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(fake.builds(), 3, "one rebuild for all three");
    }

    /// @verify=DFRESH.16 — rows are withdrawn all the time. The second overtaken build in a row
    /// counts as a failure, so the third waits for the pause.
    #[tokio::test]
    async fn builds_that_are_always_overtaken_pause() {
        let fake = Fake::new(10);
        fake.withdrawn_below.store(i64::MAX, Ordering::SeqCst);
        let slow = Pace {
            retry_after: Duration::from_secs(600),
            ..pace()
        };
        let refresher = started(&fake, slow);
        until("two builds were overtaken", || {
            matches!(
                refresher.slot.borrow().look(&slow),
                Look::Refuse(Reason::Building)
            )
        })
        .await;
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(fake.builds(), 2);
    }

    /// @verify=DVIEW.6
    #[tokio::test]
    async fn a_withdrawal_holds_while_the_rebuild_fails() {
        let fake = Fake::new(1_000);
        let refresher = started(&fake, pace());
        refresher
            .current(&pace(), &fake)
            .await
            .expect("the first view");

        // A failing refresh alone keeps the last view, marked stale.
        fake.build_fails.store(true, Ordering::SeqCst);
        fake.marker.store(2, Ordering::SeqCst);
        until("the refresh failed", || {
            refresher.slot.borrow().failure.is_some()
        })
        .await;
        let (view, stale) = refresher
            .current(&pace(), &fake)
            .await
            .expect("the last good view");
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
        let (view, _) = refresher.current(&pace(), &fake).await.expect("a view");
        assert_eq!(*view, 2, "the first view served is the second build");
        assert_eq!(fake.builds(), 2);
    }

    /// @verify=DFRESH.5 @verify=DVIEW.7
    #[tokio::test]
    async fn a_view_that_cannot_be_checked_or_refreshed_expires() {
        // The checks stop answering: the next request is refused.
        let fake = Fake::new(1);
        let refresher = started(&fake, pace());
        refresher
            .current(&pace(), &fake)
            .await
            .expect("the first view");
        *fake.check.lock().expect("the check") = Some(Reason::Database);
        assert_eq!(
            refresher.current(&pace(), &fake).await.expect_err("closed"),
            Reason::Database
        );
        // The same view is good again once a check says so.
        *fake.check.lock().expect("the check") = None;
        let (view, _) = refresher.current(&pace(), &fake).await.expect("a view");
        assert_eq!((*view, fake.builds()), (1, 1));

        // The checks answer and the refresh keeps failing.
        let ages = Pace {
            max_age: Duration::from_secs(1),
            rebuild_after: Duration::from_millis(50),
            ..pace()
        };
        let fake = Fake::new(1_000);
        let refresher = started(&fake, ages);
        refresher
            .current(&ages, &fake)
            .await
            .expect("the first view");
        fake.build_fails.store(true, Ordering::SeqCst);
        until("the old view is closed", || {
            now(&refresher, &ages).is_none()
        })
        .await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(now(&refresher, &ages), None, "it does not come back");
    }
}
