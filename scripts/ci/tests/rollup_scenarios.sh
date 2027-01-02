#!/usr/bin/env bash
# rollup_scenarios.sh [RSCN.N] — the way of a project to main (#4626). Offline.
#
# @verify=RSCN.1 a closing keyword counts when GitHub keeps no list
# @verify=RSCN.2 a PR in the hierarchy without an issue or a scenario is refused
# @verify=RSCN.3 an ordinary PR to main keeps its rule
# @verify=RSCN.4 a project PR is judged on the packages it lists, a tranche on its accepted ones
# @verify=RSCN.5 an incomplete list stops a project, a package without acceptance or proof its tranche
# @verify=RSCN.6 every listed scenario must have run and passed
# @verify=RSCN.7 a wrong base or a missing marker is refused
# @verify=RSCN.8 a documentation change cannot skip the tests
# @verify=RSCN.9 a project goes to main with one PR, and its packages are accepted on that merge
# @verify=RSCN.10 the repository states one rule
# @verify=RSCN.11 packages outside the approved scope, or cancelled, are named as such
# @verify=RSCN.12 a merged PR blocks only a repeat of the same work
# @verify=RSCN.13 only a record published from main counts
# @verify=RSCN.14 a project whose plan id and live id differ is found by its key
# @verify=RSCN.15 an urgent fix needs an approved work package and waits for no other PR, tranche or package
# @verify=RSCN.16 with the snapshot of 27 December on main every step still works
# @verify=RSCN.17 an old id or a record that is out of date is refused, and packages without a PR pass
# @verify=RSCN.18 the scenarios of a package come from its anchor issue and name a check that its work touched
# @verify=RSCN.19 a tranche PR closes every issue its projects closed
set -euo pipefail
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
exec python3 -I scripts/ci/tests/test_rollup_scenarios.py "$@"
