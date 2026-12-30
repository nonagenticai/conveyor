#!/usr/bin/env bash
# T7 — runs the offline checks of each Operations work package: no network, container or compile.
# ci_wiring.sh calls this file in the checks-fast job, which starts no container, so only an offline
# check belongs here. t7-wp1.1 needs a real Postgres 19 and runs in ci-public.yml's checks-doc job;
# t7-wp1.1-text below fails if that step is removed. Locally:
#   bash scripts/ci/tests/t7_db_ownership.sh t7-wp1.1
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1
fail=0
# conveyor#4125 — the architecture contract and scope baseline.
bash scripts/ci/tests/t7_architecture_contract.sh || fail=1
# conveyor#4126 — one service = one database = one database user (CON-07).
bash scripts/ci/tests/t7_db_ownership.sh t7-wp1.1-text || fail=1
bash scripts/ci/tests/t7_db_ownership.sh t7-wp1.2-text || fail=1
# conveyor#4127 — no local Rust compilation (CON-08).
bash scripts/ci/tests/t7_no_local_compile.sh || fail=1
exit "$fail"
