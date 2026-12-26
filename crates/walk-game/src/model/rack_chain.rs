//! The runtime rack chain parser (#3683 BGG.26).
//!
//! Pure functions over the settled read outputs of `/operations` and `/platform`: the run
//! projection (`runs.list`, `runs.get`), the service queue (`jobs.list`, `workers.list`), the app
//! and dependency health (`ops.stack`, `ops.dependency_health`) and the host reads
//! (`ops.host_status`, `ops.host_logs`, `ops.host_metrics`). A withheld or unavailable section is
//! rendered from the server's own state word and reason; a missing or malformed field yields no
//! row instead of a fabricated value. The cluster-only `ops.k8s_*` reads are never parsed here: a
//! direct caller is refused `403 internal_action`
//! (`crates/actions/src/ops/mod.rs::is_cluster_destination`).

use serde_json::Value;

/// The longest name the server's `ops::name_of` accepts (`crates/actions/src/ops/mod.rs`).
const MAX_NAME: usize = 253;

/// The bytes in one mebibyte, for the host memory row.
const MIB: u64 = 1_048_576;

/// The bytes in one gibibyte, for the host root-filesystem row.
const GIB: u64 = 1_073_741_824;

/// One labelled line of the chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainRow {
    /// The row's label (what part of the chain it is).
    pub label: String,
    /// The row's detail, taken from the read's own fields.
    pub detail: String,
}

impl ChainRow {
    fn new(label: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            detail: detail.into(),
        }
    }

    /// The one-line rendering the panel draws under its `UiKey`.
    pub fn line(&self) -> String {
        format!("{} - {}", self.label, self.detail)
    }
}

/// The first 8 characters of an id (the full id stays in the record).
pub fn short(id: &str) -> &str {
    id.get(..8).unwrap_or(id)
}

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn integer(value: &Value, key: &str) -> Option<i64> {
    value.get(key).and_then(Value::as_i64)
}

fn unsigned(value: &Value, key: &str) -> Option<u64> {
    value.get(key).and_then(Value::as_u64)
}

fn float(value: &Value, key: &str) -> Option<f64> {
    value.get(key).and_then(Value::as_f64)
}

fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn page(value: &Value) -> &[Value] {
    value
        .get("items")
        .and_then(Value::as_array)
        .or_else(|| value.as_array())
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

/// The date part of an RFC 3339 stamp, when the read carries one.
fn date(value: &Value, key: &str) -> Option<String> {
    text(value, key).map(|stamp| match stamp.get(..10) {
        Some(day) => day.to_owned(),
        None => stamp,
    })
}

/// The server's `ops::name_of` rule: a lowercase Kubernetes-style name (`a-z`, `0-9`, `-`, `.`),
/// at most 253 characters, not starting or ending with `-` or `.`. Returns the trimmed name, or
/// `None` when a hostile or malformed host or unit value must not be sent: the panel calls
/// [`valid_name`] before it requests `ops.host_status`, `ops.host_logs` or `ops.host_metrics`.
pub fn valid_name(value: &str) -> Option<&str> {
    let name = value.trim();
    let ok = !name.is_empty()
        && name.len() <= MAX_NAME
        && name.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '-'
                || character == '.'
        })
        && !name.starts_with(['-', '.'])
        && !name.ends_with(['-', '.']);
    ok.then_some(name)
}

/// Up to five newest rows of `runs.list` (newest first): the first row is the selected run the
/// screen's `runs.get` pointer follows (`@<index>:/items/0/id`).
pub fn run_rows(runs: &Value) -> Vec<ChainRow> {
    page(runs)
        .iter()
        .filter_map(|run| {
            let id = text(run, "id")?;
            let status = text(run, "status")?;
            let mut detail = status;
            if let Some(attempt) = integer(run, "attempt") {
                detail.push_str(&format!(" - attempt {attempt}"));
            }
            if let Some(card) = text(run, "card_id") {
                detail.push_str(&format!(" - card {}", short(&card)));
            }
            Some(ChainRow::new(format!("Run {}", short(&id)), detail))
        })
        .take(5)
        .collect()
}

