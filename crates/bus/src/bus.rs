use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use redis::aio::MultiplexedConnection;
use redis::streams::{
    StreamAutoClaimReply, StreamId, StreamPendingCountReply, StreamRangeReply, StreamReadReply,
};
use thiserror::Error;

use crate::{DEAD_STREAM, Envelope, Mirror};

/// The `XPENDING` page size [`Bus::deliveries_for`] scans with.
const PENDING_PAGE: usize = 1000;

/// How many ranged `XPENDING` pages one [`Bus::deliveries_for`] call may walk.
///
/// The batch is small by construction (one read/claim), so one page finds it. The cap matters when
/// a claimed batch is scattered across the PEL: past it the remainder is resolved per id, which is
/// bounded by the batch size and never by the PEL's size.
const PENDING_PAGES_MAX: usize = 2;

/// The Redis prefix of the short-lived dead-letter idempotency marker.
///
/// The marker is keyed `(source_stream, entry_id)` and lives [`DEAD_MARKER_TTL_SECS`] seconds, so
/// the memory a redelivery window costs is one small key per dead-lettered entry per TTL — bounded
/// by the poison rate, never by the stream length.
const DEAD_MARKER_PREFIX: &str = "bus:dead:seen:";

/// How long a dead-letter marker guards against a second write of the same source entry.
///
/// It must outlast the worker's retry delay and autoclaim cadence; five minutes covers both. An
/// expired marker can let a very late redelivery write a duplicate (at-least-once, never loss);
/// that is the only residual cost of the guard.
const DEAD_MARKER_TTL_SECS: u64 = 300;

/// A care-bus failure.
///
/// The Redis variant is deliberately thin: the caller keeps the envelope and the stream id, so its
/// remedy is a retry (the entry is still pending) or a dead letter — not a message it has to parse.
#[derive(Debug, Error)]
pub enum BusError {
    #[error("redis: {0}")]
    Redis(#[from] redis::RedisError),
    #[error("the entry {entry_id} on {stream} has no `envelope` field")]
    MissingEnvelope { stream: String, entry_id: String },
    #[error("the envelope of {entry_id} on {stream} is not valid JSON: {source}")]
    Envelope {
        stream: String,
        entry_id: String,
        #[source]
        source: serde_json::Error,
    },
    #[error("serialise the envelope for {stream}: {source}")]
    Serialise {
        stream: String,
        #[source]
        source: serde_json::Error,
    },
}

/// One entry the bus could not decode: its stream id, the raw `envelope` field exactly as it
/// arrived (`None` when the entry carried no such field), and why it is unusable.
///
/// This is evidence, not an error to retry: the bytes are kept so an operator can see what poisoned
/// the handler and a caller can store them on [`DEAD_STREAM`] before acking the source entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Poison {
    pub entry_id: String,
    pub raw: Option<String>,
    pub reason: String,
}

/// What one [`Bus::read_group`] or [`Bus::autoclaim`] yields: the entries this consumer can
/// execute, and the entries the bus could not decode.
///
/// A poison entry is reported beside the batch instead of aborting it. Before this split one bad
/// entry made the whole read an `Err`, so a single poison message stranded every well-formed entry
/// read with it.
#[derive(Debug, Default)]
pub struct Batch {
    pub entries: Vec<(String, Envelope)>,
    pub poison: Vec<Poison>,
}

/// The care-bus's Redis Streams operations, over one multiplexed async connection.
///
/// One connection serves every command; [`connect`](Self::connect) is a single handshake and
/// `clone` is cheap, so a task that blocks in a loop takes its own `Bus` rather than sharing this
/// one. A **blocking** [`read_group`](Self::read_group) parks the connection it runs on for up to
/// `block_ms`, which is harmless for a dedicated `Bus` and wrong for a shared one.
#[derive(Clone)]
pub struct Bus {
    conn: MultiplexedConnection,
}

impl Bus {
    /// Connect to `url` (`redis://host:port[/db]`).
    ///
    /// The response timeout is removed rather than tuned: `XREADGROUP … BLOCK n` is a legitimate
    /// command here, and redis-rs's default timeout would abort it mid-block. The consequence is
    /// honest and bounded by design — a Redis that stops answering parks this connection instead
    /// of erroring, which the caller survives because Postgres, not Redis, is the record.
    pub async fn connect(url: &str) -> Result<Self, BusError> {
        let client = redis::Client::open(url)?;
        let config = redis::AsyncConnectionConfig::new().set_response_timeout(None);
        let conn = client
            .get_multiplexed_async_connection_with_config(&config)
            .await?;
        Ok(Self { conn })
    }

