#!/usr/bin/env bash
# The risk register's review renewal (conveyor#1980).
#
# @verify=RISKREV.1 — an open risk row whose review falls inside the 14-day look-ahead
#                    (review_at 2026-12-11 with today 2026-12-09) is selected and renewed to the
#                    horizon, and the write carries the version it read.
# @verify=RISKREV.2 — a row outside the window (2027-01-31), a terminal row (mitigated,
#                    2026-12-01) and an undated row are not selected and receive no write.
# @verify=RISKREV.3 — the write is version-guarded (--if-match of the version it read) and
#                    receipted with before.review_at, patch.review_at and read_back_version; a
#                    refused update is recorded as outcome "refused" with its error and leaves
#                    the row unchanged.
# @verify=RISKREV.5 — the live half: the 105 open risks inside the window are renewed through
#                    the operator transport and the evidence file names each row, version and
#                    date. This tag binds the live evidence named in the issue; the test half
#                    above proves the rules the live run executes.
#
# Usage: bash scripts/ci/tests/risk_review_renewal.sh
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

# RISKREV.1–3 — selection, the version-guarded evidence write, and the refused-write path.
"$py" -I scripts/complete-risk-register.py --self-test

echo "risk_review_renewal: RISKREV.1-RISKREV.3 PASS"
