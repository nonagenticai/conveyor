#!/usr/bin/env bash
# web_jobs_depth.sh — the jobs page carries the studio's six tabs and their depth. JOB1.1.
#
# JOB1.1 — /jobs reaches the six studio tabs: Catalogue (with the department filter and the job
#   evaluator), Departments, Releases, Bindings, Anatomy and Legacy import. The Anatomy tab
#   renders the release fields from the immutable release snapshot, and the Legacy import tab
#   labels the 92 historical agent job seeds as import material, not the live model.
# (The scenario tag lives on apps/web/e2e/jobs.spec.ts; this inventory harness avoids repeating
# the literal tag so the id stays bound to one changed test file.)
#
# Inventory mode (default) proves the implementation carries the six tabs, the department
# filter, the job evaluator, the anatomy release fields and the legacy copy, and that the
# scenario is bound to its exercising Playwright spec (apps/web/e2e/jobs.spec.ts). The live
# execution of that spec is the required `web-gate` run of the full Playwright suite at the PR
# head; no Rust compile or browser starts here.
#
# Run: bash scripts/ci/tests/web_jobs_depth.sh JOB1.1
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

JOBS=apps/web/src/screens/jobs.rs
SPEC=apps/web/e2e/jobs.spec.ts

check_need() { # id file needle description
  local id="$1" file="$2" needle="$3" what="$4"
  if [ ! -f "$file" ]; then
    echo "FAIL: $id ($what: $file is missing)"
    return 1
  fi
  if ! grep -Fq -- "$needle" "$file"; then
    echo "FAIL: $id ($what: $file does not carry '$needle')"
    return 1
  fi
  return 0
}

check_spec() { # id title
  local id="$1" title="$2"
  if [ ! -f "$SPEC" ]; then
    echo "FAIL: $id (exercising Playwright spec is missing: $SPEC)"
    return 1
  fi
  if ! grep -Fq -- "@verify=$id" "$SPEC"; then
    echo "FAIL: $id (no tagged scenario in $SPEC)"
    return 1
  fi
  if ! grep -Fq -- "$title" "$SPEC"; then
    echo "FAIL: $id (no tagged Playwright test '$title' in $SPEC)"
    return 1
  fi
  return 0
}

scenario_job_1_1() {
  local ok=0
  check_need JOB1.1 "$JOBS" '("catalogue", "Catalogue")' 'the Catalogue tab' || ok=1
  check_need JOB1.1 "$JOBS" '("departments", "Departments")' 'the Departments tab' || ok=1
  check_need JOB1.1 "$JOBS" '("releases", "Releases")' 'the Releases tab' || ok=1
  check_need JOB1.1 "$JOBS" '("bindings", "Bindings")' 'the Bindings tab' || ok=1
  check_need JOB1.1 "$JOBS" '("anatomy", "Anatomy")' 'the Anatomy tab' || ok=1
  check_need JOB1.1 "$JOBS" '("legacy-import", "Legacy import")' 'the Legacy import tab' || ok=1
  check_need JOB1.1 "$JOBS" 'use_query_map' 'the tab is URL state' || ok=1
  check_need JOB1.1 "$JOBS" 'data-testid="jobs-department-filter"' 'the department filter' || ok=1
  check_need JOB1.1 "$JOBS" 'jobs-evaluate' 'the job evaluator' || ok=1
  check_need JOB1.1 "$JOBS" 'release_snapshot' 'the anatomy reads the release snapshot' || ok=1
  check_need JOB1.1 "$JOBS" 'data-testid="jobs-anatomy"' 'the anatomy table' || ok=1
  check_need JOB1.1 "$JOBS" '92 historical agent job seeds' 'the legacy tab labels the 92 historical seeds' || ok=1
  check_need JOB1.1 "$JOBS" 'import material' 'the legacy tab labels the snapshot import material' || ok=1
  check_spec JOB1.1 'the anatomy renders the release fields' || ok=1
  return "$ok"
}

fail=0
run() { # id function
  if "$2"; then
    echo "ok: $1"
  else
    fail=1
  fi
}

case "${1:-}" in
  "") run JOB1.1 scenario_job_1_1 ;;
  JOB1.1) run JOB1.1 scenario_job_1_1 ;;
  *)
    echo "usage: web_jobs_depth.sh [JOB1.1]" >&2
    exit 2
    ;;
esac
exit "$fail"
