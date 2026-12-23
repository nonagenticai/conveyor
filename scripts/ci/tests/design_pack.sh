#!/usr/bin/env bash
# Pins the one-source rule of scripts/ci/design-pack.sh (#1086).
#
# @verify=endpoint-designpack-mirror — the design-pack data list is the one source for the action-data and index
#   checks; the workflow copies no command literal of its own.
# @verify=CI-LATENCY.2 — design-pack aggregator waits for balanced data groups and surfaces
#   behind the single required context; surfaces are path-gated independently.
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
chk "the workflow calls the data groups (not a copied command list)" \
  "$(grep -cF 'scripts/ci/design-pack.sh --data-part "$GROUP"' "$wf" 2>/dev/null || true)" "1"
chk "the parallel design-data matrix runs three groups" \
  "$(grep -cF 'group: [1, 2, 3]' "$wf" 2>/dev/null || true)" "1"
chk "the required design-pack context is an aggregator over the parallel sub-jobs" \
  "$(grep -cF 'needs: [classify, design-data, design-surfaces]' "$wf" 2>/dev/null || true)" "1"
chk "the surfaces job is path-gated on surfaces_needed" \
  "$(grep -cF "needs.classify.outputs.surfaces_needed == 'true'" "$wf" 2>/dev/null || true)" "1"
chk "the workflow calls the surfaces list" "$(grep -cF 'scripts/ci/design-pack.sh --surfaces' "$wf" 2>/dev/null || true)" "1"
chk "design-data installs the database-derived bundle" \
  "$(grep -cF 'PACK_DATA_REF: refs/heads/design-pack-data' "$wf" 2>/dev/null || true)" "3"
# #2414: the PR/merge-queue data check must validate the ledger against the database-derived
# bundle, not the lagging rolling design-pack-live ref; the data step carries PACK_DATA_REF.
data_step="$(awk '/- name: the pack.s data and claims/{f=1} f{print} /run: bash scripts\/ci\/design-pack.sh --data/{f=0}' "$wf")"
chk "the data step installs the database-derived bundle (#2414)" \
  "$(printf '%s\n' "$data_step" | grep -cF 'PACK_DATA_REF: refs/heads/design-pack-data' || true)" "1"
# The one-source rule: a command literal in an executed step is the drift that reds the queue.
# Comment lines are exempt — the workflow's own notes may name a check without running it.
chk "no data command is copied into the workflow" \
  "$(grep -v '^[[:space:]]*#' "$wf" | grep -cF 'build-coverage.py --check' || true)" "0"
# Every listed command's script exists (delegates to the list owner's own check).
bash scripts/ci/design-pack.sh --self-test >/dev/null 2>&1
chk "design-pack --self-test passes" "$?" "0"
# #3146 added check-principles.sh to DATA (219 → 220 commands); #3161/#3162 added the
# arch_principles_derivation.sh (PU3.1–PU3.7) and arch_strategy_architect.sh (CU7.1–CU7.4)
# scenario commands (220 → 231 commands); the merqi harness scenario commands (MA.1–2,
# RPUB.1–2, PIN.1–2, MVDOC.1–4, WVD.1–4, WVD2.1–2) bring DATA to 247 commands and the
# contiguous split is 82/82/83; session 17 adds PT2GOV.1–3, PF5PAGE.1–3, D100REG.1–2,
# PT1BASE.1–2 and the Wave E definitions (WVE.1–8 in the no-arg form) → 258 commands, 86/86/86;
# session 20 adds the architecture buildout harness scenarios (ADMC.1–5, ARCHTECH.1–4,
# ARCHPROF.1–4, ARCHMTX.1–2, MATR.1 — 16 commands) → 274 commands, 91/91/92
# session 21 adds the Wave E build-out scenarios (WVE.1.1–1.7 + fixtures, WVE.2.1–2.9,
# WVE.3.1–3.3, WVE.4.1–4.4, WVE.5.1–5.4, WVE.7.1–7.8 — 37 commands) and data_maturity.sh
# (311 commands, 103/104/104); the C2/E.6 harnesses (sequences, campaign diagnostics, typed
# CRM links + D3 policy, console screens, U7 retirement) → 316 commands, 105/105/106.
# session 22 adds the architecture role split (ARCHROLE.1–4, ARCHROLE.LMA.1–4, ARCHROLE.CMA.1–3
# — 11), the ArchiMate viewpoint catalogue (ARCHVP.1–3), the compliance-review re-author check
# (REF.1–3), the R-04 adoption evidence (R04.1–2), session-23 wiring of the 27
# architecture acceptance harnesses (100 scenarios) and the diagram-development harness
# (DIAG.1–6), and session-23 WP harnesses (29 scenarios), plus WEBREAD.1–3, PRARCH.1–3 and CU1.1–12 → 487 commands, 162/162/163
# session 24 adds the UML profile, standard diagram types, service BDD, live-act, ADMC.6 and
# studio/DB checks → 514 commands, 171/171/172
# session 25 adds merqi_m0_registration.sh (10 M0 scenarios, one command) and the tracked-input
# standards-coverage static check → 516 commands, 172/172/172
# origin/main #3438 adds design_pack_readiness_truth.sh DPT3.1 → 517 commands, 172/172/173
# (the design-pack.sh --self-test enforces its own balance rule).
chk "the three data parts are balanced 172/172/173 and partition DATA" \
  "$(part_sizes="$(bash scripts/ci/design-pack.sh --list --data-part 1 | wc -l | tr -d ' ')/$(bash scripts/ci/design-pack.sh --list --data-part 2 | wc -l | tr -d ' ')/$(bash scripts/ci/design-pack.sh --list --data-part 3 | wc -l | tr -d ' ')"; [ "$part_sizes" = "172/172/173" ] && echo yes || echo "$part_sizes")" "yes"
