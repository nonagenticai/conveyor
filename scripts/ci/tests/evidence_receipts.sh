#!/usr/bin/env bash
# evidence_receipts.sh — conveyor#4490: the B4 CI-evidence pins for CONTENT, M4, M8, W1, M5A,
# M5B, M5T and M5V and the claims ledger rebuild (close plan B4/B7; status overview §2.1 B4, B7).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/evidence_receipts.sh EVPIN.1
#   bash scripts/ci/tests/evidence_receipts.sh EVPIN.2
#   bash scripts/ci/tests/evidence_receipts.sh          # both
#
# @verify=EVPIN.1 the committed pins docs/evidence/rework/{CONTENT,M4,M8,W1,M5A,M5B,M5T,M5V}/
#               ci-evidence.json validate at the pinned snapshot merge SHA
#               0233ef455da561b144e34d4ec137709d4d5d0cf8 for every --ci-evidence-pin invocation
#               their manifests declare (43 invocations; CONTENT at its own merge run), the two web-e2e spec filters
#               (M5V.3 apps/web/e2e/studio.spec.ts, M5V.10 apps/web/e2e/studio-end-to-end.spec.ts)
#               stay unpinned because the merge-group run has no web e2e job, and a mutated pin
#               (another head SHA, a dropped filter) is refused by
#               verify-project.ci_evidence_pin_problems.
# @verify=EVPIN.2 the claims ledger's project rows for WEBSITE-PROSPECTS, CODING-DRILL and M0
#               name their manifest's <KEY>-baseline gate check in `probe`, and
#               verify-claims.py --check exits 0.
#
# Offline: reads the committed manifests, pins and claims ledger; no network, no clock, no
# database, no compile. Prints one `ok: <id>` line per scenario and exits non-zero on failure;
# an unknown scenario exits 2.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  "" | EVPIN.1 | EVPIN.2) ;;
  *)
    echo "usage: bash scripts/ci/tests/evidence_receipts.sh [EVPIN.1|EVPIN.2]" >&2
    exit 2
    ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import importlib.util
import json
import pathlib
import re
import subprocess
import sys
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
MERGE_SHA = "0233ef455da561b144e34d4ec137709d4d5d0cf8"
RUN_ID = "52213701463"
KEYS = ("CONTENT", "M4", "M8", "W1", "M5A", "M5B", "M5T", "M5V")
# CONTENT is pinned at the merge run whose tree matches its current sources.
PIN_RUNS = {"CONTENT": ("ccadabac0b9fcf760b311d175358786bdd0d6c0a", "52672690626")}
EXPECTED_VALID = 43
EXPECTED_UNPINNED = 2
STALE_ROWS = ("WEBSITE-PROSPECTS", "CODING-DRILL", "M0")
INVOCATION_RE = re.compile(
    r"verify-project\.py --ci-evidence-pin (\S+) --check-id (\S+)((?: --filter '[^']+')+)"
)
FILTER_RE = re.compile(r"--filter '([^']+)'")
FAILURES: list[str] = []


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def fail(identifier: str, message: str) -> None:
    print(f"FAIL: {identifier} {message}")
    FAILURES.append(identifier)


