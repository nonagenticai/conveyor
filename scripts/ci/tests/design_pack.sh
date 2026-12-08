#!/usr/bin/env bash
# Pins the one-source rule of scripts/ci/design-pack.sh (#1086).
#
# @verify=endpoint-designpack-mirror — the design-pack data list is the one source for the action-data and index
#   checks; the workflow copies no command literal of its own.
#
# The measured failure this prevents: on 2026-11-30 PRs #1056, #1057 and #1058 each ran the
# declared local gate and each failed `design-pack` in CI, because the local gates did not run
# the list — `coverage.json` stale, the documents index stale, `check-v2`'s failed asset.
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"
pass=0; fail=0
chk() {
  if [ "$2" = "$3" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL [$1] want='$3' got='$2'"; fi
}

wf=.github/workflows/ci-public.yml
chk "the workflow calls the data list" "$(grep -cF 'scripts/ci/design-pack.sh --data' "$wf" 2>/dev/null || true)" "1"
chk "the workflow calls the surfaces list" "$(grep -cF 'scripts/ci/design-pack.sh --surfaces' "$wf" 2>/dev/null || true)" "1"
# The one-source rule: a command literal in an executed step is the drift that reds the queue.
# Comment lines are exempt — the workflow's own notes may name a check without running it.
chk "no data command is copied into the workflow" \
  "$(grep -v '^[[:space:]]*#' "$wf" | grep -cF 'build-coverage.py --check' || true)" "0"
# Every listed command's script exists (delegates to the list owner's own check).
bash scripts/ci/design-pack.sh --self-test >/dev/null 2>&1
chk "design-pack --self-test passes" "$?" "0"
chk "the data list names the coverage check" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cF 'build-coverage.py --check')" "1"
# #1242/#1364: the gap ledger is built and verified from the data list, never committed.
chk "the data list names the gap-ledger self-test (#1242)" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cF 'check-v2-gap-ledger.py --self-test')" "1"
chk "the data list names the bare gap-ledger run (#1242)" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cxF 'python3 -I scripts/check-v2-gap-ledger.py')" "1"
# #1221: the modelling instrument runs in the one list, not only at a PR head by hand.
chk "the data list names the model harness self-test" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cF 'model-artefacts.py --self-test')" "1"
chk "the data list names the register consistency check" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cF 'model-artefacts.py --coverage --check')" "1"
chk "the data list names the modelling-skills check" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cF 'check-modelling-skills.py --all')" "1"
chk "the surfaces list names check-portfolio (#1045's verify)" \
  "$(bash scripts/ci/design-pack.sh --list --surfaces | grep -cF 'check-portfolio.cjs')" "1"
chk "the data list names the egress self-test (#1238)" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cF 'check-egress.py --self-test')" "1"
chk "the data list names the egress check (#1238)" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cF 'check-egress.py --check')" "1"
# #1900: the post-job cache save runs tar as runner, so caching the bare ~/apt-archives dir
# fails on the root-owned lock and partial/ that `sudo apt` writes inside it. The step must
# list the .deb glob, never the directory.
# @verify=dp-cache.1
chk "the apt cache path is the .deb glob, not the directory (#1900)" \
  "$(grep -cF '~/apt-archives/*.deb' "$wf" || true)" "1"
chk "no step caches the bare apt-archives directory (#1900)" \
  "$(grep -cxF '            ~/apt-archives' "$wf" || true)" "0"
chk "the data list names the walk-coverage guard self-test (#1200)" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cF 'check-walk-coverage-untracked.sh --self-test')" "1"
chk "the data list names the walk-coverage guard (#1200)" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cxF 'bash scripts/ci/check-walk-coverage-untracked.sh')" "1"
# #1364: the gap ledger is a build output; the guard fails a tree that tracks it.
chk "the data list names the gap-ledger guard self-test (#1364)" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cF 'check-v2-gap-ledger-untracked.sh --self-test')" "1"
chk "the data list names the gap-ledger guard (#1364)" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cxF 'bash scripts/ci/check-v2-gap-ledger-untracked.sh')" "1"
# #1451: the asset-authoring register is a build output; the guard fails a tree that tracks it.
chk "the data list names the register guard self-test (#1451)" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cF 'check-record-asset-authoring-untracked.sh --self-test')" "1"
chk "the data list names the register guard (#1451)" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cxF 'bash scripts/ci/check-record-asset-authoring-untracked.sh')" "1"

echo "design_pack test: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