    /// `XADD` the envelope to `stream` as its one `envelope` field; returns the new entry id.
    ///
    /// The stream is created by the `XADD` if it does not exist, and no `MAXLEN` is applied: the
    /// `event` row is the record and an over-long stream is an operational fact (an ack that never
    /// happened), not something this method may silently truncate.
    ///
    /// `mirror` is the optional console mirror: after a successful `XADD` the envelope is offered to
    /// it with a non-blocking send. The offer is **lossy and ignored** — a full queue, a dead drain
    /// task or no mirror at all (`None`) cannot change this method's result or delay it. The mirror
    /// is off unless the deployment constructs one.
    pub async fn publish(
        &self,
        stream: &str,
        envelope: &Envelope,
        mirror: Option<&Arc<Mirror>>,
    ) -> Result<String, BusError> {
        let json = serde_json::to_string(envelope).map_err(|source| BusError::Serialise {
            stream: stream.to_owned(),
            source,
        })?;
        let mut conn = self.conn.clone();
        let id: String = redis::cmd("XADD")
            .arg(stream)
            .arg("*")
            .arg("envelope")
            .arg(json)
            .query_async(&mut conn)
            .await?;
        if let Some(mirror) = mirror {
            mirror.offer(envelope);
        }
        Ok(id)
    }

    /// A clone of the multiplexed connection, for a task (the console mirror) that shares this
    /// bus's Redis without a second handshake.
    pub(crate) fn connection(&self) -> MultiplexedConnection {
        self.conn.clone()
    }

    /// `FLUSHALL` — the Redis-loss rehearsal.
    ///
    /// Production never calls this; the test that proves the replay property does. The bus holds
    /// no state the run depends on, so wiping it must leave Postgres able to reproduce the same
    /// outcomes: that is exactly what the replay test asserts.
    pub async fn flush_all(&self) -> Result<(), BusError> {
        let mut conn = self.conn.clone();
        redis::cmd("FLUSHALL").query_async::<()>(&mut conn).await?;
        Ok(())
    }

