#!/usr/bin/env bash
# programme_rebaseline_record.sh — issue #3814 A4 acceptance dossier and governed re-baseline
# recorder harness.
#
#   bash scripts/ci/tests/programme_rebaseline_record.sh A4REC.1
#   ... A4REC.1 .. A4REC.8, or all
#
# A4REC.1  the dossier records the fresh A1-A3 verification, the change-control record and an
#          unsigned owner acceptance form
# A4REC.2  the dry run computes the deterministic A4 recording plan from the A3 plan JSON and
#          invokes no transport
# A4REC.3  every missing action or unmet prerequisite is recorded as a precise gap
# A4REC.4  preflight/apply refuse with zero writes without the owner's recorded acceptance or a
#          complete surface, and never sign for anyone
# A4REC.5  apply records the re-baseline through governed actions once; a rerun makes no write
# A4REC.6  the owner decision request lists all 27 pending decisions with blocks and an unsigned
#          acceptance section
# A4REC.7  the runbook orders the governed steps and names the acceptance precondition
# A4REC.8  request-gates opens the tranche.reopen gate with a literal target and no action/input,
#          proven red-before against the live approvals.request validation
# A4REC.9  the owner's 27 recorded answers are complete, concrete and the acceptance stays unsigned
#
# @verify=A4REC.1
# @verify=A4REC.2
# @verify=A4REC.3
# @verify=A4REC.4
# @verify=A4REC.5
# @verify=A4REC.6
# @verify=A4REC.7
# @verify=A4REC.8
# @verify=A4REC.9
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|A4REC.1|A4REC.2|A4REC.3|A4REC.4|A4REC.5|A4REC.6|A4REC.7|A4REC.8|A4REC.9) ;;
  *) echo "usage: bash scripts/ci/tests/programme_rebaseline_record.sh [A4REC.1..9|all]" >&2; exit 2 ;;
esac

exec python3 -I scripts/ci/tests/test_programme_rebaseline_record.py "$only"
