#!/usr/bin/env bash
# Streamed to the remote host over `ssh host "bash -s -- <args>"` by scripts/ci/gate-remote.sh.
# Runs gate-affected.sh at an exact pushed commit on a private target, one gate at a time.
# Args: <repo-name> <head-sha> <base-sha> <main-sha> <queue-wait-seconds>
set -uo pipefail

REPO_NAME="$1"
HEAD_SHA="$2"
BASE_SHA="$3"
MAIN_SHA="$4"
WAIT="$5"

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
unset GATE_AFFECTED_REMOTE
export GATE_REMOTE_INNER=1

GATE_DIR="$HOME/gate/$REPO_NAME"
LOG_DIR="$HOME/gate/logs"
LOCK="$HOME/gate/$REPO_NAME.lock"
PGBIN="${GATE_PG_BIN:-/opt/homebrew/opt/postgresql@19/bin}"
LOCK_MODE="mkdir"
QUEUE_HELPER=""
QUEUE_TMP_HELPER=""
QUEUE_NAME="$REPO_NAME-$$"
mkdir -p "$LOG_DIR"

if [ ! -d "$GATE_DIR/.git" ]; then
  echo "gate-remote: $GATE_DIR is not a git repository; run the wrapper with --provision" >&2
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

# #3332: FIFO queue integration. When scripts/ci/gate-queue.sh is available (the checked-out
# copy, or the incoming HEAD's blob before the first checkout), acquire/release the one-gate
# slot through its FIFO ticket queue instead of the mkdir poll loop. Fall back to the mkdir
# lock when the helper is unavailable (older checkouts, fixture sandboxes).
if [ -f "$GATE_DIR/scripts/ci/gate-queue.sh" ]; then
  QUEUE_HELPER="$GATE_DIR/scripts/ci/gate-queue.sh"
elif git -C "$GATE_DIR" cat-file -e "$HEAD_SHA:scripts/ci/gate-queue.sh" 2>/dev/null; then
  QUEUE_TMP_HELPER="$(mktemp "${TMPDIR:-/tmp}/gate-queue.XXXXXX")" || QUEUE_TMP_HELPER=""
  if [ -n "$QUEUE_TMP_HELPER" ] \
     && git -C "$GATE_DIR" show "$HEAD_SHA:scripts/ci/gate-queue.sh" > "$QUEUE_TMP_HELPER" 2>/dev/null \
     && [ -s "$QUEUE_TMP_HELPER" ]; then
    QUEUE_HELPER="$QUEUE_TMP_HELPER"
  else
    rm -f "$QUEUE_TMP_HELPER"
    QUEUE_TMP_HELPER=""
  fi
fi

if [ -n "$QUEUE_HELPER" ]; then
  # A legacy (mkdir-lock) runner may still own $LOCK/pid from before this helper existed: wait
  # for a live legacy owner and drop a dead owner's pid file (the queue reclaims dead holders
  # and tickets itself). A queue holder keeps its pid under $LOCK/holder, so this loop only
  # applies when no queue holder exists.
  while [ -f "$LOCK/pid" ] && [ ! -e "$LOCK/holder" ]; do
    lp="$(cat "$LOCK/pid" 2>/dev/null || true)"
    case "$lp" in ''|*[!0-9]*) break ;; esac
    if ! kill -0 "$lp" 2>/dev/null; then
      rm -f "$LOCK/pid" 2>/dev/null || true
      break
    fi
    if [ "$(date +%s)" -ge "$deadline" ]; then
      [ -n "$QUEUE_TMP_HELPER" ] && rm -f "$QUEUE_TMP_HELPER" 2>/dev/null || true
      echo "GATE BUSY: $REPO_NAME gate lock held; waited ${WAIT}s" >&2
      exit 75
    fi
    sleep 2
  done
  q_rc=0
  GATE_QUEUE_OWNER_PID="$$" bash "$QUEUE_HELPER" acquire "$LOCK" --name "$QUEUE_NAME" \
    --wait-seconds "$WAIT" --poll 2 || q_rc=$?
  if [ "$q_rc" -eq 0 ]; then
    LOCK_MODE="queue"
    # Legacy-runner visibility: old runners read $LOCK/pid, not the queue's holder/pid.
    printf '%s\n' "$$" > "$LOCK/pid" 2>/dev/null || true
  elif [ "$q_rc" -eq 75 ]; then
    [ -n "$QUEUE_TMP_HELPER" ] && rm -f "$QUEUE_TMP_HELPER" 2>/dev/null || true
    exit 75
  else
    echo "gate-remote: gate queue unusable (exit $q_rc); falling back to the mkdir lock" >&2
    QUEUE_HELPER=""
  fi