    /// `XGROUP CREATE <stream> <group> 0 MKSTREAM`, tolerating the group already existing.
    ///
    /// `BUSYGROUP` is the one error that means "somebody else created it first" — the normal case
    /// when several replicas boot together — and is a success here. Every other error, including a
    /// group created at a different id, is returned.
    pub async fn ensure_group(&self, stream: &str, group: &str) -> Result<(), BusError> {
        let mut conn = self.conn.clone();
        let created: redis::RedisResult<()> = redis::cmd("XGROUP")
            .arg("CREATE")
            .arg(stream)
            .arg(group)
            .arg("0")
            .arg("MKSTREAM")
            .query_async(&mut conn)
            .await;
        match created {
            Ok(()) => Ok(()),
            Err(error) if error.code() == Some("BUSYGROUP") => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    /// `XREADGROUP` up to `count` **new** entries of `stream` as `consumer` in `group`.
    ///
    /// `block_ms: None` returns immediately (possibly empty); `Some(ms)` blocks up to `ms` for an
    /// entry — `Some(0)` blocks until one arrives, which is why a blocking caller owns its `Bus`.
    /// A read with `>` moves the group's shared cursor, so two consumers of one group split the
    /// stream instead of copying it; the entries this returns are **pending** until
    /// [`ack`](Self::ack) or [`autoclaim`](Self::autoclaim).
    ///
    /// An entry without a parsable envelope is returned in [`Batch::poison`], never skipped and
    /// never allowed to abort the batch: the caller dead-letters its raw payload and acks it.
    pub async fn read_group(
        &self,
        stream: &str,
        group: &str,
        consumer: &str,
        count: usize,
        block_ms: Option<usize>,
    ) -> Result<Batch, BusError> {
        let mut conn = self.conn.clone();
        let mut command = redis::cmd("XREADGROUP");
        // ⛔ The argument order is Redis's: COUNT and BLOCK precede STREAMS, never follow it.
        command
            .arg("GROUP")
            .arg(group)
            .arg(consumer)
            .arg("COUNT")
            .arg(count);
        if let Some(ms) = block_ms {
            command.arg("BLOCK").arg(ms);
        }
        command.arg("STREAMS").arg(stream).arg(">");
        let reply: Option<StreamReadReply> = command.query_async(&mut conn).await?;
        let mut batch = Batch::default();
        for key in reply.map(|reply| reply.keys).unwrap_or_default() {
            for entry in key.ids {
                match decode(stream, &entry) {
                    Ok(delivery) => batch.entries.push(delivery),
                    Err(poison) => batch.poison.push(poison),
                }
            }
        }
        Ok(batch)
    }

    /// `XACK` one entry: the handler's transaction has committed, so it must never be redelivered.
    pub async fn ack(&self, stream: &str, group: &str, id: &str) -> Result<(), BusError> {
        let mut conn = self.conn.clone();
        // The reply is the number of entries actually removed from the PEL (0 if it was already
        // acked); both are success, because the post-condition is "not pending".
        let _acked: i64 = redis::cmd("XACK")
            .arg(stream)
            .arg(group)
            .arg(id)
            .query_async(&mut conn)
            .await?;
        Ok(())
    }

    /// `XAUTOCLAIM` the entries `consumer` may take over from a dead peer in `group`.
    ///
    /// `min_idle_ms` is the claim's only safety valve: an entry that has been pending at least
    /// that long belongs to a consumer that is not making progress, and `0` therefore claims
    /// everything pending (right for tests and a fencing-free first pass, wrong for a live handler
    /// that shares a stream with a slow-but-alive peer). The claim is a delivery — it increments
    /// the entry's delivery counter, which is what [`deliveries`](Self::deliveries) reads.
    pub async fn autoclaim(
        &self,
        stream: &str,
        group: &str,
        consumer: &str,
        min_idle_ms: u64,
        count: usize,
    ) -> Result<Batch, BusError> {
        let mut conn = self.conn.clone();
        let reply: StreamAutoClaimReply = redis::cmd("XAUTOCLAIM")
            .arg(stream)
            .arg(group)
            .arg(consumer)
            .arg(min_idle_ms)
            .arg("0-0")
            .arg("COUNT")
            .arg(count)
            .query_async(&mut conn)
            .await?;
        let mut batch = Batch {
            entries: Vec::with_capacity(reply.claimed.len()),
            poison: Vec::new(),
        };
        for entry in &reply.claimed {
            match decode(stream, entry) {
                Ok(delivery) => batch.entries.push(delivery),
                Err(poison) => batch.poison.push(poison),
            }
        }
        Ok(batch)
    }

    /// How many times `group` has delivered entry `id`, from `XPENDING`'s extended form; `0` when
    /// the entry is not pending (never delivered, or already acked).
    ///
    /// This is the counter a consumer compares with [`MAX_DELIVERIES`](crate::MAX_DELIVERIES).
    pub async fn deliveries(&self, stream: &str, group: &str, id: &str) -> Result<u64, BusError> {
        let mut conn = self.conn.clone();
        let pending: StreamPendingCountReply = redis::cmd("XPENDING")
            .arg(stream)
            .arg(group)
            .arg(id)
            .arg(id)
            .arg(1)
            .query_async(&mut conn)
            .await?;
        Ok(pending.ids.first().map_or(0, |entry| {
            u64::try_from(entry.times_delivered).unwrap_or(u64::MAX)
        }))
    }

    /// The delivery counts of several pending entries in as few round trips as possible: an
    /// `XPENDING` page starting at the *smallest wanted id*, then a per-id
    /// [`deliveries`](Self::deliveries) only for the ids the scan did not find.
    ///
    /// `XPENDING` stays the authority — there is no separate counter key, so a lost page costs a
    /// query, never a wrong answer. The scan deliberately does **not** start at `-`: the wanted ids
    /// are the batch just read, so they are the newest pending entries, and starting at the oldest
    /// pending id would walk the whole older PEL before reaching them. Starting at the smallest
    /// wanted id makes the call count a function of the batch, never of the PEL. At most
    /// [`PENDING_PAGES_MAX`] ranged pages are walked; anything still missing is a claimed batch's
    /// gap (or an id that is not pending), resolved per id — again bounded by the batch size.
    ///
    /// An id that is not pending (never delivered, or acked) resolves to `0`, which is what the
    /// per-id form would answer.
    pub async fn deliveries_for(
        &self,
        stream: &str,
        group: &str,
        ids: &[String],
    ) -> Result<BTreeMap<String, u64>, BusError> {
        Ok(self
            .deliveries_for_counted(stream, group, ids, PENDING_PAGE)
            .await?
            .0)
    }

    /// [`deliveries_for`](Self::deliveries_for), returning the number of `XPENDING` commands the
    /// answer cost as its second element.
    ///
    /// The page size is a parameter so a test can shrink it without building a thousand-entry PEL;
    /// production always passes [`PENDING_PAGE`]. Exposed because the bounded call count is part of
    /// P2's promise and has to be asserted against a real Redis, not inferred.
    #[doc(hidden)]
    pub async fn deliveries_for_counted(
        &self,
        stream: &str,
        group: &str,
        ids: &[String],
        page: usize,
    ) -> Result<(BTreeMap<String, u64>, usize), BusError> {
        let wanted: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
        let mut found: BTreeMap<String, u64> = BTreeMap::new();
        if wanted.is_empty() {
            return Ok((found, 0));
        }
        let page = page.max(1);
        // The batch ids are the entries just read. Stream ids sort as strings within one
        // millisecond, so the lexicographic smallest wanted id is a safe place to begin the range;
        // a numerically smaller one excluded by that ordering is caught by the per-id fallback.
        let mut cursor = wanted.iter().next().copied().unwrap_or("-").to_owned();
        let mut calls = 0usize;
        let mut conn = self.conn.clone();
        loop {
            calls += 1;
            let pending: StreamPendingCountReply = redis::cmd("XPENDING")
                .arg(stream)
                .arg(group)
                .arg(&cursor)
                .arg("+")
                .arg(page)
                .query_async(&mut conn)
                .await?;
            let page_len = pending.ids.len();
            let mut last: Option<String> = None;
            for entry in pending.ids {
                if wanted.contains(entry.id.as_str()) {
                    found.insert(
                        entry.id.clone(),
                        u64::try_from(entry.times_delivered).unwrap_or(u64::MAX),
                    );
                }
                last = Some(entry.id);
            }
            // A short page is the end of the PEL; all the wanted entries are found; the page cap
            // is reached; or the last id is unusable and the next page would repeat this one.
            if page_len < page || found.len() == wanted.len() || calls >= PENDING_PAGES_MAX {
                break;
            }
            let Some(next) = last.map(|id| next_after(&id)) else {
                break;
            };
            if next == cursor {
                break;
            }
            cursor = next;
        }
        // A miss is a miss from this scan, not from Redis: ask per id so a gap in the PEL still
        // answers truthfully. The count is bounded by `ids`, not by how many entries are pending.
        for id in ids {
            if !found.contains_key(id) {
                calls += 1;
                found.insert(id.clone(), self.deliveries(stream, group, id).await?);
            }
        }
        Ok((found, calls))
    }

    /// `XACK <stream> <group> <id>…` in ONE command; returns how many entries left the PEL.
    ///
    /// The batch form of [`ack`](Self::ack): the caller executes a whole read's worth of entries
    /// and then removes the handled ones together. The return is the number of ids actually
    /// removed (an entry already acked contributes 0), so a caller can log a partial ack without a
    /// second `XPENDING`.
    pub async fn ack_many(
        &self,
        stream: &str,
        group: &str,
        ids: &[String],
    ) -> Result<u64, BusError> {
        if ids.is_empty() {
            return Ok(0);
        }
        let mut conn = self.conn.clone();
        let mut command = redis::cmd("XACK");
        command.arg(stream).arg(group);
        for id in ids {
            command.arg(id);
        }
        let acked: i64 = command.query_async(&mut conn).await?;
        Ok(u64::try_from(acked).unwrap_or(0))
    }

    /// `XADD bus:dead` with `{reason, envelope}`; returns the dead letter's entry id.
    ///
    /// The original envelope is stored whole, not summarised: a replay is then a re-publish of the
    /// same document, and an operator can see the payload that poisoned the handler. Acking the
    /// **source** entry is the caller's next act — this method does not know which stream it came
    /// from (or whether it was a claim), and a dead letter that leaves the source pending is
    /// redelivered forever.
    pub async fn dead_letter(&self, envelope: &Envelope, reason: &str) -> Result<String, BusError> {
        let json = serde_json::to_string(envelope).map_err(|source| BusError::Serialise {
            stream: DEAD_STREAM.to_owned(),
            source,
        })?;
        let mut conn = self.conn.clone();
        let id: String = redis::cmd("XADD")
            .arg(DEAD_STREAM)
            .arg("*")
            .arg("reason")
            .arg(reason)
            .arg("envelope")
            .arg(json)
            .query_async(&mut conn)
            .await?;
        Ok(id)
    }

    /// `XADD bus:dead MAXLEN ~10000` with `{reason, source_stream, entry_id, raw}`; returns the
    /// dead letter's entry id.
    ///
    /// This is the poison path: there is no [`Envelope`] to store, so the evidence is the raw
    /// `envelope` field exactly as it arrived, beside where it came from. The caller writes this
    /// **before** acking the source entry, so a failed write leaves the entry pending instead of
    /// destroying its evidence. The stream is trimmed so a flood of poison entries is bounded.
    pub async fn dead_letter_raw(
        &self,
        stream: &str,
        entry_id: &str,
        raw: &str,
        reason: &str,
    ) -> Result<String, BusError> {
        let mut conn = self.conn.clone();
        let id: String = redis::cmd("XADD")
            .arg(DEAD_STREAM)
            .arg("MAXLEN")
            .arg("~")
            .arg(10_000)
            .arg("*")
            .arg("reason")
            .arg(reason)
            .arg("source_stream")
            .arg(stream)
            .arg("entry_id")
            .arg(entry_id)
            .arg("raw")
            .arg(raw)
            .query_async(&mut conn)
            .await?;
        Ok(id)
    }

    /// [`dead_letter`](Self::dead_letter) guarded by a short-lived `(source_stream, entry_id)`
    /// marker, so a redelivery after a partly-written batch does not write the same dead letter
    /// twice. `Ok(None)` means the guard found the entry already dead-lettered.
    ///
    /// The sequence is `GET marker` → `XADD` → `SET marker EX`. Checking **before** the write is
    /// what makes the earlier dead letters of an aborted batch idempotent; the ack still follows
    /// the committed write, so evidence is never traded for a clean PEL. A marker that fails to
    /// stick costs a duplicate on a later redelivery (at-least-once), never the evidence. The
    /// marker expires after [`DEAD_MARKER_TTL_SECS`], bounding retention to one key per
    /// dead-lettered entry per window.
    pub async fn dead_letter_once(
        &self,
        source_stream: &str,
        entry_id: &str,
        envelope: &Envelope,
        reason: &str,
    ) -> Result<Option<String>, BusError> {
        let marker = dead_marker(source_stream, entry_id);
        let mut conn = self.conn.clone();
        let seen: Option<String> = redis::cmd("GET")
            .arg(&marker)
            .query_async(&mut conn)
            .await?;
        if seen.is_some() {
            return Ok(None);
        }
        let id = self.dead_letter(envelope, reason).await?;
        let _: redis::RedisResult<String> = redis::cmd("SET")
            .arg(&marker)
            .arg(&id)
            .arg("EX")
            .arg(DEAD_MARKER_TTL_SECS)
            .query_async(&mut conn)
            .await;
        Ok(Some(id))
    }

    /// [`dead_letter_raw`](Self::dead_letter_raw) guarded by the same marker, for the poison path
    /// whose write also precedes an ack.
    pub async fn dead_letter_raw_once(
        &self,
        stream: &str,
        entry_id: &str,
        raw: &str,
        reason: &str,
    ) -> Result<Option<String>, BusError> {
        let marker = dead_marker(stream, entry_id);
        let mut conn = self.conn.clone();
        let seen: Option<String> = redis::cmd("GET")
            .arg(&marker)
            .query_async(&mut conn)
            .await?;
        if seen.is_some() {
            return Ok(None);
        }
        let id = self.dead_letter_raw(stream, entry_id, raw, reason).await?;
        let _: redis::RedisResult<String> = redis::cmd("SET")
            .arg(&marker)
            .arg(&id)
            .arg("EX")
            .arg(DEAD_MARKER_TTL_SECS)
            .query_async(&mut conn)
            .await;
        Ok(Some(id))
    }

    /// One stream entry's raw fields (`XRANGE <stream> <id> <id>`); empty when the id is not on
    /// the stream.
    ///
    /// No consumer group reads `bus:dead`, so this is how a dead letter is inspected: an envelope
    /// dead letter's fields are `reason` and `envelope`, a poison dead letter's are `reason`,
    /// `source_stream`, `entry_id` and `raw`, and both dead-lettering methods return the id to ask
    /// for. Reading by id rather than by range keeps a busy dead-letter stream from truncating the
    /// entry an operator (or a test) is looking for.
    pub async fn read_entry(
        &self,
        stream: &str,
        id: &str,
    ) -> Result<BTreeMap<String, String>, BusError> {
        let mut conn = self.conn.clone();
        let reply: StreamRangeReply = redis::cmd("XRANGE")
            .arg(stream)
            .arg(id)
            .arg(id)
            .arg("COUNT")
            .arg(1)
            .query_async(&mut conn)
            .await?;
        Ok(reply
            .ids
            .first()
            .map(|entry| {
                entry
                    .map
                    .keys()
                    .filter_map(|key| entry.get::<String>(key).map(|value| (key.clone(), value)))
                    .collect()
            })
            .unwrap_or_default())
    }

    /// Delete every entry of a stream that `erased` names, and return how many went (#4773).
    ///
    /// `erased` reads the entry's `envelope`, or the `raw` text of an entry that was never a valid
    /// envelope. The stream is read in pages up to the entry that was newest at the start, so a
    /// busy stream cannot keep this running.
    pub async fn delete_matching(
        &self,
        stream: &str,
        erased: impl Fn(&str) -> bool + Send,
    ) -> Result<u64, BusError> {
        let mut conn = self.conn.clone();
        let newest: StreamRangeReply = redis::cmd("XREVRANGE")
            .arg(stream)
            .arg("+")
            .arg("-")
            .arg("COUNT")
            .arg(1)
            .query_async(&mut conn)
            .await?;
        let Some(end) = newest.ids.first().map(|entry| entry.id.clone()) else {
            return Ok(0);
        };
        let mut start = "-".to_owned();
        let mut deleted = 0;
        loop {
            let page: StreamRangeReply = redis::cmd("XRANGE")
                .arg(stream)
                .arg(&start)
                .arg(&end)
                .arg("COUNT")
                .arg(PENDING_PAGE)
                .query_async(&mut conn)
                .await?;
            let Some(last) = page.ids.last().map(|entry| entry.id.clone()) else {
                return Ok(deleted);
            };
            let gone: Vec<&str> = page
                .ids
                .iter()
                .filter(|entry| {
                    ["envelope", "raw"]
                        .iter()
                        .filter_map(|field| entry.get::<String>(field))
                        .any(|text| erased(&text))
                })
                .map(|entry| entry.id.as_str())
                .collect();
            if !gone.is_empty() {
                let count: u64 = redis::cmd("XDEL")
                    .arg(stream)
                    .arg(&gone)
                    .query_async(&mut conn)
                    .await?;
                deleted += count;
            }
            if last == end {
                return Ok(deleted);
            }
            start = format!("({last}");
        }
    }
}

/// The idempotency marker key of one source entry's dead letter.
fn dead_marker(source_stream: &str, entry_id: &str) -> String {
    format!("{DEAD_MARKER_PREFIX}{source_stream}:{entry_id}")
}

/// The smallest stream id strictly after `id` (`ms-seq` → `ms-(seq+1)`), for `XPENDING` paging.
///
/// `XPENDING`'s range is inclusive, so the next page must start after the last id it returned. An
/// id that cannot be advanced is returned unchanged, which the caller treats as "stop paginating".
fn next_after(id: &str) -> String {
    match id.split_once('-') {
        Some((ms, seq)) => match seq.parse::<u64>() {
            Ok(seq) => format!("{ms}-{}", seq.saturating_add(1)),
            Err(_) => id.to_owned(),
        },
        None => id.to_owned(),
    }
}

/// One stream entry as `(entry_id, envelope)`, or a [`Poison`] naming which entry is unusable.
///
/// A missing `envelope` field and an unparsable one are both poison, not errors that abort the
/// batch: the reason is carried with the raw bytes so the caller can keep the evidence.
fn decode(stream: &str, entry: &StreamId) -> Result<(String, Envelope), Poison> {
    let entry_id = entry.id.clone();
    let Some(raw) = entry.get::<String>("envelope") else {
        let error = BusError::MissingEnvelope {
            stream: stream.to_owned(),
            entry_id: entry_id.clone(),
        };
        return Err(Poison {
            entry_id,
            raw: None,
            reason: error.to_string(),
        });
    };
    match serde_json::from_str::<Envelope>(&raw) {
        Ok(envelope) => Ok((entry.id.clone(), envelope)),
        Err(source) => {
            let error = BusError::Envelope {
                stream: stream.to_owned(),
                entry_id: entry_id.clone(),
                source,
            };
            Err(Poison {
                entry_id,
                raw: Some(raw),
                reason: error.to_string(),
            })
        }
    }
}
