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
# @verify=CI-LATENCY.1 docs-only merge_group classification and fail-closed full plan
# @verify=CI-LATENCY.6 web/walk gate job owns classify; non-required path filters; required workflows unfiltered
# @verify=CI-LATENCY.7 same-repo PR rust-cache saves are PR-scoped; forks never save; main key distinct
# @verify=CI-LATENCY.8 conveyor-ci-flow skill documents the new CI contract
# @verify=ci-followup.queue-alarm.1 the queue_sweep script, tests and queue-alarm sweep job are present and their absence is refused
# @verify=QATRIG.1.4 the sweep job keeps its ci merge_group guard and queue-alarm conditions on no web/walk workflow_run
# @verify=ci-followup.queue-alarm.4 merge_group runs are guarded from workflow concurrency cancellation, with mutation control
# @verify=alarm-scope.1 the queue-alarm alarm job's write set is exactly its derived minimum and widening/narrowing mutants are refused
# @verify=alarm-scope.2 every load-bearing write scope carries its per-action justification and stripping one is refused
# @verify=ci-followup.classify.1 classify resolves to ubuntu-latest and never arc-medium, with mutation control
# @verify=ci-followup.image-cost.1 the Dockerfile web stage caches dependencies before COPY . ., with mutation control
# @verify=ci-followup.image-cost.2 push-main waits are removed with an ordered latest and image deploy lock, with mutation controls
# @verify=ci-followup.image-cost.3 hosted classify for push and PR emits the same outputs with no estate-pool wait
# @verify=ci-flow.image-needed-apps-server a pull_request touching apps/server selects the image build and served-spec smoke
#
# Before #2032 both controls ran only inside a local gate a session can skip: no workflow
# referenced `check-skills.py` or `test-guards.py`. This fixture asserts the workflow carries both
# commands AND that the same two commands exit 0 in this checkout -- the pair is the point.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
# Minimal-env classify fixtures still need the Rust toolchain homes (cargo metadata for
# affected.py/shard_packages.py); preserve them when the caller has them.
clean_env=(PATH="$PATH" HOME="$HOME")
if [ -n "${RUSTUP_HOME:-}" ]; then clean_env+=("RUSTUP_HOME=$RUSTUP_HOME"); fi
if [ -n "${CARGO_HOME:-}" ]; then clean_env+=("CARGO_HOME=$CARGO_HOME"); fi
if [ -n "${RUSTUP_TOOLCHAIN:-}" ]; then clean_env+=("RUSTUP_TOOLCHAIN=$RUSTUP_TOOLCHAIN"); fi
# #2636: checks-fast runs this script, so the design-pack-publish main-only guard fixture is
# wired into CI through it (ci-public.yml job bodies are owned by #2635).
bash scripts/ci/tests/design_pack_publish_guard.sh || fail=1
bash scripts/ci/tests/preflight_affected_tests.sh || fail=1
# #3261: the static currency check for the preflight reusable-workflow SHA pin.
bash scripts/ci/tests/preflight_pin_currency.sh || fail=1
# conveyor#4289: the scenario-runs/v1 receipt producer fixture (scripts/ci/scenario_runs.py) —
# the runner executes a manifest's @verify scenarios at HEAD and writes the receipt the verifier
# reads; wired through this roll-up because the design-pack DATA list is a design input.
bash scripts/ci/tests/scenario_runs_producer.sh || fail=1
bash scripts/ci/tests/walk_game_touch_grep.sh || fail=1
# #4305: the G1–G9 nine-gate evaluator fixture (close plan B8) — composed checkers over a fixture.
bash scripts/ci/tests/nine_gate_evaluator.sh || fail=1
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
# #3377: a fixture nothing runs is not a gate. ci-public.yml runs the lane-truth fixture beside
# the board contract fixtures, and early-gate runs it on every commit.
grep -q 'bash scripts/ci/tests/lane_truth.sh' .github/workflows/ci-public.yml \
  || { echo "FAIL: ci-public.yml does not run the lane_truth fixtures in a CI step"; fail=1; }
grep -q 'check_fixture lane_truth scripts/ci/tests/lane_truth.sh' scripts/ci/early-gate.sh \
  || { echo "FAIL: early-gate.sh does not run the lane_truth fixtures"; fail=1; }
# The A2 architecture trace matrix and deliverables checker must have a fixed CI step (the
# always-on policy job, so a docs-only change still runs it) and the commit-time fixture route.
grep -q 'bash scripts/ci/tests/architecture_trace_matrix.sh all' .github/workflows/ci-public.yml \
  || { echo "FAIL: ci-public.yml does not run architecture_trace_matrix.sh in a CI step"; fail=1; }
grep -q 'job_fixture architecture_trace scripts/ci/tests/architecture_trace_matrix.sh' scripts/ci/early-gate.sh \
  || { echo "FAIL: early-gate.sh does not run the architecture_trace fixture"; fail=1; }
# The A4 acceptance dossier and governed re-baseline recorder harness must have a fixed CI step
# (the always-on policy job) and the commit-time fixture route.
grep -q 'bash scripts/ci/tests/programme_rebaseline_record.sh all' .github/workflows/ci-public.yml \
  || { echo "FAIL: ci-public.yml does not run programme_rebaseline_record.sh in a CI step"; fail=1; }
grep -q 'job_fixture programme_rebaseline_record scripts/ci/tests/programme_rebaseline_record.sh' scripts/ci/early-gate.sh \
  || { echo "FAIL: early-gate.sh does not run the programme_rebaseline_record fixture"; fail=1; }
# conveyor#4299: the T0 acceptance-manifest fixture (12 behavioural @verify scenarios + scope
# map + the scope_coverage pass on a fixture snapshot); wired through this roll-up because the
# design-pack DATA list is a design input.
bash scripts/ci/tests/t0_manifest_coverage.sh || fail=1
# conveyor#4317: the T0 project-completion harness (scenario-runs receipt at the snapshot pin,
# the four T0 work packages mapped to the 12 scenarios, the lineage drift detector and PB.1-PB.14).
bash scripts/ci/tests/t0_project_completion.sh || fail=1
# conveyor (close plan P1.3 / B2): the five ARCH-* acceptance-manifest backfill — the manifests,
# their offline proof harness and the scope_coverage pass on a fixture snapshot.
bash scripts/ci/tests/arch_manifest_coverage.sh || fail=1
# the five ARCH-* closure packages (declared outputs + closure review + scenario-run receipts).
bash scripts/ci/tests/arch_projects_closure_package.sh || fail=1

# conveyor#4328: the T9 closure batch — the T9/P0/T3/T1/T2 behavioural manifests, their
# proof harnesses, the scenario-run receipts and the rebuilt claims ledger.
bash scripts/ci/tests/t9_closure_batch.sh || fail=1
# conveyor#4332: the svc closure batch fixture (twelve behavioural manifests, the T13/T16
# scenario commands, the scenario-run receipts and the rebuilt claims ledger); wired through
# this roll-up because the design-pack DATA list is a design input.
bash scripts/ci/tests/svc_closure_batch.sh || fail=1
# conveyor (T0 delivery #4339): the BLOG-PROGRAMME and CONTENT acceptance-manifest backfill —
# the manifests, their offline proof harness and the scope_coverage pass on a fixture snapshot.
bash scripts/ci/tests/blog_content_manifest_coverage.sh || fail=1
# the BLOG-PROGRAMME and CONTENT closure packages (declared outputs + closure review + receipts).
bash scripts/ci/tests/blog_content_projects_closure_package.sh || fail=1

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
# #2964: exactly ONE job carries job-level concurrency: `publish-service-images` (the per-row
# publish). `image` must NOT carry one (a shared main lock cancels pending pushes or serialises
# image builds behind an older push); any other job-level block is a regression.
[ "$(grep -cE '^    concurrency:$' .github/workflows/ci-public.yml)" -eq 1 ] \
  || { echo "FAIL: more than one job declares a concurrency block (only publish-service-images may)"; fail=1; }
conc_jobs="$(awk '
  /^  [A-Za-z0-9_-]+:$/ { job=$1; sub(/:$/, "", job) }
  /^    concurrency:$/ { printf "%s%s", sep, job; sep="," }
' .github/workflows/ci-public.yml)"
[ "$conc_jobs" = "publish-service-images" ] \
  || { echo "FAIL: job-level concurrency is carried by [$conc_jobs], want only publish-service-images"; fail=1; }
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
             'bash scripts/ci/tests/affected.sh' \
             'bash scripts/ci/tests/merge_queue_latency.sh all'; do
    grep -qF -- "$cmd" <<<"$early" \
      || out+="checks-early does not run $cmd; "
    grep -qF -- "$cmd" <<<"$fast" \
      && out+="checks-fast still runs $cmd; "
  done
  grep -qF -- '- name: cargo fmt' <<<"$fast" \
    && out+="checks-fast still runs cargo fmt; "
  grep -qF -- 'cargo fmt --all -- --check' <<<"$fast" \
    && out+="checks-fast still runs cargo fmt --all -- --check; "
  grep -qF -- 'needs: [classify, policy, no-private-refs, design-precheck, checks-early, shard-plan, checks-build]' <<<"$shard" \
    || out+="checks-shard needs checks-early; "
  grep -qF -- "(needs.checks-early.result == 'success' || needs.checks-early.result == 'skipped')" <<<"$shard" \
    || out+="checks-shard does not gate on checks-early result; "
  grep -qF -- 'needs: [classify, policy, checks-build, checks-shard, checks-doc, checks-early, shard-plan]' <<<"$merge" \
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
  grep -q 'needs: \[classify, policy, no-private-refs, design-precheck, checks-early, shard-plan, checks-build\]' "$wf" \
    || out+="checks-shard does not need design-precheck, checks-early, shard-plan and checks-build; "
  checks_shard="$(job_block checks-shard "$wf")"
  grep -q 'needs.policy.result' <<<"$checks_shard" || out+="checks-shard does not read policy; "
  grep -q 'needs.design-precheck.result' <<<"$checks_shard" || out+="checks-shard does not read design-precheck; "
  grep -q 'needs.design-pack.result' <<<"$checks_shard" && out+="checks-shard still waits on the full design-pack (#2657); "
  grep -q 'needs.classify.outputs.design_needed' <<<"$(job_block design-precheck "$wf")" \
    || out+="design-precheck carries no design_needed gate; "
  # The queue's shards are expensive (a full package group compile). Gating the queue aggregate
  # on `policy` keeps the same fast-stop the shard has: a DCO/lint refusal in a queued entry
  # must not pay the compile. #2575: the aggregate also needs the four shards it reports on.
  grep -q 'needs: \[classify, policy, checks-build, checks-shard, checks-doc, checks-early, shard-plan\]' <<<"$(job_block checks-merge "$wf")" \
    || out+="checks-merge does not need policy, checks-build, checks-shard, checks-doc, checks-early and shard-plan (a policy- or early-red queue entry pays the whole gate); "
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
  in_job && /^    needs: \[classify, policy, checks-build, checks-shard, checks-doc, checks-early, shard-plan\]$/ {print "    needs: classify"; next}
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
sed 's/needs: \[classify, policy, no-private-refs, design-precheck, checks-early, shard-plan, checks-build\]/needs: [classify, policy, no-private-refs, design-pack]/' \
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
sed 's/needs: \[classify, policy, no-private-refs, design-precheck, checks-early, shard-plan, checks-build\]/needs: [classify, policy, no-private-refs, design-precheck, shard-plan]/' \
  "$workflow" > "$tmpd/shard-no-early.yml"
