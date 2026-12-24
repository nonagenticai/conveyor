#!/usr/bin/env bash
# workflow_gates.sh — the offline fixture harness for the workflow gate inventory (#3251).
#
# Usage:
#   bash scripts/ci/tests/workflow_gates.sh               # all ids
#   bash scripts/ci/tests/workflow_gates.sh all
#   bash scripts/ci/tests/workflow_gates.sh CIGATE.1
#   bash scripts/ci/tests/workflow_gates.sh CIGATE.2
#   bash scripts/ci/tests/workflow_gates.sh CIGATE.3
#   bash scripts/ci/tests/workflow_gates.sh CIGATE.4
#
# Every id runs `scripts/ci/check-workflow-gates.py` against a throwaway fixture tree: no
# network, no GitHub call, no git write. Each id prints `ok: <id>` or `FAIL: <id>` and the
# script exits non-zero unless every requested id passed.
#
# @verify=CIGATE.1
# @verify=CIGATE.2
# @verify=CIGATE.3
# @verify=CIGATE.4
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT" || exit 1

CHECK="$ROOT/scripts/ci/check-workflow-gates.py"

new_fixture() {
  local dir
  dir="$(mktemp -d "${TMPDIR:-/tmp}/workflow-gates.XXXXXX")"
  mkdir -p "$dir/scripts/ci" "$dir/.github/workflows"
  printf '%s\n' "$dir"
}

write_valid_fixture() {
  local dir="$1"
  cat >"$dir/.github/workflows/ci-public.yml" <<'YML'
name: ci
on:
  pull_request:
  merge_group:
  push:
    branches: [main]
jobs:
  classify:
    runs-on: ubuntu-latest
    steps:
      - run: echo classify
  checks-fast:
    runs-on: ubuntu-latest
    steps:
      - run: echo fast
  package:
    runs-on: ubuntu-latest
    steps:
      - run: echo package
  checks:
    needs: [classify, checks-fast, package]
    runs-on: ubuntu-latest
    steps:
      - run: echo aggregate
YML
  cat >"$dir/.github/workflows/walk.yml" <<'YML'
name: walk
on:
  pull_request:
  merge_group:
jobs:
  walk-gate:
    runs-on: ubuntu-latest
    steps:
      - run: echo walk
YML
  cat >"$dir/.github/workflows/pr-only.yml" <<'YML'
name: pr-only
on:
  pull_request:
    paths: ['docs/**']
jobs:
  lint:
    runs-on: ubuntu-latest
    steps:
      - run: echo lint
YML
  cat >"$dir/.github/workflows/nightly.yml" <<'YML'
name: nightly
on:
  schedule:
    - cron: '0 3 * * *'
jobs:
  nightly:
    runs-on: ubuntu-latest
    steps:
      - run: echo nightly
YML
  cat >"$dir/scripts/ci/workflow_gates.json" <<'JSON'
{
  "schema": "conveyor.workflow-gates/1",
  "workflows": {
    "ci-public.yml": {
      "class": "required-gate",
      "reason": "Fixture gating workflow with a checks aggregator.",
      "required_contexts": ["checks", "checks-fast", "package"],
      "aggregator": {
        "job": "checks",
        "standalone_contexts": ["checks"]
      }
    },
    "walk.yml": {
      "class": "required-gate",
      "reason": "Fixture gating workflow providing walk-gate.",
      "required_contexts": ["walk-gate"]
    },
    "pr-only.yml": {
      "class": "pr-path-non-required",
      "reason": "Fixture PR-path workflow that is not a required context.",
      "required_contexts": []
    },
    "nightly.yml": {
      "class": "non-pr-event",
      "reason": "Fixture scheduled workflow with no PR trigger.",
      "required_contexts": []
    }
  }
}
JSON
}

