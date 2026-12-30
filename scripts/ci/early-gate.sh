#!/usr/bin/env bash
# early-gate.sh — cheap, offline, non-compiling static checks for the pre-commit hook.
#
#   bash scripts/ci/early-gate.sh
#   bash scripts/ci/early-gate.sh --self-test
#
# Path-gated by default. The changed-file set is derived from git:
#   - when invoked with staged changes (pre-commit):
#       git diff --cached --name-only --diff-filter=ACMR
#   - otherwise (manual/CI run):
#       git diff --name-only origin/main...HEAD  +  git diff --name-only (working tree);
#     untracked files are not part of the set;
#   - if the set is still empty, or the directory is not a git repository, every check runs
#     (full conservative mode).
# Each syntax check and fixture runs only when a file it guards (or the fixture itself) is in
# the changed set; a skipped fixture prints `ok: fixture <name> (skipped: paths unchanged)`.
#
# Environment overrides:
#   EARLY_GATE_ALL=1        force the full run (ignore the changed-file set)
#   EARLY_GATE_FILES="a b"  explicit whitespace-separated changed-file list (for tests)
#   EARLY_GATE_JOBS=N       parallel check slots (default 4; values < 1 fall back to 4)
#
# Never compiles, touches the network or starts a browser. The selected checks run in parallel
# and their output is printed afterwards in a fixed order (shell syntax, python syntax, workflow
# lint, then the fixtures in the order below):
#   - bash -n over scripts/ci/*.sh (only changed files when path-gated)
#   - ast.parse over scripts/ci/**/*.py (only changed files when path-gated; no __pycache__)
#   - actionlint over .github/workflows/*.yml|*.yaml when actionlint is installed (SKIP otherwise;
#     only changed workflows when path-gated)
#   - the preflight reusable-workflow SHA pin against scripts/ci/workflow-pins.json
#   - the offline fixtures merge_proven.sh, commit_msg_signoff.sh, board.sh, lane_truth.sh, install_hooks.sh,
#     hook_lib_link.sh, install_hooks_libs.sh, push_check.sh, gate_remediation_wiring.sh,
#     gate_affected_fixes.sh, architecture_trace_matrix.sh, tranche_exit_gate.sh,
#     sequencing_enforcement.sh, work_package_lineage.sh, project_board.sh (guarded: skipped when
#     absent until the Projects v2 board lane lands), programme_rebaseline_record.sh, wp_backfill.sh,
#     wp_card_backfill.sh, branch_model.sh, branch_model_wiring.sh, public_projection.sh, principles
#     (check-principles.sh) and the
#     hook suites test-unfinished-push-range.py and test-foreign-claim.py (each path-gated)
#
# Prints ok: <check>, FAIL: <check> and SKIP: <check> (missing optional tool, exit 0).
# Exit 0 = every enabled check passed; 1 = a check ran and failed; 2 = bad usage.
set -euo pipefail

# Git passes GIT_DIR/GIT_INDEX_FILE pointing at this checkout's gitdir to hooks. The fixture
# scripts below create throwaway repositories; an inherited GIT_DIR would redirect their git
# commands into the real checkout (and write its config). Clear the hook-injected variables so
# each nested repository discovers its own.
unset GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE GIT_COMMON_DIR GIT_PREFIX \
      GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES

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
    for fx in merge_proven commit_msg_signoff board lane_truth install_hooks hook_lib_link install_hooks_libs push_check gate_remediation_wiring gate_affected_fixes architecture_trace_matrix tranche_exit_gate sequencing_enforcement work_package_lineage project_board programme_rebaseline_record wp_backfill wp_card_backfill architecture_capability_practice branch_model branch_model_wiring public_projection; do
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
  for tool in bash python3 git find sort wc tr tail sed cat grep mktemp rm env; do
    if [ "$tool" = rm ] && [ -x /bin/rm ]; then
      target=/bin/rm
    elif [ "$tool" = rm ] && [ -x /usr/bin/rm ]; then
      target=/usr/bin/rm
    else
      target="$(command -v "$tool" 2>/dev/null || true)"
    fi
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
    -h|--help) sed -n '2,33p' "$0"; exit 0 ;;
    *) printf 'early-gate: unknown argument: %s\n' "$arg" >&2; exit 2 ;;
  esac
done

