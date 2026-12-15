#!/usr/bin/env bash
# wip_cap.sh — the WIP cap at fifty (owner decision 2026-12-15). A bounded harness the pipeline
# runs one case at a time: `bash scripts/ci/tests/wip_cap.sh <ID>`.
# Exit 0: the case holds and prints `ok: <ID> ...`; exit 1: prints `FAIL: ...`; exit 2: missing or
# unknown ID.
#
# @verify=CAP50.1 the module boundary derives from LANE_CAP: 49 below, 50 at, 51 over
# @verify=CAP50.2 the hook fallback equals the gate constant (cap-fallback-matches)
# @verify=CAP50.3 cap-1 lanes are admitted and cap lanes are refused (claim_verdict fixture)
# @verify=CAP50.4 the documents state the gate's fifty (cap-documents-match)
# @verify=CAP50.5 the record reads the cap from wip.LANE_CAP (control_snapshot; assessment fixtures)
set -euo pipefail

command -v python3 >/dev/null 2>&1 || { echo "FAIL: python3 not found"; exit 1; }

root="$(cd "$(dirname "$0")/../../.." && pwd)"
case_id="${1:-}"

usage() {
  echo "usage: $0 CAP50.1|CAP50.2|CAP50.3|CAP50.4|CAP50.5" >&2
  exit 2
}

cap50_1() {
  python3 - "$root" <<'PY'
import importlib.util
import pathlib
import subprocess
import sys

root = pathlib.Path(sys.argv[1])


def fail(message):
    print(f"FAIL: CAP50.1 {message}")
    raise SystemExit(1)


try:
    spec = importlib.util.spec_from_file_location("wip", root / "scripts/ci/wip.py")
    if spec is None or spec.loader is None:
        fail("cannot load scripts/ci/wip.py")
    wip = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(wip)

    if wip.LANE_CAP != 50:
        fail(f"LANE_CAP is {wip.LANE_CAP}, expected 50")
    if wip.cap_state(49) != {"cap": 50, "count": 49, "over": False, "at_cap": False}:
        fail(f"cap_state(49) = {wip.cap_state(49)!r}")
    if wip.cap_state(50) != {"cap": 50, "count": 50, "over": False, "at_cap": True}:
        fail(f"cap_state(50) = {wip.cap_state(50)!r}")
    if wip.cap_state(51) != {"cap": 50, "count": 51, "over": True, "at_cap": True}:
        fail(f"cap_state(51) = {wip.cap_state(51)!r}")

    text = (root / "scripts/ci/wip.py").read_text(encoding="utf-8")
    if "2026-12-15" not in text:
        fail("scripts/ci/wip.py does not name 2026-12-15")
    if "fifty" not in text:
        fail("scripts/ci/wip.py does not name fifty")

    proc = subprocess.run(
        [sys.executable, str(root / "scripts/ci/wip.py")],
        cwd=str(root), capture_output=True, text=True,
    )
    if proc.returncode != 0:
        detail = (proc.stdout + proc.stderr).strip()[-1200:]
        fail(f"python3 scripts/ci/wip.py exited {proc.returncode}: {detail}")
except SystemExit:
    raise
except Exception as exc:  # noqa: BLE001
    fail(f"{type(exc).__name__}: {exc}")

print("ok: CAP50.1 LANE_CAP=50; 49 below, 50 at, 51 over; wip.py fixture passes")
PY
}

cap50_2() {
  python3 - "$root" <<'PY'
import ast
import importlib.util
import pathlib
import re
import subprocess
import sys

root = pathlib.Path(sys.argv[1])


def fail(message):
    print(f"FAIL: CAP50.2 {message}")
    raise SystemExit(1)


try:
    spec = importlib.util.spec_from_file_location("wip", root / "scripts/ci/wip.py")
    if spec is None or spec.loader is None:
        fail("cannot load scripts/ci/wip.py")
    wip = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(wip)

    hook_text = (root / ".claude/hooks/block-over-cap-lane.py").read_text(encoding="utf-8")
    docstring = ast.get_docstring(ast.parse(hook_text)) or ""
    if "2026-12-15" not in docstring:
        fail("the hook docstring does not name 2026-12-15")
    if "fifty" not in docstring:
        fail("the hook docstring does not name fifty")

    if "except Exception:" not in hook_text:
        fail("the hook has no `except Exception:` fallback")
    tail = hook_text.split("except Exception:", 1)[1]
    match = re.search(r"LANE_CAP\s*=\s*(\d+)", tail)
    if match is None:
        fail("no `LANE_CAP = <n>` after `except Exception:`")
    fallback = int(match.group(1))
    if fallback != 50:
        fail(f"hook fallback is {fallback}, expected 50")
    if fallback != wip.LANE_CAP:
        fail(f"hook fallback {fallback} != wip.LANE_CAP {wip.LANE_CAP}")

    proc = subprocess.run(
        [sys.executable, str(root / ".claude/hooks/tests/test-guards.py")],
        cwd=str(root), capture_output=True, text=True,
    )
    if proc.returncode != 0:
        detail = (proc.stdout + proc.stderr).strip()[-1600:]
        fail(f"test-guards.py exited {proc.returncode}: {detail}")
except SystemExit:
    raise
except Exception as exc:  # noqa: BLE001
    fail(f"{type(exc).__name__}: {exc}")

print("ok: CAP50.2 hook fallback 50 equals LANE_CAP; hook docstring names 2026-12-15; test-guards passes")
PY
}