/// The selected run from `runs.get`'s `RunGetOut`: the run itself, its driving job, its process
/// and the recorded step count.
pub fn run_detail_rows(detail: &Value) -> Vec<ChainRow> {
    let Some(run) = detail.get("run").filter(|run| run.is_object()) else {
        return Vec::new();
    };
    let (Some(id), Some(status)) = (text(run, "id"), text(run, "status")) else {
        return Vec::new();
    };
    let mut row = format!("{} - {status}", short(&id));
    if let Some(attempt) = integer(run, "attempt") {
        row.push_str(&format!(" - attempt {attempt}"));
    }
    if let Some(card) = text(run, "card_id") {
        row.push_str(&format!(" - card {}", short(&card)));
    }
    if let Some(executor) = text(run, "executor_kind") {
        row.push_str(&format!(" - executor {executor}"));
    }
    let mut rows = vec![ChainRow::new("Run", row)];
    if let Some(job) = detail.get("job").filter(|job| job.is_object())
        && let (Some(job_id), Some(kind), Some(status)) =
            (text(job, "id"), text(job, "kind"), text(job, "status"))
    {
        let mut detail = format!("{} - {kind} - {status}", short(&job_id));
        if let Some(attempts) = integer(job, "attempts") {
            detail.push_str(&format!(" - attempts {attempts}"));
        }
        rows.push(ChainRow::new("Run job", detail));
    }
    if let Some(process) = detail.get("process").filter(|process| process.is_object())
        && let (Some(process_id), Some(title)) = (text(process, "id"), text(process, "title"))
    {
        rows.push(ChainRow::new(
            "Process",
            format!("{title} - {}", short(&process_id)),
        ));
    }
    if let Some(steps) = detail.get("steps").and_then(Value::as_array) {
        rows.push(ChainRow::new("Steps", format!("{} recorded", steps.len())));
    }
    rows
}

/// Up to ten jobs of the durable queue (`jobs.list`): the kind, status, attempts and job id.
pub fn job_rows(jobs: &Value) -> Vec<ChainRow> {
    page(jobs)
        .iter()
        .filter_map(|job| {
            let (Some(id), Some(kind), Some(status)) =
                (text(job, "id"), text(job, "kind"), text(job, "status"))
            else {
                return None;
            };
            let mut detail = status;
            if let Some(attempts) = integer(job, "attempts") {
                let max = integer(job, "max_attempts").unwrap_or(attempts);
                detail.push_str(&format!(" - attempts {attempts}/{max}"));
            }
            detail.push_str(&format!(" - job {}", short(&id)));
            Some(ChainRow::new(kind, detail))
        })
        .take(10)
        .collect()
}

/// `workers.list`: the durable queue's buckets and the registered hosts with their allowlisted
/// units. A bucket or host with missing fields is skipped; a host whose name fails
/// [`valid_name`] is refused rather than rendered.
pub fn worker_rows(workers: &Value) -> Vec<ChainRow> {
    if !workers.is_object() {
        return Vec::new();
    }
    let mut rows = Vec::new();
    for bucket in list(workers, "queue").iter().take(20) {
        let (Some(kind), Some(status), Some(count)) = (
            text(bucket, "kind"),
            text(bucket, "status"),
            integer(bucket, "count"),
        ) else {
            continue;
        };
        rows.push(ChainRow::new(
            format!("Queue {kind}"),
            format!("{status} - {count} jobs"),
        ));
    }
    for host in list(workers, "hosts").iter().take(10) {
        let Some(name) = host
            .get("name")
            .and_then(Value::as_str)
            .and_then(valid_name)
        else {
            continue;
        };
        let Some(mechanism) = text(host, "mechanism") else {
            continue;
        };
        let mut detail = mechanism;
        if let Some(role) = text(host, "role") {
            detail.push_str(&format!(" - {role}"));
        }
        let units: Vec<&str> = host
            .get("units")
            .and_then(Value::as_array)
            .map(|units| units.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        if !units.is_empty() {
            detail.push_str(&format!(" - units {}", units.join(", ")));
        }
        if let Some(enabled) = host.get("enabled").and_then(Value::as_bool) {
            detail.push_str(if enabled { " - enabled" } else { " - disabled" });
        }
        rows.push(ChainRow::new(format!("Host {name}"), detail));
    }
    rows
}

/// The named host and unit the host reads address, resolved from `workers.list`'s first host
/// and its first allowlisted unit. Every name is checked with [`valid_name`] before the panel
/// sends any `ops.host_*` request: a missing registry row, missing unit or hostile name yields a
/// typed target the panel renders as an honest refusal and never turns into a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostTarget {
    /// A validated host and unit the host reads may address.
    HostUnit {
        /// The validated host name.
        host: String,
        /// The validated unit name.
        unit: String,
    },
    /// `workers.list` answered with an empty host registry.
    NoRegisteredHost,
    /// The first host's name fails [`valid_name`] and is refused before any request.
    InvalidHost,
    /// The first host has no allowlisted unit.
    NoUnit {
        /// The validated host name.
        host: String,
    },
    /// The first host's first unit fails [`valid_name`] and is refused before any request.
    InvalidUnit {
        /// The validated host name.
        host: String,
    },
}

