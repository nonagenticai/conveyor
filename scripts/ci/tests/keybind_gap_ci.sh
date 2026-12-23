#!/usr/bin/env bash
# keybind_gap_ci.sh — gap unit #3415 key binding harness (CI shards, merge queue, budgets and
# design-pack build state).
#
# @verify=KBR.CI.1907 — #1907 shard-disk.1 bound on a dedicated checks-shard disk-account test
# @verify=KBR.CI.1947 — #1947 gate-reclaim.1 bound on a dedicated merge-group reclaim test
# @verify=KBR.CI.1978 — #1978 B3.1 bound on a dedicated forced-catchup dispatch test
# @verify=KBR.CI.1993 — #1993 suite-stays-green bound on a dedicated web suite evidence test
# @verify=KBR.CI.2044 — #2044 packlint.1 bound on a dedicated conveyor-pack lint contract test
# @verify=KBR.CI.2193 — #2193 PANDOC.1 bound on a dedicated pinned-pandoc image test
# @verify=KBR.CI.2546 — #2546 CI-SHARD-SPLIT.1, CI-SHARD-SPLIT.2, CI-SHARD-SPLIT.3 bound
# @verify=KBR.CI.2570 — #2570 BUILDSTATE.4-coverage-reads-index, BUILDSTATE.4-no-pinned-total bound
# @verify=KBR.CI.2635 — #2635 CI-COST.1 bound on a dedicated shard-assignment test
# @verify=KBR.CI.2805 — #2805 ci-flow.affected-shards.3, ci-flow.affected-shards.4 bound
# @verify=KBR.CI.3281 — #3281 CI-LATENCY.4 bound on a dedicated runtime-weighted shard test
#
# Usage: bash scripts/ci/tests/keybind_gap_ci.sh [KBR.CI.1907|…|KBR.CI.3281]
#
# Runs the dedicated Rust tests in crates/actions/tests/keybind_gap_ci.rs through the cargo
# test runner, bash-greps that every listed unbound key carries a literal @verify=<KEY> tag in
# that file, and runs the offline verify_id_audit on this harness. The `ok: <id>` verdict lines
# are printed only after all three succeed.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|KBR.CI.1907|KBR.CI.1947|KBR.CI.1978|KBR.CI.1993|KBR.CI.2044|KBR.CI.2193|KBR.CI.2546|KBR.CI.2570|KBR.CI.2635|KBR.CI.2805|KBR.CI.3281)
    ;;
  *)
    echo "keybind_gap_ci: unknown scenario: $only" >&2
    exit 2
    ;;
esac

TEST_FILE="crates/actions/tests/keybind_gap_ci.rs"
if [ ! -f "$TEST_FILE" ]; then
  echo "FAIL: $TEST_FILE is missing" >&2
  exit 1
fi

# Every listed unbound key carries a literal @verify tag in the dedicated Rust test file.
for key in \
  shard-disk.1 \
  gate-reclaim.1 \
  B3.1 \
  suite-stays-green \
  packlint.1 \
  PANDOC.1 \
  CI-SHARD-SPLIT.1 CI-SHARD-SPLIT.2 CI-SHARD-SPLIT.3 \
  BUILDSTATE.4-coverage-reads-index BUILDSTATE.4-no-pinned-total \
  CI-COST.1 \
  ci-flow.affected-shards.3 ci-flow.affected-shards.4 \
  CI-LATENCY.4
do
  if ! grep -qF "@verify=${key}" "$TEST_FILE"; then
    echo "FAIL: literal @verify=${key} is missing from $TEST_FILE" >&2
    exit 1
  fi
done

# The dedicated Rust tests must actually run and pass before any verdict is emitted.
cargo test -p conveyor-actions --test integration keybind_gap_ci
rc=$?
if [ "$rc" -ne 0 ]; then
  echo "FAIL: cargo test -p conveyor-actions --test integration keybind_gap_ci exited $rc" >&2
  exit 1
fi

# The harness must be able to emit every scenario id it declares (no missing-id verdict).
if ! python3 -I "$ROOT/scripts/ci/verify_id_audit.py" --fail-on missing-id --json "$0" >/dev/null; then
  echo "FAIL: verify_id_audit --fail-on missing-id reported a missing-id" >&2
  exit 1
fi

emits() {
  [ -z "$only" ] || [ "$1" = "$only" ]
}

if emits KBR.CI.1907; then echo "ok: KBR.CI.1907"; fi
if emits KBR.CI.1947; then echo "ok: KBR.CI.1947"; fi
if emits KBR.CI.1978; then echo "ok: KBR.CI.1978"; fi
if emits KBR.CI.1993; then echo "ok: KBR.CI.1993"; fi
if emits KBR.CI.2044; then echo "ok: KBR.CI.2044"; fi
if emits KBR.CI.2193; then echo "ok: KBR.CI.2193"; fi
if emits KBR.CI.2546; then echo "ok: KBR.CI.2546"; fi
if emits KBR.CI.2570; then echo "ok: KBR.CI.2570"; fi
if emits KBR.CI.2635; then echo "ok: KBR.CI.2635"; fi
if emits KBR.CI.2805; then echo "ok: KBR.CI.2805"; fi
if emits KBR.CI.3281; then echo "ok: KBR.CI.3281"; fi
exit 0
