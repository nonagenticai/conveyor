//! Running an external tool (`ffmpeg`, `ffprobe`, a headless browser) as a bounded child process.
//!
//! Both media images shell out rather than link a decoder or a browser engine. What matters here is everything the shell-out
//! can get wrong: an argument list built from caller data must never reach a shell, a hung encode
//! must be killed rather than hold the job's deadline, and a failure must carry the tool's own last
//! words instead of a bare exit code.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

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

/// Run `tool` with `args`, no shell, stdin closed, output captured, bounded by [`TOOL_TIMEOUT`].
pub async fn run(tool: &str, args: &[String]) -> Result<Finished, CapabilityError> {
    let program = resolve(tool).unwrap_or_else(|| PathBuf::from(tool));
    let mut command = Command::new(&program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let child = command
        .spawn()
        .map_err(|source| CapabilityError::ToolMissing {
            tool: tool.to_string(),
            source,
        })?;
    let output = match tokio::time::timeout(TOOL_TIMEOUT, child.wait_with_output()).await {
        Ok(Ok(output)) => output,
        Ok(Err(error)) => {
            return Err(CapabilityError::Failed(format!(
                "{tool} could not be waited on: {error}"
            )));
        }
        Err(_) => {
            return Err(CapabilityError::Failed(format!(
                "{tool} exceeded its {}s ceiling and was killed",
                TOOL_TIMEOUT.as_secs()
            )));
        }
    };
    Ok(Finished {
        status: output.status,
        stdout: output.stdout,
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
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
}