impl HostTarget {
    /// The labelled row for the target, rendered under `rack.host.target`.
    pub fn row(&self) -> ChainRow {
        match self {
            Self::HostUnit { host, unit } => ChainRow::new("Host target", format!("{host}/{unit}")),
            Self::NoRegisteredHost => ChainRow::new("Host target", "no registered host"),
            Self::InvalidHost => ChainRow::new("Host target", "refused - invalid host name"),
            Self::NoUnit { host } => {
                ChainRow::new("Host target", format!("{host} - no allowlisted unit"))
            }
            Self::InvalidUnit { host } => ChainRow::new(
                "Host target",
                format!("{host} - refused - invalid unit name"),
            ),
        }
    }

    /// The validated host and unit when the host reads may be requested.
    pub fn host_unit(&self) -> Option<(&str, &str)> {
        match self {
            Self::HostUnit { host, unit } => Some((host.as_str(), unit.as_str())),
            _ => None,
        }
    }
}

/// Resolves the host reads' target from `workers.list`; `None` when the output is not an object
/// or carries no `hosts` array at all (malformed, never a fabricated "no host").
pub fn host_target(workers: &Value) -> Option<HostTarget> {
    if !workers.is_object() {
        return None;
    }
    let hosts = workers.get("hosts")?.as_array()?;
    let Some(first) = hosts.first() else {
        return Some(HostTarget::NoRegisteredHost);
    };
    let Some(raw_name) = first.get("name").and_then(Value::as_str) else {
        return Some(HostTarget::NoRegisteredHost);
    };
    let Some(host) = valid_name(raw_name) else {
        return Some(HostTarget::InvalidHost);
    };
    let raw_unit = first
        .get("units")
        .and_then(Value::as_array)
        .and_then(|units| units.first())
        .and_then(Value::as_str);
    let Some(raw_unit) = raw_unit else {
        return Some(HostTarget::NoUnit {
            host: host.to_owned(),
        });
    };
    let Some(unit) = valid_name(raw_unit) else {
        return Some(HostTarget::InvalidUnit {
            host: host.to_owned(),
        });
    };
    Some(HostTarget::HostUnit {
        host: host.to_owned(),
        unit: unit.to_owned(),
    })
}

/// The host target row(s) for `workers.list`.
pub fn host_target_rows(workers: &Value) -> Vec<ChainRow> {
    host_target(workers)
        .map(|target| vec![target.row()])
        .unwrap_or_default()
}

/// `ops.stack`: the app, the tier, the pod section state verbatim (namespace and pod rows only
/// when the state is `ok`) and the stack's dependency summary. A section whose required fields
/// are absent yields no row.
pub fn stack_rows(stack: &Value) -> Vec<ChainRow> {
    if !stack.is_object() {
        return Vec::new();
    }
    let mut rows = Vec::new();
    if let Some(app) = stack.get("app").filter(|app| app.is_object())
        && let (Some(name), Some(version), Some(status)) =
            (text(app, "name"), text(app, "version"), text(app, "status"))
    {
        let mut detail = format!("{name} {version} - {status}");
        if let Some(sha) = text(app, "git_sha") {
            detail.push_str(&format!(" - sha {}", short(&sha)));
        }
        rows.push(ChainRow::new("App", detail));
    }
    if let Some(tier) = text(stack, "tier") {
        let detail = match date(stack, "checked_at") {
            Some(checked) => format!("{tier} - checked {checked}"),
            None => tier,
        };
        rows.push(ChainRow::new("Tier", detail));
    }
    if let Some(pods) = stack.get("pods").filter(|pods| pods.is_object())
        && let Some(state) = text(pods, "state")
    {
        if state == "ok" {
            let items = pods
                .get("items")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let count = integer(pods, "count")
                .map(|count| count.max(0) as usize)
                .unwrap_or(items.len());
            let namespace = text(pods, "namespace");
            let detail = match &namespace {
                Some(namespace) => format!("ok - namespace {namespace} - {count} pods"),
                None => format!("ok - {count} pods"),
            };
            rows.push(ChainRow::new("Pods", detail));
            for item in items.iter().take(10) {
                let name = item
                    .pointer("/metadata/name")
                    .and_then(Value::as_str)
                    .or_else(|| item.get("name").and_then(Value::as_str));
                let phase = item
                    .pointer("/status/phase")
                    .and_then(Value::as_str)
                    .or_else(|| item.get("phase").and_then(Value::as_str));
                if let Some(name) = name {
                    rows.push(ChainRow::new(
                        "Pod",
                        format!("{name} - {}", phase.unwrap_or("phase unknown")),
                    ));
                }
            }
        } else {
            let detail = match text(pods, "reason") {
                Some(reason) => format!("{state} - {reason}"),
                None => state,
            };
            rows.push(ChainRow::new("Pods", detail));
        }
    }
    if let Some(dependencies) = stack
        .get("dependencies")
        .filter(|dependencies| dependencies.is_object())
        && let Some(tier) = text(dependencies, "tier")
    {
        let checked = date(dependencies, "checked_at")
            .map(|checked| format!(" - checked {checked}"))
            .unwrap_or_default();
        let detail = if let Some(summary) = dependencies
            .get("summary")
            .filter(|summary| summary.is_object())
        {
            match (
                integer(summary, "up"),
                integer(summary, "down"),
                integer(summary, "total"),
            ) {
                (Some(up), Some(down), Some(total)) => Some(format!(
                    "{tier} - {up} up, {down} down, {total} total{checked}"
                )),
                _ => None,
            }
        } else {
            dependencies
                .get("dependencies")
                .and_then(Value::as_array)
                .map(|list| format!("{tier} - {} probed{checked}", list.len()))
        };
        if let Some(detail) = detail {
            rows.push(ChainRow::new("Stack dependencies", detail));
        }
    }
    rows
}

