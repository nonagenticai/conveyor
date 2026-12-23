#!/usr/bin/env python3
"""Executable contract-derived witness runner for the CONTRADICTED scenarios (#2675, #2460).

The eleven #2581 rows below were fixed by #2718 and keep passing tests. `svc-31.2` is now
`extraction-wall` (its contract binds `lead.intake`, which refuses 422 without consent or owner;
`crates/actions/tests/campaign_lead.rs`), so its former `lead.capture` witness is retired and
no scenario in proof/audit/verdicts.json is contradicted at this head.

Usage: python3 proof/audit/witnesses/proof_bridge.py <verify>

Runs the one Rust integration test for <verify> in
`crates/actions/tests/proof_bridge_witnesses.rs` against the existing Postgres test
harness. A contradiction is the expected failure: the test panics with
`CONTRADICTED <verify>: observed ...; required ...`. This runner maps that failed test to
`CONTRADICTED <verify>` on stdout and exit 1, matching the `audit-witnesses.sh` convention
for contradicted verdicts (expect_exit != 0 and expect_contains `CONTRADICTED <verify>`).

Exit codes:
  * 1 — the contract-derived test failed with `CONTRADICTED <verify>` (contradiction reproduced);
  * 2 — the test passed (behaviour fixed; re-audit the verdict) or did not run (compile/fixture failure).
"""

from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]

TESTS = {
    "svc-01.3": "svc_01_3_update_without_precondition_is_refused_with_409",
    "svc-06.4": "svc_06_4_supersede_leaves_predecessor_row_and_version_unchanged",
    "svc-10.4": "svc_10_4_done_without_evidence_is_refused_with_409",
    "svc-20.2": "svc_20_2_threshold_update_without_measured_evidence_is_refused",
    "svc-25.2": "svc_25_2_schema_invalid_tools_call_writes_no_tool_call_row",
    "svc-29.1": "svc_29_1_merge_is_recorded_against_the_ci_head",
    "svc-29.2": "svc_29_2_merge_with_red_ci_is_refused_with_409",
    "svc-29.3": "svc_29_3_rollback_restores_a_failed_release_not_just_records_evidence",
    "svc-29.4": "svc_29_4_open_without_claimed_issue_or_pushed_lane_is_refused",
    "svc-41.2": "svc_41_2_unbound_capability_query_is_refused",
    "svc-41.3": "svc_41_3_unreachable_strata_fails_closed_by_default",
}


def main(argv: list[str]) -> int:
    if len(argv) != 2 or argv[1] not in TESTS:
        print(
            "usage: proof_bridge.py <" + "|".join(sorted(TESTS)) + ">",
            file=sys.stderr,
        )
        return 2
    verify = argv[1]
    test = TESTS[verify]
    cargo = os.environ.get("CARGO", "cargo")
    command = [
        cargo,
        "test",
        "--locked",
        "-p",
        "conveyor-actions",
        "--test",
        "integration",
        "--",
        "--exact",
        f"proof_bridge_witnesses::{test}",
        "--ignored",
        "--nocapture",
    ]
    result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    output = (result.stdout or "") + (result.stderr or "")
    marker = f"CONTRADICTED {verify}:"
    if result.returncode != 0 and marker in output:
        print(f"CONTRADICTED {verify} (test {test} failed as required: contract unmet)")
        for line in output.splitlines():
            if marker in line:
                print(line.strip())
        return 1
    if result.returncode == 0:
        print(
            f"WITNESS-PASSED {verify}: test {test} passed; the contract holds and the "
            "verdict must be re-audited"
        )
        return 2
    print(
        f"WITNESS-ERROR {verify}: test {test} exited {result.returncode} without "
        f"`{marker}` (compile, fixture or Postgres failure)"
    )
    for line in output.splitlines()[-25:]:
        print(line)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
