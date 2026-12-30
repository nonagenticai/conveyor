#!/usr/bin/env bash
# #3414 (gap unit connections) — dedicated Rust tests bind every unbound closed-unit key of
# #1991, #2030, #2070, #2106, #2484 and #2770 (service endpoints, GPU services and webscraper
# egress).
#
# @verify=KBR.CONNECTIONS.1991 — #1991 mig157.2 tagged on a dedicated plaintext-refusal Rust test
# @verify=KBR.CONNECTIONS.2030 — #2030 CONN.7, CONN.8, CONN.9, CONN.10 tagged on dedicated Rust tests
# @verify=KBR.CONNECTIONS.2070 — #2070 bug0157.3 tagged on a dedicated plaintext-refusal Rust test
# @verify=KBR.CONNECTIONS.2106 — #2106 CONN.P3.1, CONN.P4.1, CONN.P4.2, CONN.P5.1, CONN.P5.2 tagged on dedicated Rust tests
# @verify=KBR.CONNECTIONS.2484 — #2484 U8.P4.1 tagged on a dedicated registry-counts Rust test
# @verify=KBR.CONNECTIONS.2770 — #2770 WS-SEARCH-BING-1, WS-SEARCH-FALLBACK-2, WS-SEARCH-REFUSAL-3 tagged on dedicated Rust tests
#
# Usage: bash scripts/ci/tests/keybind_gap_connections.sh [KBR.CONNECTIONS.1991|KBR.CONNECTIONS.2030|KBR.CONNECTIONS.2070|KBR.CONNECTIONS.2106|KBR.CONNECTIONS.2484|KBR.CONNECTIONS.2770]
#        (no argument checks every scenario)
#
# The dedicated Rust integration tests in crates/actions/tests/keybind_gap_connections.rs carry
# the scenario behaviour; cargo test runs them in this harness. Only after the Rust tests pass,
# every listed key is literally tagged on that test file, and the static id audit is clean does
# the harness emit the attester-readable verdict lines.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "$0")/../../.." && pwd))"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|KBR.CONNECTIONS.1991|KBR.CONNECTIONS.2030|KBR.CONNECTIONS.2070|KBR.CONNECTIONS.2106|KBR.CONNECTIONS.2484|KBR.CONNECTIONS.2770)
    ;;
  *) echo "keybind_gap_connections: unknown scenario: $only" >&2; exit 2 ;;
esac

TEST_FILE="crates/actions/tests/keybind_gap_connections.rs"
if [ ! -f "$TEST_FILE" ]; then
  echo "FAIL: $TEST_FILE is missing" >&2
  exit 1
fi

# Every listed unbound key must carry a literal @verify=<KEY> tag in the dedicated Rust test file.
for key in \
  mig157.2 \
  CONN.7 CONN.8 CONN.9 CONN.10 \
  bug0157.3 \
  CONN.P3.1 CONN.P4.1 CONN.P4.2 CONN.P5.1 CONN.P5.2 \
  U8.P4.1 \
  WS-SEARCH-BING-1 WS-SEARCH-FALLBACK-2 WS-SEARCH-REFUSAL-3
do
  if ! grep -qF "@verify=${key}" "$TEST_FILE"; then
    echo "FAIL: literal @verify=${key} is missing from $TEST_FILE" >&2
    exit 1
  fi
done

# The dedicated Rust tests must actually run and pass before any verdict is emitted.
cargo test -p conveyor-actions --test integration keybind_gap_connections
rc=$?
if [ "$rc" -ne 0 ]; then
  echo "FAIL: cargo test -p conveyor-actions --test integration keybind_gap_connections exited $rc" >&2
  exit 1
fi

# The harness must be able to emit every scenario id it declares (no missing-id verdict).
python3 -I "$ROOT/scripts/ci/verify_id_audit.py" --fail-on missing-id --json "$0" >/dev/null
rc=$?
if [ "$rc" -ne 0 ]; then
  echo "FAIL: verify_id_audit --fail-on missing-id reported a missing-id (exit $rc)" >&2
  exit 1
fi

emits() {
  [ -z "$only" ] || [ "$1" = "$only" ]
}

if emits KBR.CONNECTIONS.1991; then echo "ok: KBR.CONNECTIONS.1991"; fi
if emits KBR.CONNECTIONS.2030; then echo "ok: KBR.CONNECTIONS.2030"; fi
if emits KBR.CONNECTIONS.2070; then echo "ok: KBR.CONNECTIONS.2070"; fi
if emits KBR.CONNECTIONS.2106; then echo "ok: KBR.CONNECTIONS.2106"; fi
if emits KBR.CONNECTIONS.2484; then echo "ok: KBR.CONNECTIONS.2484"; fi
if emits KBR.CONNECTIONS.2770; then echo "ok: KBR.CONNECTIONS.2770"; fi
exit 0
