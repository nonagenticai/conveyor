#!/usr/bin/env python3
"""Executed offline checks for gap unit #3419 (keybind_gap_coding-toolkit.sh).

Each group runs real repository gates/scripts with their own arguments and exit codes on the
committed tree (and, where they take one, a temporary fixture directory).  No network, no
database, no Rust compile, no Playwright.  The harness keeps the @verify tags and prints the
readable verdict lines; this helper only exits 0/1 and prints diagnostics on failure.

Usage: python3 -I scripts/ci/tests/keybind_gap_3419/execute_checks.py <group>
       groups: 2092 2124 2345 2379 2410 2453 3031 3050
"""

from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]


def _run(args: list[str], *, timeout: int = 90) -> subprocess.CompletedProcess[str]:
    env = os.environ.copy()
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    return subprocess.run(
        args,
        cwd=str(ROOT),
        env=env,
        capture_output=True,
        text=True,
        timeout=timeout,
    )


def _py(*args: str, timeout: int = 90) -> subprocess.CompletedProcess[str]:
    return _run(["python3", "-I", *args], timeout=timeout)


def _expect_ok(
    label: str,
    proc: subprocess.CompletedProcess[str],
    errors: list[str],
    *,
    contains: tuple[str, ...] = (),
) -> bool:
    if proc.returncode != 0:
        detail = (proc.stderr or proc.stdout).strip()[-400:]
        errors.append(f"{label} exited {proc.returncode}: {detail}")
        return False
    combined = proc.stdout + proc.stderr
    for needle in contains:
        if needle not in combined:
            errors.append(f"{label} output lacks {needle!r}")
    return True


def check_2092(errors: list[str]) -> None:
    _expect_ok(
        "check-t15-tool-gate.py --self-test",
        _py("scripts/check-t15-tool-gate.py", "--self-test"),
        errors,
        contains=("t15-tool-gate:",),
    )
    _expect_ok(
        "check-t14-toolkit-gate.py --self-test",
        _py("scripts/check-t14-toolkit-gate.py", "--self-test"),
        errors,
        contains=("t14-toolkit-gate:",),
    )
    _expect_ok(
        "check-registry-invariants.py --quiet",
        _py("scripts/check-registry-invariants.py", "--quiet"),
        errors,
    )


def check_2124(errors: list[str]) -> None:
    check_2092(errors)
    _expect_ok(
        "apply-tenant-tool-bindings.py --self-test",
        _py("scripts/ci/apply-tenant-tool-bindings.py", "--self-test"),
        errors,
        contains=("apply-tenant-tool-bindings self-test passed",),
    )
    _expect_ok(
        "check-agent-wiring.py --self-test",
        _py("scripts/check-agent-wiring.py", "--self-test"),
        errors,
        contains=("OK: self-test",),
    )


def check_2345(errors: list[str]) -> None:
    _expect_ok(
        "check-registry-invariants.py --quiet",
        _py("scripts/check-registry-invariants.py", "--quiet"),
        errors,
    )
    _expect_ok(
        "check-agent-wiring.py --self-test",
        _py("scripts/check-agent-wiring.py", "--self-test"),
        errors,
        contains=("OK: self-test",),
    )
    _expect_ok(
        "check-t14-toolkit-gate.py --self-test",
        _py("scripts/check-t14-toolkit-gate.py", "--self-test"),
        errors,
        contains=("t14-toolkit-gate:",),
    )


def check_2379(errors: list[str]) -> None:
    _expect_ok(
        "check-agent-wiring.py --self-test",
        _py("scripts/check-agent-wiring.py", "--self-test"),
        errors,
        contains=("OK: self-test",),
    )
    _expect_ok(
        "check-agent-wiring.py tree check",
        _py("scripts/check-agent-wiring.py"),
        errors,
        contains=("OK: the agent wiring is decided, granted and prompted",),
    )
    _expect_ok(
        "check-registry-invariants.py --quiet",
        _py("scripts/check-registry-invariants.py", "--quiet"),
        errors,
    )
    _expect_ok(
        "check-t14-toolkit-gate.py --self-test",
        _py("scripts/check-t14-toolkit-gate.py", "--self-test"),
        errors,
        contains=("t14-toolkit-gate:",),
    )


