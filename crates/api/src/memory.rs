//! The memory that request bodies may take in this process, all requests together.
//!
//! [`crate::body_budget`] bounds one body. This bounds their sum: a request claims room for its
//! body as the bytes arrive, and for the parsed values before they are built. A claim never
//! waits. Without room the answer is `503` with `Retry-After`, so requests cannot hold room while
//! waiting for more of it.
//!
//! The claim is released when its last [`Claim`] is dropped, however the request ends: the
//! middleware holds one until the response is ready, a queued invocation takes one along, and an
//! MCP call carries one in its request extensions.
//!
//! Only HTTP requests claim. An action that invokes another action does so in this process,
//! without a request, and never needs room of its own here.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use axum::body::{Body, Bytes, HttpBody};
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request, State};
use axum::http::{Extensions, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::{BoxError, Json};
use serde::de::DeserializeOwned;
use tokio_stream::StreamExt;
use uuid::Uuid;

use crate::body_budget;
use crate::error::ApiError;
use crate::state::AppState;

const KIB: usize = 1024;
const MIB: usize = 1024 * KIB;

/// What every request with a body claims at least: its headers, its session and its task.
const FLOOR_BYTES: usize = 64 * KIB;

/// The largest claim that may use [`Pool::Spare`].
const SMALL_BYTES: usize = MIB;

/// How long a body may stay silent.
const READ_PAUSE: Duration = Duration::from_secs(30);

/// How long a body may take, before the time its size earns it.
const READ_GRACE: Duration = Duration::from_secs(60);

/// The slowest average pace of a body past [`READ_GRACE`], in bytes per second: 1 Mbit/s.
const READ_PACE: usize = 128 * KIB;

/// Where a claim is booked. The pools are separate, so a full one leaves the others usable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pool {
    /// Every request, unless named below.
    General,
    /// Small requests when [`Pool::General`] has no room for them.
    Spare,
    /// The result a job reports. It ends work that is already paid for.
    Jobs,
    /// The andon cord. A stop control must not depend on the load it may need to stop.
    Control,
}

impl Pool {
    /// The most this pool holds.
    fn size(self) -> usize {
        match self {
            // Two of the largest workbooks fit: each is claimed at about 250 MiB.
            Self::General => 640 * MIB,
            Self::Spare => 32 * MIB,
            Self::Jobs => 64 * MIB,
            Self::Control => 8 * MIB,
        }
    }

