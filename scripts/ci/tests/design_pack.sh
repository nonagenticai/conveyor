#!/usr/bin/env bash
# Pins the one-source rule of scripts/ci/design-pack.sh (#1086).
#
# @verify=endpoint-designpack-mirror — the design-pack data list is the one source for the action-data and index
#   checks; the workflow copies no command literal of its own.
# @verify=CI-LATENCY.2 — design-pack aggregator waits for balanced data groups and surfaces
#   behind the single required context; surfaces are path-gated independently.
# @verify=GATEFIX.15.1 — local design-pack data parts run concurrently with deterministic ordered output and a shared-writer barrier
#
# The measured failure this prevents: on 2026-11-30 PRs #1056, #1057 and #1058 each ran the
# declared local gate and each failed `design-pack` in CI, because the local gates did not run
# the list — `coverage.json` stale, the documents index stale, `check-v2`'s failed asset.
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"
for arg in "$@"; do
  case "$arg" in
    GATEFIX.15.1) ;;
    *) echo "design_pack: unknown argument: $arg" >&2; exit 2 ;;
  esac
done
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
chk "no design-pack job reads the shared mutable staging branch (#3463)" \
  "$(grep -cF 'PACK_DATA_REF: refs/heads/design-pack-data' "$wf" 2>/dev/null || true)" "0"
chk "design-precheck and design-pack-build run in pin mode (#3463)" \
  "$(grep -cF 'PACK_DATA_PIN: "1"' "$wf" 2>/dev/null || true)" "2"
# #3463: the PR/merge-queue check validates the ledger against the database-derived bundle
# pinned to the PR base's immutable design-pack-data-at/<sha> tag (superseding #2414's shared
# refs/heads/design-pack-data read). Since #3332 the materialisation runs once in
# design-pack-build; the data groups and surfaces consume its artifact with DESIGN_PACK_PREBUILT.
build_job="$(awk '/^  design-pack-build:$/ {on=1; next} on && /^  [a-z][a-z0-9-]*:$/ {exit} on' "$wf")"
chk "the build job exists and pins the database-derived bundle to the PR base (#3463)" \
  "$(printf '%s\n' "$build_job" | grep -cF 'PACK_DATA_PIN: "1"' || true)" "1"
chk "the build job builds the pack once via design-pack.sh's build_pack" \
  "$(printf '%s\n' "$build_job" | grep -cF 'source scripts/ci/design-pack.sh; build_pack' || true)" "1"
chk "the build job carries the same design_needed/merge_proven skip gate as design-data" \
  "$( [ "$(printf '%s\n' "$build_job" | grep -cF 'needs.classify.outputs.design_needed' || true)" -eq 1 ] && [ "$(printf '%s\n' "$build_job" | grep -cF 'needs.classify.outputs.merge_proven' || true)" -eq 1 ] && echo yes || echo no)" "yes"
chk "the build job uploads the design-pack artifact once" \
  "$(printf '%s\n' "$build_job" | grep -cF 'name: design-pack' || true)" "1"
chk "design-data and design-surfaces consume the prebuilt pack (#3332)" \
  "$( [ "$(grep -cF 'needs: [classify, design-pack-build]' "$wf" || true)" -eq 2 ] && [ "$(grep -cF 'DESIGN_PACK_PREBUILT: "1"' "$wf" || true)" -eq 2 ] && [ "$(grep -cF 'name: design-pack' "$wf" || true)" -eq 3 ] && echo yes || echo no)" "yes"
data_step="$(awk '/- name: the pack.s data and claims/{f=1} f{print} /run: bash scripts\/ci\/design-pack.sh --data/{f=0}' "$wf")"
chk "the data step consumes the prebuilt pack instead of the pin-mode rebuild" \
  "$(printf '%s\n' "$data_step" | grep -cF 'DESIGN_PACK_PREBUILT: "1"' || true)" "1"
# The one-source rule: a command literal in an executed step is the drift that reds the queue.
# Comment lines are exempt — the workflow's own notes may name a check without running it.
chk "no data command is copied into the workflow" \
  "$(grep -v '^[[:space:]]*#' "$wf" | grep -cF 'build-coverage.py --check' || true)" "0"
