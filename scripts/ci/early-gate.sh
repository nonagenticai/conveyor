#!/usr/bin/env bash
# early-gate.sh — cheap, offline, non-compiling static checks for the pre-commit hook.
#
#   bash scripts/ci/early-gate.sh
#   bash scripts/ci/early-gate.sh --self-test
#
# Never compiles, touches the network or starts a browser; it takes several seconds, and the
# wall time varies with machine load:
#   - bash -n over scripts/ci/*.sh
#   - ast.parse over scripts/ci/**/*.py (no __pycache__ written)
#   - actionlint over .github/workflows/*.yml|*.yaml when actionlint is installed (SKIP otherwise)
#   - the preflight reusable-workflow SHA pin against scripts/ci/workflow-pins.json
#   - the offline fixtures merge_proven.sh, commit_msg_signoff.sh, board.sh, lane_truth.sh,
#     install_hooks.sh, hook_lib_link.sh, install_hooks_libs.sh, push_check.sh,
#     principles (check-principles), gate_remediation_wiring.sh and the
#     push-range hook suite (.claude/hooks/tests/test-unfinished-push-range.py)
#
# Prints ok: <check>, FAIL: <check> and SKIP: <check> (missing optional tool, exit 0).
# Exit 0 = every enabled check passed; 1 = a check ran and failed; 2 = bad usage.
set -euo pipefail

# Git passes GIT_DIR/GIT_INDEX_FILE pointing at this checkout's gitdir to hooks. The fixture
# scripts below create throwaway repositories; an inherited GIT_DIR would redirect their git
# commands into the real checkout (and write its config). Clear the hook-injected variables so
# each nested repository discovers its own.
unset GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE GIT_COMMON_DIR GIT_PREFIX

self_test() {
  SELF_TEST_TMP="$(mktemp -d "${TMPDIR:-/tmp}/early-gate-selftest.XXXXXX")"
  # shellcheck disable=SC2064 # expand now: SELF_TEST_TMP is global for the EXIT trap
  trap "rm -rf '$SELF_TEST_TMP'" EXIT

  self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
  repo_dir="$(cd "$(dirname "$0")/../.." && pwd)"
  tmp="$SELF_TEST_TMP"
  st_fail=0
  st_ok() { printf 'ok: self-test %s\n' "$1"; }
  st_bad() { printf 'FAIL: self-test %s\n' "$1"; st_fail=1; }
  has() {
    case "$1" in
      *"$2"*) return 0 ;;
      *) return 1 ;;
    esac
  }

  # Git exports GIT_DIR and friends to hooks; the throwaway repo and its nested runs
  # must not inherit them or they target the real checkout's .git (measured 2026-12-17).
  clean_git_env() {
    env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR \
        -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES "$@"
  }

  clean_git_env git -C "$tmp" init -q
  mkdir -p "$tmp/scripts/ci/tests" "$tmp/.github/workflows"

  write_ok_sh() {
    cat >"$tmp/scripts/ci/ok.sh" <<'SH'
#!/usr/bin/env bash
echo ok
SH
  }
  write_ok_py() {
    cat >"$tmp/scripts/ci/ok.py" <<'PY'
print("ok")
PY
  }
  write_clean_fixtures() {
    for fx in merge_proven commit_msg_signoff board lane_truth install_hooks hook_lib_link install_hooks_libs push_check gate_remediation_wiring; do
      cat >"$tmp/scripts/ci/tests/$fx.sh" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
echo "ok: fixture stub"
SH
    done
    cat >"$tmp/scripts/ci/tests/check-principles.sh" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
echo "ok: fixture stub"
SH
    mkdir -p "$tmp/.claude/hooks/tests"
    cat >"$tmp/.claude/hooks/tests/test-unfinished-push-range.py" <<'PY'
print("ok")
PY
    cat >"$tmp/.claude/hooks/tests/test-foreign-claim.py" <<'PY'
print("ok")
PY
    cp "$repo_dir/scripts/ci/check-workflow-pins.py" "$tmp/scripts/ci/check-workflow-pins.py"
    cp "$repo_dir/scripts/ci/workflow-pins.json" "$tmp/scripts/ci/workflow-pins.json"
    pin_sha="$(python3 -I -c '
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
print(data["pins"]["nonagenticai/ci-workflows/.github/workflows/rust-preflight.yml"]["current_sha"])
' "$repo_dir/scripts/ci/workflow-pins.json")"
    cat >"$tmp/.github/workflows/preflight.yml" <<YML
name: preflight
on: push
jobs:
  preflight:
    uses: nonagenticai/ci-workflows/.github/workflows/rust-preflight.yml@${pin_sha}
YML
  }
  write_ok_sh
  write_ok_py
  write_clean_fixtures
  cat >"$tmp/.github/workflows/ok.yml" <<'YML'
