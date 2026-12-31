#!/usr/bin/env bash
# gate-on-host.sh — run the full local gate (gate-affected.sh) on a build machine (#4619).
#
#   bash scripts/ci/gate-on-host.sh
#
# It judges the checked-out commit, which must be pushed, against origin/main (or BASE=<ref> for a
# stacked branch). A real pass writes this worktree's normal gate stamp.
#
# Which machines: GATE_HOSTS="first,second", or one name per line in the untracked file
# ~/.config/conveyor/gate-hosts (GATE_HOSTS_FILE names another file). A name is an ssh destination;
# addresses, users and keys belong in ~/.ssh/config. They are tried in that order. The machine you
# start this on is always refused, and there is no fallback to a local run.
#
# Exit codes: 2 refused before a gate ran (configuration, uncommitted or unpushed work, own machine);
#   75 every reachable machine stayed busy for GATE_HOST_WAIT seconds (600);
#   69 no machine was reachable and usable, or the run gave no verdict;
#   otherwise exactly the gate's own exit code. The last line says which of these it was, because a
#   gate can exit 2, 69 or 75 itself. One exception: a gate that exits 0 although a Rust step was
#   refused, or without stamping the commit, is no pass and exits 1.
#
# GATE_HOST_POLL (15): seconds between rounds while all are busy. GATE_HOST_MAX_SECONDS (5400): the
# longest one gate may take. The full output is kept in this worktree's git directory.
# Machines are called by their position in the list, and their home directory is shown as ~, so the
# output can be pasted without naming them. The log file also holds what ssh and git said; that can
# name a machine, so do not publish the file.
set -uo pipefail

say() { echo "gate-on-host: $*"; }
refuse() { say "REFUSED — $*" >&2; exit 2; }

case "${1:-}" in -h|--help) sed -n '2,/^set -/{/^#/p;}' "$0"; exit 0 ;; esac
ROOT="$(git rev-parse --show-toplevel)" || refuse "not in a git checkout"
cd "$ROOT" || exit 2
# A run starts without a stamp: red, no verdict or a refusal must not leave an earlier pass standing.
rm -f "$(git rev-parse --absolute-git-dir)/conveyor-gate-ok" || refuse "cannot remove the stamp of an earlier run"
[ "$#" -eq 0 ] || refuse "unknown argument: $1 (see --help)"

WAIT="${GATE_HOST_WAIT:-600}" POLL="${GATE_HOST_POLL:-15}" MAX_SECONDS="${GATE_HOST_MAX_SECONDS:-5400}"
for number in "$WAIT" "$POLL" "$MAX_SECONDS"; do
  case "$number" in ''|*[!0-9]*) refuse "GATE_HOST_WAIT, GATE_HOST_POLL and GATE_HOST_MAX_SECONDS are whole seconds" ;; esac
done

# ── the machines ─────────────────────────────────────────────────────────────────────────────
HOSTS_FILE="${GATE_HOSTS_FILE:-${XDG_CONFIG_HOME:-$HOME/.config}/conveyor/gate-hosts}"
if [ -n "${GATE_HOSTS:-}" ]; then
  listed="$(printf '%s' "$GATE_HOSTS" | tr ',' ' ')"
elif [ -r "$HOSTS_FILE" ]; then
  listed="$(sed 's/#.*//' "$HOSTS_FILE")"
else
  listed=""
fi
HOSTS=()
set -f
for host in $listed; do
  case "$host" in
    -*|*[!A-Za-z0-9._@-]*) refuse "a configured build machine is not a plain ssh destination: '$host'" ;;
  esac
  HOSTS+=("$host")
done
set +f
if [ "${#HOSTS[@]}" -eq 0 ]; then
  refuse "no build machine is configured. Set GATE_HOSTS=\"first,second\", or write one ssh destination per line in $HOSTS_FILE"
fi

