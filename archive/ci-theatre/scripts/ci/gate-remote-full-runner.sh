#!/usr/bin/env bash
# Streamed to the remote host over `ssh host "bash -s -- <args>"` by scripts/ci/gate-remote-full.sh.
# Runs scripts/ci/gate.sh --native-services --no-fetch at an exact pushed commit on a private
# cargo target, one gate at a time.
# Args: <repo-name> <head-sha> <base-sha> <main-sha> <queue-wait-seconds> <task>
set -uo pipefail

REPO_NAME="$1"
HEAD_SHA="$2"
BASE_SHA="$3"
MAIN_SHA="$4"
WAIT="$5"
TASK="${6:-gate}"

case "$TASK" in
  gate) ;;
  *) echo "gate-remote-full: unsupported task '$TASK' (only gate)" >&2; exit 2 ;;
esac

# Gate host PATH/PYTHON3: m4's /opt/homebrew/bin/ffmpeg (9.1) has no libass `subtitles`/`drawtext`
# so gate check 2b needs /opt/homebrew/opt/ffmpeg-full/bin first; /opt/homebrew/bin/python3 can be
# a dangling symlink, so resolve an interpreter that actually runs.
gate_init_env() {
  local _gate_path="" _gate_dir _gate_py _gate_py_path
  for _gate_dir in "$HOME/.cargo/bin" \
                   /opt/homebrew/opt/ffmpeg-full/bin \
                   /opt/homebrew/bin \
                   /usr/local/bin /usr/bin /bin /usr/sbin /sbin; do
    [ -x "$_gate_dir" ] || continue
    case "$_gate_dir" in
      /opt/homebrew/opt/ffmpeg-full/bin) [ -x "$_gate_dir/ffmpeg" ] || continue ;;
    esac
    _gate_path="${_gate_path:+$_gate_path:}$_gate_dir"
  done
  export PATH="$_gate_path"

  PYTHON3=""
  _gate_py_path="$(command -v python3 2>/dev/null || true)"
  for _gate_py in /opt/homebrew/bin/python3 /usr/local/bin/python3 /usr/bin/python3 "$_gate_py_path"; do
    [ -n "$_gate_py" ] || continue
    if [ -x "$_gate_py" ] && "$_gate_py" -c 'import sys' >/dev/null 2>&1; then
      PYTHON3="$_gate_py"
      break
    fi
  done
  if [ -n "$PYTHON3" ]; then
    export PYTHON3
  fi
}
gate_init_env
unset GATE_FULL_REMOTE
export GATE_REMOTE_INNER=1

GATE_DIR="$HOME/gate/$REPO_NAME"
LOG_DIR="$HOME/gate/logs"
LOCK="$HOME/gate/$REPO_NAME.lock"
mkdir -p "$LOG_DIR"

if [ ! -d "$GATE_DIR/.git" ]; then
  echo "gate-remote-full: $GATE_DIR is not a git repository; run the wrapper with --provision" >&2
  exit 69
fi

deadline=$(( $(date +%s) + WAIT ))

# Reclaim a stale lock without deleting a lock another runner owns. Moving the directory
# aside is atomic: only one waiter's mv can succeed. The reaped pid must still name the dead
# pid we observed; if it names a newer live owner, we raced and grabbed a live lock, so
# restore it when $LOCK is free and never rm it.
reclaim_stale_lock() {
  dead_pid="$1"
  reap="$LOCK.reap.$$"
  n=0
  while [ -e "$reap" ]; do
    n=$((n + 1))
    reap="$LOCK.reap.$$.$n"
  done
  mv "$LOCK" "$reap" 2>/dev/null || return 0
  reaped_pid="$(cat "$reap/pid" 2>/dev/null || true)"
  if [ "$reaped_pid" = "$dead_pid" ]; then
    rm -rf "$reap"
    return 0
  fi
  if [ ! -e "$LOCK" ]; then
    mv -n "$reap" "$LOCK" 2>/dev/null || true
  fi
  return 1
}

