#!/usr/bin/env bash
# web_trace_upload.sh — a failing web run leaves its Playwright evidence (#1993).
#
# @verify=web-trace-on-failure — the `web` workflow uploads `apps/web/test-results/` when the
#   suite fails: the step is conditional on failure, pins the same upload-artifact SHA the other
#   workflows use, names the artifact and ignores an empty directory (a failure before
#   Playwright starts writes nothing). The workflow is actionlint-clean where the lint is
#   installed; the shape is asserted here so a future edit cannot quietly drop the evidence.
#
# Measured 2026-12-09 (run 48326882544): the one full-suite failure left no trace — the job
# uploaded no test-results, so the flake diagnosis returned CANNOT ASSESS.
#
# ⚠️ Negative checks are `if grep; then fail; fi`, never `grep && fail`: under `set -e` the
# `&&` form returns 1 when the grep finds nothing and aborts a green run.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

fail() { echo "FAIL: $*" >&2; exit 1; }

WF=".github/workflows/web.yml"
[ -f "$WF" ] || fail "$WF is missing"

# The upload step's own block: from its `- name:` to the next step at the same indent. A line
# scan, not a YAML library — the repo's data gates stay dependency-free.
step="$(python3 - "$WF" <<'PY'
import sys

lines = open(sys.argv[1], encoding="utf-8").read().splitlines()
steps, current = [], None
for line in lines:
    if line.startswith("      - "):
        if current is not None:
            steps.append(current)
        current = [line]
    elif current is not None:
        current.append(line)
if current is not None:
    steps.append(current)
for candidate in steps:
    text = "\n".join(candidate)
    if "actions/upload-artifact@" in text:
        print(text)
        break
PY
)"
[ -n "$step" ] || fail "$WF carries no actions/upload-artifact step"

grep -qE '^[[:space:]]*if:.*failure\(\)' <<<"$step" \
  || fail "the upload step is not conditional on failure"
if grep -qF 'always()' <<<"$step"; then
  fail "the upload step runs always instead of on failure"
fi
grep -qF 'uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2' <<<"$step" \
  || fail "the upload step does not pin actions/upload-artifact at cf430e03 (v7.0.2)"
grep -qF 'name: web-test-results' <<<"$step" \
  || fail "the upload step does not name the artifact web-test-results"
grep -qF 'path: apps/web/test-results/' <<<"$step" \
  || fail "the upload step does not upload apps/web/test-results/"
grep -qF 'if-no-files-found: ignore' <<<"$step" \
  || fail "the upload step does not set if-no-files-found: ignore"
if grep -qF 'continue-on-error' <<<"$step"; then
  fail "the upload step carries continue-on-error; the job must still fail"
fi

if command -v actionlint >/dev/null 2>&1; then
  actionlint "$WF" || fail "actionlint reported findings in $WF"
else
  # The workflow-lint job in ci-public runs actionlint over every workflow with the pinned
  # release; the static assertions above still stand where the binary is absent.
  echo "web_trace_upload: actionlint is not installed; the static assertions ran" >&2
fi

echo "web_trace_upload: ok"
