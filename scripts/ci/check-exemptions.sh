#!/usr/bin/env bash
# check-exemptions.sh — every standards coverage exemption names an OPEN slice with a live review
# date (conveyor#1928 P3). Thin wrapper around scripts/ci/check_exemptions.py.
#
#   bash scripts/ci/check-exemptions.sh             # the embedded table against GITHUB_REPOSITORY
#   bash scripts/ci/check-exemptions.sh --self-test # fixtures; no network
#   bash scripts/ci/check-exemptions.sh --exemptions E --repo owner/name
#
# Exit codes: 0 every exemption is live; 1 one is closed, unknown, undated or expired (named);
# 2 input trouble (a malformed table, no gh, no repository). Input trouble is never a pass.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

exec python3 -I scripts/ci/check_exemptions.py "$@"
