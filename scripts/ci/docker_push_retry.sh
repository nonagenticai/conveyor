#!/usr/bin/env bash
# Upload an image tag (or log in to a registry) with bounded retry on transient registry errors (#4743).
#
# Why: one failed `docker push` after a successful image build cost the whole build and, because
# `latest` was not promoted, the deploy. Every upload goes through this script.
#
# Usage:
#   docker_push_retry.sh login REGISTRY USER     # registry token on stdin
#   docker_push_retry.sh REF [REF...]            # docker push each registry reference
# Env:
#   DOCKER_PUSH_ATTEMPTS    total attempts per operation (default 5)
#   DOCKER_PUSH_BASE_DELAY  first backoff in seconds (default 2; 0 disables the wait)
#   DOCKER_PUSH_MAX_DELAY   backoff cap in seconds (default 30)
#   DOCKER                  docker binary (default docker; the fixtures inject a fake)
#
# A passing error — a 5xx server error, a rate limit (429), a timeout, or a broken connection —
# is tried again after a growing wait; the log names the tag, the attempt and the error. Any
# other error (missing rights, unauthorized, anything not in that list) is tried once and the
# step fails with the registry's own message. A persistent passing error fails after the fixed
# number of attempts, naming the tag and that number. The non-zero exit stops the workflow's
# `set -euo pipefail` before `latest` can be moved.
set -uo pipefail

attempts="${DOCKER_PUSH_ATTEMPTS:-5}"
base_delay="${DOCKER_PUSH_BASE_DELAY:-2}"
max_delay="${DOCKER_PUSH_MAX_DELAY:-30}"
docker_bin="${DOCKER:-docker}"

is_passing_error() {
  grep -Eiq \
    -e '(^|[^0-9a-fA-F])5[0-9]{2}($|[^0-9a-fA-F])' \
    -e '(^|[^0-9a-fA-F])429($|[^0-9a-fA-F])' \
    -e 'too many requests|toomanyrequests|rate[ -]?limit' \
    -e 'timeout|timed out|deadline exceeded' \
    -e 'connection reset|connection refused|connection closed|broken pipe|unexpected eof|(^|[^a-z])eof($|[^a-z])' \
    -e 'network is unreachable|no such host|temporary failure in name resolution|server misbehaving|i/o error' \
    <<<"$1"
}

one_line() {
  printf '%s' "$1" | tr '\n' ' ' | tr -s '[:space:]' ' ' | sed 's/^ //; s/ $//'
}

retry() {
  local label="$1"
  shift
  local attempt=1 delay="$base_delay" out rc wait_s short
  while :; do
    out="$("$@" 2>&1)"
    rc=$?
    if [ "$rc" -eq 0 ]; then
      [ "$attempt" -gt 1 ] && echo "${label} succeeded on attempt ${attempt}/${attempts}" >&2
      [ -n "$out" ] && printf '%s\n' "$out"
      return 0
    fi
    short="$(one_line "$out")"
    if ! is_passing_error "$out"; then
      printf '%s\n' "$out" >&2
      echo "::error::${label} failed and was not retried: ${short}" >&2
      return 1
    fi
    if [ "$attempt" -ge "$attempts" ]; then
      printf '%s\n' "$out" >&2
      echo "::error::${label} failed after ${attempts} attempts: ${short}" >&2
      return 1
    fi
    wait_s=$(awk -v d="$delay" -v m="$max_delay" 'BEGIN { w = d; if (w > m) w = m; printf "%.3f", w }')
    echo "::warning::${label} failed (attempt ${attempt}/${attempts}): ${short}; retrying in ${wait_s}s" >&2
    sleep "$wait_s"
    attempt=$((attempt + 1))
    delay=$(awk -v d="$delay" 'BEGIN { printf "%.3f", d * 2 }')
  done
}

if [ "${1:-}" = "login" ]; then
  if [ "$#" -ne 3 ]; then
    echo "usage: docker_push_retry.sh login REGISTRY USER" >&2
    exit 2
  fi
  host="$2"
  user="$3"
  token="$(cat)"
  login_once() {
    printf '%s\n' "$token" | "$docker_bin" login "$host" -u "$user" --password-stdin
  }
  rc=0
  retry "docker login ${host} as ${user}" login_once || rc=$?
  exit "$rc"
fi

if [ "$#" -lt 1 ]; then
  echo "usage: docker_push_retry.sh [login REGISTRY USER | REF ...]" >&2
  exit 2
fi

rc=0
push_once() {
  "$docker_bin" push "$1"
}
for ref in "$@"; do
  retry "docker push ${ref}" push_once "$ref" || {
    rc=1
    break
  }
done
exit "$rc"