    /// The most one tenant holds of it, which is also the most one request is claimed at. A
    /// request that takes more is alone in its tenant's share rather than refused for good.
    fn share(self) -> usize {
        match self {
            Self::General => 512 * MIB,
            Self::Spare => 16 * MIB,
            Self::Jobs => 64 * MIB,
            Self::Control => MIB,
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

/// What is claimed, by pool and tenant. Requests without a tenant share one entry.
#[derive(Debug, Default)]
struct Books(HashMap<(Pool, Option<Uuid>), usize>);

impl Books {
    fn used(&self, pool: Pool) -> usize {
        self.0
            .iter()
            .filter(|((booked, _), _)| *booked == pool)
            .map(|(_, bytes)| bytes)
            .sum()
    }

    fn fits(&self, pool: Pool, tenant: Option<Uuid>, bytes: usize) -> bool {
        let held = self.0.get(&(pool, tenant)).copied().unwrap_or(0);
        held + bytes <= pool.share() && self.used(pool) + bytes <= pool.size()
    }

    fn add(&mut self, pool: Pool, tenant: Option<Uuid>, bytes: usize) {
        if bytes > 0 {
            *self.0.entry((pool, tenant)).or_default() += bytes;
        }
    }

    fn remove(&mut self, pool: Pool, tenant: Option<Uuid>, bytes: usize) {
        if let Some(held) = self.0.get_mut(&(pool, tenant)) {
            *held = held.saturating_sub(bytes);
            if *held == 0 {
                self.0.remove(&(pool, tenant));
            }
        }
    }
}

/// The books of this process. One per [`AppState`].
#[derive(Debug, Default)]
pub struct RequestMemory(Mutex<Books>);

impl RequestMemory {
    /// How many bytes of `pool` are claimed now.
    pub fn used(&self, pool: Pool) -> usize {
        lock(&self.0).used(pool)
    }

    /// Claim `bytes` of `pool` for `tenant` outside a request, or `None` when there is no room.
    pub fn hold(self: &Arc<Self>, pool: Pool, tenant: Option<Uuid>, bytes: usize) -> Option<Claim> {
        let claim = Claim::new(self.clone(), pool);
        lock(&claim.0.state).tenant = tenant;
        claim.grow(bytes).then_some(claim)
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
    started: Instant,
    state: Mutex<ClaimState>,
}

#[derive(Debug)]
struct ClaimState {
    pool: Pool,
    tenant: Option<Uuid>,
    /// What is booked.
    bytes: usize,
    /// How many bytes of the body have arrived.
    body: usize,
    /// Why reading the body was stopped.
    stop: Option<Stop>,
}

#[derive(Clone, Copy, Debug)]
enum Stop {
    NoRoom,
    TooSlow,
}

impl Drop for Held {
    fn drop(&mut self) {
        let state = self.state.get_mut().unwrap_or_else(PoisonError::into_inner);
        lock(&self.memory.0).remove(state.pool, state.tenant, state.bytes);
    }
}

impl Claim {
    fn new(memory: Arc<RequestMemory>, home: Pool) -> Self {
        Self(Arc::new(Held {
            memory,
            home,
            started: Instant::now(),
            state: Mutex::new(ClaimState {
                pool: home,
                tenant: None,
                bytes: 0,
                body: 0,
                stop: None,
            }),
        }))
    }

    /// Book the request on `tenant`'s share. It has no effect once something is claimed.
    pub(crate) fn attribute(&self, tenant: Uuid) {
        let mut state = lock(&self.0.state);
        if state.bytes == 0 {
            state.tenant = Some(tenant);
        }
    }

    /// Raise the claim to `bytes`. Without room for that, it stays as it was.
    fn grow(&self, bytes: usize) -> bool {
        let mut state = lock(&self.0.state);
        let bytes = bytes.max(FLOOR_BYTES);
        if bytes.min(state.pool.share()) <= state.bytes {
            return true;
        }
        let mut books = lock(&self.0.memory.0);
        books.remove(state.pool, state.tenant, state.bytes);
        let spare = self.0.home == Pool::General && bytes <= SMALL_BYTES;
        for pool in [Some(self.0.home), spare.then_some(Pool::Spare)]
            .into_iter()
            .flatten()
        {
            let claimed = bytes.min(pool.share());
            if books.fits(pool, state.tenant, claimed) {
                books.add(pool, state.tenant, claimed);
                state.pool = pool;
                state.bytes = claimed;
                return true;
            }
        }
        books.add(state.pool, state.tenant, state.bytes);
        false
    }

    /// Claim room for a part of the body that has arrived.
    fn arrived(&self, bytes: usize) -> bool {
        let body = {
            let mut state = lock(&self.0.state);
            state.body = state.body.saturating_add(bytes);
            state.body
        };
        self.grow(body)
    }

    /// Whether the body arrives slower than [`READ_PACE`].
    fn too_slow(&self) -> bool {
        let earned = Duration::from_secs((lock(&self.0.state).body / READ_PACE) as u64);
        self.0.started.elapsed() > READ_GRACE + earned
    }

    fn stop(&self, stop: Stop) -> BoxError {
        lock(&self.0.state).stop = Some(stop);
        match stop {
            Stop::NoRoom => "no memory for the request body",
            Stop::TooSlow => "the request body arrives too slowly",
        }
        .into()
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
    request.extensions_mut().insert(claim.clone());
    let reader = claim.clone();
    let request = request.map(|body| {
        if body.is_end_stream() {
            return body;
        }
        Body::from_stream(body.into_data_stream().timeout(READ_PAUSE).map(
            move |part| -> Result<Bytes, BoxError> {
                match part {
                    Err(_) => Err(reader.stop(Stop::TooSlow)),
                    Ok(Err(error)) => Err(error.into()),
                    Ok(Ok(bytes)) => {
                        if !reader.arrived(bytes.len()) {
                            return Err(reader.stop(Stop::NoRoom));
                        }
                        if reader.too_slow() {
                            return Err(reader.stop(Stop::TooSlow));
                        }
                        Ok(bytes)
                    }
                }
            },
        ))
    });
    let response = next.run(request).await;
    let stop = lock(&claim.0.state).stop;
    match stop {
        // The handler saw a body that broke off; this is why.
        Some(Stop::NoRoom) => ApiError::overloaded().into_response(),
        Some(Stop::TooSlow) => ApiError::new(
            StatusCode::REQUEST_TIMEOUT,
            "request_timeout",
            "the request body arrives too slowly",
        )
        .into_response(),
        None => response,
    }
}

/// Why a body that has been read is not parsed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unparsed {
    /// Its values would take too much memory, or are nested too deeply.
    Values(&'static str),
    /// The process has no room for them now.
    NoRoom,
}

/// Measure `body` and claim the memory its parsed values take, `copies` times.
///
/// The text of the body is counted twice: once as read, once in the values.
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
        let bytes = values
            .saturating_mul(copies)
            .saturating_add(body.len().saturating_mul(2));
        if self.grow(bytes) {
            Ok(())
        } else {
            Err(Unparsed::NoRoom)
        }
    }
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
        let (parts, body) = request.into_parts();
        let body = Bytes::from_request(Request::from_parts(parts.clone(), body), state)
            .await
            .map_err(|rejection| BoundedRejection::Json(rejection.into()))?;
        admit(&parts.extensions, &body, body_budget::MAX_PARSED_BYTES, 1)
            .map_err(BoundedRejection::Unparsed)?;
        let Json(value) = Json::from_request(Request::from_parts(parts, Body::from(body)), state)
            .await
            .map_err(BoundedRejection::Json)?;
        Ok(Self(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tenant(id: u128) -> Option<Uuid> {
        Some(Uuid::from_u128(id))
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
        assert!(lock(&memory.0).0.is_empty());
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

    /// The largest request is claimed at a tenant's share, so it is served when that is free.
    #[test]
    fn a_request_is_claimed_at_no_more_than_a_share() {
        let memory = Arc::new(RequestMemory::default());
        let claim = memory.hold(Pool::General, tenant(1), 700 * MIB);
        assert!(claim.is_some());
        assert_eq!(memory.used(Pool::General), 512 * MIB);
    }

    #[test]
    fn two_of_the_largest_workbooks_fit() {
        let memory = Arc::new(RequestMemory::default());
        let bytes = body_budget::largest_workbook();
        let values = body_budget::measure(&bytes, body_budget::MAX_PARSED_BYTES).unwrap();
        let claimed = values + 2 * bytes.len();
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
        assert!(!small.grow(2 * MIB));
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
        assert!(!claim.grow(200 * MIB));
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
