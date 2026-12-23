#!/usr/bin/env bash
# Fixture matrix for scripts/ci/early-gate.sh and .githooks/pre-commit.
#
# @verify=EARLYGATE.1 a clean tree passes the early gate offline and names its checks
# @verify=EARLYGATE.2 a seeded shell/python/fixture/workflow defect fails naming the check
# @verify=EARLYGATE.3 absent actionlint is skipped fail-open with exit 0
# @verify=EARLYGATE.4 the pre-commit hook refuses a seeded defect and still runs a shared hook
# @verify=EARLYGATE.5 scripts/install-hooks.sh installs the checked-in hooks
# @verify=EARLYGATE.6 hook-injected git env is isolated from nested fixture repositories
# @verify=claude-flow.hooks.1 the installer places .githooks/pre-push and it chains the shared pre-push hook
#
# No network, no compile, no browser. The hook/installer cases use throwaway repositories; the
# real checkout's git config is never touched.
set -euo pipefail

REPO="$(git rev-parse --show-toplevel)"
cd "$REPO"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

tmp="$(mktemp -d "${TMPDIR:-/tmp}/early-gate-test.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

# ---- EARLYGATE.1: clean checkout passes and names each check -------------------------------
out="$(bash scripts/ci/early-gate.sh 2>&1)" && rc=0 || rc=$?
if [ "$rc" -eq 0 ] \
   && [[ "$out" == *"ok: shell syntax"* ]] \
   && [[ "$out" == *"ok: python syntax"* ]] \
   && [[ "$out" == *"ok: fixture merge_proven"* ]] \
   && [[ "$out" == *"ok: fixture commit_msg_signoff"* ]] \
   && [[ "$out" == *"ok: fixture board"* ]] \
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
  for fx in merge_proven commit_msg_signoff board lane_truth install_hooks hook_lib_link install_hooks_libs push_check gate_remediation_wiring; do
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
# A machine-installed shared pre-push requires its secret-scan library; the installer refuses
# an incomplete install, so the fixture supplies the library alongside the shared hook.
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
