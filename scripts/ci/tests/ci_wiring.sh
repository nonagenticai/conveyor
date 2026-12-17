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
# @verify=ci-flow.queue-audit.4 checks-fast always runs the four merge-queue attribution fixtures
# @verify=ci-flow.queue-batch.6 image and service-image skip at job level on merge_group
# @verify=ci-flow.push-proof.5 checks-fast runs on merge_group and the proven-push gate skip is wired
# @verify=ci-flow.policy-report.1 checks downloads the policy report only when policy ran
# @verify=ci-flow.early-format.1 checks-early carries fmt and the cheap offline fixtures on ubuntu-latest, and checks-fast no longer does
# @verify=ci-flow.early-format.6 wiring mutation controls refuse a weakened early gate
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
guards_out="$(mktemp "${TMPDIR:-/tmp}/ci-wiring-guards.XXXXXX")"
python3 -I .claude/hooks/tests/test-guards.py > "$guards_out" 2>&1 \
  || { cat "$guards_out"; fail=1; }
tail -1 "$guards_out"
rm -f "$guards_out"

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
# #2804: `checks-early` carries fmt and the cheap offline fixtures on ubuntu-latest; the
# four shards and the queue aggregate wait on it, and `checks` names it.
early_gaps() { # <workflow> -> every missing early-gate assertion, one per line
  local wf="$1" out="" early fast shard merge checks early_if fast_if
  early="$(job_block checks-early "$wf")"
  fast="$(job_block checks-fast "$wf")"
  shard="$(job_block checks-shard "$wf")"
  merge="$(job_block checks-merge "$wf")"
  checks="$(job_block checks "$wf")"
  [ -n "$early" ] || { printf 'no checks-early job; ' ; return 0; }
  grep -qx '    needs: classify' <<<"$early" || out+="checks-early does not need classify; "
  grep -qx '    runs-on: ubuntu-latest' <<<"$early" \
    || out+="checks-early does not run on ubuntu-latest; "
  early_if="$(grep -m1 '^    if:' <<<"$early" || true)"
  fast_if="$(grep -m1 '^    if:' <<<"$fast" || true)"
  [ -n "$early_if" ] && [ "$early_if" = "$fast_if" ] \
    || out+="checks-early condition differs from checks-fast; "
  for clause in '!github.event.repository.private' \
                "needs.classify.outputs.docs_only != 'true'" \
                "(github.event_name == 'push' || needs.classify.outputs.generated_only != 'true')" \
                "needs.classify.outputs.merge_proven == 'true'"; do
    grep -qF -- "$clause" <<<"$early_if" \
      || out+="checks-early condition lacks '$clause'; "
  done
  for needle in 'rustup show' 'rustc --version' \
                'rust-toolchain.toml' 'ARG RUST_TOOLCHAIN=' \
                '- name: cargo fmt' \
                'run: cargo fmt --all -- --check'; do
    grep -qF -- "$needle" <<<"$early" \
      || out+="checks-early lacks '$needle'; "
  done
  for cmd in 'bash scripts/ci/tests/merge_proven.sh' \
             'bash scripts/ci/tests/merge_verdict.sh' \
             'bash scripts/ci/tests/ci_shard_contract.sh' \
             'bash scripts/ci/tests/checks_shard_disk_reclaim.sh' \
             'bash scripts/ci/tests/shard_package_split.sh' \
             'bash scripts/ci/tests/affected.sh'; do
    grep -qF -- "$cmd" <<<"$early" \
      || out+="checks-early does not run $cmd; "
    grep -qF -- "$cmd" <<<"$fast" \
      && out+="checks-fast still runs $cmd; "
  done
  grep -qF -- '- name: cargo fmt' <<<"$fast" \
    && out+="checks-fast still runs cargo fmt; "
  grep -qF -- 'cargo fmt --all -- --check' <<<"$fast" \
    && out+="checks-fast still runs cargo fmt --all -- --check; "
  grep -qF -- 'needs: [classify, policy, no-private-refs, design-precheck, checks-early, shard-plan]' <<<"$shard" \
    || out+="checks-shard needs checks-early; "
  grep -qF -- "(needs.checks-early.result == 'success' || needs.checks-early.result == 'skipped')" <<<"$shard" \
    || out+="checks-shard does not gate on checks-early result; "
  grep -qF -- 'needs: [classify, policy, checks-shard, checks-early, shard-plan]' <<<"$merge" \
    || out+="checks-merge needs checks-early; "
  grep -qF -- 'EARLY_RESULT: ${{ needs.checks-early.result }}' <<<"$merge" \
    || out+="checks-merge does not read checks-early result; "
  grep -qF -- 'checks-early finished' <<<"$merge" \
    || out+="checks-merge does not name a failed checks-early; "
  grep -qF -- 'checks-early' <<<"$(grep -m1 '^    needs:' <<<"$checks" || true)" \
    || out+="checks does not need checks-early; "
  grep -qF -- 'EARLY_RESULT: ${{ needs.checks-early.result }}' <<<"$checks" \
    || out+="checks does not read checks-early result; "
  grep -qF -- "echo \"::error::checks-early finished '\${EARLY_RESULT}', not 'success'\"" <<<"$checks" \
    || out+="checks does not fail naming checks-early; "
  grep -qF -- 'checks-early=${EARLY_RESULT}' <<<"$checks" \
    || out+="checks skipped-shard message does not name checks-early; "
  printf '%s' "$out"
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
  grep -q 'needs: \[classify, policy, no-private-refs, design-precheck, checks-early, shard-plan\]' "$wf" \
    || out+="checks-shard does not need design-precheck, checks-early and shard-plan; "
  checks_shard="$(job_block checks-shard "$wf")"
  grep -q 'needs.policy.result' <<<"$checks_shard" || out+="checks-shard does not read policy; "
  grep -q 'needs.design-precheck.result' <<<"$checks_shard" || out+="checks-shard does not read design-precheck; "
  grep -q 'needs.design-pack.result' <<<"$checks_shard" && out+="checks-shard still waits on the full design-pack (#2657); "
  grep -q 'needs.classify.outputs.design_needed' <<<"$(job_block design-precheck "$wf")" \
    || out+="design-precheck carries no design_needed gate; "
  # The queue's shards are expensive (a full package group compile). Gating the queue aggregate
  # on `policy` keeps the same fast-stop the shard has: a DCO/lint refusal in a queued entry
  # must not pay the compile. #2575: the aggregate also needs the four shards it reports on.
  grep -q 'needs: \[classify, policy, checks-shard, checks-early, shard-plan\]' <<<"$(job_block checks-merge "$wf")" \
    || out+="checks-merge does not need policy, checks-shard, checks-early and shard-plan (a policy- or early-red queue entry pays the whole gate); "
  grep -q 'needs.classify.outputs.design_needed' <<<"$(job_block design-pack "$wf")" \
    || out+="design-pack carries no design_needed gate; "
  grep -q 'needs.classify.outputs.lean_needed' <<<"$(job_block lean-model "$wf")" \
    || out+="lean-model carries no lean_needed gate; "
  local img svc
  img="$(job_block image "$wf")"
  svc="$(job_block service-image "$wf")"
  grep -q "^    if:.*github.event_name != 'merge_group'" <<<"$img" \
    || out+="image still runs on merge_group; "
  grep -q "^    if:.*github.event_name != 'merge_group'" <<<"$svc" \
    || out+="service-image still runs on merge_group; "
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

if staging_gaps "$workflow"; then
  echo "ok: ci-flow.queue-batch.6 image and service-image skip at job level on merge_group"
else
  fail=1
fi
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
  in_job && /^    needs: \[classify, policy, checks-shard, checks-early, shard-plan\]$/ {print "    needs: classify"; next}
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
sed 's/needs: \[classify, policy, no-private-refs, design-precheck, checks-early, shard-plan\]/needs: [classify, policy, no-private-refs, design-pack]/' \
  "$workflow" > "$tmpd/old-serial-need.yml"
if staging_gaps "$tmpd/old-serial-need.yml" >/dev/null; then
  echo "FAIL: mutation control (k) was not refused"; fail=1
fi
# #2657 @verify=ci-flow.precheck.5 — the wiring fixture refuses the restored serial design-pack
# need and a missing design-precheck gate.
if [ "$fail" -eq 0 ]; then
  echo "ok: ci-flow.precheck.5 the wiring fixture refuses checks-shard needing design-pack and a missing precheck gate"
fi

# Mutation (k): image/service-image lose the merge_group job skip -> the queue-job case fails.
sed "s/ && github.event_name != 'merge_group'//g" "$workflow" > "$tmpd/no-queue-skip.yml"
if staging_gaps "$tmpd/no-queue-skip.yml" >/dev/null; then
  echo "FAIL: mutation control (k) was not refused"; fail=1
fi

# ---- #2804: the cheap early gate is wired and its regressions are refused ---------------------
egaps="$(early_gaps "$workflow")"
if [ -z "$egaps" ]; then
  echo "ok: ci-flow.early-format.1 checks-early carries fmt and the cheap offline fixtures on ubuntu-latest, and checks-fast no longer does"
else
  printf 'FAIL: checks-early wiring: %s\n' "$egaps"; fail=1
fi
# Mutation: remove `cargo fmt` from checks-early -> refused, naming the missing fmt step.
sed '/^      - name: cargo fmt$/,+1d' "$workflow" > "$tmpd/early-no-fmt.yml"
emut="$(early_gaps "$tmpd/early-no-fmt.yml")"
if [ -z "$emut" ] || [[ "$emut" != *"cargo fmt"* ]]; then
  echo "FAIL: mutation control (early fmt removed) was not refused with its assertion named"; fail=1
fi
# Mutation: checks-early moves to arc-medium (no rustup) -> refused, naming ubuntu-latest.
awk '
  /^  checks-early:$/ {in_early=1; print; next}
  in_early && /^  [A-Za-z0-9_-]+:$/ {in_early=0}
  in_early && /^    runs-on: ubuntu-latest$/ {print "    runs-on: arc-medium"; next}
  {print}
' "$workflow" > "$tmpd/early-arc-medium.yml"
emut="$(early_gaps "$tmpd/early-arc-medium.yml")"
if [ -z "$emut" ] || [[ "$emut" != *"ubuntu-latest"* ]]; then
  echo "FAIL: mutation control (checks-early arc-medium) was not refused with its assertion named"; fail=1
fi
# Mutation: checks-shard drops its checks-early need -> refused, naming the shard need.
sed 's/needs: \[classify, policy, no-private-refs, design-precheck, checks-early, shard-plan\]/needs: [classify, policy, no-private-refs, design-precheck, shard-plan]/' \
  "$workflow" > "$tmpd/shard-no-early.yml"
emut="$(early_gaps "$tmpd/shard-no-early.yml")"
if [ -z "$emut" ] || [[ "$emut" != *"checks-shard needs checks-early"* ]]; then
  echo "FAIL: mutation control (checks-shard early need dropped) was not refused with its assertion named"; fail=1
fi
# Mutation: checks-merge drops its checks-early need -> refused, naming the merge need.
sed 's/needs: \[classify, policy, checks-shard, checks-early, shard-plan\]/needs: [classify, policy, checks-shard, shard-plan]/' \
  "$workflow" > "$tmpd/merge-no-early.yml"
emut="$(early_gaps "$tmpd/merge-no-early.yml")"
if [ -z "$emut" ] || [[ "$emut" != *"checks-merge needs checks-early"* ]]; then
  echo "FAIL: mutation control (checks-merge early need dropped) was not refused with its assertion named"; fail=1
fi
if [ "$fail" -eq 0 ]; then
  echo "ok: ci-flow.early-format.6 wiring mutation controls refuse a weakened early gate"
fi

# ---- #2674: the merge_group classify diff covers the whole HEADGREEN stack, not one entry ----
# Live 2026-12-15 (run 49507344634): HEADGREEN chains the queue commits, so merge_group.base_sha
# is only the PREVIOUS entry's commit. `base_sha..head` saw just the last entry; a 5-entry group
# whose top PR touched only generated paths was classified generated_only. The classify step must
# diff from the base branch merge-base instead, and fall back to the fail-safe defaults when the
# base branch cannot be resolved.
grep -qF 'MQ_BASE_REF: ${{ github.event.merge_group.base_ref }}' "$workflow" \
  || { echo "FAIL: classify does not read merge_group.base_ref"; fail=1; }
grep -qF 'git merge-base "origin/$mq_base" "$MQ_HEAD"' "$workflow" \
  || { echo "FAIL: classify merge_group diff is not taken from the base branch merge-base"; fail=1; }
grep -qF 'merge_group)  diff_range="${MQ_BASE}..${MQ_HEAD}"' "$workflow" \
  && { echo "FAIL: classify still diffs base_sha..head on merge_group"; fail=1; }

classify_script() { # <workflow> <outfile> -> the id: classify run block, dedented
  python3 - "$1" "$2" <<'PYCLASSIFY'
import sys
from pathlib import Path
lines = Path(sys.argv[1]).read_text().splitlines()
starts = [i for i, l in enumerate(lines) if l.strip() == "- id: classify"]
if len(starts) != 1:
    raise SystemExit(f"expected one classify step, found {len(starts)}")
j = starts[0]
while j < len(lines) and lines[j].strip() != "run: |":
    j += 1
if j >= len(lines):
    raise SystemExit("classify step has no run: | block")
indent = len(lines[j]) - len(lines[j].lstrip())
k = j + 1
body = []
while k < len(lines) and (lines[k].strip() == "" or len(lines[k]) - len(lines[k].lstrip()) > indent):
    body.append(lines[k][indent + 2 :] if lines[k].strip() else "")
    k += 1
Path(sys.argv[2]).write_text("\n".join(body) + "\n")
PYCLASSIFY
}

classify_fixture() { # <workflow> <dir> -> the GITHUB_OUTPUT lines for a chained two-entry stack
  local wf="$1" dir="$2"
  mkdir -p "$dir"
  classify_script "$wf" "$dir/classify.sh" || return 1
  rm -rf "$dir/repo"
  mkdir -p "$dir/repo/scripts/ci"
  cp scripts/ci/classify_paths.py scripts/ci/service-images-affected.py "$dir/repo/scripts/ci/"
  (
    cd "$dir/repo"
    git init -q
    git config user.email t@example.invalid
    git config user.name t
    mkdir -p docs/design/data
    echo main > docs/readme.md
    git add -A && git commit -qm "main"
    M="$(git rev-parse HEAD)"
    mkdir -p crates/foo
    echo code > crates/foo/src.rs
    git add -A && git commit -qm "first entry (#100)"
    C1="$(git rev-parse HEAD)"
    echo '{}' > docs/design/data/x.json
    git add -A && git commit -qm "second entry (#101)"
    C2="$(git rev-parse HEAD)"
    git update-ref refs/remotes/origin/main "$M"
    : > "$dir/out.txt"
    env -i PATH="$PATH" HOME="$HOME" EVENT_NAME=merge_group MQ_BASE="$C1" MQ_HEAD="$C2" \
      MQ_BASE_REF=refs/heads/main GITHUB_OUTPUT="$dir/out.txt" \
      bash "$dir/classify.sh"
  ) || return 1
  cat "$dir/out.txt"
}

c_real="$(classify_fixture "$workflow" "$tmpd/classify-real")" || { echo "FAIL: classify fixture did not run"; fail=1; }
grep -qx 'generated_only=false' <<<"$c_real" \
  || { echo "FAIL: a chained merge_group stack classified as generated-only (the last entry leaked into classify): $c_real"; fail=1; }
grep -qx 'design_needed=true' <<<"$c_real" \
  || { echo "FAIL: chained stack lost design_needed: $c_real"; fail=1; }
grep -qx 'image_needed=false' <<<"$c_real" \
  || { echo "FAIL: chained stack mis-set image_needed: $c_real"; fail=1; }
# Mutation control: restore the old base_sha..head range -> the same chained stack becomes
# generated_only=true and the case must detect it.
python3 - "$workflow" "$tmpd/old-mq-range.yml" <<'PYMUT'
import sys
from pathlib import Path
text = Path(sys.argv[1]).read_text()
old = 'mb="$(git merge-base "origin/$mq_base" "$MQ_HEAD" 2>/dev/null)"'
if old not in text:
    raise SystemExit("mutation anchor not found")
Path(sys.argv[2]).write_text(text.replace(old, 'mb="$MQ_BASE"', 1))
PYMUT
c_mut="$(classify_fixture "$tmpd/old-mq-range.yml" "$tmpd/classify-mut")" || { echo "FAIL: mutant classify fixture did not run"; fail=1; }
grep -qx 'generated_only=true' <<<"$c_mut" \
  || { echo "FAIL: mutation control did not reproduce the old single-entry classification: $c_mut"; fail=1; }
echo "ok: ci-flow.queue-batch.6 merge_group classify diffs the whole HEADGREEN stack from the base branch"

# The same HEADGREEN range rule applies to the walk classifier: a multi-entry group whose last
# entry touches neither apps/walk must still run the gate when an EARLIER entry changed that
# tree. (The web classifier's identical change is deferred while its base suite fails.)
step_script() { # <workflow> <step-id> <outfile> -> the step's run: | block, dedented
  python3 - "$1" "$2" "$3" <<'PYSTEP'
import sys
from pathlib import Path
lines = Path(sys.argv[1]).read_text().splitlines()
step_id, out = sys.argv[2], sys.argv[3]
starts = [i for i, l in enumerate(lines) if l.strip() == f"- id: {step_id}"]
if len(starts) != 1:
    raise SystemExit(f"expected one step - id: {step_id}, found {len(starts)}")
j = starts[0]
while j < len(lines) and lines[j].strip() != "run: |":
    j += 1
if j >= len(lines):
    raise SystemExit("step has no run: | block")
indent = len(lines[j]) - len(lines[j].lstrip())
k = j + 1
body = []
while k < len(lines) and (lines[k].strip() == "" or len(lines[k]) - len(lines[k].lstrip()) > indent):
    body.append(lines[k][indent + 2 :] if lines[k].strip() else "")
    k += 1
Path(out).write_text("\n".join(body) + "\n")
PYSTEP
}

gate_fixture() { # <workflow> <dir> <code-path> <out-key>
  local wf="$1" dir="$2" code="$3" key="$4"
  mkdir -p "$dir"
  step_script "$wf" changed "$dir/classify.sh" || return 1
  rm -rf "$dir/repo"
  mkdir -p "$dir/repo/$(dirname "$code")"
  (
    cd "$dir/repo"
    git init -q
    git config user.email t@example.invalid
    git config user.name t
    echo main > readme.txt
    git add -A && git commit -qm "main"
    M="$(git rev-parse HEAD)"
    echo code > "$code"
    git add -A && git commit -qm "first entry (#100)"
    C1="$(git rev-parse HEAD)"
    echo more >> readme.txt
    git add -A && git commit -qm "second entry (#101)"
    C2="$(git rev-parse HEAD)"
    git update-ref refs/remotes/origin/main "$M"
    : > "$dir/out.txt"
    env -i PATH="$PATH" HOME="$HOME" EVENT_NAME=merge_group MQ_BASE="$C1" MQ_HEAD="$C2" \
      MQ_BASE_REF=refs/heads/main GITHUB_OUTPUT="$dir/out.txt" \
      bash "$dir/classify.sh"
  ) || return 1
  cat "$dir/out.txt"
}

for spec in "walk.yml:apps/walk/src/app.js:walk"; do
  wname="${spec%%:*}"; rest="${spec#*:}"; code="${rest%:*}"; key="${rest##*:}"
  gate_wf=".github/workflows/$wname"
  g_real="$(gate_fixture "$gate_wf" "$tmpd/gate-$key" "$code" "$key")" \
    || { echo "FAIL: $wname classify fixture did not run"; fail=1; }
  grep -qx "$key=true" <<<"$g_real" \
    || { echo "FAIL: $wname classify missed an earlier entry's change in a chained stack: $g_real"; fail=1; }
  python3 - "$gate_wf" "$tmpd/old-$key.yml" <<'PYMUT'
import sys
from pathlib import Path
text = Path(sys.argv[1]).read_text()
old = 'mb="$(git merge-base "origin/$mq_base" "$MQ_HEAD" 2>/dev/null)"'
if old not in text:
    raise SystemExit("mutation anchor not found")
Path(sys.argv[2]).write_text(text.replace(old, 'mb="$MQ_BASE"', 1))
PYMUT
  g_mut="$(gate_fixture "$tmpd/old-$key.yml" "$tmpd/gate-mut-$key" "$code" "$key")" \
    || { echo "FAIL: $wname mutant fixture did not run"; fail=1; }
  grep -qx "$key=true" <<<"$g_mut" \
    && { echo "FAIL: $wname mutation control did not reproduce the single-entry classification: $g_mut"; fail=1; }
done
echo "ok: ci-flow.queue-batch.6 walk classifies the whole HEADGREEN stack too"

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

# ci-flow.queue-audit.4: the attribution fixtures run in always-on checks-fast, not only through
# the design-gated design-pack or a local gate.
cf_block="$(job_block checks-fast "$workflow")"
audit_missing=""
for cmd in 'python3 scripts/ci/tests/test_queue_alarm.py' \
           'python3 scripts/ci/tests/queue-heal.py' \
           'bash scripts/ci/tests/queue_alarm_test.sh' \
           'bash scripts/ci/tests/queue_batch.sh'; do
  grep -qF -- "$cmd" <<<"$cf_block" || audit_missing+="$cmd; "
done
if [ -z "$audit_missing" ]; then
  echo "ok: ci-flow.queue-audit.4 checks-fast always runs the four merge-queue attribution fixtures"
else
  echo "FAIL: checks-fast does not run: $audit_missing"
  fail=1
fi

# ---- #2803: the service-image PR path gate is wired and its regressions are refused -----------
# ---- #2938: the push-main duplicate skip mirrors publish-service-images' guard ---------------
# @verify=ci-flow.service-image-gate.3 classify emits a fail-closed service_image_needed output from the tested predicate
# @verify=ci-flow.service-image-gate.6 the wiring fixture refuses a removed service-image PR clause or classify computation
# @verify=ci-flow.service-image-push.5 removing or inverting the push service_matrix clause (or dropping the PR clause) is refused by name
service_image_gaps() { # <workflow> -> every missing service-image gate assertion, one per line
  local wf="$1" out="" svc svc_if block_file
  grep -qF 'service_image_needed: ${{ steps.classify.outputs.service_image_needed }}' "$wf" \
    || out+="classify has no service_image_needed output; "
  block_file="$(mktemp)"
  if ! classify_script "$wf" "$block_file"; then
    out+="classify step could not be extracted; "
    rm -f "$block_file"
    printf '%s' "$out"
    return 0
  fi
  grep -qF 'echo "service_image_needed=true"' "$block_file" \
    || out+="classify fail-safe block does not default service_image_needed=true; "
  grep -qF 'echo "service_image_needed=$(printf' "$block_file" \
    && grep -qF ' | python3 scripts/ci/classify_paths.py service-image)"' "$block_file" \
    || out+="classify does not compute service_image_needed with classify_paths.py service-image; "
  rm -f "$block_file"
  svc="$(job_block service-image "$wf")"
  svc_if="$(grep -m1 '^    if:' <<<"$svc" || true)"
  grep -qF "github.event_name != 'merge_group'" <<<"$svc_if" \
    || out+="service-image condition lacks the merge_group job skip; "
  grep -qF "needs.classify.outputs.docs_only != 'true'" <<<"$svc_if" \
    || out+="service-image condition lacks the docs_only skip; "
  grep -qF "needs.classify.outputs.service_image_needed == 'true'" <<<"$svc_if" \
    || out+="service-image condition lacks the PR service_image_needed clause; "
  if ! grep -qF "github.event_name != 'push'" <<<"$svc_if" \
    || ! grep -qF "needs.classify.outputs.generated_only == 'true'" <<<"$svc_if" \
    || ! grep -qF "needs.classify.outputs.service_matrix == '{\"include\":[]}'" <<<"$svc_if" \
    || ! grep -qF "needs.classify.outputs.service_matrix == ''" <<<"$svc_if"; then
    out+="service-image condition lacks the push service_matrix clause; "
  fi
  printf '%s' "$out"
}
svc_fail=0
sgaps="$(service_image_gaps "$workflow")"
if [ -n "$sgaps" ]; then
  printf 'FAIL: service-image gate wiring: %s\n' "$sgaps"; svc_fail=1
fi
# Scenario .3: run the tested predicate over the fixture lists (crates/platform selects; apps/server skips).
svc_true="$(printf '%s\n' 'crates/platform/Cargo.toml' | python3 -I scripts/ci/classify_paths.py service-image)"
svc_false="$(printf '%s\n' 'apps/server/src/lib.rs' | python3 -I scripts/ci/classify_paths.py service-image)"
if [ "$svc_true" = "true" ] && [ "$svc_false" = "false" ] && [ -z "$sgaps" ]; then
  echo "ok: ci-flow.service-image-gate.3 classify emits a fail-closed service_image_needed output from the tested predicate"
else
  echo "FAIL: service-image predicate fixture: crates/platform=>'$svc_true' apps/server=>'$svc_false'"
  svc_fail=1
fi
# Mutation control: remove the PR clause -> the assertion must refuse it.
python3 - "$workflow" "$tmpd/no-svc-pr-clause.yml" <<'PYMUT'
import sys
from pathlib import Path
text = Path(sys.argv[1]).read_text()
clause = " && (github.event_name != 'pull_request' || needs.classify.outputs.service_image_needed == 'true')"
if clause not in text:
    raise SystemExit("mutation anchor not found: service-image PR clause")
Path(sys.argv[2]).write_text(text.replace(clause, "", 1))
PYMUT
svc_mut="$(service_image_gaps "$tmpd/no-svc-pr-clause.yml")"
if [ -z "$svc_mut" ] || [[ "$svc_mut" != *"PR service_image_needed clause"* ]]; then
  echo "FAIL: mutation control: removing the service-image PR clause was not refused"; svc_fail=1
fi
# Mutation control: remove the classify_paths.py service-image computation -> refused.
python3 - "$workflow" "$tmpd/no-svc-compute.yml" <<'PYMUT'
import sys
from pathlib import Path
lines = Path(sys.argv[1]).read_text().splitlines(keepends=True)
kept = []
removed = False
for line in lines:
    if 'echo "service_image_needed=$(printf' in line:
        removed = True
        continue
    kept.append(line)
if not removed:
    raise SystemExit("mutation anchor not found: service-image classify computation")
Path(sys.argv[2]).write_text("".join(kept))
PYMUT
svc_mut="$(service_image_gaps "$tmpd/no-svc-compute.yml")"
if [ -z "$svc_mut" ] || [[ "$svc_mut" != *"compute service_image_needed"* ]]; then
  echo "FAIL: mutation control: removing the service-image classify computation was not refused"; svc_fail=1
fi
# #2938 mutation control: remove the push-main service_matrix clause -> refused by name.
python3 - "$workflow" "$tmpd/no-svc-push-clause.yml" <<'PYMUT'
import sys
from pathlib import Path
text = Path(sys.argv[1]).read_text()
clause = " && (github.event_name != 'push' || needs.classify.outputs.generated_only == 'true' || needs.classify.outputs.service_matrix == '{\"include\":[]}' || needs.classify.outputs.service_matrix == '')"
if clause not in text:
    raise SystemExit("mutation anchor not found: service-image push clause")
Path(sys.argv[2]).write_text(text.replace(clause, "", 1))
PYMUT
svc_mut="$(service_image_gaps "$tmpd/no-svc-push-clause.yml")"
if [ -z "$svc_mut" ] || [[ "$svc_mut" != *"push service_matrix clause"* ]]; then
  echo "FAIL: mutation control: removing the service-image push service_matrix clause was not refused"; svc_fail=1
fi
# #2938 mutation control: invert the push empty-matrix clause (== -> !=) -> refused by name.
python3 - "$workflow" "$tmpd/inverted-svc-push-clause.yml" <<'PYMUT'
import sys
from pathlib import Path
text = Path(sys.argv[1]).read_text()
clause = "needs.classify.outputs.service_matrix == '{\"include\":[]}'"
if clause not in text:
    raise SystemExit("mutation anchor not found: service-image push empty-matrix clause")
Path(sys.argv[2]).write_text(
    text.replace(clause, "needs.classify.outputs.service_matrix != '{\"include\":[]}'", 1)
)
PYMUT
svc_mut="$(service_image_gaps "$tmpd/inverted-svc-push-clause.yml")"
if [ -z "$svc_mut" ] || [[ "$svc_mut" != *"push service_matrix clause"* ]]; then
  echo "FAIL: mutation control: inverting the service-image push service_matrix clause was not refused"; svc_fail=1
fi
if [ "$svc_fail" -eq 0 ]; then
  echo "ok: ci-flow.service-image-gate.6 the wiring fixture refuses a removed service-image PR clause or classify computation"
  echo "ok: ci-flow.service-image-push.5 removing or inverting the push service_matrix clause (or dropping the PR clause) is refused by name"
else
  fail=1
fi

# #1354: a PR that can change the served OpenAPI must run the image smoke's --check-lock.
lock_gate_gaps() {
  local wf="$1" out="" classify
  classify="$(job_block classify "$wf")"
  grep -qF 'crates/actions/*' <<<"$classify" || out+="image_needed does not cover crates/actions/*; "
  grep -qF 'crates/api/*' <<<"$classify" || out+="image_needed does not cover crates/api/*; "
  grep -qF 'served-spec.lock.json' <<<"$classify" || out+="image_needed does not cover served-spec.lock.json; "
  grep -qF 'docs/design/data/actions.json' <<<"$classify" || out+="image_needed does not cover actions.json; "
  local img; img="$(job_block image "$wf")"
  grep -qF -- '--print-openapi --check-lock' <<<"$img" || out+="image smoke lacks --print-openapi --check-lock; "
  printf '%s' "$out"
}
lock_gaps="$(lock_gate_gaps "$workflow")"
if [ -z "$lock_gaps" ]; then
  echo "ok: ci-flow.lock-gate.1 a PR touch of the served OpenAPI routes actions/api/actions.json/lock to the image smoke's --check-lock"
else
  echo "FAIL: lock gate wiring: $lock_gaps"; fail=1
fi
python3 - "$workflow" "$tmpd/no-lock-gate.yml" <<'PYMUT'
import sys
from pathlib import Path
text = Path(sys.argv[1]).read_text()
anchor = "Dockerfile|.dockerignore|docker/*|rust-toolchain.toml|Cargo.lock|crates/*/build.rs|crates/api/*|crates/actions/*|docs/design/data/actions.json|served-spec.lock.json) image_needed=true ;;"
if anchor not in text:
    raise SystemExit("mutation anchor not found: lock gate image_needed pattern")
Path(sys.argv[2]).write_text(text.replace(anchor, "Dockerfile|.dockerignore|docker/*|rust-toolchain.toml|Cargo.lock|crates/*/build.rs) image_needed=true ;;", 1))
PYMUT
lock_mut="$(lock_gate_gaps "$tmpd/no-lock-gate.yml")"
if [ -n "$lock_mut" ] && [[ "$lock_mut" == *"crates/actions/*"* ]]; then
  echo "ok: ci-flow.lock-gate.2 removing the OpenAPI path trigger is refused"
else
  echo "FAIL: mutation control: removing the lock-gate path trigger was not refused"; fail=1
fi

[ "$fail" -eq 0 ] || exit 1
echo "ok: CI-HK.2 the required-set contract names the live nine contexts in the workflow and DELIVERY and refuses the old seven"
echo "ci_wiring: OK"
