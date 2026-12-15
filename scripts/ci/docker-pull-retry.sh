#!/usr/bin/env bash
# Pull the CI's service images with bounded retry and exponential backoff + jitter.
#
# Why: the pull is the network edge, and a transient Docker Hub failure on the OAuth token reds a
# whole shard before a single test runs. Measured on main run 48864673091 (2026-12-11, d6b669f4):
# `failed to fetch oauth token: unexpected status from POST request to
# https://auth.docker.io/token: 504 Gateway Timeout` failed `checks-shard` 1, 2 and 3.
#
# The containers start from the local image afterwards: `docker run`'s default pull policy is
# `missing`, so a successful pull here means the start step never touches the registry again.
#
# Usage: docker-pull-retry.sh IMAGE [IMAGE...]
# Env:
#   DOCKER_PULL_ATTEMPTS    total attempts per image (default 5)
#   DOCKER_PULL_BASE_DELAY  first backoff in seconds (default 2; 0 disables the wait)
#   DOCKER_PULL_MAX_DELAY   backoff cap in seconds (default 30)
#   DOCKER                  docker binary (default docker; the fixtures inject a fake)
#
# A persistent failure is never swallowed and no other image is substituted: the last attempt's
# error is printed, an `::error::` names the image and the attempt budget, and the script exits
# non-zero so the workflow's `set -euo pipefail` stops before any container starts.
set -euo pipefail

if [ "$#" -lt 1 ]; then
  echo "usage: docker-pull-retry.sh IMAGE [IMAGE...]" >&2
  exit 2
fi

attempts="${DOCKER_PULL_ATTEMPTS:-5}"
delay="${DOCKER_PULL_BASE_DELAY:-2}"
max_delay="${DOCKER_PULL_MAX_DELAY:-30}"
docker_bin="${DOCKER:-docker}"

for image in "$@"; do
  attempt=1
  while :; do
    if "$docker_bin" pull "$image"; then
      echo "pulled ${image} on attempt ${attempt}/${attempts}"
      break
    fi
    if [ "$attempt" -ge "$attempts" ]; then
      echo "::error::docker pull ${image} failed after ${attempt} attempts (no fallback image is used)" >&2
      exit 1
    fi
    jitter=0
    if [ "$delay" -gt 0 ]; then
      jitter=$(( RANDOM % delay + 1 ))
    fi
    wait_s=$(( delay + jitter ))
    if [ "$wait_s" -gt "$max_delay" ]; then
      wait_s="$max_delay"
    fi
    echo "::warning::docker pull ${image} failed (attempt ${attempt}/${attempts}); retrying in ${wait_s}s" >&2
    sleep "$wait_s"
    attempt=$(( attempt + 1 ))
    delay=$(( delay * 2 ))
    if [ "$delay" -gt "$max_delay" ]; then
      delay="$max_delay"
    fi
  done
done
