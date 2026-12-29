//! Running an external tool (`ffmpeg`, `ffprobe`, a headless browser) as a bounded child process.
//!
//! Both media images shell out rather than link a decoder or a browser engine. What matters here is everything the shell-out
//! can get wrong: an argument list built from caller data must never reach a shell, a hung encode
//! must be killed rather than hold the job's deadline, and a failure must carry the tool's own last
//! words instead of a bare exit code.

use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::process::Command;

use crate::common::CapabilityError;

/// The wall-clock ceiling for one tool invocation. The job's own deadline is authoritative; this
/// bound exists so a wedged child cannot outlive it.
pub const TOOL_TIMEOUT: Duration = Duration::from_secs(300);

/// The image's own binary directories, tried when `PATH` is too narrow to reach a tool that is
/// installed on the host.
const TOOL_DIRS: [&str; 2] = ["/usr/bin", "/usr/local/bin"];

/// Where `tool` lives: the bare name when `PATH` can reach it, otherwise one of the image's own
/// binary directories. `None` is the "not installed" answer.
///
/// [`run`] and [`available`] share this resolution, so "the tool is there" and "the tool can be
/// spawned" never disagree when `PATH` is narrower than the host's layout.
fn resolve(tool: &str) -> Option<PathBuf> {
    let on_path = std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(tool).is_file()))
        .unwrap_or(false);
    if on_path {
        return Some(PathBuf::from(tool));
    }
    TOOL_DIRS
        .into_iter()
        .map(|dir| Path::new(dir).join(tool))
        .find(|candidate| candidate.is_file())
}

/// A finished invocation.
#[derive(Debug, Clone)]
pub struct Finished {
    pub status: std::process::ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

impl Finished {
    pub fn ok(&self) -> bool {
        self.status.success()
    }

    /// The tool's last non-empty stderr lines — the part a human reads.
    pub fn tail(&self) -> String {
        let mut lines: Vec<&str> = self
            .stderr
            .lines()
            .filter(|line| !line.trim().is_empty())
            .collect();
        if lines.len() > 6 {
            lines = lines.split_off(lines.len() - 6);
        }
        lines.join("\n")
    }
}

/// One captured output stream, backed by a file rather than a pipe.
///
/// A pipe has an EOF that every process holding its write end must close. A headless Chrome CLI
/// launch can leave its detached `chrome_crashpad_handler` holding the inherited write end after
/// the browser itself exits, so `wait_with_output` blocks on a pipe that never reaches EOF until
/// the 300 s ceiling fires — measured in CI shard 1 (`browser_record::recording_output_options_apply`).
/// A file has no EOF dependency: the wait returns when the direct child exits and the bytes
/// written so far are read back, whatever descendants are still around.
struct CaptureFile {
    path: PathBuf,
    file: std::fs::File,
}

impl CaptureFile {
    fn create(tag: &str) -> Result<Self, CapabilityError> {
        static SEQUENCE: AtomicU64 = AtomicU64::new(0);
        let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        let name = format!(
            "conveyor-tool-{tag}-{}-{sequence}-{nanos}.log",
            std::process::id()
        );
        let mut directories = Vec::new();
        if let Some(configured) = std::env::var("CONVEYOR_PROBE_SCRATCH_DIR")
            .ok()
            .filter(|value| !value.trim().is_empty())
        {
            directories.push(PathBuf::from(configured));
        }
        let temp = std::env::temp_dir();
        if !directories.contains(&temp) {
            directories.push(temp);
        }
        for candidate in ["/dev/shm", "/var/tmp"] {
            let path = PathBuf::from(candidate);
            if !directories.contains(&path) {
                directories.push(path);
            }
        }
        let mut tried = Vec::new();
        for directory in directories {
            let path = directory.join(&name);
            match OpenOptions::new()
                .create_new(true)
                .read(true)
                .write(true)
                .open(&path)
            {
                Ok(file) => return Ok(Self { path, file }),
                Err(error) => tried.push(format!("{path:?}: {error}")),
            }
        }
        Err(CapabilityError::Failed(format!(
            "cannot create the {tag} capture file (tried {})",
            tried.join("; ")
        )))
    }

    fn duplicate(&self, tag: &str) -> Result<std::fs::File, CapabilityError> {
        self.file.try_clone().map_err(|error| {
            CapabilityError::Failed(format!(
                "cannot duplicate the {tag} capture file descriptor: {error}"
            ))
        })
    }

    fn read(&self) -> Vec<u8> {
        std::fs::read(&self.path).unwrap_or_default()
    }
}

impl Drop for CaptureFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Run `tool` with `args`, no shell, stdin closed, output captured, bounded by [`TOOL_TIMEOUT`].
pub async fn run(tool: &str, args: &[String]) -> Result<Finished, CapabilityError> {
    let program = resolve(tool).unwrap_or_else(|| PathBuf::from(tool));
    let stdout = CaptureFile::create("stdout")?;
    let stderr = CaptureFile::create("stderr")?;
    let mut command = Command::new(&program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout.duplicate("stdout")?))
        .stderr(Stdio::from(stderr.duplicate("stderr")?))
        .kill_on_drop(true);

    let mut child = command
        .spawn()
        .map_err(|source| CapabilityError::ToolMissing {
            tool: tool.to_string(),
            source,
        })?;
    let status = match tokio::time::timeout(TOOL_TIMEOUT, child.wait()).await {
        Ok(Ok(status)) => status,
        Ok(Err(error)) => {
            return Err(CapabilityError::Failed(format!(
                "{tool} could not be waited on: {error}"
            )));
        }
        Err(_) => {
            let _ = child.start_kill();
            return Err(CapabilityError::Failed(format!(
                "{tool} exceeded its {}s ceiling and was killed",
                TOOL_TIMEOUT.as_secs()
            )));
        }
    };
    Ok(Finished {
        status,
        stdout: stdout.read(),
        stderr: String::from_utf8_lossy(&stderr.read()).into_owned(),
    })
}

