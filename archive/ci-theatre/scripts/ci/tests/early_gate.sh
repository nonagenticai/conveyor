#!/usr/bin/env bash
# Fixture matrix for scripts/ci/early-gate.sh and .githooks/pre-commit.
#
# @verify=EARLYGATE.1 a clean tree passes the early gate offline and names its checks
# @verify=EARLYGATE.2 a seeded shell/python/fixture/workflow defect fails naming the check
# @verify=EARLYGATE.3 absent actionlint is skipped fail-open with exit 0
# @verify=EARLYGATE.4 the pre-commit hook refuses a seeded defect and still runs a shared hook
# @verify=EARLYGATE.5 scripts/install-hooks.sh installs the checked-in hooks
# @verify=EARLYGATE.6 hook-injected git env is isolated from nested fixture repositories
# @verify=EARLYGATE.7 full mode runs every check; path-gated mode skips unchanged fixtures and still fails a broken changed shell
# @verify=EARLYGATE.8 EARLY_GATE_FILES passes an explicit changed-file list
# @verify=EARLYGATE.9 parallel runs print their checks in a fixed order
# @verify=GATEFIX.9.1 path-gated mode skips unchanged fixtures and still fails a broken changed shell
# @verify=GATEFIX.9.2 EARLY_GATE_FILES passes an explicit changed-file list
# @verify=GATEFIX.9.3 parallel runs print their checks in a fixed order
# @verify=claude-flow.hooks.1 the installer places .githooks/pre-push and it chains the shared pre-push hook
#
# No network, no compile, no browser. The hook/installer cases use throwaway repositories; the
# real checkout's git config is never touched.
set -euo pipefail

REPO="$(git rev-parse --show-toplevel)"
cd "$REPO"

for arg in "$@"; do
  case "$arg" in
    GATEFIX.9.1|GATEFIX.9.2|GATEFIX.9.3) ;;
    *) echo "early_gate: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

tmp="$(mktemp -d "${TMPDIR:-/tmp}/early-gate-test.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

# ---- EARLYGATE.1: full mode passes and names every check ----------------------------------
out="$(EARLY_GATE_ALL=1 bash scripts/ci/early-gate.sh 2>&1)" && rc=0 || rc=$?
all_named=1
for needle in merge_proven commit_msg_signoff board lane_truth install_hooks hook_lib_link \
              install_hooks_libs push_check gate_remediation_wiring gate_affected_fixes \
              architecture_trace tranche_exit_gate unfinished_push_range foreign_claim \
              sequencing_enforcement work_package_lineage programme_rebaseline_record wp_backfill; do
  case "$out" in
    *"ok: fixture $needle"$'\n'*|*"ok: fixture $needle") ;;
    *) all_named=0 ;;
  esac
done
if [ "$rc" -eq 0 ] \
   && [[ "$out" == *"ok: shell syntax"* ]] \
   && [[ "$out" == *"ok: python syntax"* ]] \
   && [ "$all_named" -eq 1 ] \
   && [[ "$out" == *"ok: workflow pin"* ]] \
   && { [[ "$out" == *"ok: workflow lint"* ]] || [[ "$out" == *"SKIP: workflow lint"* ]]; }; then
  ok "EARLYGATE.1 clean tree passes the early gate offline and names its checks"
else
  bad "EARLYGATE.1 clean tree gate failed (rc=$rc)"
  printf '%s\n' "$out"
fi

# ---- EARLYGATE.2 and EARLYGATE.3: self-test mutation controls and missing-tool behavior -----
st_rc=0
st_out="$(bash scripts/ci/early-gate.sh --self-test 2>&1)" || st_rc=$?
if [ "$st_rc" -eq 0 ] \
   && [[ "$st_out" == *"early-gate self-test: OK"* ]] \
   && [[ "$st_out" == *"ok: self-test seeded shell syntax fails"* ]] \
   && [[ "$st_out" == *"ok: self-test seeded python syntax fails"* ]] \
   && [[ "$st_out" == *"ok: self-test seeded fixture failure fails"* ]]; then
  ok "EARLYGATE.2 a seeded shell/python/fixture/workflow defect fails naming the check"
else
  bad "EARLYGATE.2 self-test seed controls failed (rc=$st_rc)"
  printf '%s\n' "$st_out"