fi

if [ "$LOCK_MODE" = "mkdir" ]; then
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
fi

PGDIR=""
RLOG=""
MON=""
cleanup() {
  rc=$?
  [ -n "$MON" ] && kill "$MON" 2>/dev/null || true
  if [ -n "$PGDIR" ]; then
    "$PGBIN/pg_ctl" -D "$PGDIR" -m immediate stop >/dev/null 2>&1 || true
    rm -rf "$PGDIR"
  fi
  if [ -n "$RLOG" ]; then
    [ -f "$RLOG/redis.pid" ] && kill "$(cat "$RLOG/redis.pid" 2>/dev/null || true)" 2>/dev/null || true
    rm -rf "$RLOG"
  fi
  # The gate writes a stamp naming the host checkout's HEAD; left behind it makes the next run's
  # guard fixture read this repo as already gated (`cd /tmp && gh pr create -R ...` allowed).
  rm -f "$GATE_DIR/.git/conveyor-gate-ok"
  # Remove the lock only if it still names this runner; a runner that lost or never held
  # the current lock must not delete its owner's lock. In queue mode release our holder and
  # drop the legacy-visible pid file only when it is ours (#3332).
  if [ "$LOCK_MODE" = "queue" ] && [ -n "$QUEUE_HELPER" ]; then
    GATE_QUEUE_OWNER_PID="$$" bash "$QUEUE_HELPER" release "$LOCK" --name "$QUEUE_NAME" >/dev/null 2>&1 || true
    if [ "$(cat "$LOCK/pid" 2>/dev/null || true)" = "$$" ]; then
      rm -f "$LOCK/pid" 2>/dev/null || true
    fi
  elif [ "$(cat "$LOCK/pid" 2>/dev/null || true)" = "$$" ]; then
    rm -rf "$LOCK"
  fi
  if [ -n "${QUEUE_TMP_HELPER:-}" ]; then
    rm -f "$QUEUE_TMP_HELPER" 2>/dev/null || true
  fi
  exit "$rc"
}
trap cleanup EXIT

cd "$GATE_DIR" || exit 69
if [ ! -x "$PGBIN/postgres" ] || [ ! -x "$PGBIN/initdb" ]; then
  echo "gate-remote: postgresql@19 is not installed on this host ($PGBIN missing); run --provision" >&2
  exit 69
fi
if [ ! -x "$HOME/.claude/scripts/cargo-guard.py" ]; then
  echo "gate-remote: cargo-guard.py is missing on this host; run --provision" >&2
  exit 69
fi

git update-ref refs/remotes/origin/main "$MAIN_SHA" 2>/dev/null || true
git checkout -f --quiet --detach "$HEAD_SHA" || { echo "gate-remote: cannot check out $HEAD_SHA" >&2; exit 69; }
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