/// `ops.dependency_health`: the tier, the tenant summary or the platform probed count, and each
/// probed dependency with its state and refusal reason verbatim. An output without a tier and
/// without either a complete summary or a dependency array yields no row.
pub fn dependency_rows(dependencies: &Value) -> Vec<ChainRow> {
    if !dependencies.is_object() {
        return Vec::new();
    }
    let Some(tier) = text(dependencies, "tier") else {
        return Vec::new();
    };
    let checked = date(dependencies, "checked_at")
        .map(|checked| format!(" - checked {checked}"))
        .unwrap_or_default();
    let head = if let Some(summary) = dependencies
        .get("summary")
        .filter(|summary| summary.is_object())
    {
        match (
            integer(summary, "up"),
            integer(summary, "down"),
            integer(summary, "total"),
        ) {
            (Some(up), Some(down), Some(total)) => {
                format!("{tier} - {up} up, {down} down, {total} total{checked}")
            }
            _ => return Vec::new(),
        }
    } else if let Some(rows) = dependencies.get("dependencies").and_then(Value::as_array) {
        format!("{tier} - {} probed{checked}", rows.len())
    } else {
        return Vec::new();
    };
    let mut out = vec![ChainRow::new("Dependencies", head)];
    for dependency in list(dependencies, "dependencies").iter().take(20) {
        let (Some(key), Some(status)) = (text(dependency, "key"), text(dependency, "status"))
        else {
            continue;
        };
        let mut detail = status;
        if let Some(kind) = text(dependency, "kind") {
            detail.push_str(&format!(" - {kind}"));
        }
        if let Some(reason) = text(dependency, "reason") {
            detail.push_str(&format!(" - {reason}"));
        }
        out.push(ChainRow::new(format!("Dep {key}"), detail));
    }
    out
}

/// `ops.host_status`: the validated host/unit, its mechanism and the agent's state word and
/// detail. A hostile or malformed host or unit yields no row.
pub fn host_status_rows(status: &Value) -> Vec<ChainRow> {
    let Some(host) = status
        .get("host")
        .and_then(Value::as_str)
        .and_then(valid_name)
    else {
        return Vec::new();
    };
    let Some(unit) = status
        .get("unit")
        .and_then(Value::as_str)
        .and_then(valid_name)
    else {
        return Vec::new();
    };
    let Some(state) = text(status, "state") else {
        return Vec::new();
    };
    let mut detail = format!("{host}/{unit}");
    if let Some(mechanism) = text(status, "mechanism") {
        detail.push_str(&format!(" - {mechanism}"));
    }
    detail.push_str(&format!(" - {state}"));
    if let Some(detail_text) = text(status, "detail") {
        detail.push_str(&format!(" - {detail_text}"));
    }
    vec![ChainRow::new("Host status", detail)]
}

