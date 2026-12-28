#!/usr/bin/env bash
# gate-remote-full.sh — run the full gate (scripts/ci/gate.sh) on a remote host over tailnet.
#
# Usage:
#   GATE_FULL_REMOTE=m1 bash scripts/ci/gate.sh           # routed here from gate.sh
#   GATE_FULL_REMOTE=m1,m4 bash scripts/ci/gate.sh        # host pool (first free lock)
#   bash scripts/ci/gate-remote-full.sh [--host m1[,m4...]] [--task gate] [--provision]
#
# It pushes the exact local HEAD and BASE commits (plus origin/main and design-pack-live) to a
# private checkout on the remote host (~/gate/<repo>), checks out the exact HEAD there, runs
# gate.sh --native-services --no-fetch with a private cargo target, host PostgreSQL 19 + two
# Redis instances, bounded build/test concurrency and one gate at a time, streams its output and
# returns its exact exit code. The full suite's S3 wire tests need a RustFS endpoint: the host
# needs a running Docker daemon for gate.sh to start RustFS (or a caller-supplied CONVEYOR_S3_*
# endpoint reachable from the host); without either, gate.sh refuses by name before any service
# starts.
#
# With a comma-separated host list (two or more hosts), the wrapper probes each host, pushes the
# refs to the reachable ones, and runs the runner on each with WAIT=0 so a held lock (exit 75)
# falls through to the next free host; every host busy until GATE_REMOTE_QUEUE expires exits 75.
# A gate verdict (any non-zero exit other than 75/69/255) is propagated as-is and never retried on
# another host. A single host keeps the blocking wait on that host's lock.
#
# Unreachable host(s): when no host in the list is reachable it exits 69 with a clear message; it
# never silently falls back to a local run.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT" || exit 69
COMMON="$(git rev-parse --path-format=absolute --git-common-dir)"
REPO_NAME="$(basename "$(dirname "$COMMON")")"
RUNNER="$ROOT/scripts/ci/gate-remote-full-runner.sh"
SSH_BIN="${GATE_REMOTE_SSH:-ssh}"
BETTERLEAKS_VERSION="1.10.1"

HOSTS_RAW="${GATE_REMOTE_HOST:-m1}"
WAIT="${GATE_REMOTE_QUEUE:-600}"
POLL="${GATE_REMOTE_POLL_INTERVAL:-3}"
TASK="${GATE_REMOTE_TASK:-gate}"
PROVISION=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    --provision) PROVISION=1 ;;
    --host) shift; HOSTS_RAW="${1:-}" ;;
    --host=*) HOSTS_RAW="${1#--host=}" ;;
    --task) shift; TASK="${1:-}" ;;
    --task=*) TASK="${1#--task=}" ;;
    --no-fetch) ;;
    -h|--help) sed -n '2,21p' "$0"; exit 0 ;;
    *) echo "gate-remote-full: unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

HOST_LIST=""
for h in $(printf '%s' "$HOSTS_RAW" | tr ',' ' '); do
  case "$h" in
    ''|*[!A-Za-z0-9._-]*) echo "gate-remote-full: invalid host '$h'" >&2; exit 2 ;;
  esac
  HOST_LIST="${HOST_LIST:+$HOST_LIST }$h"
done
if [ -z "$HOST_LIST" ]; then
  echo "gate-remote-full: invalid host '$HOSTS_RAW'" >&2
  exit 2
fi
HOST_COUNT=0
for h in $HOST_LIST; do HOST_COUNT=$((HOST_COUNT + 1)); done
case "$REPO_NAME" in
  ''|*[!A-Za-z0-9._-]*) echo "gate-remote-full: unsupported repo name '$REPO_NAME'" >&2; exit 2 ;;
esac
case "$WAIT" in
  ''|*[!0-9]*) echo "gate-remote-full: GATE_REMOTE_QUEUE must be seconds" >&2; exit 2 ;;
esac
case "$POLL" in
  ''|*[!0-9]*) echo "gate-remote-full: GATE_REMOTE_POLL_INTERVAL must be seconds" >&2; exit 2 ;;
esac
case "$TASK" in
  gate) ;;
  *) echo "gate-remote-full: unsupported task '$TASK' (only --task gate; gate-affected remote is scripts/ci/gate-remote.sh)" >&2; exit 2 ;;
esac