emut="$(early_gaps "$tmpd/shard-no-early.yml")"
if [ -z "$emut" ] || [[ "$emut" != *"checks-shard needs checks-early"* ]]; then
  echo "FAIL: mutation control (checks-shard early need dropped) was not refused with its assertion named"; fail=1
fi
# Mutation: checks-merge drops its checks-early need -> refused, naming the merge need.
sed 's/needs: \[classify, policy, checks-build, checks-shard, checks-doc, checks-early, shard-plan\]/needs: [classify, policy, checks-build, checks-shard, checks-doc, shard-plan]/' \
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
    env -i "${clean_env[@]}" EVENT_NAME=merge_group MQ_BASE="$C1" MQ_HEAD="$C2" \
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

# ---- CI-LATENCY.1: docs-only merge_group classification and fail-closed full plan ----------
mq_docs_fixture() { # <dir> <case> -> GITHUB_OUTPUT lines
  local dir="$1" case_name="$2"
  mkdir -p "$dir"
  classify_script "$workflow" "$dir/classify.sh" || return 1
  rm -rf "$dir/repo"
  mkdir -p "$dir/repo/scripts/ci"
  cp scripts/ci/classify_paths.py scripts/ci/service-images-affected.py \
     scripts/ci/affected.py scripts/ci/shard_packages.py "$dir/repo/scripts/ci/"
  # Match the outer repository's pinned toolchain so cargo metadata works in the minimal env.
  cp rust-toolchain.toml "$dir/repo/rust-toolchain.toml"
  cat > "$dir/repo/Cargo.toml" <<'TOML'
[workspace]
members = ["crates/foo", "crates/bar", "crates/baz", "crates/qux"]
resolver = "2"
TOML
  for crate in foo bar baz qux; do
    mkdir -p "$dir/repo/crates/$crate/src"
    cat > "$dir/repo/crates/$crate/Cargo.toml" <<TOML
[package]
name = "conveyor-$crate"
version = "0.0.0"
edition = "2021"
TOML
    echo 'pub fn x() {}' > "$dir/repo/crates/$crate/src/lib.rs"
  done
  (
    cd "$dir/repo" || exit 1
    git init -q
    git config user.email t@example.invalid
    git config user.name t
    git add -A && git commit -qm "main"
    M="$(git rev-parse HEAD)"
    C1=""; C2=""
    case "$case_name" in
      docs-stack)
        mkdir -p docs/plans docs/evidence
        echo one > docs/plans/a.md
        git add -A && git commit -qm "docs first entry (#100)"
        C1="$(git rev-parse HEAD)"
        echo '{"ok":true}' > docs/evidence/evidence.json
        git add -A && git commit -qm "docs second entry (#101)"
        C2="$(git rev-parse HEAD)"
        ;;
      code-change)
        echo 'pub fn y() {}' >> crates/foo/src/lib.rs
        git add -A && git commit -qm "code change (#100)"
        C1="$(git rev-parse HEAD)"
        C2="$C1"
        ;;
      unowned-path)
        mkdir -p contract
        echo '{}' > contract/example.json
        git add -A && git commit -qm "unowned path (#100)"
        C1="$(git rev-parse HEAD)"
        C2="$C1"
        ;;
      ci-path)
        mkdir -p .github/workflows
        echo "name: ci" > .github/workflows/ci-public.yml
        git add -A && git commit -qm "ci path (#100)"
        C1="$(git rev-parse HEAD)"
        C2="$C1"
        ;;
      empty-range)
        echo 'pub fn z() {}' >> crates/foo/src/lib.rs
        git add -A && git commit -qm "code (#100)"
        C1="$(git rev-parse HEAD)"
        C2="$C1"
        ;;
    esac
    git update-ref refs/remotes/origin/main "$M"
    : > "$dir/out.txt"
    C1="${C1:-$M}"; C2="${C2:-$M}"
    if [ "$case_name" = "empty-range" ]; then
      env -i "${clean_env[@]}" EVENT_NAME=merge_group MQ_BASE="$C1" MQ_HEAD="$C2" \
        MQ_BASE_REF=refs/heads/no-such-base GITHUB_OUTPUT="$dir/out.txt" \
        bash "$dir/classify.sh"
    else
      env -i "${clean_env[@]}" EVENT_NAME=merge_group MQ_BASE="$C1" MQ_HEAD="$C2" \
        MQ_BASE_REF=refs/heads/main GITHUB_OUTPUT="$dir/out.txt" \
        bash "$dir/classify.sh"
    fi
  ) || return 1
  cat "$dir/out.txt"
}

out_last() { grep "^$2=" <<<"$1" | tail -1 | cut -d= -f2-; }
mq_docs_out="$(mq_docs_fixture "$tmpd/mq-docs" docs-stack)" || { echo "FAIL: docs-only merge_group classify fixture did not run"; fail=1; }
[ "$(out_last "$mq_docs_out" docs_only)" = "true" ] \
  || { echo "FAIL: docs-only merge_group did not set docs_only=true: $mq_docs_out"; fail=1; }
[ "$(out_last "$mq_docs_out" shard_plan)" = "docs-only" ] \
  || { echo "FAIL: docs-only merge_group did not emit shard_plan=docs-only: $mq_docs_out"; fail=1; }
[ "$(out_last "$mq_docs_out" shard_of)" = "8" ] \
  || { echo "FAIL: docs-only merge_group lost shard_of=8: $mq_docs_out"; fail=1; }
[ "$(out_last "$mq_docs_out" shard_plan_matrix)" = '{"include":[{"label":"docs-only"}]}' ] \
  || { echo "FAIL: docs-only merge_group marker matrix is not docs-only: $mq_docs_out"; fail=1; }
for spec in "code-change:full" "unowned-path:full" "ci-path:full" "empty-range:full"; do
  name="${spec%%:*}"; want="${spec#*:}"
  case_out="$(mq_docs_fixture "$tmpd/mq-$name" "$name")" || { echo "FAIL: $name classify fixture did not run"; fail=1; }
  [ "$(out_last "$case_out" docs_only)" = "false" ] \
    || { echo "FAIL: $name was misclassified docs_only: $case_out"; fail=1; }
  if [ "$want" = "full" ]; then
    [ "$(out_last "$case_out" shard_plan)" = "full" ] \
      || { echo "FAIL: $name did not keep the fail-closed full plan: $case_out"; fail=1; }
  else
    [[ "$(out_last "$case_out" shard_plan)" == affected:* ]] \
      || { echo "FAIL: $name did not get an affected plan: $case_out"; fail=1; }
  fi
done
echo "ok: CI-LATENCY.1 docs-only merge_group uses the real queued diff and emits the docs-only marker; code/unowned/CI/unreadable diffs keep the full eight-shard plan"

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
if not starts:
    raise SystemExit(f"expected a step - id: {step_id}, found 0")
bodies = []
for start in starts:
    j = start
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
    bodies.append("\n".join(body) + "\n")
if any(body != bodies[0] for body in bodies[1:]):
    raise SystemExit(f"the {step_id} step copies differ across jobs")
Path(out).write_text(bodies[0])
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
    env -i "${clean_env[@]}" EVENT_NAME=merge_group MQ_BASE="$C1" MQ_HEAD="$C2" \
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
Path(sys.argv[2]).write_text(text.replace(old, 'mb="$MQ_BASE"'))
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
  grep -qF 'apps/server/*' <<<"$classify" || out+="image_needed does not cover apps/server/*; "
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
anchor = "Dockerfile|.dockerignore|docker/*|rust-toolchain.toml|Cargo.lock|crates/*/build.rs|crates/api/*|crates/actions/*|apps/server/*|docs/design/data/actions.json|served-spec.lock.json) image_needed=true ;;"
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
# ---- #2964 P2/P3/P4: queue sweep gone, merge_group concurrency guard, hosted classify, Dockerfile cache, push-main waits ----
if python3 - "$workflow" "$tmpd" <<'PY2964'
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

workflow_path = Path(sys.argv[1])
tmp_root = Path(sys.argv[2])
failures = []


def report(tag: str, gaps: list[str], ok_msg: str) -> None:
    if gaps:
        print(f"FAIL: {tag}: " + "; ".join(gaps))
        failures.append(tag)
    else:
        print(f"ok: {tag} {ok_msg}")


# ── small GitHub-expression evaluator (the subset the concurrency expressions use) ──────────
TOKEN_RE = re.compile(
    r"\s*(?:(&&|\|\||==|!=|[()!])|'([^']*)'|([A-Za-z_][A-Za-z0-9_.\-]*)|([0-9]+))"
)


def tokens(expr: str):
    pos = 0
    out = []
    while pos < len(expr):
        m = TOKEN_RE.match(expr, pos)
        if not m:
            raise ValueError(f"unknown token at {pos}: {expr[pos:pos + 20]!r}")
        op, string, ident, num = m.groups()
        if op is not None:
            out.append(("op", op))
        elif string is not None:
            out.append(("str", string))
        elif ident is not None:
            out.append(("id", ident))
        else:
            out.append(("num", int(num)))
        pos = m.end()
    return out


def truthy(value) -> bool:
    if value is None or value is False:
        return False
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        return value != 0
    if isinstance(value, str):
        return value != ""
    return bool(value)


def eval_expr(expr: str, ctx: dict):
    stream = tokens(expr)
    i = 0

    def peek():
        return stream[i] if i < len(stream) else None

    def take():
        nonlocal i
        tok = stream[i]
        i += 1
        return tok

    def primary():
        tok = peek()
        if tok is None:
            raise ValueError("expression ended early")
        kind, val = tok
        if kind == "op" and val == "(":
            take()
            res = parse_or()
            if take() != ("op", ")"):
                raise ValueError("unbalanced parentheses")
            return res
        if kind == "op" and val == "!":
            take()
            return not truthy(primary())
        if kind == "str":
            take()
            return val
        if kind == "num":
            take()
            return val
        if kind == "id":
            take()
            if val == "true":
                return True
            if val == "false":
                return False
            if val not in ctx:
                raise ValueError(f"unknown identifier {val!r}")
            return ctx[val]
        raise ValueError(f"unexpected token {tok!r}")

    def parse_cmp():
        left = primary()
        while peek() in (("op", "=="), ("op", "!=")):
            op = take()[1]
            right = primary()
            left = (left == right) if op == "==" else (left != right)
        return left

    def parse_and():
        left = parse_cmp()
        while peek() == ("op", "&&"):
            take()
            right = parse_cmp()
            left = right if truthy(left) else left
        return left

    def parse_or():
        left = parse_and()
        while peek() == ("op", "||"):
            take()
            right = parse_and()
            left = left if truthy(left) else right
        return left

    result = parse_or()
    if i != len(stream):
        raise ValueError(f"trailing tokens: {stream[i:]}")
    return result


