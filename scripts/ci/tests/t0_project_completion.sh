#!/usr/bin/env bash
# T0 project completion — the consolidated delivery harness for project 19 (T0).
#
# @verify=T0C.1 the T0 scenario-runs receipt records the 12 behavioural scenarios passing at the snapshot pin
#   The pinned bundle commit lies on no branch or tag, so a CI checkout does not carry it. When it
#   is missing, exactly that commit is fetched from origin; a fetch that fails is a red test,
#   never a skip. Every run also proves that a wrong pin and a wrong receipt are refused.
# @verify=T0C.2 every T0 work package in the A3 plan maps to the declared scenarios and every one has a passing run
# @verify=T0C.3 the work-package lineage drift rules are declared in the conformance standard and standards-coverage register
# @verify=T0C.4 the board projection harness PB.1-PB.14 passes on the consolidated tree
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "t0_project_completion.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-}"
case "$only" in
  ""|T0C.1|T0C.2|T0C.3|T0C.4) ;;
  *) echo "t0_project_completion.sh: unknown scenario $only (want T0C.1..T0C.4)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $*"; }
bad() { echo "FAIL: $*" >&2; fail=1; }

# t0c1_check RECEIPT PIN — the receipt binds the 12 scenarios at the pinned bundle's snapshot.
t0c1_check() {
  python3 - "$1" "$2" <<'PY'
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

receipt = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
assert receipt.get("schema") == "scenario-runs/v1", receipt.get("schema")
assert receipt.get("project") == "T0"
pin = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
assert pin.get("schema") == "design-pack-snapshot-pin/v1", pin.get("schema")
commit = str(pin.get("bundle_commit") or "")
assert re.fullmatch(r"[0-9a-fA-F]{40}", commit), commit
if subprocess.run(["git", "cat-file", "-e", f"{commit}^{{commit}}"], capture_output=True).returncode:
    fetched = subprocess.run(
        ["git", "fetch", "-q", "--no-tags", "origin", commit],
        capture_output=True,
        text=True,
        env={**os.environ, "GIT_TERMINAL_PROMPT": "0"},
    )
    assert fetched.returncode == 0, (
        f"snapshot pin bundle_commit {commit} could not be fetched from origin: "
        f"{fetched.stderr.strip()}"
    )
    print(f"T0C.1: fetched the pinned bundle commit {commit} from origin")
bundle = subprocess.run(
    ["git", "show", f"{commit}:docs/design/data/manifest.json"], capture_output=True
)
assert bundle.returncode == 0, (
    f"snapshot pin bundle_commit {commit} carries no readable docs/design/data/manifest.json"
)
pin_sha = str(pin.get("bundle_manifest_sha256") or "")
assert re.fullmatch(r"[0-9a-fA-F]{64}", pin_sha), pin_sha
assert hashlib.sha256(bundle.stdout).hexdigest() == pin_sha.lower(), (
    "snapshot pin bundle_manifest_sha256 does not match its bundle manifest"
)
manifest = json.loads(bundle.stdout.decode("utf-8"))
snapshot_sha = str(manifest.get("git_sha") or "")
assert re.fullmatch(r"[0-9a-fA-F]{40}", snapshot_sha), snapshot_sha
assert manifest.get("generated_at") == pin.get("generated_at"), (
    manifest.get("generated_at"),
    pin.get("generated_at"),
)
installed = Path("docs/design/data/manifest.json")
if installed.is_file():
    installed_manifest = json.loads(installed.read_text(encoding="utf-8"))
    assert str(installed_manifest.get("git_sha") or "") == snapshot_sha, (
        installed_manifest.get("git_sha"),
        snapshot_sha,
    )
assert (receipt.get("snapshot") or {}).get("git_sha") == snapshot_sha, (
    receipt.get("snapshot"),
    snapshot_sha,
)
assert len(str(receipt.get("source_sha") or "")) == 40, receipt.get("source_sha")
runs = receipt.get("runs") or []
assert len(runs) == 12, len(runs)
keys = set()
for run in runs:
    assert run.get("status") == "passed" and run.get("exit") == 0, run
    keys.update(run.get("scenario_keys") or [])
expected = {f"svc-{group}.{i}" for group in ("10", "11", "12") for i in range(1, 5)}
assert keys == expected, sorted(keys ^ expected)
PY
}

# t0c1_refuses NAME REASON RECEIPT PIN — the check fails, and for the named reason.
t0c1_refuses() {
  local out
  if out="$(t0c1_check "$3" "$4" 2>&1)"; then
    bad "T0C.1 accepted $1"
  elif grep -qF -- "$2" <<<"$out"; then
    ok "T0C.1 refuses $1"
  else
    bad "T0C.1 refused $1 for another reason: $(tail -n 1 <<<"$out")"
  fi
}

