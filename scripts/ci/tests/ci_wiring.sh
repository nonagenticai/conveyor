#!/usr/bin/env bash
# @verify=ciwire.1 checks-fast runs the skill contract and the guard fixtures
# @verify=ciwire2.1 checks-fast runs the extended fixtures (the bounded wait and the review)
# @verify=pubconc.1 the publish job carries its own concurrency group, keyed on the sha
# @verify=pubconc.2 the edited workflow is still actionlint-clean
# @verify=pubconc.3 no other job carries a concurrency key
# @verify=ci-policy.consolidate.1 one policy job carries the four gates
# @verify=ci-policy.consolidate.2 the policy job's data-architecture gate runs its own self-test
# @verify=ci-policy.gate.1 the classify self-test proves the fail-safe and batch path gates
# @verify=ci-policy.gate.2 design-pack and lean-model carry their path gates
# @verify=ci-policy.protect.1 the workflow comment names the live required set
# @verify=ci-policy.static.1 the four sub-second static checks run in the always-on policy job
# @verify=ci-policy.fastfail.1 the cheap invariants refuse before the compile and the suites
# @verify=ci-policy.fastfail.2 the merge gate needs policy, so a policy red skips the compile
# @verify=CI-HK.2 the required-set contract names the live nine contexts (workflow, DELIVERY, stale seven refused)
# @verify=ci-flow.push-proof.5 checks-fast runs on merge_group and the proven-push gate skip is wired
# @verify=ci-flow.policy-report.1 checks downloads the policy report only when policy ran
#
# Before #2032 both controls ran only inside a local gate a session can skip: no workflow
# referenced `check-skills.py` or `test-guards.py`. This fixture asserts the workflow carries both
# commands AND that the same two commands exit 0 in this checkout -- the pair is the point.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
# #2636: checks-fast runs this script, so the design-pack-publish main-only guard fixture is
# wired into CI through it (ci-public.yml job bodies are owned by #2635).
bash scripts/ci/tests/design_pack_publish_guard.sh || fail=1
grep -q 'python3 -I scripts/check-skills.py --check' .github/workflows/ci-public.yml \
  || { echo "FAIL: ci-public.yml does not run check-skills in a CI step"; fail=1; }
grep -q 'python3 -I .claude/hooks/tests/test-guards.py' .github/workflows/ci-public.yml \
  || { echo "FAIL: ci-public.yml does not run the guard fixtures in a CI step"; fail=1; }
# #2048: the bounded wait and the command review are extended fixtures too. Their own checks-fast
# steps run them (so a green fast path is their exit 0); this asserts the workflow still carries
# both, beside the two controls above.
grep -q 'bash scripts/ci/tests/pr_state.sh' .github/workflows/ci-public.yml \
  || { echo "FAIL: ci-public.yml does not run the pr_state fixtures in a CI step"; fail=1; }
grep -q 'bash scripts/ci/tests/session_review.sh' .github/workflows/ci-public.yml \
  || { echo "FAIL: ci-public.yml does not run the session-review fixtures in a CI step"; fail=1; }
[ "$fail" -eq 0 ] || exit 1

# #2086: the service-image publish must not be replaceable by a later push. The workflow-level
# group is one per ref, and `cancel-in-progress: false` only protects a RUNNING run -- a PENDING
# one in the same group is replaced by design (measured 2026-12-10: two main publishes cancelled,
# the commits' images never built). The publish job therefore owns a group keyed on the ref, the
# sha AND the row's image, so a later push can replace neither a running nor a pending publish
# of any single image. #2303: the row key is `matrix.image`, not `matrix.package` — three
# research rows and two media rows share a package (measured 2026-12-11, run 48864673091).
publish_block="$(awk '/^  publish-service-images:/{f=1;next} f&&/^  [A-Za-z0-9_-]+:$/{exit} f' \
  .github/workflows/ci-public.yml)"
grep -qx '    concurrency:' <<<"$publish_block" \
  || { echo "FAIL: publish-service-images carries no job-level concurrency"; fail=1; }
grep -qx '      group: publish-${{ github.ref }}-${{ github.sha }}-${{ matrix.image }}' <<<"$publish_block" \
  || { echo "FAIL: the publish group does not name github.sha and a unique row field"; fail=1; }
grep -qx '      cancel-in-progress: false' <<<"$publish_block" \
  || { echo "FAIL: the publish group does not disable cancelling"; fail=1; }
