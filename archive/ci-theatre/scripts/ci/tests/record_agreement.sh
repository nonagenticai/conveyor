#!/usr/bin/env bash
# record_agreement.sh — the #1776 P2 agreement fixtures, runnable from one test file.
#
# The assertions live in scripts/ci/check-record-agreement.sh; this file runs its fixture
# matrix and carries the ids the PR contract binds:
#
#   @verify=record-agreement-live       a canonical lead passes and prints both counts, the lag
#                                       and the id deltas
#   @verify=record-agreement-divergent  an export lead exits 1 naming the export lead
#   @verify=agreement-fetch-timeout     the live fetch fits the 12 MB record's budget (the self-test plus a live run)
#   @verify=agreement-live-reading      the next publish's control.json carries the comparison (publish-gated)
#
# The live canonical-vs-export comparison is the hourly record-agreement workflow, not this
# fixture matrix; no network runs here.
#
# Run: bash scripts/ci/tests/record_agreement.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

bash scripts/ci/check-record-agreement.sh --self-test