# ── the commit ───────────────────────────────────────────────────────────────────────────────
RUNNER="$ROOT/scripts/ci/gate-on-host-runner.sh"
[ -r "$RUNNER" ] || refuse "$RUNNER is missing"
GITDIR="$(git rev-parse --absolute-git-dir)"
LOG="$GITDIR/gate-on-host.log"
HEAD_SHA="$(git rev-parse --verify --quiet 'HEAD^{commit}')" || refuse "HEAD does not resolve"
if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  refuse "tracked files have uncommitted changes; commit and push them first, the gate judges a commit"
fi
untracked="$(git ls-files --others --exclude-standard | grep -c '')"
[ "$untracked" -eq 0 ] || say "note: $untracked untracked file(s) are not part of the commit and are not judged"

git fetch -q origin "+refs/heads/main:refs/remotes/origin/main" || refuse "cannot fetch main from origin"
pushed="$(git ls-remote origin)" || refuse "cannot read origin, so cannot tell whether $HEAD_SHA is pushed"
if ! grep -q "^$HEAD_SHA" <<<"$pushed" \
    && [ -z "$(git for-each-ref --contains "$HEAD_SHA" --count=1 refs/remotes/origin)" ]; then
  refuse "$HEAD_SHA is not on origin; push the branch first"
fi
MAIN_SHA="$(git rev-parse --verify --quiet 'refs/remotes/origin/main^{commit}')" || refuse "origin/main does not resolve"
BASE_SHA="$(git rev-parse --verify --quiet "${BASE:-origin/main}^{commit}")" || refuse "BASE ${BASE:-origin/main} does not resolve"

# The checkout on the machine gets the public form of the origin address, never a credential.
ORIGIN_URL="$(git remote get-url origin)"
case "$ORIGIN_URL" in
  *github.com[:/]*) ORIGIN_URL="https://github.com/${ORIGIN_URL##*github.com[:/]}" ;;
esac
case "$ORIGIN_URL" in *[!A-Za-z0-9._/:-]*) refuse "the origin address has characters this command does not pass on" ;; esac
REPO="$(basename "$ORIGIN_URL" .git)"

machine_id() {
  if command -v ioreg >/dev/null 2>&1; then
    ioreg -rd1 -c IOPlatformExpertDevice 2>/dev/null | sed -n 's/.*"IOPlatformUUID" = "\([^"]*\)".*/\1/p'
  elif [ -r /etc/machine-id ]; then
    cat /etc/machine-id
  fi
}
OWN_ID="$(machine_id)"
case "$OWN_ID" in ''|*[!A-Za-z0-9-]*) refuse "cannot identify this machine, so cannot rule it out as a build machine" ;; esac

# ── ssh ──────────────────────────────────────────────────────────────────────────────────────
NONCE="$(date +%s)-$$-$RANDOM"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/gate-on-host.XXXXXX")" || exit 2
SSH_OPTS="-o BatchMode=yes -o ConnectTimeout=10 -o ServerAliveInterval=30 -o ServerAliveCountMax=6"
export GIT_SSH_COMMAND="ssh $SSH_OPTS" GIT_SSH_VARIANT=ssh
SSH_PID=""

cleanup() { rm -rf -- "$TMP"; }
# Closing descriptor 9 tells the machine that nobody is waiting: it stops the gate and cleans up.
interrupted() {
  trap '' HUP INT TERM
  exec 9>&-
  local i=0
  if [ -n "$SSH_PID" ]; then
    say "interrupted; waiting for the build machine to clean up"
    while kill -0 "$SSH_PID" 2>/dev/null && [ "$i" -lt 60 ]; do sleep 0.5; i=$((i + 1)); done
    kill "$SSH_PID" 2>/dev/null
  fi
  exit "$1"
}
trap cleanup EXIT
trap 'interrupted 129' HUP
trap 'interrupted 130' INT
trap 'interrupted 143' TERM