def interpolate(template: str, ctx: dict) -> str:
    def repl(m):
        return str(eval_expr(m.group(1), ctx))
    return re.sub(r"\$\{\{\s*(.*?)\s*\}\}", repl, template)


def scalar(block_lines: list[str], key: str) -> str | None:
    pat = re.compile(rf"^\s*{re.escape(key)}:\s*(.*?)\s*$")
    for line in block_lines:
        m = pat.match(line)
        if m:
            return m.group(1)
    return None


def top_block(text: str, key: str) -> list[str]:
    lines = text.splitlines()
    start = next((i for i, l in enumerate(lines) if l.rstrip() == f"{key}:"), None)
    if start is None:
        return []
    end = next(
        (i for i in range(start + 1, len(lines)) if lines[i] and not lines[i][0].isspace()),
        len(lines),
    )
    return lines[start:end]


def job_block(text: str, job: str) -> list[str]:
    lines = text.splitlines()
    starts = [i for i, l in enumerate(lines) if l.rstrip() == f"  {job}:"]
    if len(starts) != 1:
        raise ValueError(f"expected one job {job!r}, found {len(starts)}")
    start = starts[0]
    end = next(
        (
            i
            for i in range(start + 1, len(lines))
            if re.match(r"^  [A-Za-z0-9_-]+:\s*$", lines[i])
        ),
        len(lines),
    )
    return lines[start:end]


def eval_toggle(
    value: str | None, event: str, ref: str, run_id: int, action: str = "synchronize"
) -> bool | None:
    if value is None:
        return None
    if value.startswith("${{") and value.endswith("}}"):
        inner = value[3:-2].strip()
        ctx = {
            "github.event_name": event,
            "github.ref": ref,
            "github.run_id": run_id,
            "github.run_number": 7,
            "github.sha": "a" * 40,
            "github.event.action": action,
            "github.event.pull_request.head.repo.full_name": "nonagenticai/conveyor",
        }
        return truthy(eval_expr(inner, ctx))
    return {"true": True, "false": False}.get(value)


# ── ci-followup.queue-alarm.1: restored sweep files/job present; absence refused ────────────
SWEEP_PATHS = (
    "scripts/ci/queue_sweep.py",
    "scripts/ci/tests/test_queue_sweep.py",
    "scripts/ci/tests/queue_sweep.sh",
)
alarm_path = Path(".github/workflows/queue-alarm.yml")


def _alarm_job(active: str, name: str) -> str:
    lines = active.splitlines()
    start = next((i for i, line in enumerate(lines) if line == f"  {name}:"), None)
    if start is None:
        return ""
    end = len(lines)
    for j in range(start + 1, len(lines)):
        line = lines[j]
        if line.startswith("  ") and not line.startswith("    ") and line.rstrip().endswith(":"):
            end = j
            break
    return "\n".join(lines[start:end])


def sweep_gaps(exists, alarm_text: str, workflow_texts: list[tuple[str, str]]) -> list[str]:
    gaps = [f"{p} is absent" for p in SWEEP_PATHS if not exists(p)]
    active = "\n".join(
        l for l in alarm_text.splitlines() if not l.lstrip().startswith("#")
    )
    sweep = _alarm_job(active, "sweep")
    if not sweep:
        gaps.append("queue-alarm.yml has no sweep job")
    else:
        for token in (
            "runs-on: arc-small",
            "github.event_name == 'workflow_run'",
            "github.event.workflow_run.event == 'merge_group'",
            "github.event.workflow_run.name == 'ci'",
            "group: queue-sweep",
            "cancel-in-progress: false",
            "actions: write",
            "contents: read",
            "pull-requests: read",
            "TRIGGER_RUN_ID: ${{ github.event.workflow_run.id }}",
            "scripts/ci/queue_sweep.py --repo \"$GITHUB_REPOSITORY\"",
            "--run-id \"$TRIGGER_RUN_ID\" --apply",
            "persist-credentials: false",
        ):
            if token not in sweep:
                gaps.append(f"sweep job missing {token!r}")
        if "contents: write" in sweep or "issues: write" in sweep or "pull-requests: write" in sweep:
            gaps.append("sweep job carries a write permission beyond actions: write")
        if "queue-sweep-${{" in sweep:
            gaps.append("sweep job concurrency is keyed per triggering run; use one global queue-sweep group")
    if not re.search(r'workflows:\s*\["ci"\]', active):
        gaps.append('workflow_run.workflows is not [\"ci\"] (#3646: web/walk completions are never actionable)')
    if not re.search(r"types:\s*\[completed\]", active):
        gaps.append("workflow_run.types is not [completed] (#3646: requested/in_progress fan-out)")
    if re.search(r"workflow_run\.name == '(?:web|walk)'", active):
        gaps.append("queue-alarm.yml still conditions on a web/walk workflow_run")
    if re.search(r"^  (push|merge_group):", active, re.M):
        gaps.append("queue-alarm.yml carries a direct push/merge_group trigger")
    for name, text in workflow_texts:
        if name == "queue-alarm.yml":
            continue
        act = "\n".join(l for l in text.splitlines() if not l.lstrip().startswith("#"))
        if "queue_sweep" in act or "queue-sweep" in act:
            gaps.append(f"{name} unexpectedly references queue_sweep")
    if "queue_sweep" not in active:
        gaps.append("queue-alarm.yml does not reference queue_sweep.py")
    return gaps


wf_text = workflow_path.read_text(encoding="utf-8")
alarm_text = alarm_path.read_text(encoding="utf-8")
all_workflows = [
    (p.name, p.read_text(encoding="utf-8"))
    for p in sorted(Path(".github/workflows").glob("*.yml"))
]
q1 = sweep_gaps(lambda p: Path(p).exists(), alarm_text, all_workflows)
report(
    "ci-followup.queue-alarm.1",
    q1,
    "queue_sweep.py, its tests and the queue-alarm sweep job are present with the merge_group-only guard; absence is refused",
)


def _alarm_without_sweep(text: str) -> str:
    marker = "\n  sweep:"
    return text.split(marker, 1)[0] + "\n" if marker in text else text


def _alarm_without_merge_guard(text: str) -> str:
    marker = "\n  sweep:"
    if marker not in text:
        return text
    head, tail = text.split(marker, 1)
    tail = tail.replace(
        "github.event.workflow_run.event == 'merge_group'",
        "github.event.workflow_run.event == 'push'",
        1,
    )
    return head + marker + tail


for mutant_name, mutant_gaps in (
    ("queue_sweep.py absent", sweep_gaps(lambda p: Path(p).exists() and p != SWEEP_PATHS[0], alarm_text, all_workflows)),
    ("test_queue_sweep.py absent", sweep_gaps(lambda p: Path(p).exists() and p != SWEEP_PATHS[1], alarm_text, all_workflows)),
    ("queue_sweep.sh absent", sweep_gaps(lambda p: Path(p).exists() and p != SWEEP_PATHS[2], alarm_text, all_workflows)),
    ("sweep job absent", sweep_gaps(lambda p: Path(p).exists(), _alarm_without_sweep(alarm_text), all_workflows)),
    ("sweep without merge_group guard", sweep_gaps(lambda p: Path(p).exists(), _alarm_without_merge_guard(alarm_text), all_workflows)),
    ("stray workflow references queue_sweep", sweep_gaps(lambda p: Path(p).exists(), alarm_text, all_workflows + [("mutant.yml", "run: python3 scripts/ci/queue_sweep.py --apply\n")])),
):
    if not mutant_gaps:
        print(f"FAIL: ci-followup.queue-alarm.1 mutation control did not refuse {mutant_name}")
        failures.append("ci-followup.queue-alarm.1")

# #3646: the sweep job keeps its ci merge_group guard now that the trigger is ci-completed only.
_alarm_active = "\n".join(
    l for l in alarm_text.splitlines() if not l.lstrip().startswith("#")
)
_sweep_job = _alarm_job(_alarm_active, "sweep")
q14 = []
if "github.event.workflow_run.name == 'ci'" not in (_sweep_job or ""):
    q14.append("sweep job lost its ci workflow guard")
if "github.event.workflow_run.event == 'merge_group'" not in (_sweep_job or ""):
    q14.append("sweep job lost its merge_group event guard")
if "workflow_run.name == 'web'" in _alarm_active or "workflow_run.name == 'walk'" in _alarm_active:
    q14.append("queue-alarm.yml still conditions on web/walk workflow_run")
report(
    "QATRIG.1.4",
    q14,
    "the sweep job keeps its ci merge_group guard and queue-alarm no longer conditions on web/walk",
)

# ── concurrency helpers ─────────────────────────────────────────────────────────────────────
def workflow_concurrency_gaps(text: str, wfname: str) -> list[str]:
    gaps = []
    block = top_block(text, "concurrency")
    if not block:
        return [f"{wfname}: no workflow-level concurrency block"]
    group_tmpl = scalar(block, "group")
    cancel_tmpl = scalar(block, "cancel-in-progress")
    if not group_tmpl or not cancel_tmpl:
        return [f"{wfname}: workflow concurrency lacks group or cancel-in-progress"]

    def group(event, ref, run_id, action="synchronize"):
        ctx = {
            "github.event_name": event,
            "github.ref": ref,
            "github.run_id": run_id,
            "github.event.action": action,
            "github.event.pull_request.head.repo.full_name": "nonagenticai/conveyor",
        }
        return interpolate(group_tmpl, ctx)

    pr_ref = "refs/heads/feature"
    pr_g1, pr_g2 = group("pull_request", pr_ref, 1), group("pull_request", pr_ref, 2)
    pr_cancel = eval_toggle(cancel_tmpl, "pull_request", pr_ref, 1)
    if pr_g1 != pr_g2 or pr_cancel is not True:
        gaps.append(
            f"{wfname}: pull_request supersession lost (groups {pr_g1!r}/{pr_g2!r}, cancel={pr_cancel})"
        )
    # #3561: a pull_request `edited` run (body edit) has its own per-run group and never
    # cancels the in-flight code suite, nor shares the code suite's group.
    if wfname == "ci-public.yml":
        ed_g1 = group("pull_request", pr_ref, 1, "edited")
        ed_g2 = group("pull_request", pr_ref, 2, "edited")
        ed_cancel = eval_toggle(cancel_tmpl, "pull_request", pr_ref, 1, "edited")
        if ed_g1 == ed_g2:
            gaps.append(
                f"{wfname}: pull_request body-edit runs share one concurrency group ({ed_g1!r}) and would replace each other"
            )
        if ed_g1 == pr_g1:
            gaps.append(
                f"{wfname}: a pull_request body edit shares the code suite's concurrency group ({ed_g1!r})"
            )
        if ed_cancel is not False:
            gaps.append(
                f"{wfname}: a pull_request body edit can cancel the in-flight suite (cancel={ed_cancel})"
            )
    mg_ref = "gh-readonly-queue/main/pr-1-aaaa"
    mg_g1, mg_g2 = group("merge_group", mg_ref, 11), group("merge_group", mg_ref, 12)
    mg_cancel = eval_toggle(cancel_tmpl, "merge_group", mg_ref, 11)
    if mg_cancel is not False:
        gaps.append(
            f"{wfname}: non-PR cancellation — merge_group runs would be cancelled by concurrency (cancel={mg_cancel})"
        )
    if wfname == "ci-public.yml" and mg_g1 == mg_g2:
        gaps.append(
            f"{wfname}: merge_group runs share one concurrency group ({mg_g1!r}) and would replace each other"
        )
    push_g1, push_g2 = group("push", "refs/heads/main", 21), group("push", "refs/heads/main", 22)
    push_cancel = eval_toggle(cancel_tmpl, "push", "refs/heads/main", 21)
    if push_cancel is not False:
        gaps.append(
            f"{wfname}: non-PR cancellation — push-main runs would be cancelled by concurrency (cancel={push_cancel})"
        )
    if wfname == "ci-public.yml" and push_g1 == push_g2:
        gaps.append(
            f"{wfname}: workflow concurrency group serialises push-main runs behind an older run ({push_g1!r})"
        )
    return gaps