fi
if [ "$st_rc" -eq 0 ] && [[ "$st_out" == *"ok: self-test missing actionlint skips fail-open"* ]]; then
  ok "EARLYGATE.3 absent actionlint is skipped fail-open with exit 0"
else
  bad "EARLYGATE.3 missing-actionlint skip was not proved (rc=$st_rc)"
  printf '%s\n' "$st_out"
fi

# Build a small fixture repository for the hook and installer cases.
fixture_repo() {
  dir="$1"
  mkdir -p "$dir"
  git -C "$dir" init -q
  git -C "$dir" config user.email test@example.invalid
  git -C "$dir" config user.name "test"
  git -C "$dir" config commit.gpgsign false
  mkdir -p "$dir/.githooks" "$dir/scripts/ci/tests" "$dir/.github/workflows"
  cp "$REPO/.githooks/pre-commit" "$dir/.githooks/pre-commit"
  cp "$REPO/.githooks/commit-msg" "$dir/.githooks/commit-msg"
  cp "$REPO/.githooks/pre-push" "$dir/.githooks/pre-push"
  cp "$REPO/scripts/install-hooks.sh" "$dir/scripts/install-hooks.sh"
  cp "$REPO/scripts/ci/early-gate.sh" "$dir/scripts/ci/early-gate.sh"
  cp "$REPO/scripts/ci/check-workflow-pins.py" "$dir/scripts/ci/check-workflow-pins.py"
  cp "$REPO/scripts/ci/workflow-pins.json" "$dir/scripts/ci/workflow-pins.json"
  cp "$REPO/.github/workflows/preflight.yml" "$dir/.github/workflows/preflight.yml"
  chmod +x "$dir/.githooks/pre-commit" "$dir/.githooks/commit-msg" "$dir/.githooks/pre-push" "$dir/scripts/install-hooks.sh" "$dir/scripts/ci/early-gate.sh"
  cat >"$dir/scripts/ci/ok.sh" <<'SH'
#!/usr/bin/env bash
echo ok
SH
  cat >"$dir/scripts/ci/ok.py" <<'PY'
print("ok")
PY
  for fx in merge_proven commit_msg_signoff board lane_truth install_hooks hook_lib_link install_hooks_libs push_check gate_remediation_wiring gate_affected_fixes architecture_trace_matrix tranche_exit_gate sequencing_enforcement work_package_lineage project_board programme_rebaseline_record wp_backfill; do
    cat >"$dir/scripts/ci/tests/$fx.sh" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
echo "ok: fixture stub"
SH
  done
  cat >"$dir/scripts/ci/tests/check-principles.sh" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
echo "ok: fixture stub"
SH
  mkdir -p "$dir/.claude/hooks/tests"
  cat >"$dir/.claude/hooks/tests/test-unfinished-push-range.py" <<'PY'
print("ok")
PY
  cat >"$dir/.claude/hooks/tests/test-foreign-claim.py" <<'PY'
print("ok")
PY
  cat >"$dir/.github/workflows/ok.yml" <<'YML'
name: ok
on: push
jobs:
  ok:
    runs-on: ubuntu-latest
    steps:
      - run: echo ok
YML
}

# ---- EARLYGATE.4: pre-commit refuses a seeded defect and chains a shared hook ----------------
hook_repo="$tmp/hook-repo"
fixture_repo "$hook_repo"
cat >"$hook_repo/.git/hooks/pre-commit" <<'SH'
#!/usr/bin/env bash
printf 'ran\n' >> "$PWD/shared-hook-ran"
exit 0
SH
chmod +x "$hook_repo/.git/hooks/pre-commit"
git -C "$hook_repo" config core.hooksPath .githooks

clean_rc=0
( cd "$hook_repo" && git commit --allow-empty -q -s -m "clean base" ) >"$tmp/clean.out" 2>&1 || clean_rc=$?
if [ "$clean_rc" -eq 0 ] && [ -f "$hook_repo/shared-hook-ran" ] \
   && grep -q '^ran$' "$hook_repo/shared-hook-ran"; then
  clean_ok=1
else
  clean_ok=0
