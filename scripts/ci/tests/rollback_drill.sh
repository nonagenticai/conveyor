#!/usr/bin/env bash
# rollback_drill.sh — validates a recorded rollback-drill receipt (REL.8, #2115 P4.2).
#
#   bash scripts/ci/tests/rollback_drill.sh [--self-test | <receipt.md>]
#
# With no argument the newest receipt matching `docs/evidence/*rollback*drill*.md` is validated.
# The live drill is deployment-gated: it needs a disposable tenant and a destructive migration
# card on the deployed runtime. With no receipt recorded the gate prints that prerequisite and
# exits 2 (residual) — never 0. A receipt that exists but is short exits 1, naming the problem.
#
# A complete receipt records:
#   Duration <= 15 min; the applier is the deployment repository through GitOps (not conveyor's
#   applier); a destructive migration boundary live run beside its refusal test; and the
#   budget-binding decision — tenant-default with programme and job overrides and recorded
#   defaults. The gate reads the decision from `docs/decisions/0032-budget-binding.md`.
#
# @verify=REL.8 — the rollback runs through the deployment applier within the 15-minute budget,
# the destructive migration boundary is exercised beside its refusal test, and the budget
# binding's scope and defaults are recorded.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

ADR=docs/decisions/0032-budget-binding.md
BUDGET_SECONDS=900

section() { # section FILE HEADING-REGEX — body lines until the next '## ' heading
  awk -v h="$2" '$0 ~ h { on = 1; next } /^## / { if (on) exit } on { print }' "$1"
}

duration_seconds() { # duration_seconds LINE — print seconds, empty when unparseable
  local line=$1 mins secs
  mins=$(printf '%s\n' "$line" | grep -oE '[0-9]+[[:space:]]*(m|min)' | grep -oE '[0-9]+' | head -1 || true)
  secs=$(printf '%s\n' "$line" | grep -oE '[0-9]+[[:space:]]*(s|sec)' | grep -oE '[0-9]+' | head -1 || true)
  if [ -z "$mins" ] && [ -z "$secs" ]; then
    printf '%s\n' "$line" | grep -oE '[0-9]+' | head -1 || true
    return 0
  fi
  printf '%s\n' "$(( ${mins:-0} * 60 + ${secs:-0} ))"
}

validate() { # validate FILE — exit 0 when the receipt is complete, 1 otherwise
  local file=$1 rc=0 body line secs

  # the decision this gate binds to must be recorded first
  if [ ! -s "$ADR" ]; then
    echo "FAIL: budget-binding decision missing: $ADR" >&2
    rc=1
  else
    for token in 'tenant-default' 'programme' 'job' 'default'; do
      if ! grep -qi "$token" "$ADR"; then
        echo "FAIL: $ADR does not record the $token binding/default" >&2
        rc=1
      fi
    done
  fi

  if [ ! -s "$file" ]; then
    echo "FAIL: rollback-drill receipt missing or empty: $file" >&2
    return 1
  fi

  # the drill duration, within the 15-minute budget
  line=$(grep -m1 -E '^Duration:' "$file" || true)
  if [ -z "$line" ]; then
    echo "FAIL: receipt records no Duration line" >&2
    rc=1
  else
    secs=$(duration_seconds "$line")
    if [ -z "$secs" ]; then
      echo "FAIL: receipt Duration is unparseable: $line" >&2
      rc=1
    elif [ "$secs" -gt "$BUDGET_SECONDS" ]; then
      echo "FAIL: rollback drill took ${secs}s, over the 15-minute budget (${BUDGET_SECONDS}s)" >&2
      rc=1
    fi
  fi

  # the applier path: the deployment repository through GitOps, not conveyor's applier
  if ! grep -qE '^## Applier' "$file"; then
    echo "FAIL: missing section: Applier" >&2
    rc=1
  else
    body=$(section "$file" '^## Applier')
    if ! printf '%s\n' "$body" | grep -qi 'deployment' \
       || ! printf '%s\n' "$body" | grep -qiE 'gitops|flux|kustomization|reconcile'; then
      echo "FAIL: section Applier does not record the deployment repository through GitOps" >&2
      rc=1
    fi
  fi

  # the destructive migration boundary, exercised live beside its refusal test
  if ! grep -qE '^## Destructive migration boundary' "$file"; then
    echo "FAIL: missing section: Destructive migration boundary" >&2
    rc=1
  else
    body=$(section "$file" '^## Destructive migration boundary')
    if ! printf '%s\n' "$body" | grep -qE '^Destructive migration:.+'; then
      echo "FAIL: section Destructive migration boundary records no destructive migration" >&2
      rc=1
    fi
    if ! printf '%s\n' "$body" | grep -qE '^Refusal test:.+'; then
      echo "FAIL: section Destructive migration boundary records no refusal test beside it" >&2
      rc=1
    fi
  fi

  # the budget binding: tenant default, programme and job overrides, defaults recorded
  if ! grep -qE '^## Budget binding' "$file"; then
    echo "FAIL: missing section: Budget binding" >&2
    rc=1
  else
    body=$(section "$file" '^## Budget binding')
    if ! printf '%s\n' "$body" | grep -qE 'tenant-default'; then
      echo "FAIL: section Budget binding does not record the tenant-default binding" >&2
      rc=1
    fi
    if ! printf '%s\n' "$body" | grep -qi 'programme override' \
       || ! printf '%s\n' "$body" | grep -qi 'job override'; then
      echo "FAIL: section Budget binding does not record the programme and job overrides" >&2
      rc=1
    fi
    if ! printf '%s\n' "$body" | grep -qi 'tenant default' \
       || ! printf '%s\n' "$body" | grep -qiE 'per-binding defaults|binding defaults'; then
      echo "FAIL: section Budget binding does not record the tenant default and per-binding defaults" >&2
      rc=1
    fi
    if ! printf '%s\n' "$body" | grep -qF 'ADR 0029'; then
      echo "FAIL: section Budget binding does not cite ADR 0029" >&2
      rc=1
    fi
  fi

  return "$rc"
}