# ── ci-followup.queue-alarm.4: merge_group guarded from concurrency cancellation ────────────
q4 = workflow_concurrency_gaps(wf_text, "ci-public.yml")
for name in ("web.yml", "walk.yml"):
    q4 += workflow_concurrency_gaps(Path(".github/workflows", name).read_text(encoding="utf-8"), name)
report(
    "ci-followup.queue-alarm.4",
    q4,
    "merge_group runs are not cancelled by workflow concurrency while pull_request supersession and push-main no-cancel remain",
)
# Mutation controls: restoring the ref-based cancel (would cancel merge_group) and dropping the
# web/walk merge_group guard must be refused by name.
old_ci = wf_text.replace(
    "  cancel-in-progress: ${{ github.event_name == 'pull_request' && github.event.action != 'edited' }}",
    "  cancel-in-progress: ${{ github.ref != 'refs/heads/main' }}",
    1,
)
if old_ci == wf_text:
    print("FAIL: ci-followup.queue-alarm.4 mutation anchor missing (ci-public cancel-in-progress)")
    failures.append("ci-followup.queue-alarm.4")
else:
    mgaps = workflow_concurrency_gaps(old_ci, "ci-public.yml")
    if not mgaps or "merge_group" not in " ".join(mgaps):
        print("FAIL: ci-followup.queue-alarm.4 mutation control did not refuse restored ref-based cancel naming merge_group")
        failures.append("ci-followup.queue-alarm.4")
for name in ("web.yml", "walk.yml"):
    text = Path(".github/workflows", name).read_text(encoding="utf-8")
    mutant = text.replace(" && github.event_name != 'merge_group'", "", 1)
    if mutant == text:
        print(f"FAIL: ci-followup.queue-alarm.4 mutation anchor missing ({name})")
        failures.append("ci-followup.queue-alarm.4")
        continue
    mgaps = workflow_concurrency_gaps(mutant, name)
    if not mgaps or "merge_group" not in " ".join(mgaps):
        print(f"FAIL: ci-followup.queue-alarm.4 mutation control did not refuse {name} without merge_group guard")
        failures.append("ci-followup.queue-alarm.4")

# ── alarm-scope.1/.2: the queue-alarm write token is its derived minimum, pinned (#3260) ─────
# The #3260 review derived the minimum per action from the job's write surface: the repo token
# writes PR/issue comments, PR labels, repository labels, one run rerun and the merge-queue
# enqueue; it never pushes (the heal and the served-spec-lock publish run as the ci-bot App
# token). Widening (a fifth scope, a workflow-level write) or narrowing (a demoted load-bearing
# scope, a stripped justification) is refused here until the review re-runs.
ALARM_SCOPE_MINIMUM = (
    ("contents", "write"),
    ("actions", "write"),
    ("pull-requests", "write"),
    ("issues", "write"),
)
ALARM_SCOPE_KEYWORDS = {
    "contents": "enqueue",
    "actions": "rerun",
    "pull-requests": "gh pr comment",
    "issues": "gh issue comment",
}
ALARM_SCOPE_LINE = re.compile(r"^      ([a-z][a-z-]*): (read|write)\s*(?:#.*)?$")


def alarm_permission_lines(text: str) -> tuple[list[str], str | None]:
    """The alarm job's job-level permissions block lines (comments kept), plus a read error."""
    try:
        block = job_block(text, "alarm")
    except ValueError as exc:
        return [], f"the alarm job block could not be read: {exc}"
    out: list[str] = []
    seen = False
    for line in block:
        if line.rstrip() == "    permissions:":
            seen = True
            continue
        if not seen:
            continue
        if line.strip() and not line.startswith("      "):
            break
        out.append(line)
    return out, None


def alarm_scope_gaps(text: str) -> list[str]:
    """alarm-scope.1: the job block equals the derived minimum; the workflow level stays read-only."""
    gaps: list[str] = []
    perms, read_error = alarm_permission_lines(text)
    if read_error:
        return [read_error]
    if not perms:
        gaps.append("the alarm job carries no job-level permissions block")
    found: dict[str, str] = {}
    for line in perms:
        m = ALARM_SCOPE_LINE.match(line.rstrip("\n"))
        if m:
            if m.group(1) in found:
                gaps.append(f"duplicate scope {m.group(1)!r} in the alarm job permissions block")
            found[m.group(1)] = m.group(2)
    for scope, level in ALARM_SCOPE_MINIMUM:
        have = found.get(scope)
        if have is None:
            gaps.append(f"the alarm job permissions block is missing `{scope}: {level}` (load-bearing)")
        elif have != level:
            gaps.append(
                f"`{scope}: {have}` in the alarm job permissions block; the derived minimum "
                f"needs `{scope}: {level}`"
            )
    for scope, level in sorted(found.items()):
        if (scope, level) not in ALARM_SCOPE_MINIMUM:
            gaps.append(
                f"unexpected `{scope}: {level}` in the alarm job permissions block — the "
                "derived minimum names exactly "
                + ", ".join(f"`{s}: {l}`" for s, l in ALARM_SCOPE_MINIMUM)
            )
    for line in top_block(text, "permissions"):
        m = re.match(r"^  ([a-z][a-z-]*): (\w+)\s*$", line)
        if m and m.group(2) == "write":
            gaps.append(
                f"workflow-level `{m.group(1)}: write` — writes belong to the job that needs "
                "them (the zizmor excessive-permissions convention this repo follows)"
            )
    return gaps


def alarm_scope_comment_gaps(text: str) -> list[str]:
    """alarm-scope.2: every load-bearing write scope carries its per-action justification."""
    gaps: list[str] = []
    perms, read_error = alarm_permission_lines(text)
    if read_error:
        return [read_error]
    for i, line in enumerate(perms):
        m = ALARM_SCOPE_LINE.match(line.rstrip("\n"))
        if not m:
            continue
        keyword = ALARM_SCOPE_KEYWORDS.get(m.group(1))
        if keyword is None:
            continue
        trail = line.split("#", 1)[1] if "#" in line else ""
        above: list[str] = []
        j = i - 1
        while j >= 0 and perms[j].lstrip().startswith("#"):
            above.append(perms[j])
            j -= 1
        hay = (trail + "\n" + "\n".join(above)).lower()
        if keyword.lower() not in hay:
            gaps.append(
                f"`{m.group(1)}: {m.group(2)}` carries no justification comment naming "
                f"{keyword!r}"
            )
    return gaps


def alarm_scope_mutate(text: str, op: str, scope: str = "") -> str:
    """One mutant of the delivered workflow, built line by line (the anchor stays exact)."""
    out: list[str] = []
    for line in text.splitlines(keepends=True):
        bare = line.rstrip("\n")
        m = ALARM_SCOPE_LINE.match(bare)
        if op == "demote" and m and m.group(1) == scope:
            out.append(re.sub(r": (?:read|write)", ": read", bare) + "\n")
            continue
        if op == "drop" and m and m.group(1) == scope:
            continue
        if op == "extra" and m and m.group(1) == "issues":
            out.append(line)
            out.append("      checks: write\n")
            continue
        if op == "wf-write" and bare == "  contents: read":
            out.append(line)
            out.append("  pull-requests: write\n")
            continue
        if op == "strip-comments" and m and m.group(1) == scope:
            while out and out[-1].lstrip().startswith("#"):
                out.pop()
        out.append(line)
    return "".join(out)


report(
    "alarm-scope.1",
    alarm_scope_gaps(alarm_text),
    "the queue-alarm alarm job's write set is exactly the derived minimum (#3260) and the "
    "workflow level stays read-only; widening and narrowing mutants are refused by name",
)
report(
    "alarm-scope.2",
    alarm_scope_comment_gaps(alarm_text),
    "every load-bearing write scope carries its per-action justification comment; stripping a "
    "justification is refused by name",
)
for mutant_name, mutant_op, mutant_scope, needle in (
    ("a fifth write scope appears", "extra", "", "unexpected `checks: write`"),
    ("contents is demoted to read", "demote", "contents", "contents"),
    ("actions is dropped", "drop", "actions", "actions"),
    ("pull-requests is demoted to read", "demote", "pull-requests", "pull-requests"),
    ("issues is demoted to read", "demote", "issues", "issues"),
    ("a write appears at the workflow level", "wf-write", "", "workflow-level"),
):
    mutant_gaps = alarm_scope_gaps(alarm_scope_mutate(alarm_text, mutant_op, mutant_scope))
    if not mutant_gaps or not any(needle in g for g in mutant_gaps):
        print(f"FAIL: alarm-scope.1 mutation control did not refuse {mutant_name}")
        failures.append("alarm-scope.1")
for mutant_name, mutant_scope, needle in (
    ("the contents justification is stripped", "contents", "enqueue"),
    ("the actions justification is stripped", "actions", "rerun"),
    ("the pull-requests justification is stripped", "pull-requests", "gh pr comment"),
    ("the issues justification is stripped", "issues", "gh issue comment"),
):
    mutant_gaps = alarm_scope_comment_gaps(
        alarm_scope_mutate(alarm_text, "strip-comments", mutant_scope)
    )
    if not mutant_gaps or not any(needle in g for g in mutant_gaps):
        print(f"FAIL: alarm-scope.2 mutation control did not refuse {mutant_name}")
        failures.append("alarm-scope.2")

# ── ci-followup.classify.1: classify resolves to ubuntu-latest, never arc-medium ────────────
def classify_runner_gaps(text: str) -> list[str]:
    gaps = []
    try:
        block = job_block(text, "classify")
    except ValueError as exc:
        return [str(exc)]
    active = "\n".join(l for l in block if not l.lstrip().startswith("#"))
    m = re.search(r"^\s*runs-on:\s*(.+?)\s*$", active, re.M)
    runs = m.group(1) if m else None
    if runs != "ubuntu-latest":
        gaps.append(
            f"classify runs-on is {runs!r}, want plain ubuntu-latest (never arc-medium / estate pool)"
        )
    if "arc-medium" in active:
        gaps.append("classify still names arc-medium in active lines")
    tm = re.search(r"^\s*timeout-minutes:\s*(\d+)\s*$", active, re.M)
    if not tm or int(tm.group(1)) < 10:
        gaps.append("classify timeout-minutes below the 10-minute headroom")
    return gaps


