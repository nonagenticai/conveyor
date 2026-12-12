//! The console mirror: a bounded, best-effort copy of each published envelope, for an operator
//! watching `bus:<tenant>:console`.
//!
//! **Lossy by design.** The mirror is a diagnostic, not a delivery path: the queue is bounded,
//! [`Mirror::offer`] never waits, and a full or dead queue drops the envelope. Nothing the mirror
//! does can fail or delay [`Bus::publish`]: the publish offers into the queue with `try_send` and
//! ignores the outcome, and the drain task logs nothing because a lost mirror envelope is the
//! accepted cost of keeping the bus path unbounded by a subscriber's speed.
//!
//! The mirror is **off unless a deployment enables it**: [`Bus::publish`] takes an
//! `Option<&Arc<Mirror>>`, so a deployment that never constructs one pays nothing.

use std::sync::Arc;

use redis::aio::MultiplexedConnection;
use tokio::sync::mpsc;

use crate::{Bus, Envelope, console_channel};

/// How many envelopes the console mirror holds before it drops instead of waiting.
///
/// 1024 is large enough that a burst of normal publishing is mirrored whole and small enough that
/// a subscriber that stops reading costs a fixed, small amount of memory.
pub const MIRROR_CAPACITY: usize = 1024;

/// A bounded, best-effort console mirror over one tenant-scoped pub/sub channel per envelope.
///
/// One mirrored envelope is one `PUBLISH bus:<tenant>:console <envelope json>`. Redis pub/sub is
/// fire-and-forget: a subscriber that is not listening misses it, which is the contract an operator
/// console wants (live tail, not replay — the stream and the `event` row remain the record).
pub struct Mirror {
    tx: mpsc::Sender<Envelope>,
}

impl Mirror {
    /// Start the mirror over `bus`'s Redis connection with the default [`MIRROR_CAPACITY`].
    ///
    /// Spawns the drain task on the current runtime, so this must be called from within one.
    pub fn start(bus: &Bus) -> Arc<Self> {
        Self::with_capacity(bus, MIRROR_CAPACITY)
    }

    /// [`start`](Self::start) with an explicit queue bound (tests use a small one).
    pub fn with_capacity(bus: &Bus, capacity: usize) -> Arc<Self> {
        let (tx, mut rx) = mpsc::channel(capacity);
        let mut conn = bus.connection();
        tokio::spawn(async move {
            while let Some(envelope) = rx.recv().await {
                publish(&mut conn, &envelope).await;
            }
        });
        Arc::new(Self { tx })
    }

    /// A mirror with no drain task — the state a crashed drainer leaves behind.
    ///
    /// Exposed so the publish path can be proven lossy against a genuinely broken mirror: every
    /// offer fails (the channel is closed) and the publish must still succeed.
    pub fn detached() -> Arc<Self> {
        let (tx, receiver) = mpsc::channel(MIRROR_CAPACITY);
        drop(receiver);
        Arc::new(Self { tx })
    }

    /// Best-effort enqueue. Full queue and closed queue both mean "drop": neither is an error the
    /// caller may act on, because the mirror may never change a publish's outcome.
    pub(crate) fn offer(&self, envelope: &Envelope) {
        let _ = self.tx.try_send(envelope.clone());
    }
}

/// `PUBLISH bus:<tenant>:console <json>`; a failed publish is dropped, never retried.
async fn publish(conn: &mut MultiplexedConnection, envelope: &Envelope) {
    let Ok(json) = serde_json::to_string(envelope) else {
        return;
    };
    let _: redis::RedisResult<i64> = redis::cmd("PUBLISH")
        .arg(console_channel(envelope.tenant_id))
        .arg(json)
        .query_async(conn)
        .await;
}