PGDIR=$(mktemp -d /tmp/gate-pg.XXXXXX)
RLOG=$(mktemp -d /tmp/gate-redis.XXXXXX)
PORT=$(( 15000 + RANDOM % 10000 ))
RPORT=$(( 25000 + RANDOM % 10000 ))
"$PGBIN/initdb" -D "$PGDIR" -U postgres --auth=trust -E UTF8 >/dev/null || { echo "gate-remote: initdb failed" >&2; exit 69; }
"$PGBIN/pg_ctl" -D "$PGDIR" -l "$PGDIR/log" \
  -o "-p $PORT -k $PGDIR -c fsync=off -c max_connections=300 -c listen_addresses=127.0.0.1" start >/dev/null \
  || { echo "gate-remote: postgres start failed" >&2; exit 69; }
redis-server --port "$RPORT" --save '' --appendonly no --bind 127.0.0.1 \
  --dir "$RLOG" --daemonize yes --pidfile "$RLOG/redis.pid" >/dev/null || { echo "gate-remote: redis start failed" >&2; exit 69; }

export TEST_DATABASE_URL="postgres://postgres:postgres@127.0.0.1:${PORT}/postgres"
export REDIS_URL="redis://127.0.0.1:${RPORT}"
export CARGO_GUARD="${CARGO_GUARD:-$HOME/.claude/scripts/cargo-guard.py}"
export CARGO_GUARD_JOBS="${CARGO_GUARD_JOBS:-2}"
export CARGO_GUARD_MAX_PARALLEL="${CARGO_GUARD_MAX_PARALLEL:-1}"
export CARGO_GUARD_TIMEOUT="${CARGO_GUARD_TIMEOUT:-600}"
export CARGO_GUARD_MIN_FREE_GB="${CARGO_GUARD_MIN_FREE_GB:-30}"
# CI parity: ci-public.yml and gate-evidence.yml build with full debug info off. Without this the
# gate host's shared target bloats past the disk and the link step fails with errno=28.
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
# #1893: the merged per-crate integration binaries rely on nextest's per-test process isolation;
# use it for check 2b when the host has cargo-nextest on its PATH.
export NEXTEST_BIN="${NEXTEST_BIN:-$(command -v cargo-nextest || true)}"
export GATE_LOCAL_NEXTEST="${GATE_LOCAL_NEXTEST:-1}"

# The S3 wire endpoint is owned by gate-affected.sh below: it decides from the diff's exact
# test selection (scripts/ci/shard_s3_profile.py) whether the S3 wire proof runs, then starts
# RustFS through gate-services.sh or refuses by name. The runner starts no RustFS of its own, so
# a selection that needs no S3 pays nothing and there is one provisioning path, not two.

LOG="$LOG_DIR/${REPO_NAME}-${HEAD_SHA:0:12}-$(date +%s).log"
echo "gate-remote: host=$(hostname) head=${HEAD_SHA:0:12} base=${BASE_SHA:0:12} log=$LOG"

# QoS is OFF by default: measured 2026-12-14 on m1, taskpolicy -b + nice -n 19 turned the
# 494 s gate into >34 min inside the design-pack phase (1,206 sequential pandoc calls). Set
# GATE_REMOTE_QOS=1 only when deliberately trading wall time for desktop priority.
QOS=0
if [ "${GATE_REMOTE_QOS:-0}" = 1 ] && [ -x /usr/sbin/taskpolicy ] && command -v nice >/dev/null 2>&1; then
  QOS=1
fi

START=$SECONDS
{
  if [ "$QOS" = 1 ]; then
    BASE="$BASE_SHA" HEAD="$HEAD_SHA" /usr/sbin/taskpolicy -b /usr/bin/nice -n 19 \
      bash scripts/ci/gate-affected.sh --no-fetch </dev/null
  else
    BASE="$BASE_SHA" HEAD="$HEAD_SHA" bash scripts/ci/gate-affected.sh --no-fetch </dev/null
  fi
} 2>&1 | tee "$LOG"
rc=${PIPESTATUS[0]}
echo "GATE_REMOTE_RC=$rc ELAPSED=$((SECONDS-START))s LOG=$LOG"
exit "$rc"
