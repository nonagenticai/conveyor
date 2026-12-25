#!/usr/bin/env bash
# tranche_exit_gate.sh — U3.5 tranche-exit gate harness (conveyor#3734).
#
# @verify=TEXIT.1 every member green and fresh at the snapshot head sha exits 0
# @verify=TEXIT.2 a deliberately stale receipt exits 1 and names the stale member
# @verify=TEXIT.3 a red member or a missing receipt exits 1 and names the member
# @verify=TEXIT.4 a passing tranche review/authorisation act is refused when the gate exits 1 and recorded when it exits 0
# @verify=TEXIT.5 the conformance audit reports P0 tranche_exit_unmet for a recorded review over red/stale/missing members and none when green and fresh
# @verify=TEXIT.6 the programme-manager skill names the exit-check precondition and its refusal
#
# Offline: builds throwaway snapshots, receipt directories and a fake programme-record transport
# under a temp directory; no network, no live record and no compilation.
#
# Usage: bash scripts/ci/tests/tranche_exit_gate.sh [TEXIT.1|TEXIT.2|TEXIT.3|TEXIT.4|TEXIT.5|TEXIT.6|all]
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|TEXIT.1|TEXIT.2|TEXIT.3|TEXIT.4|TEXIT.5|TEXIT.6) ;;
  *)
    echo "usage: bash scripts/ci/tests/tranche_exit_gate.sh [TEXIT.1|TEXIT.2|TEXIT.3|TEXIT.4|TEXIT.5|TEXIT.6|all]" >&2
    exit 2
    ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

TMP="$(mktemp -d "${TMPDIR:-/tmp}/tranche-exit-gate.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/check.py" <<'PY'
from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
CASE = sys.argv[2]
BASE = Path(sys.argv[3]) / CASE
BASE.mkdir(parents=True, exist_ok=True)
HEAD = "head-H"


def write(path: Path, value) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value), encoding="utf-8")


def snapshot(root: Path) -> Path:
    snap = root / "snap"
    write(
        snap / "manifest.json",
        {
            "schema": "design-snapshot/v1",
            "git_sha": HEAD,
            "generated_at": "2026-12-25T00:00:00Z",
        },
    )
    write(
        snap / "programme.json",
        {
            "projects": [
                {"id": "pA", "key": "A", "status": "active", "meta": {"tranche": 4}},
                {"id": "pB", "key": "B", "status": "active", "meta": {"tranche": 4}},
                {"id": "pC", "key": "C", "status": "active", "meta": {"tranche": 9}},
            ]
        },
    )
    write(
        snap / "msp.json",
        {
            "tranches": [
                {"id": "tr-4", "number": 4, "state": "in_review"},
                {"id": "tr-9", "number": 9, "state": "planned"},
            ],
            "tranche_reviews": [
                {
                    "id": "rev-4",
                    "tranche_id": "tr-4",
                    "decision": "continue",
                    "reviewed_at": "2026-12-25T00:00:00Z",
                }
            ],
        },
    )
    return snap


def receipt(evidence: Path, key: str, *, verdict: str = "green", sha: str = HEAD) -> None:
    write(
        evidence / f"{key}.json",
        {
            "project": key,
            "verdict": verdict,
            "snapshot": {"git_sha": sha},
            "checks": [{"id": f"{key}-project", "result": "pass"}],
        },
    )


def run(cmd: list[str], env: dict[str, str] | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, capture_output=True, text=True, env=env, check=False)


def check_cli(snap: Path, evidence: Path, json_out: Path | None = None):
    cmd = [
        sys.executable,
        "-I",
        str(ROOT / "scripts" / "check-tranche-exit.py"),
        "--tranche",
        "4",
        "--snapshot",
        str(snap),
        "--evidence-dir",
        str(evidence),
    ]
    if json_out is not None:
        cmd += ["--json-out", str(json_out)]
    return run(cmd)


