#![forbid(unsafe_code)]
//! `conveyor-host-agent` — the fixed-verb agent a bare-metal host answers with (T7, SPEC_V2
//! §10.4.1).
//!
//! The conveyor never holds a host credential. A pod reaches this agent over a key whose
//! `authorized_keys` line carries `restrict,command="/usr/local/bin/conveyor-host-agent …"`, so
//! the only thing the key can do is run THIS binary. The binary then answers four verbs and
//! nothing else:
//!
//! | verb | what it does |
//! |---|---|
//! | `status <unit>` | read the unit's state |
//! | `logs <unit> [--lines N]` | read a bounded tail of the unit's log |
//! | `restart <unit>` | restart the unit and read its state back |
//! | `metrics` | read the host's CPU load, memory and root-filesystem usage |
//!
//! **The requested command is data, never a script.** [`parse_command`] splits ONE whitespace
//! separated line and matches it against the fixed set; there is no shell, no `-c`, no argument
//! that names a program. A forced-command key that asks for a shell passes an empty
//! `SSH_ORIGINAL_COMMAND`, and [`parse_command`] refuses it before any backend is consulted.
//!
//! **The unit allowlist is the host's own.** [`Config`] names the units this host may be asked
//! about; a unit outside it is refused here, independently of the conveyor's own registry check.
//! Two refusals, two authorities — neither trusts the other.
//!
//! **Two OS surfaces, one trait.** [`Backend`] with [`HostBackend`] dispatching on
//! [`Config::mechanism`]: `launchctl` on the macOS fleet, `systemctl` elsewhere. Tests drive a
//! recording backend, so the parsing and allowlist rules are proven without touching a host.

use std::fmt;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;
use serde_json::{Value, json};

/// The command succeeded.
pub const EXIT_OK: i32 = 0;
/// The agent refused the request; nothing was run.
pub const EXIT_REFUSED: i32 = 2;
/// The request was allowed but the OS surface failed.
pub const EXIT_BACKEND: i32 = 4;

/// The default log tail, in lines.
pub const DEFAULT_LINES: u32 = 200;
/// The longest tail a caller may ask for — a sample, never a download.
pub const MAX_LINES: u32 = 2_000;

/// One of the four verbs the agent answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    /// Read the unit's state.
    Status,
    /// Read a bounded tail of the unit's log.
    Logs,
    /// Restart the unit.
    Restart,
    /// Read the host's CPU load, memory and root-filesystem usage.
    Metrics,
}

impl Verb {
    /// The spelling the client sends and the agent matches.
    ///
    /// ```
    /// use conveyor_host_agent::Verb;
    ///
    /// assert_eq!(Verb::Status.as_str(), "status");
    /// assert_eq!(Verb::Logs.as_str(), "logs");
    /// assert_eq!(Verb::Restart.as_str(), "restart");
    /// assert_eq!(Verb::Metrics.as_str(), "metrics");
    /// ```
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Status => "status",
            Self::Logs => "logs",
            Self::Restart => "restart",
            Self::Metrics => "metrics",
        }
    }
}

/// A parsed, still-unvalidated request: the verb, the unit and the tail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    /// The verb asked for.
    pub verb: Verb,
    /// The unit named. Empty for [`Verb::Metrics`], which takes no unit.
    pub unit: String,
    /// The tail, for [`Verb::Logs`] only.
    pub lines: u32,
}

/// Why the agent refused. Every variant is a refusal, never a partial run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The stable slug the client maps onto an action error.
    pub code: &'static str,
    /// The explanation.
    pub message: String,
}

