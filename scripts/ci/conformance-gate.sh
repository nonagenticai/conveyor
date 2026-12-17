#!/usr/bin/env bash
# The strict programme-conformance gate (conveyor#3002 REM.4) — one command for CI and local
# runs. Wraps scripts/ci/conformance_gate.py, which runs
# scripts/audit-programme-conformance.py --strict --fail-on P0,P1 and enforces baseline acceptance:
#   * a new or worsened P0/P1 gap outside the accepted baseline fails;
#   * an unaccepted baseline (missing acceptance header/snapshot pin) is named and refused;
#   * a baseline accepted for another snapshot is named as a mismatch, never silently applied;
#   * an exact recorded blocker (docs/evidence/conformance-baseline-blocker.json) names the
#     owner-acceptance blocker and still fails on any gap outside that record.
# No network and no tracked-file writes: the audit runs against a temporary baseline copy.
#
# Usage: bash scripts/ci/conformance-gate.sh [--snapshot DIR] [--baseline FILE] [--blocker FILE]
#                                             [--self-test]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
exec python3 -I "$ROOT/scripts/ci/conformance_gate.py" "$@"
