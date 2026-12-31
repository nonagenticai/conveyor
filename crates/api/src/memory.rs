//! The memory that request bodies may take in this process, all requests together.
//!
//! [`crate::body_budget`] bounds one body. This bounds their sum: a request claims room for its
//! body as the bytes arrive, and for the parsed values before they are built. A claim never
//! waits. Without room the answer is `503` with `Retry-After`, so requests cannot hold room while
//! waiting for more of it.
//!
//! A request that declares its length is judged on it before its body is read. A length over the
//! limit of the route is refused. For a caller whose credential is checked, so is a length whose
//! memory does not fit now, and a part of that memory is reserved ahead of the body
//! ([`Pool::ahead`]). A reservation is never a proof: what arrives is still counted, and a body
//! that arrives slowly loses its reservation and goes on by what has arrived.
//!
//! The claim is released when its last [`Claim`] is dropped, however the request ends: the
//! middleware holds one until the response is ready, a queued invocation takes one along, and an
//! MCP call carries one in its request extensions.
//!
//! Only HTTP requests claim. An action that invokes another action does so in this process,
//! without a request, and never needs room of its own here.
//!
//! What a request makes the process read from elsewhere is not counted: the response of an
//! external service, or of a model call that outlives its action.

use std::collections::HashMap;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use axum::body::{Body, BodyDataStream, Bytes, HttpBody};
use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, FromRequest, Request, State};
use axum::http::{Extensions, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::{BoxError, Json};
use conveyor_actions::documents::CreateLimit;
use serde::de::DeserializeOwned;
use tokio::time::Sleep;
use tokio_stream::Stream;
use uuid::Uuid;

use crate::body_budget;
use crate::error::ApiError;
use crate::state::AppState;

const KIB: usize = 1024;
const MIB: usize = 1024 * KIB;

/// What every request with a body claims at least: its headers, its session and its task.
const FLOOR_BYTES: usize = 64 * KIB;

/// What one received part of a body takes beyond its bytes: its handle in the queue of parts,
/// which doubles as it grows.
const PART_BYTES: usize = 96;

/// How often the text of a body is counted: as read, once more in the parsed values, and once
/// more where a text with an escape is rebuilt or the input is written out to be hashed.
const TEXT_COPIES: usize = 3;

/// The largest claim that may use [`Pool::Spare`].
const SMALL_BYTES: usize = MIB;

/// How long a body may stay silent.
const READ_PAUSE: Duration = Duration::from_secs(30);

/// How long a body may take, before the time its size earns it.
const READ_GRACE: Duration = Duration::from_secs(60);

/// The slowest average pace of a body past [`READ_GRACE`], in bytes per second: 1 Mbit/s.
const READ_PACE: usize = 128 * KIB;

/// How long the body of a request that is refused for its size or for want of room may go on. The
/// rest of it is read and thrown away, because a client that is still sending would find the
/// connection closed instead of the answer. Nothing is claimed for it.
const DISCARD_TIME: Duration = Duration::from_secs(10);

/// How long such a body may stay silent. A client that waits for the answer gets it then.
const DISCARD_PAUSE: Duration = Duration::from_secs(2);

/// How long a body keeps its reservation, before the time its size earns it.
const RESERVED_GRACE: Duration = Duration::from_secs(10);

/// The slowest average pace at which a body keeps its reservation past [`RESERVED_GRACE`], in
/// bytes per second. A slower one is still read, down to [`READ_PACE`].
const RESERVED_PACE: usize = MIB;

/// Where a claim is booked. The pools are separate, so a full one leaves the others usable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pool {
    /// Every request, unless named below.
    General,
    /// Small requests when [`Pool::General`] has no room for them.
    Spare,
    /// The result a job reports. It ends work that is already paid for.
    Jobs,
    /// The andon cord over its own routes. A stop control must not depend on the load it may need
    /// to stop. Called over `/mcp` it is an MCP message like any other, in [`Pool::General`] or
    /// [`Pool::Spare`].
    Control,
}

impl Pool {
    /// The most this pool holds.
    const fn size(self) -> usize {
        match self {
            // Two of the largest workbooks fit: each is claimed at about 250 MiB.
            Self::General => 640 * MIB,
            Self::Spare => 32 * MIB,
            Self::Jobs => 128 * MIB,
            Self::Control => 8 * MIB,
        }
    }

    /// The most `holder` holds of it. One request that takes more is refused for good.
    const fn share(self, holder: Holder) -> usize {
        match (self, holder) {
            (Self::General, Holder::Unknown) => 32 * MIB,
            (Self::Spare, Holder::Unknown) => 4 * MIB,
            (Self::General, _) => 512 * MIB,
            (Self::Spare, _) => 16 * MIB,
            (Self::Jobs, _) => 64 * MIB,
            (Self::Control, _) => MIB,
        }
    }

    /// The most that all bodies together reserve of it before they arrive; one holder reserves half
    /// of that. A body without a reservation is not refused for it, and claims as it arrives.
    ///
    /// Of [`Pool::General`] that is 32 MiB, and 16 MiB for one tenant. With one tenant at its whole
    /// share, the unknown callers at theirs and every reservation taken, 640 - 512 - 32 - 32 = 64
    /// MiB are left, and the largest ordinary body takes 3 * 16 = 48 MiB. So reservations never
    /// keep out another tenant's ordinary request; bodies that have arrived still can.
    const fn ahead(self) -> usize {
        self.size() / 20
    }

