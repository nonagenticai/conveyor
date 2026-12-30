#!/usr/bin/env bash
# T7 — runs each Operations work package's own offline acceptance harness.
# ci_wiring.sh calls this file, so a harness added here runs in CI.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1
fail=0
# conveyor#4125 — the architecture contract and scope baseline.
bash scripts/ci/tests/t7_architecture_contract.sh || fail=1
# conveyor#4126 — one service = one database = one database user (CON-07).
bash scripts/ci/tests/t7_db_ownership.sh || fail=1
# conveyor#4127 — no local Rust compilation (CON-08).
bash scripts/ci/tests/t7_no_local_compile.sh || fail=1
exit "$fail"