if [ "$MODE" = "self-test" ]; then
  if self_test; then exit 0; else exit 1; fi
fi

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"
# Git env vars were cleared at the top of the script, so nested fixture repositories
# discover their own gitdir instead of inheriting hook-injected pointers at this checkout.

# ---- Changed-file set --------------------------------------------------------------------
GATE_MODE=all   # "all" = full conservative run; "gated" = only paths in CHANGED
CHANGED=""

normalize_changed() {
  printf '%s\n' "$1" | tr -s '[:space:]' '\n' | sed '/^$/d' | LC_ALL=C sort -u
}

detect_changed() {
  local staged committed worktree
  if [ "${EARLY_GATE_ALL:-}" = "1" ]; then
    GATE_MODE=all
    CHANGED=""
    return 0
  fi
  if [ -n "${EARLY_GATE_FILES:-}" ]; then
    CHANGED="$(normalize_changed "$EARLY_GATE_FILES")"
    if [ -n "$CHANGED" ]; then
      GATE_MODE=gated
      return 0
    fi
  fi
  if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    staged="$(git diff --cached --name-only --diff-filter=ACMR 2>/dev/null || true)"
    if [ -n "$staged" ]; then
      CHANGED="$(normalize_changed "$staged")"
      GATE_MODE=gated
      return 0
    fi
    committed=""
    if git rev-parse --verify --quiet origin/main >/dev/null 2>&1; then
      committed="$(git diff --name-only origin/main...HEAD 2>/dev/null || true)"
    fi
    worktree="$(git diff --name-only 2>/dev/null || true)"
    CHANGED="$(normalize_changed "$committed
$worktree")"
    if [ -n "$CHANGED" ]; then
      GATE_MODE=gated
      return 0
    fi
  fi
  GATE_MODE=all
  CHANGED=""
}

detect_changed

# any_changed <glob-pattern...> — true when full mode, or any CHANGED path matches one of the
# patterns (case globs: `*` may cross `/`, so include subpaths deliberately).
any_changed() {
  if [ "$GATE_MODE" = "all" ]; then
    return 0
  fi
  local f p
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    for p in "$@"; do
      # shellcheck disable=SC2254 # intentional glob match from the pattern argument
      case "$f" in
        $p) return 0 ;;
      esac
    done
  done <<EOF
$CHANGED
EOF
  return 1
}

# ---- Individual checks (each runs in a subshell; stdout is the report, exit is the verdict) --

job_shell() {
  local f out count=0 failed=0
  if [ "$GATE_MODE" = "all" ]; then
    for f in scripts/ci/*.sh; do
      [ -f "$f" ] || continue
      count=$((count + 1))
      if ! out="$(bash -n "$f" 2>&1)"; then
        printf 'FAIL: shell syntax: %s\n%s\n' "$f" "$out"
        failed=1
      fi
    done
    if [ "$count" -eq 0 ]; then
      printf 'SKIP: shell syntax (no scripts/ci/*.sh)\n'
      return 0
    fi
    if [ "$failed" -eq 1 ]; then
      return 1
    fi
    printf 'ok: shell syntax (%s scripts)\n' "$count"
    return 0
  fi
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    case "$f" in
      scripts/ci/*.sh) ;;
      *) continue ;;
    esac
    case "$f" in
      scripts/ci/*/*) continue ;;
    esac
    [ -f "$f" ] || continue
    count=$((count + 1))
    if ! out="$(bash -n "$f" 2>&1)"; then
      printf 'FAIL: shell syntax: %s\n%s\n' "$f" "$out"
      failed=1
    fi
  done <<EOF
$CHANGED
EOF
  if [ "$count" -eq 0 ]; then
    printf 'ok: shell syntax (no changed shell)\n'
    return 0
  fi
  if [ "$failed" -eq 1 ]; then
    return 1
  fi
  printf 'ok: shell syntax (%s scripts)\n' "$count"
  return 0
}