    /// The pool of a request, by its path.
    fn of(path: &str) -> Self {
        let mut parts = path.split('/').skip(1);
        match (parts.next(), parts.next(), parts.next(), parts.next()) {
            (Some("api"), Some("actions"), Some(name), _) if is_control(name) => Self::Control,
            (Some("api"), Some("jobs"), Some(_), Some("result")) => Self::Jobs,
            _ => Self::General,
        }
    }
}

/// Whether `action` is one of the andon cord's own.
pub(crate) fn is_control(action: &str) -> bool {
    matches!(
        action,
        "andon.engage" | "andon.release" | "andon.state" | "andon.history"
    )
}

/// Whose share a claim is booked on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Holder {
    /// Every caller whose credential has not been checked, together.
    #[default]
    Unknown,
    /// The operators of the platform and its portal, together.
    Platform,
    /// One tenant.
    Tenant(Uuid),
}

/// The largest body of an ordinary JSON route.
pub(crate) const ORDINARY_BODY_BYTES: usize = 16 * MIB;

/// What [`Pool::ahead`] promises, for the two pools whose bodies are large enough to reserve.
const _: () = {
    let ordinary = ORDINARY_BODY_BYTES * TEXT_COPIES;
    let general = Pool::General;
    let taken = general.share(Holder::Platform) + general.share(Holder::Unknown) + general.ahead();
    assert!(taken + ordinary <= general.size());
    let jobs = Pool::Jobs;
    assert!(jobs.share(Holder::Platform) + jobs.ahead() + ordinary <= jobs.size());
};

/// What is claimed, by pool and holder.
#[derive(Debug, Default)]
struct Books {
    claimed: HashMap<(Pool, Holder), usize>,
    /// The part of it that is reserved for bytes that have not arrived.
    ahead: HashMap<(Pool, Holder), usize>,
}

fn sum(entries: &HashMap<(Pool, Holder), usize>, pool: Pool) -> usize {
    entries
        .iter()
        .filter(|((booked, _), _)| *booked == pool)
        .map(|(_, bytes)| bytes)
        .sum()
}

fn subtract(entries: &mut HashMap<(Pool, Holder), usize>, key: (Pool, Holder), bytes: usize) {
    if let Some(held) = entries.get_mut(&key) {
        *held = held.saturating_sub(bytes);
        if *held == 0 {
            entries.remove(&key);
        }
    }
}

impl Books {
    fn used(&self, pool: Pool) -> usize {
        sum(&self.claimed, pool)
    }

    fn fits(&self, pool: Pool, holder: Holder, bytes: usize) -> bool {
        let held = self.claimed.get(&(pool, holder)).copied().unwrap_or(0);
        held + bytes <= pool.share(holder) && self.used(pool) + bytes <= pool.size()
    }

    fn add(&mut self, pool: Pool, holder: Holder, bytes: usize) {
        if bytes > 0 {
            *self.claimed.entry((pool, holder)).or_default() += bytes;
        }
    }

    fn remove(&mut self, pool: Pool, holder: Holder, bytes: usize) {
        subtract(&mut self.claimed, (pool, holder), bytes);
    }

    /// Reserve as much of `need` as [`Pool::ahead`] leaves to `holder`, and say how much that is.
    /// A rest that is only worth a small claim is not reserved.
    fn reserve(&mut self, pool: Pool, holder: Holder, need: usize) -> usize {
        let held = self.ahead.get(&(pool, holder)).copied().unwrap_or(0);
        let own = (pool.ahead() / 2).saturating_sub(held);
        let all = pool.ahead().saturating_sub(sum(&self.ahead, pool));
        let ahead = need.min(own).min(all);
        if ahead <= SMALL_BYTES {
            return 0;
        }
        *self.ahead.entry((pool, holder)).or_default() += ahead;
        ahead
    }

    fn unreserve(&mut self, pool: Pool, holder: Holder, bytes: usize) {
        subtract(&mut self.ahead, (pool, holder), bytes);
    }
}

/// The books of this process, and how long a body may take. One per [`AppState`].
#[derive(Debug)]
pub struct RequestMemory {
    books: Mutex<Books>,
    pause: Duration,
    grace: Duration,
    reserved: Duration,
    /// How long the rest of a refused body may go on, and how long it may stay silent.
    discard: (Duration, Duration),
}

impl Default for RequestMemory {
    fn default() -> Self {
        Self::with_times(READ_PAUSE, READ_GRACE)
    }
}

impl RequestMemory {
    /// A body may stay silent for `pause`, and has `grace` before its pace counts.
    pub fn with_times(pause: Duration, grace: Duration) -> Self {
        Self {
            books: Mutex::default(),
            pause,
            grace,
            reserved: RESERVED_GRACE,
            discard: (DISCARD_TIME, DISCARD_PAUSE),
        }
    }

    /// The same, where a body keeps its reservation for `reserved` before its pace counts.
    pub fn with_reservation(mut self, reserved: Duration) -> Self {
        self.reserved = reserved;
        self
    }

