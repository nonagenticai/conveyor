#!/usr/bin/env bash
# #1415 re-delivery (package #1656): pins the design-pack job's cap and its ONE consolidated
# install cache, and witnesses the per-check timing output. Every assertion names its drift and
# a failure exits non-zero.
#
# @verify=redo-1415 — the cap, the pinned caches and the per-check elapsed seconds at the head.
#
# The measured failure this prevents: on 2026-12-03 job 144471098302 spent 16m14s of its
# 20-minute cap on setup (chromium 9m13s, its apt fetch 10m17s at 56.8 kB/s; pandoc 7m01s), and
# three PRs (#1395, #1401, #1402) were killed at 20m15s with the killed step reported as
# UNKNOWN STEP. It also pins this re-delivery's shape — one cache step, both install paths, one
# pinned key — so a later edit cannot silently split it back into two uncorrelated caches.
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
surfaces_job="$(awk '/^  design-surfaces:$/ {on=1; next} on && /^  [a-z][a-z0-9-]*:$/ {exit} on' "$wf")"
aggregate_job="$(awk '/^  design-pack:$/ {on=1; next} on && /^  [a-z][a-z0-9-]*:$/ {exit} on' "$wf")"
pub="$(awk '/^  design-pack-publish:$/ {on=1; next} on && /^  [a-z][a-z0-9-]*:$/ {exit} on' "$publish")"

# P1: the cap. 30 matches design-pack-publish's job cap and covers the measured 16m14s setup
# plus the checks, instead of the 20-minute cap that killed three PRs at 20m15s. The parallel
# design-data and design-surfaces sub-jobs each carry the 30-minute cap; the aggregator is cheap.
chk "the design-data job is present" "$([ -n "$data_job" ] && echo yes)" "yes"
chk "the design-surfaces job is present" "$([ -n "$surfaces_job" ] && echo yes)" "yes"
chk "the required design-pack aggregator is present" "$([ -n "$aggregate_job" ] && echo yes)" "yes"
chk "the design-data job has a 30-minute cap" \
  "$(printf '%s\n' "$data_job" | grep -cx '    timeout-minutes: 30' || true)" "1"
chk "the design-surfaces job has a 30-minute cap" \
  "$(printf '%s\n' "$surfaces_job" | grep -cx '    timeout-minutes: 30' || true)" "1"
chk "design-pack-publish keeps the same 30-minute cap" \
  "$(printf '%s\n' "$pub" | grep -cx '    timeout-minutes: 30' || true)" "1"

job="$surfaces_job"

# P2: one consolidated cache step carrying BOTH install paths under ONE pinned key. Two
# separate caches let one restore while the other misses; the pair is restored or re-warmed
# together. The key pins playwright 1.62.1 and hashes this workflow, so a pin bump or an
# install-step edit re-warms both paths instead of restoring a half-stale pair.
chk "the job has exactly one actions/cache step" \
  "$(printf '%s\n' "$job" | grep -c 'uses: actions/cache@' || true)" "1"
chk "the one cache step carries the playwright browser path" \
  "$(printf '%s\n' "$job" | grep -cx '            ~/.cache/ms-playwright' || true)" "1"
chk "the one cache step carries the apt-archives path" \
  "$(printf '%s\n' "$job" | grep -cxF '            ~/apt-archives/*.deb' || true)" "1"
chk "the one cache key is pinned to playwright 1.62.1" \
  "$(printf '%s\n' "$job" | grep -c 'key: .*playwright-apt-1\.62\.1' || true)" "1"
chk "the one cache key follows this workflow (hashFiles)" \
  "$(printf '%s\n' "$job" | grep -cF "hashFiles('.github/workflows/ci-public.yml')" || true)" "1"
chk "the install still pins playwright 1.62.1" \
  "$(printf '%s\n' "$job" | grep -cx '          npm install --no-save --no-package-lock playwright@1.62.1' || true)" "1"
# The apt cache is inert unless apt is pointed at the cached directory before the install.
chk "apt archives are pointed at the cached directory" \
  "$(printf '%s\n' "$job" | grep -cF 'Dir::Cache::archives' || true)" "1"
chk "the apt archive directory is the cached one" \
  "$(printf '%s\n' "$job" | grep -qF '$HOME/apt-archives/' && echo yes || true)" "yes"

# No behaviour regression: the job still runs the one command list, both halves.
chk "the design-data job still runs the data groups" \
  "$(printf '%s\n' "$data_job" | grep -cF 'bash scripts/ci/design-pack.sh --data-part "$GROUP"' || true)" "1"
chk "the job still runs the surfaces list" \
  "$(printf '%s\n' "$job" | grep -cF 'bash scripts/ci/design-pack.sh --surfaces' || true)" "1"

# P3: every listed command prints its elapsed seconds. Exercised through the runner's own
# `run_list` (sourced definitions only), not grepped from source, so the printed output is what
# is asserted. Both the success and the failure path must carry the line.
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