name: ok
on: push
jobs:
  ok:
    runs-on: ubuntu-latest
    steps:
      - run: echo ok
YML

  # 1. clean fixture: everything passes (or actionlint is absent and skipped).
  rc=0
  out="$(cd "$tmp" && clean_git_env bash "$self" 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ] \
     && has "$out" "ok: shell syntax" \
     && has "$out" "ok: python syntax" \
     && has "$out" "ok: fixture merge_proven" \
     && has "$out" "ok: fixture commit_msg_signoff" \
     && has "$out" "ok: fixture board" \
     && has "$out" "ok: fixture principles"; then
    st_ok "clean fixture passes"
  else
    st_bad "clean fixture passes (rc=$rc)"
    printf '%s\n' "$out"
  fi
  actionlint_state=other
  if has "$out" "ok: workflow lint"; then
    actionlint_state=present
  elif has "$out" "SKIP: workflow lint"; then
    actionlint_state=absent
  else
    st_bad "clean fixture named the workflow lint outcome"
  fi

  # 2. seeded shell syntax defect fails and names the file.
  cat >>"$tmp/scripts/ci/ok.sh" <<'SH'
if then
SH
  rc=0
  out="$(cd "$tmp" && clean_git_env bash "$self" 2>&1)" || rc=$?
  if [ "$rc" -eq 1 ] && has "$out" "FAIL: shell syntax: scripts/ci/ok.sh"; then
    st_ok "seeded shell syntax fails"
  else
    st_bad "seeded shell syntax fails (rc=$rc)"
    printf '%s\n' "$out"
  fi
  write_ok_sh

  # 3. seeded Python syntax defect fails and names the check.
  printf 'def broken(:\n' >"$tmp/scripts/ci/ok.py"
  rc=0
  out="$(cd "$tmp" && clean_git_env bash "$self" 2>&1)" || rc=$?
  if [ "$rc" -eq 1 ] && has "$out" "FAIL: python syntax"; then
    st_ok "seeded python syntax fails"
  else
    st_bad "seeded python syntax fails (rc=$rc)"
    printf '%s\n' "$out"
  fi
  write_ok_py

  # 4. a failing fixture fails and names itself.
  cat >"$tmp/scripts/ci/tests/merge_proven.sh" <<'SH'
#!/usr/bin/env bash
echo "seeded fixture failure"
exit 1
SH
  rc=0
  out="$(cd "$tmp" && clean_git_env bash "$self" 2>&1)" || rc=$?
  if [ "$rc" -eq 1 ] && has "$out" "FAIL: fixture merge_proven"; then
    st_ok "seeded fixture failure fails"
  else
    st_bad "seeded fixture failure fails (rc=$rc)"
    printf '%s\n' "$out"
  fi
  write_clean_fixtures

  # 5. an invalid workflow fails when actionlint is installed.
  if [ "$actionlint_state" = present ]; then
    printf 'name: bad\non: [\n' >"$tmp/.github/workflows/bad.yml"
    rc=0
    out="$(cd "$tmp" && clean_git_env bash "$self" 2>&1)" || rc=$?
    if [ "$rc" -eq 1 ] && has "$out" "FAIL: workflow lint"; then
      st_ok "seeded workflow defect fails"
    else
      st_bad "seeded workflow defect fails (rc=$rc)"
      printf '%s\n' "$out"
    fi
    rm -f "$tmp/.github/workflows/bad.yml"
  else
    st_ok "workflow mutation skipped (actionlint absent)"
  fi

  # 6. actionlint absent from PATH is SKIP and exit 0 (fail-open on an optional tool).
  bin="$tmp/bin"
  mkdir -p "$bin"
  for tool in bash python3 git find sort wc tr tail sed cat grep env; do
    target="$(command -v "$tool" 2>/dev/null || true)"
    if [ -n "$target" ]; then
      printf '#!/bin/sh\nexec "%s" "$@"\n' "$target" >"$bin/$tool"
      chmod +x "$bin/$tool"
    fi
  done
  rc=0
  out="$(cd "$tmp" && clean_git_env env PATH="$bin" bash "$self" 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ] && has "$out" "SKIP: workflow lint"; then
    st_ok "missing actionlint skips fail-open"
  else
    st_bad "missing actionlint skips fail-open (rc=$rc)"
    printf '%s\n' "$out"
  fi

  if [ "$st_fail" -eq 0 ]; then
    printf 'early-gate self-test: OK\n'
    return 0
  fi
  printf 'early-gate self-test: FAILED\n'
  return 1
}

