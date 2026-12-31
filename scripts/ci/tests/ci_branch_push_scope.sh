#!/usr/bin/env bash
# ci_branch_push_scope.sh — conveyor#4580 branch-push trigger scope harness.
#
# The heavy proof and bevy suites no longer run on every issue-branch push:
#   PSCOPE.1  proof.yml has no push trigger; pull_request (path-filtered) and
#             workflow_dispatch remain; the proof job steps and the inventory
#             reason are intact.
#   PSCOPE.2  bevy.yml has no push trigger; pull_request is path-filtered to the
#             game inputs (no web/**); workflow_dispatch and the native/wasm/e2e
#             job wiring remain.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/ci_branch_push_scope.sh PSCOPE.1
#   bash scripts/ci/tests/ci_branch_push_scope.sh PSCOPE.2
#   bash scripts/ci/tests/ci_branch_push_scope.sh all
#
# Offline, read-only: inspects the committed workflow, inventory and test files.
# Delivery-contract @verify binding (pr_contract reads these literal ids):
# @verify=PSCOPE.1
# @verify=PSCOPE.2
set -uo pipefail

cd "$(git rev-parse --show-toplevel)" || exit 2

want="${1:-all}"
case "$want" in
  all|PSCOPE.1|PSCOPE.2) ;;
  *)
    echo "usage: bash scripts/ci/tests/ci_branch_push_scope.sh [PSCOPE.1|PSCOPE.2|all]" >&2
    exit 2
    ;;
esac

PROOF_WF=.github/workflows/proof.yml
BEVY_WF=.github/workflows/bevy.yml
GATES=scripts/ci/workflow_gates.json

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok: %s\n' "$1"; }
bad() { fail=$((fail + 1)); printf 'FAIL: %s\n' "$1" >&2; }