cap50_3() {
  python3 - "$root" <<'PY'
import pathlib
import subprocess
import sys

root = pathlib.Path(sys.argv[1])
sys.path.insert(0, str(root / "scripts/ci"))


def fail(message):
    print(f"FAIL: CAP50.3 {message}")
    raise SystemExit(1)


try:
    import board

    lanes_49 = list(range(950, 999))
    lanes_50 = list(range(950, 1000))
    lanes_51 = list(range(950, 1001))
    if not (len(lanes_49) == 49 and len(lanes_50) == 50 and len(lanes_51) == 51):
        fail("fixture lane ranges are not 49/50/51")

    code, message = board.claim_verdict(1777, lanes_49, None)
    if code != 0:
        fail(f"49 lanes should be admitted: code={code} message={message!r}")

    code, message = board.claim_verdict(1777, lanes_50, None)
    if code != 1:
        fail(f"50 lanes should be refused: code={code} message={message!r}")
    if "at the cap of 50" not in message:
        fail(f"50-lane refusal does not name the cap: {message!r}")

    reason = "rebalance by 2026-12-20: this lane unblocks #1214"
    code, message = board.claim_verdict(1777, lanes_50, reason)
    if code != 0:
        fail(f"override at 50 lanes should be admitted: code={code} message={message!r}")
    if f"override: {reason}" not in message:
        fail(f"override message missing `override: {reason}`: {message!r}")

    code, message = board.claim_verdict(1777, lanes_51, None)
    if code != 1:
        fail(f"51 lanes should be refused: code={code} message={message!r}")

    proc = subprocess.run(
        [sys.executable, str(root / "scripts/ci/board.py"), "--self-test"],
        cwd=str(root), capture_output=True, text=True,
    )
    if proc.returncode != 0:
        detail = (proc.stdout + proc.stderr).strip()[-1600:]
        fail(f"board.py --self-test exited {proc.returncode}: {detail}")
except SystemExit:
    raise
except Exception as exc:  # noqa: BLE001
    fail(f"{type(exc).__name__}: {exc}")

print("ok: CAP50.3 claim_verdict admits 49, refuses 50 and 51, admits override at 50; board self-test passes")
PY
}

cap50_4() {
  python3 - "$root" <<'PY'
import pathlib
import subprocess
import sys

root = pathlib.Path(sys.argv[1])


def fail(message):
    print(f"FAIL: CAP50.4 {message}")
    raise SystemExit(1)


try:
    text = (root / "docs/plans/03-DELIVERY.md").read_text(encoding="utf-8")
    if "fifty" not in text:
        fail("docs/plans/03-DELIVERY.md does not name fifty")
    for phrase in ("cap of thirty", "thirty active lanes", "currently thirty"):
        if phrase in text:
            fail(f"docs/plans/03-DELIVERY.md still states a stale cap phrase {phrase!r}")

    proc = subprocess.run(
        [sys.executable, str(root / "scripts/check-skills.py"), "--check"],
        cwd=str(root), capture_output=True, text=True,
    )
    if proc.returncode != 0:
        detail = (proc.stdout + proc.stderr).strip()[-1200:]
        fail(f"check-skills.py --check exited {proc.returncode}: {detail}")

    proc = subprocess.run(
        ["bash", str(root / "scripts/ci/tests/skills_contract.sh")],
        cwd=str(root), capture_output=True, text=True,
    )
    if proc.returncode != 0:
        detail = (proc.stdout + proc.stderr).strip()[-1200:]
        fail(f"skills_contract.sh exited {proc.returncode}: {detail}")
except SystemExit:
    raise
except Exception as exc:  # noqa: BLE001
    fail(f"{type(exc).__name__}: {exc}")

print("ok: CAP50.4 03-DELIVERY.md names fifty with no stale phrases; check-skills --check and skills_contract pass")
PY
}

cap50_5() {
  python3 - "$root" <<'PY'
import pathlib
import re
import subprocess
import sys

root = pathlib.Path(sys.argv[1])


def fail(message):
    print(f"FAIL: CAP50.5 {message}")
    raise SystemExit(1)


try:
    text = (root / "scripts/ci/control_snapshot.py").read_text(encoding="utf-8")
    cap_refs = text.count('"cap": wip.LANE_CAP')
    if cap_refs < 2:
        fail(f'scripts/ci/control_snapshot.py has {cap_refs} `"cap": wip.LANE_CAP` occurrences, expected at least 2')
    literal = re.search(r'"cap"\s*:\s*\d+', text)
    if literal is not None:
        fail(f'scripts/ci/control_snapshot.py has a literal cap: {literal.group(0)!r}')
    if not re.search(r"^\s*(?:import\s+wip\b|from\s+\S+\s+import\s+[^\n]*\bwip\b)", text, re.MULTILINE):
        fail("scripts/ci/control_snapshot.py does not import wip")

    proc = subprocess.run(
        ["bash", str(root / "scripts/ci/tests/design_pack_assessment.sh")],
        cwd=str(root), capture_output=True, text=True,
    )
    if proc.returncode != 0:
        detail = (proc.stdout + proc.stderr).strip()[-1600:]
        fail(f"design_pack_assessment.sh exited {proc.returncode}: {detail}")
except SystemExit:
    raise
except Exception as exc:  # noqa: BLE001
    fail(f"{type(exc).__name__}: {exc}")

print("ok: CAP50.5 control_snapshot reads wip.LANE_CAP; design_pack_assessment passes")
PY
}

case "$case_id" in
  CAP50.1) cap50_1 ;;
  CAP50.2) cap50_2 ;;
  CAP50.3) cap50_3 ;;
  CAP50.4) cap50_4 ;;
  CAP50.5) cap50_5 ;;
  *) usage ;;
esac