# Every listed command's script exists (delegates to the list owner's own check).
bash scripts/ci/design-pack.sh --self-test >/dev/null 2>&1
chk "design-pack --self-test passes" "$?" "0"
# The expected sizes come from the list itself, not a hardcoded triple: two branches can each add
# a data item and their synthetic merge measure one more than either (#3463 → 73/74/74).
chk "the three data parts are balanced to one and partition DATA" \
  "$(n=$(bash scripts/ci/design-pack.sh --list --data | wc -l | tr -d ' '); s1=$(bash scripts/ci/design-pack.sh --list --data-part 1 | wc -l | tr -d ' '); s2=$(bash scripts/ci/design-pack.sh --list --data-part 2 | wc -l | tr -d ' '); s3=$(bash scripts/ci/design-pack.sh --list --data-part 3 | wc -l | tr -d ' '); e1=$((n / 3)); e2=$((2 * n / 3 - n / 3)); e3=$((n - 2 * n / 3)); [ "$s1/$s2/$s3" = "$e1/$e2/$e3" ] && [ $((s1 + s2 + s3)) -eq "$n" ] && echo yes || echo "$s1/$s2/$s3")" "yes"
chk "the data parts union equals the whole data list" \
  "$( { bash scripts/ci/design-pack.sh --list --data-part 1; bash scripts/ci/design-pack.sh --list --data-part 2; bash scripts/ci/design-pack.sh --list --data-part 3; } | diff - <(bash scripts/ci/design-pack.sh --list --data) >/dev/null && echo yes || echo no)" "yes"
chk "the data list names the coverage check" \
  "$(bash scripts/ci/design-pack.sh --list --data | grep -cF 'build-coverage.py --check')" "1"
# #3161/#3162: every @verify scenario of the two new lane harnesses runs in the one data list.
chk "the data list names the seven arch_principles_derivation scenarios once each" \
  "$(dp_list="$(bash scripts/ci/design-pack.sh --list --data)"; hits="$(printf '%s\n' "$dp_list" | grep -E '^bash scripts/ci/tests/arch_principles_derivation\.sh PU3\.[1-7]$' || true)"; printf '%s/%s' "$(printf '%s\n' "$hits" | grep -c . || true)" "$(printf '%s\n' "$hits" | sort -u | grep -c . || true)")" "7/7"
chk "the data list names the four arch_strategy_architect scenarios once each" \
  "$(dp_list="$(bash scripts/ci/design-pack.sh --list --data)"; hits="$(printf '%s\n' "$dp_list" | grep -E '^bash scripts/ci/tests/arch_strategy_architect\.sh CU7\.[1-4]$' || true)"; printf '%s/%s' "$(printf '%s\n' "$hits" | grep -c . || true)" "$(printf '%s\n' "$hits" | sort -u | grep -c . || true)")" "4/4"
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
# #3332 GATEFIX.15.1 — local `--data` runs the three data parts concurrently, replays
# their output in DATA order, and lifts the shared writers/readers into a serial barrier.
dp_tmp="$(mktemp -d "${TMPDIR:-/tmp}/design-pack-par.XXXXXX")"
dp_log="$dp_tmp/order.log"
dp_shared="$dp_tmp/shared"
mkdir -p "$dp_shared"
dp_cmd="$dp_tmp/cmd.sh"
cat >"$dp_cmd" <<'SH'
#!/usr/bin/env bash
name="$1"; sl="$2"; mode="$3"; shared="$4"; log="$5"
case "$mode" in
  writer)
    sleep "$sl"
    printf 'writer:%s\n' "$name" >> "$log"
    printf 'written\n' > "$shared/flag"
    printf 'out:%s\n' "$name"
    ;;
  reader)
    sleep "$sl"
    [ -f "$shared/flag" ] || { echo "missing shared flag" >&2; exit 1; }
    printf 'reader:%s\n' "$name" >> "$log"
    printf 'out:%s\n' "$name"
    ;;
  *)
    printf 'start:%s\n' "$name" >> "$log"
    sleep "$sl"
    printf 'out:%s\n' "$name"
    printf 'end:%s\n' "$name" >> "$log"
    ;;
