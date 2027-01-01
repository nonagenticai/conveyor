//! P3 (#2359): a published envelope is mirrored to `bus:<tenant>:console`, and a broken mirror
//! never fails a publish.
//!
//! A real Redis is used — the same ladder as `crates/actions/tests/support/redis.rs`: a
//! `TEST_REDIS_URL`/`REDIS_URL` the caller already runs wins, otherwise a container is started on
//! an OS-assigned port and removed at teardown. A Redis that cannot be reached **fails** the test:
//! a mirror test that skips proves nothing about the mirror.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use conveyor_bus::{
    Bus, Envelope, GROUP_TOOL, Mirror, TOPIC_WORK_REQUESTED, console_channel, stream_for,
};
use futures_util::StreamExt;
use tokio::sync::OnceCell;
use uuid::Uuid;

const IMAGE: &str = "library/redis:8.10.1-alpine";

static URL: OnceCell<String> = OnceCell::const_new();

async fn url() -> &'static str {
    URL.get_or_init(|| async {
        if let Ok(url) = std::env::var("TEST_REDIS_URL") {
            let url = url.trim().to_owned();
            if !url.is_empty() {
                return url;
            }
        }
        if let Ok(url) = std::env::var("REDIS_URL") {
            let url = url.trim().to_owned();
            if !url.is_empty() {
                return url;
            }
        }
        start_container().await
    })
    .await
}

async fn bus() -> Bus {
    let mut last = None;
    for attempt in 1..=5u32 {
        match Bus::connect(url().await).await {
            Ok(bus) => return bus,
            Err(error) => {
                last = Some(error);
                tokio::time::sleep(Duration::from_millis(200 * u64::from(attempt))).await;
            }
        }
    }
    panic!("connect to the test Redis: {}", last.expect("an attempt"));
}

async fn start_container() -> String {
    let image = match std::env::var("TEST_REDIS_IMAGE") {
        Ok(image) if !image.trim().is_empty() => image.trim().to_owned(),
        _ => IMAGE.to_owned(),
    };
    let name = format!("conveyor-bus-mirror-{}", Uuid::now_v7().simple());
    let output = Command::new("docker")
        .args([
            "run",
            "-d",
            "--rm",
            "--name",
            &name,
            "--tmpfs",
            "/data",
            "-p",
            "127.0.0.1::6379",
            &image,
        ])
        .output()
        .expect(
            "no TEST_REDIS_URL/REDIS_URL and `docker` cannot run: the mirror test fails closed",
        );
    assert!(
        output.status.success(),
        "docker run {image} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let id = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    spawn_watcher(&name);

    let port_output = Command::new("docker")
        .args(["port", &id, "6379/tcp"])
        .output()
        .expect("docker port");
    let mapping = String::from_utf8_lossy(&port_output.stdout).into_owned();
    let port = mapping
        .lines()
        .next()
        .and_then(|line| line.rsplit(':').next())
        .map(str::trim)
        .filter(|port| !port.is_empty())
        .unwrap_or_else(|| panic!("no published port for {id}: {mapping:?}"))
        .to_owned();

    let redis_url = format!("redis://127.0.0.1:{port}/");
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        match Bus::connect(&redis_url).await {
            Ok(_) => return redis_url,
            Err(error) if Instant::now() > deadline => {
                remove(&name);
                panic!("redis never became ready on port {port}: {error}");
            }
            Err(_) => tokio::time::sleep(Duration::from_millis(200)).await,
        }
    }
}