ssh_remote_for() {
  local host="$1"
  shift
  "$SSH_BIN" -o BatchMode=yes -o ConnectTimeout=10 \
    -o ServerAliveInterval=30 -o ServerAliveCountMax=10 "$host" "$@"
}

provision_one() {
  local host="$1" rc=0
  ssh_remote_for "$host" "bash -s -- '$REPO_NAME' '$BETTERLEAKS_VERSION'" <<'REMOTE' || rc=$?
set -uo pipefail
REPO_NAME="$1"
BL_VERSION="$2"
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
mkdir -p "$HOME/gate/logs" "$HOME/gate/$REPO_NAME" || exit 1
if [ ! -d "$HOME/gate/$REPO_NAME/.git" ]; then
  git -C "$HOME/gate/$REPO_NAME" init -q || exit 1
  git -C "$HOME/gate/$REPO_NAME" config user.name georgedekker
  git -C "$HOME/gate/$REPO_NAME" config user.email georgiedekker@users.noreply.github.com
  echo "provision: initialised $HOME/gate/$REPO_NAME"
fi
fail=0
if [ -x /opt/homebrew/opt/postgresql@19/bin/postgres ]; then
  echo "provision: postgresql@19 present ($(/opt/homebrew/opt/postgresql@19/bin/postgres --version))"
else
  echo "provision: installing postgresql@19"
  brew install postgresql@19 || fail=1
fi
if command -v redis-server >/dev/null 2>&1; then echo "provision: redis-server present"; else echo "provision: redis-server missing" >&2; fail=1; fi
if [ -x "$HOME/.claude/scripts/cargo-guard.py" ]; then echo "provision: cargo-guard.py present"; else echo "provision: $HOME/.claude/scripts/cargo-guard.py missing" >&2; fail=1; fi
if command -v docker >/dev/null 2>&1 && docker info >/dev/null 2>&1; then
  echo "provision: Docker present (the full gate starts RustFS for the S3 wire tests)"
else
  echo "provision: note — Docker unavailable; the full gate's S3 wire tests need a RustFS endpoint, so gate.sh will refuse unless a CONVEYOR_S3_* endpoint is supplied on the host"
fi
if command -v cargo-nextest >/dev/null 2>&1; then
  echo "provision: cargo-nextest present ($(cargo-nextest nextest --version 2>/dev/null | head -1))"
else
  echo "provision: cargo-nextest missing (cargo install cargo-nextest --locked)" >&2; fail=1
fi
if command -v cargo-audit >/dev/null 2>&1; then
  echo "provision: cargo-audit present ($(cargo-audit --version 2>/dev/null | head -1))"
else
  echo "provision: note — cargo-audit missing; the full gate reports it skipped"
fi
if command -v betterleaks >/dev/null 2>&1; then
  got="$(betterleaks version 2>/dev/null | head -1 | tr -d '[:space:]')"
  if [ "$got" = "$BL_VERSION" ]; then
    echo "provision: betterleaks $got present"
  else
    echo "provision: betterleaks $got found; the remote full gate requires $BL_VERSION (https://github.com/betterleaks/betterleaks)" >&2
    fail=1
  fi
else
  echo "provision: betterleaks $BL_VERSION missing; install the pinned release (https://github.com/betterleaks/betterleaks)" >&2
  fail=1
fi
toolchain="1.100.0"
if [ -f "$HOME/gate/$REPO_NAME/rust-toolchain.toml" ]; then
  got="$(sed -n 's/^channel[[:space:]]*=[[:space:]]*"\(.*\)"/\1/p' "$HOME/gate/$REPO_NAME/rust-toolchain.toml" | head -1)"
  [ -n "$got" ] && toolchain="$got"
fi
if ! rustup toolchain list 2>/dev/null | grep -q "^${toolchain}-"; then
  echo "provision: installing Rust $toolchain"
  rustup toolchain install "$toolchain" --component clippy rustfmt || fail=1
fi
installed="$(rustup component list --toolchain "$toolchain" --installed 2>/dev/null || true)"
case "$installed" in *clippy*) ;; *) echo "provision: adding clippy to $toolchain"; rustup component add clippy --toolchain "$toolchain" || fail=1 ;; esac
case "$installed" in *rustfmt*) ;; *) echo "provision: adding rustfmt to $toolchain"; rustup component add rustfmt --toolchain "$toolchain" || fail=1 ;; esac
echo "provision: rust $toolchain clippy/rustfmt ready"
[ "$fail" -eq 0 ] || exit 1
echo "provision: OK"
REMOTE
  return "$rc"
}

