#!/usr/bin/env python3
"""The V4 release receipt — the validator and the gate (conveyor#2094 REL.1/REL.2).

A V4 receipt asserts one thing: at the revision the release path deployed, eight named probes
passed and a rollback measured ≤15 minutes. The ledger's job is to refuse a receipt whose
revision is not the deployed one, whose revision no hosted CI run passed (CON-08: the image is
built from a commit CI proved), whose probe set is short (a missing probe is named), or whose
rollback exceeded the bound. A receipt that merely *exists* is not evidence; a receipt that
*validates against the deployed revision* is.

Schema `v4-release-receipt/v1`:

    {
      "schema": "v4-release-receipt/v1",
      "deployed_revision": "<40-hex>",
      "image_digest": "sha256:...",
      "hosted_run": { … },            # the passing run of that commit, scripts/ci/hosted_run.py
      "measured_at": "2026-12-10T…Z",
      "probes": [ {"id": "<one of PROBE_IDS>", "status": "PASS|NEEDS-LIVE|FAIL",
                   "observed": "...", "source": "..."} , … ],
      "rollback": {"duration_seconds": 165, "measured": "..."}
    }

The eight probe ids are fixed (PROBE_IDS), so "short" is deterministic: any required id with no row
is an absent probe, named in the refusal.

    python3 scripts/release-receipt.py --self-test
    python3 scripts/release-receipt.py check --receipt docs/evidence/v4-release-receipt.json \\
        [--deployed <sha>]
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import pathlib
import re
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
RECEIPT = ROOT / "docs" / "evidence" / "v4-release-receipt.json"
SCHEMA = "v4-release-receipt/v1"
SHA_RE = re.compile(r"^[0-9a-f]{12,40}$")

# The eight probes a V4 release receipt must carry. Fixed so a short set is named deterministically.
PROBE_IDS = (
    "api-health",
    "ready",
    "actions-list",
    "web-root",
    "worker",
    "auth-realm",
    "registry-count",
    "evidence-ratchet",
)

ROLLBACK_MAX_SECONDS = 15 * 60


def _load_hosted_run():
    path = pathlib.Path(__file__).resolve().parent / "ci" / "hosted_run.py"
    spec = importlib.util.spec_from_file_location("hosted_run", path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


hosted_run = _load_hosted_run()


def normalize_sha(value: str) -> str:
    return (value or "").strip().lower()


# @verify=REL.1 — the V4 release receipt validates against the deployed revision (the digest
# binds when --deployed/CONVEYOR_DEPLOYED_SHA is set; shape-only otherwise).
def validate(receipt: dict, deployed: str | None = None) -> list[str]:
    """Return the failures that refuse this receipt (empty = valid)."""
    failures: list[str] = []
    if receipt.get("schema") != SCHEMA:
        failures.append(f"schema is {receipt.get('schema')!r}, want {SCHEMA!r}")

    revision = normalize_sha(str(receipt.get("deployed_revision", "")))
    if not SHA_RE.match(revision):
        failures.append(f"deployed_revision {revision!r} is not a hex revision")
    if deployed is not None:
        want = normalize_sha(str(deployed))
        # Compare on the shorter of the two so a 12-hex short sha matches its 40-hex full form.
        n = min(len(revision), len(want))
        if n == 0 or revision[:n] != want[:n]:
            failures.append(
                f"revision mismatch: receipt {revision or '<absent>'} != deployed {want or '<absent>'}"
            )

    # @verify=S14-CON08.1 — the image revision is a commit a hosted CI run passed.
    failures.extend(hosted_run.hosted_run_problems(receipt.get("hosted_run"), commit=revision))

    rows = receipt.get("probes") or []
    by_id = {row.get("id"): row for row in rows if isinstance(row, dict)}
    for probe_id in PROBE_IDS:
        row = by_id.get(probe_id)
        if row is None:
            failures.append(f"absent probe: {probe_id}")
            continue
        status = str(row.get("status", "")).upper()
        if status != "PASS":
            failures.append(f"probe {probe_id} is {status or '<no status>'}, not PASS")
        if not str(row.get("observed", "")).strip():
            failures.append(f"probe {probe_id} records no observation")

    rollback = receipt.get("rollback") or {}
    seconds = rollback.get("duration_seconds")
    if not isinstance(seconds, int) or seconds <= 0:
        failures.append("rollback carries no positive duration_seconds")
    elif seconds > ROLLBACK_MAX_SECONDS:
        failures.append(
            f"rollback {seconds}s exceeds the 15-minute bound ({ROLLBACK_MAX_SECONDS}s)"
        )
    return failures


def complete_receipt(revision: str) -> dict:
    """A fully-passing fixture for the self-test."""
    return {
        "schema": SCHEMA,
        "deployed_revision": revision,
        "hosted_run": {
            "repository": hosted_run.REPOSITORY,
            "workflow": hosted_run.SUITE_WORKFLOW,
            "event": "push",
            "run_id": "4242424242",
            "head_sha": revision,
            "status": "completed",
            "conclusion": "success",
        },
        "probes": [
            {"id": pid, "status": "PASS", "observed": "fixture", "source": "self-test"}
            for pid in PROBE_IDS
        ],
        "rollback": {"duration_seconds": 165, "measured": "2m45s"},
    }


def self_test() -> None:
    rev = "a" * 40
    base = complete_receipt(rev)
    assert validate(base) == [], validate(base)
    assert validate(base, deployed=rev) == [], validate(base, deployed=rev)
    # short receipt: one probe removed is refused and the absent probe is named
    short = complete_receipt(rev)
    short["probes"] = short["probes"][:-1]
    failures = validate(short)
    assert any("absent probe: evidence-ratchet" in f for f in failures), failures
    # mismatched revision is refused and names both
    mismatched = dict(base)
    mismatched["deployed_revision"] = "b" * 40
    failures = validate(mismatched, deployed=rev)
    assert any("revision mismatch" in f for f in failures), failures
    # an over-15-minute rollback is refused
    slow = complete_receipt(rev)
    slow["rollback"] = {"duration_seconds": 1000, "measured": "16m40s"}
    failures = validate(slow)
    assert any("exceeds the 15-minute bound" in f for f in failures), failures
    # a non-PASS probe is refused
    stale = complete_receipt(rev)
    stale["probes"][0]["status"] = "NEEDS-LIVE"
    failures = validate(stale)
    assert any("api-health" in f for f in failures), failures
    print("release-receipt: self-test OK — complete passes, short/mismatched/slow/stale refuse")


def cmd_check(args: argparse.Namespace) -> int:
    path = args.receipt
    try:
        receipt = json.loads(path.read_text())
    except FileNotFoundError:
        print(f"release-receipt: receipt not found: {path}", file=sys.stderr)
        return 1
    except json.JSONDecodeError as error:
        print(f"release-receipt: {path} is not JSON: {error}", file=sys.stderr)
        return 1
    failures = validate(receipt, args.deployed)
    if failures:
        name = path.name if isinstance(path, pathlib.Path) else str(path)
        print(f"release-receipt: REFUSED {name}", file=sys.stderr)
        for failure in failures:
            print(f"  - {failure}", file=sys.stderr)
        return 1
    revision = normalize_sha(str(receipt["deployed_revision"]))
    seconds = receipt["rollback"]["duration_seconds"]
    print(f"release-receipt: OK {revision} — {len(PROBE_IDS)} probes PASS; rollback {seconds}s")
    return 0


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    sub = parser.add_subparsers(dest="command")
    check = sub.add_parser("check", help="validate one receipt")
    check.add_argument("--receipt", type=pathlib.Path, default=RECEIPT)
    check.add_argument("--deployed", default=None, help="the deployed CONVEYOR_GIT_SHA to compare")
    args = parser.parse_args()

    if args.self_test:
        self_test()
        return
    if args.command == "check":
        sys.exit(cmd_check(args))
    parser.print_help()


if __name__ == "__main__":
    main()