esac
SH
chmod +x "$dp_cmd"
dp_writer_cmd="bash $dp_cmd W 0 writer $dp_shared $dp_log"
dp_reader_cmd="bash $dp_cmd R 0 reader $dp_shared $dp_log"
dp_p1a_cmd="bash $dp_cmd p1a 1.0 worker $dp_shared $dp_log"
dp_p2a_cmd="bash $dp_cmd p2a 1.0 worker $dp_shared $dp_log"
dp_p2b_cmd="bash $dp_cmd p2b 0.1 worker $dp_shared $dp_log"
dp_p2c_cmd="bash $dp_cmd p2c 0 worker $dp_shared $dp_log"
dp_p3a_cmd="bash $dp_cmd p3a 1.0 worker $dp_shared $dp_log"
dp_p3b_cmd="bash $dp_cmd p3b 0.1 worker $dp_shared $dp_log"
dp_p3c_cmd="bash $dp_cmd p3c 0 worker $dp_shared $dp_log"
dp_out_file="$dp_tmp/out.txt"
dp_rc=0
env DESIGN_PACK_LIB_ONLY=1 bash -c '
  cmds=("$@"); set --
  source scripts/ci/design-pack.sh
  DATA=("${cmds[@]}")
  DATA_SHARED_WRITERS=("${cmds[0]}")
  DATA_SHARED_READERS=("${cmds[1]}")
  run_data_parallel
' _ "$dp_writer_cmd" "$dp_reader_cmd" "$dp_p1a_cmd" "$dp_p2a_cmd" "$dp_p2b_cmd" "$dp_p2c_cmd" \
  "$dp_p3a_cmd" "$dp_p3b_cmd" "$dp_p3c_cmd" \
  >"$dp_out_file" 2>&1 || dp_rc=$?
chk "GATEFIX.15.1 local data parallel run exits zero" "$dp_rc" "0"
dp_started_before_end="$(awk '/^end:/{exit} /^start:/{n++} END{print n+0}' "$dp_log" 2>/dev/null || echo 0)"
chk "GATEFIX.15.1 three data parts start concurrently before any part finishes" \
  "$([ "${dp_started_before_end:-0}" -ge 3 ] && echo yes || echo no)" "yes"
chk "GATEFIX.15.1 data parts replay their output in DATA order" \
  "$(grep '^out:' "$dp_out_file" 2>/dev/null | sed 's/^out://' | paste -sd, -)" "W,R,p1a,p2a,p2b,p2c,p3a,p3b,p3c"
dp_last_end="$(grep -n '^end:' "$dp_log" 2>/dev/null | tail -1 | sed -n '1s/:.*//p')"
dp_writer_line="$(grep -n '^writer:W$' "$dp_log" 2>/dev/null | sed -n '1s/:.*//p')"
dp_reader_line="$(grep -n '^reader:R$' "$dp_log" 2>/dev/null | sed -n '1s/:.*//p')"
chk "GATEFIX.15.1 shared writer and reader run in a serial barrier after the workers, writer first" \
  "$([ -n "$dp_last_end" ] && [ -n "$dp_writer_line" ] && [ -n "$dp_reader_line" ] \
      && [ "$dp_last_end" -lt "$dp_writer_line" ] && [ "$dp_writer_line" -lt "$dp_reader_line" ] \
      && echo yes || echo no)" "yes"
rm -rf "$dp_tmp"

if [ "$fail" -eq 0 ]; then
  echo "ok: ci-flow.precheck.3 the precheck is a named subset of DATA and the workflow calls it"
  echo "ok: ci-flow.precheck.4 a failing design check fails the precheck inside the 120 s cap"
  echo "ok: CI-LATENCY.2 the design-pack aggregator needs design-data and design-surfaces; the three data parts partition DATA and surfaces are path-gated"
  echo "ok: GATEFIX.15.1 local design-pack data parts run concurrently with deterministic DATA-order output and a shared-writer barrier"
fi

echo "design_pack test: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