if [ "$PROVISION" = 1 ]; then
  rc=0
  for h in $HOST_LIST; do
    [ "$HOST_COUNT" -gt 1 ] && echo "gate-remote-full: provisioning host $h"
    provision_one "$h" || rc=$?
  done
  exit "$rc"
fi

HEAD_SHA="$(git rev-parse --verify --quiet "${HEAD:-HEAD}^{commit}")" || { echo "gate-remote-full: HEAD does not resolve" >&2; exit 2; }
BASE_SHA="$(git rev-parse --verify --quiet "${BASE:-origin/main}^{commit}")" || { echo "gate-remote-full: BASE (${BASE:-origin/main}) does not resolve" >&2; exit 2; }
MAIN_SHA="$(git rev-parse --verify --quiet origin/main^{commit} 2>/dev/null || echo "$BASE_SHA")"
CURRENT="$(git rev-parse HEAD)"
if [ "$CURRENT" != "$HEAD_SHA" ]; then
  echo "gate-remote-full: HEAD ($HEAD_SHA) is not the checked-out commit ($CURRENT); check it out first" >&2
  exit 2
fi
if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  echo "gate-remote-full: tracked changes present in $ROOT; the remote gate runs the committed HEAD." >&2
  echo "  Commit or stash them, then re-run." >&2
  exit 2
fi
if [ ! -f "$RUNNER" ]; then
  echo "gate-remote-full: missing $RUNNER" >&2
  exit 2
fi

REACHABLE=""
UNREACHABLE=""
for h in $HOST_LIST; do
  if ssh_remote_for "$h" true >/dev/null 2>&1; then
    REACHABLE="${REACHABLE:+$REACHABLE }$h"
  else
    UNREACHABLE="${UNREACHABLE:+$UNREACHABLE }$h"
  fi
done
if [ -z "$REACHABLE" ]; then
  if [ "$HOST_COUNT" -eq 1 ]; then
    echo "gate-remote-full: cannot reach $HOST_LIST over ssh (exit 255); not falling back to a local gate." >&2
    echo "  Retry when $HOST_LIST is online, or run locally on purpose: unset GATE_FULL_REMOTE and run bash scripts/ci/gate.sh" >&2
  else
    echo "gate-remote-full: cannot reach any gate host over ssh ($HOST_LIST); not falling back to a local gate." >&2
  fi
  exit 69
fi
if [ -n "$UNREACHABLE" ]; then
  echo "gate-remote-full: cannot reach $UNREACHABLE over ssh (exit 255); skipping it in the host pool" >&2
fi

# #3570: the gate host has no origin; push the immutable design-pack-data-at/* pin tags the
# publisher writes so resolve-design-pack-data.sh finds the base's tag by first-parent ancestry.
# Fetch them BEFORE the transfer clone below: the clone copies the repo's refs, so an
# origin-only pin tag is carried on the first run rather than only after a failed push left
# the fetched tags behind in the shared checkout.
git fetch -q origin "+refs/tags/design-pack-data-at/*:refs/tags/design-pack-data-at/*" 2>/dev/null || true

TMP="$(mktemp -d "${TMPDIR:-/tmp}/gate-remote-full.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

# A throwaway bare clone carries the objects to push without running the repo's git hooks
# (those are for pushes to origin, not for this internal transfer) and without touching the
# shared checkout. --shared hard-links objects and copies nothing.
if ! git clone -q --bare --shared "$ROOT" "$TMP/repo.git"; then
  echo "gate-remote-full: could not prepare the transfer clone" >&2
  exit 69
fi

refspecs=(
  "+$HEAD_SHA:refs/gate/head"
  "+$BASE_SHA:refs/gate/base"
  "+$MAIN_SHA:refs/gate/main"
)
# The gate host's design-pack check (check 1b) reads refs/heads/design-pack-live. A shared
# checkout's local branch can be stale (built from an old main), so refresh the origin
# remote-tracking ref best-effort and prefer it: the origin tip is what the design pack is
# published from. A stale local branch must never win over origin; fall back to it only when
# origin has no design-pack-live ref, and push no pack ref at all when neither resolves.
# The fetch is best-effort and quiet: offline or no origin must never fail the wrapper.
git fetch -q origin "+refs/heads/design-pack-live:refs/remotes/origin/design-pack-live" 2>/dev/null || true
DPL="$(git rev-parse --verify --quiet refs/remotes/origin/design-pack-live^{commit} 2>/dev/null || git rev-parse --verify --quiet refs/heads/design-pack-live^{commit} 2>/dev/null || true)"
if [ -n "$DPL" ]; then
  refspecs+=("+$DPL:refs/heads/design-pack-live")