c1 = classify_runner_gaps(wf_text)
report(
    "ci-followup.classify.1",
    c1,
    "classify resolves to ubuntu-latest for every event and never arc-medium",
)
mut_runs_on = wf_text.replace(
    "    runs-on: ubuntu-latest\n    timeout-minutes: 10",
    "    runs-on: ${{ (github.event_name == 'push' || (github.event_name == 'pull_request' && github.event.pull_request.head.repo.full_name == github.repository)) && 'arc-medium' || 'ubuntu-latest' }}\n    timeout-minutes: 10",
    1,
)
if mut_runs_on == wf_text:
    print("FAIL: ci-followup.classify.1 mutation anchor missing (classify runs-on)")
    failures.append("ci-followup.classify.1")
else:
    mgaps = classify_runner_gaps(mut_runs_on)
    if not mgaps or "arc-medium" not in " ".join(mgaps):
        print("FAIL: ci-followup.classify.1 mutation control reverting to arc-medium was not refused by name")
        failures.append("ci-followup.classify.1")

# ── ci-followup.image-cost.3: hosted classify for push/PR emits the same outputs ────────────
def classify_output_keys(text: str) -> set[str]:
    block = job_block(text, "classify")
    keys = set()
    in_outputs = False
    for line in block:
        if re.match(r"^    outputs:\s*$", line):
            in_outputs = True
            continue
        if in_outputs:
            if re.match(r"^    [A-Za-z0-9_-]+:", line):
                break
            m = re.match(r"^      ([A-Za-z0-9_]+):", line)
            if m:
                keys.add(m.group(1))
    return keys


EXPECTED_CLASSIFY_OUTPUTS = {
    "merge_proven", "docs_only", "generated_only", "image_needed",
    "service_image_needed", "design_needed", "surfaces_needed", "lean_needed", "game_touch",
    "service_matrix", "shard_plan", "shard_of", "shard_matrix",
    "shard_plan_matrix",
}


def extract_step_script(text: str, step_id: str) -> str:
    lines = text.splitlines()
    starts = [i for i, l in enumerate(lines) if l.strip() == f"- id: {step_id}"]
    if len(starts) != 1:
        raise ValueError(f"expected one step - id: {step_id}, found {len(starts)}")
    j = starts[0]
    while j < len(lines) and lines[j].strip() != "run: |":
        j += 1
    if j >= len(lines):
        raise ValueError(f"step {step_id} has no run: | block")
    indent = len(lines[j]) - len(lines[j].lstrip())
    out = []
    k = j + 1
    while k < len(lines) and (lines[k].strip() == "" or len(lines[k]) - len(lines[k].lstrip()) > indent):
        out.append(lines[k][indent + 2:] if lines[k].strip() else "")
        k += 1
    return "\n".join(out) + "\n"


def run_classify_fixture(
    wftext: str, event: str, name: str, changed_path: str = "crates/domain/src/lib.rs"
) -> tuple[int, dict[str, str], str]:
    work = tmp_root / f"classify-outputs-{name}"
    if work.exists():
        shutil.rmtree(work)
    scripts_dir = work / "scripts" / "ci"
    scripts_dir.mkdir(parents=True)
    for script in ("classify_paths.py", "service-images-affected.py", "affected.py", "shard_packages.py"):
        shutil.copy2(Path("scripts/ci") / script, scripts_dir / script)
    (work / "classify.sh").write_text(extract_step_script(wftext, "classify"), encoding="utf-8")
    env = {
        "PATH": os.environ.get("PATH", ""),
        "HOME": os.environ.get("HOME", ""),
        "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
        "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid",
    }
    subprocess.run(["git", "init", "-q"], cwd=work, env=env, check=True)
    (work / "readme.txt").write_text("main\n", encoding="utf-8")
    subprocess.run(["git", "add", "-A"], cwd=work, env=env, check=True)
    subprocess.run(["git", "commit", "-qm", "main"], cwd=work, env=env, check=True)
    base = subprocess.run(["git", "rev-parse", "HEAD"], cwd=work, env=env,
                          capture_output=True, text=True, check=True).stdout.strip()
    changed = work / changed_path
    changed.parent.mkdir(parents=True, exist_ok=True)
    changed.write_text("pub fn x() {}\n", encoding="utf-8")
    subprocess.run(["git", "add", "-A"], cwd=work, env=env, check=True)
    subprocess.run(["git", "commit", "-qm", "change"], cwd=work, env=env, check=True)
    head = subprocess.run(["git", "rev-parse", "HEAD"], cwd=work, env=env,
                          capture_output=True, text=True, check=True).stdout.strip()
    outfile = work / "github-output.txt"
    outfile.write_text("", encoding="utf-8")
    run_env = {
        **env,
        "EVENT_NAME": event,
        "PR_BASE": base, "PR_HEAD": head,
        "PUSH_BEFORE": base, "PUSH_HEAD": head,
        "MQ_BASE": base, "MQ_HEAD": head, "MQ_BASE_REF": "refs/heads/main",
        "GITHUB_OUTPUT": str(outfile),
    }
    cp = subprocess.run(["bash", "classify.sh"], cwd=work, env=run_env,
                        capture_output=True, text=True, check=False)
    values = {}
    for line in outfile.read_text(encoding="utf-8").splitlines():
        if "=" in line:
            k, v = line.split("=", 1)
            values[k] = v
    return cp.returncode, values, cp.stdout + cp.stderr


c3_gaps = []
c3_gaps += classify_runner_gaps(wf_text)
active_classify = "\n".join(
    l for l in job_block(wf_text, "classify") if not l.lstrip().startswith("#")
)
if "arc-medium" in active_classify:
    c3_gaps.append("classify job still names arc-medium (estate-pool wait remains)")
keys = classify_output_keys(wf_text)
if keys != EXPECTED_CLASSIFY_OUTPUTS:
    c3_gaps.append(f"classify outputs changed: missing={sorted(EXPECTED_CLASSIFY_OUTPUTS - keys)} extra={sorted(keys - EXPECTED_CLASSIFY_OUTPUTS)}")
for event in ("push", "pull_request"):
    rc, values, out = run_classify_fixture(wf_text, event, event)
    if rc != 0:
        c3_gaps.append(f"classify fixture for {event} exited {rc}: {out[:200]}")
    elif set(values) != EXPECTED_CLASSIFY_OUTPUTS - {"merge_proven"}:
        c3_gaps.append(
            f"classify fixture for {event} emitted wrong keys: missing={sorted((EXPECTED_CLASSIFY_OUTPUTS - {'merge_proven'}) - set(values))}"
        )
    for required in ("docs_only", "generated_only", "shard_plan", "shard_of", "shard_matrix"):
        if required not in values:
            c3_gaps.append(f"classify fixture for {event} lost output {required}")
report(
    "ci-followup.image-cost.3",
    c3_gaps,
    "classify runs GitHub-hosted for push and PR with the same outputs and no estate-pool wait",
)
mut_c3 = wf_text.replace(
    "    runs-on: ubuntu-latest\n    timeout-minutes: 10",
    "    runs-on: ${{ (github.event_name == 'push' || (github.event_name == 'pull_request' && github.event.pull_request.head.repo.full_name == github.repository)) && 'arc-medium' || 'ubuntu-latest' }}\n    timeout-minutes: 10",
    1,
)
if mut_c3 == wf_text:
    print("FAIL: ci-followup.image-cost.3 mutation anchor missing")
    failures.append("ci-followup.image-cost.3")
else:
    mgaps = classify_runner_gaps(mut_c3)
    if not mgaps or "arc-medium" not in " ".join(mgaps):
        print("FAIL: ci-followup.image-cost.3 mutation control reverting to arc-medium was not refused by name")
        failures.append("ci-followup.image-cost.3")

# ── ci-flow.image-needed-apps-server: a PR touching apps/server selects the image job ───────
image_needed_gaps = []
rc, values, out = run_classify_fixture(
    wf_text, "pull_request", "pr-apps-server", changed_path="apps/server/src/lib.rs"
)
if rc != 0:
    image_needed_gaps.append(f"apps/server classify fixture exited {rc}: {out[:200]}")
elif values.get("image_needed") != "true":
    image_needed_gaps.append(
        f"a PR changing apps/server/src/lib.rs set image_needed={values.get('image_needed')!r}, want 'true'"
    )
rc, values, out = run_classify_fixture(
    wf_text, "pull_request", "pr-unrelated", changed_path="crates/domain/src/lib.rs"
)
if rc != 0:
    image_needed_gaps.append(f"unrelated classify fixture exited {rc}: {out[:200]}")
elif values.get("image_needed") != "false":
    image_needed_gaps.append(
        f"a PR changing only crates/domain/src/lib.rs set image_needed={values.get('image_needed')!r}, want 'false'"
    )
mut_anchor = "crates/actions/*|apps/server/*|docs/design/data/actions.json"
if mut_anchor not in wf_text:
    image_needed_gaps.append(
        "mutation anchor missing: image_needed pattern lacks crates/actions/*|apps/server/*|docs/design/data/actions.json"
    )
else:
    mutant = wf_text.replace(mut_anchor, "crates/actions/*|docs/design/data/actions.json", 1)
    rc, values, out = run_classify_fixture(
        mutant, "pull_request", "pr-apps-server-mutant", changed_path="apps/server/src/lib.rs"
    )
    if rc != 0:
        image_needed_gaps.append(f"apps/server mutation fixture exited {rc}: {out[:200]}")
    elif values.get("image_needed") != "false":
        image_needed_gaps.append(
            "the mutation control did not reproduce the blind classifier: image_needed stayed true after removing apps/server/*"
        )
report(
    "ci-flow.image-needed-apps-server",
    image_needed_gaps,
    "a PR touching apps/server sets image_needed=true, an unrelated PR sets false, and removing the apps/server arm is refused",
)