# The top-level `on:` trigger block of a workflow.
on_block() {
  awk '
    /^on:[[:space:]]*$/ { inside = 1; next }
    inside && /^[^[:space:]#]/ { inside = 0 }
    inside { print }
  ' "$1"
}

# One trigger mapping inside `on:` (e.g. pull_request, workflow_dispatch, push).
trigger_block() { # <trigger> <workflow>
  awk -v want="^  $1:" '
    $0 ~ want { inside = 1; print; next }
    inside && /^  [A-Za-z_][A-Za-z0-9_-]*:/ { inside = 0 }
    inside { print }
  ' "$2"
}

# The body of a job at the workflow's job indent: from `  <name>:` to the next `  <job>:`.
job_block() { # <job> <workflow>
  awk -v want="  $1:" '
    $0 == want { inside = 1; next }
    inside && /^  [A-Za-z0-9_-]+:$/ { inside = 0 }
    inside { print }
  ' "$2"
}

gates_reason() { # <workflow.yml>
  python3 -I - "$1" <<'PY'
import json, sys
entry = json.load(open("scripts/ci/workflow_gates.json", encoding="utf-8"))["workflows"].get(sys.argv[1], {})
print(entry.get("reason", ""))
PY
}

gates_field() { # <workflow.yml> <field>
  python3 -I - "$1" "$2" <<'PY'
import json, sys
entry = json.load(open("scripts/ci/workflow_gates.json", encoding="utf-8"))["workflows"].get(sys.argv[1], {})
value = entry.get(sys.argv[2], "")
print(json.dumps(value) if isinstance(value, (list, dict)) else value)
PY
}

# ── PSCOPE.1 — proof.yml has no push trigger and keeps PR filter + steps ────────────────────
if [ "$want" = all ] || [ "$want" = PSCOPE.1 ]; then
  f=0
  if [ ! -f "$PROOF_WF" ]; then
    echo "FAIL: $PROOF_WF is missing" >&2; f=1
  fi
  proof_on="$(on_block "$PROOF_WF")"
  if grep -qE '^  push:' <<<"$proof_on"; then
    echo "FAIL: proof.yml still has a top-level push trigger under on:" >&2; f=1
  fi
  proof_pr="$(trigger_block pull_request "$PROOF_WF")"
  if [ -z "$proof_pr" ]; then
    echo "FAIL: proof.yml lost its pull_request trigger" >&2; f=1
  else
    grep -qE '^    paths:' <<<"$proof_pr" || {
      echo "FAIL: proof.yml pull_request trigger lost its paths filter" >&2; f=1
    }
    for pat in "'proof/**'" "'crates/spec-ir/**'" "'Cargo.toml'" "'Cargo.lock'" "'.github/workflows/proof.yml'"; do
      grep -qF -- "$pat" <<<"$proof_pr" || {
        echo "FAIL: proof.yml pull_request path filter lacks $pat" >&2; f=1
      }
    done
  fi
  if ! grep -qE '^  workflow_dispatch:' <<<"$proof_on"; then
    echo "FAIL: proof.yml lost its workflow_dispatch trigger" >&2; f=1
  fi
  proof_job="$(job_block proof "$PROOF_WF")"
  if [ -z "$proof_job" ]; then
    echo "FAIL: proof.yml lost the proof job" >&2; f=1
  else
    for cmd in \
      'cargo run --locked -p conveyor-spec-ir -- build --check' \
      'cargo run --locked -p conveyor-spec-ir -- emit-lean --check' \
      'cargo run --locked -p conveyor-spec-ir -- contracts --check' \
      'bash proof/scripts/build.sh' \
      'bash proof/scripts/check.sh' \
      'bash proof/scripts/negative-control.sh' \
      'bash proof/scripts/mutation-check.sh' \
      'bash scripts/ci/tests/proof_bridge.sh'; do
      grep -qF -- "$cmd" <<<"$proof_job" || {
        echo "FAIL: proof job lost step command: $cmd" >&2; f=1
      }
    done
  fi
  fresh_job="$(job_block freshness "$PROOF_WF")"
  if [ -z "$fresh_job" ]; then
    echo "FAIL: proof.yml lost the freshness job" >&2; f=1
  elif ! grep -qF "if: \${{ github.event_name == 'pull_request' }}" <<<"$fresh_job"; then
    echo "FAIL: freshness job no longer gates on pull_request" >&2; f=1
  fi
  if ! grep -qF 'needs: [freshness]' <<<"$proof_job"; then
    echo "FAIL: proof job no longer needs freshness" >&2; f=1
  fi
  reason="$(gates_reason proof.yml)"
  for word in pull_request workflow_dispatch; do
    grep -qF -- "$word" <<<"$reason" || {
      echo "FAIL: workflow_gates.json proof.yml reason does not name $word: $reason" >&2; f=1
    }
  done
  if grep -Eq 'issue/\*\*|lane/\*\*|slice/\*\*|branch push|\bpush\b' <<<"$reason"; then
    echo "FAIL: workflow_gates.json proof.yml reason still describes a branch push: $reason" >&2; f=1
  fi
  if [ "$(gates_field proof.yml class)" != "pr-path-non-required" ]; then
    echo "FAIL: workflow_gates.json proof.yml class changed" >&2; f=1
  fi
  if [ "$(gates_field proof.yml required_contexts)" != "[]" ]; then
    echo "FAIL: workflow_gates.json proof.yml must keep required_contexts []" >&2; f=1
  fi
  if ! python3 -I scripts/ci/check-workflow-gates.py --check >/dev/null; then
    echo "FAIL: check-workflow-gates.py --check failed for proof.yml" >&2; f=1
  fi
  if [ "$f" -eq 0 ]; then
    ok PSCOPE.1
  else
    bad "PSCOPE.1 proof.yml trigger scope is wrong"
  fi
fi

# ── PSCOPE.2 — bevy.yml has no push trigger and keeps game PR filter + job shape ────────────
if [ "$want" = all ] || [ "$want" = PSCOPE.2 ]; then
  f=0
  if [ ! -f "$BEVY_WF" ]; then
    echo "FAIL: $BEVY_WF is missing" >&2; f=1
  fi
  bevy_on="$(on_block "$BEVY_WF")"
  if grep -qE '^  push:' <<<"$bevy_on"; then
    echo "FAIL: bevy.yml still has a top-level push trigger under on:" >&2; f=1
  fi
  bevy_pr="$(trigger_block pull_request "$BEVY_WF")"
  if [ -z "$bevy_pr" ]; then
    echo "FAIL: bevy.yml lost its pull_request trigger" >&2; f=1
  else
    for pat in '"crates/walk-game/**"' '"crates/walk-world/**"' '"web/pkg/**"' \
               '"scripts/ci/strip-wasm.py"' '"scripts/ci/tests/walk_game_e2e.sh"' \
               '".github/workflows/bevy.yml"'; do
      grep -qF -- "$pat" <<<"$bevy_pr" || {
        echo "FAIL: bevy.yml pull_request path filter lacks $pat" >&2; f=1
      }
    done
    if grep -Eq '^[[:space:]]*-[[:space:]]*"?web/\*\*"?' <<<"$bevy_pr"; then
      echo "FAIL: bevy.yml pull_request path filter still names web/**" >&2; f=1
    fi
  fi
  bevy_dispatch="$(trigger_block workflow_dispatch "$BEVY_WF")"
  if [ -z "$bevy_dispatch" ]; then
    echo "FAIL: bevy.yml lost its workflow_dispatch trigger" >&2; f=1
  else
    for inp in e2e_grep e2e_measure e2e_profile e2e_project; do
      grep -qF -- "      $inp:" <<<"$bevy_dispatch" || {
        echo "FAIL: bevy.yml workflow_dispatch input lost: $inp" >&2; f=1
      }
    done
  fi
  native_job="$(job_block native "$BEVY_WF")"
  wasm_job="$(job_block wasm "$BEVY_WF")"
  e2e_job="$(job_block e2e "$BEVY_WF")"
  for pair in "native:$native_job" "wasm:$wasm_job" "e2e:$e2e_job"; do
    if [ -z "${pair#*:}" ]; then
      echo "FAIL: bevy.yml lost the ${pair%%:*} job" >&2; f=1
    fi
  done
  grep -qF -- 'bash scripts/ci/tests/walk_game_e2e.sh' <<<"$native_job" || {
    echo "FAIL: bevy native job no longer runs walk_game_e2e.sh" >&2; f=1
  }
  grep -qF -- 'name: walk-game-wasm' <<<"$wasm_job" || {
    echo "FAIL: bevy wasm job no longer uploads walk-game-wasm" >&2; f=1
  }
  for needle in 'needs: wasm' 'name: walk-game-wasm' 'npm run e2e' "inputs.e2e_profile || 'smoke'"; do
    grep -qF -- "$needle" <<<"$e2e_job" || {
      echo "FAIL: bevy e2e job lost: $needle" >&2; f=1
    }
  done
  reason="$(gates_reason bevy.yml)"
  for word in pull_request workflow_dispatch; do
    grep -qF -- "$word" <<<"$reason" || {
      echo "FAIL: workflow_gates.json bevy.yml reason does not name $word: $reason" >&2; f=1
    }
  done
  if grep -Eq 'issue/\*\*|bevy/\*\*|\bpush(es)?\b' <<<"$reason"; then
    echo "FAIL: workflow_gates.json bevy.yml reason still describes a branch push: $reason" >&2; f=1
  fi
  if [ "$(gates_field bevy.yml class)" != "pr-path-non-required" ]; then
    echo "FAIL: workflow_gates.json bevy.yml class changed" >&2; f=1
  fi
  if [ "$(gates_field bevy.yml required_contexts)" != "[]" ]; then
    echo "FAIL: workflow_gates.json bevy.yml must keep required_contexts []" >&2; f=1
  fi
  e2e_out="$(bash scripts/ci/tests/walk_game_e2e.sh all 2>&1)"
  e2e_rc=$?
  if [ "$e2e_rc" -ne 0 ]; then
    echo "FAIL: walk_game_e2e.sh all exited $e2e_rc" >&2
    printf '%s\n' "$e2e_out" | grep -E '^FAIL:' >&2 || true
    f=1
  fi
  if ! python3 -I scripts/ci/check-workflow-gates.py --check >/dev/null; then
    echo "FAIL: check-workflow-gates.py --check failed for bevy.yml" >&2; f=1
  fi
  if [ "$f" -eq 0 ]; then
    ok PSCOPE.2
  else
    bad "PSCOPE.2 bevy.yml trigger scope is wrong"
  fi
fi

if [ "$want" = all ]; then
  echo "ci_branch_push_scope: $pass passed, $fail failed"
fi
[ "$fail" -eq 0 ]