/// `ops.host_logs`: the validated host/unit, the requested line count and the last non-empty
/// line of the tail (bounded to 80 characters; the full tail stays on the read). A response
/// without the log text or the line count yields no row.
pub fn host_log_rows(logs: &Value) -> Vec<ChainRow> {
    let Some(host) = logs
        .get("host")
        .and_then(Value::as_str)
        .and_then(valid_name)
    else {
        return Vec::new();
    };
    let Some(unit) = logs
        .get("unit")
        .and_then(Value::as_str)
        .and_then(valid_name)
    else {
        return Vec::new();
    };
    let (Some(lines), Some(body)) = (
        integer(logs, "lines"),
        logs.get("log").and_then(Value::as_str),
    ) else {
        return Vec::new();
    };
    let last = body
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .map(str::trim)
        .unwrap_or("empty");
    let last: String = last.chars().take(80).collect();
    vec![ChainRow::new(
        "Host logs",
        format!("{host}/{unit} - {lines} lines - last {last}"),
    )]
}

/// `ops.host_metrics`: the validated host's CPU load and cores, memory in MiB and the root
/// filesystem in GiB. A response missing any measured field yields no row.
pub fn host_metrics_rows(metrics: &Value) -> Vec<ChainRow> {
    let Some(host) = metrics
        .get("host")
        .and_then(Value::as_str)
        .and_then(valid_name)
    else {
        return Vec::new();
    };
    let Some(cpu) = metrics.get("cpu").filter(|value| value.is_object()) else {
        return Vec::new();
    };
    let Some(memory) = metrics.get("memory").filter(|value| value.is_object()) else {
        return Vec::new();
    };
    let Some(disk) = metrics.get("disk").filter(|value| value.is_object()) else {
        return Vec::new();
    };
    let (
        Some(load),
        Some(cores),
        Some(memory_total),
        Some(memory_used),
        Some(mount),
        Some(disk_total),
        Some(disk_used),
    ) = (
        float(cpu, "load_1"),
        unsigned(cpu, "cores"),
        unsigned(memory, "total_bytes"),
        unsigned(memory, "used_bytes"),
        text(disk, "mount"),
        unsigned(disk, "total_bytes"),
        unsigned(disk, "used_bytes"),
    )
    else {
        return Vec::new();
    };
    let detail = format!(
        "{host} - load {load:.2} on {cores} cores - memory {} / {} MiB - disk {} {} / {} GiB",
        memory_used / MIB,
        memory_total / MIB,
        mount,
        disk_used / GIB,
        disk_total / GIB,
    );
    vec![ChainRow::new("Host metrics", detail)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_selected_run_and_its_job_process_and_steps_are_read() {
        let runs = json!({
            "items": [
                {
                    "id": "12345678-aaaa-4bbb-8ccc-000000000001",
                    "status": "running",
                    "attempt": 2,
                    "card_id": "card-123456789"
                },
                {
                    "id": "abcdef12-bbbb-4bbb-8ccc-000000000002",
                    "status": "succeeded",
                    "attempt": 1
                }
            ]
        });
        let lines: Vec<String> = run_rows(&runs).iter().map(ChainRow::line).collect();
        assert_eq!(
            lines,
            [
                "Run 12345678 - running - attempt 2 - card card-123",
                "Run abcdef12 - succeeded - attempt 1",
            ]
        );

        let detail = json!({
            "run": {
                "id": "12345678-aaaa-4bbb-8ccc-000000000001",
                "status": "running",
                "attempt": 2,
                "card_id": "card-123456789",
                "executor_kind": "agent"
            },
            "job": {
                "id": "job-123456789",
                "kind": "run.execute",
                "status": "running",
                "attempts": 1
            },
            "process": { "id": "proc-123456789", "title": "Delivery" },
            "steps": [{}, {}]
        });
        let lines: Vec<String> = run_detail_rows(&detail)
            .iter()
            .map(ChainRow::line)
            .collect();
        assert_eq!(
            lines,
            [
                "Run - 12345678 - running - attempt 2 - card card-123 - executor agent",
                "Run job - job-1234 - run.execute - running - attempts 1",
                "Process - Delivery - proc-123",
                "Steps - 2 recorded",
            ]
        );
    }

    #[test]
    fn the_service_queue_jobs_and_workers_are_read() {
        let jobs = json!({
            "items": [
                {
                    "id": "job-abcdef123",
                    "kind": "run.execute",
                    "status": "pending",
                    "attempts": 0,
                    "max_attempts": 3
                }
            ],
            "next_cursor": null
        });
        assert_eq!(
            job_rows(&jobs)[0].line(),
            "run.execute - pending - attempts 0/3 - job job-abcd"
        );

        let workers = json!({
            "queue": [
                { "kind": "run.execute", "status": "pending", "count": 4 }
            ],
            "hosts": [
                {
                    "name": "rack-01",
                    "role": "CI node",
                    "mechanism": "systemctl",
                    "units": ["conveyor-agent", "runner"],
                    "enabled": true
                },
                {
                    "name": "HP2",
                    "role": "bogus",
                    "mechanism": "systemctl",
                    "units": ["x"],
                    "enabled": true
                }
            ]
        });
        let lines: Vec<String> = worker_rows(&workers).iter().map(ChainRow::line).collect();
        assert_eq!(
            lines,
            [
                "Queue run.execute - pending - 4 jobs",
                "Host rack-01 - systemctl - CI node - units conveyor-agent, runner - enabled",
            ]
        );
        assert_eq!(
            host_target(&workers),
            Some(HostTarget::HostUnit {
                host: "rack-01".to_owned(),
                unit: "conveyor-agent".to_owned(),
            })
        );
        assert_eq!(
            host_target_rows(&workers)[0].line(),
            "Host target - rack-01/conveyor-agent"
        );
        assert_eq!(
            host_target(&workers).and_then(|target| target
                .host_unit()
                .map(|(host, unit)| format!("{host}/{unit}"))),
            Some("rack-01/conveyor-agent".to_owned())
        );
    }

    #[test]
    fn the_host_target_refuses_a_hostile_or_missing_name() {
        assert_eq!(host_target(&json!({})), None);
        assert!(host_target_rows(&json!({})).is_empty());
        assert_eq!(
            host_target(&json!({"hosts": []})),
            Some(HostTarget::NoRegisteredHost)
        );
        assert_eq!(
            host_target_rows(&json!({"hosts": []}))[0].line(),
            "Host target - no registered host"
        );
        let invalid_host = json!({"hosts": [{"name": "../evil", "units": ["conveyor-agent"]}]});
        assert_eq!(host_target(&invalid_host), Some(HostTarget::InvalidHost));
        assert!(host_target(&invalid_host).is_some_and(|target| target.host_unit().is_none()));
        assert_eq!(
            host_target_rows(&invalid_host)[0].line(),
            "Host target - refused - invalid host name"
        );
        let invalid_unit = json!({"hosts": [{"name": "rack-01", "units": ["../evil"]}]});
        assert_eq!(
            host_target(&invalid_unit),
            Some(HostTarget::InvalidUnit {
                host: "rack-01".to_owned(),
            })
        );
        assert!(host_target(&invalid_unit).is_some_and(|target| target.host_unit().is_none()));
        assert_eq!(
            host_target_rows(&invalid_unit)[0].line(),
            "Host target - rack-01 - refused - invalid unit name"
        );
        assert_eq!(
            host_target_rows(&json!({"hosts": [{"name": "rack-01", "units": []}]}))[0].line(),
            "Host target - rack-01 - no allowlisted unit"
        );
    }

    #[test]
    fn the_stack_reports_withheld_and_ok_pod_sections_verbatim() {
        let withheld = json!({
            "tier": "tenant",
            "checked_at": "2026-12-25T10:00:00Z",
            "app": {
                "name": "conveyor",
                "version": "0.1.0",
                "git_sha": "abcdef1234567890",
                "status": "up"
            },
            "pods": {
                "state": "withheld",
                "reason": "no cluster credential in this process",
                "items": []
            },
            "dependencies": {
                "tier": "tenant",
                "checked_at": "2026-12-25T10:00:00Z",
                "dependencies": [],
                "summary": { "up": 2, "down": 1, "total": 3 }
            }
        });
        let lines: Vec<String> = stack_rows(&withheld).iter().map(ChainRow::line).collect();
        assert_eq!(
            lines,
            [
                "App - conveyor 0.1.0 - up - sha abcdef12",
                "Tier - tenant - checked 2026-12-25",
                "Pods - withheld - no cluster credential in this process",
                "Stack dependencies - tenant - 2 up, 1 down, 3 total - checked 2026-12-25",
            ]
        );

        let ok = json!({
            "tier": "platform",
            "checked_at": "2026-12-25T10:00:00Z",
            "app": { "name": "conveyor", "version": "0.1.0", "status": "up" },
            "pods": {
                "state": "ok",
                "namespace": "conveyor",
                "count": 2,
                "items": [
                    { "metadata": { "name": "conveyor-abc" }, "status": { "phase": "Running" } },
                    { "metadata": { "name": "conveyor-def" }, "status": { "phase": "Pending" } }
                ]
            },
            "dependencies": {
                "tier": "platform",
                "checked_at": "2026-12-25T10:00:00Z",
                "dependencies": [
                    { "key": "postgres", "kind": "tcp", "status": "up", "checked_at": "2026-12-25T10:00:00Z" }
                ]
            }
        });
        let lines: Vec<String> = stack_rows(&ok).iter().map(ChainRow::line).collect();
        assert_eq!(
            lines,
            [
                "App - conveyor 0.1.0 - up",
                "Tier - platform - checked 2026-12-25",
                "Pods - ok - namespace conveyor - 2 pods",
                "Pod - conveyor-abc - Running",
                "Pod - conveyor-def - Pending",
                "Stack dependencies - platform - 1 probed - checked 2026-12-25",
            ]
        );

        // An unavailable section keeps its reason and never leaks a namespace or item list.
        let unavailable = json!({
            "tier": "platform",
            "pods": {
                "state": "unavailable",
                "reason": "the Kubernetes API timed out",
                "namespace": "conveyor",
                "items": [{ "metadata": { "name": "should-not-render" } }]
            }
        });
        let lines: Vec<String> = stack_rows(&unavailable)
            .iter()
            .map(ChainRow::line)
            .collect();
        assert_eq!(
            lines,
            [
                "Tier - platform",
                "Pods - unavailable - the Kubernetes API timed out"
            ]
        );
        assert!(
            lines
                .iter()
                .all(|line| !line.contains("namespace conveyor"))
        );

        // Without a tier the pod section stands alone; the namespace and items stay hidden.
        let unavailable_without_tier = json!({
            "pods": {
                "state": "unavailable",
                "reason": "the Kubernetes API timed out",
                "namespace": "conveyor",
                "items": [{ "metadata": { "name": "should-not-render" } }]
            }
        });
        let lines: Vec<String> = stack_rows(&unavailable_without_tier)
            .iter()
            .map(ChainRow::line)
            .collect();
        assert_eq!(lines, ["Pods - unavailable - the Kubernetes API timed out"]);
    }

    #[test]
    fn the_dependencies_are_read_at_both_tiers() {
        let platform = json!({
            "tier": "platform",
            "checked_at": "2026-12-25T10:00:00Z",
            "dependencies": [
                { "key": "postgres", "kind": "tcp", "status": "up", "checked_at": "2026-12-25T10:00:00Z" },
                {
                    "key": "minio",
                    "kind": "http",
                    "status": "down",
                    "checked_at": "2026-12-25T10:00:00Z",
                    "reason": "connection refused"
                }
            ]
        });
        let lines: Vec<String> = dependency_rows(&platform)
            .iter()
            .map(ChainRow::line)
            .collect();
        assert_eq!(
            lines,
            [
                "Dependencies - platform - 2 probed - checked 2026-12-25",
                "Dep postgres - up - tcp",
                "Dep minio - down - http - connection refused",
            ]
        );

        let tenant = json!({
            "tier": "tenant",
            "checked_at": "2026-12-25T10:00:00Z",
            "dependencies": [],
            "summary": { "up": 1, "down": 0, "total": 1 }
        });
        let lines: Vec<String> = dependency_rows(&tenant)
            .iter()
            .map(ChainRow::line)
            .collect();
        assert_eq!(
            lines,
            ["Dependencies - tenant - 1 up, 0 down, 1 total - checked 2026-12-25"]
        );
    }

    #[test]
    fn the_host_reads_render_only_validated_names() {
        let status = json!({
            "host": "rack-01",
            "unit": "conveyor-agent",
            "mechanism": "systemctl",
            "state": "active",
            "detail": "pid 1234"
        });
        assert_eq!(
            host_status_rows(&status)[0].line(),
            "Host status - rack-01/conveyor-agent - systemctl - active - pid 1234"
        );

        let logs = json!({
            "host": "rack-01",
            "unit": "conveyor-agent",
            "mechanism": "systemctl",
            "lines": 50,
            "log": "booting\nready now\n\n"
        });
        assert_eq!(
            host_log_rows(&logs)[0].line(),
            "Host logs - rack-01/conveyor-agent - 50 lines - last ready now"
        );

        let metrics = json!({
            "host": "rack-01",
            "mechanism": "systemctl",
            "cpu": { "load_1": 1.5, "load_5": 1.0, "load_15": 0.5, "cores": 8 },
            "memory": { "total_bytes": 8_589_934_592_u64, "used_bytes": 2_147_483_648_u64 },
            "disk": {
                "mount": "/",
                "total_bytes": 107_374_182_400_u64,
                "used_bytes": 21_474_836_480_u64,
                "available_bytes": 85_899_345_920_u64
            },
            "captured_at_unix_ms": 1
        });
        assert_eq!(
            host_metrics_rows(&metrics)[0].line(),
            "Host metrics - rack-01 - load 1.50 on 8 cores - memory 2048 / 8192 MiB - disk / 20 / 100 GiB"
        );

        // A hostile or malformed name yields no row rather than being rendered.
        let hostile = json!({
            "host": "rack-01; reboot",
            "unit": "conveyor-agent",
            "mechanism": "systemctl",
            "state": "active",
            "detail": "pid 1234"
        });
        assert!(host_status_rows(&hostile).is_empty());
        let mut bad_metrics = metrics.clone();
        bad_metrics["host"] = json!("-rack-01");
        assert!(host_metrics_rows(&bad_metrics).is_empty());
        let mut bad_logs = logs.clone();
        bad_logs["unit"] = json!("conveyor agent");
        assert!(host_log_rows(&bad_logs).is_empty());

        assert_eq!(valid_name(" rack-01 "), Some("rack-01"));
        assert_eq!(valid_name("api.service-1"), Some("api.service-1"));
        assert_eq!(valid_name(""), None);
        assert_eq!(valid_name("-leading"), None);
        assert_eq!(valid_name("trailing."), None);
        assert_eq!(valid_name("Upper"), None);
        assert_eq!(valid_name("a/b"), None);
        assert_eq!(valid_name(&"a".repeat(254)), None);
    }

    #[test]
    fn malformed_outputs_yield_no_rows_instead_of_panicking() {
        let junk = json!("not an object");
        assert!(run_rows(&junk).is_empty());
        assert!(run_detail_rows(&junk).is_empty());
        assert!(job_rows(&junk).is_empty());
        assert!(worker_rows(&junk).is_empty());
        assert!(host_target(&junk).is_none());
        assert!(host_target_rows(&junk).is_empty());
        assert!(stack_rows(&junk).is_empty());
        assert!(dependency_rows(&junk).is_empty());
        assert!(host_status_rows(&junk).is_empty());
        assert!(host_log_rows(&junk).is_empty());
        assert!(host_metrics_rows(&junk).is_empty());

        let empty = json!({});
        assert!(run_rows(&empty).is_empty());
        assert!(run_detail_rows(&empty).is_empty());
        assert!(job_rows(&empty).is_empty());
        assert!(worker_rows(&empty).is_empty());
        assert!(host_target(&empty).is_none());
        assert!(host_target_rows(&empty).is_empty());
        assert!(stack_rows(&empty).is_empty());
        assert!(dependency_rows(&empty).is_empty());
        assert!(host_status_rows(&empty).is_empty());
        assert!(host_log_rows(&empty).is_empty());
        assert!(host_metrics_rows(&empty).is_empty());

        // An object present with its required fields missing never fabricates a default row.
        assert!(run_rows(&json!({"items": [{"status": "running"}]})).is_empty());
        assert!(run_rows(&json!({"items": [{"id": "run-1"}]})).is_empty());
        assert!(run_detail_rows(&json!({"run": {"id": "run-1"}})).is_empty());
        assert!(job_rows(&json!({"items": [{"kind": "run.execute"}]})).is_empty());
        assert!(job_rows(&json!({"items": [{"id": "job-1"}]})).is_empty());
        assert!(worker_rows(&json!({"queue": [{"kind": "run.execute"}]})).is_empty());
        assert!(worker_rows(&json!({"hosts": [{"name": "rack-01", "units": ["u"]}]})).is_empty());
        assert!(stack_rows(&json!({"pods": {}})).is_empty());
        assert!(stack_rows(&json!({"dependencies": {}})).is_empty());
        assert!(stack_rows(&json!({"app": {"name": "conveyor"}})).is_empty());
        assert!(
            stack_rows(&json!({"dependencies": {"tier": "tenant", "summary": {"up": 1}}}))
                .is_empty()
        );
        assert!(dependency_rows(&json!({"tier": "tenant"})).is_empty());
        assert!(dependency_rows(&json!({"summary": {"up": 1, "down": 0, "total": 1}})).is_empty());
        assert!(dependency_rows(&json!({"tier": "tenant", "summary": {"up": 1}})).is_empty());
        assert!(host_status_rows(&json!({"host": "rack-01", "unit": "conveyor-agent"})).is_empty());
        assert!(host_log_rows(&json!({"host": "rack-01", "unit": "conveyor-agent"})).is_empty());
        assert!(host_metrics_rows(&json!({"host": "rack-01", "cpu": {}})).is_empty());
    }
}
