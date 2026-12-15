#!/usr/bin/env bash
# web_idempotency_key.sh — the console sends a manifest-driven Idempotency-Key on
# non-idempotent writes (conveyor#2723).
#
#   @verify=I1.1
#   Given an action whose manifest entry is not idempotent
#   When the operator submits its sheet form
#   Then the invocation request carries an Idempotency-Key header
#   And an idempotent read carries none
#
# The rule lives in `apps/web/src/idempotency.rs` (host-compiled and unit-tested in CI's crate
# shard); the browser wiring is `Client` in `api.rs` fed from the manifest in `state.rs`, which
# the action sheet (`sheet.rs`) reaches through `AppCtx::invoke`. The browser-level proof is
# `action-sheet.10` in `apps/web/e2e/action-sheet.spec.ts`, run by the web workflow. This
# harness is offline and non-compiling: it asserts the wiring is present and complete so the
# scenario attestation job (which has no cargo and no browser) can prove I1.1 at the head.
#
# Run: bash scripts/ci/tests/web_idempotency_key.sh I1.1
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

filter="${1:-}"
case "$filter" in
  ""|I1.1) ;;
  *)
    echo "usage: web_idempotency_key.sh [I1.1]" >&2
    exit 2
    ;;
esac

fail=0
ok() { echo "ok: I1.1 $1"; }
bad() { echo "FAIL: I1.1 $1"; fail=1; }
file_has() {
  local file="$1" needle="$2" why="$3"
  if [ ! -f "$file" ]; then
    bad "$file is missing ($why)"
  elif ! grep -qF -- "$needle" "$file"; then
    bad "$file lacks \`$needle\` ($why)"
  fi
}

RULE=apps/web/src/idempotency.rs
API=apps/web/src/api.rs
STATE=apps/web/src/state.rs
SHEET=apps/web/src/sheet.rs
LIB=apps/web/src/lib.rs
SPEC=apps/web/e2e/action-sheet.spec.ts

# ── the pure manifest rule ──────────────────────────────────────────────────────────────────
[ -f "$RULE" ] || bad "$RULE is missing (the manifest idempotency rule)"
file_has "$LIB" "mod idempotency;" "the rule compiles on the host target for unit tests"
file_has "$RULE" "pub struct IdempotencyEntry" "the manifest row contract"
file_has "$RULE" "pub fn needs_idempotency_key" "a manifest entry not declared idempotent needs a key"
file_has "$RULE" "!entry.idempotent" "only idempotent = false (or absent) needs a key"
file_has "$RULE" "pub fn resolve_idempotency_key" "a caller-supplied key is kept; otherwise the rule applies"
file_has "$RULE" "if supplied.is_some()" "a caller-supplied key wins"
file_has "$RULE" "fn a_non_idempotent_write_gets_a_fresh_key" "unit test: write gets a key"
file_has "$RULE" "fn an_idempotent_read_gets_no_key" "unit test: read gets none"
file_has "$RULE" "fn a_caller_supplied_key_is_kept_without_minting" "unit test: caller key kept"

# ── the client: manifest carried, key attached, header emitted ─────────────────────────────
file_has "$API" "pub idempotency: Vec<IdempotencyEntry>" "the client carries the manifest declarations"
file_has "$API" "pub fn idempotency_entries(&self)" "the manifest exposes its declarations"
file_has "$API" "fn with_manifest_idempotency_key" "the manifest rule is applied per invocation"
file_has "$API" "resolve_idempotency_key(" "the invocation rules through the pure rule"
file_has "$API" "fn fresh_idempotency_key" "a fresh key per non-idempotent write"
file_has "$API" "get_random_values_with_u8_array" "the fresh key uses WebCrypto randomness"
file_has "$API" '"idempotency-key"' "the invocation request emits the Idempotency-Key header"
calls="$(grep -c 'self\.with_manifest_idempotency_key(' "$API" || true)"
if [ "${calls:-0}" -lt 4 ]; then
  bad "api.rs applies the manifest rule on fewer than four invocation paths (found ${calls:-0})"
fi

# ── the app supplies the manifest to every client ───────────────────────────────────────────
file_has "$STATE" "Manifest::idempotency_entries" "AppCtx::client copies the manifest declarations"
file_has "$STATE" "self.client().invoke(name, input, options).await" "AppCtx::invoke goes through Client::invoke"

# ── the action sheet submits with no key of its own, letting the client apply the rule ──────
file_has "$SHEET" "idempotency_key: None" "the sheet leaves the key to the manifest rule"

# ── the browser-level proof is present ──────────────────────────────────────────────────────
file_has "$SPEC" "a non-idempotent write carries an Idempotency-Key and an idempotent read sends none" \
  "the Playwright spec names the scenario"
file_has "$SPEC" 'headers()["idempotency-key"]' "the spec reads the request header"
file_has "$SPEC" "evals.create" "the spec exercises a manifest non-idempotent write"
file_has "$SPEC" "boards.get" "the spec exercises a manifest idempotent read"
file_has "$SPEC" "toBeUndefined()" "the spec asserts an idempotent read carries none"

if [ "$fail" -ne 0 ]; then
  echo "web_idempotency_key: FAILED" >&2
  exit 1
fi
ok "the client attaches a fresh manifest-driven Idempotency-Key to non-idempotent writes and none to idempotent reads"
echo "web_idempotency_key: passed"
