#!/usr/bin/env bash
# The Lean model check is REQUIRED, not merely present (#1756).
#
# `scripts/lean/check-model.sh local` proves the model; this test proves the workflow makes its
# verdict load-bearing: the job exists, the required `checks` aggregate needs it, and the
# LEAN_RESULT branch is read BEFORE the docs-only short-circuit — the model lives under `docs/`,
# so a docs-only PR must not skip it. The job's own install pin and local-mode invocation are
# asserted too, so the job and this test cannot drift apart silently.
#
# Usage: lean_model_workflow.sh [workflow.yml]   (default: this repository's ci-public.yml)
#        lean_model_workflow.sh --self-test      (the checker must refuse a bad workflow)
#
# @verify=lean-ci-local
# @verify=lean-ci-required
# @verify=lean-ci-reproducible
# @verify=LEANSW.1 the repository workflow check passes: LEAN_RESULT is read before the
#                  docs-only short-circuit inside the checks job
# @verify=LEANSW.2 the self-test refuses a checks job that short-circuits docs-only first
# @verify=LEANSW.3 an earlier job's docs-only short-circuit no longer trips the check
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"

check() {
  local wf="$1" errors=0 lean_line docs_line checks_start checks_end
  grep -qE '^  lean-model:$' "$wf" || {
    echo "no lean-model job" >&2
    errors=1
  }
  grep -qE '^    needs: \[.*lean-model' "$wf" || {
    echo "lean-model is not in checks.needs" >&2
    errors=1
  }
  grep -q 'LEAN_RESULT: ${{ needs.lean-model.result }}' "$wf" || {
    echo "the checks aggregate does not read lean-model's result" >&2
    errors=1
  }
  grep -q 'bash scripts/lean/check-model.sh local' "$wf" || {
    echo "the job does not run the local mode" >&2
    errors=1
  }
  grep -q 'leanprover/lean4:v4.30.0-rc2' "$wf" || {
    echo "the prover's toolchain is not pinned" >&2
    errors=1
  }
  # The ordering assertion is about the `checks` job's own script: other jobs carry their own
  # docs-only short-circuits (added by #3284), and a whole-file grep would compare the checks
  # job's LEAN_RESULT read against another job's line. Scope both greps to the checks job block.
  checks_start="$(grep -n '^  checks:$' "$wf" | head -1 | cut -d: -f1 || true)"
  if [ -z "$checks_start" ]; then
    echo "no checks job" >&2
    return 1
  fi
  checks_end="$(awk -v start="$checks_start" 'NR > start && /^  [A-Za-z0-9_-]+:/ { print NR; exit }' "$wf" || true)"
  if [ -z "$checks_end" ]; then
    checks_end=$(( $(wc -l < "$wf") + 1 ))
  fi
  lean_line="$(sed -n "${checks_start},${checks_end}p" "$wf" | grep -n 'if \[ "${LEAN_RESULT}"' | head -1 | cut -d: -f1 || true)"
  docs_line="$(sed -n "${checks_start},${checks_end}p" "$wf" | grep -n 'if \[ "${DOCS_ONLY}" = "true" \]' | head -1 | cut -d: -f1 || true)"
  if [ -z "$lean_line" ] || [ -z "$docs_line" ] || [ "$lean_line" -ge "$docs_line" ]; then
    echo "the LEAN_RESULT check is not before the docs-only short-circuit" >&2
    errors=1
  fi
  return "$errors"
}

if [ "${1:-}" = "--self-test" ]; then
  tmp="$(mktemp)"
  err="$(mktemp)"
  trap 'rm -f "$tmp" "$err"' EXIT
  fail=0

  # LEANSW.1 — the repository workflow itself passes the scoped ordering check.
  if check "$ROOT/.github/workflows/ci-public.yml" 2>"$err"; then
    echo "ok: LEANSW.1 the repository workflow check passes: LEAN_RESULT is read before the docs-only short-circuit inside the checks job"
  else
    echo "FAIL: LEANSW.1 the repository workflow check failed: $(tail -1 "$err")"
    fail=1
  fi

  cat >"$tmp" <<'EOF'
name: ci
jobs:
  checks:
    needs: [classify]
    steps:
      - run: |
          set -euo pipefail
          if [ "${DOCS_ONLY}" = "true" ]; then
            exit 0
          fi
EOF
  if check "$tmp"; then
    echo "self-test: the checker passed a workflow with no Lean gate" >&2
    exit 1
  fi
  echo "self-test: the checker refuses a workflow with no Lean gate"

  # A checks job whose docs-only short-circuit is read BEFORE the LEAN_RESULT gate must fail.
  cat >"$tmp" <<'EOF'
name: ci
jobs:
  lean-model:
    runs-on: ubuntu-latest
    steps:
      - run: bash scripts/lean/check-model.sh local
      - run: echo leanprover/lean4:v4.30.0-rc2
  checks:
    needs: [lean-model]
    env:
      LEAN_RESULT: ${{ needs.lean-model.result }}
    steps:
      - run: |
          set -euo pipefail
          if [ "${DOCS_ONLY}" = "true" ]; then
            exit 0
          fi
          if [ "${LEAN_RESULT}" != "success" ]; then
            exit 1
          fi
EOF
  if check "$tmp" 2>"$err"; then
    echo "FAIL: LEANSW.2 the self-test accepted a checks job that short-circuits docs-only before the LEAN_RESULT read"
    fail=1
  else
    echo "ok: LEANSW.2 the self-test refuses a checks job that short-circuits docs-only before the LEAN_RESULT read"
  fi

  # An earlier job's docs-only short-circuit must not mask the checks job's own order.
  cat >"$tmp" <<'EOF'
name: ci
jobs:
  lean-model:
    runs-on: ubuntu-latest
    steps:
      - run: bash scripts/lean/check-model.sh local
      - run: echo leanprover/lean4:v4.30.0-rc2
  docs-helper:
    steps:
      - run: |
          if [ "${DOCS_ONLY}" = "true" ]; then
            exit 0
          fi
  checks:
    needs: [lean-model]
    env:
      LEAN_RESULT: ${{ needs.lean-model.result }}
    steps:
      - run: |
          set -euo pipefail
          if [ "${LEAN_RESULT}" != "success" ]; then
            exit 1
          fi
          if [ "${DOCS_ONLY}" = "true" ]; then
            exit 0
          fi
EOF
  if check "$tmp" 2>"$err"; then
    echo "ok: LEANSW.3 an earlier job's docs-only short-circuit does not trip the checks job ordering check"
  else
    echo "FAIL: LEANSW.3 the self-test failed on an earlier job's docs-only short-circuit: $(tail -1 "$err")"
    fail=1
  fi
  exit "$fail"
fi

check "${1:-$ROOT/.github/workflows/ci-public.yml}"
echo "lean-model workflow: the job is wired and required before the docs-only short-circuit"

# The lean-model job has a Lean binary, so this test also executes the local mode the job runs;
# a developer without Lean still gets the wiring half. The digest is the reproducible identity
# the job log carries.
if command -v "${LEAN:-lean}" >/dev/null 2>&1; then
  bash "$ROOT/scripts/lean/check-model.sh" local
  sha256sum "$ROOT/docs/spec/lean/DeliveryModel.lean"
else
  echo "lean-model workflow: no Lean binary here; the local mode runs in the lean-model job"
fi
