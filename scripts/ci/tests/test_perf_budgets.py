#!/usr/bin/env python3
"""@verify=PERF.1 @verify=PERF.2 @verify=PERF.3 @verify=PERF.4
@verify=PERF.5 @verify=PERF.6 @verify=PERF.7
@verify=pgpin.prefixed.1 @verify=pgpin.version.1

The perf-budgets checker's contract (#2097), driven through its real exit codes:

  - the committed ledger measures every budget; the heavy-queue p95 is computed from the
    recorded samples; the warm-full and docs-only misses are reported with their run ids and do
    not turn the measurement into a failure (PERF.1–PERF.4);
  - an unmeasured budget exits non-zero naming it (PERF.1);
  - two consecutive preflight cache rows are recorded, and a stale row is refused (PERF.5);
  - the database image is postgres:19 and a non-19 pin is refused (PERF.6); the PG_IMAGE needle
    follows the version, not the registry prefix — a mirrored pin passes, a bare pin passes, and
    a wrong version is refused (the #2451 break: a literal needle redded every merge in the queue);
  - the nextest/classifier rows are required, so a missing classifier is refused (PERF.7).

Run: python3 scripts/ci/tests/test_perf_budgets.py
"""
from __future__ import annotations

import importlib.util
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SCRIPT = ROOT / "scripts/ci/perf-budgets.py"
LEDGER = ROOT / "docs/evidence/platform-perf.json"

failures: list[str] = []


def check(name: str, ok: bool, detail: str = "") -> None:
    print(("ok: " if ok else "FAIL: ") + name + (f" — {detail.strip()}" if not ok else ""))
    if not ok:
        failures.append(name)


def run(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(SCRIPT), *args], capture_output=True, text=True, cwd=ROOT
    )


def load() -> dict:
    return json.loads(LEDGER.read_text())


def temp_ledger(doc: dict) -> Path:
    path = Path(tempfile.mkdtemp()) / "ledger.json"
    path.write_text(json.dumps(doc))
    return path


# ── PERF.1–PERF.3: the committed ledger ───────────────────────────────────────────────────────
result = run("--check")
check(
    "PERF.1 every budget carries a measured value",
    result.returncode == 0
    and all(cls in result.stdout for cls in ("heavy-queue", "warm-full", "docs-only")),
    result.stderr,
)
check(
    "PERF.2 the heavy-queue p95 is computed over the recorded samples",
    "p95 45s over 35 samples" in result.stdout,
    result.stdout,
)
check(
    "PERF.3 the warm-full miss names its run id and still exits zero",
    "warm-full: best 1472s run 48592597969 shard 1" in result.stdout
    and "-> MISSED" in result.stdout
    and result.returncode == 0,
    result.stdout,
)

ledger = load()
del ledger["budgets"]["warm-full"]["best"]
result = run("--check", "--evidence", str(temp_ledger(ledger)))
check(
    "PERF.1 an unmeasured budget exits non-zero naming it",
    result.returncode == 1 and "UNMEASURED: budget warm-full" in result.stderr,
    result.stderr,
)

# ── PERF.4: the docs-only class ───────────────────────────────────────────────────────────────
result = run("--check", "--budget", "docs-only")
check(
    "PERF.4 docs-only feedback is recorded with its run id",
    result.returncode == 0
    and "docs-only: best 176s run 46264563681" in result.stdout
    and "first required check 'checks'" in result.stdout,
    result.stdout,
)

# ── PERF.5: cache rows and staleness ──────────────────────────────────────────────────────────
result = run("--check", "--evidence", str(LEDGER))
check(
    "PERF.5 two consecutive preflight cache rows are recorded",
    "cache: 2 preflight runs recorded" in result.stdout,
    result.stdout,
)
ledger = load()
ledger["evidence"]["cache"]["runs"][0]["date"] = "2026-01-01"
result = run("--check", "--evidence", str(temp_ledger(ledger)))
check(
    "PERF.5 a stale evidence row exits non-zero",
    result.returncode == 1 and "stale" in result.stderr,
    result.stderr,
)

# ── PERF.6: the database pin ──────────────────────────────────────────────────────────────────
ledger = load()
ledger["evidence"]["database"]["image"] = "postgres:18"
result = run("--check", "--evidence", str(temp_ledger(ledger)))
check(
    "PERF.6 a non-19 image pin is refused",
    result.returncode == 1 and "postgres:19" in result.stderr,
    result.stderr,
)

# the workflow needle follows the version, not the registry prefix (#2451: mirror.gcr.io redded
# every merge in the queue when the literal needle still said `PG_IMAGE: postgres:19`)
_spec = importlib.util.spec_from_file_location("perf_budgets", SCRIPT)
assert _spec and _spec.loader
_perf = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_perf)
check(  # @verify=pgpin.prefixed.1 — the versioned pin matches with a registry prefix
    "PERF.6 a mirrored PG_IMAGE pin passes the needle",
    re.search(_perf.PG_IMAGE_PIN, "      PG_IMAGE: mirror.gcr.io/library/postgres:19\n", re.M)
    is not None,
    _perf.PG_IMAGE_PIN,
)
check(
    "PERF.6 a bare PG_IMAGE pin passes the needle",
    re.search(_perf.PG_IMAGE_PIN, "  PG_IMAGE: postgres:19\n", re.M) is not None,
    _perf.PG_IMAGE_PIN,
)
check(  # @verify=pgpin.version.1 — a wrong major version is still refused
    "PERF.6 a wrong-version PG_IMAGE pin is refused by the needle",
    re.search(_perf.PG_IMAGE_PIN, "  PG_IMAGE: postgres:18\n", re.M) is None,
    _perf.PG_IMAGE_PIN,
)
check(
    "PERF.6 the live workflow satisfies the needle end to end",
    run("--check", "--evidence", str(LEDGER)).returncode == 0,
    "perf-budgets --check --evidence docs/evidence/platform-perf.json",
)

# ── PERF.7: the classifier final gate ─────────────────────────────────────────────────────────
ledger = load()
del ledger["evidence"]["concurrency"]["classifier"]
result = run("--check", "--evidence", str(temp_ledger(ledger)))
check(
    "PERF.7 a missing classifier row is refused",
    result.returncode == 1 and "classifier" in result.stderr,
    result.stderr,
)

if failures:
    print(f"test_perf_budgets: {len(failures)} failed")
    sys.exit(1)
print("test_perf_budgets: all checks passed")
