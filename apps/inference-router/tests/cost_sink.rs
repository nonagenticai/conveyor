//! The Redis cost sink's reconnect, lazy-boot, timeout and log-transition contract.

use conveyor_inference_router::metering::{CostEvent, CostSink, CostWriter, RedisCostSink};
use conveyor_inference_router::provider::BoxFuture;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{Mutex as AsyncMutex, MutexGuard as AsyncMutexGuard};
use tracing_subscriber::fmt::MakeWriter;

/// The four tests share one process under plain `cargo test`; serializing them keeps the
/// thread-local tracing subscriber of the log test isolated from the other tests' emits.
static SERIAL: std::sync::OnceLock<AsyncMutex<()>> = std::sync::OnceLock::new();

async fn serial() -> AsyncMutexGuard<'static, ()> {
    SERIAL.get_or_init(|| AsyncMutex::new(())).lock().await
}

fn sample_event() -> CostEvent {
    CostEvent::default()
}

fn connection_lost() -> Result<(), redis::RedisError> {
    Err(redis::RedisError::from((
        redis::ErrorKind::Io,
        "connection lost",
    )))
}

struct ScriptedWriter {
    outcomes: Mutex<Vec<Result<(), redis::RedisError>>>,
    calls: AtomicUsize,
}

impl ScriptedWriter {
    fn new(outcomes: Vec<Result<(), redis::RedisError>>) -> Arc<Self> {
        Arc::new(Self {
            outcomes: Mutex::new(outcomes),
            calls: AtomicUsize::new(0),
        })
    }
}

impl CostWriter for ScriptedWriter {
    fn write<'a>(
        &'a self,
        _stream: &'a str,
        _fields: &'a [(&'static str, String)],
    ) -> BoxFuture<'a, Result<(), redis::RedisError>> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let mut outcomes = self.outcomes.lock().expect("scripted outcomes");
            if outcomes.is_empty() {
                Ok(())
            } else {
                outcomes.remove(0)
            }
        })
    }
}

struct PendingWriter;

impl CostWriter for PendingWriter {
    fn write<'a>(
        &'a self,
        _stream: &'a str,
        _fields: &'a [(&'static str, String)],
    ) -> BoxFuture<'a, Result<(), redis::RedisError>> {
        Box::pin(std::future::pending())
    }
}

/// @verify=rc1.1 — a dropped connection reconnects on the next emit.
#[tokio::test]
async fn reconnects_after_io_error() {
    let _serial = serial().await;
    let writer = ScriptedWriter::new(vec![connection_lost(), Ok(())]);
    let sink = RedisCostSink::with_writer(
        writer.clone(),
        "billing:costs".to_owned(),
        Duration::from_millis(100),
    );
    let event = sample_event();
    assert!(
        !sink.emit(&event).await,
        "the emit that hits the lost connection reports failure"
    );
    assert!(
        sink.emit(&event).await,
        "the next emit after Redis is reachable is delivered"
    );
    assert_eq!(
        writer.calls.load(Ordering::SeqCst),
        2,
        "the sink attempts the write again on the next emit instead of caching the failure"
    );
}

/// @verify=rc1.2 — boot-time Redis outage does not disable metering permanently.
#[tokio::test]
async fn connect_stays_lazy_when_redis_is_down() {
    let _serial = serial().await;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("ephemeral port");
    let port = listener.local_addr().expect("bound address").port();
    drop(listener);
    let sink = RedisCostSink::connect(
        &format!("redis://127.0.0.1:{port}/"),
        "billing:costs".to_owned(),
    )
    .await
    .expect("connect is lazy: an unreachable Redis does not fail it");
    let started = Instant::now();
    assert!(
        !sink.emit(&sample_event()).await,
        "the emit fails while Redis is unreachable"
    );
    assert!(
        started.elapsed() < Duration::from_secs(4),
        "a failed emit stays bounded by the write timeout"
    );
}

/// @verify=rc1.3 — a hung Redis connection bounds the emit.
#[tokio::test]
async fn emit_times_out_on_a_hung_connection() {
    let _serial = serial().await;
    let sink = RedisCostSink::with_writer(
        Arc::new(PendingWriter),
        "billing:costs".to_owned(),
        Duration::from_millis(50),
    );
    let started = Instant::now();
    assert!(
        !sink.emit(&sample_event()).await,
        "a hung write reports failure"
    );
    let elapsed = started.elapsed();
    assert!(
        elapsed >= Duration::from_millis(40),
        "the timeout is awaited: {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_secs(1),
        "the emit returns promptly: {elapsed:?}"
    );
}

#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl LogBuffer {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().expect("log buffer")).to_string()
    }
}

struct LogWriter(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for LogWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("log buffer").extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for LogBuffer {
    type Writer = LogWriter;

    fn make_writer(&'a self) -> Self::Writer {
        LogWriter(self.0.clone())
    }
}

/// @verify=rc2.1 — repeated failures log once until recovery.
#[tokio::test]
async fn logs_failure_once_per_transition() {
    let _serial = serial().await;
    let buffer = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(buffer.clone())
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let mut outcomes = vec![connection_lost(); 11];
    outcomes.push(Ok(()));
    let writer = ScriptedWriter::new(outcomes);
    let sink = RedisCostSink::with_writer(
        writer,
        "billing:costs".to_owned(),
        Duration::from_millis(100),
    );
    for _ in 0..11 {
        assert!(!sink.emit(&sample_event()).await);
    }
    assert!(
        sink.emit(&sample_event()).await,
        "the recovery emit is delivered"
    );

    let text = buffer.text();
    assert_eq!(
        text.matches("cost event was not written").count(),
        1,
        "an outage logs one warning, not one per event:\n{text}"
    );
    assert_eq!(
        text.matches("cost event sink recovered").count(),
        1,
        "the first success after a failure logs one recovery line:\n{text}"
    );
}