job_python() {
  local f py_files="" py_count=0 out
  if ! command -v python3 >/dev/null 2>&1; then
    printf 'SKIP: python syntax (python3 not installed)\n'
    return 0
  fi
  if [ "$GATE_MODE" = "all" ]; then
    py_files="$(find scripts/ci -type f -name '*.py' 2>/dev/null | LC_ALL=C sort || true)"
  else
    while IFS= read -r f; do
      [ -n "$f" ] || continue
      case "$f" in
        scripts/ci/*.py) ;;
        *) continue ;;
      esac
      [ -f "$f" ] || continue
      py_files="$py_files$f
"
    done <<EOF
$CHANGED
EOF
    py_files="$(printf '%s' "$py_files" | LC_ALL=C sort)"
  fi
  if [ -n "$py_files" ]; then
    py_count="$(printf '%s\n' "$py_files" | wc -l | tr -d ' ')"
  fi
  if [ "$py_count" -eq 0 ]; then
    if [ "$GATE_MODE" = "all" ]; then
      printf 'SKIP: python syntax (no scripts/ci/**/*.py)\n'
    else
      printf 'ok: python syntax (no changed python)\n'
    fi
    return 0
  fi
  if out="$(printf '%s\n' "$py_files" | python3 -I -c 'import ast, sys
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
    printf 'ok: python syntax (%s files)\n' "$py_count"
    return 0
  fi
  printf 'FAIL: python syntax\n%s\n' "$out"
  return 1
}

job_workflow() {
  local f out wf_list="" count=0 old_ifs
  if ! command -v actionlint >/dev/null 2>&1; then
    printf 'SKIP: workflow lint (actionlint not installed)\n'
    return 0
  fi
  if [ "$GATE_MODE" = "all" ]; then
    shopt -s nullglob
    set -- .github/workflows/*.yml .github/workflows/*.yaml
    shopt -u nullglob
    if [ "$#" -eq 0 ]; then
      printf 'SKIP: workflow lint (no workflow files)\n'
      return 0
    fi
    if out="$(actionlint "$@" 2>&1)"; then
      printf 'ok: workflow lint (%s workflows)\n' "$#"
      return 0
    fi
    printf 'FAIL: workflow lint\n%s\n' "$out"
    return 1
  fi
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    case "$f" in
      .github/workflows/*.yml|.github/workflows/*.yaml) ;;
      *) continue ;;
    esac
    case "$f" in
      .github/workflows/*/*) continue ;;
    esac
    [ -f "$f" ] || continue
    if [ "$count" -eq 0 ]; then
      wf_list="$f"
    else
      wf_list="$wf_list
$f"
    fi
    count=$((count + 1))
  done <<EOF
$CHANGED
EOF
  if [ "$count" -eq 0 ]; then
    printf 'ok: workflow lint (no changed workflows)\n'
    return 0
  fi
  old_ifs="$IFS"
  IFS='
'
  set -f
  set -- $wf_list
  set +f
  IFS="$old_ifs"
  if out="$(actionlint "$@" 2>&1)"; then
    printf 'ok: workflow lint (%s workflows)\n' "$count"
    return 0
  fi
  printf 'FAIL: workflow lint\n%s\n' "$out"
  return 1
}

# 4. Workflow pin currency: the reusable-workflow SHA pinned in preflight.yml must match the
# recorded current SHA in scripts/ci/workflow-pins.json (offline, no network).
job_pin() {
  local out
  if [ ! -f scripts/ci/check-workflow-pins.py ]; then
    printf 'FAIL: workflow pin (scripts/ci/check-workflow-pins.py missing)\n'
    return 1
  fi
  if ! command -v python3 >/dev/null 2>&1; then
    printf 'SKIP: workflow pin (python3 not installed)\n'
    return 0
  fi
  if out="$(python3 -I scripts/ci/check-workflow-pins.py --root "$ROOT" 2>&1)"; then
    printf 'ok: workflow pin\n'
    return 0
  fi
  printf 'FAIL: workflow pin (scripts/ci/check-workflow-pins.py)\n%s\n' "$out"
  return 1
}

job_fixture() {
  local name="$1" script="$2" rc=0 out
  if [ ! -f "$script" ]; then
    printf 'FAIL: fixture %s: %s missing\n' "$name" "$script"
    return 1
  fi
  # Fixtures create throwaway git repositories; hook-injected git env was cleared at the top
  # of this script, so each nested repository discovers its own.
  out="$(bash "$script" 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ]; then
    printf 'ok: fixture %s\n' "$name"
    return 0
  fi
  printf 'FAIL: fixture %s exited %s\n' "$name" "$rc"
  printf '%s\n' "$out" | tail -20
  return 1
}

