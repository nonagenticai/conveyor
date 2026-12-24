#!/usr/bin/env bash
# publish_matrix_concurrency.sh — the publish matrix's concurrency key is unique per row.
#
# @verify=pubrow.1 — every row of the full matrix renders a distinct concurrency key.
# @verify=pubrow.2 — the package-only key is refused, naming the colliding rows (negative arm).
# @verify=pubrow.3 — the matrix still carries all eight rows, one distinct image per row.
# @verify=pubrow.4 — actionlint passes the edited workflow (when installed; CI's lint job runs it).
#
# Why (#2303): `publish-service-images` is a matrix job and GitHub keeps at most ONE running plus
# ONE pending job per concurrency group. The group was keyed on `matrix.package`, which THREE rows
# share (`conveyor-research`, `-media`, `-discovery`). Measured 2026-12-11 on run 48864673091:
# `conveyor-research-media` was cancelled while pending, and GitHub aggregated that never-started
# row into the RUN conclusion as `cancelled` while `checks-shard (1)(2)(3)` were failing — a red
# main mislabelled. The guard renders the group expression for every row and fails on any two equal.
#
# The workflow is parsed structurally, not by a YAML library: this test runs where PyYAML is not
# installed. The job block is anchored on its two-space key, the `concurrency:` child on four
# spaces, and the `group:` scalar on six; a missing or ambiguous shape is a FAILURE, never a skip.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

python3 -I - <<'PY'
import json
import re
import subprocess
import sys
from pathlib import Path

WORKFLOW = Path(".github/workflows/ci-public.yml")
JOB = "publish-service-images"
EXPECTED_ROWS = 8
MATRIX_REF = re.compile(r"\$\{\{\s*matrix\.([A-Za-z_][A-Za-z0-9_-]*)\s*\}\}")


def fail(message):
    print(f"FAIL {message}", file=sys.stderr)
    raise SystemExit(1)


def job_block(text, name):
    """The lines of one top-level job, ended by the next two-space job key."""
    lines = text.splitlines()
    header = f"  {name}:"
    found = [i for i, line in enumerate(lines) if line == header]
    if len(found) != 1:
        fail(f"workflow has {len(found)} job '{name}' entries, want exactly 1")
    end = len(lines)
    for i in range(found[0] + 1, len(lines)):
        if re.fullmatch(r"  [A-Za-z0-9_.-]+:", lines[i]):
            end = i
            break
    return lines[found[0]:end]


def concurrency_group(block):
    """The scalar under the job's four-space `concurrency:` key."""
    at = [i for i, line in enumerate(block) if line.rstrip() == "    concurrency:"]
    if len(at) != 1:
        fail(f"{JOB} has {len(at)} job-level 'concurrency:' keys, want exactly 1")
    for line in block[at[0] + 1:]:
        match = re.match(r"^      group:\s*(.+?)\s*$", line)
        if match:
            return match.group(1)
        if re.match(r"^ {0,5}\S", line):
            break
    fail(f"{JOB}.concurrency has no six-space 'group:' scalar")


def render(expression, row):
    """Substitute the row's matrix fields; a referenced field must exist and be non-empty."""
    fields = MATRIX_REF.findall(expression)
    if not fields:
        fail(f"the concurrency group {expression!r} names no matrix field; every row shares one key")

    def substitute(match):
        field = match.group(1)
        value = row.get(field)
        if value in (None, ""):
            fail(f"the concurrency group names matrix.{field}, absent from row {row.get('image', '?')!r}")
        return str(value)

    return MATRIX_REF.sub(substitute, expression)


def collisions(expression, rows):
    """Keys rendered by more than one row: {key: [images]}."""
    by_key = {}
    for row in rows:
        by_key.setdefault(render(expression, row), []).append(str(row.get("image", "?")))
    return {key: images for key, images in by_key.items() if len(images) > 1}


