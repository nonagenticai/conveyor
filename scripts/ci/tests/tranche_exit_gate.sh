#!/usr/bin/env bash
# tranche_exit_gate.sh — U3.5 tranche-exit gate harness (conveyor#3734).
#
# @verify=TEXIT.1 every member green and fresh at the snapshot head sha exits 0
# @verify=TEXIT.2 a deliberately stale receipt or invalid/other-head snapshot manifest exits 1
# @verify=TEXIT.3 a red, checkless-green, malformed or missing member exits 1 and names the member
# @verify=TEXIT.4 a passing tranche review/authorisation act is refused when the gate exits 1 and recorded when it exits 0
# @verify=TEXIT.5 the conformance audit reports P0 tranche_exit_unmet for a recorded review over red/stale/malformed/checkless/missing members and none when green and fresh
# @verify=TEXIT.6 the programme-manager skill names the exit-check precondition and its refusal
# @verify=TEXIT.7 a missing-receipt reason names a repo-relative path, never a checkout or home path
#
# Offline: builds throwaway snapshots, receipt directories and a fake programme-record transport
# under a temp directory; no network, no live record and no compilation.
#
# Usage: bash scripts/ci/tests/tranche_exit_gate.sh [TEXIT.1|TEXIT.2|TEXIT.3|TEXIT.4|TEXIT.5|TEXIT.6|TEXIT.7|all]
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|TEXIT.1|TEXIT.2|TEXIT.3|TEXIT.4|TEXIT.5|TEXIT.6|TEXIT.7) ;;
  *)
    echo "usage: bash scripts/ci/tests/tranche_exit_gate.sh [TEXIT.1|TEXIT.2|TEXIT.3|TEXIT.4|TEXIT.5|TEXIT.6|TEXIT.7|all]" >&2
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
HEAD = "1" * 40
OLD = "0" * 40


def write(path: Path, value) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value), encoding="utf-8")


def snapshot(
    root: Path,
    *,
    head: str = HEAD,
    generated_at: str | None = "2026-12-25T00:00:00Z",
    include_sha: bool = True,
) -> Path:
    snap = root / "snap"
    manifest: dict[str, object] = {"schema": "design-snapshot/v1"}
    if include_sha:
        manifest["git_sha"] = head
    if generated_at is not None:
        manifest["generated_at"] = generated_at
    write(snap / "manifest.json", manifest)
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


def receipt(
    evidence: Path,
    key: str,
    *,
    verdict: str = "green",
    sha: str | None = HEAD,
    checks=None,
    snapshot_value=None,
) -> None:
    if snapshot_value is None:
        snapshot_value = {"git_sha": sha} if sha is not None else {}
    write(
        evidence / f"{key}.json",
        {
            "project": key,
            "verdict": verdict,
            "snapshot": snapshot_value,
            "checks": (
                [{"id": f"{key}-project", "result": "pass"}] if checks is None else checks
            ),
        },
    )


def run(cmd: list[str], env: dict[str, str] | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, capture_output=True, text=True, env=env, check=False)


def check_cli(
    snap: Path,
    evidence: Path,
    *,
    expect_sha: str | None = None,
    json_out: Path | None = None,
):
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
    if expect_sha is not None:
        cmd += ["--expect-sha", expect_sha]
    if json_out is not None:
        cmd += ["--json-out", str(json_out)]
    return run(cmd)


def no_traceback(proc: subprocess.CompletedProcess) -> None:
    assert "Traceback" not in proc.stderr and "Traceback" not in proc.stdout, (
        f"a traceback leaked: {proc.stderr}{proc.stdout}"
    )