impl Refusal {
    /// Build a refusal.
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// The JSON body the binary prints for this refusal.
    ///
    /// ```
    /// use conveyor_host_agent::Refusal;
    ///
    /// let body = Refusal::new("shell_refused", "a shell was requested").to_json();
    /// assert_eq!(body["error"]["code"], "shell_refused");
    /// assert_eq!(body["error"]["message"], "a shell was requested");
    /// ```
    pub fn to_json(&self) -> Value {
        json!({"error": {"code": self.code, "message": self.message}})
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for Refusal {}

/// Parse `SSH_ORIGINAL_COMMAND` into one invocation.
///
/// The grammar is the whole surface:
///
/// ```text
/// status  <unit>
/// logs    <unit> [--lines <1..=2000>]
/// restart <unit>
/// metrics
/// ```
///
/// An empty command is a shell request (the forced-command key passes no command when a person
/// types `ssh host`), and it is refused: the agent runs nothing and exits non-zero.
///
/// ```
/// use conveyor_host_agent::{Verb, parse_command};
///
/// let call = parse_command("logs api --lines 50").expect("a well-formed call");
/// assert_eq!(call.verb, Verb::Logs);
/// assert_eq!(call.unit, "api");
/// assert_eq!(call.lines, 50);
///
/// // A bare shell request is a refusal, never a run.
/// assert!(parse_command("").is_err());
/// ```
pub fn parse_command(command: &str) -> Result<Invocation, Refusal> {
    let mut words = command.split_whitespace();
    let verb = match words.next() {
        Some("status") => Verb::Status,
        Some("logs") => Verb::Logs,
        Some("restart") => Verb::Restart,
        Some("metrics") => Verb::Metrics,
        Some(other) => {
            return Err(Refusal::new(
                "unknown_verb",
                format!("{other:?} is not one of status, logs, restart, metrics"),
            ));
        }
        None => {
            return Err(Refusal::new(
                "shell_refused",
                "a shell was requested: the forced-command key answers status, logs, restart and metrics only",
            ));
        }
    };
    // `metrics` is the only verb that names no unit; it is also the only one that takes no
    // argument, so anything after it is refused here rather than passed to a backend.
    if verb == Verb::Metrics {
        if let Some(other) = words.next() {
            return Err(Refusal::new(
                "unknown_argument",
                format!("{other:?} is not part of the fixed verb set"),
            ));
        }
        return Ok(Invocation {
            verb,
            unit: String::new(),
            lines: DEFAULT_LINES,
        });
    }
    let unit = match words.next() {
        Some("") | None => {
            return Err(Refusal::new(
                "missing_unit",
                format!("{} needs a unit name", verb.as_str()),
            ));
        }
        Some(unit) => unit.to_owned(),
    };
    let mut lines = DEFAULT_LINES;
    let mut rest = words.peekable();
    while let Some(word) = rest.next() {
        match word {
            "--lines" if verb == Verb::Logs => {
                let value = rest
                    .next()
                    .ok_or_else(|| Refusal::new("missing_lines", "--lines needs a count"))?;
                let count: u32 = value.parse().map_err(|_| {
                    Refusal::new("invalid_lines", format!("{value:?} is not a line count"))
                })?;
                lines = count.clamp(1, MAX_LINES);
            }
            other => {
                return Err(Refusal::new(
                    "unknown_argument",
                    format!("{other:?} is not part of the fixed verb set"),
                ));
            }
        }
    }
    Ok(Invocation { verb, unit, lines })
}

/// Which OS surface answers.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mechanism {
    /// macOS, `launchctl`.
    Launchctl,
    /// Linux, `systemctl`.
    Systemctl,
}

impl Mechanism {
    /// The spelling the registry row and the agent's config share.
    ///
    /// ```
    /// use conveyor_host_agent::Mechanism;
    ///
    /// assert_eq!(Mechanism::Launchctl.as_str(), "launchctl");
    /// assert_eq!(Mechanism::Systemctl.as_str(), "systemctl");
    /// ```
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Launchctl => "launchctl",
            Self::Systemctl => "systemctl",
        }
    }
}