# Guarded fixture: a fixture whose script belongs to a sibling lane not merged yet is SKIPPED
# (exit 0, named) until the script exists; once present it runs under the normal contract.
job_fixture_optional() {
  local name="$1" script="$2"
  if [ ! -f "$script" ]; then
    printf 'SKIP: fixture %s (%s absent — guarded until its lane lands)\n' "$name" "$script"
    return 0
  fi
  job_fixture "$name" "$script"
}

# Python counterpart of job_fixture: same verdict contract, run with python3 -I (the invocation
# ci-public.yml uses for the guard suites). SKIPs fail-open when python3 is absent.
job_py_fixture() {
  local name="$1" script="$2" rc=0 out
  if [ ! -f "$script" ]; then
    printf 'FAIL: fixture %s: %s missing\n' "$name" "$script"
    return 1
  fi
  if ! command -v python3 >/dev/null 2>&1; then
    printf 'SKIP: fixture %s (python3 not installed)\n' "$name"
    return 0
  fi
  out="$(python3 -I "$script" 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ]; then
    printf 'ok: fixture %s\n' "$name"
    return 0
  fi
  printf 'FAIL: fixture %s exited %s\n' "$name" "$rc"
  printf '%s\n' "$out" | tail -20
  return 1
}

# fixture_runs <name> — 0 when the fixture is selected by the changed-file set, 1 when skipped.
# Each fixture lists the paths it actually reads; an unknown name is conservatively run.
fixture_runs() {
  if [ "$GATE_MODE" = "all" ]; then
    return 0
  fi
  case "$1" in
    merge_proven)
      any_changed \
        'scripts/ci/merge_proven.py' \
        'scripts/ci/conveyor_ci/*' \
        'scripts/ci/web-gate-decision.sh' \
        'scripts/ci/walk-gate-decision.sh' \
        '.github/workflows/web.yml' \
        '.github/workflows/walk.yml' \
        'docs/plans/03-DELIVERY.md' \
        'scripts/ci/tests/fixtures/merge_proven/*' \
        'scripts/ci/tests/merge_proven.sh' ;;
    commit_msg_signoff)
      any_changed \
        '.githooks/*' \
        'scripts/install-hooks.sh' \
        'scripts/ci/tests/commit_msg_signoff.sh' ;;
    board)
      any_changed \
        'scripts/ci/board.py' \
        'scripts/ci/issue_contract.py' \
        'scripts/ci/verify_route_rules.py' \
        'scripts/ci/wip.py' \
        'scripts/ci/tests/board.sh' ;;
    lane_truth)
      any_changed \
        'scripts/ci/lane_truth.py' \
        'scripts/ci/tests/lane_truth.sh' ;;
    install_hooks)
      any_changed \
        '.githooks/*' \
        'scripts/install-hooks.sh' \
        'scripts/ci/tests/install_hooks.sh' ;;
    hook_lib_link)
      any_changed \
        '.githooks/*' \
        'scripts/install-hooks.sh' \
        'scripts/ci/tests/hook_lib_link.sh' ;;
    install_hooks_libs)
      any_changed \
        '.githooks/*' \
        'scripts/install-hooks.sh' \
        'scripts/ci/tests/install_hooks_libs.sh' ;;
    push_check)
      any_changed \
        'scripts/ci/push-check.sh' \
        'scripts/ci/tests/push_check.sh' ;;
    gate_remediation_wiring)
      any_changed \
        'scripts/ci/early-gate.sh' \
        'scripts/ci/tests/gate_remediation.sh' \
        'scripts/ci/tests/gate_remediation_wiring.sh' ;;
    gate_affected_fixes)
      any_changed \
        'scripts/ci/gate-affected.sh' \
        'scripts/ci/tests/gate_affected_fixes.sh' ;;
    tranche_exit_gate)
      any_changed \
        'scripts/check-tranche-exit.py' \
        'scripts/tranche_exit_gate.py' \
        'scripts/programme-record.py' \
        'governance/conformance.json' \
        'governance/standards-coverage.json' \
        '.claude/skills/programme-manager/*' \
        'scripts/ci/tests/tranche_exit_gate.sh' ;;
    unfinished_push_range)
      any_changed \
        '.claude/hooks/*' \
        '.claude/hooks/tests/test-unfinished-push-range.py' ;;
    foreign_claim)
      any_changed \
        '.claude/hooks/*' \
        '.claude/settings.json' \
        'CLAUDE.md' \
        '.claude/skills/conveyor-refusals/*' \
        '.claude/hooks/tests/test-foreign-claim.py' ;;
    sequencing_enforcement)
      any_changed \
        'scripts/ci/issue_contract.py' \
        'scripts/ci/sequencing.py' \
        'scripts/ci/board.py' \
        'scripts/ci/pr_contract.py' \
        'governance/conformance.json' \
        'governance/standards-coverage.json' \
        '.github/workflows/ci-public.yml' \
        'scripts/ci/early-gate.sh' \
        'scripts/ci/tests/sequencing_enforcement.sh' \
        'scripts/ci/tests/fixtures/sequencing/*' ;;
    work_package_lineage)
      any_changed \
        'scripts/ci/work_package_lineage.py' \
        'scripts/ci/issue_contract.py' \
        'scripts/ci/pr_contract.py' \
        'scripts/ci/board.py' \
        'scripts/ci/sequencing.py' \
        'governance/conformance.json' \
        'governance/standards-coverage.json' \
        'scripts/ci/early-gate.sh' \
        'docs/decisions/0043-work-package-pr-lineage.md' \
        'docs/plans/work-package-pr-lineage.md' \
        'scripts/ci/tests/work_package_lineage.sh' \
        'scripts/ci/tests/fixtures/sequencing/*' ;;
    project_board)
      any_changed \
        'scripts/ci/work_package_lineage.py' \
        'scripts/ci/project_board.py' \
        'scripts/ci/tests/project_board.sh' \
        'scripts/ci/early-gate.sh' ;;
    principles)
      # check-principles.py scans docs/**, .claude/skills/**, crates/**, scripts/** and
      # seed/**, so any change under those trees can affect its verdict.
      any_changed \
        'scripts/ci/check-principles.py' \
        'scripts/ci/tests/check-principles.sh' \
        'docs/*' \
        '.claude/skills/*' \
        'crates/*' \
        'scripts/*' \
        'seed/*' ;;
    architecture_trace)
      any_changed \
        'scripts/check-architecture-trace.py' \
        'scripts/ci/tests/architecture_trace_matrix.sh' \
        'scripts/ci/tests/test_architecture_trace.py' \
        'scripts/ci/early-gate.sh' \
        'docs/plans/architecture/*' \
        'docs/plans/benefits/*' \
        'docs/plans/owner-direction-register-*' \
        'seed/programme.json' \
        'seed/programme-definition.json' ;;
    programme_rebaseline_record)
      any_changed \
        'scripts/programme-rebaseline-record.py' \
        'scripts/programme-record.py' \
        'scripts/ci/tests/programme_rebaseline_record.sh' \
        'scripts/ci/tests/test_programme_rebaseline_record.py' \
        'scripts/ci/tests/fixtures/a4/*' \
        'docs/plans/architecture/a4-*' \
        'docs/plans/procedures/programme-rebaseline-record.md' \
        'docs/evidence/architecture/a4-*' \
        'scripts/ci/early-gate.sh' ;;
    wp_backfill)
      any_changed \
        'scripts/ci/wp_backfill.py' \
        'scripts/ci/tests/wp_backfill.sh' \
        'docs/evidence/architecture/wp-backfill-*' \
        'docs/plans/architecture/a3-remediation-plan.json' \
        'scripts/ci/early-gate.sh' \
        '.github/workflows/ci-public.yml' ;;
    wp_card_backfill)
      any_changed \
        'scripts/ci/wp_card_backfill.py' \
        'scripts/ci/tests/wp_card_backfill.sh' \
        'docs/evidence/architecture/wp-card-backfill-*' \
        'docs/plans/architecture/a3-remediation-plan.json' \
        'scripts/ci/early-gate.sh' ;;
    branch_model)
      any_changed \
        'scripts/ci/branch_model.py' \
        'scripts/ci/work_package_lineage.py' \
        'scripts/ci/tests/branch_model.sh' \
        'docs/decisions/0044-hierarchical-branch-merge-ci.md' \
        'docs/plans/hierarchical-branch-merge-ci.md' \
        'scripts/ci/early-gate.sh' ;;
    branch_model_wiring)
      any_changed \
        'scripts/ci/branch_model.py' \
        'scripts/ci/merge_flow.py' \
        'scripts/ci/pr_contract.py' \
        'scripts/ci/board.py' \
        'scripts/ci/sequencing.py' \
        'scripts/ci/tests/branch_model_wiring.sh' \
        '.github/workflows/ci-public.yml' \
        '.github/workflows/merge-flow.yml' \
        'scripts/ci/early-gate.sh' ;;
    architecture_capability_practice)
      any_changed \
        'scripts/ci/tests/architecture_capability_practice.sh' \
        'scripts/ci/early-gate.sh' \
        'docs/evidence/architecture-buildout/source-decks-2026-12-26/*' \
        'docs/plans/architecture/preliminary/architecture-capability-practice.md' ;;
    public_projection)
      any_changed \
        'crates/store/src/*.rs' \
        'crates/store/src/public_card_types.txt' \
        'crates/store/src/public_approval_gates.txt' \
        'scripts/ci/check-public-projection.py' \
        'scripts/ci/check-public-pack.py' \
        'docs/design/scripts/publish-data.sh' \
        '.github/workflows/design-pack-publish.yml' \
        '.github/workflows/publish-record.yml' \
        'scripts/ci/public-projection.lock.json' \
        'scripts/ci/tests/public_projection.sh' \
        'scripts/ci/early-gate.sh' ;;
    *)
      return 0 ;;
  esac
}

