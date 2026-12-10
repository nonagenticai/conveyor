#!/usr/bin/env bash
# record_freshness.sh — the record-freshness instrument's own gates (conveyor#2096).
#
# @verify=FRESH.1 — a plan reading planned while the register reads built is refused by name.
# @verify=FRESH.2 — the sweep lands the eight plans and the plan check then passes.
# @verify=FRESH.3 — a committed page with no live output and a live output with no page are named.
# @verify=FRESH.4 — the two project briefs resolve to published documents in the index.
# @verify=FRESH.5 — the registry snapshot matches the live registry and the seed rows agree.
# @verify=FRESH.6 — S11's refusal code and migration resolve and tranche 6 carries an approval.
# @verify=FRESH.7 — the hygiene record's carried items carry their evidence and no metric is blank.
#
# The self-test drives every mode against a stale fixture and a true one; the modes then run over
# the real record. Live sources are fetched; the committed pack is read from the design-pack-live
# ref when the working tree has not materialised it.
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root"

python3 -I scripts/ci/record-freshness.py --self-test

python3 -I scripts/ci/record-freshness.py --check-plans --sweep >/dev/null
python3 -I scripts/ci/record-freshness.py --check-plans
python3 -I scripts/ci/record-freshness.py --reconcile-outputs
python3 -I scripts/ci/record-freshness.py --require-output 'DESIGN-PUBLISH project brief' \
  --require-output 'T0 project brief'
python3 -I scripts/ci/record-freshness.py --check-generated --check-seeds
python3 -I scripts/ci/record-freshness.py --check-references
python3 -I scripts/ci/record-freshness.py --check-hygiene

echo "record_freshness: every mode refused its stale fixture and passed the real record"
