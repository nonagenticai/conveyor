//! conveyor#1259 P2.2 — the `presence:<tenant>` SSE topic
//! (`docs/design/GEMBA-WALK-PRESENCE.md` §2).
//!
//! One real HTTP subscription to `GET /api/events?topics=presence:<tenant>`, parsed frame by
//! frame: the stream must carry a run's start and its finish, each as the thin pointer
//! `{run_id, status, working}`. `working` follows the driving `run.execute` job's lease, so
//! the pointer and `presence.list` cannot disagree. The subscription opens BEFORE the run
//! exists, so every transition below is delivered live, not replayed.

#[path = "../../actions/tests/support/mod.rs"]
mod support;

use std::collections::{BTreeSet, HashMap};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

// ── the SSE client ─────────────────────────────────────────────────────────────────────

/// One parsed frame: `id` (the `event.seq`), `event` (the type) and the JSON `data`.
#[derive(Debug)]
struct Frame {
    id: Option<i64>,
    event: String,
    data: Value,
}

struct Sse {
    buffer: String,
    response: reqwest::Response,
}

impl Sse {
    async fn open(base: &str, token: &str, topics: &str, last_event_id: Option<i64>) -> Sse {
        let mut request = reqwest::Client::new()
            .get(format!("{base}/api/events?topics={topics}"))
            .header("authorization", format!("Bearer {token}"))
            .header("accept", "text/event-stream");
        if let Some(id) = last_event_id {
            request = request.header("last-event-id", id.to_string());
        }
        let response = request.send().await.expect("open the SSE stream");
        assert_eq!(response.status(), 200, "the stream must open");
        Sse {
            buffer: String::new(),
            response,
        }
    }

    /// The next real frame, or `None` when nothing arrived inside `patience`.
    ///
    /// Comment blocks (axum's keepalive) and `stream.live` are control traffic, not events.
    async fn next(&mut self, patience: Duration) -> Option<Frame> {
        let deadline = Instant::now() + patience;
        loop {
            if let Some(index) = self.buffer.find("\n\n") {
                let block: String = self.buffer.drain(..index + 2).collect();
                if let Some(frame) = parse_block(&block) {
                    if frame.event == "stream.live" {
                        continue;
                    }
                    return Some(frame);
                }
                continue;
            }
            let remaining = deadline.checked_duration_since(Instant::now())?;
            match tokio::time::timeout(remaining, self.response.chunk()).await {
                Ok(Ok(Some(bytes))) => self.buffer.push_str(&String::from_utf8_lossy(&bytes)),
                _ => return None,
            }
        }
    }
}

fn parse_block(block: &str) -> Option<Frame> {
    let mut id = None;
    let mut event = None;
    let mut data = String::new();
    for line in block.lines() {
        let line = line.trim_end_matches('\r');
        if let Some(rest) = line.strip_prefix("id:") {
            id = rest.trim().parse::<i64>().ok();
        } else if let Some(rest) = line.strip_prefix("event:") {
            event = Some(rest.trim().to_owned());
        } else if let Some(rest) = line.strip_prefix("data:") {
            if !data.is_empty() {
                data.push('\n');
            }
            data.push_str(rest.trim());
        }
    }
    event.map(|event| Frame {
        id,
        event,
        data: serde_json::from_str(&data).unwrap_or(Value::Null),
    })
}