cigate_1() {
  local dir out rc dir2 out2 rc2
  dir="$(new_fixture)"
  cat >"$dir/.github/workflows/gates.yml" <<'YML'
name: gates
on:
  pull_request:
jobs:
  gate:
    runs-on: ubuntu-latest
    steps:
      - run: echo gate
YML
  cat >"$dir/.github/workflows/extra.yml" <<'YML'
name: extra
on:
  push:
    branches: [main]
jobs:
  other:
    runs-on: ubuntu-latest
    steps:
      - run: echo other
YML
  cat >"$dir/scripts/ci/workflow_gates.json" <<'JSON'
{
  "schema": "conveyor.workflow-gates/1",
  "workflows": {
    "gates.yml": {
      "class": "required-gate",
      "reason": "Fixture workflow providing the gate context.",
      "required_contexts": ["gate"]
    }
  }
}
JSON
  rc=0
  out="$(python3 -I "$CHECK" --check --root "$dir" 2>&1)" || rc=$?
  rm -rf "$dir"

  # Also prove the other direction: an inventory entry naming a missing workflow file fails.
  dir2="$(new_fixture)"
  cat >"$dir2/.github/workflows/gates.yml" <<'YML'
name: gates
on:
  pull_request:
jobs:
  gate:
    runs-on: ubuntu-latest
    steps:
      - run: echo gate
YML
  cat >"$dir2/scripts/ci/workflow_gates.json" <<'JSON'
{
  "schema": "conveyor.workflow-gates/1",
  "workflows": {
    "gates.yml": {
      "class": "required-gate",
      "reason": "Fixture workflow providing the gate context.",
      "required_contexts": ["gate"]
    },
    "missing.yml": {
      "class": "non-pr-event",
      "reason": "Fixture entry with no workflow file.",
      "required_contexts": []
    }
  }
}
JSON
  rc2=0
  out2="$(python3 -I "$CHECK" --check --root "$dir2" 2>&1)" || rc2=$?
  rm -rf "$dir2"

  if [ "$rc" -ne 0 ] && [[ "$out" == *"extra.yml"* ]] \
     && [ "$rc2" -ne 0 ] && [[ "$out2" == *"missing.yml"* ]]; then
    echo "ok: CIGATE.1 an unclassified workflow file fails the check and is named"
  else
    echo "FAIL: CIGATE.1 an unclassified workflow file must fail and be named (rc=$rc rc2=$rc2)"
    echo "$out" >&2
    echo "$out2" >&2
    return 1
  fi
}

cigate_2() {
  local dir out rc
  dir="$(new_fixture)"
  write_valid_fixture "$dir"
  rc=0
  out="$(python3 -I "$CHECK" --check --root "$dir" 2>&1)" || rc=$?
  rm -rf "$dir"
  if [ "$rc" -eq 0 ]; then
    echo "ok: CIGATE.2 a complete inventory passes and each gating workflow names its required contexts"
  else
    echo "FAIL: CIGATE.2 a complete fixture inventory must pass (rc=$rc)"
    echo "$out" >&2
    return 1
  fi
}

