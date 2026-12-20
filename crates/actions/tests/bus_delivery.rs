//! S13 — the care-bus over a real Redis (CONTRACT §7).
//!
//! The bus is a **nudge**, never the record, so what these tests prove is the transport's contract
//! rather than any run state: an envelope can be delivered twice (at-least-once), a pending entry
//! is reclaimable but only an ack clears it, the delivery ceiling really puts the original envelope
//! and its reason on `bus:dead`, and a large job document survives the trip intact.
//!
//! Each test takes its own tenant, so `stream_for` gives it a stream no sibling test touches.
//! That is enough for isolation but **not** for concurrency: the replay test below deliberately
//! calls `FLUSHALL`, which wipes the whole keyspace — every sibling's stream too. A tenant cannot
//! protect against a global wipe, so the binary is held to one test at a time by the
//! `serial-redis-loss` test group in `.config/nextest.toml`. Do not remove that override: without
//! it, the replay test fails its siblings with `NOGROUP` whenever it overlaps them (measured
//! 2026-11-15, run 43696201698). `support::redis` starts that Redis (or uses `TEST_REDIS_URL` /
//! `REDIS_URL`).

#[path = "support/mod.rs"]
mod support;

use conveyor_bus::{
    DEAD_STREAM, Envelope, GROUP_PROCESS, MAX_DELIVERIES, TOPIC_WORK_REQUESTED, stream_for,
};
use serde_json::{Value, json};
use uuid::Uuid;

/// A `work.requested` envelope as the process runtime would publish it.
fn envelope(tenant: Uuid, job: Option<Value>) -> Envelope {
    Envelope {
        id: Uuid::now_v7(),
        topic: TOPIC_WORK_REQUESTED.to_owned(),
        from: "process".to_owned(),
        correlation_id: Some(Uuid::now_v7()),
        procedure: Some("process.card.build@3".to_owned()),
        tenant_id: tenant,
        job,
        payload: json!({"step": "read", "attempt": 1}),
    }
}

/// A tenant, its group's stream, and the group — the fixture every test starts from.
async fn fixture() -> (conveyor_bus::Bus, Uuid, String) {
    let bus = support::redis::bus().await;
    let tenant = Uuid::now_v7();
    let stream = stream_for(tenant, GROUP_PROCESS);
    bus.ensure_group(&stream, GROUP_PROCESS)
        .await
        .expect("XGROUP CREATE MKSTREAM");
    (bus, tenant, stream)
}

/// `XADD` an arbitrary `envelope` field, bypassing [`conveyor_bus::Bus::publish`]: only a malformed
/// payload can produce the poison entry these tests are about, and the port refuses to serialise
/// one. It drives the same real Redis as the port.
async fn publish_raw(stream: &str, raw: &str) -> String {
    let client = redis::Client::open(support::redis::url().await).expect("a Redis client");
    let mut conn = client
        .get_multiplexed_async_connection()
        .await
        .expect("a Redis connection");
    redis::cmd("XADD")
        .arg(stream)
        .arg("*")
        .arg("envelope")
        .arg(raw)
        .query_async(&mut conn)
        .await
        .expect("XADD a raw entry")
}

/// (1) A consumer group **balances** a stream, it does not de-duplicate it: a second consumer of
/// the same group receives the same entry after claiming it, and both copies carry one envelope id.
#[tokio::test]
async fn two_consumers_of_one_group_carry_the_same_envelope() {
    let (bus, tenant, stream) = fixture().await;
    let sent = envelope(tenant, None);
    let entry = bus.publish(&stream, &sent, None).await.expect("XADD");

    let first = bus
        .read_group(&stream, GROUP_PROCESS, "process-a", 10, None)
        .await
        .expect("XREADGROUP")
        .entries;
    assert_eq!(first.len(), 1, "the group's first read gets the entry");
    assert_eq!(first[0].0, entry);
    assert_eq!(first[0].1.id, sent.id);
    assert_eq!(first[0].1, sent, "the envelope round-trips field for field");

    // The group's cursor is shared: consumer `b` sees nothing *new* …
    let fresh = bus
        .read_group(&stream, GROUP_PROCESS, "process-b", 10, None)
        .await
        .expect("XREADGROUP")
        .entries;
    assert!(
        fresh.is_empty(),
        "a group splits work between consumers; it does not fan out"
    );

    // … but the entry is still pending, so `b` claims it: the same envelope, delivered twice.
    let claimed = bus
        .autoclaim(&stream, GROUP_PROCESS, "process-b", 0, 10)
        .await
        .expect("XAUTOCLAIM")
        .entries;
    assert_eq!(claimed.len(), 1, "an idle pending entry is claimable");
    assert_eq!(claimed[0].0, entry, "the stream entry id is the same one");
    assert_eq!(claimed[0].1.id, sent.id, "and so is the envelope id");
}