def case_texit_1() -> None:
    snap = snapshot(BASE)
    evidence = BASE / "ev"
    receipt(evidence, "A")
    receipt(evidence, "B")
    json_out = BASE / "exit.json"
    proc = check_cli(snap, evidence, json_out)
    assert proc.returncode == 0, f"exit {proc.returncode}: {proc.stdout}{proc.stderr}"
    assert "exit criteria hold" in proc.stdout, proc.stdout
    report = json.loads(json_out.read_text(encoding="utf-8"))
    assert report["ready"] is True, report
    states = {row["key"]: row["state"] for row in report["members"]}
    assert states == {"A": "green", "B": "green"}, states
    print("every member green and fresh at the snapshot head sha exits 0")


def case_texit_2() -> None:
    snap = snapshot(BASE)
    evidence = BASE / "ev"
    receipt(evidence, "A", sha="head-OLD")
    receipt(evidence, "B")
    proc = check_cli(snap, evidence)
    assert proc.returncode == 1, f"exit {proc.returncode}: {proc.stdout}{proc.stderr}"
    assert "A: stale" in proc.stdout, proc.stdout
    print("a deliberately stale receipt exits 1 and names A")


def case_texit_3() -> None:
    snap = snapshot(BASE)
    red = BASE / "ev-red"
    receipt(red, "A")
    receipt(red, "B", verdict="red")
    proc = check_cli(snap, red)
    assert proc.returncode == 1, f"red exit {proc.returncode}: {proc.stdout}{proc.stderr}"
    assert "B: red" in proc.stdout, proc.stdout
    missing = BASE / "ev-missing"
    receipt(missing, "B")
    proc = check_cli(snap, missing)
    assert proc.returncode == 1, f"missing exit {proc.returncode}: {proc.stdout}{proc.stderr}"
    assert "A: missing" in proc.stdout, proc.stdout
    print("a red member and a missing receipt exit 1 and name the member")


STUB = """#!/usr/bin/env python3
import json, os, sys
argv = sys.argv[1:]
raw = sys.stdin.read()
name = argv[argv.index("--name") + 1] if "--name" in argv else "?"
log = os.environ.get("TEXIT_LOG")
if log:
    with open(log, "a", encoding="utf-8") as handle:
        handle.write(json.dumps({"name": name, "input": json.loads(raw) if raw.strip() else {}}) + "\\n")
if name.endswith(".list"):
    print(json.dumps({"items": [{"id": "row-1", "tranche_id": "tr-4"}]}))
else:
    print(json.dumps({"ok": True, "id": "row-1"}))
"""


