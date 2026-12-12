#!/usr/bin/env bash
# apt-install.sh <pkg>...
#
# Install Debian packages on a GitHub-hosted runner without turning runner
# infrastructure problems into product-looking reds.
#
# Why the lock timeout and the retries exist: a GitHub-hosted runner may still
# be running unattended-upgrades, which holds the dpkg frontend lock, or it may
# answer from a stale mirror index. On 2026-12-10 (merge-queue gate run
# 48557610691) the plain `sudo apt-get update -qq && sudo apt-get install -y -qq
# pandoc` exited 100 with `E: Unable to locate package pandoc` and read like a
# defect in the change under test. `-o DPkg::Lock::Timeout=180` makes apt wait
# for the lock instead of failing instantly, and `-o Acquire::Retries=3` lets
# apt ride out a transient mirror failure. The bounded retry loop covers the
# case where the lock outlives a single apt invocation.
#
# On final failure this prints exactly one line to stdout:
#   INFRA-CLASS: apt <lock|mirror|package|other>
# which the P2 failure classifier reads to label the red as infrastructure.
#
# Exit codes: 0 installed (or already installed), 2 usage, 1 install failed.
set -euo pipefail

if [ "$#" -eq 0 ]; then
  echo "usage: $(basename "$0") <pkg>..." >&2
  exit 2
fi

APT_OPTS=(-o DPkg::Lock::Timeout=180 -o Acquire::Retries=3)

# Exponential backoff between attempts; overridable so tests need not sleep.
if [ -n "${APT_INSTALL_BACKOFF:-}" ]; then
  read -r -a BACKOFFS <<<"${APT_INSTALL_BACKOFF}"
else
  BACKOFFS=(5 15)
fi

# Idempotent: if every package is already installed, touch apt not at all.
installed=1
for pkg in "$@"; do
  status="$(dpkg-query -W -f='${Status}' "$pkg" 2>/dev/null || true)"
  if [ "$status" != "install ok installed" ]; then
    installed=0
    break
  fi
done
if [ "$installed" -eq 1 ]; then
  echo "apt-install: already installed: $*"
  exit 0
fi

classify() {
  local lower
  lower="$(printf '%s' "$1" | tr '[:upper:]' '[:lower:]')"
  case "$lower" in
    *"could not get lock"* | *"unable to acquire"*"lock"* | *"dpkg frontend lock"* | *"lock-frontend"*)
      echo lock ;;
    *"unable to locate package"* | *"no installation candidate"*)
      echo package ;;
    *"failed to fetch"* | *"could not resolve"* | *"temporary failure resolving"* | \
      *"hash sum mismatch"* | *"connection failed"* | *"404  not found"* | *"mirror"*)
      echo mirror ;;
    *)
      echo other ;;
  esac
}

log="$(mktemp "${TMPDIR:-/tmp}/apt-install.XXXXXX")"
trap 'rm -f "$log"' EXIT

# ⛔ Who runs apt. Root needs nothing; a GitHub-hosted runner's user has passwordless sudo, and
# `-n` fails fast instead of hanging on a prompt nobody can answer. Measured on run 48576713486:
# without the prefix every attempt died at `E: Could not open lock file /var/lib/apt/lists/lock -
# open (13: Permission denied)`, which read as a BPMN schema failure in the change under test.
# `APT_INSTALL_SUDO` overrides the choice for the test, which stubs `apt-get` on PATH.
if [ -n "${APT_INSTALL_SUDO+set}" ]; then
  SUDO="$APT_INSTALL_SUDO"
elif [ "$(id -u)" -eq 0 ]; then
  SUDO=""
else
  SUDO="sudo -n"
fi

apt_run() {
  if [ -n "$SUDO" ]; then
    # shellcheck disable=SC2086  # `$SUDO` is a word list ("sudo -n"), deliberately unquoted.
    $SUDO apt-get "$@"
  else
    apt-get "$@"
  fi
}

# A GitHub-hosted runner image configures packages.microsoft.com for a distro the feed does not
# publish, so its InRelease answers 403 and `apt-get update` aborts every other repository's
# result with it (runs 48750403967, 48828619481). The feed carries none of the distro packages
# this helper installs, so when the update log names it, drop it once and let the retry measure
# the remaining repositories. `APT_SOURCES_DIR` is overridable for the test.
APT_SOURCES_DIR="${APT_SOURCES_DIR:-/etc/apt/sources.list.d}"
drop_broken_microsoft_feed() {
  grep -q 'packages\.microsoft\.com' "$log" || return 0
  # The removal is best-effort: if it fails, the retry still measures the feed and the final
  # failure still prints INFRA-CLASS instead of dying inside this function.
  if [ -n "$SUDO" ]; then
    # shellcheck disable=SC2086  # `$SUDO` is a word list ("sudo -n"), deliberately unquoted.
    $SUDO rm -f "$APT_SOURCES_DIR"/microsoft*.list || true
  else
    rm -f "$APT_SOURCES_DIR"/microsoft*.list || true
  fi
}

attempt=0
while [ "$attempt" -lt 3 ]; do
  attempt=$((attempt + 1))
  if apt_run "${APT_OPTS[@]}" update >>"$log" 2>&1 &&
     apt_run "${APT_OPTS[@]}" install -y --no-install-recommends "$@" >>"$log" 2>&1; then
    echo "apt-install: installed: $*"
    exit 0
  fi
  if [ "$attempt" -lt 3 ]; then
    drop_broken_microsoft_feed
    delay="${BACKOFFS[$((attempt - 1))]:-15}"
    echo "apt-install: attempt ${attempt} failed; retrying in ${delay}s" >&2
    sleep "$delay"
  fi
done

reason="$(classify "$(cat "$log")")"
cat "$log" >&2
echo "INFRA-CLASS: apt ${reason}"
exit 1