if [ "${1:-}" = "--self-test" ]; then
  fix=scripts/ci/tests/fixtures/rollback_drill
  st=0
  out=""; rc=0
  out=$(validate "$fix/complete.md" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "FAIL: self-test: the complete fixture was refused: $out" >&2
    st=1
  else
    echo "ok: self-test: a complete receipt passes"
  fi
  out=""; rc=0
  out=$(validate "$fix/over-budget.md" 2>&1) || rc=$?
  if [ "$rc" -ne 1 ]; then
    echo "FAIL: self-test: the over-budget receipt must be refused with exit 1 (got $rc)" >&2
    st=1
  elif ! printf '%s\n' "$out" | grep -q 'over the 15-minute budget'; then
    echo "FAIL: self-test: the over-budget receipt is refused for the wrong reason: $out" >&2
    st=1
  else
    echo "ok: self-test: a drill over the 15-minute budget is refused"
  fi
  out=""; rc=0
  out=$(validate "$fix/no-refusal.md" 2>&1) || rc=$?
  if [ "$rc" -ne 1 ]; then
    echo "FAIL: self-test: the receipt with no refusal test must be refused with exit 1 (got $rc)" >&2
    st=1
  elif ! printf '%s\n' "$out" | grep -q 'records no refusal test beside it'; then
    echo "FAIL: self-test: the no-refusal receipt is refused for the wrong reason: $out" >&2
    st=1
  else
    echo "ok: self-test: a destructive boundary with no refusal test beside it is refused"
  fi
  if [ "$st" -ne 0 ]; then
    exit 1
  fi
  echo "rollback_drill: self-test ok"
  exit 0
fi

receipt="${1:-}"
if [ -z "$receipt" ]; then
  matches=$(find docs/evidence -maxdepth 1 -type f -iname '*rollback*drill*.md' 2>/dev/null || true)
  if [ -n "$matches" ]; then
    # shellcheck disable=SC2086
    receipt=$(ls -1t $matches | head -1)
  fi
fi

if [ -z "$receipt" ]; then
  cat >&2 <<'EOF'
RESIDUAL (exit 2): no rollback-drill receipt is recorded.
Deployment prerequisite: the drill runs on the deployed runtime with a disposable tenant and a
destructive migration card — the rollback through the deployment repository and GitOps (within
15 minutes), the destructive boundary beside its refusal test, and the budget binding recorded
per ADR 0029. Record the receipt under docs/evidence/ (name it *rollback*drill*.md) and re-run
this gate.
EOF
  exit 2
fi

if validate "$receipt"; then
  echo "rollback_drill: ok ($receipt)"
else
  exit 1
fi