def case_texit_4() -> None:
    snap = snapshot(BASE)
    green = BASE / "ev-green"
    receipt(green, "A")
    receipt(green, "B")
    stale = BASE / "ev-stale"
    receipt(stale, "A", sha="head-OLD")
    receipt(stale, "B")
    red = BASE / "ev-red"
    receipt(red, "A")
    receipt(red, "B", verdict="red")
    missing = BASE / "ev-missing"
    receipt(missing, "B")
    stub = BASE / "stub.py"
    stub.write_text(STUB, encoding="utf-8")
    log = BASE / "calls.jsonl"
    evidence_file = BASE / "evidence.txt"
    evidence_file.write_text("harness evidence\n", encoding="utf-8")
    command = f"{sys.executable} -I {stub}"

    def record(action: str, payload: dict, *, gate_evidence: Path | None, gate: bool = True):
        if log.exists():
            log.unlink()
        argv = [
            sys.executable,
            "-I",
            str(ROOT / "scripts" / "programme-record.py"),
            "--action",
            action,
            "--input",
            json.dumps(payload),
            "--read-action",
            "tranches.list" if action == "tranches.authorise" else "tranches.review_list",
            "--read-input",
            json.dumps({"programme_id": "p1"}),
            "--evidence",
            str(evidence_file),
            "--command",
            command,
        ]
        if gate:
            argv += ["--gate-snapshot", str(snap)]
        if gate_evidence is not None:
            argv += ["--gate-evidence-dir", str(gate_evidence)]
        env = dict(os.environ)
        env["TEXIT_LOG"] = str(log)
        proc = run(argv, env=env)
        calls = []
        if log.exists():
            calls = [json.loads(line) for line in log.read_text(encoding="utf-8").splitlines() if line.strip()]
        return proc, calls

    # Green and fresh: authorise and continue review are recorded and read back.
    proc, calls = record("tranches.authorise", {"review_id": "rev-4"}, gate_evidence=green)
    assert proc.returncode == 0, f"green authorise refused: {proc.stdout}{proc.stderr}"
    assert [c["name"] for c in calls] == ["tranches.authorise", "tranches.list"], calls
    proc, calls = record("tranches.review", {"id": "tr-4", "decision": "continue"}, gate_evidence=green)
    assert proc.returncode == 0, f"green review refused: {proc.stdout}{proc.stderr}"
    assert [c["name"] for c in calls] == ["tranches.review", "tranches.review_list"], calls

    # Stale receipt: both passing acts are refused and no transport is invoked.
    for action, payload in (
        ("tranches.authorise", {"review_id": "rev-4"}),
        ("tranches.review", {"id": "tr-4", "decision": "continue"}),
    ):
        proc, calls = record(action, payload, gate_evidence=stale)
        assert proc.returncode != 0, f"stale {action} was not refused: {proc.stdout}"
        assert "stale" in (proc.stdout + proc.stderr).lower(), proc.stdout + proc.stderr
        assert calls == [], f"stale {action} invoked transport: {calls}"

    # Red member and missing receipt refuse likewise.
    proc, calls = record("tranches.review", {"id": "tr-4", "decision": "continue"}, gate_evidence=red)
    assert proc.returncode != 0 and "red" in (proc.stdout + proc.stderr).lower(), proc.stdout + proc.stderr
    assert calls == [], calls
    proc, calls = record("tranches.authorise", {"review_id": "rev-4"}, gate_evidence=missing)
    assert proc.returncode != 0 and "missing" in (proc.stdout + proc.stderr).lower(), proc.stdout + proc.stderr
    assert calls == [], calls

    # A passing act without --gate-snapshot is refused before any transport call.
    proc, calls = record("tranches.authorise", {"review_id": "rev-4"}, gate_evidence=None, gate=False)
    assert proc.returncode != 0 and "gate-snapshot" in (proc.stdout + proc.stderr).lower(), proc.stdout + proc.stderr
    assert calls == [], calls

    # A pause review authorises nothing and is recorded without the gate.
    proc, calls = record("tranches.review", {"id": "tr-4", "decision": "pause"}, gate_evidence=None, gate=False)
    assert proc.returncode == 0, f"pause review refused: {proc.stdout}{proc.stderr}"
    assert [c["name"] for c in calls] == ["tranches.review", "tranches.review_list"], calls
    print("passing review/authorisation refuse on an unmet exit and record on a green exit")


def audit_gaps(snap: Path, evidence: Path, out: Path) -> list[dict]:
    proc = run(
        [
            sys.executable,
            "-I",
            str(ROOT / "scripts" / "audit-programme-conformance.py"),
            "--snapshot",
            str(snap),
            "--seed-dir",
            str(ROOT / "seed"),
            "--standard",
            str(ROOT / "governance" / "conformance.json"),
            "--repo-root",
            str(ROOT),
            "--out",
            str(out),
            "--report",
            "--evidence-dir",
            str(evidence),
        ]
    )
    report_path = out / "conformance-gap-register.json"
    assert report_path.is_file(), f"no audit report (exit {proc.returncode}): {proc.stdout}{proc.stderr}"
    return json.loads(report_path.read_text(encoding="utf-8")).get("gaps", [])


