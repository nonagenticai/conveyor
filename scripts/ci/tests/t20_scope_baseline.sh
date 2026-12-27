#!/usr/bin/env bash
# T20 scope baseline acceptance — the approved frozen scope baseline, the manifest wiring that
# reads it, and the scope coverage that proves every baseline deliverable maps to a passing
# keyed scenario run at the installed snapshot.
#
#   T20BASE.1  the installed snapshot carries an approved, frozen kind=scope project_baselines
#              row for T20 whose approved_by is a principal other than its taker
#   T20BASE.2  acceptance/programme/T20.toml declares T20-baseline (project_baseline,
#              require_approved), T20-scope-coverage in gate_checks, its @verify scenarios and
#              a [[scope]] row for every baseline deliverable
#   T20BASE.3  every baseline deliverable maps to a declared @verify scenario, the scenario-run
#              receipt carries a passing keyed run for every scenario at the snapshot git_sha
#              with scenario_files digests matching HEAD, and the T20 receipt is green
#
# Offline: reads the materialised design-pack snapshot (docs/design/data by default, a
# gitignored build output; override with VERIFY_SNAPSHOT) and the tree. No network, no live read.
#
# Usage: bash scripts/ci/tests/t20_scope_baseline.sh T20BASE.1|T20BASE.2|T20BASE.3
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ID="${1:-}"
case "$ID" in
  T20BASE.1|T20BASE.2|T20BASE.3) ;;
  *) echo "usage: $0 T20BASE.1|T20BASE.2|T20BASE.3" >&2; exit 2 ;;
esac

SNAPSHOT="${VERIFY_SNAPSHOT:-docs/design/data}"
MANIFEST="acceptance/programme/T20.toml"
RECEIPT="docs/evidence/rework/T20.json"
RUNS="docs/evidence/rework/T20/scenario-runs.json"
T20_ID="01a249bc-6380-7de8-bf09-8367397aa880"

if [ ! -f "$SNAPSHOT/msp.json" ] || [ ! -f "$SNAPSHOT/manifest.json" ]; then
  echo "FAIL: $ID the design-pack snapshot is not installed at $SNAPSHOT (materialise it or set VERIFY_SNAPSHOT)" >&2
  exit 1
fi

python3 -I - "$ID" "$SNAPSHOT" "$MANIFEST" "$RECEIPT" "$RUNS" "$T20_ID" <<'PY'
import hashlib
import json
import re
import sys
import tomllib
from pathlib import Path

sid, snapshot_dir, manifest_path, receipt_path, runs_path, t20_id = sys.argv[1:7]
snapshot = Path(snapshot_dir)
manifest_file = Path(manifest_path)
receipt_file = Path(receipt_path)
runs_file = Path(runs_path)


def fail(message: str) -> None:
    print(f"FAIL: {sid} {message}")
    sys.exit(1)


def load_json(path: Path, label: str):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        fail(f"{label} is not readable: {error}")


msp = load_json(snapshot / "msp.json", "the snapshot msp.json")
snap_manifest = load_json(snapshot / "manifest.json", "the snapshot manifest.json")
snapshot_sha = str(snap_manifest.get("git_sha") or "").strip()
manifest = tomllib.loads(manifest_file.read_text(encoding="utf-8"))

scope_baselines = [
    row
    for row in msp.get("project_baselines") or []
    if row.get("project_id") == t20_id and str(row.get("kind") or "") == "scope"
]

# @verify=T20BASE.1
if sid == "T20BASE.1":
    if not scope_baselines:
        fail("the snapshot carries no kind=scope project_baselines row for T20")
    row = scope_baselines[-1]
    approved = row.get("approved_by")
    taken = row.get("taken_by")
    frozen = (row.get("snapshot") or {}).get("frozen") is True
    wbs = (row.get("snapshot") or {}).get("wbs") or []
    if not approved:
        fail(f"scope baseline {row.get('id')} has no approved_by")
    if not taken or approved == taken:
        fail(f"scope baseline {row.get('id')} approved_by {approved} is not distinct from taken_by {taken}")
    if not frozen:
        fail(f"scope baseline {row.get('id')} snapshot is not frozen")
    if not wbs:
        fail(f"scope baseline {row.get('id')} freezes no WBS node")
    print(f"ok: {sid} T20 scope baseline {row.get('id')} approved_by {approved} taken_by {taken}, frozen with {len(wbs)} WBS node(s)")
    sys.exit(0)

