#!/usr/bin/env bash
# conveyor#4330 — close plan B5 / status overview §1.4: the evidence checkers must run in CI
# against the REAL tree (the design-pack DATA list), not only against fixtures.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/evidence_checkers_wiring.sh EVIDWIRE.1
#   bash scripts/ci/tests/evidence_checkers_wiring.sh          # runs every scenario
#
# @verify=EVIDWIRE.1 scripts/check-remediation-plan.py --check exits 0 over the real tree, its
#   exact command is listed by `scripts/ci/design-pack.sh --list --data`, and removing the DATA
#   entry from a copy of design-pack.sh is refused by the wiring rule (mutation control).
# @verify=EVIDWIRE.2 scripts/check-development-project-deliveries.py --check exits 0 over the
#   real tree, its exact command is listed by `scripts/ci/design-pack.sh --list --data`, and
#   removing the DATA entry from a copy of design-pack.sh is refused (mutation control).
# @verify=EVIDWIRE.3 the G1–G9 nine-gate evaluator is wired in the DATA list for T0; run against
#   the installed design-pack snapshot it exits 0 (the report was produced) and leaves the
#   repository tree unchanged; a snapshot directory with no programme.json is refused with
#   exit 2 (the wiring cannot pass on an unreadable snapshot). Skipped, named, when the design
#   pack is not installed in this checkout (checks-fast carries no pack).
# @verify=EVIDWIRE.4 this harness is named in scripts/ci/tests/ci_wiring.sh, ci_wiring.sh is run
#   by the checks-fast job of ci-public.yml, and the harness's @verify ids audit clean (no
#   missing-id).
#
# Offline: runs the real checkers over the committed tree and the installed snapshot; no
# network, no clock, no database, no compile. Prints one `ok: <id>` / `FAIL: <id>` line per
# scenario and exits non-zero on failure; unknown scenario exits 2.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

scenario="${1:-}"
case "$scenario" in
  ""|EVIDWIRE.1|EVIDWIRE.2|EVIDWIRE.3|EVIDWIRE.4) ;;
  *) echo "evidence_checkers_wiring: unknown scenario $scenario" >&2; exit 2 ;;
esac

python3 -I - "$scenario" <<'PY'
from __future__ import annotations

import pathlib
import shlex
import subprocess
import sys
import tempfile

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
DESIGN_PACK = ROOT / "scripts" / "ci" / "design-pack.sh"
WIRING = ROOT / "scripts" / "ci" / "tests" / "ci_wiring.sh"
WORKFLOW = ROOT / ".github" / "workflows" / "ci-public.yml"
HARNESS = "scripts/ci/tests/evidence_checkers_wiring.sh"

REMEDIATION = "python3 -I scripts/check-remediation-plan.py --check"
DELIVERIES = "python3 -I scripts/check-development-project-deliveries.py --check"
EVALUATOR = "python3 -I scripts/ci/nine_gate_evaluator.py --project T0 --quiet"

FAILURES: list[str] = []


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def fail(identifier: str, message: str) -> None:
    print(f"FAIL: {identifier} {message}")
    FAILURES.append(identifier)


def run(argv: list[str], cwd: pathlib.Path = ROOT) -> subprocess.CompletedProcess[str]:
    return subprocess.run(argv, cwd=cwd, capture_output=True, text=True, check=False)


def data_listing() -> list[str]:
    proc = run(["bash", str(DESIGN_PACK), "--list", "--data"])
    if proc.returncode != 0:
        raise RuntimeError(f"design-pack.sh --list --data exited {proc.returncode}: {proc.stderr.strip()}")
    return [line for line in proc.stdout.splitlines() if line.strip()]


def wiring_gaps(design_pack_text: str, expected: list[str]) -> list[str]:
    """Pure wiring rule: every real-tree checker must be an exact DATA-list entry.

    The mutation controls below call this with an entry removed from a copy of design-pack.sh
    and require a gap — a wiring rule that cannot fail is not a gate.
    """
    gaps: list[str] = []
    for entry in expected:
        needle = f'"{entry}"'
        if needle not in design_pack_text:
            gaps.append(f"design-pack.sh DATA carries no entry {needle}")
    return gaps


def checker_scenario(identifier: str, entry: str, marker: str, expected_word: str) -> None:
    # 1. the real-tree check exits 0 and names its reconciliation line
    proc = run(shlex.split(entry))
    if proc.returncode != 0:
        fail(
            identifier,
            f"{entry} exited {proc.returncode} over the real tree: "
            f"{(proc.stderr or proc.stdout).strip()[-300:]}",
        )
        return
    if expected_word not in proc.stdout:
        fail(identifier, f"{entry} printed no {expected_word!r} line: {proc.stdout.strip()[:200]}")
        return

    # 2. the exact command is listed by the one design-pack DATA list
    listing = data_listing()
    if entry not in listing:
        fail(identifier, f"scripts/ci/design-pack.sh --list --data does not list {entry!r}")
        return
    text = DESIGN_PACK.read_text(encoding="utf-8")
    if wiring_gaps(text, [entry]):
        fail(identifier, f"design-pack.sh text does not carry the DATA entry for {entry!r}")
        return

    # 3. mutation control: removing the entry is refused by the same rule
    mutant = text.replace(f'  "{entry}"\n', "")
    if mutant == text:
        fail(identifier, f"mutation control could not remove the DATA entry for {entry!r}")
        return
    if not wiring_gaps(mutant, [entry]):
        fail(identifier, f"mutation control: wiring rule accepted design-pack.sh without {entry!r}")
        return

    ok(identifier, f"{marker}; DATA entry present in design-pack.sh and removal is refused")