    /// The same, where the rest of a refused body is read for `time`, or until it is silent for
    /// `pause`.
    pub fn with_discard(mut self, time: Duration, pause: Duration) -> Self {
        self.discard = (time, pause);
        self
    }

    /// How many bytes of `pool` are claimed now.
    pub fn used(&self, pool: Pool) -> usize {
        lock(&self.books).used(pool)
    }

    /// Claim `bytes` of `pool` for `holder` outside a request, or `None` when there is no room.
    pub fn hold(self: &Arc<Self>, pool: Pool, holder: Holder, bytes: usize) -> Option<Claim> {
        let claim = Claim::new(self.clone(), pool);
        claim.attribute(holder);
        claim.grow(bytes).is_ok().then_some(claim)
    }
}

/// Nothing panics while it holds one of these locks, so a poisoned one is still correct.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The room one request has claimed. It is released with the last clone.
#[derive(Clone, Debug)]
pub struct Claim(Arc<Held>);

#[derive(Debug)]
struct Held {
    memory: Arc<RequestMemory>,
    /// The pool the request belongs to; a small one may be booked on the spare.
    home: Pool,
    state: Mutex<ClaimState>,
}

#[derive(Debug)]
struct ClaimState {
    pool: Pool,
    holder: Holder,
    /// What is booked.
    bytes: usize,
    /// How many bytes of the body have arrived.
    body: usize,
    /// In how many parts they arrived.
    parts: usize,
    /// When the body was first asked for.
    started: Option<Instant>,
    /// The limit of the route.
    limit: Option<BodyLimit>,
    /// The length the request declares. It may be wrong.
    declared: Option<usize>,
    /// The claim covers bytes that have not arrived.
    reservation: Option<Reservation>,
    /// Why reading the body was stopped.
    stop: Option<Stop>,
    /// The rest of a body that was stopped while its client is still sending ([`discard`]).
    rest: Option<BodyDataStream>,
}

/// The part of a claim that is ahead of its body.
#[derive(Debug)]
struct Reservation {
    /// The length the request declares.
    declared: usize,
    /// How often its route holds the bytes.
    copies: usize,
    /// What is reserved now for bytes that have not arrived.
    ahead: usize,
}

impl ClaimState {
    /// What the part of the body that has arrived takes.
    fn arrived(&self) -> usize {
        self.body
            .saturating_add(self.parts.saturating_mul(PART_BYTES))
    }
}

#[derive(Clone, Copy, Debug)]
enum Stop {
    NoRoom,
    /// The request takes more memory than its holder's whole share.
    TooLarge,
    /// The body is longer than the limit of its route.
    OverLimit,
    TooSlow,
}

/// The refusal of a request that needs more than its holder's whole share.
const TOO_LARGE: &str = "the request takes more memory than one request may take";

impl Held {
    /// Give back all that is booked.
    fn release(&self) {
        let mut state = lock(&self.state);
        let mut books = lock(&self.memory.books);
        if let Some(reservation) = state.reservation.take() {
            books.unreserve(self.home, state.holder, reservation.ahead);
        }
        books.remove(state.pool, state.holder, state.bytes);
        state.bytes = 0;
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.release();
    }
}

impl Claim {
    fn new(memory: Arc<RequestMemory>, home: Pool) -> Self {
        Self(Arc::new(Held {
            memory,
            home,
            state: Mutex::new(ClaimState {
                pool: home,
                holder: Holder::Unknown,
                bytes: 0,
                body: 0,
                parts: 0,
                started: None,
                limit: None,
                declared: None,
                reservation: None,
                stop: None,
                rest: None,
            }),
        }))
    }

    /// Book the request on `holder`'s share, once its credential is checked. It has no effect
    /// once something is claimed.
    pub(crate) fn attribute(&self, holder: Holder) {
        let mut state = lock(&self.0.state);
        if state.bytes == 0 {
            state.holder = holder;
        }
    }

    /// Raise the claim to `bytes`. When that is refused, it stays as it was.
    fn grow(&self, bytes: usize) -> Result<(), Stop> {
        let mut state = lock(&self.0.state);
        let bytes = bytes.max(FLOOR_BYTES);
        if bytes <= state.bytes {
            return Ok(());
        }
        if bytes > self.0.home.share(state.holder) {
            return Err(Stop::TooLarge);
        }
        let mut books = lock(&self.0.memory.books);
        books.remove(state.pool, state.holder, state.bytes);
        let spare = self.0.home == Pool::General && bytes <= SMALL_BYTES;
        for pool in [Some(self.0.home), spare.then_some(Pool::Spare)]
            .into_iter()
            .flatten()
        {
            if books.fits(pool, state.holder, bytes) {
                books.add(pool, state.holder, bytes);
                state.pool = pool;
                state.bytes = bytes;
                return Ok(());
            }
        }
        books.add(state.pool, state.holder, state.bytes);
        Err(Stop::NoRoom)
    }

