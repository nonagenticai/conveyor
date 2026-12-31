//! The runtime rack chain panel (#3683 BGG.26).
//!
//! Draws the read-only chain on the `/operations` and `/platform` screens from the settled
//! directly-callable reads: the run (`runs.list`, `runs.get`), the service queue (`jobs.list`,
//! `workers.list`), the app and dependency health (`ops.stack`, `ops.dependency_health`) and the
//! host reads (`ops.host_status`, `ops.host_logs`, `ops.host_metrics`). The host reads are
//! requested here rather than through the catalog: their host and unit are resolved from
//! `workers.list`, checked with [`rack_chain::valid_name`] against the server's own rule, and an
//! invalid name is refused before any `ops.host_*` request is sent. The cluster-only `ops.k8s_*`
//! reads are never called: a direct caller is refused `403 internal_action`. Each section shows
//! loading, the denied state, the server's refusal verbatim or its rows; a denied or failed read
//! never hides the granted sections.

mod visual;
use std::cell::RefCell;
use std::collections::BTreeMap;
use visual::Section;

use bevy::prelude::*;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::destinations::state::{self, ReadStatus};
use crate::model::rack_chain::{self, ChainRow, HostTarget};
use crate::platform::runtime;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::tokens::Tokens;

/// The chain reads, named as the catalog's `ReadSpec.action` names them (or, for the three host
/// reads, as the actions this panel requests itself).
const RUNS: &str = "runs.list";
const RUN: &str = "runs.get";
const JOBS: &str = "jobs.list";
const WORKERS: &str = "workers.list";
const STACK: &str = "ops.stack";
const DEPENDENCIES: &str = "ops.dependency_health";
const HOST_STATUS: &str = "ops.host_status";
const HOST_LOGS: &str = "ops.host_logs";
const HOST_METRICS: &str = "ops.host_metrics";

/// The trailing log lines the host log read requests.
const HOST_LINES: u32 = 50;

/// The most rows one section draws.
const MAX_SECTION_ROWS: usize = 20;

/// The status of a catalog read by action name; `None` when the open screen does not carry it.
fn read_status(action: &str) -> Option<ReadStatus> {
    let spec = state::open_spec()?;
    let index = spec.reads.iter().position(|read| read.action == action)?;
    Some(state::read_status(index))
}

fn line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    text: impl Into<String>,
    role: TextRole,
) -> Entity {
    let entity = style::spawn_line(commands, parent, tokens, role, text);
    commands.entity(entity).insert((
        UiKey::new(key),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
    if key.ends_with(".problem") || key.ends_with(".refused") {
        commands
            .entity(entity)
            .insert(TextColor(style::color(tokens.danger)));
    } else if key.ends_with(".denied") {
        commands
            .entity(entity)
            .insert(TextColor(style::color(tokens.sunset)));
    }
    entity
}

/// Draws rows under `key`, or the honest empty line when there are none.
fn draw_rows(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    rows: Vec<ChainRow>,
) {
    if rows.is_empty() {
        line(
            commands,
            parent,
            tokens,
            &format!("{key}.empty"),
            "None.",
            TextRole::Hint,
        );
        return;
    }
    for (index, row) in rows.iter().take(MAX_SECTION_ROWS).enumerate() {
        let e = line(
            commands,
            parent,
            tokens,
            &format!("{key}.{index}"),
            row.line(),
            TextRole::Body,
        );
        commands.entity(e).insert(Node {
            width: percent(100.),
            padding: UiRect::axes(px(9.), px(5.)),
            border_radius: BorderRadius::all(px(4.)),
            flex_shrink: 0.,
            ..default()
        });
        if index.is_multiple_of(2) {
            commands
                .entity(e)
                .insert(BackgroundColor(style::color(tokens.panel).with_alpha(0.43)));
        }
        if key == "rack.dependencies" && index > 0 {
            let ink = match row.detail.split(" - ").next() {
                Some("down") => tokens.danger,
                Some("up") => tokens.success,
                _ => tokens.ink,
            };
            commands.entity(e).insert(TextColor(style::color(ink)));
        }
    }
    if rows.len() > MAX_SECTION_ROWS {
        line(
            commands,
            parent,
            tokens,
            &format!("{key}.count"),
            format!("Showing {MAX_SECTION_ROWS} of {} rows", rows.len()),
            TextRole::Hint,
        );
    }
}

/// Draws one catalog read's settled state under `key`: loading, denied, the refusal verbatim,
/// an empty note or one line per row.
fn draw(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    status: Option<ReadStatus>,
    parse: impl Fn(&Value) -> Vec<ChainRow>,
) {
    let Some(status) = status else {
        return;
    };
    match status {
        ReadStatus::Idle | ReadStatus::Loading => {
            let primary = match key {
                "rack.run" => Some(RUNS),
                "rack.workers" => Some(JOBS),
                "rack.dependencies" => Some(STACK),
                _ => None,
            };
            if !matches!(
                primary.and_then(read_status),
                Some(ReadStatus::Idle | ReadStatus::Loading)
            ) {
                visual::loading(commands, parent, tokens, key);
            }
        }
        ReadStatus::Denied => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.denied"),
                "Not granted for this role.",
                TextRole::Hint,
            );
        }
        ReadStatus::Failed(problem) => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.problem"),
                problem,
                TextRole::Body,
            );
        }
        ReadStatus::Ready(value) => {
            match key {
                "rack.workers" => visual::queue(commands, parent, tokens, &value),
                "rack.runs" => visual::runs(commands, parent, tokens, &value),
                "rack.dependencies" => visual::dependencies(commands, parent, tokens, &value),
                _ => {}
            }
            draw_rows(commands, parent, tokens, key, parse(&value));
        }
    }
}

