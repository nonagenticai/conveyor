#!/usr/bin/env bash
# Scenario harness for conveyor#4524 — the conformance audit exempts the tranche reviews
# voided by the 2026-12-25 remediation decision R4 and the reviews whose successor tranche is
# retired, and the accepted baseline is pruned shrink-only of the 31 cleared P0 entries.
#
# @verify=TRAUTH.1 a continue review voided by R4 (tranche number <= 13, reviewed_at 2026-12-21) emits neither tranche_review_without_authorisation nor tranche_exit_unmet
# @verify=TRAUTH.2 a continue review whose successor tranche is retired emits neither tranche_review_without_authorisation nor tranche_exit_unmet
# @verify=TRAUTH.3 a non-voided continue review dated after 2026-12-21 whose successor tranche is planned still fires P0 tranche_review_without_authorisation and P0 tranche_exit_unmet
# @verify=TRAUTH.4 the reset script and the audit share one R4 void predicate and the reset plan still names 16 voided reviews
# @verify=TRAUTH.5 the accepted baseline carries 121 P1 entries and no cleared tranche-rule entry, and the baseline acceptance and P0_ALLOWED tests pass
#
# Runnable scenarios drive the conformance audit over throwaway snapshots (no network, no
# design pack required). TRAUTH.4 also runs the reset harness RESET.1 and inspects the one
# shared module; TRAUTH.5 checks the committed baseline and runs the baseline acceptance
# harness, plus the stale-baseline check when docs/design/data is materialised.
#
# Usage: bash scripts/ci/tests/tranche_review_void.sh [TRAUTH.1|TRAUTH.2|TRAUTH.3|TRAUTH.4|TRAUTH.5|all]
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|TRAUTH.1|TRAUTH.2|TRAUTH.3|TRAUTH.4|TRAUTH.5) ;;
  *) echo "tranche_review_void.sh: unknown argument: $only (want TRAUTH.1..TRAUTH.5 or all)" >&2; exit 2 ;;
esac

TMP="$(mktemp -d "${TMPDIR:-/tmp}/tranche-review-void.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/check.py" <<'PY'
from __future__ import annotations

import importlib.util
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(sys.argv[1]).resolve()
CASE = sys.argv[2]
TMP = Path(sys.argv[3])
CLEARED_RULES = {"tranche_exit_unmet", "tranche_review_without_authorisation"}


def fail(message: str) -> None:
    print(message, file=sys.stderr)
    raise SystemExit(1)


def require(condition: bool, message: str) -> None:
    if not condition:
        fail(message)


def write(path: Path, value) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value), encoding="utf-8")


