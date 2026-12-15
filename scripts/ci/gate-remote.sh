#!/usr/bin/env bash
# gate-remote.sh — run scripts/ci/gate-affected.sh on a remote host over tailnet SSH.
#
# Usage:
#   GATE_AFFECTED_REMOTE=m1 bash scripts/ci/gate-affected.sh          # routed here
#   bash scripts/ci/gate-remote.sh [--host m1] [--provision]
#
# It pushes the exact local HEAD and BASE commits to a private checkout on the remote host
# (~/gate/<repo>), checks that commit out there, runs gate-affected.sh with a private cargo
# target, an ephemeral Postgres 19 + Redis, one gate at a time, streams its output and returns
# its exact exit code. On success it writes the local worktree's conveyor-gate-ok stamp
# (scripts/ci/gate-stamp.sh format) so block-ungated-pr.py sees the pass.
#
# Unreachable host: exits 69 with a clear message; it never silently falls back to a local run.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT" || exit 69
COMMON="$(git rev-parse --path-format=absolute --git-common-dir)"
REPO_NAME="$(basename "$(dirname "$COMMON")")"
RUNNER="$ROOT/scripts/ci/gate-remote-runner.sh"
SSH_BIN="${GATE_REMOTE_SSH:-ssh}"

HOST="${GATE_REMOTE_HOST:-${GATE_AFFECTED_REMOTE:-m1}}"
WAIT="${GATE_REMOTE_QUEUE:-600}"
PROVISION=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    --provision) PROVISION=1 ;;
    --host) shift; HOST="${1:-}" ;;
    --host=*) HOST="${1#--host=}" ;;
    --no-fetch) ;;
    -h|--help) sed -n '2,16p' "$0"; exit 0 ;;
    *) echo "gate-remote: unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

case "$HOST" in
  ''|*[!A-Za-z0-9._-]*) echo "gate-remote: invalid host '$HOST'" >&2; exit 2 ;;
esac
case "$REPO_NAME" in
  ''|*[!A-Za-z0-9._-]*) echo "gate-remote: unsupported repo name '$REPO_NAME'" >&2; exit 2 ;;
esac
case "$WAIT" in
  ''|*[!0-9]*) echo "gate-remote: GATE_REMOTE_QUEUE must be seconds" >&2; exit 2 ;;
esac

ssh_remote() {
  "$SSH_BIN" -o BatchMode=yes -o ConnectTimeout=10 \
    -o ServerAliveInterval=30 -o ServerAliveCountMax=10 "$HOST" "$@"
}

provision() {
  local rc=0
  ssh_remote "bash -s -- '$REPO_NAME'" <<'REMOTE' || rc=$?
set -uo pipefail
REPO_NAME="$1"
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
mkdir -p "$HOME/gate/logs" "$HOME/gate/$REPO_NAME" || exit 1
if [ ! -d "$HOME/gate/$REPO_NAME/.git" ]; then
  git -C "$HOME/gate/$REPO_NAME" init -q || exit 1
  git -C "$HOME/gate/$REPO_NAME" config user.name georgedekker
  git -C "$HOME/gate/$REPO_NAME" config user.email georgedekker@users.noreply.github.com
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
  provision
  exit $?
fi

HEAD_SHA="$(git rev-parse --verify --quiet "${HEAD:-HEAD}^{commit}")" || { echo "gate-remote: HEAD does not resolve" >&2; exit 2; }
BASE_SHA="$(git rev-parse --verify --quiet "${BASE:-origin/main}^{commit}")" || { echo "gate-remote: BASE (${BASE:-origin/main}) does not resolve" >&2; exit 2; }
MAIN_SHA="$(git rev-parse --verify --quiet origin/main^{commit} 2>/dev/null || echo "$BASE_SHA")"
CURRENT="$(git rev-parse HEAD)"
if [ "$CURRENT" != "$HEAD_SHA" ]; then
  echo "gate-remote: HEAD ($HEAD_SHA) is not the checked-out commit ($CURRENT); check it out first" >&2
  exit 2
fi
if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  echo "gate-remote: tracked changes present in $ROOT; the remote gate runs the committed HEAD." >&2
  echo "  Commit or stash them, then re-run." >&2
  exit 2
fi
if [ ! -f "$RUNNER" ]; then
  echo "gate-remote: missing $RUNNER" >&2
  exit 2
fi

if ! ssh_remote true; then
  echo "gate-remote: cannot reach $HOST over ssh (exit 255); not falling back to a local gate." >&2
  echo "  Retry when $HOST is online, or run locally on purpose: GATE_AFFECTED_REMOTE= bash scripts/ci/gate-affected.sh" >&2
  exit 69
fi

TMP="$(mktemp -d "${TMPDIR:-/tmp}/gate-remote.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

# A throwaway bare clone carries the objects to push without running the repo's git hooks
# (those are for pushes to origin, not for this internal transfer) and without touching the
# shared checkout. --shared hard-links objects and copies nothing.
if ! git clone -q --bare --shared "$ROOT" "$TMP/repo.git"; then
  echo "gate-remote: could not prepare the transfer clone" >&2
  exit 69
fi

refspecs=(
  "+$HEAD_SHA:refs/gate/head"
  "+$BASE_SHA:refs/gate/base"
  "+$MAIN_SHA:refs/gate/main"
)
DPL="$(git rev-parse --verify --quiet refs/heads/design-pack-live^{commit} 2>/dev/null || git rev-parse --verify --quiet refs/remotes/origin/design-pack-live^{commit} 2>/dev/null || true)"
if [ -n "$DPL" ]; then
  refspecs+=("+$DPL:refs/heads/design-pack-live")
fi
URL="${GATE_REMOTE_URL:-$HOST:gate/$REPO_NAME}"
if ! git --git-dir="$TMP/repo.git" push --quiet "$URL" "${refspecs[@]}"; then
  echo "gate-remote: push to $URL failed; if the remote repo is missing run: bash scripts/ci/gate-remote.sh --provision" >&2
  exit 69
fi

ssh_remote "bash -s -- '$REPO_NAME' '$HEAD_SHA' '$BASE_SHA' '$MAIN_SHA' '$WAIT'" < "$RUNNER"
rc=$?

if [ "$rc" -eq 0 ]; then
  now="$(git rev-parse HEAD)"
  if [ "$now" != "$HEAD_SHA" ]; then
    echo "gate-remote: HEAD moved during the remote run ($now != $HEAD_SHA); not stamping" >&2
    exit 1
  fi
  printf '%s %s\n' "$HEAD_SHA" "$(date +%s)" > "$(git rev-parse --absolute-git-dir)/conveyor-gate-ok"
  echo "gate-remote: OK — local gate stamp written for ${HEAD_SHA:0:12}"
elif [ "$rc" -eq 255 ]; then
  echo "gate-remote: ssh to $HOST failed during the run (exit 255); no verdict — retry" >&2
fi
exit "$rc"