while :; do
  if mkdir "$LOCK" 2>/dev/null; then
    echo $$ > "$LOCK/pid"
    break
  fi
  if [ -f "$LOCK/pid" ]; then
    p="$(cat "$LOCK/pid" 2>/dev/null || true)"
    if [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null; then
      if reclaim_stale_lock "$p"; then
        continue
      fi
    fi
  fi
  if [ "$(date +%s)" -ge "$deadline" ]; then
    echo "GATE BUSY: $REPO_NAME gate lock held; waited ${WAIT}s" >&2
    exit 75
  fi
  sleep 2
done

cleanup() {
  rc=$?
  # The gate writes a stamp naming the host checkout's HEAD; left behind it makes the next run's
  # guard fixture read this repo as already gated (`cd /tmp && gh pr create -R ...` allowed).
  rm -f "$GATE_DIR/.git/conveyor-gate-ok"
  # Remove the lock only if it still names this runner; a runner that lost or never held
  # the current lock must not delete its owner's lock.
  if [ "$(cat "$LOCK/pid" 2>/dev/null || true)" = "$$" ]; then
    rm -rf "$LOCK"
  fi
  exit "$rc"
}
trap cleanup EXIT

cd "$GATE_DIR" || exit 69
if [ ! -x "$HOME/.claude/scripts/cargo-guard.py" ]; then
  echo "gate-remote-full: cargo-guard.py is missing on this host; run --provision" >&2
  exit 69
fi

git update-ref refs/remotes/origin/main "$MAIN_SHA" 2>/dev/null || true
git checkout -f --quiet --detach "$HEAD_SHA" || { echo "gate-remote-full: cannot check out $HEAD_SHA" >&2; exit 69; }
git clean -fdq
# #3584: the checkout is shared across branches. `-fdq` keeps gitignored files, and the design
# pack's generated outputs under docs/ (docs/design/docs, docs/design/data copies,
# docs/plans/asset-authoring.md, generated docs/evidence records) belong to whichever branch
# last built them — the m1 check-docs race. Remove ignored files under docs/ only (-X scoped),
# leaving the shared cargo target and node_modules intact.
git clean -fdXq -- docs/ 2>/dev/null || true
# A stamp from a previous run must never be visible to this run's guard fixtures.
rm -f "$GATE_DIR/.git/conveyor-gate-ok"
# Prune stale cargo build-hash directories under the lock before the gate compiles (best effort;
# without this the shared target grew to hundreds of GB and filled the host disk).
bash "$GATE_DIR/scripts/ci/gate-remote-prune.sh" "$GATE_DIR/target/claude" || true

# Private target + bounded concurrency for an 8 GB host (measured m1: 8 GB RAM, 8 cores).
export CARGO_GUARD="${CARGO_GUARD:-$HOME/.claude/scripts/cargo-guard.py}"
export CARGO_GUARD_JOBS="${CARGO_GUARD_JOBS:-2}"
export CARGO_GUARD_MAX_PARALLEL="${CARGO_GUARD_MAX_PARALLEL:-1}"
export CARGO_GUARD_TIMEOUT="${CARGO_GUARD_TIMEOUT:-600}"
export CARGO_GUARD_MIN_FREE_GB="${CARGO_GUARD_MIN_FREE_GB:-30}"
# CI parity: ci-public.yml and gate-evidence.yml build with full debug info off. Without this the
# gate host's shared target bloats past the disk and the link step fails with errno=28.
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
export GATE_NEXTEST_THREADS="${GATE_NEXTEST_THREADS:-2}"

LOG="$LOG_DIR/${REPO_NAME}-full-${HEAD_SHA:0:12}-$(date +%s).log"
echo "gate-remote-full: host=$(hostname) task=$TASK head=${HEAD_SHA:0:12} base=${BASE_SHA:0:12} log=$LOG"

START=$SECONDS
{
  BASE="$BASE_SHA" HEAD="$HEAD_SHA" bash scripts/ci/gate.sh --native-services --no-fetch </dev/null
} 2>&1 | tee "$LOG"
rc=${PIPESTATUS[0]}
echo "GATE_REMOTE_RC=$rc ELAPSED=$((SECONDS-START))s LOG=$LOG"
exit "$rc"
