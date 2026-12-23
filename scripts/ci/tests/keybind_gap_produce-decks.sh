#!/usr/bin/env bash
# #3413 (gap unit produce-decks) — dedicated Rust tests bind every unbound closed-unit key of
# #2064 (produce blueprints / studio panes), #2741 (demo-film package manifest, verification and
# export), #2742 (deck theme tokens and schema mirrors) and #2743 (analyse design-tokens mirrors).
#
# @verify=KBR.PRODUCE.2064 #2064 PRB.3.1 — the walk Studio lists every console pane and opens captions
# @verify=KBR.PRODUCE.2741 #2741 PKG-1.1..PKG-3.2 — film package manifest, verification and export
# @verify=KBR.PRODUCE.2742 #2742 DECK-TH.5.1 — deck schema mirrors carry the changed deck schemas
# @verify=KBR.PRODUCE.2743 #2743 DT.P3.1 — analyse.design_tokens is on every registry mirror
#
# Usage: bash scripts/ci/tests/keybind_gap_produce-decks.sh [KBR.PRODUCE.2064|KBR.PRODUCE.2741|KBR.PRODUCE.2742|KBR.PRODUCE.2743]
#        (no argument checks every scenario)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

only="${1:-}"
case "$only" in
  ""|KBR.PRODUCE.2064|KBR.PRODUCE.2741|KBR.PRODUCE.2742|KBR.PRODUCE.2743) ;;
  *) echo "keybind_gap_produce-decks: unknown scenario: $only" >&2; exit 2 ;;
esac

TEST_FILE="crates/actions/tests/keybind_gap_produce_decks.rs"
if [ ! -f "$TEST_FILE" ]; then
  echo "keybind_gap_produce-decks: $TEST_FILE is missing" >&2
  exit 1
fi

# Every listed unbound key must carry a literal verify tag in the dedicated Rust test file.
for key in \
  PRB.3.1 \
  PKG-1.1 PKG-1.2 PKG-1.3 PKG-2.1 PKG-2.2 PKG-2.3 PKG-3.1 PKG-3.2 \
  DECK-TH.5.1 \
  DT.P3.1
do
  if ! grep -Fq "@verify=${key}" "$TEST_FILE"; then
    echo "keybind_gap_produce-decks: literal verify tag for ${key} is missing from $TEST_FILE" >&2
    exit 1
  fi
done

# The dedicated Rust tests must actually run and pass before any verdict is emitted.
cargo test -p conveyor-actions --test integration keybind_gap_produce_decks

# The harness must be able to emit every scenario id it declares (no missing-id verdict).
python3 -I "$ROOT/scripts/ci/verify_id_audit.py" --fail-on missing-id --json "$0" >/dev/null

if [ -z "$only" ] || [ "$only" = "KBR.PRODUCE.2064" ]; then
  echo "ok: KBR.PRODUCE.2064"
fi
if [ -z "$only" ] || [ "$only" = "KBR.PRODUCE.2741" ]; then
  echo "ok: KBR.PRODUCE.2741"
fi
if [ -z "$only" ] || [ "$only" = "KBR.PRODUCE.2742" ]; then
  echo "ok: KBR.PRODUCE.2742"
fi
if [ -z "$only" ] || [ "$only" = "KBR.PRODUCE.2743" ]; then
  echo "ok: KBR.PRODUCE.2743"
fi