// ── fixtures and drivers ───────────────────────────────────────────────────────────────

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn make_board(running: &support::Running, title: &str) -> (String, HashMap<String, String>) {
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": title, "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");
    let (_, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    let board_id = id_of(&output(&view)["boards"][0], "id");
    let (_, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    let mut lanes = HashMap::new();
    for row in output(&board)["lists"].as_array().expect("lists") {
        lanes.insert(
            row["list"]["kind"].as_str().expect("kind").to_owned(),
            id_of(&row["list"], "id"),
        );
    }
    (board_id, lanes)
}

async fn create_card(
    running: &support::Running,
    board_id: &str,
    list_id: &str,
    name: &str,
) -> String {
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_id,
                "list_id": list_id,
                "name": name,
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    id_of(output(&card), "id")
}

async fn create_run(running: &support::Running, card_id: &str) -> String {
    let (status, created) = running
        .invoke(
            "runs.create",
            "dev:alice",
            json!({"card_id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "runs.create: {created}");
    id_of(output(&created), "id")
}

/// Lease the run's driving job exactly as a worker's claim would.
async fn claim_run_job(pg: &support::Pg, tenant: conveyor_domain::TenantId, run_id: &str) {
    let want = format!("run:{run_id}");
    for _ in 0..10 {
        let job = conveyor_store::jobs::claim_with(&pg.runtime, tenant, 60, Some(&["run.execute"]))
            .await
            .expect("claim a run.execute job");
        let Some(job) = job else {
            panic!("no run.execute job to claim for {want}");
        };
        if job.dedupe_key == want {
            return;
        }
    }
    panic!("never claimed {want}");
}

async fn start_run(running: &support::Running, run_id: &str) {
    let (status, started) = running
        .invoke(
            "runs.start",
            "dev:alice",
            json!({"id": run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "runs.start: {started}");
    assert_eq!(output(&started)["status"], "running");
}

async fn finish_run(running: &support::Running, run_id: &str) {
    let (status, finished) = running
        .invoke(
            "runs.finish",
            "dev:alice",
            json!({"id": run_id, "outcome": "succeeded"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "runs.finish: {finished}");
    assert_eq!(output(&finished)["status"], "succeeded");
}

/// Collect frames until `want` have arrived, waiting on the stream rather than sleeping.
async fn collect_at_least(stream: &mut Sse, want: usize) -> Vec<Frame> {
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut frames = Vec::new();
    while frames.len() < want {
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
            break;
        };
        match stream.next(remaining).await {
            Some(frame) => frames.push(frame),
            None => break,
        }
    }
    frames
}

fn seq_of(frame: &Frame) -> i64 {
    frame
        .id
        .unwrap_or_else(|| panic!("every delivered frame carries event.seq as its id: {frame:?}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_presence_stream_carries_a_runs_start_and_finish() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let running = support::Running::start(&pg).await;
    let (board_id, lanes) = make_board(&running, "Presence stream").await;
    let card_id = create_card(&running, &board_id, &lanes["active"], "Presence card").await;

    let topic = format!("presence:{}", seeded.tenant_id);
    // Subscribe BEFORE the run exists: the create, the start and the finish are all live
    // frames, not a replay of rows written before the connection opened.
    let mut stream = Sse::open(&running.base(), "dev:alice", &topic, None).await;

    let run_id = create_run(&running, &card_id).await;
    // The lease is what makes `working` true: without the claim the transition still streams,
    // but as a running run that no worker holds.
    claim_run_job(&pg, seeded.tenant, &run_id).await;
    start_run(&running, &run_id).await;
    finish_run(&running, &run_id).await;

    let frames = collect_at_least(&mut stream, 3).await;
    assert_eq!(
        frames.len(),
        3,
        "the stream must carry create, start and finish: {frames:?}"
    );

    let statuses: Vec<&str> = frames
        .iter()
        .map(|frame| {
            assert_eq!(
                frame.event, "presence.changed",
                "the only frame on this topic is the presence pointer: {frame:?}"
            );
            // CONTRACT §7 nests the event document under `payload`; the pointer is that
            // document, never the SSE envelope.
            frame.data["payload"]["status"]
                .as_str()
                .unwrap_or_else(|| panic!("a pointer names its status: {frame:?}"))
        })
        .collect();
    assert_eq!(statuses, ["queued", "running", "succeeded"], "{frames:?}");

    let working: Vec<bool> = frames
        .iter()
        .map(|frame| {
            frame.data["payload"]["working"]
                .as_bool()
                .unwrap_or_else(|| panic!("a pointer names whether it is working: {frame:?}"))
        })
        .collect();
    assert_eq!(
        working,
        [false, true, false],
        "working follows the run.execute lease: {frames:?}"
    );

    for frame in &frames {
        assert_eq!(
            frame.data["payload"]["run_id"].as_str(),
            Some(run_id.as_str())
        );
        assert_eq!(frame.data["topic"].as_str(), Some(topic.as_str()));
        assert_eq!(
            frame.data["aggregate_id"].as_str(),
            Some(run_id.as_str()),
            "the pointer's aggregate is the run it reports"
        );
        assert_eq!(frame.data["type"].as_str(), Some("presence.changed"));
        assert_eq!(frame.data["seq"].as_i64(), Some(seq_of(frame)));
    }

    let seqs: Vec<i64> = frames.iter().map(seq_of).collect();
    assert!(
        seqs.windows(2).all(|pair| pair[0] < pair[1]),
        "frames arrive in outbox order: {seqs:?}"
    );
    let unique: BTreeSet<i64> = seqs.iter().copied().collect();
    assert_eq!(unique.len(), seqs.len(), "no duplicate delivery: {seqs:?}");

    running.shutdown().await;
}
