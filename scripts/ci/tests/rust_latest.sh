#!/usr/bin/env bash
# @verify=rustlatest.1 any stable release bump keeps the manifests agreeing with rust-toolchain.toml
# @verify=rustlatest.2 the lazy-closure clippy lint the newer compiler flags is gone from crates/render/src/svg.rs
#
# Owner direction 2026-12-29: always use the latest stable Rust locally and in cluster. The
# version is not hard-coded here — this checks that every manifest states the SAME channel.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
bad() { echo "FAIL: $1" >&2; fail=1; }

channel="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' rust-toolchain.toml | head -1)"
[ -n "$channel" ] || bad "rust-toolchain.toml has no channel pin"

if [ -z "$only" ] || [ "$only" = "rustlatest.1" ]; then
  [ -n "$channel" ] || bad "rust-toolchain.toml has no channel pin"
  for f in Dockerfile docker/Dockerfile.service; do
    got="$(sed -n 's/^ARG RUST_TOOLCHAIN=\(.*\)/\1/p' "$f" | head -1)"
    [ "$got" = "$channel" ] || bad "$f ARG RUST_TOOLCHAIN=$got != rust-toolchain.toml channel=$channel"
  done
  rv="$(sed -n 's/^rust-version *= *"\(.*\)"/\1/p' Cargo.toml | head -1)"
  [ "$rv" = "$channel" ] || bad "Cargo.toml rust-version=$rv != rust-toolchain.toml channel=$channel"
fi

if [ -z "$only" ] || [ "$only" = "rustlatest.2" ]; then
  if grep -nF '.then(||' crates/render/src/svg.rs; then
    bad "crates/render/src/svg.rs still carries a lazy .then(|| closure (clippy::unnecessary_lazy_evaluations)"
  fi
  grep -Fq 'then_some((dx / length, dy / length))' crates/render/src/svg.rs \
    || bad "crates/render/src/svg.rs unit() does not use then_some"
fi

if [ "$fail" != 0 ]; then
  echo "rust_latest: FAILED" >&2
  exit 1
fi
echo "rust_latest: ok (channel $channel)"