def case_texit_1() -> None:
    snap = snapshot(BASE)
    evidence = BASE / "ev"
    receipt(evidence, "A")
    receipt(evidence, "B")
    json_out = BASE / "exit.json"
    proc = check_cli(snap, evidence, json_out=json_out)
    assert proc.returncode == 0, f"exit {proc.returncode}: {proc.stdout}{proc.stderr}"
    assert "exit criteria hold" in proc.stdout, proc.stdout
    report = json.loads(json_out.read_text(encoding="utf-8"))
    assert report["ready"] is True, report
    states = {row["key"]: row["state"] for row in report["members"]}
    assert states == {"A": "green", "B": "green"}, states
    expected = check_cli(snap, evidence, expect_sha=HEAD)
    assert expected.returncode == 0, f"expect-sha head refused: {expected.stdout}{expected.stderr}"
    print("every member green and fresh at the snapshot head sha exits 0")


def case_texit_2() -> None:
    snap = snapshot(BASE)
    evidence = BASE / "ev"
    receipt(evidence, "A", sha=OLD)
    receipt(evidence, "B")
    proc = check_cli(snap, evidence)
    assert proc.returncode == 1, f"exit {proc.returncode}: {proc.stdout}{proc.stderr}"
    assert "A: stale" in proc.stdout, proc.stdout

    # A snapshot manifest with no git_sha is not "green and fresh".
    snap2 = snapshot(BASE / "nosha", include_sha=False)
    ev2 = BASE / "ev2"
    receipt(ev2, "A")
    receipt(ev2, "B")
    proc = check_cli(snap2, ev2)
    assert proc.returncode == 1, f"no-git_sha exit {proc.returncode}: {proc.stdout}"
    assert "exit criteria hold" not in proc.stdout, proc.stdout
    assert "git_sha" in proc.stdout, proc.stdout
    no_traceback(proc)

    # A snapshot manifest with no generated_at is refused.
    snap3 = snapshot(BASE / "nogen", generated_at=None)
    proc = check_cli(snap3, ev2)
    assert proc.returncode == 1, f"no-generated_at exit {proc.returncode}: {proc.stdout}"
    assert "generated_at" in proc.stdout, proc.stdout

    # An explicit --expect-sha that disagrees with the manifest refuses the snapshot.
    proc = check_cli(snap, ev2, expect_sha=OLD)
    assert proc.returncode == 1, f"expect-sha mismatch exit {proc.returncode}: {proc.stdout}"
    assert OLD in proc.stdout, proc.stdout
    print("a stale receipt and invalid or other-head snapshot manifests exit 1")