def snapshot(base: Path, *, next_state: str, reviewed_at: str) -> tuple[Path, Path]:
    snap = base / "snap"
    write(
        snap / "manifest.json",
        {
            "schema": "design-snapshot/v1",
            "git_sha": "test-head",
            "generated_at": "2026-12-29T00:00:00Z",
        },
    )
    write(
        snap / "programme.json",
        {
            "programme": [{"id": "pg1", "name": "fixture", "status": "active"}],
            "projects": [
                {
                    "id": "pA",
                    "key": "A",
                    "programme_id": "pg1",
                    "status": "active",
                    "created_at": "2026-12-29T00:00:00Z",
                    "meta": {"tranche": 4},
                }
            ],
        },
    )
    write(
        snap / "msp.json",
        {
            "tranches": [
                {"id": "tr-4", "number": 4, "state": "in_review", "entry_criteria": "x", "exit_criteria": "y"},
                {"id": "tr-5", "number": 5, "state": next_state, "entry_criteria": "x", "exit_criteria": "y"},
            ],
            "tranche_reviews": [
                {
                    "id": "rev-4",
                    "tranche_id": "tr-4",
                    "decision": "continue",
                    "reviewed_at": reviewed_at,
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
    (base / "docs").mkdir(parents=True, exist_ok=True)
    (base / "docs" / "outputs.js").write_text(
        "window.CONVEYOR_OUTPUTS = null;\n", encoding="utf-8"
    )
    evidence = base / "evidence"
    evidence.mkdir(parents=True, exist_ok=True)
    return snap, evidence


def audit_gaps(snap: Path, evidence: Path, out: Path) -> list[dict]:
    proc = subprocess.run(
        [
            sys.executable,
            "-I",
            str(ROOT / "scripts" / "audit-programme-conformance.py"),
            "--snapshot", str(snap),
            "--seed-dir", str(ROOT / "seed"),
            "--standard", str(ROOT / "governance" / "conformance.json"),
            "--repo-root", str(ROOT),
            "--out", str(out),
            "--report",
            "--evidence-dir", str(evidence),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    if "Traceback" in (proc.stdout + proc.stderr):
        fail(f"the audit crashed: {proc.stdout}{proc.stderr}")
    report_path = out / "conformance-gap-register.json"
    require(report_path.is_file(), f"no audit report (exit {proc.returncode}): {proc.stdout}{proc.stderr}")
    return json.loads(report_path.read_text(encoding="utf-8")).get("gaps", [])


def target_gaps(gaps: list[dict]) -> list[dict]:
    return [
        gap
        for gap in gaps
        if gap.get("rule") in CLEARED_RULES and gap.get("subject") == "tranche 4 review"
    ]


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    require(spec is not None and spec.loader is not None, f"cannot load {path}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


if CASE == "TRAUTH.1":
    snap, evidence = snapshot(TMP / "voided", next_state="planned", reviewed_at="2026-12-21T07:56:54Z")
    gaps = target_gaps(audit_gaps(snap, evidence, TMP / "out-voided"))
    require(not gaps, f"an R4-voided continue review still fired: {gaps}")
    print("TRAUTH.1 R4-voided continue emits neither rule")

elif CASE == "TRAUTH.2":
    snap, evidence = snapshot(TMP / "retired", next_state="retired", reviewed_at="2026-12-15T10:53:46Z")
    gaps = target_gaps(audit_gaps(snap, evidence, TMP / "out-retired"))
    require(not gaps, f"a retired-successor continue review still fired: {gaps}")
    print("TRAUTH.2 retired-successor continue emits neither rule")

elif CASE == "TRAUTH.3":
    snap, evidence = snapshot(TMP / "planned", next_state="planned", reviewed_at="2026-12-22T00:00:00Z")
    gaps = target_gaps(audit_gaps(snap, evidence, TMP / "out-planned"))
    by_rule = {gap.get("rule"): gap for gap in gaps}
    for rule in sorted(CLEARED_RULES):
        gap = by_rule.get(rule)
        require(gap is not None, f"non-voided continue with planned successor did not fire {rule}: {gaps}")
        require(gap.get("severity") == "P0", f"{rule} fired at {gap.get('severity')}, expected P0")
    print("TRAUTH.3 non-voided continue with planned successor fires both rules at P0")

elif CASE == "TRAUTH.4":
    audit = load_module("audit_programme_conformance_4524", ROOT / "scripts" / "audit-programme-conformance.py")
    reset = load_module("programme_record_reset_4524", ROOT / "scripts" / "programme-record-reset.py")
    shared = ROOT / "scripts" / "ci" / "tranche_reviews.py"
    require(audit.tranche_review_rules is not None, "the audit did not load the shared tranche_reviews module")
    require(reset.tranche_reviews is audit.tranche_review_rules, "the audit and the reset script do not share one module")
    require(Path(audit.tranche_review_rules.__file__).resolve() == shared.resolve(), "shared module path differs")
    voided = audit.tranche_review_rules.voided_by_reset_r4
    cases = [
        ((13, "2026-12-21T07:59:20Z"), True),
        ((0, "2026-12-21T07:56:54Z"), True),
        ((14, "2026-12-21T20:42:25Z"), False),
        ((13, "2026-12-22T00:00:00Z"), False),
        ((14, "2026-12-15T10:53:46Z"), False),
        ((None, "2026-12-21T00:00:00Z"), False),
    ]
    for (number, reviewed_at), expected in cases:
        got = voided(number, reviewed_at)
        require(got is expected, f"voided_by_reset_r4({number!r}, {reviewed_at!r}) is {got}, expected {expected}")
    proc = subprocess.run(
        ["bash", "scripts/ci/tests/programme_record_reset.sh", "RESET.1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    require(proc.returncode == 0, f"reset harness RESET.1 exit {proc.returncode}: {proc.stdout}{proc.stderr}")
    require("ok: RESET.1" in proc.stdout, f"reset harness did not name RESET.1: {proc.stdout}")
    print("TRAUTH.4 the reset script and audit share one R4 void predicate; RESET.1 passes with 16 reviews_void")

elif CASE == "TRAUTH.5":
    baseline = json.loads((ROOT / "docs" / "evidence" / "conformance-baseline.json").read_text(encoding="utf-8"))
    entries = baseline.get("entries") or []
    require(len(entries) == 121, f"baseline carries {len(entries)} entries, expected 121")
    bad = [f"{entry.get('rule')}:{entry.get('subject')}" for entry in entries if entry.get("rule") in CLEARED_RULES]
    require(not bad, f"baseline still carries cleared tranche-rule entries: {bad}")
    require(all(entry.get("severity") == "P1" for entry in entries), "baseline carries a non-P1 entry")
    for field in ("accepted_at", "accepted_by", "approver", "acceptance_ref", "delegation_ref"):
        require(bool(str(baseline.get(field) or "").strip()), f"baseline header lost {field}")
    for field in ("git_sha", "generated_at", "manifest_sha256", "outputs"):
        require(bool((baseline.get("snapshot") or {}).get(field)), f"baseline snapshot lost {field}")
    safet = (ROOT / "scripts" / "ci" / "tests" / "safet_tranches_15_17.sh").read_text(encoding="utf-8")
    match = re.search(r"P0_ALLOWED = \{(.*?)\}", safet, re.S)
    require(match is not None, "safet_tranches_15_17.sh has no P0_ALLOWED set")
    allowed = re.findall(r'"([^"]+)"', match.group(1))
    remaining_cleared = [
        key for key in allowed if key.startswith(("tranche_exit_unmet:", "tranche_review_without_authorisation:"))
    ]
    require(not remaining_cleared, f"P0_ALLOWED still lists cleared tranche P0 keys: {remaining_cleared}")
    require(len(allowed) == 39, f"P0_ALLOWED carries {len(allowed)} keys, expected the 39 std-pmp keys")
    proc = subprocess.run(
        ["bash", "scripts/ci/tests/conformance_baseline_acceptance.sh"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    require(proc.returncode == 0, f"conformance_baseline_acceptance.sh exit {proc.returncode}: {proc.stdout}{proc.stderr}")
    installed = (ROOT / "docs" / "design" / "data" / "msp.json").is_file()
    if installed:
        stale = subprocess.run(
            [
                sys.executable,
                "-I",
                str(ROOT / "scripts" / "audit-programme-conformance.py"),
                "--snapshot", str(ROOT / "docs" / "design" / "data"),
                "--stale-baseline-check",
                "--baseline", str(ROOT / "docs" / "evidence" / "conformance-baseline.json"),
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        require(
            stale.returncode == 0,
            f"stale-baseline check against the installed snapshot exited {stale.returncode}: {stale.stdout}{stale.stderr}",
        )
    print("TRAUTH.5 baseline is 121 P1 entries with no cleared tranche-rule entry and the counting tests pass")
else:
    fail(f"unknown case {CASE}")
PY

fail=0
ok() { echo "ok: $1 $2"; }
bad() { echo "FAIL: $1 $2" >&2; fail=1; }

run_case() { # <id> <message>
  local id="$1" message="$2" rc=0 detail=""
  detail="$(python3 -I "$TMP/check.py" "$ROOT" "$id" "$TMP" 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ]; then
    ok "$id" "$message"
  else
    bad "$id" "$message"
    printf '%s\n' "$detail" >&2
  fi
}

if [ "$only" = "all" ] || [ "$only" = "TRAUTH.1" ]; then
  run_case TRAUTH.1 "R4-voided continue review emits neither tranche rule"
fi
if [ "$only" = "all" ] || [ "$only" = "TRAUTH.2" ]; then
  run_case TRAUTH.2 "retired-successor continue review emits neither tranche rule"
fi
if [ "$only" = "all" ] || [ "$only" = "TRAUTH.3" ]; then
  run_case TRAUTH.3 "non-voided continue with planned successor fires both rules at P0"
fi
if [ "$only" = "all" ] || [ "$only" = "TRAUTH.4" ]; then
  run_case TRAUTH.4 "reset and audit share one R4 void predicate; RESET.1 names 16 reviews_void"
fi
if [ "$only" = "all" ] || [ "$only" = "TRAUTH.5" ]; then
  run_case TRAUTH.5 "baseline is 121 P1 entries, no cleared tranche-rule entry, counting tests pass"
fi

if [ "$fail" -ne 0 ]; then
  echo "tranche_review_void: FAILED" >&2
  exit 1
fi
if [ "$only" = "all" ]; then
  echo "tranche_review_void: OK"
fi