cigate_3() {
  local dir out rc dir2 out2 rc2
  dir="$(new_fixture)"
  cat >"$dir/.github/workflows/gates.yml" <<'YML'
name: gates
on:
  pull_request:
jobs:
  real-gate:
    runs-on: ubuntu-latest
    steps:
      - run: echo gate
YML
  cat >"$dir/scripts/ci/workflow_gates.json" <<'JSON'
{
  "schema": "conveyor.workflow-gates/1",
  "workflows": {
    "gates.yml": {
      "class": "required-gate",
      "reason": "Fixture inventory declaring a context no job defines.",
      "required_contexts": ["ghost-gate"]
    }
  }
}
JSON
  rc=0
  out="$(python3 -I "$CHECK" --check --root "$dir" 2>&1)" || rc=$?
  rm -rf "$dir"

  # A declared required context missing from the checks aggregator needs also fails.
  dir2="$(new_fixture)"
  cat >"$dir2/.github/workflows/ci-public.yml" <<'YML'
name: ci
on:
  pull_request:
jobs:
  classify:
    runs-on: ubuntu-latest
    steps:
      - run: echo classify
  fast:
    runs-on: ubuntu-latest
    steps:
      - run: echo fast
  checks:
    needs: [classify]
    runs-on: ubuntu-latest
    steps:
      - run: echo aggregate
YML
  cat >"$dir2/scripts/ci/workflow_gates.json" <<'JSON'
{
  "schema": "conveyor.workflow-gates/1",
  "workflows": {
    "ci-public.yml": {
      "class": "required-gate",
      "reason": "Fixture aggregator missing a required context from needs.",
      "required_contexts": ["checks", "fast"],
      "aggregator": {
        "job": "checks",
        "standalone_contexts": ["checks"]
      }
    }
  }
}
JSON
  rc2=0
  out2="$(python3 -I "$CHECK" --check --root "$dir2" 2>&1)" || rc2=$?
  rm -rf "$dir2"

  if [ "$rc" -ne 0 ] && [[ "$out" == *"gates.yml"* ]] && [[ "$out" == *"ghost-gate"* ]] \
     && [ "$rc2" -ne 0 ] && [[ "$out2" == *"ci-public.yml"* ]] && [[ "$out2" == *"fast"* ]]; then
    echo "ok: CIGATE.3 a required-gate entry whose context is not a job in its workflow fails"
  else
    echo "FAIL: CIGATE.3 a missing required-context job must fail and be named (rc=$rc rc2=$rc2)"
    echo "$out" >&2
    echo "$out2" >&2
    return 1
  fi
}

cigate_4() {
  local dir out rc bin marker
  dir="$(new_fixture)"
  write_valid_fixture "$dir"
  bin="$dir/bin"
  marker="$dir/gh-called"
  mkdir -p "$bin"
  cat >"$bin/gh" <<SH
#!/usr/bin/env bash
echo called >"$marker"
exit 99
SH
  chmod +x "$bin/gh"
  rc=0
  out="$(PATH="$bin:$PATH" python3 -I "$CHECK" --print-required checks --root "$dir" 2>&1)" || rc=$?
  local called=0
  if [ -e "$marker" ]; then
    called=1
  fi
  rm -rf "$dir"
  if [ "$rc" -eq 0 ] && [[ "$out" == *"gh api"* ]] \
     && [[ "$out" == *"required_status_checks"* ]] \
     && [[ "$out" == *"contexts[]=checks"* ]] \
     && [ "$called" -eq 0 ]; then
    echo "ok: CIGATE.4 --print-required emits the required-check command without calling GitHub"
  else
    echo "FAIL: CIGATE.4 --print-required must emit the command and perform no GitHub call (rc=$rc called=$called)"
    echo "$out" >&2
    return 1
  fi
}

run_id() {
  case "$1" in
    CIGATE.1) cigate_1 ;;
    CIGATE.2) cigate_2 ;;
    CIGATE.3) cigate_3 ;;
    CIGATE.4) cigate_4 ;;
    *) echo "FAIL: $1 — unknown scenario (expected CIGATE.1..CIGATE.4 or all)"; return 2 ;;
  esac
}

status=0
if [ "$#" -eq 0 ]; then
  set -- all
fi
for id in "$@"; do
  case "$id" in
    all)
      cigate_1 || status=1
      cigate_2 || status=1
      cigate_3 || status=1
      cigate_4 || status=1
      if out="$(python3 -I "$CHECK" --check --root "$ROOT" 2>&1)"; then
        echo "ok: workflow-gates real-tree inventory matches every workflow file"
      else
        echo "FAIL: workflow-gates real-tree inventory check failed"
        echo "$out" >&2
        status=1
      fi
      ;;
    *)
      run_id "$id" || status=1
      ;;
  esac
done
exit "$status"
