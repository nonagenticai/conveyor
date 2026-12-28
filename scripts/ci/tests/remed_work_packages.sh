#!/usr/bin/env bash
# remed_work_packages.sh — the OD-49 REMED work packages in the A3 plan (owner decision 2026-12-27).
#
#   bash scripts/ci/tests/remed_work_packages.sh REMED.7
#   ... REMED.7 .. REMED.11, or all
#
# REMED.7   WP6  owner decisions and A4 re-baseline record
# REMED.8   WP7  Claude Code setup
# REMED.9   WP8  seed, ledger and issue registry
# REMED.10  WP9  wave-2 acceptance truth
# REMED.11  WP10 re-audit of claimed and closed units
#
# Each scenario asserts the A3 plan (docs/plans/architecture/a3-remediation-plan.json) carries the
# named REMED work package in tranche 0 under C-04: the REMED project is a tranche 0 project with
# capability C-04, the work package is its deterministic uuid5 node with its readable title, its
# scenario id and the RQ-01 requirement trace, and the scenario is in the plan's inventory.
#
# @verify=REMED.7
# @verify=REMED.8
# @verify=REMED.9
# @verify=REMED.10
# @verify=REMED.11
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|REMED.7|REMED.8|REMED.9|REMED.10|REMED.11) ;;
  *) echo "usage: bash scripts/ci/tests/remed_work_packages.sh [REMED.7..REMED.11|all]" >&2; exit 2 ;;
esac

exec python3 -I scripts/ci/tests/test_remed_work_packages.py "$only"