// ── the host reads: requested here, after the target names are validated ──────────────────

/// What a host-read fetch belongs to: the open path, the session, the manifest size, the
/// screen's read-request counter and the validated host and unit it addresses.
#[derive(Clone, PartialEq, Eq)]
struct Access {
    path: String,
    session: Option<(String, String)>,
    manifest: usize,
    request: u64,
    target: Option<(String, String)>,
}

impl Access {
    fn current(target: Option<(String, String)>) -> Self {
        Self {
            path: state::open_path().unwrap_or_default(),
            session: runtime::session_key(),
            manifest: runtime::manifest_len(),
            request: state::read_request(),
            target,
        }
    }
}

/// One host read's fetched state.
#[derive(Clone, Debug)]
enum HostState {
    Denied,
    Failed(String),
    Ready(Value),
}

#[derive(Default)]
struct Network {
    access: Option<Access>,
    generation: u64,
    requested: Vec<&'static str>,
    results: BTreeMap<&'static str, HostState>,
}

thread_local! {
    static NETWORK: RefCell<Network> = RefCell::new(Network::default());
}

fn with<R>(f: impl FnOnce(&mut Network) -> R) -> R {
    NETWORK.with(|network| f(&mut network.borrow_mut()))
}

/// The three host reads, in the order the section draws them.
const HOST_READS: [(&str, &str); 3] = [
    (HOST_STATUS, "rack.host.status"),
    (HOST_LOGS, "rack.host.logs"),
    (HOST_METRICS, "rack.host.metrics"),
];

/// The honest text when a host read is not available for this session.
fn host_unavailable_text() -> &'static str {
    if state::is_demo() {
        "No matching demo host sample."
    } else {
        "Not granted for this role."
    }
}

/// The input one host read takes for the validated target.
fn host_input(action: &str, host: &str, unit: &str) -> Value {
    match action {
        HOST_STATUS => json!({ "host": host, "unit": unit }),
        HOST_LOGS => json!({ "host": host, "unit": unit, "lines": HOST_LINES }),
        _ => json!({ "host": host }),
    }
}

/// Resets the host-read cache when the screen, session, manifest, read request or host target
/// changed, marks an ungranted host read denied without a request, and schedules every granted
/// host read not yet requested for the validated target.
fn prepare(
    target: Option<(&str, &str)>,
) -> (
    u64,
    Access,
    Vec<&'static str>,
    BTreeMap<&'static str, HostState>,
) {
    let target = target.map(|(host, unit)| (host.to_owned(), unit.to_owned()));
    let access = Access::current(target);
    with(|network| {
        if network.access.as_ref() != Some(&access) {
            *network = Network {
                access: Some(access.clone()),
                generation: network.generation + 1,
                requested: Vec::new(),
                results: BTreeMap::new(),
            };
        }
        let generation = network.generation;
        let mut to_fetch = Vec::new();
        if let Some((host, unit)) = &access.target {
            for (action, _) in HOST_READS {
                // Resolve only the synthetic host in the local store. A missing
                // sample must never cause a request to the platform.
                if state::is_demo() {
                    let sample = super::demo::read_output(action)
                        .and_then(|v| v.pointer("/output/items/0").cloned())
                        .filter(|v| {
                            v["host"] == host.as_str()
                                && (action == HOST_METRICS || v["unit"] == unit.as_str())
                        })
                        .map_or(HostState::Denied, HostState::Ready);
                    network.results.insert(action, sample);
                    continue;
                }
                if !runtime::granted(action) {
                    network.results.insert(action, HostState::Denied);
                    continue;
                }
                if network.requested.contains(&action) {
                    continue;
                }
                network.requested.push(action);
                to_fetch.push(action);
            }
        }
        (generation, access, to_fetch, network.results.clone())
    })
}

