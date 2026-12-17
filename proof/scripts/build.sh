#!/usr/bin/env bash
# Build the pinned conveyor-proof toolchain image and print its digest.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}"

IMAGE="conveyor-proof:local"

started=$SECONDS
bash scripts/ci/docker-pull-retry.sh mirror.gcr.io/library/ubuntu:24.04 >/dev/null
docker build -t "${IMAGE}" -f proof/Dockerfile .
elapsed=$((SECONDS - started))

digest="$(docker image inspect --format '{{.Id}}' "${IMAGE}")"
echo "built ${IMAGE} in ${elapsed}s"
echo "image digest: ${digest}"
