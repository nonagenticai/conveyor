#!/usr/bin/env bash
# T13 WP2 (conveyor#4075, wp:3082b7a6) — CON-08: the tool platform's proof never compiles locally.
#
# @verify=T13.CON08.1 — off a GitHub-hosted runner the S3 proof refuses before it starts anything
# @verify=T13.CON08.2 — on a GitHub-hosted runner the proof still runs both wire targets
#
# Behavioural and offline: the real scripts/prove-s3.sh runs with recording stand-ins for cargo,
# docker and curl first on PATH, so a call that should not happen is seen, not inferred.
#
# Usage: bash scripts/ci/tests/t13_no_local_rust_compile.sh [T13.CON08.1|T13.CON08.2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  "" | T13.CON08.1 | T13.CON08.2) ;;
  *) echo "t13_no_local_rust_compile: unknown scenario: $only" >&2; exit 2 ;;
esac

tmp="$(mktemp -d "${TMPDIR:-/tmp}/t13-con08.XXXXXX")"
trap 'rm -r "$tmp"' EXIT
mkdir "$tmp/bin" "$tmp/home"
for tool in cargo docker curl; do
  printf '#!/bin/sh\necho "%s $*" >> "$CALLS"\n' "$tool" > "$tmp/bin/$tool"
  chmod +x "$tmp/bin/$tool"
done

prove() { # <calls file> [NAME=value ...] — the script's exit status is the function's
  local calls="$1"
  shift
  : > "$calls"
  env -u GITHUB_ACTIONS -u RUNNER_ENVIRONMENT -u CONVEYOR_S3_BACKEND \
    HOME="$tmp/home" PATH="$tmp/bin:$PATH" CALLS="$calls" "$@" \
    bash scripts/prove-s3.sh > "$tmp/out" 2>&1
}

fail() { echo "FAIL: $1"; sed 's/^/  /' "$tmp/out"; exit 1; }

if [ -z "$only" ] || [ "$only" = T13.CON08.1 ]; then
  for host in "" "GITHUB_ACTIONS=true" "GITHUB_ACTIONS=true RUNNER_ENVIRONMENT=self-hosted" \
    "RUNNER_ENVIRONMENT=github-hosted"; do
    rc=0
    # shellcheck disable=SC2086 # each word is one NAME=value argument
    prove "$tmp/calls" $host || rc=$?
    [ "$rc" -eq 3 ] || fail "T13.CON08.1 host '$host' exited $rc, not 3"
    [ ! -s "$tmp/calls" ] || fail "T13.CON08.1 host '$host' ran: $(tr '\n' ';' < "$tmp/calls")"
    grep -q 'gate-evidence.yml' "$tmp/out" || fail "T13.CON08.1 the refusal names no route"
  done
  echo "ok: T13.CON08.1 four non-hosted environments are refused with nothing started"
fi

if [ -z "$only" ] || [ "$only" = T13.CON08.2 ]; then
  prove "$tmp/calls" GITHUB_ACTIONS=true RUNNER_ENVIRONMENT=github-hosted \
    || fail "T13.CON08.2 the hosted run did not finish"
  for target in s3_wire:: tool_job_storage::; do
    grep -q "^cargo test .* $target " "$tmp/calls" || fail "T13.CON08.2 $target did not run"
  done
  echo "ok: T13.CON08.2 the hosted run executes both wire targets"
fi