/// One unit the host may be asked about.
#[derive(Clone, Debug, Deserialize)]
pub struct UnitConfig {
    /// The unit name the action sends (a launchd label or a systemd unit).
    pub name: String,
    /// Where the unit writes its log, when it is a file (`launchctl` only; `journalctl` reads
    /// systemd units without one).
    #[serde(default)]
    pub log_path: Option<String>,
}

/// The agent's own view of the host: which surface, which domain, which units.
#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    /// The OS surface.
    pub mechanism: Mechanism,
    /// The launchd domain (`gui/501`, `system`). Required for `launchctl`, ignored otherwise.
    #[serde(default)]
    pub domain: Option<String>,
    /// The allowlist. A unit outside it is refused before any backend call.
    pub units: Vec<UnitConfig>,
}

impl Config {
    /// Read the config a deployment placed on the host.
    pub fn from_path(path: &Path) -> Result<Self, Refusal> {
        let text = std::fs::read_to_string(path).map_err(|error| {
            Refusal::new("config_unreadable", format!("{}: {error}", path.display()))
        })?;
        let config: Self = serde_json::from_str(&text).map_err(|error| {
            Refusal::new("config_invalid", format!("{}: {error}", path.display()))
        })?;
        if config.mechanism == Mechanism::Launchctl && config.domain.is_none() {
            return Err(Refusal::new(
                "config_invalid",
                "a launchctl config must name a domain (e.g. gui/501)",
            ));
        }
        Ok(config)
    }

    /// The unit, when the host's allowlist carries it.
    pub fn unit(&self, name: &str) -> Result<&UnitConfig, Refusal> {
        self.units
            .iter()
            .find(|unit| unit.name == name)
            .ok_or_else(|| {
                Refusal::new(
                    "unit_not_allowed",
                    format!("{name:?} is not on this host's allowlist"),
                )
            })
    }
}

/// A unit's observed state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    /// The state word the surface reports (`running`, `active`, …).
    pub state: String,
    /// One line of evidence (a pid, a timestamp).
    pub detail: String,
}

/// The host's CPU load, memory and root-filesystem usage, as one sample.
#[derive(Clone, Debug, PartialEq)]
pub struct Metrics {
    /// CPU load averages and the logical core count.
    pub cpu: CpuMetrics,
    /// Physical memory.
    pub memory: MemoryMetrics,
    /// The root filesystem.
    pub disk: DiskMetrics,
    /// When the sample was taken (Unix milliseconds).
    pub captured_at_unix_ms: u64,
}

/// CPU load averages (1/5/15 minutes) and the logical core count.
#[derive(Clone, Debug, PartialEq)]
pub struct CpuMetrics {
    /// One-minute load average.
    pub load_1: f64,
    /// Five-minute load average.
    pub load_5: f64,
    /// Fifteen-minute load average.
    pub load_15: f64,
    /// Logical cores, so a reader can normalise the load.
    pub cores: u32,
}

/// Physical memory, in bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryMetrics {
    /// Total installed memory.
    pub total_bytes: u64,
    /// Used memory (total minus available, or the macOS active/wired/compressed set).
    pub used_bytes: u64,
}

/// One filesystem's usage, in bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiskMetrics {
    /// The mount point read.
    pub mount: String,
    /// The filesystem's size.
    pub total_bytes: u64,
    /// Bytes used.
    pub used_bytes: u64,
    /// Bytes available to the unprivileged agent account.
    pub available_bytes: u64,
}

/// The OS surface, behind one trait so the agent's rules are testable without a host.
pub trait Backend {
    /// Read the unit's state.
    fn status(&self, config: &Config, unit: &UnitConfig) -> Result<Status, Refusal>;
    /// Read a bounded tail of the unit's log.
    fn logs(&self, config: &Config, unit: &UnitConfig, lines: u32) -> Result<String, Refusal>;
    /// Restart the unit and read its state back.
    fn restart(&self, config: &Config, unit: &UnitConfig) -> Result<Status, Refusal>;
    /// Read the host's CPU load, memory and root-filesystem usage.
    fn metrics(&self, config: &Config) -> Result<Metrics, Refusal>;
}

