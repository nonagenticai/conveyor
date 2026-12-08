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
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"

check() {
  local wf="$1" errors=0 lean_line docs_line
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
  lean_line="$(grep -n 'if \[ "${LEAN_RESULT}"' "$wf" | head -1 | cut -d: -f1 || true)"
  docs_line="$(grep -n 'if \[ "${DOCS_ONLY}" = "true" \]' "$wf" | head -1 | cut -d: -f1 || true)"
  if [ -z "$lean_line" ] || [ -z "$docs_line" ] || [ "$lean_line" -ge "$docs_line" ]; then
    echo "the LEAN_RESULT check is not before the docs-only short-circuit" >&2
    errors=1
  fi
  return "$errors"
}

if [ "${1:-}" = "--self-test" ]; then
  tmp="$(mktemp)"
  trap 'rm -f "$tmp"' EXIT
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
  exit 0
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