# Either the per-sha group exists, or a later edit reintroduced the replaceable shape somewhere else.
[ "$(grep -cE '^    concurrency:$' .github/workflows/ci-public.yml)" -eq 1 ] \
  || { echo "FAIL: more than one job declares a concurrency block"; fail=1; }
[ "$fail" -eq 0 ] || exit 1

if command -v actionlint >/dev/null 2>&1; then
  actionlint .github/workflows/ci-public.yml || fail=1
else
  echo "actionlint absent in this environment; the preflight workflow runs it"
fi

python3 -I scripts/check-skills.py --check || fail=1
python3 -I .claude/hooks/tests/test-guards.py > /tmp/ci-wiring-guards.out 2>&1 \
  || { cat /tmp/ci-wiring-guards.out; fail=1; }
tail -1 /tmp/ci-wiring-guards.out
rm -f /tmp/ci-wiring-guards.out

# ---- #2470 Phase 0b: each gate the policy job carries ships an executed self-test --------------
# The two tags above bind these runs. `check-data-architecture.py` is the delivery-governance
# data-drift gate; its own `--self-test` proves the replay/scanner/lifecycle/wiring cases.
# `classify_paths.py` computes the design/lean path gates; its `--self-test` proves the
# fail-safe and batch cases. Running them here makes the tag an executed test, not a prose
# mention, in a file this pull request changes.
python3 -I scripts/check-data-architecture.py --self-test || fail=1
python3 -I scripts/ci/classify_paths.py --self-test || fail=1

