#!/usr/bin/env bash
# record_transfer.sh — the record-agreement fetch's transfer behaviour (#1929).
#
# The four scenarios bind here; each runs the scripts' own offline self-tests, which assert the
# behaviour against a local stub (no network, no 12 MB fixture).
#
#   @verify=fetch-carries-record     a slow transfer completes and the run reports the bytes
#   @verify=fetch-retries-transient  a transient failure is retried to success
#   @verify=transfer-failure-exit-3  an exhausted transfer exits 3, naming bytes and attempts
#   @verify=divergence-exit-1        a genuine divergence still exits 1 and names the cause
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
bash scripts/ci/check-record-freshness.sh --self-test
bash scripts/ci/check-record-agreement.sh --self-test
echo "record_transfer: OK — slow, retry, exhausted-transfer and divergence cases"