fn remove(container: &str) {
    let _ = Command::new("docker")
        .args(["rm", "-f", "-v", container])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Remove the container when this test process dies, including a panic or a kill.
fn spawn_watcher(container: &str) {
    let pid = std::process::id();
    let script = format!(
        "i=0; while kill -0 {pid} 2>/dev/null && [ $i -lt 21600 ]; do sleep 1; i=$((i+1)); done; \
         docker rm -f -v {container} >/dev/null 2>&1"
    );
    let _ = Command::new("sh")
        .arg("-c")
        .arg(script)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn envelope(tenant: Uuid) -> Envelope {
    Envelope {
        id: Uuid::now_v7(),
        topic: TOPIC_WORK_REQUESTED.to_owned(),
        from: "process".to_owned(),
        correlation_id: Some(Uuid::now_v7()),
        procedure: Some("process.card.build@3".to_owned()),
        tenant_id: tenant,
        job: None,
        payload: serde_json::json!({"step": "read"}),
    }
}

/// BUS-MIRROR.1 (positive half): the envelope a publish accepts reaches a subscriber on its
/// tenant's console channel, byte-for-byte as the wire envelope.
// @verify=BUS-MIRROR.1
#[tokio::test]
async fn a_published_envelope_is_mirrored_to_its_tenant_console() {
    let bus = bus().await;
    let mirror = Mirror::start(&bus);
    let tenant = Uuid::now_v7();
    let channel = console_channel(tenant);

    let client = redis::Client::open(url().await).expect("a Redis client");
    let mut pubsub = client
        .get_async_pubsub()
        .await
        .expect("a pub/sub connection");
    pubsub
        .subscribe(&channel)
        .await
        .expect("subscribe to the console channel");

    let sent = envelope(tenant);
    let stream = stream_for(tenant, GROUP_TOOL);
    let entry_id = bus
        .publish(&stream, &sent, Some(&mirror))
        .await
        .expect("XADD");
    assert!(!entry_id.is_empty());

    let mut messages = pubsub.on_message();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        let message = tokio::time::timeout_at(deadline, messages.next())
            .await
            .expect("the mirror delivers within ten seconds")
            .expect("the subscription stays open");
        assert_eq!(message.get_channel_name(), channel);
        if let Ok(text) = message.get_payload::<String>()
            && let Ok(received) = serde_json::from_str::<Envelope>(&text)
        {
            assert_eq!(received, sent, "the console carries the published envelope");
            break;
        }
    }
}

/// BUS-MIRROR.1 (lossy half): the mirror is dead (its drain task is gone, so every offer fails),
/// and the publish still succeeds — a broken mirror may never fail or block the bus.
#[tokio::test]
async fn a_broken_mirror_never_fails_a_publish() {
    let bus = bus().await;
    let mirror = Mirror::detached();
    let tenant = Uuid::now_v7();
    let stream = stream_for(tenant, GROUP_TOOL);

    for _ in 0..3 {
        let entry_id = bus
            .publish(&stream, &envelope(tenant), Some(&mirror))
            .await
            .expect("a dead console mirror must not fail the XADD");
        assert!(!entry_id.is_empty());
    }

    // The durable half is untouched: the stream still carries what was published.
    bus.ensure_group(&stream, GROUP_TOOL)
        .await
        .expect("XGROUP CREATE");
    let batch = bus
        .read_group(&stream, GROUP_TOOL, "mirror-test", 10, None)
        .await
        .expect("XREADGROUP");
    assert_eq!(batch.entries.len(), 3);
}

/// @verify=LEADERASE.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_the_named_entries_leave_a_stream() {
    let bus = bus().await;
    let stream = format!("erase-test:{}", Uuid::now_v7());
    let client = redis::Client::open(url().await).expect("a client");
    let mut conn = client
        .get_multiplexed_async_connection()
        .await
        .expect("connect");
    // More than one page, with an entry that never was an envelope.
    for number in 0..1200 {
        let text = if number % 400 == 7 {
            "erase me"
        } else {
            "keep me"
        };
        let field = if number == 7 { "raw" } else { "envelope" };
        let _: String = redis::cmd("XADD")
            .arg(&stream)
            .arg("*")
            .arg(field)
            .arg(text)
            .query_async(&mut conn)
            .await
            .expect("add an entry");
    }
    let gone = bus
        .delete_matching(&stream, |text| text.contains("erase"))
        .await
        .expect("delete");
    assert_eq!(gone, 3);
    let left: u64 = redis::cmd("XLEN")
        .arg(&stream)
        .query_async(&mut conn)
        .await
        .expect("count");
    assert_eq!(left, 1197);
    let again = bus
        .delete_matching(&stream, |text| text.contains("erase"))
        .await;
    assert_eq!(again.expect("a second time"), 0);
    let _: u64 = redis::cmd("DEL")
        .arg(&stream)
        .query_async(&mut conn)
        .await
        .expect("remove the stream");
}