/// (2) An unacked entry stays pending, `autoclaim` takes it over, and only `XACK` clears it.
#[tokio::test]
async fn an_unacked_entry_is_reclaimed_and_only_an_ack_clears_it() {
    let (bus, tenant, stream) = fixture().await;
    let sent = envelope(tenant, None);
    let entry = bus.publish(&stream, &sent, None).await.expect("XADD");

    let read = bus
        .read_group(&stream, GROUP_PROCESS, "process-a", 10, None)
        .await
        .expect("XREADGROUP")
        .entries;
    assert_eq!(read.len(), 1);
    assert_eq!(
        bus.deliveries(&stream, GROUP_PROCESS, &entry)
            .await
            .expect("XPENDING"),
        1,
        "the first read is delivery one"
    );

    let claimed = bus
        .autoclaim(&stream, GROUP_PROCESS, "process-b", 0, 10)
        .await
        .expect("XAUTOCLAIM")
        .entries;
    assert_eq!(claimed.len(), 1, "min_idle 0 claims the pending entry");
    assert_eq!(claimed[0].1.id, sent.id);
    assert_eq!(
        bus.deliveries(&stream, GROUP_PROCESS, &entry)
            .await
            .expect("XPENDING"),
        2,
        "a claim is a delivery, which is why a reclaim loop must count them"
    );

    bus.ack(&stream, GROUP_PROCESS, &entry).await.expect("XACK");
    assert_eq!(
        bus.deliveries(&stream, GROUP_PROCESS, &entry)
            .await
            .expect("XPENDING"),
        0,
        "an acked entry leaves the pending list"
    );

    // A blocking read with nothing to deliver returns empty. This also pins BLOCK's argument
    // order: Redis parses COUNT and BLOCK before STREAMS, and a command that put BLOCK after it
    // would be a syntax error, not an empty reply.
    let idle = bus
        .read_group(&stream, GROUP_PROCESS, "process-c", 10, Some(25))
        .await
        .expect("XREADGROUP … BLOCK")
        .entries;
    assert!(idle.is_empty());
}

/// (3) At the delivery ceiling the envelope is dead-lettered with its reason, and the source entry
/// is acked so it is never redelivered.
#[tokio::test]
async fn five_deliveries_dead_letter_the_envelope_and_its_reason() {
    let (bus, tenant, stream) = fixture().await;
    let sent = envelope(tenant, None);
    let entry = bus.publish(&stream, &sent, None).await.expect("XADD");

    let first = bus
        .read_group(&stream, GROUP_PROCESS, "process-a", 10, None)
        .await
        .expect("XREADGROUP")
        .entries;
    assert_eq!(first.len(), 1);
    // The first delivery came from the read; each reclaim is one more.
    for _ in 1..MAX_DELIVERIES {
        let claimed = bus
            .autoclaim(&stream, GROUP_PROCESS, "process-a", 0, 10)
            .await
            .expect("XAUTOCLAIM")
            .entries;
        assert_eq!(claimed.len(), 1);
    }
    assert_eq!(
        bus.deliveries(&stream, GROUP_PROCESS, &entry)
            .await
            .expect("XPENDING"),
        MAX_DELIVERIES,
        "the ceiling is reached, not silently exceeded"
    );

    let reason = format!("gave up after {MAX_DELIVERIES} deliveries");
    let dead_id = bus
        .dead_letter(&sent, &reason)
        .await
        .expect("XADD bus:dead");
    bus.ack(&stream, GROUP_PROCESS, &entry)
        .await
        .expect("XACK after dead-lettering");
    assert_eq!(
        bus.deliveries(&stream, GROUP_PROCESS, &entry)
            .await
            .expect("XPENDING"),
        0,
        "the source entry is acked, so it is never redelivered"
    );

    // No group reads bus:dead, so the dead letter is inspected as raw fields — by the id the
    // dead-lettering returned, which keeps this exact even with sibling tests on the same Redis.
    let fields = bus
        .read_entry(DEAD_STREAM, &dead_id)
        .await
        .expect("XRANGE bus:dead");
    assert_eq!(
        fields.get("reason").map(String::as_str),
        Some(reason.as_str()),
        "the reason is stored beside the envelope"
    );
    let original: Envelope = serde_json::from_str(
        fields
            .get("envelope")
            .expect("bus:dead stores the original envelope"),
    )
    .expect("the original envelope parses");
    assert_eq!(
        original, sent,
        "bus:dead holds the original envelope, not a summary of it"
    );
}