    /// Start to read the body: judge its declared length, before any of it is read.
    ///
    /// The whole need has to fit now, but only a part of it is booked ahead of the body, if any is
    /// left. Callers whose credential is not checked share one small part of the pool, so a length
    /// that one of them only declares is held against its limit and nothing else. The same goes
    /// for a small body, which claims soon enough as it arrives.
    fn begin(&self) -> Result<(), Stop> {
        let mut guard = lock(&self.0.state);
        let state = &mut *guard;
        state.started = Some(Instant::now());
        let (Some(limit), Some(declared)) = (&state.limit, state.declared) else {
            return Ok(());
        };
        if declared > limit.bytes {
            return Err(Stop::OverLimit);
        }
        let (home, holder, copies) = (self.0.home, state.holder, limit.copies);
        let need = declared.saturating_mul(copies);
        if holder == Holder::Unknown || need <= SMALL_BYTES {
            return Ok(());
        }
        if need > home.share(holder) {
            return Err(Stop::TooLarge);
        }
        let mut books = lock(&self.0.memory.books);
        if !books.fits(home, holder, need) {
            return Err(Stop::NoRoom);
        }
        let ahead = books.reserve(home, holder, need);
        if ahead > 0 {
            books.add(home, holder, ahead);
            state.bytes = ahead;
            state.reservation = Some(Reservation {
                declared,
                copies,
                ahead,
            });
        }
        Ok(())
    }

    /// When the reservation ends, unless more of the body arrives before that.
    fn reserved_until(&self) -> Option<Instant> {
        let state = lock(&self.0.state);
        let started = state.started.filter(|_| state.reservation.is_some())?;
        let earned = Duration::from_secs((state.body / RESERVED_PACE) as u64);
        Some(started + self.0.memory.reserved + earned)
    }

    /// Lower the claim to what has arrived. The body goes on, and claims as it arrives.
    fn end_reservation(&self) {
        let mut state = lock(&self.0.state);
        let mut books = lock(&self.0.memory.books);
        if let Some(reservation) = state.reservation.take() {
            books.unreserve(self.0.home, state.holder, reservation.ahead);
        }
        let bytes = state.arrived().max(FLOOR_BYTES).min(state.bytes);
        books.remove(state.pool, state.holder, state.bytes - bytes);
        state.bytes = bytes;
    }

    /// Claim room for a part of the body that has arrived, and check its size and its pace.
    ///
    /// Under a reservation the claim is what the arrived bytes will take, and the reservation on
    /// top of that until the rest of the body needs less. When there is no room for it, the claim
    /// of a body without a reservation is enough to go on.
    fn arrived(&self, bytes: usize) -> Result<(), Stop> {
        let (booked, wanted, late) = {
            let mut guard = lock(&self.0.state);
            let state = &mut *guard;
            state.body = state.body.saturating_add(bytes);
            state.parts = state.parts.saturating_add(1);
            let (body, booked) = (state.body, state.arrived());
            if state.limit.as_ref().is_some_and(|limit| body > limit.bytes) {
                return Err(Stop::OverLimit);
            }
            let mut wanted = booked;
            if let Some(reservation) = &mut state.reservation {
                let missing = reservation.declared.saturating_sub(body);
                let ahead = reservation
                    .ahead
                    .min(missing.saturating_mul(reservation.copies));
                lock(&self.0.memory.books).unreserve(
                    self.0.home,
                    state.holder,
                    reservation.ahead - ahead,
                );
                reservation.ahead = ahead;
                let arrived = body.saturating_mul(reservation.copies);
                wanted = booked.max(arrived.saturating_add(ahead));
            }
            let earned = Duration::from_secs((body / READ_PACE) as u64);
            let late = state
                .started
                .is_some_and(|started| started.elapsed() > self.0.memory.grace + earned);
            (booked, wanted, late)
        };
        if self.grow(wanted).is_err() {
            self.grow(booked)?;
        }
        if late { Err(Stop::TooSlow) } else { Ok(()) }
    }

    fn stop(&self, stop: Stop) -> BoxError {
        lock(&self.0.state).stop = Some(stop);
        match stop {
            Stop::NoRoom => "no memory for the request body",
            Stop::TooLarge => TOO_LARGE,
            Stop::OverLimit => "the request body is over the limit of its route",
            Stop::TooSlow => "the request body arrives too slowly",
        }
        .into()
    }
}

/// The largest body of a route, and the answer to a longer one.
#[derive(Clone, Debug)]
pub(crate) struct BodyLimit {
    bytes: usize,
    /// How often the route holds the bytes of the body, before it parses anything.
    copies: usize,
    /// The type of the problem.
    code: &'static str,
    detail: Arc<str>,
}

impl BodyLimit {
    /// The limit of a route that parses its body as JSON.
    pub(crate) fn json(bytes: usize) -> Self {
        Self {
            bytes,
            copies: TEXT_COPIES,
            code: "payload_too_large",
            detail: format!("the request body is larger than the limit of {bytes} bytes").into(),
        }
    }

    /// The limit of a route that passes the bytes of its body on.
    pub(crate) fn raw(bytes: usize) -> Self {
        Self {
            copies: 1,
            ..Self::json(bytes)
        }
    }

    /// The limit of `documents.create`, whose answer also names the limit of the file.
    pub(crate) fn create(limit: CreateLimit) -> Self {
        let body = Self::json(limit.body_bytes());
        let detail = format!("{}: a file of at most {} MiB", body.detail, limit.mib());
        Self {
            detail: detail.into(),
            ..body
        }
    }