# ---- #2470 Phase 0b: one policy job, two path gates, the reconciled required set --------------
# One checker takes a workflow path so the three mutation controls below replay a refused edit.
# A fixture that cannot fail is not a gate; each mutant removes exactly what its case asserts.
workflow=.github/workflows/ci-public.yml
job_block() {
  awk -v job="$1" '
    $0 ~ "^  " job ":$" {f=1; next} f && /^  [A-Za-z0-9_-]+:$/ {exit} f' "$2"
}
staging_gaps() {
  local wf="$1" doc="${2:-docs/plans/03-DELIVERY.md}" out=""
  grep -qx '  policy:' "$wf" || out+="no policy job; "
  for gone in lint dco evidence-ratchet delivery-governance; do
    grep -qx "  $gone:" "$wf" && out+="job $gone still exists; "
  done
  local policy checks_shard
  policy="$(job_block policy "$wf")"
  for step in 'lint: registry invariants' 'dco: every commit is signed off' \
              'evidence-ratchet: the required-evidence ratchet' \
              'delivery-governance: the data-architecture drift gate' \
              'lint: perf budgets + platform evidence' 'lint: migration ledger' \
              'lint: gate text' 'lint: workflow cancel guard'; do
    grep -qF -- "$step" <<<"$policy" || out+="policy has no step '$step'; "
  done
  # dco reads `BASE..HEAD` and evidence-ratchet reads a merge base, so the one policy checkout
  # must fetch full history. The four separate jobs each carried `fetch-depth: 0`; without it
  # here, `git rev-list BASE..HEAD` fails on a depth-1 clone and dco passes vacuously.
  grep -q 'fetch-depth: 0' <<<"$policy" || out+="the policy checkout must fetch full history (fetch-depth: 0); "
  # A consolidation must not drop a flag its absorbed step carried. #2005's register carry is what
  # lets a register-advancing branch run the ratchet at all; the separate evidence-ratchet job on
  # main carried it, and the policy step that absorbed the job must carry it too. Measured
  # 2026-12-13: merging main into this branch dropped it silently — the flag sat outside the
  # conflict hunk, so no conflict was raised.
  grep -q 'PACK_CARRY_REGISTER=1 docs/design/scripts/publish-standards.sh' <<<"$policy" \
    || out+="the policy design-pack step lost PACK_CARRY_REGISTER=1 (#2005); "
  grep -q 'needs: \[classify, policy, no-private-refs, design-precheck\]' "$wf" \
    || out+="checks-shard does not need design-precheck; "
  checks_shard="$(job_block checks-shard "$wf")"
  grep -q 'needs.policy.result' <<<"$checks_shard" || out+="checks-shard does not read policy; "
  grep -q 'needs.design-precheck.result' <<<"$checks_shard" || out+="checks-shard does not read design-precheck; "
  grep -q 'needs.design-pack.result' <<<"$checks_shard" && out+="checks-shard still waits on the full design-pack (#2657); "
  grep -q 'needs.classify.outputs.design_needed' <<<"$(job_block design-precheck "$wf")" \
    || out+="design-precheck carries no design_needed gate; "
  # The queue's shards are expensive (a full package group compile). Gating the queue aggregate
  # on `policy` keeps the same fast-stop the shard has: a DCO/lint refusal in a queued entry
  # must not pay the compile. #2575: the aggregate also needs the four shards it reports on.
  grep -q 'needs: \[classify, policy, checks-shard\]' <<<"$(job_block checks-merge "$wf")" \
    || out+="checks-merge does not need policy and checks-shard (a policy-red queue entry pays the whole gate); "
  grep -q 'needs.classify.outputs.design_needed' <<<"$(job_block design-pack "$wf")" \
    || out+="design-pack carries no design_needed gate; "
  grep -q 'needs.classify.outputs.lean_needed' <<<"$(job_block lean-model "$wf")" \
    || out+="lean-model carries no lean_needed gate; "
  grep -q 'classify_paths.py design' "$wf" || out+="classify does not compute design_needed; "
  grep -q 'classify_paths.py lean' "$wf" || out+="classify does not compute lean_needed; "
  local required stale flat_wf flat_doc
  required='no-private-refs, image, secret-scan, service-image, walk-gate, web-gate, design-pack, checks-fast and checks'
  stale='checks, image, no-private-refs, secret-scan, service-image, walk-gate and web-gate'
  # Collapse line wrapping and comment markers so the assertion tests the contract text, not its
  # line breaks; the mutation controls still substitute the exact phrase on one line.
  flat_wf="$(sed 's/^[[:space:]]*#\{1,2\}[[:space:]]*//' "$wf" | tr '\n' ' ' | tr -s ' ')"
  flat_doc="$(sed 's/^[[:space:]]*//' "$doc" | tr '\n' ' ' | tr -s ' ')"
  grep -qF -- "$required" <<<"$flat_wf" \
    || out+="the required-set comment does not name the live nine contexts; "
  grep -qF -- "$required" <<<"$flat_doc" \
    || out+="docs/plans/03-DELIVERY.md does not name the live nine contexts; "
  grep -qF -- "$stale" <<<"$flat_wf" \
    && out+="the old seven-context required list is back in the workflow; "
  grep -qF -- "$stale" <<<"$flat_doc" \
    && out+="the old seven-context required list is back in docs/plans/03-DELIVERY.md; "
  grep -q 'ruleset 27178695 (active) requires' <<<"$flat_wf" \
    && out+="the stale required-set claim is back; "
  [ -z "$out" ] || { echo "$out"; return 1; }
}
# ── #2684: checks-fast runs on the merge queue; a merge-proven push skips the gate jobs ───────
proven_gaps() { # <workflow> -> missing parts, one per line
  local wf="$1" out="" g cf
  cf="$(job_block checks-fast "$wf")"
  if grep -q "^    if:.*event_name != 'merge_group'" <<<"$cf"; then
    out+="checks-fast still skips merge_group"$'\n'
  fi
  grep -q 'merge_proven: ${{ steps.mergeproven.outputs.merge_proven }}' "$wf" \
    || out+="classify has no merge_proven output"$'\n'
  grep -q 'checks-fast finished .* on the merge queue' "$wf" \
    || out+="checks does not require checks-fast on merge_group"$'\n'
  for g in checks-fast policy design-pack design-precheck secret-scan no-private-refs; do
    grep -q "^    if:.*merge_proven == 'true'" <<<"$(job_block "$g" "$wf")" \
      || out+="$g has no merge-proven push skip"$'\n'
  done
  # #2816: a merge-proven push skips `policy` by design, so no `policy` artifact exists. The
  # download step must run only when policy ran (success or failure; it uploads with always()
  # when it ran), and action download-artifact v8 does not accept `if-no-files-found`.
  local checks_blk
  checks_blk="$(job_block checks "$wf")"
  grep -qE '^[[:space:]]+if-no-files-found:' <<<"$checks_blk" \
    && out+="checks passes if-no-files-found to download-artifact (unsupported in v8)"$'\n'
  grep -q "needs.policy.result == 'success' || needs.policy.result == 'failure'" <<<"$checks_blk" \
    || out+="checks downloads the policy report even when policy was skipped on a proven push"$'\n'
  printf '%s' "$out"
}
pgaps="$(proven_gaps "$workflow")"
if [ -z "$pgaps" ]; then
  echo "ok: ci-flow.push-proof.5 checks-fast runs on merge_group and the proven-push gate skip is wired"
