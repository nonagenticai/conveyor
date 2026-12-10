#!/usr/bin/env bash
# The committed v2 coverage is the generator's projection of the served set.
#
# == @verify=COV.1
#
# Measured 2026-12-10: after #2015 the served analysis family carries `analyse.inspect`, which
# SPEC_V2 §10.4's row did not name, so the projection flipped `actions:analysis` to `extend` and the
# committed outputs went stale — `build-v2-coverage.py --check` failed on clean main, and the web
# suite's route-table spec runs it, so every UI PR's merge group failed. This guards the invariant.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

python3 scripts/build-v2-coverage.py --check
echo "ok: the v2 coverage outputs are the generator's projection"