    /// The same limit, with the route's own type of problem.
    pub(crate) fn coded(self, code: &'static str) -> Self {
        Self { code, ..self }
    }
}

/// Give a route its [`BodyLimit`], in place of the one of the router around it.
pub(crate) async fn limit_body(
    State(limit): State<BodyLimit>,
    mut request: Request,
    next: Next,
) -> Response {
    DefaultBodyLimit::max(limit.bytes).apply(&mut request);
    if let Some(claim) = request.extensions().get::<Claim>() {
        lock(&claim.0.state).limit = Some(limit);
    }
    next.run(request).await
}

/// A request body whose parts are claimed as they arrive. Both its clocks start when a handler
/// first asks for it, and silence counts only while a handler waits for the next part.
struct ClaimedBody {
    body: BodyDataStream,
    claim: Claim,
    pause: Option<Pin<Box<Sleep>>>,
    /// Wakes the reader when the reservation ends.
    reservation: Option<Pin<Box<Sleep>>>,
    waiting: bool,
    /// The client sends its body: it does not wait for a go-ahead, or has had it.
    sending: bool,
}

impl ClaimedBody {
    /// Refuse the body. The handler hears of it now and lets go of what it has read; the rest of
    /// the body is left to [`claim_bodies`].
    fn refuse(&mut self, stop: Stop) -> BoxError {
        if self.sending {
            let rest = std::mem::replace(&mut self.body, Body::empty().into_data_stream());
            lock(&self.claim.0.state).rest = Some(rest);
        }
        self.claim.stop(stop)
    }
}

/// Read what still arrives of a refused body and throw it away, for a limited time.
async fn discard(mut rest: BodyDataStream, (time, pause): (Duration, Duration)) {
    let end = tokio::time::Instant::now() + time;
    loop {
        let now = tokio::time::Instant::now();
        let silence = end.min(now + pause);
        let part = std::future::poll_fn(|context| Pin::new(&mut rest).poll_next(context));
        if now >= end
            || !matches!(
                tokio::time::timeout_at(silence, part).await,
                Ok(Some(Ok(_)))
            )
        {
            return;
        }
    }
}

impl Stream for ClaimedBody {
    type Item = Result<Bytes, BoxError>;

    fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = &mut *self;
        let limit = this.claim.0.memory.pause;
        let first = this.pause.is_none();
        let pause = this
            .pause
            .get_or_insert_with(|| Box::pin(tokio::time::sleep(limit)));
        if first && let Err(stop) = this.claim.begin() {
            return Poll::Ready(Some(Err(this.refuse(stop))));
        }
        if let Some(until) = this.claim.reserved_until() {
            let until = tokio::time::Instant::from(until);
            let timer = this
                .reservation
                .get_or_insert_with(|| Box::pin(tokio::time::sleep_until(until)));
            timer.as_mut().reset(until);
            if timer.as_mut().poll(context).is_ready() {
                this.claim.end_reservation();
            }
        }
        if !this.waiting {
            this.waiting = true;
            pause.as_mut().reset(tokio::time::Instant::now() + limit);
        }
        let part = match Pin::new(&mut this.body).poll_next(context) {
            Poll::Ready(part) => part,
            Poll::Pending => {
                return pause
                    .as_mut()
                    .poll(context)
                    .map(|()| Some(Err(this.claim.stop(Stop::TooSlow))));
            }
        };
        this.waiting = false;
        Poll::Ready(part.map(|part| -> Self::Item {
            let bytes = part?;
            this.sending = true;
            match this.claim.arrived(bytes.len()) {
                Ok(()) => Ok(bytes),
                Err(Stop::TooSlow) => Err(this.claim.stop(Stop::TooSlow)),
                Err(stop) => Err(this.refuse(stop)),
            }
        }))
    }
}

/// Claim room for every request body while it is read, and hold it until the response is ready.
///
/// Nothing is claimed before a handler asks for the body, so a request that is refused on its
/// credential claims nothing.
pub(crate) async fn claim_bodies(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let claim = Claim::new(state.memory.clone(), Pool::of(request.uri().path()));
    lock(&claim.0.state).declared = request
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|length| length.to_str().ok())
        .and_then(|length| length.parse().ok());
    let sending = !request.headers().contains_key(header::EXPECT);
    request.extensions_mut().insert(claim.clone());
    let reader = claim.clone();
    let request = request.map(|body| {
        if body.is_end_stream() {
            return body;
        }
        Body::from_stream(ClaimedBody {
            body: body.into_data_stream(),
            claim: reader,
            pause: None,
            reservation: None,
            waiting: false,
            sending,
        })
    });
    let response = next.run(request).await;
    let (stop, limit, rest) = {
        let mut state = lock(&claim.0.state);
        (state.stop, state.limit.clone(), state.rest.take())
    };
    if let Some(rest) = rest {
        // The handler has ended, so what it had read is gone.
        claim.0.release();
        discard(rest, state.memory.discard).await;
    }
    match stop {
        // The handler saw a body that broke off; this is why.
        Some(Stop::NoRoom) => ApiError::overloaded().into_response(),
        Some(Stop::TooLarge) => ApiError::unprocessable(TOO_LARGE).into_response(),
        Some(Stop::TooSlow) => ApiError::new(
            StatusCode::REQUEST_TIMEOUT,
            "request_timeout",
            "the request body arrived too slowly; send the request again",
        )
        .into_response(),
        // A handler that has a limit of its own has already said so.
        Some(Stop::OverLimit) if response.status() != StatusCode::PAYLOAD_TOO_LARGE => limit
            .map_or(response, |limit| {
                let status = StatusCode::PAYLOAD_TOO_LARGE;
                ApiError::new(status, limit.code, &*limit.detail).into_response()
            }),
        Some(Stop::OverLimit) | None => response,
    }
}

