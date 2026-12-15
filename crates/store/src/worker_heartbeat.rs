//! The worker liveness heartbeat (#2607): the row the poll loop refreshes and `/health/ready`
//! reads.
//!
//! `worker_heartbeat` has no `tenant_id` and no RLS, like `tenant`: worker liveness is a process
//! fact, not tenant data. The worker upserts its row on every poll tick through the runtime
//! role; readiness reads the newest `last_seen_at` and classifies it against the DATABASE clock
//! (`now()` in the same query), never the API process clock, so clock drift between pods cannot
//! make a live worker look stale or a dead one fresh.

use std::time::Duration;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

/// The row name the poll loop writes.
pub const WORKER_NAME: &str = "worker";

/// How old a heartbeat may be before readiness calls the worker stale.
///
/// The poll loop ticks every second (`conveyor_server::worker::TICK`); a 30 s window tolerates a
/// slow tick or a transient database round-trip while still flagging a stopped worker well
/// before queued work sits visibly still.
pub const FRESHNESS: Duration = Duration::from_secs(30);

/// How fresh the worker heartbeat is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeartbeatState {
    /// A worker reported within [`FRESHNESS`].
    Ok,
    /// A heartbeat exists but is older than [`FRESHNESS`].
    Stale,
    /// No worker has ever recorded a heartbeat.
    Absent,
}

impl HeartbeatState {
    /// The stable slug reported by readiness: `ok`, `stale` or `absent`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Stale => "stale",
            Self::Absent => "absent",
        }
    }
}

/// The newest heartbeat, classified against the database clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerHeartbeat {
    /// `ok`, `stale` or `absent`.
    pub state: HeartbeatState,
    /// The newest `last_seen_at`, when any heartbeat exists.
    pub last_seen_at: Option<DateTime<Utc>>,
    /// Seconds since the newest heartbeat, when one exists.
    pub age_secs: Option<i64>,
}

/// Record or refresh the worker heartbeat now.
///
/// A single statement, so a poll tick can never half-write a heartbeat, and the timestamp is the
/// database's `now()`, matching what [`read`] compares against.
pub async fn record(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO worker_heartbeat (worker, last_seen_at) VALUES ($1, now()) \
         ON CONFLICT (worker) DO UPDATE SET last_seen_at = now()",
    )
    .bind(WORKER_NAME)
    .execute(pool)
    .await?;
    Ok(())
}

/// Read the newest worker heartbeat and classify it against the database clock.
pub async fn read(pool: &PgPool) -> Result<WorkerHeartbeat, sqlx::Error> {
    let (last_seen_at, now): (Option<DateTime<Utc>>, DateTime<Utc>) =
        sqlx::query_as("SELECT max(last_seen_at), now() FROM worker_heartbeat")
            .fetch_one(pool)
            .await?;
    Ok(classify(last_seen_at, now))
}

/// Classify a heartbeat instant against `now`.
///
/// A heartbeat in the future (clock skew corrected by the database clock, or a test seam) is fresh:
/// its age clamps to zero.
pub fn classify(last_seen_at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> WorkerHeartbeat {
    let Some(last_seen_at) = last_seen_at else {
        return WorkerHeartbeat {
            state: HeartbeatState::Absent,
            last_seen_at: None,
            age_secs: None,
        };
    };
    let elapsed = now.signed_duration_since(last_seen_at);
    let age = elapsed.to_std().unwrap_or_default();
    let state = if age < FRESHNESS {
        HeartbeatState::Ok
    } else {
        HeartbeatState::Stale
    };
    WorkerHeartbeat {
        state,
        last_seen_at: Some(last_seen_at),
        age_secs: Some(age.as_secs().min(i64::MAX as u64) as i64),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn instant() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 14, 12, 0, 0)
            .single()
            .expect("a valid instant")
    }

    #[test]
    fn absent_when_no_heartbeat_exists() {
        let heartbeat = classify(None, instant());
        assert_eq!(heartbeat.state, HeartbeatState::Absent);
        assert_eq!(heartbeat.last_seen_at, None);
        assert_eq!(heartbeat.age_secs, None);
    }

    #[test]
    fn fresh_heartbeat_is_ok() {
        let last = instant() - chrono::Duration::seconds(5);
        let heartbeat = classify(Some(last), instant());
        assert_eq!(heartbeat.state, HeartbeatState::Ok);
        assert_eq!(heartbeat.age_secs, Some(5));
    }

    #[test]
    fn heartbeat_older_than_the_window_is_stale() {
        let last = instant() - chrono::Duration::seconds(FRESHNESS.as_secs() as i64);
        let heartbeat = classify(Some(last), instant());
        assert_eq!(heartbeat.state, HeartbeatState::Stale);
        assert_eq!(heartbeat.age_secs, Some(FRESHNESS.as_secs() as i64));
    }

    #[test]
    fn future_heartbeat_is_fresh() {
        let last = instant() + chrono::Duration::seconds(5);
        let heartbeat = classify(Some(last), instant());
        assert_eq!(heartbeat.state, HeartbeatState::Ok);
        assert_eq!(heartbeat.age_secs, Some(0));
    }
}