/// Whether `tool` is installed on this host: resolved on `PATH`, or present in one of the
/// image's own binary directories.
///
/// A case that reaches a child process uses this to skip when the host does not carry its tool,
/// rather than fail the suite over a missing third-party binary.
pub fn available(tool: &str) -> bool {
    resolve(tool).is_some()
}

/// The CPU available to this process, in millicores: the container's cgroup CPU quota — how the
/// instruction's `cpu_millis` is enforced as the pod's `limits.cpu` — or every core when no quota
/// is declared.
///
/// A child process sizes its thread pools from this, never from the host's core count: a pod
/// capped at 500m on a 12-core node must not start twelve encoder threads.
pub fn cpu_millis() -> u32 {
    quota_millis().unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map(|cores| cores.get() as u32)
            .unwrap_or(1)
            .saturating_mul(1000)
    })
}

/// The declared cgroup CPU quota in millicores, if any: cgroup v2's `cpu.max`, then v1's
/// `cpu.cfs_quota_us`/`cpu.cfs_period_us`. A `max` quota means "no limit" and is `None`.
fn quota_millis() -> Option<u32> {
    // A private cgroup namespace (k8s default) puts the container's own limit at the root; a host
    // namespace names the pod's path in `/proc/self/cgroup`, so try it before the root.
    if let Ok(cgroups) = std::fs::read_to_string("/proc/self/cgroup") {
        for line in cgroups.lines() {
            if let Some(path) = line.strip_prefix("0::")
                && !path.trim().is_empty()
                && path.trim() != "/"
                && let Some(millis) = v2_quota(
                    &Path::new("/sys/fs/cgroup")
                        .join(path.trim().trim_start_matches('/'))
                        .join("cpu.max"),
                )
            {
                return Some(millis);
            }
        }
    }
    if let Some(millis) = v2_quota(Path::new("/sys/fs/cgroup/cpu.max")) {
        return Some(millis);
    }
    let quota = std::fs::read_to_string("/sys/fs/cgroup/cpu/cpu.cfs_quota_us")
        .ok()?
        .trim()
        .parse::<u64>()
        .ok()?;
    let period = std::fs::read_to_string("/sys/fs/cgroup/cpu/cpu.cfs_period_us")
        .ok()?
        .trim()
        .parse::<u64>()
        .ok()?;
    if quota == 0 {
        // v1's zero quota is "no limit", like the -1 the kernel usually writes.
        return None;
    }
    Some(millicores(quota, period))
}

/// One cgroup v2 `cpu.max` file: `"<quota_us> <period_us>"`, or `"max <period_us>"`.
fn v2_quota(path: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut fields = text.split_whitespace();
    let quota = fields.next()?;
    let period = fields.next()?.parse::<u64>().ok()?;
    if quota == "max" || quota == "0" {
        return None;
    }
    Some(millicores(quota.parse::<u64>().ok()?, period))
}

/// Quota and period in microseconds as millicores (zero when the period is malformed).
fn millicores(quota_us: u64, period_us: u64) -> u32 {
    if period_us == 0 {
        return 0;
    }
    let millis = quota_us.saturating_mul(1000) / period_us;
    millis.clamp(1, u32::MAX as u64) as u32
}

/// Resolve a caller-named input inside `root`, refusing anything that escapes it.
///
/// Every path a job names is joined to the scratch directory and canonicalised, so a `..` segment
/// or an absolute path cannot reach a file the job was not given.
pub fn resolve_input(root: &Path, name: &str) -> Result<std::path::PathBuf, CapabilityError> {
    let joined = root.join(name);
    let canonical = joined.canonicalize().map_err(|error| {
        CapabilityError::Invalid(format!("input {name:?} is not readable: {error}"))
    })?;
    let root_canonical = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    if !canonical.starts_with(&root_canonical) {
        return Err(CapabilityError::Invalid(format!(
            "input {name:?} resolves outside the job's work directory"
        )));
    }
    Ok(canonical)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The suite's own shell exists wherever the suite can run at all.
    #[test]
    fn a_tool_on_this_host_is_available() {
        assert!(
            available("sh"),
            "sh must resolve on any host that runs tests"
        );
    }

    #[test]
    fn a_name_that_is_not_installed_is_not_available() {
        assert!(!available("conveyor-no-such-tool"));
    }

    /// A descendant that inherits the tool's streams must not hold the wait open: Chrome's
    /// detached `chrome_crashpad_handler` does exactly this, and pipes turned it into a 300 s
    /// timeout. The background `sleep` keeps the inherited streams open for 10 s; the run must
    /// return as soon as `sh` itself exits and still carry its output.
    #[tokio::test]
    async fn a_descendant_holding_a_stream_does_not_hold_the_wait() {
        let started = std::time::Instant::now();
        let finished = run(
            "sh",
            &["-c".to_string(), "sleep 10 & echo done".to_string()],
        )
        .await
        .expect("sh runs");
        assert!(finished.ok(), "sh failed: {}", finished.tail());
        assert_eq!(String::from_utf8_lossy(&finished.stdout).trim(), "done");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "the wait held on the descendant holding the stream for {:?}",
            started.elapsed()
        );
    }
}