# ── ci-followup.image-cost.1: Dockerfile web stage dependency cache before COPY . . ────────
def dockerfile_web_gaps(dockerfile: str) -> list[str]:
    lines = dockerfile.splitlines()
    starts = [i for i, l in enumerate(lines) if re.match(r"^FROM\s+.*\s+AS\s+web\s*$", l)]
    if len(starts) != 1:
        return ["Dockerfile has no single web stage"]
    start = starts[0]
    end = next((i for i in range(start + 1, len(lines)) if re.match(r"^FROM\s", lines[i])), len(lines))
    stage = lines[start:end]
    gaps = []
    copies = [i for i, l in enumerate(stage) if l.strip() == "COPY . ."]
    if len(copies) != 1:
        gaps.append(f"web stage has {len(copies)} 'COPY . .' lines, want 1")
        return gaps
    copy_at = copies[0]
    before, after = stage[:copy_at], stage[copy_at + 1:]
    before_text = "\n".join(before)
    after_text = "\n".join(after)
    if "COPY Cargo.toml Cargo.lock rust-toolchain.toml ./" not in before_text:
        gaps.append("web placeholder dependency layer missing the root manifest COPY before COPY . .")
    if "COPY --parents crates/*/Cargo.toml crates/walk-world/traversal/Cargo.toml apps/*/Cargo.toml ./" not in before_text:
        gaps.append("web placeholder dependency layer missing the member manifest COPY before COPY . .")
    if "dependency-layer placeholder" not in before_text:
        gaps.append("web placeholder dependency layer missing placeholder source generation before COPY . .")
    # The placeholder compile (conveyor-web/walk-world) must be a cached layer using the web id
    # BEFORE the real sources arrive.
    placeholder_run = None
    for i, line in enumerate(before):
        if line.startswith("RUN ") and "--mount=type=cache" in line and "id=cargo-registry-web" in line:
            block_end = next(
                (j for j in range(i + 1, len(before)) if before[j].startswith(("RUN ", "COPY ", "FROM "))),
                len(before),
            )
            chunk = "\n".join(before[i:block_end])
            if "cargo build --release --locked -p conveyor-web" in chunk and "cargo install" not in chunk:
                placeholder_run = i
    if placeholder_run is None:
        gaps.append("web placeholder dependency layer missing the cargo-registry-web dependency build before COPY . .")
    for i, line in enumerate(stage):
        if "--mount=type=cache" in line and "target=/src/target" in line:
            gaps.append(
                f"web stage target cache mount regressed at stage line {i + 1}: target=/src/target in a cache mount discards compiled deps from the layer"
            )
    if "xargs -0 -r touch" not in after_text or "*.rs" not in after_text:
        gaps.append("web stage lost the real-source touch after COPY . .")
    elif not re.search(r"RUN find crates apps .*touch", after_text, re.S):
        gaps.append("web stage real-source touch is not a RUN after COPY . .")
    # Distinct cache id from the build stage.
    build_start = next(
        (i for i, l in enumerate(lines) if re.match(r"^FROM\s+.*\s+AS\s+build\s*$", l)), None
    )
    if build_start is None:
        gaps.append("Dockerfile has no build stage to compare the cache id")
    else:
        build_end = next(
            (i for i in range(build_start + 1, len(lines)) if re.match(r"^FROM\s", lines[i])),
            len(lines),
        )
        build_text = "\n".join(lines[build_start:build_end])
        if "id=cargo-registry-build" not in build_text:
            gaps.append("build stage lost its distinct cargo-registry-build cache id")
        if "id=cargo-registry-build" in "\n".join(stage):
            gaps.append("web stage reuses the build stage cache id cargo-registry-build")
    return gaps


dockerfile_text = Path("Dockerfile").read_text(encoding="utf-8")
d1 = dockerfile_web_gaps(dockerfile_text)
report(
    "ci-followup.image-cost.1",
    d1,
    "Dockerfile web stage compiles placeholder dependencies before COPY . ., with cargo-registry-web and no /src/target cache mount",
)
# Mutation control: remove the placeholder dependency layer -> refused naming the layer.
mut_d1 = dockerfile_text.replace(
    "cargo build --release --locked -p conveyor-web --lib \\",
    ": --lib \\",
    1,
)
if mut_d1 == dockerfile_text:
    print("FAIL: ci-followup.image-cost.1 mutation anchor missing (web placeholder build)")
    failures.append("ci-followup.image-cost.1")
else:
    mgaps = dockerfile_web_gaps(mut_d1)
    if not mgaps or "placeholder dependency layer" not in " ".join(mgaps):
        print("FAIL: ci-followup.image-cost.1 mutation control removing the placeholder layer was not refused by name")
        failures.append("ci-followup.image-cost.1")
# Mutation control: restore a /src/target cache mount in the web stage -> refused naming it.
lines = dockerfile_text.splitlines()
web_line = next(i for i, l in enumerate(lines) if re.match(r"^FROM\s+.*\s+AS\s+web\s*$", l))
copy_line = next(i for i in range(web_line, len(lines)) if lines[i].strip() == "COPY . .")
mut_lines = lines[:copy_line] + [
    "RUN --mount=type=cache,target=/src/target,id=cargo-target-web true"
] + lines[copy_line:]
mgaps = dockerfile_web_gaps("\n".join(mut_lines) + "\n")
if not mgaps or "target cache mount" not in " ".join(mgaps):
    print("FAIL: ci-followup.image-cost.1 mutation control restoring the /src/target cache mount was not refused by name")
    failures.append("ci-followup.image-cost.1")

# ── ci-followup.image-cost.2: push-main no serialisation/cancellation, ordered latest ────────
def image_job_gaps(text: str) -> list[str]:
    gaps = []
    try:
        block = job_block(text, "image")
    except ValueError as exc:
        return [str(exc)]
    conc_at = [i for i, l in enumerate(block) if l.rstrip() == "    concurrency:"]
    if conc_at:
        gaps.append(
            "image job-level concurrency serialises/cancels a main deploy: image must not carry a "
            "job-level concurrency block (a shared main group cancels pending pushes and waits behind older builds)"
        )
    perm_at = next((i for i, l in enumerate(block) if l.rstrip() == "    permissions:"), None)
    if perm_at is None:
        gaps.append("image job permissions block missing")
    else:
        perms = block[perm_at + 1:perm_at + 1 + 4]
        if not any(l.rstrip() == "      contents: read" for l in perms):
            gaps.append("image job permissions missing contents: read")
    return gaps


def image_push_gaps(text: str) -> list[str]:
    gaps = []
    try:
        block = job_block(text, "image")
    except ValueError as exc:
        return [str(exc)]
    starts = [i for i, l in enumerate(block) if l.strip() == "- name: push to ghcr.io (main only)"]
    if len(starts) != 1:
        return ["image push step missing"]
    start = starts[0]
    end = next(
        (j for j in range(start + 1, len(block)) if re.match(r"^      - ", block[j])),
        len(block),
    )
    step = "\n".join(block[start:end])
    for needle, message in (
        ("GH_TOKEN: ${{ github.token }}", "image push step lost the GH_TOKEN env for gh api"),
        ("REPO: ${{ github.repository }}", "image push step lost the REPO env for gh api"),
        ("gh api \"repos/${REPO}/git/ref/heads/main\" --jq .object.sha",
         "image push does not read the current refs/heads/main tip"),
        ("attempt=0", "image push lost the 3-attempt main-tip retry"),
        ('while [ "$attempt" -lt 3 ]; do', "image push main-tip retry is not 3 attempts"),
        ("sleep 3", "image push main-tip retry has no backoff"),
        ('if [ -z "$tip" ]; then', "image push does not fail closed when the main-tip read fails"),
        ('[ "$tip" = "$GITHUB_SHA" ]', "image push does not gate latest on the main tip SHA"),
        ('for tag in "$sha" "$run"; do', "image push no longer pushes immutable sha/run tags unconditionally"),
        ("docker push \"$ref:latest\"", "image push lost the conditional latest push"),
        ('docker login ghcr.io -u "$GH_ACTOR" --password-stdin', "image push lost the ghcr login"),
        ('sha="sha-${GITHUB_SHA::7}"', "image push changed the sha tag shape"),
        ('run="$(printf \'main-%06d\' "${{ github.run_number }}")"', "image push changed the main-* tag shape"),
    ):
        if needle not in step:
            gaps.append(message)
    if re.search(r"for tag in[^;]*\blatest\b", step):
        gaps.append("image push has an unconditional latest in the tag loop")
    if_marker = 'if [ "$tip" = "$GITHUB_SHA" ]; then'
    retry_at = step.find('while [ "$attempt" -lt 3 ]; do')
    tip_at = step.find('gh api "repos/${REPO}/git/ref/heads/main"')
    fail_at = step.find('if [ -z "$tip" ]; then')
    if retry_at >= 0 and tip_at >= 0 and not (retry_at < tip_at):
        gaps.append("image push main-tip read is outside the retry loop")
    if fail_at >= 0 and if_marker in step and not (fail_at < step.find(if_marker)):
        gaps.append("image push fail-closed check does not precede the latest guard")
    if if_marker in step:
        before_if, _, after_if = step.partition(if_marker)
        if re.search(r'"\$ref:latest"', before_if) or "docker push \"$ref:latest\"" in before_if:
            gaps.append("image push pushes latest before the main-tip guard")
        if after_if.find("docker push \"$ref:latest\"") < 0 and after_if.find('"$ref:latest"') < 0:
            gaps.append("image push does not push latest inside the main-tip guard")
    return gaps


c2 = []
c2 += workflow_concurrency_gaps(wf_text, "ci-public.yml")
c2 += image_job_gaps(wf_text)
c2 += image_push_gaps(wf_text)
report(
    "ci-followup.image-cost.2",
    c2,
    "push-main runs do not serialise or cancel, image has no job-level concurrency lock, and latest is tip-ordered with a retry",
)
# Mutation controls, each must be refused by name.
mutants_c2 = []
old_group = wf_text.replace(
    "  group: ci-${{ github.event_name }}-${{ github.ref }}-${{ github.event_name == 'pull_request' && (github.event.action == 'edited' && github.run_id || 'pr') || github.run_id }}",
    "  group: ci-${{ github.ref }}",
    1,
)
if old_group == wf_text:
    print("FAIL: ci-followup.image-cost.2 mutation anchor missing (workflow group)")
    failures.append("ci-followup.image-cost.2")
else:
    mutants_c2.append(("workflow old group", workflow_concurrency_gaps(old_group, "ci-public.yml"), ("push-main", "merge_group")))
img_anchor = "    if: ${{ !github.event.repository.private && github.event_name != 'merge_group' && needs.classify.outputs.docs_only != 'true' && (github.event_name != 'pull_request' || needs.classify.outputs.image_needed == 'true') && github.event.action != 'edited' }}\n"
if img_anchor not in wf_text:
    print("FAIL: ci-followup.image-cost.2 mutation anchor missing (image if line)")
    failures.append("ci-followup.image-cost.2")
else:
    for label, cancel in (("image shared group cancel-in-progress false", "false"),
                          ("image shared group cancel-in-progress true", "true")):
        mutant = wf_text.replace(
            img_anchor,
            img_anchor
            + "    concurrency:\n      group: image-deploy-main\n"
            + f"      cancel-in-progress: {cancel}\n",
            1,
        )
        mutants_c2.append((label, image_job_gaps(mutant), ("serialises/cancels a main deploy",)))
mut_nonpr = wf_text.replace(
    "  cancel-in-progress: ${{ github.event_name == 'pull_request' && github.event.action != 'edited' }}",
    "  cancel-in-progress: ${{ github.event_name != 'merge_group' }}",
    1,
)
if mut_nonpr == wf_text:
    print("FAIL: ci-followup.image-cost.2 mutation anchor missing (workflow non-PR cancel)")
    failures.append("ci-followup.image-cost.2")
else:
    mutants_c2.append(("workflow non-PR cancellation", workflow_concurrency_gaps(mut_nonpr, "ci-public.yml"), ("non-PR cancellation",)))
