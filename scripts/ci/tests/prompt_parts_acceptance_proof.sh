#!/usr/bin/env bash
# PROMPT-PARTS acceptance scenarios PMP.1-PMP.8 (acceptance/programme/PROMPT-PARTS.toml), judged from
# the CI logs at HEAD. Run `python3 scripts/ci/prompt_parts_scenarios.py --fetch` first; without the
# logs of HEAD's own runs every scenario fails.
# Usage: bash scripts/ci/tests/prompt_parts_acceptance_proof.sh [PMP.1 .. PMP.8]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1
fail=0
for id in ${1:-PMP.1 PMP.2 PMP.3 PMP.4 PMP.5 PMP.6 PMP.7 PMP.8}; do
  python3 -I scripts/ci/prompt_parts_scenarios.py --check "$id" || fail=1
done
exit "$fail"
