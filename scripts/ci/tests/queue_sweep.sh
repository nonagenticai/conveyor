#!/usr/bin/env bash
# queue_sweep.sh — acceptance harness for #2917 (one validation per merge-queue group).
#
#   bash scripts/ci/tests/queue_sweep.sh
#
# Runs the queue_sweep unit tests, then asserts the queue-alarm.yml sweep wiring and the
# 03-DELIVERY.md CI-budget record. No network, no compile.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

fail() { echo "FAIL: $*" >&2; exit 1; }

# ---- P1: pure selection, fail-closed compare, dry-run/apply CLI -----------------------------
if ! python3 scripts/ci/tests/test_queue_sweep.py >/dev/null; then
  fail "ci-flow.group-once.1/.2 queue_sweep unit tests failed (run python3 scripts/ci/tests/test_queue_sweep.py)"
fi
echo "ok: ci-flow.group-once.1 an older generation proven covered by a newer head is selected; newest/current/non-ancestor/unreadable are not"
echo "ok: ci-flow.group-once.2 dry-run cancels nothing; apply cancels only selected runs and exits non-zero on a failed cancel"

# ---- P2: queue-alarm.yml wires the sweep job ------------------------------------------------
python3 - <<'PY'
from pathlib import Path
import sys

wf = Path(".github/workflows/queue-alarm.yml").read_text()


def job_block(name: str) -> str:
    lines = wf.splitlines()
    start = None
    for i, line in enumerate(lines):
        if line == f"  {name}:":
            start = i
            break
    if start is None:
        raise SystemExit(f"FAIL: no job {name!r} in queue-alarm.yml")
    end = len(lines)
    for j in range(start + 1, len(lines)):
        line = lines[j]
        if line.startswith("  ") and not line.startswith("    ") and line.rstrip().endswith(":"):
            end = j
            break
    return "\n".join(lines[start:end])


problems = []
alarm = job_block("alarm")
sweep = job_block("sweep")

# workflow_run trigger covers ci completions only (#3646): the alarm acts on ci merge_group /
# pull_request completions and the sweep on ci merge_group completions.
if 'workflows: ["ci"]' not in wf:
    problems.append('workflow_run.workflows is not ["ci"]')
wr_block = wf.split("workflow_run:", 1)[1].split("pull_request:", 1)[0]
if "types: [completed]" not in wr_block:
    problems.append("workflow_run.types is not [completed]")
for t in ("requested", "in_progress"):
    if t in wr_block:
        problems.append(f"workflow_run.types still lists {t}")
if "  pull_request:\n    types: [synchronize]" not in wf:
    problems.append("the synchronize trigger (existing alarm behaviour) was changed")
if "  workflow_dispatch:" not in wf:
    problems.append("the workflow_dispatch trigger was removed")
if "group: queue-alarm-${{ github.event.workflow_run.id || github.event.pull_request.number || inputs.run_id }}" not in wf:
    problems.append("the alarm workflow concurrency group changed")
if "  cancel-in-progress: true" not in wf.split("concurrency:", 1)[1].split("jobs:", 1)[0]:
    problems.append("the alarm concurrency cancel-in-progress rule changed")

# the alarm job keeps its trigger logic and gains the ci-only guard for the widened workflow list
for token in (
    "runs-on: arc-small",
    "timeout-minutes: 120",
    "github.event.workflow_run.name == 'ci'",
    "github.event.workflow_run.event == 'merge_group'",
    "github.event.workflow_run.conclusion == 'failure'",
    "github.event.workflow_run.conclusion == 'success'",
    "github.event.pull_request.head.repo.full_name == github.repository",
    "issues: write",
    "pull-requests: write",
    "actions: write",
    "scripts/ci/queue_alarm.py",
    "scripts/ci/queue_heal.py",
):
    if token not in alarm:
        problems.append(f"alarm job lost/predates {token!r}")

# the sweep job: trusted arc-small, merge_group only, minimal job-scoped permissions, run id argv
# @verify=QAL.1.1 unsets QUEUE_SWEEP_ENABLED -> the sweep job is skipped, no arc-small runner
# @verify=QAL.1.2 QUEUE_SWEEP_ENABLED is 'true' -> the sweep job runs queue_sweep.py as before
# @verify=QAL.2.1 dropping the QUEUE_SWEEP_ENABLED gate fails this wiring test by name
# @verify=QAL.2.2 the sweep trigger, concurrency and alarm assertions stay pinned
for token in (
    "runs-on: arc-small",
    "timeout-minutes: 10",
    "vars.QUEUE_SWEEP_ENABLED == 'true'",
    "github.event_name == 'workflow_run'",
    "github.event.workflow_run.event == 'merge_group'",
    "github.event.workflow_run.name == 'ci'",
    "group: queue-sweep",
    "cancel-in-progress: false",
    "actions: write",
    "contents: read",
    "pull-requests: read",
    "TRIGGER_RUN_ID: ${{ github.event.workflow_run.id }}",
    "scripts/ci/queue_sweep.py --repo \"$GITHUB_REPOSITORY\"",
    "--run-id \"$TRIGGER_RUN_ID\" --apply",
    "persist-credentials: false",
):
    if token not in sweep:
        problems.append(f"sweep job missing {token!r}")