/// The real backend: `launchctl` or `systemctl`, chosen by the config.
#[derive(Clone, Copy, Debug, Default)]
pub struct HostBackend;

impl HostBackend {
    fn run(program: &str, args: &[&str]) -> Result<String, Refusal> {
        let output = Command::new(program)
            .args(args)
            .output()
            .map_err(|error| Refusal::new("backend_unavailable", format!("{program}: {error}")))?;
        if !output.status.success() {
            return Err(Refusal::new(
                "backend_failed",
                format!(
                    "{program} {} exited {}: {}",
                    args.join(" "),
                    output.status.code().unwrap_or(-1),
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// The last `lines` lines of a file, bounded: a log read is a sample, never a download.
    fn tail_file(path: &str, lines: u32) -> Result<String, Refusal> {
        const CAP: u64 = 1 << 20;
        let text = std::fs::read(path)
            .map_err(|error| Refusal::new("log_unreadable", format!("{path}: {error}")))?;
        let text = if text.len() as u64 > CAP {
            String::from_utf8_lossy(&text[text.len() - CAP as usize..]).into_owned()
        } else {
            String::from_utf8_lossy(&text).into_owned()
        };
        let kept: Vec<&str> = text.lines().rev().take(lines as usize).collect();
        let mut ordered: Vec<&str> = kept.into_iter().rev().collect();
        let mut out = ordered.join("\n");
        ordered.clear();
        if !out.is_empty() {
            out.push('\n');
        }
        Ok(out)
    }

    fn launchctl_domain(config: &Config) -> Result<&str, Refusal> {
        config
            .domain
            .as_deref()
            .ok_or_else(|| Refusal::new("config_invalid", "a launchctl config must name a domain"))
    }

    /// `state = running` inside `launchctl print`'s output, plus the first `pid = N`.
    fn parse_launchctl(text: &str) -> Status {
        let mut state = None;
        let mut pid = None;
        for line in text.lines() {
            let line = line.trim();
            if let Some(value) = line.strip_prefix("state = ") {
                state = Some(value.trim().to_owned());
            } else if let Some(value) = line.strip_prefix("pid = ") {
                pid = Some(value.trim().to_owned());
            }
        }
        Status {
            state: state.unwrap_or_else(|| "unknown".to_owned()),
            detail: pid.map(|pid| format!("pid {pid}")).unwrap_or_default(),
        }
    }

    /// The sample the `metrics` verb answers: one fixed set of OS reads per mechanism.
    fn metrics_now(mechanism: Mechanism) -> Result<Metrics, Refusal> {
        let captured_at_unix_ms = now_ms();
        match mechanism {
            Mechanism::Launchctl => Self::metrics_macos(captured_at_unix_ms),
            Mechanism::Systemctl => Self::metrics_linux(captured_at_unix_ms),
        }
    }

    /// macOS: `sysctl` for the load, the core count, the page size and total memory; `vm_stat`
    /// for the page counters; `df -k /` for the root filesystem.
    fn metrics_macos(captured_at_unix_ms: u64) -> Result<Metrics, Refusal> {
        let load = Self::run("sysctl", &["-n", "vm.loadavg"])?;
        let cores = Self::run("sysctl", &["-n", "hw.logicalcpu"])?;
        let page_size = Self::run("sysctl", &["-n", "hw.pagesize"])?;
        let total = Self::run("sysctl", &["-n", "hw.memsize"])?;
        let vm = Self::run("vm_stat", &[])?;
        let df = Self::run("df", &["-k", "/"])?;
        let (load_1, load_5, load_15) = parse_loadavg(&load)?;
        let cores = u32::try_from(parse_u64(&cores, "hw.logicalcpu")?)
            .map_err(|_| Refusal::new("backend_failed", "hw.logicalcpu is not a core count"))?;
        Ok(Metrics {
            cpu: CpuMetrics {
                load_1,
                load_5,
                load_15,
                cores,
            },
            memory: parse_vm_stat(
                &vm,
                parse_u64(&page_size, "hw.pagesize")?,
                parse_u64(&total, "hw.memsize")?,
            )?,
            disk: parse_df(&df, "/")?,
            captured_at_unix_ms,
        })
    }

    /// Linux: `/proc/loadavg`, `/proc/cpuinfo` and `/proc/meminfo`; `df -k /` for the root.
    fn metrics_linux(captured_at_unix_ms: u64) -> Result<Metrics, Refusal> {
        let load = read_fixed("/proc/loadavg")?;
        let cpuinfo = read_fixed("/proc/cpuinfo")?;
        let meminfo = read_fixed("/proc/meminfo")?;
        let df = Self::run("df", &["-k", "/"])?;
        let (load_1, load_5, load_15) = parse_loadavg(&load)?;
        Ok(Metrics {
            cpu: CpuMetrics {
                load_1,
                load_5,
                load_15,
                cores: parse_core_count(&cpuinfo),
            },
            memory: parse_meminfo(&meminfo)?,
            disk: parse_df(&df, "/")?,
            captured_at_unix_ms,
        })
    }

    /// `systemctl show` emits `Key=Value` lines.
    fn parse_systemctl(text: &str) -> Status {
        let mut active = None;
        let mut sub = None;
        let mut pid = None;
        for line in text.lines() {
            let (key, value) = match line.split_once('=') {
                Some(pair) => pair,
                None => continue,
            };
            match key {
                "ActiveState" => active = Some(value.trim().to_owned()),
                "SubState" => sub = Some(value.trim().to_owned()),
                "MainPID" => pid = Some(value.trim().to_owned()),
                _ => {}
            }
        }
        let state = match (active, sub) {
            (Some(active), Some(sub)) if !sub.is_empty() && sub != active => {
                format!("{active} ({sub})")
            }
            (Some(active), _) => active,
            _ => "unknown".to_owned(),
        };
        Status {
            state,
            detail: pid
                .filter(|pid| pid != "0")
                .map(|pid| format!("pid {pid}"))
                .unwrap_or_default(),
        }
    }
}

impl Backend for HostBackend {
    fn status(&self, config: &Config, unit: &UnitConfig) -> Result<Status, Refusal> {
        match config.mechanism {
            Mechanism::Launchctl => {
                let domain = Self::launchctl_domain(config)?;
                let text = Self::run("launchctl", &["print", &format!("{domain}/{}", unit.name)])?;
                Ok(Self::parse_launchctl(&text))
            }
            Mechanism::Systemctl => {
                let text = Self::run(
                    "systemctl",
                    &[
                        "show",
                        &unit.name,
                        "--property=ActiveState,SubState,MainPID",
                    ],
                )?;
                Ok(Self::parse_systemctl(&text))
            }
        }
    }

    fn logs(&self, config: &Config, unit: &UnitConfig, lines: u32) -> Result<String, Refusal> {
        match config.mechanism {
            Mechanism::Launchctl => {
                let path = unit.log_path.as_deref().ok_or_else(|| {
                    Refusal::new(
                        "log_unconfigured",
                        format!("{} has no log_path in this host's config", unit.name),
                    )
                })?;
                Self::tail_file(path, lines)
            }
            Mechanism::Systemctl => {
                let count = lines.to_string();
                Self::run(
                    "journalctl",
                    &["-u", &unit.name, "-n", &count, "--no-pager"],
                )
            }
        }
    }

    fn restart(&self, config: &Config, unit: &UnitConfig) -> Result<Status, Refusal> {
        match config.mechanism {
            Mechanism::Launchctl => {
                let domain = Self::launchctl_domain(config)?;
                Self::run(
                    "launchctl",
                    &["kickstart", "-k", &format!("{domain}/{}", unit.name)],
                )?;
                self.status(config, unit)
            }
            Mechanism::Systemctl => {
                Self::run("systemctl", &["restart", &unit.name])?;
                self.status(config, unit)
            }
        }
    }

    fn metrics(&self, config: &Config) -> Result<Metrics, Refusal> {
        Self::metrics_now(config.mechanism)
    }
}

/// One fixed file the Linux metric read carries (`/proc/…`), never a caller-named path.
fn read_fixed(path: &str) -> Result<String, Refusal> {
    std::fs::read_to_string(path)
        .map_err(|error| Refusal::new("backend_unavailable", format!("{path}: {error}")))
}

/// The sample's timestamp; the agent runs on the host, so the host's clock is the reading's.
fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or(0)
}

/// `sysctl -n vm.loadavg` (`{ 1.74 1.99 2.07 }`) and `/proc/loadavg` (`0.52 0.58 0.59 …`).
fn parse_loadavg(text: &str) -> Result<(f64, f64, f64), Refusal> {
    let mut values = text.split_whitespace().filter_map(|word| {
        word.trim_matches(|character: char| {
            !character.is_ascii_digit() && character != '.' && character != '-'
        })
        .parse::<f64>()
        .ok()
    });
    match (values.next(), values.next(), values.next()) {
        (Some(load_1), Some(load_5), Some(load_15)) => Ok((load_1, load_5, load_15)),
        _ => Err(Refusal::new(
            "backend_failed",
            format!("{text:?} is not a load average"),
        )),
    }
}

/// One of the kernel's byte counts (`hw.logicalcpu`, `hw.pagesize`, `hw.memsize`).
fn parse_u64(text: &str, what: &str) -> Result<u64, Refusal> {
    text.trim().parse().map_err(|_| {
        Refusal::new(
            "backend_failed",
            format!("{what} answered {text:?}, not a count"),
        )
    })
}

/// `vm_stat` (macOS): the active, wired and compressed pages times the page size.
fn parse_vm_stat(text: &str, page_size: u64, total_bytes: u64) -> Result<MemoryMetrics, Refusal> {
    let mut active = None;
    let mut wired = None;
    let mut compressed = None;
    for line in text.lines() {
        let (key, value) = match line.split_once(':') {
            Some(pair) => pair,
            None => continue,
        };
        let value = value.trim().trim_end_matches('.').trim();
        match key.trim() {
            "Pages active" => active = Some(parse_page_count(value)?),
            "Pages wired down" => wired = Some(parse_page_count(value)?),
            "Pages occupied by compressor" => compressed = Some(parse_page_count(value)?),
            _ => {}
        }
    }
    let active = active
        .ok_or_else(|| Refusal::new("backend_failed", "vm_stat did not report `Pages active`"))?;
    let used = (active + wired.unwrap_or(0) + compressed.unwrap_or(0)).saturating_mul(page_size);
    Ok(MemoryMetrics {
        total_bytes,
        used_bytes: used.min(total_bytes),
    })
}

/// One `vm_stat` page count (the line carries a trailing period).
fn parse_page_count(value: &str) -> Result<u64, Refusal> {
    value
        .trim()
        .parse()
        .map_err(|_| Refusal::new("backend_failed", format!("{value:?} is not a page count")))
}

/// `/proc/meminfo`: used = MemTotal − MemAvailable (kB values); MemFree is the old fallback.
fn parse_meminfo(text: &str) -> Result<MemoryMetrics, Refusal> {
    let mut total = None;
    let mut available = None;
    let mut free = None;
    for line in text.lines() {
        let (key, value) = match line.split_once(':') {
            Some(pair) => pair,
            None => continue,
        };
        let value = value.trim().split_whitespace().next().unwrap_or_default();
        match key.trim() {
            "MemTotal" => total = value.parse::<u64>().ok(),
            "MemAvailable" => available = value.parse::<u64>().ok(),
            "MemFree" => free = value.parse::<u64>().ok(),
            _ => {}
        }
    }
    let total_kb =
        total.ok_or_else(|| Refusal::new("backend_failed", "/proc/meminfo has no MemTotal"))?;
    let available_kb = available.or(free).ok_or_else(|| {
        Refusal::new(
            "backend_failed",
            "/proc/meminfo has no MemAvailable or MemFree",
        )
    })?;
    Ok(MemoryMetrics {
        total_bytes: total_kb.saturating_mul(1024),
        used_bytes: total_kb.saturating_sub(available_kb).saturating_mul(1024),
    })
}

/// `/proc/cpuinfo`'s `processor` lines.
fn parse_core_count(text: &str) -> u32 {
    let count = text
        .lines()
        .filter(|line| line.trim_start().starts_with("processor"))
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// `df -k <mount>`: the row whose last column is the mount asked for.
fn parse_df(text: &str, mount: &str) -> Result<DiskMetrics, Refusal> {
    for line in text.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 6 || fields.last() != Some(&mount) {
            continue;
        }
        let column = |index: usize| -> Result<u64, Refusal> {
            fields[index].parse::<u64>().map_err(|_| {
                Refusal::new(
                    "backend_failed",
                    format!(
                        "df column {index} is {:?}, not a block count",
                        fields[index]
                    ),
                )
            })
        };
        return Ok(DiskMetrics {
            mount: mount.to_owned(),
            total_bytes: column(1)?.saturating_mul(1024),
            used_bytes: column(2)?.saturating_mul(1024),
            available_bytes: column(3)?.saturating_mul(1024),
        });
    }
    Err(Refusal::new(
        "backend_failed",
        format!("df did not report the {mount} filesystem"),
    ))
}

/// Answer one invocation: validate the allowlist, then hand it to the backend.
///
/// The JSON body is the client's contract; the exit code is the operator's.
pub fn run(
    config: &Config,
    backend: &dyn Backend,
    invocation: &Invocation,
) -> Result<Value, Refusal> {
    match invocation.verb {
        // The host metric read names no unit, so it is the one verb the allowlist does not gate.
        Verb::Metrics => {
            let metrics = backend.metrics(config)?;
            Ok(json!({
                "verb": Verb::Metrics.as_str(),
                "mechanism": config.mechanism.as_str(),
                "cpu": {
                    "load_1": metrics.cpu.load_1,
                    "load_5": metrics.cpu.load_5,
                    "load_15": metrics.cpu.load_15,
                    "cores": metrics.cpu.cores,
                },
                "memory": {
                    "total_bytes": metrics.memory.total_bytes,
                    "used_bytes": metrics.memory.used_bytes,
                },
                "disk": {
                    "mount": metrics.disk.mount,
                    "total_bytes": metrics.disk.total_bytes,
                    "used_bytes": metrics.disk.used_bytes,
                    "available_bytes": metrics.disk.available_bytes,
                },
                "captured_at_unix_ms": metrics.captured_at_unix_ms,
            }))
        }
        Verb::Status => {
            let unit = config.unit(&invocation.unit)?;
            let status = backend.status(config, unit)?;
            Ok(json!({
                "verb": Verb::Status.as_str(),
                "unit": unit.name,
                "mechanism": config.mechanism.as_str(),
                "state": status.state,
                "detail": status.detail,
            }))
        }
        Verb::Logs => {
            let unit = config.unit(&invocation.unit)?;
            let log = backend.logs(config, unit, invocation.lines)?;
            Ok(json!({
                "verb": Verb::Logs.as_str(),
                "unit": unit.name,
                "mechanism": config.mechanism.as_str(),
                "lines": invocation.lines,
                "log": log,
            }))
        }
        Verb::Restart => {
            let unit = config.unit(&invocation.unit)?;
            let status = backend.restart(config, unit)?;
            Ok(json!({
                "verb": Verb::Restart.as_str(),
                "unit": unit.name,
                "mechanism": config.mechanism.as_str(),
                "state": status.state,
                "detail": status.detail,
            }))
        }
    }
}

/// The whole flow the binary runs: parse the requested command, then answer it.
///
/// Split out so the "a shell request runs nothing" property is provable: the parse fails first,
/// so no backend is ever consulted.
pub fn answer(config: &Config, backend: &dyn Backend, command: &str) -> Result<Value, Refusal> {
    let invocation = parse_command(command)?;
    run(config, backend, &invocation)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grammar_is_the_whole_surface() {
        let status = parse_command("status com.example.unit").expect("status parses");
        assert_eq!(status.verb, Verb::Status);
        assert_eq!(status.unit, "com.example.unit");
        assert_eq!(status.lines, DEFAULT_LINES);

        let logs = parse_command("logs com.example.unit --lines 50").expect("logs parses");
        assert_eq!(logs.verb, Verb::Logs);
        assert_eq!(logs.lines, 50);

        let restart = parse_command("restart com.example.unit").expect("restart parses");
        assert_eq!(restart.verb, Verb::Restart);

        let metrics = parse_command("metrics").expect("metrics parses without a unit");
        assert_eq!(metrics.verb, Verb::Metrics);
        assert!(metrics.unit.is_empty());
        assert_eq!(metrics.lines, DEFAULT_LINES);
    }

    #[test]
    fn the_metrics_parsers_read_the_kernel_formats() {
        assert_eq!(
            parse_loadavg("{ 1.74 1.99 2.07 }").expect("macOS load"),
            (1.74, 1.99, 2.07)
        );
        assert_eq!(
            parse_loadavg("0.52 0.58 0.59 1/1234 5678\n").expect("Linux load"),
            (0.52, 0.58, 0.59)
        );
        assert!(parse_loadavg("not numbers").is_err());

        let vm = "Mach Virtual Memory Statistics: (page size of 16384 bytes)\n\
                  Pages free:                              100.\n\
                  Pages active:                           200.\n\
                  Pages wired down:                       300.\n\
                  Pages occupied by compressor:            50.\n";
        let memory = parse_vm_stat(vm, 16384, 10_000_000).expect("vm_stat");
        assert_eq!(memory.used_bytes, 550 * 16384);
        assert_eq!(memory.total_bytes, 10_000_000);

        let meminfo =
            "MemTotal:       1000000 kB\nMemFree:          1000 kB\nMemAvailable:      2500 kB\n";
        let memory = parse_meminfo(meminfo).expect("meminfo");
        assert_eq!(memory.total_bytes, 1_000_000 * 1024);
        assert_eq!(memory.used_bytes, 997_500 * 1024);

        let df = "Filesystem 1024-blocks Used Available Capacity Mounted on\n\
                  /dev/disk3s1s1 1000 400 600 40% /\n";
        let disk = parse_df(df, "/").expect("df");
        assert_eq!(disk.total_bytes, 1000 * 1024);
        assert_eq!(disk.used_bytes, 400 * 1024);
        assert_eq!(disk.available_bytes, 600 * 1024);
        assert!(parse_df(df, "/data").is_err());
    }

    #[test]
    fn a_tail_is_clamped_into_the_bounded_range() {
        assert_eq!(
            parse_command("logs u --lines 999999")
                .expect("parses")
                .lines,
            MAX_LINES
        );
        assert_eq!(parse_command("logs u --lines 0").expect("parses").lines, 1);
    }

    #[test]
    fn extra_words_are_refused_rather_than_ignored() {
        let error = parse_command("status u extra").expect_err("refused");
        assert_eq!(error.code, "unknown_argument");

        // `metrics` takes no unit and no argument: both shapes are refused at parse time.
        let error = parse_command("metrics u").expect_err("refused");
        assert_eq!(error.code, "unknown_argument");
    }
}