else
  printf '%s' "$pgaps"; fail=1
fi
# Mutation: restore the unconditional policy download with the unsupported input (#2816).
pmut2816="$(mktemp -d)"
sed "s/if: \${{ always() && (needs.policy.result == 'success' || needs.policy.result == 'failure') }}/if: \${{ always() }}/; s/^          path: policy-report$/          path: policy-report\n          if-no-files-found: ignore/" \
  "$workflow" > "$pmut2816/unconditional-download.yml"
[ -n "$(proven_gaps "$pmut2816/unconditional-download.yml")" ] \
  || { echo "FAIL: mutation control: an unconditional policy download was not refused"; fail=1; }
rm -rf "$pmut2816"
if [ "$fail" -eq 0 ]; then
  echo "ok: ci-flow.policy-report.1 checks downloads the policy report only when policy ran"
fi
# Mutation: drop the proven-push clause -> the positive checks above must refuse it.
pmut="$(mktemp -d)"
sed "s/ && !(github.event_name == 'push' && github.ref == 'refs\/heads\/main' && needs.classify.outputs.merge_proven == 'true')//g" \
  "$workflow" > "$pmut/no-proven-skip.yml"
[ -n "$(proven_gaps "$pmut/no-proven-skip.yml")" ] \
  || { echo "FAIL: mutation control: a missing merge-proven skip was not refused"; fail=1; }
rm -rf "$pmut"

staging_gaps "$workflow" || fail=1
tmpd="$(mktemp -d)"
trap 'rm -rf "$tmpd"' EXIT
# Mutation (a): the policy job removed -> the first case must fail.
grep -v '^  policy:$' "$workflow" > "$tmpd/no-policy.yml"
if staging_gaps "$tmpd/no-policy.yml" >/dev/null; then
  echo "FAIL: mutation control (a) was not refused"; fail=1
fi
# Mutation (b): design-pack loses its gate -> the gate case must fail.
sed 's/needs.classify.outputs.design_needed == .true./false/' "$workflow" > "$tmpd/no-gate.yml"
if staging_gaps "$tmpd/no-gate.yml" >/dev/null; then
  echo "FAIL: mutation control (b) was not refused"; fail=1
fi
# Mutation (d): the always-on static checks removed -> the static case must fail.
sed '/name: "lint: perf budgets + platform evidence"/d' "$workflow" > "$tmpd/no-statics.yml"
if staging_gaps "$tmpd/no-statics.yml" >/dev/null; then
  echo "FAIL: mutation control (d) was not refused"; fail=1
fi
# Mutation (g): the register carry dropped -> the flag case must fail.
sed 's/PACK_CARRY_REGISTER=1 docs/PACK_CARRY_REGISTER=0 docs/' "$workflow" > "$tmpd/no-carry.yml"
if staging_gaps "$tmpd/no-carry.yml" >/dev/null; then
  echo "FAIL: mutation control (g) was not refused"; fail=1
fi
# Mutation (h): the merge gate loses its policy need -> the fast-stop case must fail.
awk '
  /^  checks-merge:$/ {in_job=1; print; next}
  in_job && /^    needs: \[classify, policy, checks-shard\]$/ {print "    needs: classify"; next}
  in_job && /^  [A-Za-z0-9_-]+:$/ {in_job=0}
  {print}
' "$workflow" > "$tmpd/no-merge-gate.yml"
if staging_gaps "$tmpd/no-merge-gate.yml" >/dev/null; then
  echo "FAIL: mutation control (h) was not refused"; fail=1
fi
# Mutation (c): the stale required-set claim reintroduced -> the comment case must fail.
sed 's/no-private-refs, image, secret-scan, service-image, walk-gate, web-gate, design-pack, checks-fast and checks/ruleset 27178695 (active) requires lint/' \
  "$workflow" > "$tmpd/stale-set.yml"
if staging_gaps "$tmpd/stale-set.yml" >/dev/null; then
  echo "FAIL: mutation control (c) was not refused"; fail=1
fi
# Mutation (i): the old seven-context list reintroduced -> refused even though it names contexts.
sed 's/no-private-refs, image, secret-scan, service-image, walk-gate, web-gate, design-pack, checks-fast and checks/checks, image, no-private-refs, secret-scan, service-image, walk-gate and web-gate/' \
  "$workflow" > "$tmpd/old-seven.yml"
if staging_gaps "$tmpd/old-seven.yml" >/dev/null; then
  echo "FAIL: mutation control (i) was not refused"; fail=1