/// Book the request on `holder`'s share ([`Claim::attribute`]).
pub(crate) fn attribute(extensions: &Extensions, holder: Holder) {
    if let Some(claim) = extensions.get::<Claim>() {
        claim.attribute(holder);
    }
}

/// Why a body that has been read is not parsed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unparsed {
    /// The body or its values would take too much memory, or are nested too deeply.
    Values(&'static str),
    /// The process has no room for them now.
    NoRoom,
}

/// Measure `body` and claim the memory its parsed values take, `copies` times, and that of its
/// text, [`TEXT_COPIES`] times.
pub(crate) fn admit(
    extensions: &Extensions,
    body: &[u8],
    limit: usize,
    copies: usize,
) -> Result<(), Unparsed> {
    match extensions.get::<Claim>() {
        Some(claim) => claim.admit_copies(body, limit, copies),
        None => body_budget::measure(body, limit)
            .map(drop)
            .map_err(Unparsed::Values),
    }
}

impl Claim {
    /// [`admit`] for a handler that reads the bytes itself and parses them once.
    pub(crate) fn admit(&self, body: &[u8]) -> Result<(), Unparsed> {
        self.admit_copies(body, body_budget::MAX_PARSED_BYTES, 1)
    }

    fn admit_copies(&self, body: &[u8], limit: usize, copies: usize) -> Result<(), Unparsed> {
        let values = body_budget::measure(body, limit).map_err(Unparsed::Values)?;
        let values = values.saturating_mul(copies);
        let bytes = values.saturating_add(body.len().saturating_mul(TEXT_COPIES));
        self.grow(bytes).map_err(|stop| match stop {
            Stop::TooLarge => Unparsed::Values(TOO_LARGE),
            Stop::NoRoom | Stop::OverLimit | Stop::TooSlow => Unparsed::NoRoom,
        })
    }
}

/// Whether the largest body of one `documents.create` call, whose values are few, fits in the
/// share of one tenant. It is the largest body any route parses.
const fn create_limit_fits(limit: CreateLimit) -> bool {
    limit.body_bytes() * TEXT_COPIES + MIB <= Pool::General.share(Holder::Platform)
}

const _: () = assert!(create_limit_fits(CreateLimit::DEFAULT));

/// The limit that the setting `value` names, or why this process cannot keep it.
pub(crate) fn create_limit(value: &str) -> Result<CreateLimit, String> {
    let limit = CreateLimit::parse(value)?;
    if create_limit_fits(limit) {
        return Ok(limit);
    }
    let largest = (1..limit.mib())
        .rev()
        .find(|mib| create_limit_fits(CreateLimit::of_mib(*mib)))
        .unwrap_or_default();
    Err(format!(
        "a file of {} MiB does not fit in the memory one tenant may use at once; the largest \
         value is {largest}",
        limit.mib()
    ))
}

/// `Json<T>` for a body that is measured, and whose memory is claimed, before it is parsed.
///
/// Apart from those two refusals it answers as axum's [`Json`] does.
#[derive(Clone, Debug)]
pub struct Bounded<T>(pub T);

/// Why [`Bounded`] refused a body.
#[derive(Debug)]
pub enum BoundedRejection {
    /// axum's own refusal: the body, its content type or its shape.
    Json(JsonRejection),
    /// The body was not parsed.
    Unparsed(Unparsed),
}

impl From<Unparsed> for ApiError {
    fn from(unparsed: Unparsed) -> Self {
        match unparsed {
            Unparsed::Values(detail) => Self::unprocessable(detail),
            Unparsed::NoRoom => Self::overloaded(),
        }
    }
}

impl IntoResponse for BoundedRejection {
    fn into_response(self) -> Response {
        match self {
            Self::Json(rejection) => rejection.into_response(),
            Self::Unparsed(unparsed) => ApiError::from(unparsed).into_response(),
        }
    }
}

impl<T: DeserializeOwned> FromRequest<AppState> for Bounded<T> {
    type Rejection = BoundedRejection;

    async fn from_request(request: Request, state: &AppState) -> Result<Self, Self::Rejection> {
        Self::within(request, state, body_budget::MAX_PARSED_BYTES).await
    }
}