def load_verify():
    spec = importlib.util.spec_from_file_location(
        "verify_project_4490", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def pin_invocations(key: str) -> list[tuple[str, list[str]]]:
    """(check id, --filter targets) for every --ci-evidence-pin invocation in the manifest."""
    manifest = tomllib.loads((ROOT / "acceptance" / "programme" / f"{key}.toml").read_text())
    rows: list[tuple[str, list[str]]] = []
    for check in manifest.get("check", []):
        command = str(check.get("command") or "")
        if "--ci-evidence-pin" not in command:
            continue
        for match in INVOCATION_RE.finditer(command):
            rows.append((match.group(2), FILTER_RE.findall(match.group(3))))
    return rows


def scenario_evpin_1() -> None:
    valid = 0
    unpinned = 0
    for key in KEYS:
        merge_sha, run_id = PIN_RUNS.get(key, (MERGE_SHA, RUN_ID))
        pin_path = ROOT / "docs" / "evidence" / "rework" / key / "ci-evidence.json"
        if not pin_path.is_file():
            fail("EVPIN.1", f"{key}: {pin_path.relative_to(ROOT)} is missing")
            return
        try:
            pin = json.loads(pin_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            fail("EVPIN.1", f"{key}: pin is unreadable: {error}")
            return
        if pin.get("schema") != "gate-evidence/v1":
            fail("EVPIN.1", f"{key}: pin schema is {pin.get('schema')!r}")
            return
        if pin.get("commit") != merge_sha or pin.get("head_sha") != merge_sha:
            fail(
                "EVPIN.1",
                f"{key}: pin head {pin.get('commit')!r}/{pin.get('head_sha')!r} is not the merge SHA {merge_sha}",
            )
            return
        if str(pin.get("run_id")) != run_id:
            fail("EVPIN.1", f"{key}: pin run_id is {pin.get('run_id')!r}, not {run_id}")
            return
        invocations = pin_invocations(key)
        if not invocations:
            fail("EVPIN.1", f"{key}: manifest declares no --ci-evidence-pin invocation")
            return
        for check_id, filters in invocations:
            if not filters:
                fail("EVPIN.1", f"{key} {check_id}: invocation names no --filter")
                return
            argv = [
                sys.executable,
                str(ROOT / "scripts" / "verify-project.py"),
                "--ci-evidence-pin",
                key,
                "--check-id",
                check_id,
                "--merge-sha",
                merge_sha,
            ]
            for target in filters:
                argv += ["--filter", target]
            proc = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
            if any(target.endswith(".spec.ts") for target in filters):
                # The merge-group run has no web e2e job: the pin must NOT claim the spec.
                if proc.returncode == 0 or "does not cover the check's filter" not in (
                    proc.stderr or ""
                ):
                    fail(
                        "EVPIN.1",
                        f"{key} {check_id}: web-e2e filter {filters} must stay unpinned "
                        f"(exit {proc.returncode}: {(proc.stderr or proc.stdout).strip()[-200:]})",
                    )
                    return
                unpinned += 1
                continue
            if proc.returncode != 0:
                fail(
                    "EVPIN.1",
                    f"{key} {check_id}: verify-project --ci-evidence-pin exited {proc.returncode}: "
                    f"{(proc.stderr or proc.stdout).strip()[-300:]}",
                )
                return
            valid += 1
    if valid != EXPECTED_VALID or unpinned != EXPECTED_UNPINNED:
        fail(
            "EVPIN.1",
            f"expected {EXPECTED_VALID} validated and {EXPECTED_UNPINNED} web-e2e-unpinned "
            f"invocations, got {valid} and {unpinned}",
        )
        return
    # Negative arms: a pin at another head and a pin that dropped a filter are refused.
    verify = load_verify()
    pin_path = ROOT / "docs" / "evidence" / "rework" / "M8" / "ci-evidence.json"
    pin = json.loads(pin_path.read_text(encoding="utf-8"))
    other = dict(pin)
    other["commit"] = "0" * 40
    other["head_sha"] = "0" * 40
    problems = verify.ci_evidence_pin_problems(
        other,
        pin_path,
        root=ROOT,
        required_filters=["crates/actions/tests/strategy_capability.rs::strategy_set_carries_elements"],
        project_key="M8",
        check_id="M8-SET",
        merge_sha=MERGE_SHA,
    )
    if not any("not the merge SHA" in problem for problem in problems):
        fail("EVPIN.1", f"a pin at another head was not refused: {problems}")
        return
    dropped = dict(pin)
    dropped["filters"] = [
        target for target in pin.get("filters", []) if not target.endswith("strategy_tenant_isolation")
    ]
    problems = verify.ci_evidence_pin_problems(
        dropped,
        pin_path,
        root=ROOT,
        required_filters=["crates/actions/tests/strategy_capability.rs::strategy_tenant_isolation"],
        project_key="M8",
        check_id="M8-TENANT",
        merge_sha=MERGE_SHA,
    )
    if not any("does not cover the check's filter" in problem for problem in problems):
        fail("EVPIN.1", f"a pin missing a filter was not refused: {problems}")
        return
    ok(
        "EVPIN.1",
        f"{valid} --ci-evidence-pin invocations of CONTENT, M4, M8, W1, M5A, M5B, M5T and M5V "
        f"validate their pins at their merge SHAs; {unpinned} web-e2e spec "
        "filters stay unpinned; a pin at another head or missing a filter is refused",
    )


def scenario_evpin_2() -> None:
    ledger = json.loads((ROOT / "docs" / "evidence" / "claims.json").read_text(encoding="utf-8"))
    rows = {
        str(row.get("id")): row
        for row in ledger.get("rows", [])
        if isinstance(row, dict)
    }
    for key in STALE_ROWS:
        row = rows.get(f"project:{key}")
        if row is None:
            fail("EVPIN.2", f"claims ledger has no project:{key} row")
            return
        manifest = tomllib.loads(
            (ROOT / "acceptance" / "programme" / f"{key}.toml").read_text(encoding="utf-8")
        )
        gates = [str(item) for item in manifest["project"].get("gate_checks", [])]
        if f"{key}-baseline" not in gates:
            fail("EVPIN.2", f"{key}: manifest declares no {key}-baseline gate check")
            return
        probe = str(row.get("probe") or "")
        if f"{key}-baseline" not in probe:
            fail("EVPIN.2", f"project:{key} probe does not name {key}-baseline: {probe!r}")
            return
    proc = subprocess.run(
        [sys.executable, "-I", str(ROOT / "scripts" / "verify-claims.py"), "--check"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        fail(
            "EVPIN.2",
            f"verify-claims.py --check exited {proc.returncode}: "
            f"{(proc.stderr or proc.stdout).strip()[-300:]}",
        )
        return
    ok(
        "EVPIN.2",
        "the claims ledger's project rows for WEBSITE-PROSPECTS, CODING-DRILL and M0 name "
        "their manifest's baseline gate check and verify-claims.py --check exits 0",
    )


SCENARIOS = {"EVPIN.1": scenario_evpin_1, "EVPIN.2": scenario_evpin_2}

for identifier in ([ONLY] if ONLY else list(SCENARIOS)):
    SCENARIOS[identifier]()

if FAILURES:
    sys.exit(1)
PY