if wants T0C.1; then
  receipt=docs/evidence/rework/T0/scenario-runs.json
  pin=docs/evidence/design-pack-snapshot-pin.json
  if t0c1_check "$receipt" "$pin"; then
    ok "T0C.1 the T0 scenario-runs receipt records the 12 behavioural scenarios (svc-10.1..svc-12.4) passing at the snapshot pin"
  else
    bad "T0C.1 the T0 scenario-runs receipt is missing or does not bind the 12 scenarios at the snapshot pin"
  fi

  # The wrong inputs: one changed value each, in a copy.
  tmp="$(mktemp -d)" || exit 2
  trap 'rm -r "$tmp"' EXIT
  python3 - "$receipt" "$pin" "$tmp" "$(git rev-parse HEAD)" <<'PY' || bad "T0C.1 the wrong inputs could not be written"
import json
import sys
from pathlib import Path

receipt, pin = (json.loads(Path(p).read_text(encoding="utf-8")) for p in sys.argv[1:3])
out = Path(sys.argv[3])
copies = {
    "pin-sha256": {**pin, "bundle_manifest_sha256": "a" * 64},
    "pin-generated-at": {**pin, "generated_at": "2001-01-01T00:00:00+00:00"},
    "pin-unknown-commit": {**pin, "bundle_commit": "0" * 39 + "1"},
    "pin-not-a-bundle": {**pin, "bundle_commit": sys.argv[4]},
    "receipt-snapshot": {**receipt, "snapshot": {**receipt["snapshot"], "git_sha": "b" * 40}},
}
for name, value in copies.items():
    (out / f"{name}.json").write_text(json.dumps(value), encoding="utf-8")
PY
  t0c1_refuses "a pin with a wrong manifest sha256" \
    "bundle_manifest_sha256 does not match its bundle manifest" "$receipt" "$tmp/pin-sha256.json"
  t0c1_refuses "a pin with a wrong generated_at" "2001-01-01T00:00:00+00:00" \
    "$receipt" "$tmp/pin-generated-at.json"
  t0c1_refuses "a pin whose commit cannot be fetched" "could not be fetched from origin" \
    "$receipt" "$tmp/pin-unknown-commit.json"
  t0c1_refuses "a pin whose commit carries no bundle manifest" \
    "carries no readable docs/design/data/manifest.json" "$receipt" "$tmp/pin-not-a-bundle.json"
  t0c1_refuses "a receipt of another snapshot" "$(printf 'b%.0s' $(seq 40))" \
    "$tmp/receipt-snapshot.json" "$pin"
fi

if wants T0C.2; then
  if python3 - <<'PY'
import json
from pathlib import Path
import tomllib

plan = json.loads(Path("docs/plans/architecture/a3-remediation-plan.json").read_text(encoding="utf-8"))
project = next(p for p in plan["projects"] if p.get("key") == "T0")
work_packages = [
    n for n in plan["wbs_nodes"]
    if n.get("kind") == "work_package" and n.get("project_id") == project["id"]
]
assert len(work_packages) == 4, [n.get("id") for n in work_packages]
manifest = tomllib.loads(Path("acceptance/programme/T0.toml").read_text(encoding="utf-8"))
declared = {row["id"] for row in manifest.get("scenario") or []}
assert len(declared) == 12, sorted(declared)
receipt = json.loads(Path("docs/evidence/rework/T0/scenario-runs.json").read_text(encoding="utf-8"))
passed = set()
for run in receipt.get("runs") or []:
    if run.get("status") == "passed" and run.get("exit") == 0:
        passed.update(run.get("scenario_keys") or [])
for node in work_packages:
    planned = set(node.get("scenarios") or [])
    assert declared <= planned, (node["id"], sorted(declared - planned))
    assert declared <= passed, (node["id"], sorted(declared - passed))
PY
  then
    ok "T0C.2 all four T0 work packages (WP0-WP3) map to the 12 declared scenarios and every one has a passing run"
  else
    bad "T0C.2 a T0 work package is missing from the A3 plan or lacks a passing run for a declared scenario"
  fi
fi

if wants T0C.3; then
  t0c3=1
  if ! python3 -I - <<'PY'
import json
import sys

rules = json.load(open("governance/conformance.json", encoding="utf-8"))["rules"]
coverage = json.load(open("governance/standards-coverage.json", encoding="utf-8"))["entries"]
for rule in ("duplicate_work_package_pr", "task_pr_forbidden", "work_package_pr_missing"):
    assert rule in rules, f"missing conformance rule {rule}"
    assert rule in coverage, f"missing standards coverage entry {rule}"
sys.exit(0)
PY
  then
    t0c3=0; bad "T0C.3 a work-package lineage drift rule or coverage entry is missing"
  fi
  [ "$t0c3" -eq 1 ] && ok "T0C.3 the three work-package lineage drift rules are declared in the conformance standard and its coverage register"
fi

if wants T0C.4; then
  if bash scripts/ci/tests/project_board.sh >/dev/null 2>&1; then
    ok "T0C.4 the board projection harness PB.1-PB.14 passes on the consolidated tree"
  else
    bad "T0C.4 the board projection harness failed on the consolidated tree"
  fi
fi

if [ "$fail" -eq 0 ]; then
  exit 0
fi
exit 1