# Read the runner's result line into KIND and DETAIL. No line: the connection gave no answer.
read_result() { # <file>
  KIND=lost DETAIL=""
  local line
  line="$(grep "^gate-on-host-result $NONCE " "$1" 2>/dev/null | tail -1)"
  [ -n "$line" ] || return 0
  line="${line#gate-on-host-result "$NONCE" }"
  KIND="${line%% *}"
  DETAIL="${line#"$KIND"}"
}

probe() { # <host>
  # shellcheck disable=SC2086 # the options are words
  ssh $SSH_OPTS "$1" "bash -s -- probe $NONCE $REPO $OWN_ID" <"$RUNNER" >"$TMP/probe" 2>>"$LOG"
  read_result "$TMP/probe"
}

# The transfer repository has no hooks and borrows this checkout's objects. Refs are per run, so
# no other run sees them; refs/gate-cache only keeps the next transfer small.
prepare_transfer() {
  local ref name
  git init -q --bare --template= "$TMP/send.git" && mkdir -p "$TMP/send.git/objects/info" || return 1
  printf '%s/objects\n' "$(git rev-parse --path-format=absolute --git-common-dir)" >"$TMP/send.git/objects/info/alternates"
  REFSPECS=("$HEAD_SHA:refs/gate-runs/$NONCE/head" "$BASE_SHA:refs/gate-runs/$NONCE/base" "$MAIN_SHA:refs/gate-runs/$NONCE/main")
  CACHE=("+$MAIN_SHA:refs/gate-cache/main")
  # The gate's design-pack check reads these; a missing one is that check's to report.
  git fetch -q origin "+refs/tags/design-pack-data-at/*:refs/tags/design-pack-data-at/*" 2>>"$LOG"
  for name in design-pack-live design-pack-data; do
    git fetch -q origin "+refs/heads/$name:refs/remotes/origin/$name" 2>>"$LOG"
    if ref="$(git rev-parse --verify --quiet "refs/remotes/origin/$name^{commit}")"; then
      REFSPECS+=("$ref:refs/gate-runs/$NONCE/heads/$name")
      CACHE+=("+$ref:refs/gate-cache/$name")
    fi
  done
  while read -r ref name; do
    [ -n "$ref" ] && REFSPECS+=("$ref:refs/gate-runs/$NONCE/${name#refs/}")
  done <<<"$(git for-each-ref --format='%(objectname) %(refname)' 'refs/tags/design-pack-data-at/*')"
  return 0
}

send_commit() { # <host>
  git --git-dir="$TMP/send.git" push -q "$1:gate/store/$REPO.git" "${REFSPECS[@]}" 2>>"$LOG" || return 1
  git --git-dir="$TMP/send.git" push -q "$1:gate/store/$REPO.git" "${CACHE[@]}" 2>>"$LOG"
  return 0
}

# Show and keep the output, with the machine's home directory (it holds a user name) written as ~.
# The runner names that directory first. Line by line, so the output stays live.
relay_output() {
  local line home="" tilde='~'
  while IFS= read -r line || [ -n "$line" ]; do
    case "$line" in "gate-on-host-home $NONCE "*) home="${line#gate-on-host-home "$NONCE" }"; continue ;; esac
    [ -z "$home" ] || line="${line//"$home"/$tilde}"
    printf '%s\n' "$line"
    printf '%s\n' "$line" >&8
  done 8>"$TMP/output"
}

run_gate() { # <host>
  local relay_pid
  rm -f "$TMP/in" "$TMP/out"
  mkfifo "$TMP/in" "$TMP/out" || exit 2
  relay_output <"$TMP/out" &
  relay_pid=$!
  # shellcheck disable=SC2086 # the options are words
  ssh $SSH_OPTS "$1" "bash -s -- run $NONCE $REPO $OWN_ID $HEAD_SHA $BASE_SHA $ORIGIN_URL $MAX_SECONDS" \
    <"$TMP/in" >"$TMP/out" 2>>"$LOG" &
  SSH_PID=$!
  exec 9>"$TMP/in"
  cat "$RUNNER" >&9 2>/dev/null
  wait "$SSH_PID"
  SSH_PID=""
  exec 9>&-
  wait "$relay_pid"
  cat "$TMP/output" >>"$LOG"
  read_result "$TMP/output"
}