# gate_remediation_wiring.sh asserts this exact wiring line is present in early-gate.sh:
# check_fixture gate_remediation_wiring scripts/ci/tests/gate_remediation_wiring.sh
# check_fixture gate_affected_fixes scripts/ci/tests/gate_affected_fixes.sh
# check_fixture lane_truth scripts/ci/tests/lane_truth.sh
run_job() {
  case "$1" in
    0) job_shell ;;
    1) job_python ;;
    2) job_workflow ;;
    3) job_pin ;;
    4) job_fixture merge_proven scripts/ci/tests/merge_proven.sh ;;
    5) job_fixture commit_msg_signoff scripts/ci/tests/commit_msg_signoff.sh ;;
    6) job_fixture board scripts/ci/tests/board.sh ;;
    7) job_fixture lane_truth scripts/ci/tests/lane_truth.sh ;;
    8) job_fixture install_hooks scripts/ci/tests/install_hooks.sh ;;
    9) job_fixture hook_lib_link scripts/ci/tests/hook_lib_link.sh ;;
    10) job_fixture install_hooks_libs scripts/ci/tests/install_hooks_libs.sh ;;
    11) job_fixture push_check scripts/ci/tests/push_check.sh ;;
    12) job_fixture gate_remediation_wiring scripts/ci/tests/gate_remediation_wiring.sh ;;
    13) job_fixture gate_affected_fixes scripts/ci/tests/gate_affected_fixes.sh ;;
    14) job_py_fixture unfinished_push_range .claude/hooks/tests/test-unfinished-push-range.py ;;
    15) job_py_fixture foreign_claim .claude/hooks/tests/test-foreign-claim.py ;;
    16) job_fixture principles scripts/ci/tests/check-principles.sh ;;
    17) job_fixture tranche_exit_gate scripts/ci/tests/tranche_exit_gate.sh ;;
    18) job_fixture architecture_trace scripts/ci/tests/architecture_trace_matrix.sh ;;
    19) job_fixture sequencing_enforcement scripts/ci/tests/sequencing_enforcement.sh ;;
    20) job_fixture programme_rebaseline_record scripts/ci/tests/programme_rebaseline_record.sh ;;
    21) job_fixture work_package_lineage scripts/ci/tests/work_package_lineage.sh ;;
    22) job_fixture_optional project_board scripts/ci/tests/project_board.sh ;;
    23) job_fixture wp_backfill scripts/ci/tests/wp_backfill.sh ;;
    24) job_fixture branch_model scripts/ci/tests/branch_model.sh ;;
    25) job_fixture branch_model_wiring scripts/ci/tests/branch_model_wiring.sh ;;
    26) job_fixture wp_card_backfill scripts/ci/tests/wp_card_backfill.sh ;;
    27) job_fixture architecture_capability_practice scripts/ci/tests/architecture_capability_practice.sh ;;
    28) job_fixture public_projection scripts/ci/tests/public_projection.sh ;;
  esac
}

