#!/usr/bin/env bash
# Conformance fixture for the #4218 branch-model batch: one batch head carries all three
# branch-model deliverables (#4184, #4197, #4166), the member harnesses pass and the offline
# early gate passes.
#   @verify=BMB.1 the batch head carries every deliverable of the three branches
#   @verify=BMB.2 the member harnesses pass at the batch head
#   @verify=BMB.3 the offline early gate passes at the batch head
# Offline: no network, no gh, no clock.
# Usage: bash scripts/ci/tests/branch_model_batch.sh [BMB.1|BMB.2|BMB.3]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|BMB.1|BMB.2|BMB.3) ;;
  *) echo "branch_model_batch.sh: unknown scenario $only (want BMB.1|BMB.2|BMB.3)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

need_file() { # need_file <scenario> <path>
  local sc="$1" f="$2"
  if [ ! -s "$f" ]; then bad "$sc $f is missing or empty"; fi
}
need_text() { # need_text <scenario> <file> <needle>
  local sc="$1" f="$2" needle="$3"
  if [ ! -f "$f" ]; then bad "$sc $f is missing"; return; fi
  grep -qF -- "$needle" "$f" || bad "$sc $f does not contain: $needle"
}

# --------------------------------------------------------------------------- BMB.1
if wants BMB.1; then
  # #4184: the resolver, ADR 0044, the design document and its harness.
  # #4197: the CI wiring, the base-aware merge-flow and PR contract, the board/sequencing order
  #        and its harness.
  # #4166: the wp/ repo hooks, the work-package claim instrument and its harness.
  for f in \
    docs/decisions/0044-hierarchical-branch-merge-ci.md \
    docs/plans/hierarchical-branch-merge-ci.md \
    scripts/ci/branch_model.py \
    scripts/ci/tests/branch_model.sh \
    scripts/ci/tests/branch_model_wiring.sh \
    scripts/ci/merge_flow.py \
    scripts/ci/pr_contract.py \
    scripts/ci/board.py \
    scripts/ci/sequencing.py \
    scripts/ci/work_package_claim.py \
    scripts/ci/tests/work_package_claim.sh \
    .claude/hooks/block-unissued-pr.py \
    .claude/hooks/block-unready-claim.py \
    .claude/hooks/block-over-cap-lane.py; do
    need_file BMB.1 "$f"
  done
  need_text BMB.1 .github/workflows/ci-public.yml 'branch-model:'
  need_text BMB.1 .github/workflows/merge-flow.yml 'baseRefName'
  need_text BMB.1 scripts/ci/merge_flow.py 'baseRefName'
  need_text BMB.1 scripts/ci/pr_contract.py 'baseRefName'
  need_text BMB.1 .claude/hooks/block-unissued-pr.py 'wp/'
  need_text BMB.1 .claude/hooks/block-unready-claim.py 'work_package_claim'
  need_text BMB.1 scripts/ci/tests/branch_model_wiring.sh 'hbranch.5'
  need_text BMB.1 scripts/ci/tests/work_package_claim.sh 'WPC.6'
  [ "$fail" -eq 0 ] && ok "BMB.1 the batch head carries every deliverable of the three branches"
fi

# --------------------------------------------------------------------------- BMB.2
if wants BMB.2; then
  run_harness() { # run_harness <label> <pass-pattern> <cmd...>
    local label="$1" pattern="$2"; shift 2
    if ! out="$("$@" 2>&1)"; then
      bad "BMB.2 $label exited non-zero: $(printf '%s' "$out" | tail -2 | tr '\n' ' ')"
      return
    fi
    printf '%s\n' "$out" | grep -qE -- "$pattern" || bad "BMB.2 $label printed no ok line"
    if printf '%s\n' "$out" | grep -q '^FAIL'; then
      bad "BMB.2 $label printed a FAIL line"
    fi
  }
  run_harness "branch_model.sh" '^ok: ' bash scripts/ci/tests/branch_model.sh all
  run_harness "branch_model_wiring.sh" '^ok: ' bash scripts/ci/tests/branch_model_wiring.sh all
  run_harness "test_merge_flow.py" '^ok: ' python3 scripts/ci/tests/test_merge_flow.py all
  run_harness "work_package_claim.sh" '^ok: ' bash scripts/ci/tests/work_package_claim.sh
  run_harness "test-guards.py" '^[0-9]+/[0-9]+ cases passed$' python3 -I .claude/hooks/tests/test-guards.py
  if [ -f scripts/ci/tests/hook_hierarchy.sh ]; then
    run_harness "hook_hierarchy.sh" '^ok: ' bash scripts/ci/tests/hook_hierarchy.sh all
  fi
  [ "$fail" -eq 0 ] && ok "BMB.2 the member harnesses pass at the batch head"
fi

# --------------------------------------------------------------------------- BMB.3
if wants BMB.3; then
  if ! out="$(bash scripts/ci/early-gate.sh 2>&1)"; then
    bad "BMB.3 early-gate.sh exited non-zero: $(printf '%s' "$out" | tail -3 | tr '\n' ' ')"
  fi
  [ "$fail" -eq 0 ] && ok "BMB.3 the offline early gate passes at the batch head"
fi

if [ "$fail" -ne 0 ]; then exit 1; fi
