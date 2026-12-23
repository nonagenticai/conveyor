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
GATE_S3_CONTAINER=""
cleanup() {
  rc=$?
  [ -n "$MON" ] && kill "$MON" 2>/dev/null || true
  if [ -n "${GATE_S3_CONTAINER:-}" ]; then
    docker rm -f "$GATE_S3_CONTAINER" >/dev/null 2>&1 || true
  fi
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

# Optional S3 (RustFS) for gate S3 wire tests, mirroring .github/workflows/ci-public.yml.
# #3332: like gate-services.sh, pick a FREE loopback port and a unique container name
# (gate-rustfs-$$) instead of probing fixed 127.0.0.1:9000 — on m4 port 9000 is held by Docker
# Desktop, which skipped S3 and failed check 2b's s3_wire deterministically. Best effort: any
# failure prints a clear message and the gate continues without S3.
if [ -z "${CONVEYOR_S3_ENDPOINT:-}" ] && command -v docker >/dev/null 2>&1; then
  s3_image="${GATE_SERVICES_RUSTFS_IMAGE:-mirror.gcr.io/rustfs/rustfs:1.1.0}"
  s3_name="gate-rustfs-$$"
  s3_port=""
  if [ -n "${GATE_DIR:-}" ] && [ -f "$GATE_DIR/scripts/ci/gate-services.sh" ]; then
    . "$GATE_DIR/scripts/ci/gate-services.sh"
    s3_port="$(_gate_services_free_ports 1 2>/dev/null || true)"
  fi
  if [ -z "$s3_port" ] && [ -n "${PYTHON3:-}" ]; then
    s3_port="$("$PYTHON3" -I -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1]); s.close()' 2>/dev/null || true)"
  fi
  s3_reason=""
  case "$s3_port" in
    ''|*[!0-9]*|8000) s3_reason="cannot select a free port" ;;
  esac
  if [ -z "$s3_reason" ] && ! command -v curl >/dev/null 2>&1; then
    s3_reason="curl missing"
  fi
  if [ -n "$s3_reason" ]; then
    echo "gate-remote: S3 unavailable: $s3_reason; continuing without S3" >&2
  else
    s3_endpoint="http://127.0.0.1:${s3_port}"
    # base64("0123456789abcdef0123456789abcdef") — the CI workflow's fixed 32-byte SSE-S3 key.
    s3_sse_key="MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY="
    if ! docker image inspect "$s3_image" >/dev/null 2>&1; then
      docker pull "$s3_image" >/dev/null 2>&1 || true
    fi
    if ! docker run -d --rm --name "$s3_name" \
        -e RUSTFS_ACCESS_KEY=conveyor \
        -e RUSTFS_SECRET_KEY=conveyor-dev-secret \
        -e "RUSTFS_SSE_S3_MASTER_KEY=$s3_sse_key" \
        -p "127.0.0.1:${s3_port}:9000" "$s3_image" >/dev/null 2>&1; then
      echo "gate-remote: S3 unavailable: could not start RustFS container; continuing without S3" >&2
    else
      GATE_S3_CONTAINER="$s3_name"
      s3_healthy=0
      n=0
      while [ "$n" -lt 120 ]; do
        if curl -fsS -o /dev/null --max-time 2 "$s3_endpoint/health"; then s3_healthy=1; break; fi
        n=$((n + 1))
        sleep 0.5
      done
      s3_aliased=0
      if [ "$s3_healthy" = 1 ]; then
        n=0
        while [ "$n" -lt 120 ]; do
          if docker exec "$GATE_S3_CONTAINER" rc alias set ci-proof http://127.0.0.1:9000 \
               conveyor conveyor-dev-secret >/dev/null 2>&1; then
            s3_aliased=1
            break
          fi
          n=$((n + 1))
          sleep 0.5
        done
      fi
      if [ "$s3_healthy" = 1 ] && [ "$s3_aliased" = 1 ] \
         && docker exec "$GATE_S3_CONTAINER" rc bucket create ci-proof/conveyor-documents >/dev/null 2>&1; then
        export CONVEYOR_S3_ENDPOINT="$s3_endpoint"
        export CONVEYOR_S3_ACCESS_KEY=conveyor
        export CONVEYOR_S3_SECRET_KEY=conveyor-dev-secret
        export CONVEYOR_S3_BUCKET=conveyor-documents
        echo "gate-remote: S3 ready at $s3_endpoint (RustFS $GATE_S3_CONTAINER)"
      else
        echo "gate-remote: S3 unavailable: RustFS health/alias/bucket failed; continuing without S3" >&2
        docker rm -f "$GATE_S3_CONTAINER" >/dev/null 2>&1 || true
        GATE_S3_CONTAINER=""
      fi
    fi
  fi
fi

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