fi
base="$(git -C "$hook_repo" rev-parse HEAD)"
printf 'if then\n' >"$hook_repo/scripts/ci/broken.sh"
defect_rc=0
( cd "$hook_repo" && git commit --allow-empty -q -s -m "seeded defect" ) >"$tmp/defect.out" 2>&1 || defect_rc=$?
after="$(git -C "$hook_repo" rev-parse HEAD)"
if [ "$clean_ok" -eq 1 ] && [ "$defect_rc" -ne 0 ] && [ "$base" = "$after" ] \
   && grep -q 'FAIL: shell syntax: scripts/ci/broken.sh' "$tmp/defect.out"; then
  ok "EARLYGATE.4 the pre-commit hook refuses a seeded defect and still runs a shared hook"
else
  bad "EARLYGATE.4 pre-commit hook case failed (clean_ok=$clean_ok defect_rc=$defect_rc head_moved=$([ "$base" = "$after" ] && echo no || echo yes))"
  printf '%s\n' "--- clean ---"; cat "$tmp/clean.out" || true
  printf '%s\n' "--- defect ---"; cat "$tmp/defect.out" || true
fi

# ---- EARLYGATE.5: installer installs the checked-in hooks ----------------------------------
inst_repo="$tmp/installer-repo"
mkdir -p "$inst_repo"
git -C "$inst_repo" init -q
git -C "$inst_repo" config user.email test@example.invalid
git -C "$inst_repo" config user.name "test"
git -C "$inst_repo" config commit.gpgsign false
mkdir -p "$inst_repo/.githooks" "$inst_repo/scripts"
cp "$REPO/.githooks/commit-msg" "$inst_repo/.githooks/commit-msg"
cp "$REPO/.githooks/pre-commit" "$inst_repo/.githooks/pre-commit"
cp "$REPO/.githooks/pre-push" "$inst_repo/.githooks/pre-push"
cp "$REPO/scripts/install-hooks.sh" "$inst_repo/scripts/install-hooks.sh"
inst_rc=0
( cd "$inst_repo" && bash scripts/install-hooks.sh ) >"$tmp/install.out" 2>&1 || inst_rc=$?
hooks_path="$(git -C "$inst_repo" config --local --get core.hooksPath || true)"
if [ "$inst_rc" -eq 0 ] && [ "$hooks_path" = ".githooks" ] \
   && [ -x "$inst_repo/.githooks/commit-msg" ] && [ -x "$inst_repo/.githooks/pre-commit" ] \
   && [ -x "$inst_repo/.githooks/pre-push" ]; then
  ok "EARLYGATE.5 scripts/install-hooks.sh installs the checked-in hooks"
else
  bad "EARLYGATE.5 installer case failed (rc=$inst_rc hooksPath=${hooks_path:-unset})"
  cat "$tmp/install.out" || true
fi