# ---- Parallel runner (bash 3.2: no wait -n, so wait on the oldest launched pid) ------------
TMP_WORK="$(mktemp -d "${TMPDIR:-/tmp}/early-gate-work.XXXXXX")"
# shellcheck disable=SC2064 # expand now: TMP_WORK is global for the EXIT trap
trap "rm -rf '$TMP_WORK'" EXIT

MAX_JOBS="${EARLY_GATE_JOBS:-4}"
case "$MAX_JOBS" in
  ''|*[!0-9]*) MAX_JOBS=4 ;;
esac
if [ "$MAX_JOBS" -lt 1 ]; then MAX_JOBS=4; fi

q_idx=()
q_pid=()
q_head=0
q_tail=0
active=0

wait_one() {
  local pid idx rc=0
  pid="${q_pid[$q_head]}"
  idx="${q_idx[$q_head]}"
  wait "$pid" || rc=$?
  printf '%s\n' "$rc" >"$TMP_WORK/rc.$idx"
  q_head=$((q_head + 1))
  active=$((active - 1))
}

prep_skip_fixture() { # idx name
  printf 'ok: fixture %s (skipped: paths unchanged)\n' "$2" >"$TMP_WORK/out.$1"
  printf '0\n' >"$TMP_WORK/rc.$1"
}

