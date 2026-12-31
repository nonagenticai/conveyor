//! The memory that request bodies may take in this process, all requests together.
//!
//! [`crate::body_budget`] bounds one body. This bounds their sum: a request claims room for its
//! body as the bytes arrive, and for the parsed values before they are built. A claim never
//! waits. Without room the answer is `503` with `Retry-After`, so requests cannot hold room while
//! waiting for more of it.
//!
//! A request that declares its length is judged on it before its body is read: a length over the
//! limit of the route is refused, and for a caller whose credential is checked the claim is raised
//! at once to what a body of that length takes. That is a reservation, never a proof: what arrives
//! is still counted, a claim only grows to the larger of the two, and a body that arrives slowly
//! loses its reservation and goes on by what has arrived.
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
    fn size(self) -> usize {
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

/// What is claimed, by pool and holder.
#[derive(Debug, Default)]
struct Books(HashMap<(Pool, Holder), usize>);

impl Books {
    fn used(&self, pool: Pool) -> usize {
        self.0
            .iter()
            .filter(|((booked, _), _)| *booked == pool)
            .map(|(_, bytes)| bytes)
            .sum()
    }

    fn fits(&self, pool: Pool, holder: Holder, bytes: usize) -> bool {
        let held = self.0.get(&(pool, holder)).copied().unwrap_or(0);
        held + bytes <= pool.share(holder) && self.used(pool) + bytes <= pool.size()
    }

    fn add(&mut self, pool: Pool, holder: Holder, bytes: usize) {
        if bytes > 0 {
            *self.0.entry((pool, holder)).or_default() += bytes;
        }
    }

    fn remove(&mut self, pool: Pool, holder: Holder, bytes: usize) {
        if let Some(held) = self.0.get_mut(&(pool, holder)) {
            *held = held.saturating_sub(bytes);
            if *held == 0 {
                self.0.remove(&(pool, holder));
            }
        }
    }
}

/// The books of this process, and how long a body may take. One per [`AppState`].
#[derive(Debug)]
pub struct RequestMemory {
    books: Mutex<Books>,
    pause: Duration,
    grace: Duration,
    reserved: Duration,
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
        }
    }

    /// The same, where a body keeps its reservation for `reserved` before its pace counts.
    pub fn with_reservation(mut self, reserved: Duration) -> Self {
        self.reserved = reserved;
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
    /// The claim covers the declared length, ahead of the body.
    reserved: bool,
    /// Why reading the body was stopped.
    stop: Option<Stop>,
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

impl Drop for Held {
    fn drop(&mut self) {
        let state = self.state.get_mut().unwrap_or_else(PoisonError::into_inner);
        lock(&self.memory.books).remove(state.pool, state.holder, state.bytes);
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
                reserved: false,
                stop: None,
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
    /// Callers whose credential is not checked share one small part of the pool, so a length that
    /// one of them only declares reserves nothing. A small body over the limit is left to
    /// [`Claim::arrived`]: it is read to the limit, and a client that is still sending it then gets
    /// the answer instead of a closed connection.
    fn begin(&self) -> Result<(), Stop> {
        let bytes = {
            let mut state = lock(&self.0.state);
            state.started = Some(Instant::now());
            let (Some(limit), Some(declared)) = (&state.limit, state.declared) else {
                return Ok(());
            };
            if declared > limit.bytes {
                return if declared > SMALL_BYTES {
                    Err(Stop::OverLimit)
                } else {
                    Ok(())
                };
            }
            if state.holder == Holder::Unknown {
                return Ok(());
            }
            declared.saturating_mul(limit.copies)
        };
        self.grow(bytes)?;
        lock(&self.0.state).reserved = true;
        Ok(())
    }

    /// When the reservation ends, unless more of the body arrives before that.
    fn reserved_until(&self) -> Option<Instant> {
        let state = lock(&self.0.state);
        let started = state.started.filter(|_| state.reserved)?;
        let earned = Duration::from_secs((state.body / RESERVED_PACE) as u64);
        Some(started + self.0.memory.reserved + earned)
    }

    /// Lower the claim to what has arrived. The body goes on, and claims as it arrives.
    fn end_reservation(&self) {
        let mut state = lock(&self.0.state);
        state.reserved = false;
        let bytes = state.arrived().max(FLOOR_BYTES).min(state.bytes);
        lock(&self.0.memory.books).remove(state.pool, state.holder, state.bytes - bytes);
        state.bytes = bytes;
    }

    /// Claim room for a part of the body that has arrived, and check its size and its pace.
    fn arrived(&self, bytes: usize) -> Result<(), Stop> {
        let (booked, late) = {
            let mut state = lock(&self.0.state);
            state.body = state.body.saturating_add(bytes);
            state.parts = state.parts.saturating_add(1);
            let limit = state.limit.as_ref().map(|limit| limit.bytes);
            if limit.is_some_and(|limit| state.body > limit) {
                return Err(Stop::OverLimit);
            }
            let earned = Duration::from_secs((state.body / READ_PACE) as u64);
            (
                state.arrived(),
                state
                    .started
                    .is_some_and(|started| started.elapsed() > self.0.memory.grace + earned),
            )
        };
        self.grow(booked)?;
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
            return Poll::Ready(Some(Err(this.claim.stop(stop))));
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
            match this.claim.arrived(bytes.len()) {
                Ok(()) => Ok(bytes),
                Err(stop) => Err(this.claim.stop(stop)),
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
        })
    });
    let response = next.run(request).await;
    let (stop, limit) = {
        let state = lock(&claim.0.state);
        (state.stop, state.limit.clone())
    };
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
        assert!(lock(&memory.books).0.is_empty());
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