chk "the data parts union equals the whole data list" \
  "$( { bash scripts/ci/design-pack.sh --list --data-part 1; bash scripts/ci/design-pack.sh --list --data-part 2; bash scripts/ci/design-pack.sh --list --data-part 3; } | diff - <(bash scripts/ci/design-pack.sh --list --data) >/dev/null && echo yes || echo no)" "yes"
# #3161/#3162: every @verify scenario of the two new lane harnesses runs in the one data list.
chk "the data list names the seven arch_principles_derivation scenarios once each" \
  "$(dp_list="$(bash scripts/ci/design-pack.sh --list --data)"; hits="$(printf '%s\n' "$dp_list" | grep -E '^bash scripts/ci/tests/arch_principles_derivation\.sh PU3\.[1-7]$' || true)"; printf '%s/%s' "$(printf '%s\n' "$hits" | grep -c . || true)" "$(printf '%s\n' "$hits" | sort -u | grep -c . || true)")" "7/7"
chk "the data list names the four arch_strategy_architect scenarios once each" \
  "$(dp_list="$(bash scripts/ci/design-pack.sh --list --data)"; hits="$(printf '%s\n' "$dp_list" | grep -E '^bash scripts/ci/tests/arch_strategy_architect\.sh CU7\.[1-4]$' || true)"; printf '%s/%s' "$(printf '%s\n' "$hits" | grep -c . || true)" "$(printf '%s\n' "$hits" | sort -u | grep -c . || true)")" "4/4"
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

# #1895 @verify=dp-par.1 — the surfaces list runs concurrently under the bounded scheduler and
# every command is reported. Four synthetic checks that each sleep 2s finish in well under the
# 8s a serial loop would take, and each prints its own `==> [Ns] command` line.
par_start=$SECONDS
par_out="$(DESIGN_PACK_JOBS=4 DESIGN_PACK_LIB_ONLY=1 bash -c 'source scripts/ci/design-pack.sh; run_parallel_list probe "sleep 2; echo ran-one" "sleep 2; echo ran-two" "sleep 2; echo ran-three" "sleep 2; echo ran-four"' 2>&1)"
par_rc=$?
par_el=$((SECONDS - par_start))
chk "dp-par.1 every surface command is reported" \
  "$(printf '%s\n' "$par_out" | grep -cE '^==> \[[0-9]+s\] sleep 2; echo ran-(one|two|three|four)$' || true)" "4"
chk "dp-par.1 the parallel run exits zero when all pass" "$par_rc" "0"
chk "dp-par.1 four workers finish four 2s checks concurrently (<6s)" \
  "$([ "$par_el" -lt 6 ] && echo yes || echo no)" "yes"