MODE=run
for arg in "$@"; do
  case "$arg" in
    --self-test) MODE="self-test" ;;
    -h|--help) sed -n '2,15p' "$0"; exit 0 ;;
    *) printf 'early-gate: unknown argument: %s\n' "$arg" >&2; exit 2 ;;
  esac
done

if [ "$MODE" = "self-test" ]; then
  if self_test; then exit 0; else exit 1; fi
fi

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"
# Git exports GIT_DIR (and friends) to hooks; in a linked worktree that points at the
# worktree gitdir, so the offline fixtures that create temporary repos with `git -C` would
# act on this repository instead. Clear them for the fixtures.
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES

fail=0
ok() { printf 'ok: %s\n' "$1"; }

# 1. shell syntax: bash -n over scripts/ci/*.sh.
shell_count=0
shell_failed=0
for f in scripts/ci/*.sh; do
  [ -f "$f" ] || continue
  shell_count=$((shell_count + 1))
  if ! out="$(bash -n "$f" 2>&1)"; then
    printf 'FAIL: shell syntax: %s\n%s\n' "$f" "$out"
    shell_failed=1
  fi
done
if [ "$shell_count" -eq 0 ]; then
  printf 'SKIP: shell syntax (no scripts/ci/*.sh)\n'
elif [ "$shell_failed" -eq 1 ]; then
  fail=1
else
  ok "shell syntax ($shell_count scripts)"
fi

# 2. Python syntax: ast.parse over scripts/ci/**/*.py, no __pycache__.
if ! command -v python3 >/dev/null 2>&1; then
  printf 'SKIP: python syntax (python3 not installed)\n'
else
  py_files="$(find scripts/ci -type f -name '*.py' 2>/dev/null | LC_ALL=C sort || true)"
  py_count=0
  if [ -n "$py_files" ]; then
    py_count="$(printf '%s\n' "$py_files" | wc -l | tr -d ' ')"
  fi
  if [ "$py_count" -eq 0 ]; then
    printf 'SKIP: python syntax (no scripts/ci/**/*.py)\n'
  elif out="$(printf '%s\n' "$py_files" | python3 -I -c 'import ast, sys
files = [line.strip() for line in sys.stdin if line.strip()]
bad = []
for f in files:
    try:
        with open(f, encoding="utf-8") as fh:
            ast.parse(fh.read(), f)
    except (SyntaxError, UnicodeDecodeError, OSError) as exc:
        bad.append(f"{f}: {exc}")
if bad:
    print("\n".join(bad))
    raise SystemExit(1)
' 2>&1)"; then
    ok "python syntax ($py_count files)"
  else
    printf 'FAIL: python syntax\n%s\n' "$out"
    fail=1
  fi
fi

# 3. Workflow lint: actionlint over every workflow, SKIP if the optional tool is absent.
if ! command -v actionlint >/dev/null 2>&1; then
  printf 'SKIP: workflow lint (actionlint not installed)\n'