mut_latest = wf_text.replace('for tag in "$sha" "$run"; do', 'for tag in "$sha" "$run" latest; do', 1)
if mut_latest == wf_text:
    print("FAIL: ci-followup.image-cost.2 mutation anchor missing (unconditional latest)")
    failures.append("ci-followup.image-cost.2")
else:
    mutants_c2.append(("unconditional latest", image_push_gaps(mut_latest), ("unconditional latest",)))
for name, mgaps, keywords in mutants_c2:
    joined = " ".join(mgaps)
    if not mgaps or not any(k in joined for k in keywords):
        print(f"FAIL: ci-followup.image-cost.2 mutation control did not refuse {name} by name (got {joined!r})")
        failures.append("ci-followup.image-cost.2")

# ── CI-LATENCY.6: folded web/walk gate jobs, required workflows unfiltered, non-required filters ─
def step_blocks(block_lines: list[str]) -> list[str]:
    starts = [i for i, l in enumerate(block_lines) if re.match(r"^      - ", l)]
    out = []
    for idx, start in enumerate(starts):
        end = starts[idx + 1] if idx + 1 < len(starts) else len(block_lines)
        out.append("\n".join(block_lines[start:end]))
    return out


def yaml_field(step_text: str, key: str) -> str | None:
    m = re.search(
        rf"^[ \t]*(?:-[ \t]*)?{re.escape(key)}:[ \t]*(.*?)[ \t]*$",
        step_text,
        re.M,
    )
    return m.group(1) if m else None


def jobs_of(text: str) -> list[str]:
    jobs_block = top_block(text, "jobs")
    return re.findall(r"^  ([A-Za-z0-9_-]+):\s*$", "\n".join(jobs_block), re.M)


def trigger_block(on_lines: list[str], name: str) -> list[str]:
    for idx, line in enumerate(on_lines):
        if re.match(rf"^  {re.escape(name)}:\s*$", line):
            end = next(
                (j for j in range(idx + 1, len(on_lines))
                 if on_lines[j].strip() and not on_lines[j].startswith("    ")),
                len(on_lines),
            )
            return on_lines[idx:end]
    return []


def required_trigger_gaps(name: str, text: str) -> list[str]:
    gaps = []
    on = top_block(text, "on")
    if not on:
        return [f"{name}: no on trigger block"]
    for event in ("pull_request", "merge_group"):
        block = trigger_block(on, event)
        if not block:
            gaps.append(f"{name}: no {event} trigger")
        elif any(re.match(r"^\s+paths:\s*$", l) for l in block):
            gaps.append(f"{name}: required-context workflow carries a paths filter under {event}")
    return gaps


def folded_web_gaps(text: str) -> list[str]:
    gaps = []
    jobs = jobs_of(text)
    if jobs != ["web-gate"]:
        gaps.append(f"web.yml jobs are {jobs}, want only the folded web-gate job")
    if "  web-gate:\n" not in text:
        return gaps + ["web-gate job missing"]
    try:
        block = job_block(text, "web-gate")
    except ValueError as exc:
        return gaps + [str(exc)]
    body = "\n".join(block)
    for needle, message in (
        ("ui: ${{ steps.changed.outputs.ui }}", "web-gate lost the ui output"),
        ("merge_proven: ${{ steps.mergeproven.outputs.merge_proven }}",
         "web-gate lost the merge_proven output"),
        ("id: changed", "web-gate no longer classifies in the job"),
        ("id: mergeproven", "web-gate lost the merge_proven classifier step"),
        ("id: suite", "web-gate lost the Playwright suite step"),
        ("if: ${{ always() }}", "web-gate decision step is not always-reporting"),
        ("run: bash scripts/ci/web-gate-decision.sh", "web-gate decision script missing"),
    ):
        if needle not in body:
            gaps.append(message)
    for step in step_blocks(block):
        if "Playwright suite" in step and not re.search(
            r"steps\.changed\.outputs\.ui == 'true'", step
        ):
            gaps.append("web Playwright suite does not gate on the classified ui output")
    return gaps


def folded_walk_gaps(text: str) -> list[str]:
    gaps = []
    jobs = set(jobs_of(text))
    if not {"walk-gate", "publish"} <= jobs:
        gaps.append(f"walk.yml jobs are {sorted(jobs)}, want walk-gate and publish")
    for extra in ("classify", "census", "walk"):
        if extra in jobs:
            gaps.append(f"walk.yml still has a separate {extra} job")
    try:
        gate = "\n".join(job_block(text, "walk-gate"))
        publish = "\n".join(job_block(text, "publish"))
    except ValueError as exc:
        return gaps + [str(exc)]
    for needle, message in (
        ("walk: ${{ steps.changed.outputs.walk }}", "walk-gate lost the walk output"),
        ("merge_proven: ${{ steps.mergeproven.outputs.merge_proven }}",
         "walk-gate lost the merge_proven output"),
        ("id: changed", "walk-gate no longer classifies in the job"),
        ("id: mergeproven", "walk-gate lost the merge_proven classifier step"),
        ("id: census_runner", "walk-gate lost the census runner step"),
        ("id: census_parity", "walk-gate lost the census parity step"),
        ("id: census_grounding", "walk-gate lost the census grounding step"),
        ("id: walk_suite", "walk-gate lost the walk suite step"),
        ("if: ${{ always() }}", "walk-gate decision step is not always-reporting"),
        ("run: bash scripts/ci/walk-gate-decision.sh", "walk-gate decision script missing"),
    ):
        if needle not in gate:
            gaps.append(message)
    for needle, message in (
        ("needs: [walk-gate]", "walk publish does not depend on the folded walk-gate job"),
        ("needs.walk-gate.outputs.walk == 'true'", "walk publish lost the walk output gate"),
        ("needs.walk-gate.outputs.merge_proven != 'true'",
         "walk publish lost the proven-push skip"),
    ):
        if needle not in publish:
            gaps.append(message)
    return gaps


def nonrequired_filter_gaps(name: str, text: str, required_paths: tuple[str, ...]) -> list[str]:
    gaps = []
    on = top_block(text, "on")
    block = trigger_block(on, "pull_request") if on else []
    if not block:
        return [f"{name}: no pull_request trigger"]
    if not any(re.match(r"^\s+paths:\s*$", l) for l in block):
        gaps.append(f"{name}: non-required pull_request trigger has no paths filter")
    listed = set(re.findall(r'^\s+- "([^"]+)"\s*$', "\n".join(block), re.M))
    for path in required_paths:
        if path not in listed:
            gaps.append(f"{name}: paths filter lacks {path}")
    return gaps


web_text = Path(".github/workflows/web.yml").read_text(encoding="utf-8")
walk_text = Path(".github/workflows/walk.yml").read_text(encoding="utf-8")
board_text = Path(".github/workflows/board.yml").read_text(encoding="utf-8")
delivery_text = Path(".github/workflows/delivery.yml").read_text(encoding="utf-8")
lat6 = []
lat6 += required_trigger_gaps("ci-public.yml", wf_text)
lat6 += required_trigger_gaps("web.yml", web_text)
lat6 += required_trigger_gaps("walk.yml", walk_text)
lat6 += folded_web_gaps(web_text)
lat6 += folded_walk_gaps(walk_text)
lat6 += nonrequired_filter_gaps(
    "board.yml", board_text,
    (".github/workflows/board.yml", "scripts/ci/board.py"),
)
lat6 += nonrequired_filter_gaps(
    "delivery.yml", delivery_text,
    (".github/workflows/delivery.yml", ".github/CODEOWNERS"),
)
lat6 += nonrequired_filter_gaps(
    "queue-alarm.yml", alarm_text,
    ("apps/**", "crates/**", "scripts/**", ".github/**"),
)
report(
    "CI-LATENCY.6",
    lat6,
    "web-gate/walk-gate own classify+census+suite with outputs preserved; required workflows never path-filter pull_request/merge_group; non-required workflows carry safe paths filters",
)
# Mutation controls: a required paths filter, a regression to a separate classify job, and a
# missing non-required filter must each be refused.
web_paths_mut = web_text.replace(
    "on:\n  pull_request:\n  merge_group:\n",
    "on:\n  pull_request:\n    paths:\n      - \"apps/web/**\"\n  merge_group:\n",
    1,
)
if web_paths_mut == web_text:
    print("FAIL: CI-LATENCY.6 mutation anchor missing (web pull_request)")
    failures.append("CI-LATENCY.6")
elif not required_trigger_gaps("web.yml", web_paths_mut):
    print("FAIL: CI-LATENCY.6 mutation control accepted a paths filter on a required workflow")
    failures.append("CI-LATENCY.6")
split_mut = web_text + "\n  classify:\n    runs-on: ubuntu-latest\n"
if not folded_web_gaps(split_mut):
    print("FAIL: CI-LATENCY.6 mutation control accepted a separate classify job beside web-gate")
    failures.append("CI-LATENCY.6")
board_unfiltered = re.sub(
    r"  pull_request:\n(?:    .*\n)+", "  pull_request:\n", board_text, count=1
)
if not nonrequired_filter_gaps("board.yml", board_unfiltered, (".github/workflows/board.yml",)):
    print("FAIL: CI-LATENCY.6 mutation control accepted board.yml without a paths filter")
    failures.append("CI-LATENCY.6")

# ── CI-LATENCY.7: PR-scoped rust-cache saves; forks never save; main key distinct ────────────
def cache_contexts() -> dict[str, dict]:
    base = {"github.repository": "nonagenticai/conveyor"}
    return {
        "same_repo_pr": {
            **base,
            "github.event_name": "pull_request",
            "github.ref": "refs/pull/7/merge",
            "github.event.pull_request.head.repo.full_name": "nonagenticai/conveyor",
            "github.event.pull_request.number": 7,
        },
        "fork_pr": {
            **base,
            "github.event_name": "pull_request",
            "github.ref": "refs/pull/7/merge",
            "github.event.pull_request.head.repo.full_name": "fork/conveyor",
            "github.event.pull_request.number": 7,
        },
        "push_main": {
            **base,
            "github.event_name": "push",
            "github.ref": "refs/heads/main",
            "github.event.pull_request.head.repo.full_name": "",
            "github.event.pull_request.number": "",
        },
        "merge_group": {
            **base,
            "github.event_name": "merge_group",
            "github.ref": "gh-readonly-queue/main/pr-7-abc",
            "github.event.pull_request.head.repo.full_name": "",
            "github.event.pull_request.number": "",
        },
    }


def eval_gh_expr(value: str | None, ctx: dict):
    if value is None:
        return None
    stripped = value.strip()
    m = re.match(r"^\$\{\{\s*(.*?)\s*\}\}$", stripped)
    inner = m.group(1) if m else stripped
    return truthy(eval_expr(inner, ctx))


