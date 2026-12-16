#!/usr/bin/env bash
# Map changed paths to the workspace packages they can affect.
#
#   bash scripts/ci/affected.sh --base origin/main --head HEAD
#   bash scripts/ci/affected.sh --files "apps/server/src/lib.rs Cargo.lock"
#   bash scripts/ci/affected.sh --files "..." --apps   # only packages under apps/
#   bash scripts/ci/affected.sh --files "..." --json   # JSON array
#   bash scripts/ci/affected.sh --fail-closed --range "base...head"   # CI plan object (#2805)
#
# Default mode prints a space-separated list of package names (default) and exits 0. An empty
# diff prints nothing. A change to the workspace root, Cargo.lock, rust-toolchain.toml,
# Dockerfile, .dockerignore, .cargo/, docker/, .github/, scripts/ci/ or crates/platform/
# selects every package.
#
# --fail-closed is the CI selection mode: an empty or unreadable diff, a global/CI path, an
# unowned path (e.g. seed/ or README.md), or an unreadable workspace fails closed to the full
# package set. It prints {"mode":"full"|"affected","packages":[...],"reasons":[...]}; a
# workspace/metadata failure exits 2 so classify keeps its full four-shard defaults.
set -euo pipefail
exec python3 "$(dirname "$0")/affected.py" "$@"