/// Requests one host read for the validated target; a reply for a screen, session, manifest or
/// target the player has left is discarded, and a stored reply repaints the panel once.
fn fetch_host(action: &'static str, host: String, unit: String, generation: u64, access: Access) {
    spawn_local(async move {
        if access.session.is_none() || runtime::session_key() != access.session {
            return;
        }
        // The names were validated with `valid_name` before this task was scheduled; never
        // send a request for an unvalidated host or unit.
        if rack_chain::valid_name(&host).is_none() || rack_chain::valid_name(&unit).is_none() {
            return;
        }
        let input = host_input(action, &host, &unit);
        let outcome = match runtime::invoke_action(action, input, None, None).await {
            Ok(value) => HostState::Ready(value),
            Err(problem) => HostState::Failed(problem.text()),
        };
        let stored = with(|network| {
            if network.access.as_ref() != Some(&access) || network.generation != generation {
                return false;
            }
            network.results.insert(action, outcome);
            true
        });
        if stored {
            state::touch();
        }
    });
}

/// Draws one host read's fetched state under `key`.
fn draw_host(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    outcome: Option<&HostState>,
    parse: impl Fn(&Value) -> Vec<ChainRow>,
) {
    match outcome {
        None => {}
        Some(HostState::Denied) => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.denied"),
                host_unavailable_text(),
                TextRole::Hint,
            );
        }
        Some(HostState::Failed(problem)) => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.problem"),
                problem.clone(),
                TextRole::Body,
            );
        }
        Some(HostState::Ready(value)) => {
            if key == "rack.host.metrics" {
                visual::host(commands, parent, tokens, value);
            }
            draw_rows(commands, parent, tokens, key, parse(value))
        }
    }
}

/// The honest statement when the host reads were not requested because there is no validated
/// host and unit to address.
fn refusal_text(target: Option<&HostTarget>, workers: &Option<ReadStatus>) -> String {
    match (target, workers) {
        (Some(HostTarget::InvalidHost), _) => {
            "Host name refused before any request: not a lowercase Kubernetes name.".to_owned()
        }
        (Some(HostTarget::InvalidUnit { .. }), _) => {
            "Unit name refused before any request: not a lowercase Kubernetes name.".to_owned()
        }
        (Some(HostTarget::NoUnit { host }), _) => {
            format!("No allowlisted unit for {host}; no host read was requested.")
        }
        (Some(HostTarget::NoRegisteredHost), _) => {
            "No registered host; no host read was requested.".to_owned()
        }
        // A validated target requests the host reads; it has no refusal to state.
        (Some(HostTarget::HostUnit { .. }), _) => String::new(),
        (None, Some(ReadStatus::Failed(_))) => {
            "No host read was requested: the host target read failed.".to_owned()
        }
        (None, _) => {
            "The workers read answered without a host registry; no host read was requested."
                .to_owned()
        }
    }
}