if "contents: write" in sweep or "issues: write" in sweep or "pull-requests: write" in sweep:
    problems.append("sweep job carries a write permission beyond actions: write")
if "queue-sweep-${{" in sweep:
    problems.append("sweep job concurrency is keyed per triggering run; use one global queue-sweep group")
if "head_branch" in sweep or "head_sha" in sweep or "display_title" in sweep:
    problems.append("sweep job interpolates a run-derived head/branch/title")
run_part = sweep.split("run: |", 1)[1] if "run: |" in sweep else ""
if "${{" in run_part:
    problems.append("sweep run step interpolates a GitHub expression into the shell")
if "PUSH" in sweep.upper() and "push run" not in sweep:
    problems.append("sweep job looks like it touches push runs")
# no push-to-main / merge_group trigger keys were added anywhere in the workflow
for line in wf.splitlines():
    if line.strip() in ("merge_group:", "push:"):
        problems.append(f"queue-alarm.yml gained a direct trigger {line.strip()!r}")
if problems:
    print("FAIL: " + "; ".join(problems), file=sys.stderr)
    raise SystemExit(1)
print("queue-alarm.yml sweep wiring: OK")
PY

# the cancel guard must stay green (no push-main / merge_group cancel-in-progress: true)
bash scripts/ci/tests/workflow_cancel_guard.sh >/dev/null
echo "ok: ci-flow.group-once.3 queue-alarm.yml wires the sweep job for merge_group workflow_run events"
echo "ok: QAL.1.1 the sweep job requires vars.QUEUE_SWEEP_ENABLED == 'true', so unset skips it without an arc-small runner"
echo "ok: QAL.1.2 with QUEUE_SWEEP_ENABLED == 'true' the sweep job runs queue_sweep.py --apply as before"
echo "ok: QAL.2.1 the sweep wiring token list refuses a sweep job that drops the QUEUE_SWEEP_ENABLED gate"
echo "ok: QAL.2.2 the workflow_run ci-completed trigger, merge_group guard, global queue-sweep group and alarm job assertions stay pinned"

# ---- P3: 03-DELIVERY.md records the live ruleset tuple, sweep and one validation per group --
python3 - <<'PY'
from pathlib import Path
import sys

doc = Path("docs/plans/03-DELIVERY.md").read_text()
section = doc.split("## CI budget", 1)[1].split("\n## ", 1)[0]
problems = []
for token in (
    "Ruleset 27178695",
    "merge method `SQUASH`",
    "HEADGREEN",
    "`max_entries_to_build: 1`",
    "`min_entries_to_merge: 3`",
    "`min_entries_to_merge_wait_minutes: 10`",
    "`max_entries_to_merge: 5`",
    "`check_response_timeout_minutes: 300`",
    "scripts/ci/queue_sweep.py",
    "compare(H_old...H_new)",
    "merge_base_commit.sha == H_old",
    "one validation",
    "never cancels the newest head",
    "any `push` run",
    "fails closed",
    "ruleset gate",
    "queue-sweep",
    "active or successful",
):
    if token not in section:
        problems.append(f"CI budget missing {token!r}")
# The ALLGREEN/build-3 tuple is the recorded rollback of the live HEADGREEN/build-1 ruleset
# (moved 2026-12-27, owner decision ADR-0043-5; #2964 reverted it to ALLGREEN/build 3 on 2026-12-16).
for token in ("ALLGREEN", "max_entries_to_build: 3", "rollback"):
    if token not in section:
        problems.append(f"CI budget missing the recorded rollback token {token!r}")
# The live ruleset 27178695 was moved to HEADGREEN / max_entries_to_build 1 on 2026-12-27
# (owner decision ADR-0043-5); the CI budget records the live tuple and the date, not a
# deferred target.
for token in ("**HEADGREEN**", "moved from ALLGREEN", "2026-12-27", "ADR-0043-5"):
    if token not in section:
        problems.append(f"CI budget missing the live-record token {token!r}")
# The live change is applied: the old deferred-target wording must not come back.
for stale in (
    "change is deferred while the queue is non-empty",
    "live tuple is still",
    "the live change is deferred",
    "was still ALLGREEN",
):
    if stale in section:
        problems.append(f"CI budget still carries the deferred-live wording {stale!r}")
# The restored sweep makes the #2964 "no live sweep / no merge_group cancel" prose stale.
low = section.lower()
for stale in ("no live sweep", "no workflow cancels a `merge_group` run"):
    if stale in low:
        problems.append(f"CI budget still claims {stale!r} after the sweep was restored")
if "no-private-refs, image, secret-scan, service-image, walk-gate, web-gate, design-pack, checks-fast and checks" not in doc:
    problems.append("the nine-context sentence was changed")
if problems:
    print("FAIL: ci-flow.group-once.4 03-DELIVERY.md CI budget: " + "; ".join(problems), file=sys.stderr)
    raise SystemExit(1)
print("03-DELIVERY.md CI budget: OK")
PY

echo "ok: ci-flow.group-once.4 03-DELIVERY.md records the HEADGREEN ruleset tuple, the sweep and one validation per group"