impl<T: DeserializeOwned> Bounded<T> {
    /// The body of `request`, when its values take at most `limit` bytes.
    pub(crate) async fn within(
        request: Request,
        state: &AppState,
        limit: usize,
    ) -> Result<Self, BoundedRejection> {
        let (parts, body) = request.into_parts();
        let body = Bytes::from_request(Request::from_parts(parts.clone(), body), state)
            .await
            .map_err(|rejection| BoundedRejection::Json(rejection.into()))?;
        admit(&parts.extensions, &body, limit, 1).map_err(BoundedRejection::Unparsed)?;
        let Json(value) = Json::from_request(Request::from_parts(parts, Body::from(body)), state)
            .await
            .map_err(BoundedRejection::Json)?;
        Ok(Self(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tenant(id: u128) -> Holder {
        Holder::Tenant(Uuid::from_u128(id))
    }

    #[test]
    fn a_claim_is_released_with_its_last_clone() {
        let memory = Arc::new(RequestMemory::default());
        let claim = memory.hold(Pool::General, tenant(1), 10 * MIB).unwrap();
        let clone = claim.clone();
        drop(claim);
        assert_eq!(memory.used(Pool::General), 10 * MIB);
        drop(clone);
        assert_eq!(memory.used(Pool::General), 0);
        assert!(lock(&memory.books).claimed.is_empty());
    }

    #[test]
    fn a_claim_is_released_after_a_panic() {
        let memory = Arc::new(RequestMemory::default());
        let claim = memory.hold(Pool::General, tenant(1), 10 * MIB).unwrap();
        let ended = std::thread::spawn(move || {
            let _held = claim;
            panic!("the invocation failed");
        })
        .join();
        assert!(ended.is_err());
        assert_eq!(memory.used(Pool::General), 0);
    }

    #[test]
    fn one_tenant_cannot_take_the_whole_pool() {
        let memory = Arc::new(RequestMemory::default());
        let first = memory.hold(Pool::General, tenant(1), 512 * MIB);
        assert!(first.is_some());
        assert!(memory.hold(Pool::General, tenant(1), 2 * MIB).is_none());
        assert!(memory.hold(Pool::General, tenant(2), 100 * MIB).is_some());
    }

    #[test]
    fn a_request_above_its_share_is_refused_and_not_claimed_lower() {
        let memory = Arc::new(RequestMemory::default());
        let claim = memory.hold(Pool::General, tenant(1), 100 * MIB).unwrap();
        assert!(matches!(claim.grow(512 * MIB + 1), Err(Stop::TooLarge)));
        assert_eq!(memory.used(Pool::General), 100 * MIB);
        assert!(claim.grow(512 * MIB).is_ok());
        for (pool, bytes) in [(Pool::General, 32 * MIB), (Pool::Control, MIB)] {
            assert!(memory.hold(pool, Holder::Unknown, bytes + 1).is_none());
            assert!(memory.hold(pool, Holder::Unknown, bytes).is_some());
        }
    }

    #[test]
    fn unknown_callers_leave_the_others_their_room() {
        let memory = Arc::new(RequestMemory::default());
        let _unknown = [
            memory
                .hold(Pool::General, Holder::Unknown, 32 * MIB)
                .unwrap(),
            memory.hold(Pool::Spare, Holder::Unknown, 4 * MIB).unwrap(),
        ];
        assert!(memory.hold(Pool::General, Holder::Unknown, KIB).is_none());
        for holder in [Holder::Platform, tenant(1)] {
            assert!(memory.hold(Pool::General, holder, 512 * MIB).is_some());
        }
    }

    /// A body in small parts takes far more than its bytes, but keeps the pace of its bytes.
    #[test]
    fn every_received_part_is_claimed() {
        let memory = Arc::new(RequestMemory::default());
        let claim = Claim::new(memory.clone(), Pool::General);
        for _ in 0..10_000 {
            assert!(claim.arrived(1).is_ok());
        }
        assert_eq!(memory.used(Pool::General), 10_000 * (1 + PART_BYTES));
        assert_eq!(lock(&claim.0.state).body, 10_000);
    }

    /// A length that nobody vouches for reserves nothing; a body that loses its reservation keeps
    /// the claim of what has arrived.
    #[test]
    fn a_declared_length_is_reserved_for_a_known_caller() {
        let memory = Arc::new(RequestMemory::default());
        for (holder, reserved) in [(Holder::Unknown, 0), (tenant(1), 12 * MIB)] {
            let claim = Claim::new(memory.clone(), Pool::General);
            claim.attribute(holder);
            {
                let mut state = lock(&claim.0.state);
                state.limit = Some(BodyLimit::json(16 * MIB));
                state.declared = Some(4 * MIB);
            }
            assert!(claim.begin().is_ok());
            assert_eq!(memory.used(Pool::General), reserved, "{holder:?}");
            assert_eq!(claim.reserved_until().is_some(), reserved > 0);
            assert!(claim.arrived(MIB).is_ok());
            assert_eq!(
                memory.used(Pool::General),
                reserved.max(MIB + PART_BYTES),
                "{holder:?}"
            );
            claim.end_reservation();
            assert_eq!(memory.used(Pool::General), MIB + PART_BYTES, "{holder:?}");
        }
        assert_eq!(memory.used(Pool::General), 0);
    }

    fn declared(memory: &Arc<RequestMemory>, holder: Holder, bytes: usize) -> Claim {
        let claim = Claim::new(memory.clone(), Pool::General);
        claim.attribute(holder);
        let mut state = lock(&claim.0.state);
        state.limit = Some(BodyLimit::create(CreateLimit::DEFAULT));
        state.declared = Some(bytes);
        drop(state);
        claim
    }

    /// Whatever is declared, one tenant reserves 16 MiB and all together 32 MiB, and a body without
    /// a reservation goes on.
    #[test]
    fn reservations_leave_the_others_their_room() {
        let memory = Arc::new(RequestMemory::default());
        let claims: Vec<Claim> = (0..12)
            .map(|n| declared(&memory, tenant(n / 3), 100 * MIB))
            .collect();
        for claim in &claims {
            assert!(claim.begin().is_ok());
        }
        assert_eq!(memory.used(Pool::General), 32 * MIB);
        assert!(claims[11].arrived(1).is_ok());
        let _unknown = memory.hold(Pool::General, Holder::Unknown, 32 * MIB);
        let whole = memory.hold(Pool::General, tenant(8), 512 * MIB);
        let ordinary = memory.hold(Pool::General, tenant(9), 48 * MIB);
        assert!(whole.is_some() && ordinary.is_some());
        drop(claims);
        assert!(lock(&memory.books).ahead.is_empty());
    }

    /// The reservation moves ahead of the body, and at its end the claim is what the call takes.
    #[test]
    fn the_largest_upload_fits_behind_its_reservation() {
        let memory = Arc::new(RequestMemory::default());
        let length = CreateLimit::DEFAULT.body_bytes();
        let claim = declared(&memory, tenant(1), length);
        assert!(claim.begin().is_ok());
        assert_eq!(memory.used(Pool::General), 16 * MIB);
        assert!(claim.arrived(MIB).is_ok());
        assert_eq!(memory.used(Pool::General), 19 * MIB);
        assert!(claim.arrived(length - MIB).is_ok());
        assert_eq!(memory.used(Pool::General), 3 * length);
        assert!(lock(&memory.books).ahead.is_empty());
        assert!(claim.grow(3 * length + MIB).is_ok());
    }

    /// Neither its text nor one copy of its values passes the share; together they do.
    #[test]
    fn a_body_that_takes_more_than_a_share_is_refused() {
        let memory = Arc::new(RequestMemory::default());
        let claim = memory.hold(Pool::Jobs, tenant(1), 0).unwrap();
        let body = format!("[0{}]", ",0".repeat(500_000));
        assert_eq!(
            claim.admit_copies(body.as_bytes(), 64 * MIB, 3),
            Err(Unparsed::Values(TOO_LARGE))
        );
        assert_eq!(memory.used(Pool::Jobs), FLOOR_BYTES);
    }

    #[test]
    fn a_text_is_claimed_three_times() {
        let memory = Arc::new(RequestMemory::default());
        let claim = memory.hold(Pool::General, tenant(1), 0).unwrap();
        let body = format!("\"{}\"", "a".repeat(MIB));
        let values = body_budget::measure(body.as_bytes(), MIB * 2).unwrap();
        claim.admit(body.as_bytes()).unwrap();
        assert_eq!(memory.used(Pool::General), values + 3 * body.len());
    }

    #[test]
    fn two_of_the_largest_workbooks_fit() {
        let memory = Arc::new(RequestMemory::default());
        let bytes = body_budget::largest_workbook();
        let values = body_budget::measure(&bytes, body_budget::MAX_PARSED_BYTES).unwrap();
        let claimed = values + TEXT_COPIES * bytes.len();
        let first = memory.hold(Pool::General, tenant(1), claimed);
        let second = memory.hold(Pool::General, tenant(1), claimed);
        assert!(first.is_some() && second.is_some(), "{claimed} bytes each");
    }

    #[test]
    fn a_small_request_uses_the_spare_and_a_large_one_does_not() {
        let memory = Arc::new(RequestMemory::default());
        let _full = [
            memory.hold(Pool::General, tenant(1), 512 * MIB).unwrap(),
            memory.hold(Pool::General, tenant(2), 128 * MIB).unwrap(),
        ];
        let small = memory.hold(Pool::General, tenant(1), 2 * KIB).unwrap();
        assert_eq!(memory.used(Pool::Spare), FLOOR_BYTES);
        assert!(matches!(small.grow(2 * MIB), Err(Stop::NoRoom)));
        assert_eq!(memory.used(Pool::Spare), FLOOR_BYTES);
        assert!(memory.hold(Pool::General, tenant(3), 2 * MIB).is_none());
        drop(small);
        assert_eq!(memory.used(Pool::Spare), 0);
    }

    #[test]
    fn a_claim_that_finds_no_room_keeps_what_it_had() {
        let memory = Arc::new(RequestMemory::default());
        let _other = memory.hold(Pool::General, tenant(1), 512 * MIB).unwrap();
        let claim = memory.hold(Pool::General, tenant(2), 100 * MIB).unwrap();
        assert!(matches!(claim.grow(200 * MIB), Err(Stop::NoRoom)));
        assert_eq!(memory.used(Pool::General), 612 * MIB);
    }

    #[test]
    fn a_path_names_its_pool() {
        for (path, pool) in [
            ("/api/actions/andon.engage/invocations", Pool::Control),
            ("/api/actions/documents.create/invocations", Pool::General),
            ("/api/jobs/1/result", Pool::Jobs),
            ("/api/jobs/1/outputs/result", Pool::General),
            ("/mcp", Pool::General),
        ] {
            assert_eq!(Pool::of(path), pool, "{path}");
        }
    }
}