def case_texit_3() -> None:
    snap = snapshot(BASE)
    red = BASE / "ev-red"
    receipt(red, "A")
    receipt(red, "B", verdict="red")
    proc = check_cli(snap, red)
    assert proc.returncode == 1, f"red exit {proc.returncode}: {proc.stdout}{proc.stderr}"
    assert "B: red" in proc.stdout, proc.stdout

    checkless = BASE / "ev-checkless"
    receipt(checkless, "A", checks=[])
    receipt(checkless, "B")
    proc = check_cli(snap, checkless)
    assert proc.returncode == 1, f"checkless exit {proc.returncode}: {proc.stdout}{proc.stderr}"
    assert "A: red" in proc.stdout and "no checks" in proc.stdout, proc.stdout

    malformed = BASE / "ev-malformed"
    receipt(malformed, "A", snapshot_value="not-an-object", checks=[])
    receipt(malformed, "B")
    proc = check_cli(snap, malformed)
    assert proc.returncode == 1, f"malformed exit {proc.returncode}: {proc.stdout}{proc.stderr}"
    assert "A: red" in proc.stdout and "malformed" in proc.stdout, proc.stdout
    no_traceback(proc)

    nosha = BASE / "ev-nosha"
    receipt(nosha, "A", sha="")
    receipt(nosha, "B")
    proc = check_cli(snap, nosha)
    assert proc.returncode == 1, f"no-sha exit {proc.returncode}: {proc.stdout}{proc.stderr}"
    assert "A: stale" in proc.stdout, proc.stdout

    missing = BASE / "ev-missing"
    receipt(missing, "B")
    proc = check_cli(snap, missing)
    assert proc.returncode == 1, f"missing exit {proc.returncode}: {proc.stdout}{proc.stderr}"
    assert "A: missing" in proc.stdout, proc.stdout
    print("red, checkless-green, malformed, no-sha and missing members exit 1 and name the member")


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
    evidence = snap / "evidence"
    stub = BASE / "stub.py"
    stub.write_text(STUB, encoding="utf-8")
    log = BASE / "calls.jsonl"
    evidence_file = BASE / "evidence.txt"
    evidence_file.write_text("harness evidence\n", encoding="utf-8")
    command = f"{sys.executable} -I {stub}"

    def set_receipts(a_state: str = "green", b_state: str = "green") -> None:
        if evidence.exists():
            for path in evidence.iterdir():
                path.unlink()
        if a_state == "green":
            receipt(evidence, "A")
        elif a_state == "stale":
            receipt(evidence, "A", sha=OLD)
        elif a_state == "checkless":
            receipt(evidence, "A", checks=[])
        elif a_state == "malformed":
            receipt(evidence, "A", snapshot_value="not-an-object", checks=[])
        elif a_state == "missing":
            pass
        if b_state == "green":
            receipt(evidence, "B")
        elif b_state == "red":
            receipt(evidence, "B", verdict="red")

    def record(
        action: str,
        payload: dict,
        *,
        gate: bool = True,
        gate_evidence: bool = True,
        head: str | None = HEAD,
        extra: list[str] | None = None,
    ):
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
        if head is not None:
            argv += ["--gate-head-sha", head]
        if gate_evidence:
            argv += ["--gate-evidence-dir", str(evidence)]
        if extra:
            argv += extra
        env = dict(os.environ, TEXIT_LOG=str(log))
        proc = run(argv, env=env)
        calls = []
        if log.exists():
            calls = [
                json.loads(line)
                for line in log.read_text(encoding="utf-8").splitlines()
                if line.strip()
            ]
        return proc, calls

    def expect_refused(proc, calls, needle: str, label: str) -> None:
        text = (proc.stdout + proc.stderr).lower()
        assert proc.returncode != 0, f"{label} was not refused: {proc.stdout}"
        assert needle.lower() in text, f"{label} refusal lacks {needle!r}: {text[:800]}"
        assert not calls, f"{label} invoked transport: {calls}"

    # Green and fresh: authorise and continue review are recorded and read back.
    set_receipts()
    proc, calls = record("tranches.authorise", {"review_id": "rev-4"})
    assert proc.returncode == 0, f"green authorise refused: {proc.stdout}{proc.stderr}"
    assert [c["name"] for c in calls] == ["tranches.authorise", "tranches.list"], calls
    proc, calls = record("tranches.review", {"id": "tr-4", "decision": "continue"})
    assert proc.returncode == 0, f"green review refused: {proc.stdout}{proc.stderr}"
    assert [c["name"] for c in calls] == ["tranches.review", "tranches.review_list"], calls

    # Stale, red, checkless, malformed and missing receipts refuse both passing acts.
    for a_state, b_state, needle, label in (
        ("stale", "green", "stale", "stale receipt"),
        ("green", "red", "red", "red member"),
        ("checkless", "green", "checks", "checkless green receipt"),
        ("malformed", "green", "malformed", "malformed receipt"),
        ("missing", "green", "missing", "missing receipt"),
    ):
        set_receipts(a_state, b_state)
        for action, payload in (
            ("tranches.authorise", {"review_id": "rev-4"}),
            ("tranches.review", {"id": "tr-4", "decision": "continue"}),
        ):
            proc, calls = record(action, payload)
            expect_refused(proc, calls, needle, f"{label} {action}")
            no_traceback(proc)

    # Invalid manifest (no generated_at or no git_sha) refuses even with green receipts.
    set_receipts()
    write(snap / "manifest.json", {"schema": "design-snapshot/v1", "git_sha": HEAD})
    proc, calls = record("tranches.authorise", {"review_id": "rev-4"})
    expect_refused(proc, calls, "generated_at", "manifest without generated_at")
    write(snap / "manifest.json", {"schema": "design-snapshot/v1", "generated_at": "2026-12-25T00:00:00Z"})
    proc, calls = record("tranches.authorise", {"review_id": "rev-4"})
    expect_refused(proc, calls, "git_sha", "manifest without git_sha")
    write(
        snap / "manifest.json",
        {"schema": "design-snapshot/v1", "git_sha": HEAD, "generated_at": "2026-12-25T00:00:00Z"},
    )

    # An old snapshot at another head than --gate-head-sha is refused.
    proc, calls = record("tranches.authorise", {"review_id": "rev-4"}, head=OLD)
    expect_refused(proc, calls, OLD, "old snapshot head")
    proc, calls = record("tranches.authorise", {"review_id": "rev-4"}, head=None)
    expect_refused(proc, calls, "gate-head-sha", "missing --gate-head-sha")

    # An evidence directory outside the repo default and the snapshot is refused.
    other = BASE / "other-evidence"
    receipt(other, "A")
    receipt(other, "B")
    proc, calls = record(
        "tranches.authorise",
        {"review_id": "rev-4"},
        gate_evidence=False,
        extra=["--gate-evidence-dir", str(other)],
    )
    expect_refused(proc, calls, "gate-evidence-dir", "external evidence directory")

    # A passing act without --gate-snapshot is refused before any transport call.
    proc, calls = record(
        "tranches.authorise", {"review_id": "rev-4"}, gate=False, gate_evidence=False, head=None
    )
    expect_refused(proc, calls, "gate-snapshot", "missing --gate-snapshot")

    # A pause review authorises nothing and is recorded without the gate.
    set_receipts("stale")
    proc, calls = record(
        "tranches.review",
        {"id": "tr-4", "decision": "pause"},
        gate=False,
        gate_evidence=False,
        head=None,
    )
    assert proc.returncode == 0, f"pause review refused: {proc.stdout}{proc.stderr}"
    assert [c["name"] for c in calls] == ["tranches.review", "tranches.review_list"], calls
    print("passing review/authorisation refuse on an unmet or stale exit and record on a green exit")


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
    no_traceback(proc)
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

    def live_a(evidence: Path, name: str) -> list[dict]:
        gaps = audit_gaps(snap, evidence, BASE / f"out-{name}")
        return [gap for gap in gaps if gap.get("rule") == "tranche_exit_unmet"]

    green = BASE / "ev-green"
    receipt(green, "A")
    assert live_a(green, "green") == [], "green-and-fresh produced a tranche_exit_unmet gap"

    for name, build in (
        ("stale", lambda ev: receipt(ev, "A", sha=OLD)),
        ("red", lambda ev: receipt(ev, "A", verdict="red")),
        ("checkless", lambda ev: receipt(ev, "A", checks=[])),
        ("malformed", lambda ev: receipt(ev, "A", snapshot_value="not-an-object", checks=[])),
        ("nosha", lambda ev: receipt(ev, "A", sha="")),
    ):
        evidence = BASE / f"ev-{name}"
        build(evidence)
        found = live_a(evidence, name)
        assert found, f"{name} receipt produced no tranche_exit_unmet gap"
        assert any(
            gap.get("severity") == "P0" and gap.get("subject") == "tranche 4 review"
            for gap in found
        ), found

    missing = BASE / "ev-missing"
    missing.mkdir(parents=True, exist_ok=True)
    assert live_a(missing, "missing"), "missing receipt produced no tranche_exit_unmet gap"

    # A snapshot manifest with no generated_at is refused by the audit too, never a crash.
    nogen_root = BASE / "audit-nogen"
    nogen_snap = snapshot(nogen_root, generated_at=None)
    write(
        nogen_snap / "programme.json",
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
    write(nogen_snap / "artefacts.json", {"governed_assets": [], "documents": []})
    write(
        nogen_snap / "architecture.json",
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
    write(nogen_snap / "coverage.json", {"projects": []})
    (nogen_root / "docs").mkdir(parents=True, exist_ok=True)
    (nogen_root / "docs" / "outputs.js").write_text(
        "window.CONVEYOR_OUTPUTS = null;\n", encoding="utf-8"
    )
    nogen_gaps = [
        gap
        for gap in audit_gaps(nogen_snap, green, BASE / "out-nogen")
        if gap.get("rule") == "tranche_exit_unmet"
    ]
    assert nogen_gaps, "a manifest without generated_at produced no tranche_exit_unmet gap"
    print("the conformance audit flags an unmet exit as P0 and passes a green fresh one")


def case_texit_6() -> None:
    skill = (ROOT / ".claude" / "skills" / "programme-manager" / "SKILL.md").read_text(
        encoding="utf-8"
    )
    procedure = skill.split("## Procedure", 1)[1].split("## Record", 1)[0]
    refusals = skill.split("## Refusals", 1)[1].split("## Handoffs", 1)[0]
    verify = skill.split("## Verify", 1)[1]
    for needle in (
        "--expect-sha <fresh-head-sha>",
        "check-tranche-exit.py --tranche <N> --snapshot <fresh>",
        "tranches.review",
        "tranches.authorise",
        "--gate-snapshot <fresh> --gate-head-sha <fresh-head-sha>",
        "--gate-evidence-dir",
        "generated_at",
        "promote-record.py --apply",
        "tranche_exit_unmet",
    ):
        assert needle in procedure, f"the procedure does not name {needle!r}"
    assert "exits 1" in procedure and "refuses" in procedure.lower(), "the procedure lacks the refusal"
    assert "Refused: tranche `<N>` exit unmet" in refusals, "the refusals block lacks the exit refusal"
    assert "check-tranche-exit.py --tranche <N> --snapshot <fresh> --expect-sha" in verify, (
        "the Verify block lacks the exit-check command with --expect-sha"
    )
    print("the programme-manager skill names the exit-check precondition and refusal")


def case_texit_7() -> None:
    # The reason is published in the derived rework register and the pack: an absolute checkout
    # path (a developer home directory, /home/runner in CI) trips check-data's home-path scan.
    sys.path.insert(0, str(ROOT / "scripts"))
    import tranche_exit_gate as gate

    label = gate.receipt_label(ROOT / "docs" / "evidence" / "rework", "ARCH-BIZ")
    assert label == "docs/evidence/rework/ARCH-BIZ.json", label
    outside = gate.receipt_label(Path("/home/runner/work/conveyor/docs/evidence/rework"), "ARCH-BIZ")
    assert outside == "rework/ARCH-BIZ.json", outside
    assert not outside.startswith("/") and "/home/" not in outside and "/Users/" not in outside
    print("a missing-receipt reason names a repo-relative path, never a checkout or home path")


CASE_FUNCTIONS = {
    "TEXIT.1": case_texit_1,
    "TEXIT.2": case_texit_2,
    "TEXIT.3": case_texit_3,
    "TEXIT.4": case_texit_4,
    "TEXIT.5": case_texit_5,
    "TEXIT.6": case_texit_6,
    "TEXIT.7": case_texit_7,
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
  run_case TEXIT.2 "a deliberately stale receipt or invalid/other-head snapshot manifest exits 1"
fi
if wants TEXIT.3; then
  run_case TEXIT.3 "a red, checkless-green, malformed or missing member exits 1 and names the member"
fi
if wants TEXIT.4; then
  run_case TEXIT.4 "a passing tranche review/authorisation is refused when the gate exits 1 and recorded when it exits 0"
fi
if wants TEXIT.5; then
  run_case TEXIT.5 "the conformance audit reports P0 tranche_exit_unmet for a recorded review over red/stale/malformed/checkless/missing members and none when green and fresh"
fi
if wants TEXIT.6; then
  run_case TEXIT.6 "the programme-manager skill names the exit-check precondition and its refusal"
fi
if wants TEXIT.7; then
  run_case TEXIT.7 "a missing-receipt reason names a repo-relative path, never a checkout or home path"
fi

if [ "$fail" -ne 0 ]; then
  echo "tranche_exit_gate: FAILED"
  exit 1
fi
if [ "$only" = "all" ]; then
  echo "tranche_exit_gate: OK — 7 scenarios"
else
  echo "tranche_exit_gate: OK — $only"
fi
exit 0
