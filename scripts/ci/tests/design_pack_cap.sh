#!/usr/bin/env bash
# #1415 re-delivery (package #1656): pins the design-pack jobs' caps, the data-list call and
# the per-check elapsed seconds. It witnesses the head without the removed studio surfaces job.
#
# @verify=redo-1415 — the cap and per-check elapsed seconds at the head.
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"
pass=0; fail=0
chk() {
  if [ "$2" = "$3" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL [$1] want='$3' got='$2'"; fi
}

wf=.github/workflows/ci-public.yml
publish=.github/workflows/design-pack-publish.yml
data_job="$(awk '/^  design-data:$/ {on=1; next} on && /^  [a-z][a-z0-9-]*:$/ {exit} on' "$wf")"
aggregate_job="$(awk '/^  design-pack:$/ {on=1; next} on && /^  [a-z][a-z0-9-]*:$/ {exit} on' "$wf")"
pub="$(awk '/^  design-pack-publish:$/ {on=1; next} on && /^  [a-z][a-z0-9-]*:$/ {exit} on' "$publish")"

chk "the design-data job is present" "$([ -n "$data_job" ] && echo yes)" "yes"
chk "the required design-pack aggregator is present" "$([ -n "$aggregate_job" ] && echo yes)" "yes"
chk "the design-data job has a 30-minute cap" \
  "$(printf '%s\n' "$data_job" | grep -cx '    timeout-minutes: 30' || true)" "1"
chk "design-pack-publish keeps the same 30-minute cap" \
  "$(printf '%s\n' "$pub" | grep -cx '    timeout-minutes: 30' || true)" "1"
chk "the design-data job still runs the data groups" \
  "$(printf '%s\n' "$data_job" | grep -cF 'bash scripts/ci/design-pack.sh --data-part "$GROUP"' || true)" "1"

# P3: every listed command prints its elapsed seconds. Exercised through the runner's own
# `run_list` (sourced definitions only), not grepped from source.
probe_ok="$(DESIGN_PACK_LIB_ONLY=1 bash -c 'source scripts/ci/design-pack.sh; run_list probe true')"
chk "a completed check prints its elapsed seconds" \
  "$(printf '%s\n' "$probe_ok" | grep -cE '^==> \[[0-9]+s\] true$' || true)" "1"
chk "the list prints its own elapsed total" \
  "$(printf '%s\n' "$probe_ok" | grep -cE '^==> \[[0-9]+s\] probe list complete' || true)" "1"
probe_rc=0
probe_bad="$(DESIGN_PACK_LIB_ONLY=1 bash -c 'source scripts/ci/design-pack.sh; run_list probe false' 2>&1)" || probe_rc=$?
chk "a failed check exits non-zero" "$([ "$probe_rc" -ne 0 ] && echo yes)" "yes"
chk "a failed check prints its elapsed seconds and FAILED" \
  "$(printf '%s\n' "$probe_bad" | grep -cE '^==> \[[0-9]+s\] false \(FAILED\)$' || true)" "1"

echo "design_pack_cap test: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