def case_texit_5() -> None:
    audit_root = BASE / "audit"
    snap = snapshot(audit_root)
    write(
        snap / "programme.json",
        {
            "programme": [{"id": "pg1", "name": "gate fixture", "status": "active"}],
            "projects": [
                {
                    "id": "pA",
                    "key": "A",
                    "programme_id": "pg1",
                    "status": "active",
                    "created_at": "2026-12-25T00:00:00Z",
                    "meta": {"tranche": 4},
                }
            ],
        },
    )
    write(snap / "artefacts.json", {"governed_assets": [], "documents": []})
    write(
        snap / "architecture.json",
        {
            "profiles": [],
            "standard": [],
            "artifacts": [],
            "links": [],
            "contracts": [],
            "compliance_reviews": [],
            "waivers": [],
            "board": [],
        },
    )
    write(snap / "coverage.json", {"projects": []})
    (audit_root / "docs").mkdir(parents=True, exist_ok=True)
    (audit_root / "docs" / "outputs.js").write_text(
        "window.CONVEYOR_OUTPUTS = null;\n", encoding="utf-8"
    )

    green = BASE / "ev-green"
    receipt(green, "A")
    stale = BASE / "ev-stale"
    receipt(stale, "A", sha="head-OLD")
    red = BASE / "ev-red"
    receipt(red, "A", verdict="red")
    missing = BASE / "ev-missing"
    missing.mkdir(parents=True, exist_ok=True)

    def exit_gaps(evidence: Path, name: str) -> list[dict]:
        gaps = audit_gaps(snap, evidence, BASE / f"out-{name}")
        return [gap for gap in gaps if gap.get("rule") == "tranche_exit_unmet"]

    assert exit_gaps(green, "green") == [], "green-and-fresh produced a tranche_exit_unmet gap"
    for evidence, label in ((stale, "stale"), (red, "red"), (missing, "missing")):
        found = exit_gaps(evidence, label)
        assert found, f"{label} receipt produced no tranche_exit_unmet gap"
        assert any(
            gap.get("severity") == "P0" and gap.get("subject") == "tranche 4 review"
            for gap in found
        ), found
    print("the conformance audit flags an unmet exit as P0 and passes a green fresh one")


def case_texit_6() -> None:
    skill = (ROOT / ".claude" / "skills" / "programme-manager" / "SKILL.md").read_text(
        encoding="utf-8"
    )
    procedure = skill.split("## Procedure", 1)[1].split("## Record", 1)[0]
    refusals = skill.split("## Refusals", 1)[1].split("## Handoffs", 1)[0]
    verify = skill.split("## Verify", 1)[1]
    for needle in (
        "scripts/check-tranche-exit.py --tranche <N> --snapshot <fresh>",
        "tranches.review",
        "tranches.authorise",
        "--gate-snapshot",
        "tranche_exit_unmet",
    ):
        assert needle in procedure, f"the procedure does not name {needle!r}"
    assert "exits 1" in procedure and "refuses" in procedure.lower(), "the procedure lacks the refusal"
    assert "Refused: tranche `<N>` exit unmet" in refusals, "the refusals block lacks the exit refusal"
    assert "check-tranche-exit.py --tranche <N> --snapshot <fresh>" in verify, (
        "the Verify block lacks the exit-check command"
    )
    print("the programme-manager skill names the exit-check precondition and refusal")


CASE_FUNCTIONS = {
    "TEXIT.1": case_texit_1,
    "TEXIT.2": case_texit_2,
    "TEXIT.3": case_texit_3,
    "TEXIT.4": case_texit_4,
    "TEXIT.5": case_texit_5,
    "TEXIT.6": case_texit_6,
}

CASE_FUNCTIONS[CASE]()
PY

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

run_case() { # <id> <message>
  local id="$1" message="$2" rc=0 detail
  detail="$(python3 -I "$TMP/check.py" "$ROOT" "$id" "$TMP" 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ]; then
    ok "$id $message"
  else
    bad "$id $message"
    printf '%s\n' "$detail"
  fi
}

if wants TEXIT.1; then
  run_case TEXIT.1 "every member green and fresh at the snapshot head sha exits 0"
fi
if wants TEXIT.2; then
  run_case TEXIT.2 "a deliberately stale receipt exits 1 and names the stale member"
fi
if wants TEXIT.3; then
  run_case TEXIT.3 "a red member or a missing receipt exits 1 and names the member"
fi
if wants TEXIT.4; then
  run_case TEXIT.4 "a passing tranche review/authorisation is refused when the gate exits 1 and recorded when it exits 0"
fi
if wants TEXIT.5; then
  run_case TEXIT.5 "the conformance audit reports P0 tranche_exit_unmet for a recorded review over red/stale/missing members and none when green and fresh"
fi
if wants TEXIT.6; then
  run_case TEXIT.6 "the programme-manager skill names the exit-check precondition and its refusal"
fi

if [ "$fail" -ne 0 ]; then
  echo "tranche_exit_gate: FAILED"
  exit 1
fi
if [ "$only" = "all" ]; then
  echo "tranche_exit_gate: OK — 6 scenarios"
else
  echo "tranche_exit_gate: OK — $only"
fi
exit 0
