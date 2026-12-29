#!/usr/bin/env bash
# conveyor — the BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING project's acceptance proof
# harness (T0 remaining delivery, 2026-12-29).
#
# One scenario per project acceptance row in
# acceptance/programme/BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.toml (1):
# BLOG-B-023.1 — the BLOG-B-023 snapshot row is registered as a C-10 project. The scenario runs
# the committed offline audit test (scripts/ci/tests/test_audit_blog_b023.py) by name; the audit
# test proves the A3 plan and the A2 trace matrix register the project (C-10, tranche 0,
# RQ-13, the nine declared outputs, the deliverable, the two work packages) and refuses a plan
# that drops the project, names another capability or tranche, or loses the scenario — plus the
# plan-acceptance evidence of the two work packages and the manifest scope map.
#
# Offline: reads committed files only; no network, no database, no compile.
#
# @verify=BLOG-B-023.1 the BLOG-B-023 snapshot row is registered as a C-10 project
#
# Usage: bash scripts/ci/tests/blog_b023_acceptance_proof.sh [<scenario-id>]
#   an id runs that one scenario; no argument runs all of them.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1 ${2:-}"; }
bad() { echo "FAIL: $1 ${2:-}"; fail=1; }

# id|kind|spec|description
#   unittest spec = <python-test-file>::<Class.method>  (runs the named test by name)
ROWS=(
  "BLOG-B-023.1|unittest|scripts/ci/tests/test_audit_blog_b023.py::RegistrationTests.test_b023_is_registered_as_a_c10_tranche_0_project|the BLOG-B-023 snapshot row is registered as a C-10 project"
)

run_unittest() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local file="${spec%%::*}" test_name="${spec#*::}"
  if [ ! -f "$file" ]; then
    bad "$id" "missing $file"
    return
  fi
  local out rc
  out="$(python3 -I "$file" "$test_name" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id" "python3 -I $file $test_name exited $rc: $(printf '%s' "$out" | tail -1)"
    return
  fi
  ok "$id" "$desc — $file::$test_name passed"
}

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id kind spec desc <<<"$row"
  if [ -z "$only" ] || [ "$only" = "$id" ]; then
    matched=1
    case "$kind" in
      unittest) run_unittest "$id" "$spec" "$desc" ;;
      *) bad "$id" "unknown row kind $kind" ;;
    esac
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "blog_b023_acceptance_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "blog_b023_acceptance_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "blog_b023_acceptance_proof: $only ok"
else
  echo "blog_b023_acceptance_proof: all ${#ROWS[@]} scenarios ok"
fi
