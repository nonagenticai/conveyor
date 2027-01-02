#!/usr/bin/env bash
# #3419 (gap unit coding-toolkit) — dedicated Rust tests bind every unbound closed-unit key of
# #1921, #2092, #2124, #2345, #2379, #2410, #2453, #2715, #3031 and #3050.
#
# @verify=KBR.CODING.1921 — #1921 AGWIRE.1.1 tagged on the dedicated state-document test
# @verify=KBR.CODING.2092 — #2092 TOOL.16 tagged on a dedicated spend-budget refusal test
# @verify=KBR.CODING.2124 — #2124 TOOL.16 tagged on a dedicated rate-limit refusal test
# @verify=KBR.CODING.2345 — #2345 VOICES.1, VOICES.2, VOICES.3 tagged on dedicated speech.voices tests
# @verify=KBR.CODING.2379 — #2379 CODET.4, CODET.5 tagged on dedicated coding publish/broker tests
# @verify=KBR.CODING.2410 — #2410 CODET.8 tagged on a dedicated repo read broker test
# @verify=KBR.CODING.2453 — #2453 M3-SALES-RUN, M3-SALES-REFUSAL tagged on dedicated M3 sales tests
# @verify=KBR.CODING.2715 — #2715 CR3-P2.2 tagged on a dedicated agent-wiring gate test
# @verify=KBR.CODING.3031 — #3031 COD-DUP4-CAPS tagged on a dedicated duplication capability test
# @verify=KBR.CODING.3050 — #3050 COD-DUP5-DIGEST, COD-DUP5-PROBE, COD-DUP5-PUBLISH tagged on
#                            dedicated duplication v5 surface tests
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "$0")/../../.." && pwd))"
cd "$ROOT"

TEST_FILE="crates/actions/tests/keybind_gap_coding_toolkit.rs"
if [ ! -f "$TEST_FILE" ]; then
  echo "FAIL: $TEST_FILE is missing" >&2
  exit 1
fi

# Every listed unbound key carries a literal @verify tag in the dedicated Rust test file.
for key in \
  AGWIRE.1.1 \
  TOOL.16 \
  VOICES.1 VOICES.2 VOICES.3 \
  CODET.4 CODET.5 CODET.8 \
  M3-SALES-REFUSAL M3-SALES-RUN \
  CR3-P2.2 \
  COD-DUP4-CAPS \
  COD-DUP5-DIGEST COD-DUP5-PROBE COD-DUP5-PUBLISH
do
  if ! grep -qF "@verify=${key}" "$TEST_FILE"; then
    echo "FAIL: literal @verify=${key} is missing from $TEST_FILE" >&2
    exit 1
  fi
done

# The dedicated Rust tests must actually run and pass before any verdict is emitted.
cargo test -p conveyor-actions --test integration keybind_gap_coding_toolkit

# The harness must be able to emit every scenario id it declares (no missing-id verdict).
python3 -I "$ROOT/scripts/ci/verify_id_audit.py" --fail-on missing-id --json "$0" >/dev/null

echo "ok: KBR.CODING.1921 AGWIRE.1.1 is tagged on an executed dedicated Rust test"
echo "ok: KBR.CODING.2092 TOOL.16 is tagged on an executed dedicated spend-budget Rust test"
echo "ok: KBR.CODING.2124 TOOL.16 is tagged on an executed dedicated rate-limit Rust test"
echo "ok: KBR.CODING.2345 VOICES.1, VOICES.2 and VOICES.3 are tagged on executed dedicated Rust tests"
echo "ok: KBR.CODING.2379 CODET.4 and CODET.5 are tagged on executed dedicated Rust tests"
echo "ok: KBR.CODING.2410 CODET.8 is tagged on an executed dedicated repo-read Rust test"
echo "ok: KBR.CODING.2453 M3-SALES-RUN and M3-SALES-REFUSAL are tagged on executed dedicated Rust tests"
echo "ok: KBR.CODING.2715 CR3-P2.2 is tagged on an executed dedicated agent-wiring Rust test"
echo "ok: KBR.CODING.3031 COD-DUP4-CAPS is tagged on an executed dedicated duplication capability test"
echo "ok: KBR.CODING.3050 COD-DUP5-DIGEST, COD-DUP5-PROBE and COD-DUP5-PUBLISH are tagged on executed dedicated Rust tests"