/// Draws the chain from the open screen's reads and the host reads it requests itself.
pub(super) fn spawn(commands: &mut Commands, parent: Entity, tokens: &Tokens, compact: bool) {
    let overview = visual::wrap(commands, parent, tokens);
    let heading = line(
        commands,
        overview,
        tokens,
        "rack.heading",
        "SYSTEMS",
        TextRole::Eyebrow,
    );
    commands.entity(heading).insert(Node {
        width: Val::Auto,
        ..default()
    });
    let note = line(
        commands,
        overview,
        tokens,
        "rack.cluster",
        "Read only   /   Cluster checks (ops.k8s_*) require a bound run.",
        TextRole::Hint,
    );
    commands.entity(note).insert(Node {
        width: Val::Auto,
        max_width: percent(100.),
        ..default()
    });
    let basis = if compact { percent(100.) } else { percent(47.) };
    visual::nav(commands, parent, tokens, basis);
    let grid = visual::wrap(commands, parent, tokens);
    let parent = visual::section(commands, grid, tokens, basis, Section::Runs);
    draw(
        commands,
        parent,
        tokens,
        "rack.runs",
        read_status(RUNS),
        rack_chain::run_rows,
    );
    draw(
        commands,
        parent,
        tokens,
        "rack.run",
        read_status(RUN),
        rack_chain::run_detail_rows,
    );

    let parent = visual::section(commands, grid, tokens, basis, Section::Queue);
    draw(
        commands,
        parent,
        tokens,
        "rack.jobs",
        read_status(JOBS),
        rack_chain::job_rows,
    );
    draw(
        commands,
        parent,
        tokens,
        "rack.workers",
        read_status(WORKERS),
        rack_chain::worker_rows,
    );

    let parent = visual::section(commands, grid, tokens, basis, Section::Apps);
    draw(
        commands,
        parent,
        tokens,
        "rack.stack",
        read_status(STACK),
        rack_chain::stack_rows,
    );
    draw(
        commands,
        parent,
        tokens,
        "rack.dependencies",
        read_status(DEPENDENCIES),
        rack_chain::dependency_rows,
    );

    let parent = visual::section(commands, grid, tokens, basis, Section::Host);
    let workers_status = read_status(WORKERS);
    let target = match &workers_status {
        Some(ReadStatus::Ready(value)) => rack_chain::host_target(value),
        _ => None,
    };
    draw(
        commands,
        parent,
        tokens,
        "rack.host.target",
        workers_status.clone(),
        rack_chain::host_target_rows,
    );
    let host_unit = target.as_ref().and_then(HostTarget::host_unit);
    let (generation, access, to_fetch, results) = prepare(host_unit);
    if let Some((host, unit)) = host_unit {
        for action in to_fetch {
            fetch_host(
                action,
                host.to_owned(),
                unit.to_owned(),
                generation,
                access.clone(),
            );
        }
        for (action, key) in HOST_READS {
            let parse: fn(&Value) -> Vec<ChainRow> = match action {
                HOST_STATUS => rack_chain::host_status_rows,
                HOST_LOGS => rack_chain::host_log_rows,
                _ => rack_chain::host_metrics_rows,
            };
            draw_host(commands, parent, tokens, key, results.get(action), parse);
        }
    } else {
        // No validated host and unit: no host read is requested; say why on each host key.
        match &workers_status {
            // The target card already explains that discovery is in progress.
            Some(ReadStatus::Idle | ReadStatus::Loading) | None => {}
            Some(ReadStatus::Denied) => {
                for (_, key) in HOST_READS {
                    line(
                        commands,
                        parent,
                        tokens,
                        &format!("{key}.denied"),
                        "Not granted for this role.",
                        TextRole::Hint,
                    );
                }
            }
            Some(ReadStatus::Failed(_)) | Some(ReadStatus::Ready(_)) => {
                let refusal = refusal_text(target.as_ref(), &workers_status);
                for (_, key) in HOST_READS {
                    line(
                        commands,
                        parent,
                        tokens,
                        &format!("{key}.refused"),
                        refusal.clone(),
                        TextRole::Hint,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::rack_chain::HostTarget;
    use serde_json::json;

    #[test]
    fn the_host_inputs_address_only_the_validated_target() {
        assert_eq!(
            host_input(HOST_STATUS, "rack-01", "conveyor-agent"),
            json!({ "host": "rack-01", "unit": "conveyor-agent" })
        );
        assert_eq!(
            host_input(HOST_LOGS, "rack-01", "conveyor-agent"),
            json!({ "host": "rack-01", "unit": "conveyor-agent", "lines": 50 })
        );
        assert_eq!(
            host_input(HOST_METRICS, "rack-01", "conveyor-agent"),
            json!({ "host": "rack-01" })
        );
    }

    #[test]
    fn the_refusal_names_the_invalid_name_or_missing_target() {
        let invalid_host = HostTarget::InvalidHost;
        assert!(
            refusal_text(Some(&invalid_host), &None)
                .contains("Host name refused before any request")
        );
        let invalid_unit = HostTarget::InvalidUnit {
            host: "rack-01".to_owned(),
        };
        assert!(
            refusal_text(Some(&invalid_unit), &None)
                .contains("Unit name refused before any request")
        );
        assert_eq!(invalid_unit.host_unit(), None);
        assert_eq!(
            refusal_text(Some(&HostTarget::NoRegisteredHost), &None),
            "No registered host; no host read was requested."
        );
        let validated = HostTarget::HostUnit {
            host: "rack-01".to_owned(),
            unit: "conveyor-agent".to_owned(),
        };
        assert!(refusal_text(Some(&validated), &None).is_empty());
    }
}