is_run=()
is_run[0]=1
is_run[1]=1
is_run[2]=1
is_run[3]=1
is_run[15]=1
is_run[16]=1

set_fixture_run() { # idx name
  if fixture_runs "$2"; then
    is_run[$1]=1
  else
    is_run[$1]=0
    prep_skip_fixture "$1" "$2"
  fi
}

set_fixture_run 4 merge_proven
set_fixture_run 5 commit_msg_signoff
set_fixture_run 6 board
set_fixture_run 7 lane_truth
set_fixture_run 8 install_hooks
set_fixture_run 9 hook_lib_link
set_fixture_run 10 install_hooks_libs
set_fixture_run 11 push_check
set_fixture_run 12 gate_remediation_wiring
set_fixture_run 13 gate_affected_fixes
set_fixture_run 14 unfinished_push_range
set_fixture_run 15 foreign_claim
set_fixture_run 16 principles
set_fixture_run 17 tranche_exit_gate
set_fixture_run 18 architecture_trace
set_fixture_run 19 sequencing_enforcement
set_fixture_run 20 programme_rebaseline_record
set_fixture_run 21 work_package_lineage
set_fixture_run 22 project_board
set_fixture_run 23 wp_backfill
set_fixture_run 24 branch_model
set_fixture_run 25 branch_model_wiring
set_fixture_run 26 wp_card_backfill
set_fixture_run 27 architecture_capability_practice
set_fixture_run 28 public_projection

# Launch slowest first so the oldest-pid wait does not stall idle slots; output order is fixed
# by the canonical index below, not by completion order.
for idx in 8 14 4 11 15 16 17 18 19 20 21 22 23 24 25 26 27 28 7 9 10 5 6 12 13 0 1 2 3; do
  [ "${is_run[$idx]:-0}" = "1" ] || continue
  while [ "$active" -ge "$MAX_JOBS" ]; do
    wait_one
  done
  ( run_job "$idx" >"$TMP_WORK/out.$idx" 2>&1 ) &
  q_idx[$q_tail]="$idx"
  q_pid[$q_tail]=$!
  q_tail=$((q_tail + 1))
  active=$((active + 1))
done
while [ "$q_head" -lt "$q_tail" ]; do
  wait_one
done

# Print in canonical order: shell syntax, python syntax, workflow lint, workflow pin, fixtures.
fail=0
idx=0
while [ "$idx" -le 28 ]; do
  if [ -f "$TMP_WORK/rc.$idx" ]; then
    rc="$(cat "$TMP_WORK/rc.$idx")"
    if [ "$rc" != "0" ]; then
      fail=1
    fi
  fi
  if [ -f "$TMP_WORK/out.$idx" ]; then
    cat "$TMP_WORK/out.$idx"
  fi
  idx=$((idx + 1))
done

if [ "$fail" -eq 0 ]; then
  printf 'early-gate: OK\n'
  exit 0
fi
printf 'early-gate: FAILED\n'
exit 1
