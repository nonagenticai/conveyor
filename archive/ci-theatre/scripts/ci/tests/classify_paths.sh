#!/usr/bin/env bash
# classify_paths.sh — PR classification covers the paths the design-data gates hash (#3565).
#
# @verify=CIP.1.1 — a change to the shared Rust test support module (bound by the gate
#   evidence) sets design_needed true.
# @verify=CIP.1.2 — a change to a gate-bound source file sets design_needed true.
# @verify=CIP.1.3 — a change to an unrelated Rust file (crates/media/src/lib.rs) sets
#   design_needed false.
# @verify=CIP.1.4 — every test_files / source_files path of the four committed gate evidence
#   JSONs classifies as a design input.
#
# Offline and read-only: reads scripts/ci/classify_paths.py and docs/evidence/rework/*.json.
# Each scenario runs alone:
#   bash scripts/ci/tests/classify_paths.sh [CIP.1.1|CIP.1.2|CIP.1.3|CIP.1.4|all]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

want="${1:-all}"
case "$want" in
  all|CIP.1.1|CIP.1.2|CIP.1.3|CIP.1.4) ;;
  *) echo "usage: bash scripts/ci/tests/classify_paths.sh [CIP.1.1|CIP.1.2|CIP.1.3|CIP.1.4|all]" >&2; exit 2 ;;
esac

python3 -I - "$ROOT" "$want" <<'PY'
import importlib.util
import json
import pathlib
import subprocess
import sys

root = pathlib.Path(sys.argv[1])
want = sys.argv[2]
script = root / "scripts" / "ci" / "classify_paths.py"
spec = importlib.util.spec_from_file_location("classify_paths", script)
cp = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(cp)

EVIDENCE = ("T16-sop-gate.json", "T2-gate.json", "T4-coach-gate.json", "GEMBA-WALK-gate.json")


def cli(path):
    proc = subprocess.run(
        ["python3", "-I", str(script), "design"],
        input=path + "\n",
        capture_output=True,
        text=True,
        cwd=str(root),
        check=False,
    )
    return proc.returncode, proc.stdout.strip()


problems = []


def check(label, ok, detail):
    if ok:
        print("ok:", label)
    else:
        problems.append(f"{label}: {detail}")


if want in ("all", "CIP.1.1"):
    rc, out = cli("crates/actions/tests/support/mod.rs")
    check(
        "CIP.1.1 crates/actions/tests/support/mod.rs (evidence-bound test file) triggers design-data",
        rc == 0 and out == "true",
        f"rc={rc} out={out!r}",
    )
if want in ("all", "CIP.1.2"):
    rc, out = cli("crates/actions/src/invoke.rs")
    check(
        "CIP.1.2 crates/actions/src/invoke.rs (evidence-bound source file) triggers design-data",
        rc == 0 and out == "true",
        f"rc={rc} out={out!r}",
    )
if want in ("all", "CIP.1.3"):
    rc, out = cli("crates/media/src/lib.rs")
    check(
        "CIP.1.3 crates/media/src/lib.rs (not evidence-bound) does not trigger design-data",
        rc == 0 and out == "false",
        f"rc={rc} out={out!r}",
    )
if want in ("all", "CIP.1.4"):
    paths = set()
    for name in EVIDENCE:
        data = json.loads((root / "docs" / "evidence" / "rework" / name).read_text(encoding="utf-8"))
        for key in ("test_files", "source_files"):
            files = data.get(key)
            if isinstance(files, dict):
                paths.update(p for p in files if isinstance(p, str))
            elif isinstance(files, list):
                paths.update(p for p in files if isinstance(p, str))
    missing = [p for p in sorted(paths) if not cp.needed("design", [p])]
    check(
        f"CIP.1.4 every one of {len(paths)} evidence-bound paths is a design input",
        bool(paths) and not missing,
        f"missing={missing[:5]}",
    )

if problems:
    for problem in problems:
        print("FAIL:", problem)
    sys.exit(1)
print("classify_paths: all scenarios passed")
PY