def cache_gaps(ci_text: str) -> list[str]:
    gaps = []
    contexts = cache_contexts()
    for job in ("checks-fast", "checks-build", "checks-doc"):
        try:
            block = job_block(ci_text, job)
        except ValueError as exc:
            gaps.append(str(exc))
            continue
        cache_steps = [s for s in step_blocks(block) if "Swatinem/rust-cache@" in s]
        if len(cache_steps) != 2:
            gaps.append(f"{job}: expected 2 rust-cache steps (PR scope + main), found {len(cache_steps)}")
            continue
        pr_steps = [s for s in cache_steps if "rust-cache PR scope" in s]
        main_steps = [s for s in cache_steps if "rust-cache PR scope" not in s]
        if len(pr_steps) != 1 or len(main_steps) != 1:
            gaps.append(f"{job}: expected exactly one PR-scoped and one main rust-cache step")
            continue
        pr, main = pr_steps[0], main_steps[0]
        pr_key = yaml_field(pr, "shared-key")
        if pr_key != "checks-pr-${{ github.event.pull_request.number }}":
            gaps.append(f"{job}: PR cache shared-key is {pr_key!r}, not checks-pr-<number>")
        if pr_key is None or pr_key.strip() in ("", "checks") or "checks-pr-" not in pr_key:
            gaps.append(f"{job}: PR cache key can collide with the main checks key")
        pr_if = yaml_field(pr, "if")
        pr_save = yaml_field(pr, "save-if")
        try:
            if not eval_gh_expr(pr_if, contexts["same_repo_pr"]):
                gaps.append(f"{job}: PR cache step does not run for a same-repo PR")
            for name in ("fork_pr", "push_main", "merge_group"):
                if eval_gh_expr(pr_if, contexts[name]):
                    gaps.append(f"{job}: PR cache step runs for {name}")
                if eval_gh_expr(pr_save, contexts[name]):
                    gaps.append(f"{job}: PR cache step saves for {name}")
            if not eval_gh_expr(pr_save, contexts["same_repo_pr"]):
                gaps.append(f"{job}: same-repo PR never saves its PR-scoped cache")
            if eval_gh_expr(pr_save, contexts["fork_pr"]):
                gaps.append(f"{job}: fork PR saves the base repository cache")
        except (ValueError, TypeError) as exc:
            gaps.append(f"{job}: unparseable PR cache condition ({exc})")
        main_key = yaml_field(main, "shared-key")
        if main_key != "checks":
            gaps.append(f"{job}: main cache shared-key is {main_key!r}, not checks")
        main_save = yaml_field(main, "save-if")
        try:
            for name in ("same_repo_pr", "fork_pr", "merge_group"):
                if eval_gh_expr(main_save, contexts[name]):
                    gaps.append(f"{job}: main cache can be saved on {name} (eviction risk)")
            if not eval_gh_expr(main_save, contexts["push_main"]):
                gaps.append(f"{job}: main cache is never saved on push to main")
        except (ValueError, TypeError) as exc:
            gaps.append(f"{job}: unparseable main cache condition ({exc})")
    return gaps


lat7 = cache_gaps(wf_text)
report(
    "CI-LATENCY.7",
    lat7,
    "same-repo PR rust-cache saves use checks-pr-<n>; fork/non-PR runs never save it; main checks key stays distinct and PR runs never write it",
)
# Mutation controls: colliding PR key, fork-saving PR condition, and a PR-saving main step.
if "shared-key: checks-pr-${{ github.event.pull_request.number }}" not in wf_text:
    print("FAIL: CI-LATENCY.7 mutation anchor missing (PR shared-key)")
    failures.append("CI-LATENCY.7")
else:
    for label, old, new in (
        ("PR key collision",
         "shared-key: checks-pr-${{ github.event.pull_request.number }}",
         "shared-key: checks"),
        ("fork save allowed",
         "save-if: ${{ github.event_name == 'pull_request' && github.event.pull_request.head.repo.full_name == github.repository }}",
         "save-if: ${{ github.event_name == 'pull_request' }}"),
        ("main saved by PR",
         "save-if: ${{ github.ref == 'refs/heads/main' }}",
         "save-if: ${{ github.event_name == 'pull_request' || github.ref == 'refs/heads/main' }}"),
        ("merge_group write-only save allowed",
         "save-if: ${{ github.ref == 'refs/heads/main' }}",
         "save-if: ${{ github.ref == 'refs/heads/main' || github.event_name == 'merge_group' }}"),
    ):
        mutant = wf_text.replace(old, new, 1)
        if mutant == wf_text or not cache_gaps(mutant):
            print(f"FAIL: CI-LATENCY.7 mutation control did not refuse {label}")
            failures.append("CI-LATENCY.7")

# ── CI-LATENCY.8: skills document the new CI contract (and refuse a doc regression) ──────────
def latency_skill_gaps(ci_flow: str, queue_ops: str) -> list[str]:
    gaps = []
    ci_needles = (
        "docs-only", "merge_group", "design-data", "design-surfaces", "checks-doc",
        "checks-pr-", "shard-plan (docs-only)", "measured nextest weights",
        "web-gate", "walk-gate", "paths:",
    )
    for needle in ci_needles:
        if needle not in ci_flow:
            gaps.append(f"conveyor-ci-flow skill lacks {needle!r}")
    queue_needles = (
        "checks-doc", "design-data", "design-surfaces", "docs-only", "merge_group",
        "web-gate", "walk-gate",
    )
    for needle in queue_needles:
        if needle not in queue_ops:
            gaps.append(f"queue-operations skill lacks {needle!r}")
    return gaps


ci_flow_skill = Path(".claude/skills/conveyor-ci-flow/SKILL.md").read_text(encoding="utf-8")
queue_ops_skill = Path(".claude/skills/queue-operations/SKILL.md").read_text(encoding="utf-8")
lat8 = latency_skill_gaps(ci_flow_skill, queue_ops_skill)
report(
    "CI-LATENCY.8",
    lat8,
    "conveyor-ci-flow and queue-operations document docs-only merge_group, parallel design-pack, checks-doc, folded gates, path filters and PR-scoped cache",
)
if not latency_skill_gaps(ci_flow_skill.replace("checks-doc", ""), queue_ops_skill):
    print("FAIL: CI-LATENCY.8 mutation control accepted the skill without checks-doc")
    failures.append("CI-LATENCY.8")
if not latency_skill_gaps(ci_flow_skill, queue_ops_skill.replace("design-surfaces", "")):
    print("FAIL: CI-LATENCY.8 mutation control accepted queue-operations without design-surfaces")
    failures.append("CI-LATENCY.8")

# ── walk-forkguard.1: walk-corpus self-hosted runner is guarded to trusted refs ─────────────
def walk_corpus_contexts() -> dict[str, dict]:
    base = {
        "github.repository": "nonagenticai/conveyor",
        "github.event.repository.private": False,
    }
    return {
        "same_repo_pr": {
            **base,
            "github.event_name": "pull_request",
            "github.event.pull_request.head.repo.full_name": "nonagenticai/conveyor",
        },
        "fork_pr": {
            **base,
            "github.event_name": "pull_request",
            "github.event.pull_request.head.repo.full_name": "fork/conveyor",
        },
        "push_main": {
            **base,
            "github.event_name": "push",
            "github.event.pull_request.head.repo.full_name": "",
        },
        "workflow_dispatch": {
            **base,
            "github.event_name": "workflow_dispatch",
            "github.event.pull_request.head.repo.full_name": "",
        },
        "merge_group": {
            **base,
            "github.event_name": "merge_group",
            "github.event.pull_request.head.repo.full_name": "",
        },
    }


def walk_raw_expr(value: str) -> str:
    stripped = value.strip()
    m = re.match(r"^\$\{\{\s*(.*?)\s*\}\}$", stripped)
    return m.group(1) if m else stripped


def walk_corpus_fork_guard_gaps(walk_text: str) -> list[str]:
    gaps = []
    try:
        block = job_block(walk_text, "walk-corpus")
    except ValueError as exc:
        return [str(exc)]
    active = "\n".join(l for l in block if not l.lstrip().startswith("#"))
    runs_match = re.search(r"^    runs-on:\s*(.+?)\s*$", active, re.M)
    if_match = re.search(r"^    if:\s*(.+?)\s*$", active, re.M)
    if not runs_match:
        return ["walk-corpus lost its runs-on expression"]
    if not if_match:
        gaps.append("walk-corpus has no job-level if fork guard")
    expected = {
        "same_repo_pr": "arc-medium",
        "fork_pr": "ubuntu-latest",
        "push_main": "arc-medium",
        "workflow_dispatch": "arc-medium",
        # merge_group carries the PR's own workflow file (ci-public.yml's rule), so it stays
        # off the self-hosted pool and the job is skipped.
        "merge_group": "ubuntu-latest",
    }
    for name, ctx in walk_corpus_contexts().items():
        try:
            runner = eval_expr(walk_raw_expr(runs_match.group(1)), ctx)
        except (ValueError, TypeError) as exc:
            gaps.append(f"walk-corpus runs-on unparseable ({exc})")
            break
        if runner != expected[name]:
            gaps.append(
                f"walk-corpus runs-on for {name} is {runner!r}, want {expected[name]!r}"
            )
        if if_match:
            try:
                job_runs = truthy(eval_expr(walk_raw_expr(if_match.group(1)), ctx))
            except (ValueError, TypeError) as exc:
                gaps.append(f"walk-corpus if unparseable ({exc})")
                break
            want_runs = name in ("same_repo_pr", "push_main", "workflow_dispatch")
            if job_runs != want_runs:
                gaps.append(
                    f"walk-corpus job if for {name} is {job_runs}, want {want_runs}"
                )
    return gaps


walk_fork = walk_corpus_fork_guard_gaps(walk_text)
report(
    "walk-forkguard.1",
    walk_fork,
    "walk-corpus runs on the self-hosted pool only for trusted refs; fork PRs resolve to ubuntu-latest and skip the corpus before a runner is allocated",
)
walk_runs_old = (
    "    runs-on: ${{ (github.event_name == 'push' || github.event_name == 'workflow_dispatch' "
    "|| (github.event_name == 'pull_request' && github.event.pull_request.head.repo.full_name == github.repository)) "
    "&& 'arc-medium' || 'ubuntu-latest' }}"
)
walk_if_old = (
    "    if: ${{ !github.event.repository.private && (github.event_name == 'push' "
    "|| github.event_name == 'workflow_dispatch' || (github.event_name == 'pull_request' "
    "&& github.event.pull_request.head.repo.full_name == github.repository)) }}"
)
for label, old, new in (
    ("unconditional arc-medium", walk_runs_old, "    runs-on: arc-medium"),
    ("missing job if fork guard", walk_if_old, "    if: ${{ !github.event.repository.private }}"),
):
    mutant = walk_text.replace(old, new, 1)
    if mutant == walk_text or not walk_corpus_fork_guard_gaps(mutant):
        print(f"FAIL: walk-forkguard.1 mutation control did not refuse {label}")
        failures.append("walk-forkguard.1")

if failures:
    sys.exit(1)
PY2964
then
  :
else
  fail=1
fi

[ "$fail" -eq 0 ] || exit 1
echo "ok: CI-HK.2 the required-set contract names the live nine contexts in the workflow and DELIVERY and refuses the old seven"
echo "ci_wiring: OK"