fi
# Mutation (j): docs/plans/03-DELIVERY.md drops the live nine -> the doc case must fail.
sed 's/no-private-refs, image, secret-scan, service-image, walk-gate, web-gate, design-pack, checks-fast and checks/checks, image, no-private-refs, secret-scan, service-image, walk-gate and web-gate/' \
  docs/plans/03-DELIVERY.md > "$tmpd/doc-old-seven.md"
if staging_gaps "$workflow" "$tmpd/doc-old-seven.md" >/dev/null; then
  echo "FAIL: mutation control (j) was not refused"; fail=1
fi
# Mutation (k): the old serial pack need restored -> refused (#2657).
sed 's/needs: \[classify, policy, no-private-refs, design-precheck\]/needs: [classify, policy, no-private-refs, design-pack]/' \
  "$workflow" > "$tmpd/old-serial-need.yml"
if staging_gaps "$tmpd/old-serial-need.yml" >/dev/null; then
  echo "FAIL: mutation control (k) was not refused"; fail=1
fi
# #2657 @verify=ci-flow.precheck.5 — the wiring fixture refuses the restored serial design-pack
# need and a missing design-precheck gate.
if [ "$fail" -eq 0 ]; then
  echo "ok: ci-flow.precheck.5 the wiring fixture refuses checks-shard needing design-pack and a missing precheck gate"
fi

# ---- #2510 follow-up: the cheap invariants refuse before the compile and the two suites -------
# A 0.045 s static check refused `checks-merge` at minute 73 (run 49120702549) because the block
# ran last. The order is the gate: a static failure must refuse before the compile, and the early
# `exit 1` itself — not merely its comment — must sit between the statics and the compile.
gatesh=scripts/ci/gate-affected.sh
fastfail_gaps() { # <gate-affected.sh> -> the missing parts, one per line
  local g="$1" bl cl gl ge out=""
  bl="$(grep -n 'perf-budgets.py --check --evidence' "$g" | head -1 | cut -d: -f1)"
  cl="$(grep -n 'check 1: clippy' "$g" | head -1 | cut -d: -f1)"
  gl="$(grep -n 'nothing below can change a static verdict' "$g" | head -1 | cut -d: -f1)"
  if [ -z "$bl" ] || [ -z "$cl" ] || [ "$bl" -ge "$cl" ]; then
    out+="statics do not precede the compile (budgets $bl vs clippy $cl)"$'\n'
  fi
  if [ -z "$gl" ]; then
    out+="no early refusal after the statics"$'\n'
  else
    # the first `exit 1` after the guard comment is the early refusal
    ge="$(awk -v s="$gl" 'NR>s && /^[[:space:]]*exit 1$/ {print NR; exit}' "$g")"
    if [ -z "$ge" ] || [ "$ge" -ge "$cl" ]; then
      out+="the early exit is not between the statics and the compile (guard $gl, exit $ge, clippy $cl)"$'\n'
    fi
  fi
  printf '%s' "$out"
}
gaps="$(fastfail_gaps "$gatesh")"
[ -z "$gaps" ] || { printf '%s' "$gaps"; fail=1; }
# Mutation (e): the statics moved behind the compile -> the order case must fail.
grep -v 'perf-budgets.py --check --evidence' "$gatesh" > "$tmpd/statics-late.sh"
echo 'echo "check 5: perf budgets"; python3 scripts/ci/perf-budgets.py --check --evidence docs/evidence/platform-perf.json' >> "$tmpd/statics-late.sh"
[ -n "$(fastfail_gaps "$tmpd/statics-late.sh")" ] || { echo "FAIL: mutation control (e) was not refused"; fail=1; }
# Mutation (f): the guard's exit moved behind the compile -> the guard case must fail, not pass
# on the surviving comment text (a comment is not a gate).
gl="$(grep -n 'nothing below can change a static verdict' "$gatesh" | head -1 | cut -d: -f1)"
awk -v s="$gl" 'NR>s && /^[[:space:]]*exit 1$/ && !done {done=1; next} {print}' "$gatesh" > "$tmpd/exit-moved.sh"
[ -n "$(fastfail_gaps "$tmpd/exit-moved.sh")" ] || { echo "FAIL: mutation control (f) was not refused"; fail=1; }

[ "$fail" -eq 0 ] || exit 1
echo "ok: CI-HK.2 the required-set contract names the live nine contexts in the workflow and DELIVERY and refuses the old seven"
echo "ci_wiring: OK"