fi
# #3479: while no design-pack-data-at/<sha> tag exists, pin mode bootstraps from the staging
# bundle refs/heads/design-pack-data; the gate host has no origin remote, so push the current
# origin tip the same way and prefer it over any stale local staging branch.
git fetch -q origin "+refs/heads/design-pack-data:refs/remotes/origin/design-pack-data" 2>/dev/null || true
DPD="$(git rev-parse --verify --quiet refs/remotes/origin/design-pack-data^{commit} 2>/dev/null || git rev-parse --verify --quiet refs/heads/design-pack-data^{commit} 2>/dev/null || true)"
if [ -n "$DPD" ]; then
  refspecs+=("+$DPD:refs/heads/design-pack-data")
fi
for _pin in $(git for-each-ref --format='%(refname)' 'refs/tags/design-pack-data-at/*'); do
  refspecs+=("+$_pin:$_pin")
done

LIVE=""
for h in $REACHABLE; do
  URL="${GATE_REMOTE_URL:-$h:gate/$REPO_NAME}"
  if git --git-dir="$TMP/repo.git" push --quiet "$URL" "${refspecs[@]}" 2>/dev/null; then
    LIVE="${LIVE:+$LIVE }$h"
  elif [ "$HOST_COUNT" -eq 1 ]; then
    echo "gate-remote-full: push to $URL failed; if the remote repo is missing run: bash scripts/ci/gate-remote-full.sh --provision" >&2
    exit 69
  else
    echo "gate-remote-full: push to $URL failed; skipping host $h (if the remote repo is missing run: bash scripts/ci/gate-remote-full.sh --host $h --provision)" >&2
  fi
done
if [ -z "$LIVE" ]; then
  echo "gate-remote-full: push failed for every reachable gate host ($REACHABLE); if the remote repos are missing run: bash scripts/ci/gate-remote-full.sh --provision" >&2
  exit 69
fi

if [ "$HOST_COUNT" -eq 1 ]; then
  ssh_remote_for "$HOST_LIST" "bash -s -- '$REPO_NAME' '$HEAD_SHA' '$BASE_SHA' '$MAIN_SHA' '$WAIT' '$TASK'" < "$RUNNER"
  rc=$?
  if [ "$rc" -eq 255 ]; then
    echo "gate-remote-full: ssh to $HOST_LIST failed during the run (exit 255); no verdict — retry" >&2
  fi
  exit "$rc"
fi

# Host pool: try each live host with WAIT=0; the runner answers 75 at once for a held lock.
# The first pass always runs (so GATE_REMOTE_QUEUE=0 still tries every host once).
DEADLINE=$(( $(date +%s) + WAIT ))
while :; do
  NEXT_LIVE=""
  for h in $LIVE; do
    rc=0
    ssh_remote_for "$h" "bash -s -- '$REPO_NAME' '$HEAD_SHA' '$BASE_SHA' '$MAIN_SHA' '0' '$TASK'" < "$RUNNER" || rc=$?
    case "$rc" in
      0)
        exit 0
        ;;
      75)
        NEXT_LIVE="${NEXT_LIVE:+$NEXT_LIVE }$h"
        ;;
      69|255)
        echo "gate-remote-full: host $h unavailable (exit $rc); dropping it from the pool" >&2
        ;;
      *)
        # A gate verdict (failure, usage, ...) is propagated as-is and never retried elsewhere.
        exit "$rc"
        ;;
    esac
  done
  LIVE="$NEXT_LIVE"
  if [ -z "$LIVE" ]; then
    echo "gate-remote-full: no gate host available in the pool ($HOST_LIST)" >&2
    exit 69
  fi
  if [ "$(date +%s)" -ge "$DEADLINE" ]; then
    echo "GATE BUSY: all gate hosts busy ($LIVE); waited ${WAIT}s" >&2
    exit 75
  fi
  [ "$POLL" -gt 0 ] && sleep "$POLL"
done
