#!/usr/bin/env bash
# @verify=PERF.10 — the full workspace suite re-runs in the PR.
#
# The suite itself runs in the PR's `ci` (ci-public.yml): `checks-build` compiles the workspace
# once into an archive and generates the runtime-balanced shard plan (#3374), and eight
# `checks-shard` legs consume it with `nextest run --profile ci --no-tests=fail ... -E "$filter_expr"`.
# This test proves the wiring that keeps that true and that the local gate executes the #2097
# checks, so the PR head's run is the suite's verdict rather than an assertion:
#   - `ci-public.yml` still carries the `checks-shard` matrix and the archive nextest invocation;
#   - `gate-affected.sh` (the pre-PR gate this unit runs) executes the perf ledger check and the
#     gate-text test;
#   - `gate.sh` (the full local gate) does the same.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
err() { printf 'perf_gate: %s\n' "$*" >&2; fail=1; }

grep -Fq 'checks-shard:' .github/workflows/ci-public.yml \
  || err "ci-public.yml no longer carries the checks-shard job"
grep -Fq 'nextest run' .github/workflows/ci-public.yml \
  || err "ci-public.yml no longer runs nextest"
grep -Fq -- '--no-tests=fail' .github/workflows/ci-public.yml \
  || err "ci-public.yml no longer runs nextest with --no-tests=fail"
grep -Fq -- 'scripts/ci/shard_plan.py --plan "$RUNNER_TEMP/shard-plan.json"' .github/workflows/ci-public.yml \
  || err "ci-public.yml no longer consumes the balanced shard plan"
grep -Fq -- '-E "$filter_expr"' .github/workflows/ci-public.yml \
  || err "ci-public.yml no longer runs each shard's balanced filter list"
if grep -E -- '--partition' .github/workflows/ci-public.yml | grep -vq 'shard_s3_profile.py'; then
  err "ci-public.yml still falls back to a count partition"
fi
grep -Fq 'nextest archive --locked --profile ci' .github/workflows/ci-public.yml \
  || err "ci-public.yml no longer builds the nextest archive in checks-build"
grep -Fq 'perf-budgets.py --check --evidence docs/evidence/platform-perf.json' scripts/ci/gate-affected.sh \
  || err "gate-affected.sh does not run the perf ledger check"
grep -Fq 'scripts/ci/tests/gate_text.sh' scripts/ci/gate-affected.sh \
  || err "gate-affected.sh does not run the gate-text test"
grep -Fq 'perf-budgets.py --check --evidence docs/evidence/platform-perf.json' scripts/ci/gate.sh \
  || err "gate.sh does not run the perf ledger check"
grep -Fq 'scripts/ci/tests/gate_text.sh' scripts/ci/gate.sh \
  || err "gate.sh does not run the gate-text test"

if [ "$fail" -ne 0 ]; then
  echo "perf_gate: FAILED" >&2
  exit 1
fi
echo "perf_gate: OK — the PR's checks-shard suite and both standing #2097 checks are wired"
