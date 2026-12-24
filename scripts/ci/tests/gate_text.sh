#!/usr/bin/env bash
# gate_text.sh — the standing gate text matches the workflows' actual route (#2097).
# @verify=PERF.8 @verify=PERF.9 @verify=RESA.1
#
#   bash scripts/ci/tests/gate_text.sh
#
# Two properties:
#   1. The S06 no-timers property is a SCOPED standing gate with a run receipt. The plan's
#      literal `rg 'setInterval' crates apps` matched five browser-UI calls under apps/walk (a
#      later application) and two non-product files; the standing scope is the product source
#      (crates/*/src + apps/server), the receipt records the scoped run, and the scoped command
#      is empty now. The gate fails only on a product-crate timer.
#   2. S19's gate command text and S20's plan §7 do not name the retired `rbuild`; both name
#      the GitHub-hosted .github/workflows/preflight.yml that replaced it. The historical
#      `rbuild` build-order lines above §7 stay, labelled by their `<!-- historical-rbuild -->`
#      banner.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
err() { printf 'gate_text: %s\n' "$*" >&2; fail=1; }

S06_PLAN="docs/plans/slices/S06-control-plane.md"
RECEIPT="docs/evidence/platform-perf/no-timers-receipt.txt"
# The scan and its scope command live in one place (RESA.1): no_timers_gate.sh.
NO_TIMERS_GATE_LIB_ONLY=1 source scripts/ci/tests/no_timers_gate.sh
SCOPE="$NO_TIMERS_SCOPE_COMMAND"

# ── 1. the no-timers gate: scope, receipt, and a live scoped run ──────────────────────────────
[ -f "$S06_PLAN" ] || err "missing $S06_PLAN"
[ -f "$RECEIPT" ] || err "missing run receipt $RECEIPT"

if [ -f "$S06_PLAN" ]; then
  grep -Fq "$SCOPE" "$S06_PLAN" \
    || err "the S06 gate does not name the product-source scope: $SCOPE"
  grep -Fq "docs/evidence/platform-perf/no-timers-receipt.txt" "$S06_PLAN" \
    || err "the S06 gate does not name its run receipt"
  # the old unscoped literal selected the five apps/walk UI calls and must not steer the gate
  if grep -Fq "rg -n 'setInterval' crates apps" "$S06_PLAN"; then
    err "the S06 gate still carries the unscoped literal: rg -n 'setInterval' crates apps"
  fi
fi

if [ -f "$RECEIPT" ]; then
  grep -Fq "command: $SCOPE" "$RECEIPT" \
    || err "the receipt does not record the standing scope"
  grep -Fq "exit: 1 (no matches" "$RECEIPT" \
    || err "the receipt does not record a no-match exit"
  grep -Eq '^date: [0-9]{4}-[0-9]{2}-[0-9]{2}$' "$RECEIPT" \
    || err "the receipt does not record a run date"
  grep -Fq "apps/walk/" "$RECEIPT" \
    || err "the receipt does not name the excluded apps/walk timer calls"
fi

# The live scoped run: no product-source timer. The one implementation is no_timers_gate.sh
# (RESA.1); it prints the scanned set and exits 1 on a hit.
if ! no_timers_scan; then
  err "the scoped no-timers gate failed (see above)"
fi

# ── 2. retired rbuild gate text (S19 gate commands, S20 plan §7) ──────────────────────────────
check_route() { # <file> <label>
  local file="$1" label="$2" section
  [ -f "$file" ] || { err "missing $file"; return; }
  # The §7 Gate section only; the build-order history above it is labelled by the banner.
  section="$(awk '/^## 7\. Gate/{f=1; next} f && /^## /{f=0} f' "$file")"
  [ -n "$section" ] || { err "$label: no '## 7. Gate' section"; return; }
  if printf '%s\n' "$section" | grep -n 'rbuild'; then
    err "$label: §7 still names retired rbuild (occurrences above)"
  fi
  if ! printf '%s\n' "$section" | grep -Fq '.github/workflows/preflight.yml'; then
    err "$label: §7 does not name .github/workflows/preflight.yml"
  fi
  # A file that still carries rbuild history must label it.
  if grep -Fq 'rbuild' "$file" && ! grep -Fq '<!-- historical-rbuild -->' "$file"; then
    err "$label: rbuild text is not labelled by the historical-rbuild banner"
  fi
}

check_route docs/plans/slices/S19-eval-builder.md S19
check_route docs/plans/slices/S20-eval-hillclimb.md S20

if [ "$fail" -ne 0 ]; then
  echo "gate_text: FAILED (see above)" >&2
  exit 1
fi
echo "gate_text: OK — no-timers scope+receipt hold; S19/S20 route is preflight.yml"