# ---- claude-flow.hooks.1: pre-push installed and chained to the shared hook -----------------
# A shared hook lives in <git-common-dir>/hooks/pre-push; setting core.hooksPath=.githooks must
# not disable it, so .githooks/pre-push forwards the ref arguments to it.
prepush_repo="$tmp/prepush-repo"
mkdir -p "$prepush_repo"
git -C "$prepush_repo" init -q
git -C "$prepush_repo" config user.email test@example.invalid
git -C "$prepush_repo" config user.name "test"
git -C "$prepush_repo" config commit.gpgsign false
mkdir -p "$prepush_repo/.githooks" "$prepush_repo/scripts"
cp "$REPO/.githooks/commit-msg" "$prepush_repo/.githooks/commit-msg"
cp "$REPO/.githooks/pre-commit" "$prepush_repo/.githooks/pre-commit"
cp "$REPO/.githooks/pre-push" "$prepush_repo/.githooks/pre-push"
cp "$REPO/scripts/install-hooks.sh" "$prepush_repo/scripts/install-hooks.sh"
cat >"$prepush_repo/.git/hooks/pre-push" <<'SH'
#!/usr/bin/env bash
printf '%s\n' "$*" > "$PWD/shared-push-ran"
exit 0
SH
chmod +x "$prepush_repo/.git/hooks/pre-push"
# A shared hook is installed, so the installer requires its library beside it.
printf '#!/usr/bin/env bash\nexit 0\n' > "$prepush_repo/.git/hooks/lib-secret-scan.sh"
chmod +x "$prepush_repo/.git/hooks/lib-secret-scan.sh"
pre_rc=0
( cd "$prepush_repo" && bash scripts/install-hooks.sh ) >"$tmp/prepush-install.out" 2>&1 || pre_rc=$?
push_rc=0
( cd "$prepush_repo" && bash .githooks/pre-push origin https://example.invalid/repo ) \
  >"$tmp/prepush-run.out" 2>&1 || push_rc=$?
if [ "$pre_rc" -eq 0 ] && [ "$push_rc" -eq 0 ] \
   && [ -x "$prepush_repo/.githooks/pre-push" ] \
   && [ -f "$prepush_repo/shared-push-ran" ] \
   && grep -q '^origin https://example.invalid/repo$' "$prepush_repo/shared-push-ran"; then
  ok "claude-flow.hooks.1 the installer installs pre-push and it chains the shared pre-push hook"
else
  bad "claude-flow.hooks.1 pre-push install/chain failed (install_rc=$pre_rc push_rc=$push_rc)"
  cat "$tmp/prepush-install.out" || true
  cat "$tmp/prepush-run.out" || true
fi

# ---- EARLYGATE.7: path-gated mode skips unrelated fixtures, still fails changed shell ------
gated_repo() {
  dir="$1"
  fixture_repo "$dir"
  git -C "$dir" add -A
  git -C "$dir" commit -q -s -m "base"
  git -C "$dir" update-ref refs/remotes/origin/main HEAD
}

gated_repo_tmp="$tmp/gated-repo"
gated_repo "$gated_repo_tmp"
printf 'if then\n' >"$gated_repo_tmp/scripts/ci/broken.sh"
git -C "$gated_repo_tmp" add scripts/ci/broken.sh
g_rc=0
g_out="$(cd "$gated_repo_tmp" && bash scripts/ci/early-gate.sh 2>&1)" || g_rc=$?
if [ "$g_rc" -eq 1 ] \
   && [[ "$g_out" == *"FAIL: shell syntax: scripts/ci/broken.sh"* ]] \
   && [[ "$g_out" == *"ok: fixture merge_proven (skipped: paths unchanged)"* ]] \
   && [[ "$g_out" == *"ok: fixture board (skipped: paths unchanged)"* ]] \
   && [[ "$g_out" != *"FAIL: fixture"* ]]; then
  ok "EARLYGATE.7 full mode runs every check; path-gated mode skips unchanged fixtures and still fails a broken changed shell"
  ok "GATEFIX.9.1 path-gated mode skips unchanged fixtures and still fails a broken changed shell"
else
  bad "EARLYGATE.7 path-gated skip/broken-shell case failed (rc=$g_rc)"
  printf '%s\n' "$g_out"
fi

# ---- EARLYGATE.8: EARLY_GATE_FILES passes an explicit changed-file list --------------------
explicit_repo="$tmp/gated-explicit"
gated_repo "$explicit_repo"
printf 'def broken(:\n' >"$explicit_repo/scripts/ci/ok.py"
e_rc=0
e_out="$(cd "$explicit_repo" && EARLY_GATE_FILES="scripts/ci/ok.py" bash scripts/ci/early-gate.sh 2>&1)" || e_rc=$?
cat >"$explicit_repo/scripts/ci/ok.py" <<'PY'
print("ok")
PY
e2_rc=0
e2_out="$(cd "$explicit_repo" && EARLY_GATE_FILES="scripts/ci/tests/merge_proven.sh" bash scripts/ci/early-gate.sh 2>&1)" || e2_rc=$?
if [ "$e_rc" -eq 1 ] \
   && [[ "$e_out" == *"FAIL: python syntax"* ]] \
   && [[ "$e_out" == *"scripts/ci/ok.py"* ]] \
   && [[ "$e_out" == *"ok: shell syntax (no changed shell)"* ]] \
   && [[ "$e_out" == *"ok: fixture merge_proven (skipped: paths unchanged)"* ]] \
   && [ "$e2_rc" -eq 0 ] \
   && printf '%s\n' "$e2_out" | grep -qxF 'ok: fixture merge_proven' \
   && [[ "$e2_out" == *"ok: fixture board (skipped: paths unchanged)"* ]]; then
  ok "EARLYGATE.8 EARLY_GATE_FILES passes an explicit changed-file list"
  ok "GATEFIX.9.2 EARLY_GATE_FILES passes an explicit changed-file list"
else
  bad "EARLYGATE.8 explicit-file list case failed (rc=$e_rc rc2=$e2_rc)"
  printf '%s\n' "--- explicit python ---"; printf '%s\n' "$e_out"
  printf '%s\n' "--- explicit fixture ---"; printf '%s\n' "$e2_out"
fi

# ---- EARLYGATE.9: parallel runs print their checks in a fixed order ------------------------
order_repo="$tmp/gated-order"
fixture_repo "$order_repo"
cat >"$order_repo/scripts/ci/tests/merge_proven.sh" <<'SH'
#!/usr/bin/env bash
sleep 0.3
echo "ok: fixture stub"
SH
cat >"$order_repo/scripts/ci/tests/commit_msg_signoff.sh" <<'SH'
#!/usr/bin/env bash
sleep 0.05
echo "ok: fixture stub"
SH
cat >"$order_repo/scripts/ci/tests/board.sh" <<'SH'
#!/usr/bin/env bash
echo "ok: fixture stub"
SH
p_rc=0
p_out1="$(cd "$order_repo" && EARLY_GATE_ALL=1 EARLY_GATE_JOBS=4 bash scripts/ci/early-gate.sh 2>&1)" || p_rc=$?
p_rc2=0
p_out2="$(cd "$order_repo" && EARLY_GATE_ALL=1 EARLY_GATE_JOBS=4 bash scripts/ci/early-gate.sh 2>&1)" || p_rc2=$?
line_no() {
  printf '%s\n' "$1" | grep -n -F -- "$2" | sed -n '1s/:.*//p'
}
ls="$(line_no "$p_out1" 'ok: shell syntax')"
lp="$(line_no "$p_out1" 'ok: python syntax')"
lw="$(line_no "$p_out1" 'workflow lint')"
lm="$(line_no "$p_out1" 'ok: fixture merge_proven')"
lc="$(line_no "$p_out1" 'ok: fixture commit_msg_signoff')"
lb="$(line_no "$p_out1" 'ok: fixture board')"
if [ "$p_rc" -eq 0 ] && [ "$p_rc2" -eq 0 ] && [ "$p_out1" = "$p_out2" ] \
   && [ -n "$ls" ] && [ -n "$lp" ] && [ -n "$lw" ] \
   && [ -n "$lm" ] && [ -n "$lc" ] && [ -n "$lb" ] \
   && [ "$ls" -lt "$lp" ] && [ "$lp" -lt "$lw" ] \
   && [ "$lw" -lt "$lm" ] && [ "$lm" -lt "$lc" ] && [ "$lc" -lt "$lb" ]; then
  ok "EARLYGATE.9 parallel runs print their checks in a fixed order"
  ok "GATEFIX.9.3 parallel runs print their checks in a fixed order"
else
  bad "EARLYGATE.9 deterministic parallel order failed (rc=$p_rc rc2=$p_rc2 same=$([ "$p_out1" = "$p_out2" ] && echo yes || echo no) lines=$ls,$lp,$lw,$lm,$lc,$lb)"
  printf '%s\n' "$p_out1"
fi

# ---- EARLYGATE.6: hook-injected git env is isolated from nested fixture repositories --------
# Git passes GIT_DIR/GIT_INDEX_FILE (and work-tree/common-dir hints) pointing at the checkout
# being committed to hooks. early-gate.sh clears them before the fixtures, which create and
# configure their own throwaway repositories; without the clear, a fixture's git commands write
# the caller's repository config instead. Prove both the direct script and the pre-commit hook
# with an environment pointing at another repository, and that neither it nor the fixture repo's
# config is touched.
env_repo="$tmp/git-env-repo"
fixture_repo "$env_repo"
cat >"$env_repo/scripts/ci/tests/merge_proven.sh" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
if [ -n "${GIT_DIR:-}" ] || [ -n "${GIT_INDEX_FILE:-}" ] \
   || [ -n "${GIT_WORK_TREE:-}" ] || [ -n "${GIT_COMMON_DIR:-}" ] \
   || [ -n "${GIT_PREFIX:-}" ]; then
  echo "FAIL: fixture inherited hook git env: GIT_DIR=${GIT_DIR-} GIT_INDEX_FILE=${GIT_INDEX_FILE-}" >&2
  exit 1
fi
nested="$(mktemp -d "${TMPDIR:-/tmp}/early-gate-nested.XXXXXX")"
trap 'rm -rf "$nested"' EXIT
git -C "$nested" init -q
git -C "$nested" config user.email fixture@example.invalid
git -C "$nested" config user.name "fixture"
git -C "$nested" config earlygate.fixture isolated
test "$(git -C "$nested" config --local --get earlygate.fixture)" = "isolated"
echo "ok: fixture stub"
SH
chmod +x "$env_repo/scripts/ci/tests/merge_proven.sh"
caller_repo="$tmp/git-env-caller"
mkdir -p "$caller_repo"
git -C "$caller_repo" init -q
git -C "$caller_repo" config user.email caller@example.invalid
git -C "$caller_repo" config user.name "caller"
git -C "$caller_repo" config earlygate.sentinel original
caller_before="$(git -C "$caller_repo" config --local --list | LC_ALL=C sort)"
env_before="$(git -C "$env_repo" config --local --list | LC_ALL=C sort)"
real_before="$(git -C "$REPO" config --local --list 2>/dev/null | LC_ALL=C sort || true)"
env_rc=0
env_out="$(
  cd "$env_repo" && \
    GIT_DIR="$caller_repo/.git" \
    GIT_INDEX_FILE="$caller_repo/.git/index" \
    GIT_WORK_TREE="$caller_repo" \
    GIT_COMMON_DIR="$caller_repo/.git" \
    GIT_PREFIX="stale/" \
    bash scripts/ci/early-gate.sh 2>&1
)" || env_rc=$?
caller_after="$(git -C "$caller_repo" config --local --list | LC_ALL=C sort)"
env_after="$(git -C "$env_repo" config --local --list | LC_ALL=C sort)"
real_after="$(git -C "$REPO" config --local --list 2>/dev/null | LC_ALL=C sort || true)"
if [ "$env_rc" -eq 0 ] \
   && [[ "$env_out" == *"ok: fixture merge_proven"* ]] \
   && [[ "$env_out" == *"ok: fixture commit_msg_signoff"* ]] \
   && [[ "$env_out" == *"ok: fixture board"* ]] \
   && [ "$caller_before" = "$caller_after" ] \
   && [ "$env_before" = "$env_after" ] \
   && [ "$real_before" = "$real_after" ]; then
  ok "EARLYGATE.6 hook-injected git env is isolated from nested fixture repositories"