def scenario_evidwire1() -> None:
    checker_scenario("EVIDWIRE.1", REMEDIATION, "check-remediation-plan.py --check exits 0", "ok:")


def scenario_evidwire2() -> None:
    checker_scenario(
        "EVIDWIRE.2",
        DELIVERIES,
        "check-development-project-deliveries.py --check exits 0",
        "reconciled",
    )


def scenario_evidwire3() -> None:
    text = DESIGN_PACK.read_text(encoding="utf-8")
    if wiring_gaps(text, [EVALUATOR]):
        fail("EVIDWIRE.3", f"design-pack.sh DATA carries no entry {EVALUATOR!r}")
        return
    if EVALUATOR not in data_listing():
        fail("EVIDWIRE.3", f"design-pack.sh --list --data does not list {EVALUATOR!r}")
        return
    mutant = text.replace(f'  "{EVALUATOR}"\n', "")
    if mutant == text or not wiring_gaps(mutant, [EVALUATOR]):
        fail("EVIDWIRE.3", "mutation control: wiring rule accepted design-pack.sh without the evaluator entry")
        return

    snapshot = ROOT / "docs" / "design" / "data"
    if not (snapshot / "manifest.json").is_file():
        ok("EVIDWIRE.3", "skipped: design pack not installed (DATA entry asserted; evaluator run deferred to design-data)")
        return
    # 1. run against the real installed snapshot: exit 0 (report produced) and no tracked change
    before = run(["git", "status", "--porcelain"])
    proc = run(EVALUATOR.split())
    after = run(["git", "status", "--porcelain"])
    if proc.returncode != 0:
        fail(
            "EVIDWIRE.3",
            f"nine_gate_evaluator.py --project T0 exited {proc.returncode} against the real snapshot: "
            f"{proc.stderr.strip()[-300:]}",
        )
        return
    if before.stdout != after.stdout:
        fail("EVIDWIRE.3", "nine_gate_evaluator.py modified the repository tree")
        return
    # 2. negative arm: a snapshot with no programme.json is refused (exit 2), never a pass
    with tempfile.TemporaryDirectory(prefix="evidwire-empty-") as empty:
        negative = run(
            [
                sys.executable,
                "-I",
                str(ROOT / "scripts" / "ci" / "nine_gate_evaluator.py"),
                "--project",
                "T0",
                "--snapshot",
                empty,
                "--quiet",
            ]
        )
    if negative.returncode != 2:
        fail(
            "EVIDWIRE.3",
            f"an unreadable snapshot did not exit 2: rc={negative.returncode} {negative.stderr.strip()[:200]}",
        )
        return
    ok(
        "EVIDWIRE.3",
        "nine_gate_evaluator.py --project T0 exits 0 against the installed snapshot, leaves the tree "
        "unchanged, and refuses an unreadable snapshot with exit 2",
    )


def scenario_evidwire4() -> None:
    wiring = WIRING.read_text(encoding="utf-8")
    if f"bash {HARNESS} || fail=1" not in wiring:
        fail("EVIDWIRE.4", f"scripts/ci/tests/ci_wiring.sh does not call {HARNESS}")
        return
    workflow = WORKFLOW.read_text(encoding="utf-8")
    if "bash scripts/ci/tests/ci_wiring.sh" not in workflow:
        fail("EVIDWIRE.4", "the checks-fast job of ci-public.yml does not run scripts/ci/tests/ci_wiring.sh")
        return
    audit = run(
        [
            sys.executable,
            "-I",
            str(ROOT / "scripts" / "ci" / "verify_id_audit.py"),
            "--fail-on",
            "missing-id",
            "--json",
            str(ROOT / HARNESS),
        ]
    )
    if audit.returncode != 0:
        fail(
            "EVIDWIRE.4",
            f"verify_id_audit reported a missing-id: {audit.stdout.strip()[:300]} {audit.stderr.strip()[:200]}",
        )
        return
    ok(
        "EVIDWIRE.4",
        "ci_wiring.sh calls this harness, checks-fast runs ci_wiring.sh, and the @verify ids audit clean",
    )


SCENARIOS = {
    "EVIDWIRE.1": scenario_evidwire1,
    "EVIDWIRE.2": scenario_evidwire2,
    "EVIDWIRE.3": scenario_evidwire3,
    "EVIDWIRE.4": scenario_evidwire4,
}
for identifier in ([ONLY] if ONLY else list(SCENARIOS)):
    SCENARIOS[identifier]()

if FAILURES:
    sys.exit(1)
PY