else
  shopt -s nullglob
  set -- .github/workflows/*.yml .github/workflows/*.yaml
  shopt -u nullglob
  if [ "$#" -eq 0 ]; then
    printf 'SKIP: workflow lint (no workflow files)\n'
  elif out="$(actionlint "$@" 2>&1)"; then
    ok "workflow lint ($# workflows)"
  else
    printf 'FAIL: workflow lint\n%s\n' "$out"
    fail=1
  fi
fi

# 4. Workflow pin currency: the reusable-workflow SHA pinned in preflight.yml must match the
# recorded current SHA in scripts/ci/workflow-pins.json (offline, no network).
if [ ! -f scripts/ci/check-workflow-pins.py ]; then
  printf 'FAIL: workflow pin (scripts/ci/check-workflow-pins.py missing)\n'
  fail=1
elif ! command -v python3 >/dev/null 2>&1; then
  printf 'SKIP: workflow pin (python3 not installed)\n'
elif out="$(python3 -I scripts/ci/check-workflow-pins.py --root "$ROOT" 2>&1)"; then
  ok "workflow pin"
else
  printf 'FAIL: workflow pin (scripts/ci/check-workflow-pins.py)\n%s\n' "$out"
  fail=1
fi

# 5. Offline fixtures from checks-fast that are fast and deterministic.
check_fixture() {
  name="$1"
  script="$2"
  if [ ! -f "$script" ]; then
    printf 'FAIL: fixture %s: %s missing\n' "$name" "$script"
    fail=1
    return 0
  fi
  rc=0
  # Fixtures create throwaway git repositories; a hook-inherited GIT_DIR would point their
  # `git init` at the real checkout and flip core.bare (measured 2026-12-17). Drop it.
  out="$(env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR -u GIT_PREFIX -u GIT_OBJECT_DIRECTORY bash "$script" 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ]; then
    ok "fixture $name"
  else
    printf 'FAIL: fixture %s exited %s\n' "$name" "$rc"
    printf '%s\n' "$out" | tail -20
    fail=1
  fi
}

# Python counterpart of check_fixture: the same isolation and verdict contract, run with
# python3 -I (the invocation ci-public.yml uses for the guard suites). SKIPs fail-open when
# python3 is absent, exactly like the python syntax check above.
check_py_fixture() {
  name="$1"
  script="$2"
  if [ ! -f "$script" ]; then
    printf 'FAIL: fixture %s: %s missing\n' "$name" "$script"
    fail=1
    return 0
  fi
  if ! command -v python3 >/dev/null 2>&1; then
    printf 'SKIP: fixture %s (python3 not installed)\n' "$name"
    return 0
  fi
  rc=0
  out="$(env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR -u GIT_PREFIX -u GIT_OBJECT_DIRECTORY python3 -I "$script" 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ]; then
    ok "fixture $name"
  else
    printf 'FAIL: fixture %s exited %s\n' "$name" "$rc"
    printf '%s\n' "$out" | tail -20
    fail=1
  fi
}
check_fixture merge_proven scripts/ci/tests/merge_proven.sh
check_fixture commit_msg_signoff scripts/ci/tests/commit_msg_signoff.sh
check_fixture board scripts/ci/tests/board.sh
check_fixture lane_truth scripts/ci/tests/lane_truth.sh
check_fixture install_hooks scripts/ci/tests/install_hooks.sh
check_fixture hook_lib_link scripts/ci/tests/hook_lib_link.sh
check_fixture install_hooks_libs scripts/ci/tests/install_hooks_libs.sh
check_fixture push_check scripts/ci/tests/push_check.sh
check_fixture principles scripts/ci/tests/check-principles.sh
check_fixture gate_remediation_wiring scripts/ci/tests/gate_remediation_wiring.sh
check_fixture gate_affected_fixes scripts/ci/tests/gate_affected_fixes.sh
check_py_fixture unfinished_push_range .claude/hooks/tests/test-unfinished-push-range.py
check_py_fixture foreign_claim .claude/hooks/tests/test-foreign-claim.py

if [ "$fail" -eq 0 ]; then
  printf 'early-gate: OK\n'
  exit 0
fi
printf 'early-gate: FAILED\n'
exit 1
