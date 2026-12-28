#!/usr/bin/env bash
# Conformance fixture for the #4213 records batch: one batch head carries all eight records
# deliverables (#3840, #4158, #4168, #4170, #2917, #4176, #4164, #4155), the eight offline
# harnesses pass and the offline early gate passes.
#   @verify=RECB.1 the batch head carries every script, harness, document and evidence file of the eight branches
#   @verify=RECB.2 the eight records harnesses pass at the batch head
#   @verify=RECB.3 the offline early gate passes at the batch head
# Offline: no network, no gh, no clock.
# Usage: bash scripts/ci/tests/records_batch.sh [RECB.1|RECB.2|RECB.3]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|RECB.1|RECB.2|RECB.3) ;;
  *) echo "records_batch.sh: unknown scenario $only (want RECB.1|RECB.2|RECB.3)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

need_file() { # need_file <scenario> <path>
  local sc="$1" f="$2"
  if [ ! -s "$f" ]; then bad "$sc $f is missing or empty"; fi
}

# --------------------------------------------------------------------------- RECB.1
if wants RECB.1; then
  # #3840 post-reset U2 ledgers, receipts, study record and seed
  for f in \
    scripts/ci/tests/u2_record_ledger.sh \
    docs/evidence/claims.json \
    docs/plans/PROGRAMME-PROGRESS.md \
    docs/evidence/design-pack-snapshot-pin.json \
    docs/evidence/study-snapshot-2026-12-27/README.md \
    docs/evidence/study-snapshot-2026-12-27/figures.json \
    docs/evidence/choice-analysis/shortcut-register.json \
    seed/programme.json; do
    need_file RECB.1 "$f"
  done
  # #4158 T20 frozen scope baseline and scope-coverage acceptance
  for f in \
    scripts/ci/tests/t20_scope_baseline.sh \
    acceptance/programme/T20.toml \
    docs/evidence/rework/T20.json \
    docs/evidence/rework/T20/scenario-runs.json \
    docs/evidence/rework/T20/2026-12-27-scope-baseline/README.md; do
    need_file RECB.1 "$f"
  done
  # #4168 programme surface truth
  for f in \
    scripts/ci/tests/programme_surface_truth.sh \
    docs/design/README.md; do
    need_file RECB.1 "$f"
  done
  # #4170 studio A3 programme plan
  for f in \
    scripts/build-programme-plan.py \
    scripts/ci/tests/studio_programme_plan.sh \
    scripts/ci/tests/studio_programme_plan.py \
    docs/design/programme-plan.js \
    docs/design/v2.js \
    docs/design/studio.html; do
    need_file RECB.1 "$f"
  done
  # #2917 merge-queue group validation / ruleset reconcile
  for f in \
    scripts/ci/queue_sweep.py \
    scripts/ci/tests/queue_sweep.sh \
    scripts/ci/tests/test_queue_sweep.py \
    .github/workflows/queue-alarm.yml; do
    need_file RECB.1 "$f"
  done
  # #4176 A4 re-baseline recorder live fixes
  for f in \
    scripts/programme-rebaseline-record.py \
    scripts/ci/tests/programme_rebaseline_record.sh \
    docs/evidence/architecture/a4-apply-evidence.md \
    docs/plans/procedures/programme-rebaseline-record.md; do
    need_file RECB.1 "$f"
  done
  # #4164 readable work-package and task titles
  for f in \
    scripts/ci/wp_titles.py \
    scripts/ci/wp_title_rework.py \
    scripts/ci/tests/wp_titles.sh \
    docs/evidence/lineage/wp-title-rework-2026-12-27.json; do
    need_file RECB.1 "$f"
  done
  # #4155 project-board workflow ci-bot App token
  for f in \
    .github/workflows/project-board.yml \
    scripts/ci/project_board.py \
    scripts/ci/tests/project_board.sh \
    docs/plans/project-board-layout.md; do
    need_file RECB.1 "$f"
  done
  # The generated records are regenerated from the merged sources: the studio plan projection
  # agrees with the A3 plan (the owning generator), and the claims ledger checks clean.
  if ! out="$(python3 scripts/build-programme-plan.py --check 2>&1)"; then
    bad "RECB.1 build-programme-plan.py --check failed: $(printf '%s' "$out" | tail -2 | tr '\n' ' ')"
  fi
  if ! out="$(python3 -I scripts/verify-claims.py --check 2>&1)"; then
    bad "RECB.1 verify-claims.py --check failed: $(printf '%s' "$out" | tail -2 | tr '\n' ' ')"
  fi
  [ "$fail" -eq 0 ] && ok "RECB.1 the batch head carries every script, harness, document and evidence file of the eight branches"
fi

# --------------------------------------------------------------------------- RECB.2
if wants RECB.2; then
  run_harness() { # run_harness <label> <command...>
    local label="$1"; shift
    local out
    if ! out="$("$@" 2>&1)"; then
      bad "RECB.2 $label exited non-zero: $(printf '%s' "$out" | tail -2 | tr '\n' ' ')"
      return 0
    fi
    printf '%s\n' "$out" | grep -q '^ok: ' || bad "RECB.2 $label printed no ok line"
  }
  for id in U2REC.1 U2REC.2 U2REC.3 U2REC.4 U2REC.5; do
    run_harness "u2_record_ledger.sh $id" bash scripts/ci/tests/u2_record_ledger.sh "$id"
  done
  for id in T20BASE.1 T20BASE.2 T20BASE.3; do
    run_harness "t20_scope_baseline.sh $id" bash scripts/ci/tests/t20_scope_baseline.sh "$id"
  done
  run_harness "programme_surface_truth.sh all" bash scripts/ci/tests/programme_surface_truth.sh all
  run_harness "studio_programme_plan.sh all" bash scripts/ci/tests/studio_programme_plan.sh all
  run_harness "queue_sweep.sh" bash scripts/ci/tests/queue_sweep.sh
  run_harness "programme_rebaseline_record.sh all" bash scripts/ci/tests/programme_rebaseline_record.sh all
  for id in WPT.1 WPT.2 WPT.3 WPT.4 WPT.5 WPT.6; do
    run_harness "wp_titles.sh $id" bash scripts/ci/tests/wp_titles.sh "$id"
  done
  run_harness "project_board.sh" bash scripts/ci/tests/project_board.sh
  [ "$fail" -eq 0 ] && ok "RECB.2 the eight records harnesses pass at the batch head"
fi

# --------------------------------------------------------------------------- RECB.3
if wants RECB.3; then
  if ! out="$(bash scripts/ci/early-gate.sh 2>&1)"; then
    bad "RECB.3 early-gate.sh exited non-zero: $(printf '%s' "$out" | tail -3 | tr '\n' ' ')"
  fi
  [ "$fail" -eq 0 ] && ok "RECB.3 the offline early gate passes at the batch head"
fi

if [ "$fail" -ne 0 ]; then exit 1; fi