rows = json.loads(
    subprocess.run(
        [sys.executable, "-I", "scripts/ci/service-images-affected.py", "--all"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
)["include"]

# P3: the full matrix is intact — the fix must not drop or narrow a row.
if len(rows) != EXPECTED_ROWS:
    fail(f"the full matrix carries {len(rows)} rows, want {EXPECTED_ROWS}")
images = [str(row.get("image", "")) for row in rows]
if any(not image for image in images):
    fail("a matrix row carries no image")
if len(set(images)) != len(images):
    fail(f"the matrix images are not unique: {sorted(images)}")
print(f"ok pubrow.3: {len(rows)} rows, {len(set(images))} distinct images")

group = concurrency_group(job_block(WORKFLOW.read_text(), JOB))
print(f"concurrency group: {group}")

# #2086 must stay in force: without the ref and sha, two pushes share a group again.
for constant in ("github.ref", "github.sha"):
    if constant not in group:
        fail(f"the concurrency group dropped {constant}; a later push could replace a pending row")

# P1: the live expression gives every row its own key.
dupes = collisions(group, rows)
if dupes:
    detail = "; ".join(f"{key} <- {', '.join(names)}" for key, names in dupes.items())
    fail(f"the concurrency group collides across matrix rows: {detail}")
print(f"ok pubrow.1: {len(rows)} rows render {len({render(group, row) for row in rows})} distinct keys")

# P2: the guard's negative arm — the package-only key this fixes must be refused.
OLD_KEY = "publish-${{ github.ref }}-${{ github.sha }}-${{ matrix.package }}"
old_dupes = collisions(OLD_KEY, rows)
if not old_dupes:
    fail("the guard would NOT fail the package-only key; the regression is not covered")
shared = sorted({image for names in old_dupes.values() for image in names})
print(f"ok pubrow.2: the package-only key is refused; colliding images: {', '.join(shared)}")

# P4 (run-level half): #2964 combines event + ref + a per-run key for non-PR events (so push-main
# and merge_group runs never share/serialise behind an older run) and keeps the PR supersession
# group; cancel-in-progress is confined to pull_request. #3561: a pull_request `edited` run (body
# edit) gets its own per-run group and never cancels the code suite, nor is cancelled by it.
lines = WORKFLOW.read_text().splitlines()
top = [i for i, line in enumerate(lines) if line.rstrip() == "concurrency:"]
if len(top) != 1:
    fail(f"the workflow has {len(top)} top-level 'concurrency:' keys, want exactly 1")
run_group = None
run_cancel = None
for line in lines[top[0] + 1:]:
    if re.match(r"^\S", line):
        break
    match = re.match(r"^  group:\s*(.+?)\s*$", line)
    if match:
        run_group = match.group(1)
    match = re.match(r"^  cancel-in-progress:\s*(.+?)\s*$", line)
    if match:
        run_cancel = match.group(1)
want_group = (
    "ci-${{ github.event_name }}-${{ github.ref }}-"
    "${{ github.event_name == 'pull_request' && (github.event.action == 'edited' && github.run_id || 'pr') || github.run_id }}"
)
if run_group != want_group:
    fail(
        f"the workflow-level group changed to {run_group!r}; want the #2964/#3561 combined "
        "expression (a PR body edit gets its own per-run group)"
    )
want_cancel = "${{ github.event_name == 'pull_request' && github.event.action != 'edited' }}"
if run_cancel != want_cancel:
    fail(
        f"the workflow-level cancel-in-progress changed to {run_cancel!r}; only code pull_request "
        "runs may cancel (an edited body run never cancels, #3561)"
    )
print(f"ok pubrow.4: workflow-level group is the combined event/ref/run expression: {run_group}")
PY

if command -v actionlint >/dev/null 2>&1; then
  actionlint .github/workflows/ci-public.yml
  echo "ok pubrow.4: actionlint exit 0"
else
  # The required `lint` job runs actionlint over every workflow; this name is the local skip.
  echo "SKIP pubrow.4: actionlint not installed here (CI's lint job runs it)"
fi