/// (4) A large job document survives the trip byte for byte.
#[tokio::test]
async fn a_large_job_round_trips_intact() {
    let (bus, tenant, stream) = fixture().await;
    let rows: Vec<Value> = (0..4_096)
        .map(|index| {
            json!({
                "index": index,
                "ref": format!("artifact-{index:04}"),
                "ok": index % 3 == 0,
            })
        })
        .collect();
    let job = json!({
        "kind": "card.build",
        "instructions": "x".repeat(256 * 1024),
        "rows": rows,
    });
    let sent = envelope(tenant, Some(job));

    // Prove the instrument: a small envelope would pass the equality below just as well.
    let size = serde_json::to_vec(&sent).expect("serialise").len();
    assert!(
        size > 256 * 1024,
        "the payload is genuinely large: {size} bytes"
    );

    let entry = bus.publish(&stream, &sent, None).await.expect("XADD");
    let read = bus
        .read_group(&stream, GROUP_PROCESS, "process-a", 10, None)
        .await
        .expect("XREADGROUP")
        .entries;
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].0, entry);
    assert_eq!(read[0].1, sent, "the job document round-trips unchanged");
}

/// The spec's bus property, end to end: **a Redis loss re-delivers without a double outcome.**
///
/// Postgres is the record: the `event` row is the publish source and `run_step` is the outcome.
/// This test relays a real `run_step.requested`, consumes it, executes the step (what the worker
/// does), wipes Redis, and replays — the run state is unchanged, the step's effect happened once,
/// and the relay re-publishes nothing it already carried. A second execution of the same attempt
/// is the loser of the executor's claim, not a second effect.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_flushall_replays_from_postgres_without_a_double_outcome() {
    use conveyor_store::begin_scoped;

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    // This test's own Redis: `flush_all` is server-wide, and on the shared one it deleted every
    // sibling test's consumer groups mid-run (measured 2026-11-15, `NOGROUP` in
    // `a_large_job_round_trips_intact`, in CI as well as locally).
    let redis_url = support::redis::private_url().await;
    let running =
        support::Running::start_with_config(support::config_with_redis(&pg, &redis_url)).await;
    let bus = conveyor_bus::Bus::connect(&redis_url)
        .await
        .expect("connect to this test's Redis");
    bus.flush_all().await.expect("flush this test's Redis");

    // A project, a card, and a two-step process run: starting it writes the first
    // `run_step.requested` event and its `process.step` job.
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": format!("Bus replay {}", Uuid::now_v7().simple()),
                   "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project = created["output"]
        .get("id")
        .or(created.get("id"))
        .and_then(Value::as_str);
    let project = project.unwrap_or_else(|| panic!("no project id in {created}"));
    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board = view["output"]["boards"][0]["id"]
        .as_str()
        .or(view["boards"][0]["id"].as_str())
        .unwrap_or_else(|| panic!("no board in {view}"))
        .to_owned();
    let (status, board_view) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board_view}");
    let body = board_view.get("output").unwrap_or(&board_view);
    let lane = body["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .expect("an active lane");
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({"board_id": board, "list_id": lane["list"]["id"],
                   "name": "Replay", "card_type_code": "feature"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    let card_id = card["output"]["id"]
        .as_str()
        .or(card["id"].as_str())
        .expect("a card id")
        .to_owned();

    let sop = support::publish_sop(&running, "bus-replay-sop").await;
    let (status, process) = running
        .invoke(
            "processes.create",
            "dev:alice",
            json!({"key": "bus-replay", "title": "Bus replay", "steps": [
                {"action": "cards.get", "procedure_id": sop, "input_template": {"id": "{{card.id}}"}},
                {"action": "cards.get", "procedure_id": sop, "input_template": {"id": "{{card.id}}"}}
            ]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{process}");
    let process_id = process["output"]["id"]
        .as_str()
        .or(process["id"].as_str())
        .expect("a process id");
    let (status, published) = running
        .invoke(
            "processes.publish",
            "dev:alice",
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    let (status, started) = running
        .invoke(
            "process_runs.start",
            "dev:alice",
            json!({"card_id": card_id, "process_key": "bus-replay"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{started}");
    let run = started["output"]["id"]
        .as_str()
        .or(started["id"].as_str())
        .expect("a run id");
    let run_id = Uuid::parse_str(run).expect("run id");

    // ── relay one page: publish the unpublished events, record the cursor ─────────────────
    let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
    // Only the run-step nudge is relayed here. The setup above also wrote project/board/card/
    // process events that no relay has carried yet (this harness starts the app, not the
    // worker), so the unfiltered page is not deterministic: the property under test is about
    // the step's nudge, and it must be the one this page carries.
    let events: Vec<_> = conveyor_store::bus::unpublished_tx(&mut tx, seeded.tenant, 100)
        .await
        .expect("the outbox page")
        .into_iter()
        .filter(|event| event.event_type == conveyor_store::process::RUN_STEP_REQUESTED)
        .collect();
    assert_eq!(
        events.len(),
        1,
        "the start wrote exactly one run_step.requested"
    );
    let stream = stream_for(seeded.tenant_id, GROUP_PROCESS);
    for event in &events {
        let envelope = Envelope {
            id: event.id,
            topic: event.event_type.clone(),
            from: "process".to_owned(),
            correlation_id: None,
            procedure: None,
            tenant_id: seeded.tenant_id,
            job: Some(event.payload.clone()),
            payload: event.payload.clone(),
        };
        let entry = bus.publish(&stream, &envelope, None).await.expect("XADD");
        conveyor_store::bus::mark_published_tx(&mut tx, seeded.tenant, event.id, &entry)
            .await
            .expect("mark published");
    }
    tx.commit().await.expect("commit the relay page");
    bus.ensure_group(&stream, GROUP_PROCESS)
        .await
        .expect("XGROUP CREATE");

    // ── consume and execute, as the worker does ─────────────────────────────────────────
    let delivered = bus
        .read_group(&stream, GROUP_PROCESS, "replay-a", 10, None)
        .await
        .expect("XREADGROUP")
        .entries;
    assert_eq!(delivered.len(), 1, "one nudge for the first step");
    assert_eq!(
        delivered[0]
            .1
            .job
            .as_ref()
            .and_then(|job| job["position"].as_i64()),
        Some(1)
    );
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_id,
        1,
        1,
    )
    .await
    .expect("the consumer executes the step");
    bus.ack(&stream, GROUP_PROCESS, &delivered[0].0)
        .await
        .expect("XACK");

    // ── the Redis loss ───────────────────────────────────────────────────────────────────
    bus.flush_all().await.expect("FLUSHALL");
    let (status, _) = running
        .invoke(
            "runs.get",
            "dev:alice",
            json!({"id": run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the run is still readable with Redis gone");

    // ── replay: nothing is owed, and a re-execution is a replay, never a second effect ───
    let relayed: Vec<Uuid> = events.iter().map(|event| event.id).collect();
    let still_owed: (i64,) = sqlx::query_as(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND id = ANY($2) AND published_at IS NULL",
    )
    .bind(seeded.tenant_id)
    .bind(&relayed)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the relayed rows' cursor");
    assert_eq!(
        still_owed.0, 0,
        "every carried event keeps its cursor; the relay re-sends nothing it already published"
    );
    let (successes,): (i64,) = sqlx::query_as(
        "SELECT count(*) FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND status = 'succeeded'",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the step trace");
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_id,
        1,
        1,
    )
    .await
    .expect("the replay is a no-op");
    let (successes_after,): (i64,) = sqlx::query_as(
        "SELECT count(*) FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND status = 'succeeded'",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the step trace after the replay");
    assert_eq!(
        successes_after, successes,
        "a re-delivered step is the executor's replay, not a second effect"
    );
}

/// (5) A poison entry keeps its evidence: an entry whose `envelope` is not JSON is reported with
/// its raw field, dead-lettered as `{reason, source_stream, entry_id, raw}`, and acked only after
/// the dead letter exists.
// @verify=BUS-DL.1
#[tokio::test]
async fn an_undecodable_entry_is_dead_lettered_with_raw_payload() {
    let (bus, _tenant, stream) = fixture().await;
    let poison_raw = "{\"id\": \"not-json\"";
    let entry = publish_raw(&stream, poison_raw).await;

    let batch = bus
        .read_group(&stream, GROUP_PROCESS, "process-a", 10, None)
        .await
        .expect("XREADGROUP");
    assert!(
        batch.entries.is_empty(),
        "the batch holds no decodable entry"
    );
    assert_eq!(
        batch.poison.len(),
        1,
        "the poison entry is reported, not skipped silently"
    );
    let poison = &batch.poison[0];
    assert_eq!(poison.entry_id, entry, "the entry id is kept");
    assert_eq!(
        poison.raw.as_deref(),
        Some(poison_raw),
        "the raw field is kept byte for byte"
    );
    assert!(
        !poison.reason.is_empty(),
        "the reason names the decode failure"
    );

    // The worker's order: the dead letter first, the ack second.
    assert_eq!(
        bus.deliveries(&stream, GROUP_PROCESS, &entry)
            .await
            .expect("XPENDING"),
        1,
        "the entry is still pending before its evidence is written"
    );
    let dead_id = bus
        .dead_letter_raw(
            &stream,
            &poison.entry_id,
            poison.raw.as_deref().unwrap_or_default(),
            &poison.reason,
        )
        .await
        .expect("XADD bus:dead");
    bus.ack(&stream, GROUP_PROCESS, &entry)
        .await
        .expect("XACK after dead-lettering");

    let fields = bus
        .read_entry(DEAD_STREAM, &dead_id)
        .await
        .expect("XRANGE bus:dead");
    assert_eq!(
        fields.get("reason").map(String::as_str),
        Some(poison.reason.as_str()),
        "bus:dead carries the reason"
    );
    assert_eq!(
        fields.get("source_stream").map(String::as_str),
        Some(stream.as_str()),
        "bus:dead names the stream it came from"
    );
    assert_eq!(
        fields.get("entry_id").map(String::as_str),
        Some(entry.as_str()),
        "bus:dead names the source entry"
    );
    assert_eq!(
        fields.get("raw").map(String::as_str),
        Some(poison_raw),
        "bus:dead keeps the exact bytes that poisoned the handler"
    );
    assert_eq!(
        bus.deliveries(&stream, GROUP_PROCESS, &entry)
            .await
            .expect("XPENDING"),
        0,
        "the source entry is acked after its evidence is durable"
    );
}

/// (6) One poison entry does not hide the batch: both the read and the claim return the decodable
/// entries beside the poison, so the consumer can still deliver the rest of the batch.
#[tokio::test]
async fn a_poison_entry_does_not_hide_the_batch() {
    let (bus, tenant, stream) = fixture().await;
    let first = envelope(tenant, None);
    let second = envelope(tenant, None);
    let first_entry = bus
        .publish(&stream, &first, None)
        .await
        .expect("XADD first");
    let poison_entry = publish_raw(&stream, "this is not an envelope").await;
    let second_entry = bus
        .publish(&stream, &second, None)
        .await
        .expect("XADD second");

    let batch = bus
        .read_group(&stream, GROUP_PROCESS, "process-a", 10, None)
        .await
        .expect("XREADGROUP");
    assert_eq!(
        batch.poison.len(),
        1,
        "the poison entry is set aside, not fatal to the read"
    );
    assert_eq!(
        batch
            .entries
            .iter()
            .map(|(entry, _)| entry.as_str())
            .collect::<Vec<_>>(),
        [first_entry.as_str(), second_entry.as_str()],
        "both decodable entries survive the read, in stream order"
    );
    assert_eq!(batch.entries[0].1.id, first.id);
    assert_eq!(batch.entries[1].1.id, second.id);
    assert_eq!(batch.poison[0].entry_id, poison_entry);

    // The claim path separates them the same way: the three entries are still pending, so an
    // idle claim returns the same two plus the poison rather than failing on it.
    let claimed = bus
        .autoclaim(&stream, GROUP_PROCESS, "process-b", 0, 10)
        .await
        .expect("XAUTOCLAIM");
    assert_eq!(
        claimed.entries.len(),
        2,
        "the claim still yields both entries"
    );
    assert_eq!(claimed.poison.len(), 1, "and never aborts on the poison");

    // Leave the stream clean: evidence first, then the acks.
    let poison = &claimed.poison[0];
    bus.dead_letter_raw(
        &stream,
        &poison.entry_id,
        poison.raw.as_deref().unwrap_or_default(),
        &poison.reason,
    )
    .await
    .expect("XADD bus:dead");
    bus.ack(&stream, GROUP_PROCESS, &poison_entry)
        .await
        .expect("XACK the poison");
    bus.ack(&stream, GROUP_PROCESS, &first_entry)
        .await
        .expect("XACK the first");
    bus.ack(&stream, GROUP_PROCESS, &second_entry)
        .await
        .expect("XACK the second");
}

/// (7) P2 — a whole batch's delivery counts come back from one paginated `XPENDING`: every
/// pending entry answers its count, and an id that is not pending answers `0`.
#[tokio::test]
async fn a_batch_reads_delivery_counts_in_one_pass() {
    let (bus, tenant, stream) = fixture().await;
    let mut entries = Vec::new();
    for _ in 0..10 {
        entries.push(
            bus.publish(&stream, &envelope(tenant, None), None)
                .await
                .expect("XADD"),
        );
    }

    let batch = bus
        .read_group(&stream, GROUP_PROCESS, "process-a", 10, None)
        .await
        .expect("XREADGROUP");
    assert_eq!(batch.entries.len(), 10, "the batch is the ten entries");
    let ids: Vec<String> = batch
        .entries
        .iter()
        .map(|(entry, _)| entry.clone())
        .collect();

    let counts = bus
        .deliveries_for(&stream, GROUP_PROCESS, &ids)
        .await
        .expect("XPENDING pages");
    assert_eq!(counts.len(), 10, "every entry in the batch is counted");
    for entry in &ids {
        assert_eq!(
            counts.get(entry).copied(),
            Some(1),
            "entry {entry} has the count of the read that produced the batch"
        );
    }

    // A re-delivery is a new count, and the batch read follows it: `XPENDING` is the authority,
    // not a counter key this code would have to keep in step.
    let claimed = bus
        .autoclaim(&stream, GROUP_PROCESS, "process-b", 0, 10)
        .await
        .expect("XAUTOCLAIM");
    assert_eq!(claimed.entries.len(), 10);
    let counts = bus
        .deliveries_for(&stream, GROUP_PROCESS, &ids)
        .await
        .expect("XPENDING pages");
    assert!(
        counts.values().all(|count| *count == 2),
        "the claim increments every count: {counts:?}"
    );

    // A miss resolves to `0`, not a missing key: one acked id, and one never read.
    bus.ack(&stream, GROUP_PROCESS, &ids[0])
        .await
        .expect("XACK");
    let never_read = bus
        .publish(&stream, &envelope(tenant, None), None)
        .await
        .expect("XADD");
    let asked = vec![ids[0].clone(), never_read.clone(), ids[1].clone()];
    let counts = bus
        .deliveries_for(&stream, GROUP_PROCESS, &asked)
        .await
        .expect("XPENDING pages");
    assert_eq!(
        counts.get(&ids[0]).copied(),
        Some(0),
        "an acked entry is not pending"
    );
    assert_eq!(
        counts.get(&never_read).copied(),
        Some(0),
        "an entry no consumer ever read is not pending"
    );
    assert_eq!(
        counts.get(&ids[1]).copied(),
        Some(2),
        "a still-pending entry keeps its true count"
    );

    // Leave the PEL clean.
    bus.ack_many(&stream, GROUP_PROCESS, &ids[1..])
        .await
        .expect("the rest are acked in one XACK");
}

/// (8) P2 — the handled entries of a batch leave the PEL in ONE variadic `XACK`; the retryable
/// ones stay pending, which is the retry the PEL owes them.
// @verify=BUS-BATCH.1
#[tokio::test]
async fn a_batch_acks_every_handled_entry_at_once() {
    let (bus, tenant, stream) = fixture().await;
    let mut entries = Vec::new();
    for _ in 0..10 {
        entries.push(
            bus.publish(&stream, &envelope(tenant, None), None)
                .await
                .expect("XADD"),
        );
    }
    let batch = bus
        .read_group(&stream, GROUP_PROCESS, "process-a", 10, None)
        .await
        .expect("XREADGROUP");
    assert_eq!(batch.entries.len(), 10);
    let ids: Vec<String> = batch
        .entries
        .iter()
        .map(|(entry, _)| entry.clone())
        .collect();

    // Eight entries execute; two fail retryably and must stay pending.
    let handled = ids[..8].to_vec();
    let retryable = ids[8..].to_vec();
    let removed = bus
        .ack_many(&stream, GROUP_PROCESS, &handled)
        .await
        .expect("one variadic XACK");
    assert_eq!(
        removed, 8,
        "one XACK removes exactly the handled entries of the batch"
    );

    let counts = bus
        .deliveries_for(&stream, GROUP_PROCESS, &ids)
        .await
        .expect("XPENDING pages");
    for entry in &handled {
        assert_eq!(
            counts.get(entry).copied(),
            Some(0),
            "a handled entry leaves the PEL"
        );
    }
    for entry in &retryable {
        assert_eq!(
            counts.get(entry).copied(),
            Some(1),
            "a retryable entry stays pending"
        );
    }

    // Re-acking the same ids removes nothing, and the retryable entries are still claimable.
    assert_eq!(
        bus.ack_many(&stream, GROUP_PROCESS, &handled)
            .await
            .expect("repeat XACK"),
        0,
        "an already-acked id contributes nothing"
    );
    let claimed = bus
        .autoclaim(&stream, GROUP_PROCESS, "process-b", 0, 10)
        .await
        .expect("XAUTOCLAIM");
    assert_eq!(
        claimed
            .entries
            .iter()
            .map(|(entry, _)| entry.clone())
            .collect::<Vec<_>>(),
        retryable,
        "only the retryable entries are left to claim"
    );
}

/// (9) P2 — the ceiling is decided from the batch's pre-read count and **before** execution: an
/// entry at `MAX_DELIVERIES` is dead-lettered, never run, while the rest of the batch is handled.
#[tokio::test]
async fn the_ceiling_still_dead_letters_in_a_batch() {
    let (bus, tenant, stream) = fixture().await;
    let doomed = envelope(tenant, None);
    let doomed_entry = bus
        .publish(&stream, &doomed, None)
        .await
        .expect("XADD doomed");

    // The first read is delivery 1; each idle claim is one more, up to the ceiling.
    let read = bus
        .read_group(&stream, GROUP_PROCESS, "process-a", 10, None)
        .await
        .expect("XREADGROUP");
    assert_eq!(read.entries.len(), 1);
    for _ in 1..MAX_DELIVERIES {
        let claimed = bus
            .autoclaim(&stream, GROUP_PROCESS, "process-a", 0, 10)
            .await
            .expect("XAUTOCLAIM");
        assert_eq!(claimed.entries.len(), 1);
    }
    assert_eq!(
        bus.deliveries(&stream, GROUP_PROCESS, &doomed_entry)
            .await
            .expect("XPENDING"),
        MAX_DELIVERIES,
        "the doomed entry sits exactly at the ceiling"
    );

    // A healthy entry arrives after it and is read once, so the next claim's batch holds both.
    let healthy = envelope(tenant, None);
    let healthy_entry = bus
        .publish(&stream, &healthy, None)
        .await
        .expect("XADD healthy");
    let read = bus
        .read_group(&stream, GROUP_PROCESS, "process-c", 10, None)
        .await
        .expect("XREADGROUP");
    assert_eq!(read.entries.len(), 1);
    assert_eq!(read.entries[0].0, healthy_entry);

    let batch = bus
        .autoclaim(&stream, GROUP_PROCESS, "process-b", 0, 10)
        .await
        .expect("XAUTOCLAIM");
    let batch_entries: Vec<String> = batch
        .entries
        .iter()
        .map(|(entry, _)| entry.clone())
        .collect();
    assert_eq!(
        batch_entries,
        [doomed_entry.clone(), healthy_entry.clone()],
        "the claimed batch holds the over-ceiling entry beside a healthy one"
    );

    let counts = bus
        .deliveries_for(&stream, GROUP_PROCESS, &batch_entries)
        .await
        .expect("XPENDING pages");
    assert!(
        counts[&doomed_entry] >= MAX_DELIVERIES,
        "the batch read sees the doomed entry at or past its ceiling: {}",
        counts[&doomed_entry]
    );
    assert_eq!(
        counts[&healthy_entry], 2,
        "the healthy entry is well below the ceiling"
    );

    // The consumer's batch rule, decided from the pre-read counts before anything executes. The
    // doomed entry is dead-lettered and never run; the healthy one is handled.
    let reason = format!(
        "delivered {} times without an acknowledgement",
        counts[&doomed_entry]
    );
    let dead_id = bus
        .dead_letter(&doomed, &reason)
        .await
        .expect("XADD bus:dead");
    let ack = vec![doomed_entry.clone(), healthy_entry.clone()];
    assert_eq!(
        bus.ack_many(&stream, GROUP_PROCESS, &ack)
            .await
            .expect("one variadic XACK"),
        2,
        "the dead entry and the handled entry leave the PEL together"
    );

    let fields = bus
        .read_entry(DEAD_STREAM, &dead_id)
        .await
        .expect("XRANGE bus:dead");
    assert_eq!(
        fields.get("reason").map(String::as_str),
        Some(reason.as_str()),
        "bus:dead carries the ceiling reason"
    );
    for entry in &ack {
        assert_eq!(
            bus.deliveries(&stream, GROUP_PROCESS, entry)
                .await
                .expect("XPENDING"),
            0,
            "no entry of the batch is left pending"
        );
    }
}

/// (10) — the delivery-count scan starts at the smallest wanted id, so its cost is a function of
/// the batch, never of the PEL. An older PEL several pages long is not walked to reach the newest
/// batch: validator finding on P2's constant-round-trip claim.
#[tokio::test]
async fn delivery_counts_cost_the_batch_not_the_pel() {
    let (bus, tenant, stream) = fixture().await;
    // An older PEL longer than the page this test scans with.
    let mut older = Vec::new();
    for _ in 0..40 {
        older.push(
            bus.publish(&stream, &envelope(tenant, None), None)
                .await
                .expect("XADD"),
        );
    }
    let old = bus
        .read_group(&stream, GROUP_PROCESS, "process-old", 40, None)
        .await
        .expect("XREADGROUP");
    assert_eq!(old.entries.len(), 40, "the older PEL is forty entries");

    // The wanted batch is newer still, so a scan from `-` would page the whole older PEL first.
    for _ in 0..5 {
        bus.publish(&stream, &envelope(tenant, None), None)
            .await
            .expect("XADD");
    }
    let batch = bus
        .read_group(&stream, GROUP_PROCESS, "process-new", 5, None)
        .await
        .expect("XREADGROUP");
    let ids: Vec<String> = batch
        .entries
        .iter()
        .map(|(entry, _)| entry.clone())
        .collect();
    assert_eq!(ids.len(), 5);

    // Page size 8: the PEL (45) spans six pages, but one page from the smallest wanted id reaches
    // the whole batch. The bound is on `XPENDING` commands, not on the PEL's length.
    let (counts, calls) = bus
        .deliveries_for_counted(&stream, GROUP_PROCESS, &ids, 8)
        .await
        .expect("XPENDING pages");
    assert!(
        calls <= 2,
        "the scan is bounded by the batch, not the PEL: {calls} XPENDING calls"
    );
    assert_eq!(counts.len(), ids.len(), "every wanted entry is answered");
    for id in &ids {
        assert_eq!(
            counts.get(id).copied(),
            Some(1),
            "entry {id} is pending once"
        );
    }
}

/// (11) — a redelivered dead letter is written once: an aborted batch's earlier writes carry a
/// short-lived `(source_stream, entry_id)` marker, so the retry skips them. Covers both the
/// envelope path (`handle_batch`'s `Disposition::Dead`) and the poison path.
#[tokio::test]
async fn a_redelivered_dead_letter_is_written_once() {
    let (bus, tenant, stream) = fixture().await;

    let reason = format!("duplicate-guard-{}", Uuid::now_v7());
    let env = envelope(tenant, None);
    let first = bus
        .dead_letter_once(&stream, "9000-0", &env, &reason)
        .await
        .expect("first dead-letter write");
    assert!(first.is_some(), "the first write lands");
    let again = bus
        .dead_letter_once(&stream, "9000-0", &env, &reason)
        .await
        .expect("redelivered dead-letter write");
    assert!(again.is_none(), "the redelivery is skipped by the marker");
    assert_eq!(
        dead_letters_with("reason", &reason).await,
        1,
        "exactly one dead letter for the entry"
    );

    // The poison path: the raw write also precedes its ack, so it carries the same guard.
    publish_raw(&stream, "not-json").await;
    let batch = bus
        .read_group(&stream, GROUP_PROCESS, "process-a", 10, None)
        .await
        .expect("XREADGROUP");
    let poison = &batch.poison[0];
    let raw = poison.raw.as_deref().unwrap_or_default();
    let first = bus
        .dead_letter_raw_once(&stream, &poison.entry_id, raw, &poison.reason)
        .await
        .expect("first poison dead-letter write");
    assert!(first.is_some(), "the first poison write lands");
    let again = bus
        .dead_letter_raw_once(&stream, &poison.entry_id, raw, &poison.reason)
        .await
        .expect("redelivered poison dead-letter write");
    assert!(again.is_none(), "the redelivered poison is skipped");
    assert_eq!(
        dead_letters_with("entry_id", &poison.entry_id).await,
        1,
        "exactly one dead letter for the poison entry"
    );
}

/// Count the `bus:dead` entries whose `field` equals `value` (unique per test, so siblings writing
/// the shared stream do not pollute the count).
async fn dead_letters_with(field: &str, value: &str) -> usize {
    let client = redis::Client::open(support::redis::url().await).expect("a Redis client");
    let mut conn = client
        .get_multiplexed_async_connection()
        .await
        .expect("a Redis connection");
    let reply: redis::streams::StreamRangeReply = redis::cmd("XRANGE")
        .arg(DEAD_STREAM)
        .arg("-")
        .arg("+")
        .arg("COUNT")
        .arg(10_000)
        .query_async(&mut conn)
        .await
        .expect("XRANGE bus:dead");
    reply
        .ids
        .iter()
        .filter(|entry| entry.get::<String>(field).is_some_and(|seen| seen == value))
        .count()
}