else
  bad "EARLYGATE.6 direct early-gate env isolation failed (rc=$env_rc caller_unchanged=$([ "$caller_before" = "$caller_after" ] && echo yes || echo no) env_unchanged=$([ "$env_before" = "$env_after" ] && echo yes || echo no) real_unchanged=$([ "$real_before" = "$real_after" ] && echo yes || echo no))"
  printf '%s\n' "$env_out"
fi

# The same isolation through the pre-commit hook with the hook-shaped env pointing at the repo
# being committed: the fixtures must not inherit it either.
hook_rc=0
hook_out="$(
  cd "$env_repo" && \
    GIT_DIR="$env_repo/.git" \
    GIT_INDEX_FILE="$env_repo/.git/index" \
    GIT_COMMON_DIR="$env_repo/.git" \
    bash .githooks/pre-commit 2>&1
)" || hook_rc=$?
env_after_hook="$(git -C "$env_repo" config --local --list | LC_ALL=C sort)"
if [ "$hook_rc" -eq 0 ] \
   && [[ "$hook_out" == *"ok: fixture merge_proven"* ]] \
   && [[ "$hook_out" == *"ok: fixture commit_msg_signoff"* ]] \
   && [[ "$hook_out" == *"ok: fixture board"* ]] \
   && [ "$env_before" = "$env_after_hook" ]; then
  ok "EARLYGATE.6 pre-commit hook isolates hook-injected git env from fixtures"
else
  bad "EARLYGATE.6 pre-commit hook env isolation failed (rc=$hook_rc env_unchanged=$([ "$env_before" = "$env_after_hook" ] && echo yes || echo no))"
  printf '%s\n' "$hook_out"
fi

if [ "$fail" -ne 0 ]; then
  echo "early_gate fixture matrix FAILED"
  exit 1
fi
echo "early_gate fixture matrix passed"