def check_2410(errors: list[str]) -> None:
    _expect_ok(
        "check-registry-invariants.py --quiet",
        _py("scripts/check-registry-invariants.py", "--quiet"),
        errors,
    )
    _expect_ok(
        "check-s04-registry-gate.py --self-test",
        _py("scripts/check-s04-registry-gate.py", "--self-test"),
        errors,
        contains=("s04-registry-gate:",),
    )
    _expect_ok(
        "check-s09-feature-gate.py --self-test",
        _py("scripts/check-s09-feature-gate.py", "--self-test"),
        errors,
        contains=("s09-feature-gate:",),
    )
    _expect_ok(
        "check-agent-wiring.py --self-test",
        _py("scripts/check-agent-wiring.py", "--self-test"),
        errors,
        contains=("OK: self-test",),
    )
    _expect_ok(
        "check-t14-toolkit-gate.py --self-test",
        _py("scripts/check-t14-toolkit-gate.py", "--self-test"),
        errors,
        contains=("t14-toolkit-gate:",),
    )


def check_2453(errors: list[str]) -> None:
    _expect_ok(
        "check-s13-process-gate.py --self-test",
        _py("scripts/check-s13-process-gate.py", "--self-test"),
        errors,
        contains=("s13-process-gate:",),
    )
    _expect_ok(
        "check-s11-procedure-gate.py --self-test",
        _py("scripts/check-s11-procedure-gate.py", "--self-test"),
        errors,
        contains=("s11-procedure-gate:",),
    )
    _expect_ok(
        "check-t16-sop-gate.py --self-test",
        _py("scripts/check-t16-sop-gate.py", "--self-test"),
        errors,
        contains=("t16-sop-gate:",),
    )
    _expect_ok(
        "check-registry-invariants.py --quiet",
        _py("scripts/check-registry-invariants.py", "--quiet"),
        errors,
    )


def check_3031(errors: list[str]) -> None:
    _expect_ok(
        "check-registry-invariants.py --quiet",
        _py("scripts/check-registry-invariants.py", "--quiet"),
        errors,
    )


def check_3050(errors: list[str]) -> None:
    _expect_ok(
        "check-registry-invariants.py --quiet",
        _py("scripts/check-registry-invariants.py", "--quiet"),
        errors,
    )
    _expect_ok(
        "served-spec-lock.py (real CLI test with temp git repos)",
        _py("scripts/ci/tests/served-spec-lock.py"),
        errors,
        contains=("PASS",),
    )
    _expect_ok(
        "apply-tenant-tool-bindings.py --self-test",
        _py("scripts/ci/apply-tenant-tool-bindings.py", "--self-test"),
        errors,
        contains=("apply-tenant-tool-bindings self-test passed",),
    )
    _expect_ok(
        "check-agent-wiring.py --self-test",
        _py("scripts/check-agent-wiring.py", "--self-test"),
        errors,
        contains=("OK: self-test",),
    )
    _expect_ok(
        "check-t14-toolkit-gate.py --self-test",
        _py("scripts/check-t14-toolkit-gate.py", "--self-test"),
        errors,
        contains=("t14-toolkit-gate:",),
    )


CHECKS = {
    "2092": check_2092,
    "2124": check_2124,
    "2345": check_2345,
    "2379": check_2379,
    "2410": check_2410,
    "2453": check_2453,
    "3031": check_3031,
    "3050": check_3050,
}


def main(argv: list[str]) -> int:
    if len(argv) != 1 or argv[0] not in CHECKS:
        print(
            "usage: execute_checks.py <" + "|".join(CHECKS) + ">",
            file=sys.stderr,
        )
        return 2
    errors: list[str] = []
    CHECKS[argv[0]](errors)
    for error in errors:
        print(f"keybind_gap_3419[{argv[0]}]: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
