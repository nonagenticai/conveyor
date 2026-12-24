//! JSON logs. Long-running commands (`serve`, `worker`, `record-worker`) write them to stdout
//! (the estate's log pipeline parses JSON lines); one-shot CLI commands write them to stderr so
//! stdout carries exactly one machine-readable result document (#3009). Level from `RUST_LOG`,
//! default `info`.

use tracing_subscriber::EnvFilter;

/// The process stream the JSON log subscriber writes to (#3009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogStream {
    /// Long-running `serve`/`worker`/`record-worker` logs; the estate log pipeline reads stdout.
    Stdout,
    /// One-shot CLI logs; stderr keeps stdout a single machine-readable result document.
    Stderr,
}

/// The top-level CLI command, as far as log destination is concerned (#3009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandKind {
    /// Serve HTTP (long-running).
    Serve,
    /// Apply migrations (one-shot).
    Migrate,
    /// Write one design-site snapshot (one-shot).
    Snapshot,
    /// Administrative operations (one-shot).
    Admin,
    /// Machine-channel credential (one-shot).
    Auth,
    /// Programme export (one-shot).
    Programme,
    /// Run the job poller (long-running).
    Worker,
    /// Run the record snapshot worker (long-running).
    RecordWorker,
}

/// Which stream a command's JSON logs go to (#3009).
///
/// One-shot CLI commands write their logs to stderr so a command that prints a JSON result on
/// stdout (for example `conveyor admin action invoke`) leaves stdout a single parseable
/// document under ordinary log levels. The long-running processes keep stdout for the estate's
/// JSON log pipeline.
pub fn log_stream_for(command: CommandKind) -> LogStream {
    match command {
        CommandKind::Serve | CommandKind::Worker | CommandKind::RecordWorker => LogStream::Stdout,
        CommandKind::Migrate
        | CommandKind::Snapshot
        | CommandKind::Admin
        | CommandKind::Auth
        | CommandKind::Programme => LogStream::Stderr,
    }
}

/// Install the global subscriber with JSON logs on stdout. Idempotent enough for a process that
/// calls it once.
pub fn init_tracing() {
    init_with(std::io::stdout);
}

/// Install the global subscriber with JSON logs on stderr, for one-shot CLI commands (#3009).
pub fn init_tracing_to_stderr() {
    init_with(std::io::stderr);
}

/// Install the global subscriber for the command's selected stream (#3009).
pub fn init_tracing_for(stream: LogStream) {
    match stream {
        LogStream::Stdout => init_tracing(),
        LogStream::Stderr => init_tracing_to_stderr(),
    }
}

fn init_with<W>(writer: W)
where
    W: for<'a> tracing_subscriber::fmt::MakeWriter<'a> + Send + Sync + 'static,
{
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .with_current_span(false)
        .with_writer(writer)
        .try_init();
}