# #1895 @verify=dp-par.2 — one failing surface does not stop the others; the failure is
# reported and the run exits non-zero (drain-and-report, never fail-fast).
par_bad_rc=0
par_bad="$(DESIGN_PACK_JOBS=2 DESIGN_PACK_LIB_ONLY=1 bash -c 'source scripts/ci/design-pack.sh; run_parallel_list probe "echo keep-one" "false" "echo keep-two"' 2>&1)" || par_bad_rc=$?
chk "dp-par.2 the other checks still run after a failure" \
  "$(printf '%s\n' "$par_bad" | grep -cE '^keep-(one|two)$' || true)" "2"
chk "dp-par.2 the failing check prints its FAILED timing line" \
  "$(printf '%s\n' "$par_bad" | grep -cE '^==> \[[0-9]+s\] false \(FAILED\)$' || true)" "1"
chk "dp-par.2 the failure is reported and the run exits non-zero" \
  "$([ "$par_bad_rc" -ne 0 ] && printf '%s\n' "$par_bad" | grep -qF 'design-pack: FAILED (probe) — false' && echo yes || echo no)" "yes"

# #2657 @verify=ci-flow.precheck.3 — the precheck is a named subset of DATA and the workflow
# calls design-pack.sh --precheck instead of carrying its own command literals.
chk "the workflow calls the precheck list once" \
  "$(grep -v '^[[:space:]]*#' "$wf" | grep -cF 'scripts/ci/design-pack.sh --precheck' 2>/dev/null || true)" "1"
precheck_list="$(bash scripts/ci/design-pack.sh --list --precheck)"
data_list="$(bash scripts/ci/design-pack.sh --list --data)"
chk "the precheck list is non-empty" "$([ -n "$precheck_list" ] && echo yes || echo no)" "yes"
pre_not_in_data=0
while IFS= read -r cmd; do
  [ -z "$cmd" ] && continue
  grep -cxF -- "$cmd" <<<"$data_list" >/dev/null || pre_not_in_data=$((pre_not_in_data + 1))
done <<<"$precheck_list"
chk "every precheck command is also in the data list" "$pre_not_in_data" "0"
# @verify=ci-flow.precheck.4 — the precheck passes on the materialised snapshot within the 120 s
# cap without the source-derived rebuild, and a failing check fails it by name.
pre_start=$SECONDS
pre_out="$(DESIGN_PACK_PREBUILT=1 bash scripts/ci/design-pack.sh --precheck 2>&1)"
pre_rc=$?
pre_el=$((SECONDS - pre_start))
chk "ci-flow.precheck.4 the precheck passes on the tree" "$pre_rc" "0"
chk "ci-flow.precheck.4 the precheck reports its elapsed total" \
  "$(printf '%s\n' "$pre_out" | grep -cE '^==> \[[0-9]+s\] precheck list complete' || true)" "1"
chk "ci-flow.precheck.4 the precheck finishes inside the 120 s cap" \
  "$([ "$pre_el" -lt 120 ] && echo yes || echo no)" "yes"
chk "ci-flow.precheck.4 the prebuilt precheck does not fetch or rebuild the pack" \
  "$(printf '%s\n' "$pre_out" | grep -cE 'fetch-design-pack|build-design-pack' || true)" "0"
shim="$(mktemp -d)"
printf '#!/usr/bin/env bash\nexit 1\n' >"$shim/node"
chmod +x "$shim/node"
pre_bad_rc=0
pre_bad="$(PATH="$shim:$PATH" DESIGN_PACK_PREBUILT=1 DESIGN_PACK_REPORT_ALL=0 bash scripts/ci/design-pack.sh --precheck 2>&1)" || pre_bad_rc=$?
rm -rf "$shim"
chk "ci-flow.precheck.4 a failing precheck command exits non-zero" \
  "$([ "$pre_bad_rc" -ne 0 ] && echo yes || echo no)" "yes"
chk "ci-flow.precheck.4 a failing precheck names the failing check" \
  "$(printf '%s\n' "$pre_bad" | grep -cF 'design-pack: FAILED (precheck)' || true)" "1"
if [ "$fail" -eq 0 ]; then
  echo "ok: ci-flow.precheck.3 the precheck is a named subset of DATA and the workflow calls it"
  echo "ok: ci-flow.precheck.4 a failing design check fails the precheck inside the 120 s cap"
  echo "ok: CI-LATENCY.2 the design-pack aggregator needs design-data and design-surfaces; the three data parts partition DATA and surfaces are path-gated"
fi

echo "design_pack test: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
