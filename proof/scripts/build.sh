#!/usr/bin/env bash
# Build the pinned conveyor-proof toolchain image and print its digest.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}"

IMAGE="conveyor-proof:local"

started=$SECONDS
bash scripts/ci/docker-pull-retry.sh mirror.gcr.io/library/ubuntu:24.04@sha256:b70dd3c4c01054b2d52f59986b17a9b070612a0a8eee1bc8a8dde885bd120e18 >/dev/null
docker build -t "${IMAGE}" -f proof/Dockerfile .
elapsed=$((SECONDS - started))

digest="$(docker image inspect --format '{{.Id}}' "${IMAGE}")"
echo "built ${IMAGE} in ${elapsed}s"
echo "image digest: ${digest}"