finish() { # <rc> <stamped> <refused>
  if [ "$1" -ne 0 ]; then
    say "RED — the gate itself exited $1 for $HEAD_SHA; output: $LOG"
    exit "$1"
  fi
  if [ "$3" -ne 0 ]; then
    say "NOT A PASS — the gate exited 0, but $3 Rust step(s) were refused; no stamp written"
    exit 1
  fi
  if [ "$2" != yes ]; then
    say "NOT A PASS — the gate exited 0 without stamping $HEAD_SHA; no stamp written"
    exit 1
  fi
  if [ "$(git rev-parse HEAD)" != "$HEAD_SHA" ]; then
    say "PASS for $HEAD_SHA — NO STAMP: this checkout has moved to another commit"
    exit 0
  fi
  bash scripts/ci/gate-stamp.sh || { say "PASS for $HEAD_SHA, but the stamp could not be written"; exit 1; }
  say "PASS — the gate stamp is written for $HEAD_SHA"
  exit 0
}

# ── the pool ─────────────────────────────────────────────────────────────────────────────────
: >"$LOG" || refuse "cannot write $LOG"
prepare_transfer || refuse "cannot prepare the transfer"
# Ask for the history itself: a clone can be marked shallow and still hold all of what is sent.
git --git-dir="$TMP/send.git" rev-list "$HEAD_SHA" "$BASE_SHA" "$MAIN_SHA" >/dev/null 2>>"$LOG" \
  || refuse "this clone lacks part of the history to send (a shallow clone?); run: git fetch --unshallow"
total="${#HOSTS[@]}"
STATE=()
for host in "${HOSTS[@]}"; do STATE+=(new); done
deadline=$((SECONDS + WAIT))
while :; do
  busy=0
  for ((i = 0; i < total; i++)); do
    host="${HOSTS[$i]}" label="build machine $((i + 1)) of $total"
    [ "${STATE[$i]}" != dropped ] || continue
    if [ "${STATE[$i]}" = new ]; then
      probe "$host"
      case "$KIND" in
        ready) ;;
        self) refuse "$label is the machine you are on, or it cannot be identified; the gate never runs there. Remove it from the list" ;;
        lost) say "$label is unreachable; skipped"; STATE[$i]=dropped; continue ;;
        *) say "$label is not usable; skipped (see $LOG)"; cat "$TMP/probe" >>"$LOG"; STATE[$i]=dropped; continue ;;
      esac
    fi
    # A run deletes its refs when it ends, also when it only found the machine busy: send every time.
    if ! send_commit "$host"; then
      say "$label did not accept the commit; skipped (see $LOG)"
      STATE[$i]=dropped
      continue
    fi
    STATE[$i]=known
    say "$label: starting the gate for $HEAD_SHA"
    run_gate "$host"
    case "$KIND" in
      gate) # shellcheck disable=SC2086 # three words
        finish $DETAIL ;;
      busy) say "$label is busy"; busy=1 ;;
      timeout) say "NO VERDICT — the gate was stopped after ${MAX_SECONDS}s"; exit 69 ;;
      self) refuse "$label is the machine you are on, or it cannot be identified" ;;
      unusable) say "$label is not usable; skipped"; STATE[$i]=dropped ;;
      *) say "NO VERDICT from $label — the connection ended during the run; skipped (see $LOG)"; STATE[$i]=dropped ;;
    esac
  done
  if [ "$busy" -eq 0 ]; then
    say "NO VERDICT — no build machine is reachable and usable; nothing was run locally (see $LOG)" >&2
    exit 69
  fi
  if [ "$SECONDS" -ge "$deadline" ]; then
    say "GATE BUSY — every reachable build machine stayed busy for ${WAIT}s; try again later" >&2
    exit 75
  fi
  sleep "$POLL"
done
