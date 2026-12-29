#!/usr/bin/env bash
# conveyor#3683 — the Bevy game's runtime rack chain at HEAD.
#
# Offline acceptance harness for the @verify scenario of issue #3683:
#
# @verify=BGG.26 Runtime rack chain: the B1–B3 stations (run, svc, queue, ns, pod, node, host,
#              os) and the /operations and /platform screens render one read-only chain from a
#              work package and run (runs.list, runs.get) through the service queue (jobs.list,
#              workers.list) to the app and dependency health (ops.stack, ops.dependency_health),
#              the pod section state verbatim (ok, withheld or unavailable; namespace and items
#              only when ok) and the host reads (ops.host_status, ops.host_logs,
#              ops.host_metrics for a named host and unit); no cluster-only ops.k8s_* read is
#              offered, every write stays off the wall, the host name and unit are validated
#              before any request and every refusal is shown verbatim
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_runtime_gaps.sh [BGG.26]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.26)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.26) ;;
    *) echo "usage: $0 [BGG.26]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.26; then
  if out="$(python3 - <<'PY' 2>&1
import json, pathlib, sys

model = pathlib.Path("crates/walk-game/src/model/rack_chain.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/destinations/rack_chain.rs").read_text(errors="replace")
dest_mod = pathlib.Path("crates/walk-game/src/destinations/mod.rs").read_text(errors="replace")
screen = pathlib.Path("crates/walk-game/src/destinations/screen.rs").read_text(errors="replace")
sheet = pathlib.Path("crates/walk-game/src/world/sheet.rs").read_text(errors="replace")
screens_text = pathlib.Path("crates/walk-game/data/screens.json").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/rack_chain.world.spec.ts").read_text(errors="replace")
parity = pathlib.Path("scripts/ci/tests/walk_read_parity.sh").read_text(errors="replace")
ui_parity = pathlib.Path("scripts/build-ui-parity.py").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn valid_name(",
    "pub fn run_rows(",
    "pub fn run_detail_rows(",
    "pub fn job_rows(",
    "pub fn worker_rows(",
    "pub enum HostTarget",
    "pub fn host_target(",
    "pub fn host_target_rows(",
    "pub fn stack_rows(",
    "pub fn dependency_rows(",
    "pub fn host_status_rows(",
    "pub fn host_log_rows(",
    "pub fn host_metrics_rows(",
    "fn the_selected_run_and_its_job_process_and_steps_are_read",
    "fn the_service_queue_jobs_and_workers_are_read",
    "fn the_host_target_refuses_a_hostile_or_missing_name",
    "fn the_stack_reports_withheld_and_ok_pod_sections_verbatim",
    "fn the_dependencies_are_read_at_both_tiers",
    "fn the_host_reads_render_only_validated_names",
    "fn malformed_outputs_yield_no_rows_instead_of_panicking",
):
    if needle not in model:
        problems.append(f"model/rack_chain.rs lacks {needle!r}")
for needle in (
    "pub(super) fn spawn(",
    "const RUNS: &str = \"runs.list\";",
    "const RUN: &str = \"runs.get\";",
    "const JOBS: &str = \"jobs.list\";",
    "const WORKERS: &str = \"workers.list\";",
    "const STACK: &str = \"ops.stack\";",
    "const DEPENDENCIES: &str = \"ops.dependency_health\";",
    "const HOST_STATUS: &str = \"ops.host_status\";",
    "const HOST_LOGS: &str = \"ops.host_logs\";",
    "const HOST_METRICS: &str = \"ops.host_metrics\";",
    '"rack.runs"',
    '"rack.run"',
    '"rack.jobs"',
    '"rack.workers"',
    '"rack.host.target"',
    '"rack.stack"',
    '"rack.dependencies"',
    '"rack.host.status"',
    '"rack.host.logs"',
    '"rack.host.metrics"',
    "{key}.denied",
    "ReadStatus::Failed(problem)",
    '"Runtime rack chain"',
    "ops.k8s_*",
    "fn fetch_host(",
    "rack_chain::valid_name(&host)",
    "rack_chain::valid_name(&unit)",
    "runtime::invoke_action(action, input, None, None)",
    "Host name refused before any request",
    "Unit name refused before any request",
    "HostTarget::InvalidHost",
    "HostTarget::InvalidUnit",
    "rack_chain::host_target(value)",
):
    if needle not in panel:
        problems.append(f"destinations/rack_chain.rs lacks {needle!r}")
if "pub mod rack_chain;" not in dest_mod:
    problems.append("destinations/mod.rs does not register the rack chain panel")
if 'matches!(spec.path.as_str(), "/operations" | "/platform")' not in screen:
    problems.append("destinations/screen.rs does not dispatch the rack chain on both screens")
if "super::rack_chain::spawn(commands, root, tokens);" not in screen:
    problems.append("destinations/screen.rs does not spawn the rack chain panel")