# @verify=T20BASE.2
if sid == "T20BASE.2":
    project = manifest.get("project") or {}
    if str(project.get("evidence_class") or "") != "behavioural":
        fail(f"evidence_class is {project.get('evidence_class')!r}, not 'behavioural'")
    gate_checks = [str(item) for item in project.get("gate_checks") or []]
    checks = {str(c.get("id") or ""): c for c in manifest.get("check") or []}
    baseline = checks.get("T20-baseline")
    if not baseline or baseline.get("check") != "project_baseline" or baseline.get("require_approved") is not True:
        fail("T20-baseline is not declared with check = project_baseline and require_approved = true")
    coverage = checks.get("T20-scope-coverage")
    if not coverage or coverage.get("check") != "scope_coverage":
        fail("T20-scope-coverage is not declared with check = scope_coverage")
    for needed in ("T20-baseline", "T20-scope-coverage"):
        if needed not in gate_checks:
            fail(f"{needed} is not listed in gate_checks")
    declared = [str(s.get("id") or "") for s in manifest.get("scenario") or []]
    if not declared or len(set(declared)) != len(declared):
        fail(f"scenario ids are missing or duplicated: {declared}")
    scope_rows = manifest.get("scope") or []
    if not scope_rows:
        fail("the manifest declares no [[scope]] row")
    baseline_wbs = {
        str(node.get("id"))
        for node in (scope_baselines[-1].get("snapshot") or {}).get("wbs") or []
        if node.get("id")
    } if scope_baselines else set()
    mapped = {str(r.get("id") or "") for r in scope_rows if r.get("kind") == "output"}
    missing = sorted(baseline_wbs - mapped)
    if missing:
        fail(f"baseline deliverable(s) with no [[scope]] row: {', '.join(missing)}")
    for row in scope_rows:
        scenarios = [str(s) for s in row.get("scenarios") or []]
        if not scenarios:
            fail(f"[[scope]] {row.get('id')} maps to no @verify scenario")
        unknown = sorted(s for s in scenarios if s not in declared)
        if unknown:
            fail(f"[[scope]] {row.get('id')} names undeclared scenario(s): {', '.join(unknown)}")
    print(f"ok: {sid} manifest declares T20-baseline and T20-scope-coverage with {len(declared)} scenario(s) and {len(scope_rows)} scope row(s)")
    sys.exit(0)

# @verify=T20BASE.3
# T20BASE.3
if not scope_baselines:
    fail("the snapshot carries no approved kind=scope baseline for T20 to cover")
baseline_wbs = {
    str(node.get("id"))
    for node in (scope_baselines[-1].get("snapshot") or {}).get("wbs") or []
    if node.get("id")
}
declared = [str(s.get("id") or "") for s in manifest.get("scenario") or []]
scope_rows = manifest.get("scope") or []
mapped = {str(r.get("id") or ""): [str(s) for s in r.get("scenarios") or []] for r in scope_rows if r.get("kind") == "output"}
uncovered = sorted(baseline_wbs - set(mapped))
if uncovered:
    fail(f"baseline deliverable(s) map to no @verify scenario: {', '.join(uncovered)}")
runs = load_json(runs_file, "the scenario-run receipt")
if runs.get("schema") != "scenario-runs/v1":
    fail(f"scenario-run receipt schema is {runs.get('schema')!r}")
if str(runs.get("project") or "") != "T20":
    fail(f"scenario-run receipt names project {runs.get('project')!r}")
recorded = str((runs.get("snapshot") or {}).get("git_sha") or "")
if not snapshot_sha or recorded != snapshot_sha:
    fail(f"scenario-run receipt is stale: recorded at {recorded or 'none'}, snapshot is {snapshot_sha}")
source_sha = str(runs.get("source_sha") or "")
if not re.fullmatch(r"[0-9a-f]{40}", source_sha):
    fail(f"scenario-run receipt source_sha {source_sha!r} is not a 40-hex commit")
files = runs.get("scenario_files") or {}
if not isinstance(files, dict) or not files:
    fail("scenario-run receipt carries no scenario_files digests")
for relative, expected in sorted(files.items()):
    path = Path(relative)
    if not path.is_file():
        fail(f"scenario_files entry {relative} does not exist at HEAD")
    actual = "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()
    if expected != actual:
        fail(f"scenario file {relative} has changed since the receipt was recorded")
required = set(declared) | {s for scenarios in mapped.values() for s in scenarios}
passed = set()
for run in runs.get("runs") or []:
    keys = [str(k) for k in run.get("scenario_keys") or []]
    status = str(run.get("status") or "").lower()
    exit_code = run.get("exit")
    if status in ("passed", "pass", "succeeded", "success") and (exit_code in (None, 0)):
        passed.update(k for k in keys if k in required)
missing_runs = sorted(required - passed)
if missing_runs:
    fail("no passing keyed scenario run for @verify id(s): " + ", ".join(missing_runs))
receipt = load_json(receipt_file, "the T20 acceptance receipt")
if receipt.get("verdict") != "green":
    fail(f"the T20 acceptance receipt is {receipt.get('verdict')!r}, not green")
if str((receipt.get("snapshot") or {}).get("git_sha") or "") != snapshot_sha:
    fail("the T20 acceptance receipt is not at the installed snapshot git_sha")
scope_check = next((c for c in receipt.get("checks") or [] if c.get("id") == "T20-scope-coverage"), None)
if not scope_check or scope_check.get("result") != "pass":
    fail("the T20 receipt carries no passing T20-scope-coverage check")
print(f"ok: {sid} {len(baseline_wbs)} baseline deliverable(s) map to {len(required)} scenario(s) with passing keyed runs at {snapshot_sha[:12]}")
PY
