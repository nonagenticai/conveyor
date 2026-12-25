//! The runtime rack chain panel (#3683 BGG.26).
//!
//! Draws the read-only chain on the `/operations` and `/platform` screens from the settled
//! directly-callable reads: the run (`runs.list`, `runs.get`), the service queue (`jobs.list`,
//! `workers.list`), the app and dependency health (`ops.stack`, `ops.dependency_health`) and the
//! host reads (`ops.host_status`, `ops.host_logs`, `ops.host_metrics`). The cluster-only
//! `ops.k8s_*` reads are never called: a direct caller is refused `403 internal_action`. Each
//! section shows loading, the denied state, the server's refusal verbatim or its rows; a denied
//! or failed read never hides the granted sections.

use bevy::prelude::*;
use serde_json::Value;

use crate::destinations::state::{self, ReadStatus};
use crate::model::rack_chain::{self, ChainRow};
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::tokens::Tokens;

/// The chain reads, named as the catalog's `ReadSpec.action` names them.
const RUNS: &str = "runs.list";
const RUN: &str = "runs.get";
const JOBS: &str = "jobs.list";
const WORKERS: &str = "workers.list";
const STACK: &str = "ops.stack";
const DEPENDENCIES: &str = "ops.dependency_health";
const HOST_STATUS: &str = "ops.host_status";
const HOST_LOGS: &str = "ops.host_logs";
const HOST_METRICS: &str = "ops.host_metrics";

/// The most rows one section draws.
const MAX_SECTION_ROWS: usize = 20;

/// The status of a chain read by action name; `None` when the open screen does not carry it.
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
    commands.entity(entity).insert(UiKey::new(key));
    entity
}

/// Draws one read's settled state under `key`: loading, denied, the refusal verbatim, an empty
/// note or one line per row.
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
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.loading"),
                "Reading…",
                TextRole::Hint,
            );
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
            let rows = parse(&value);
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
                line(
                    commands,
                    parent,
                    tokens,
                    &format!("{key}.{index}"),
                    row.line(),
                    TextRole::Body,
                );
            }
        }
    }
}

/// Draws the chain from the open screen's reads.
pub(super) fn spawn(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    line(
        commands,
        parent,
        tokens,
        "rack.heading",
        "Runtime rack chain",
        TextRole::Label,
    );
    line(
        commands,
        parent,
        tokens,
        "rack.cluster",
        "Read-only chain over directly callable reads. Cluster-only ops.k8s_* reads are dispatched through tools.call under a run's binding and are not called here.",
        TextRole::Hint,
    );

    line(
        commands,
        parent,
        tokens,
        "rack.run.heading",
        "Run",
        TextRole::Subtitle,
    );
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

    line(
        commands,
        parent,
        tokens,
        "rack.queue.heading",
        "Service queue",
        TextRole::Subtitle,
    );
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
    draw(
        commands,
        parent,
        tokens,
        "rack.host.target",
        read_status(WORKERS),
        rack_chain::host_target_rows,
    );

    line(
        commands,
        parent,
        tokens,
        "rack.stack.heading",
        "App and dependencies",
        TextRole::Subtitle,
    );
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

    line(
        commands,
        parent,
        tokens,
        "rack.host.heading",
        "Host",
        TextRole::Subtitle,
    );
    draw(
        commands,
        parent,
        tokens,
        "rack.host.status",
        read_status(HOST_STATUS),
        rack_chain::host_status_rows,
    );
    draw(
        commands,
        parent,
        tokens,
        "rack.host.logs",
        read_status(HOST_LOGS),
        rack_chain::host_log_rows,
    );
    draw(
        commands,
        parent,
        tokens,
        "rack.host.metrics",
        read_status(HOST_METRICS),
        rack_chain::host_metrics_rows,
    );
}