for needle in (
    '"run" | "svc" | "queue" | "ns" | "pod" | "node" | "host" | "os"',
    '"world.rack_chain"',
    '"world.rack_chain.open"',
    "Runtime rack chain - run, service queue, app, dependencies, pod section and host reads",
    'pending.0 = Some("/operations".to_owned());',
):
    if needle not in sheet:
        problems.append(f"world/sheet.rs lacks {needle!r}")
try:
    screens = json.loads(screens_text)["screens"]
except ValueError as error:
    problems.append(f"data/screens.json does not parse: {error}")
    screens = []
by_path = {screen.get("path"): screen for screen in screens}
chain_actions = [
    "runs.list",
    "runs.get",
    "jobs.list",
    "workers.list",
    "ops.stack",
    "ops.dependency_health",
    "ops.git_ci_status",
]
for path in ("/operations", "/platform"):
    screen_row = by_path.get(path, {})
    reads = screen_row.get("reads", [])
    actions = [read.get("action") for read in reads]
    if actions != chain_actions:
        problems.append(f"{path} reads are {actions!r}")
        continue
    if any(str(action).startswith("ops.k8s_") for action in actions):
        problems.append(f"{path} still offers a cluster-only ops.k8s_* read")
    for host_action in ("ops.host_status", "ops.host_logs", "ops.host_metrics"):
        if host_action in actions:
            problems.append(f"{path} still dispatches {host_action} through the catalog")
    by_action = {read.get("action"): read for read in reads}
    if by_action["runs.get"].get("input") != {"id": "@0:/items/0/id"}:
        problems.append(f"{path} runs.get input is {by_action['runs.get'].get('input')!r}")
execution = [read.get("action") for read in by_path.get("/execution", {}).get("reads", [])]
if execution != ["runs.list", "runs.get", "tool_calls.list", "presence.list"]:
    problems.append(f"/execution reads changed: {execution!r}")
queue = [read.get("action") for read in by_path.get("/runs", {}).get("reads", [])]
if queue != ["runs.list"]:
    problems.append(f"/runs reads changed: {queue!r}")
for needle in (
    '("/operations", "runs.list")',
    '("/platform", "ops.dependency_health")',
    "the game's runtime rack chain (#3683 BGG.26)",
):
    if needle not in parity:
        problems.append(f"walk_read_parity.sh lacks {needle!r}")
if '("/platform", "ops.host_status")' in parity or '("/operations", "ops.host_status")' in parity:
    problems.append("walk_read_parity.sh still exempts a host read that is no longer a catalog read")
for needle in (
    '("/operations", "runs.list")',
    '("/platform", "ops.dependency_health")',
    "the game's runtime rack chain (#3683 BGG.26) shows the selected run on /operations",
    "the game's runtime rack chain (#3683 BGG.26) shows the probed dependencies from ops.dependency_health on /platform",
):
    if needle not in ui_parity:
        problems.append(f"build-ui-parity.py WALK_EXEMPT lacks {needle!r}")
for needle in (
    "a run's chain shows the queue, the app and dependencies, the pod section state and the host reads without calling the cluster-only reads",
    "the Platform screen shows an ok pod section with namespace and pods and a refused host read verbatim",
    "the runtime rack chain shows denied reads honestly when the role lacks the grants",
    "the runtime rack chain refuses a hostile host name before any request",
    "the runtime rack chain refuses a hostile unit name before any request",
    "the B1–B3 runtime stations name the rack chain and open it on Operations and Platform",
    "Pods - withheld - no cluster credential in this process",
    "Pods - ok - namespace conveyor - 2 pods",
    "run.execute - pending - attempts 0/3 - job job-1234",
    "Host status - rack-01/conveyor-agent - systemctl - active - pid 1234",
    "Host metrics - rack-01 - load 1.50 on 8 cores - memory 2048 / 8192 MiB - disk / 20 / 100 GiB",
    "Dep minio - down - http - connection refused",
    "ops.k8s_",
    "rack.host.status.problem",
    "the host agent refused this role",
    "Host target - refused - invalid host name",
    "Host target - rack-01 - refused - invalid unit name",
    "Host name refused before any request",
    "Unit name refused before any request",
    "rack-01; reboot",
    "../evil",
    "ops.host_",
    "Not granted for this role.",
    "world.rack_chain.open",
    "#/floor/6/room/run",
    "#/floor/6/room/svc",
    "#/floor/4/dest/operations",
    "#/floor/6/dest/platform",
):
    if needle not in spec:
        problems.append(f"e2e/rack_chain.world.spec.ts lacks {needle!r}")
for needle in (
    "## Runtime rack chain · 2026-12-25",
    "crates/walk-game/src/model/rack_chain.rs",
    "crates/walk-game/src/destinations/rack_chain.rs",
    "crates/walk-game/src/world/sheet.rs",
):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the runtime rack chain reads the run, service queue, app, dependencies, pod section and named host reads on /operations and /platform, calls no ops.k8s_* read and renders withheld/denied/refused states honestly; the B1–B3 stations open it; rack_chain.world.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.26 Runtime rack chain: $out"
  else
    bad "BGG.26 Runtime rack chain is incomplete: $out"
  fi
fi

exit "$fail"
