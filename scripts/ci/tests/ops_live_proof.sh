#!/usr/bin/env bash
# conveyor#2124 — the T9 live-proof claims (ART.13, ART.14, ART.17).
#
# `scripts/ops-live-proof.sh --claim …` reaches the deployed service through the operator
# transport, so it cannot decide a live claim on a build host. This test proves the parts that
# are local and deterministic, and keeps them next to the ids they bind:
#   - `--self-test` exercises every judge against PASS/FAIL fixtures, the NEEDS-LIVE legs and
#     the refusal paths, and holds the read-only allow-list;
#   - each documented claim name is admitted and reaches `require_transport` — with no
#     transport it refuses by name, it never passes silently;
#   - each claim's canonical receipt is committed beside the evidence index;
#   - an unknown claim and an empty claim exit 2 with the usage.
#
# Run: bash scripts/ci/tests/ops_live_proof.sh

set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

proof=scripts/ops-live-proof.sh
evidence=docs/evidence/t9-live

fail() {
  echo "ops_live_proof: $*" >&2
  exit 1
}

[ -f "$proof" ] || fail "missing the live-proof script: $proof"
[ -f "$evidence/README.md" ] || fail "missing the evidence index: $evidence/README.md"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# The judges: every claim's PASS fixture, the NEEDS-LIVE legs and the refusal paths.
if ! bash "$proof" --self-test > "$tmp/self-test" 2>&1; then
  cat "$tmp/self-test" >&2
  fail "--self-test did not exit 0"
fi
grep -q "self-test: PASS" "$tmp/self-test" \
  || fail "--self-test exited 0 without the PASS line"

# @verify=ART.17 — the architecture reads and the live snapshot section.
grep -q "architecture-reads: every assertion PASS, exit 0" "$tmp/self-test" \
  || fail "the architecture-reads judge did not PASS its fixture"
[ -f "$evidence/architecture-reads-20261210T194140Z.json" ] \
  || fail "ART.17 receipt is not committed: $evidence/architecture-reads-20261210T194140Z.json"

# @verify=ART.14 — PF-1 superseded onto the published principles page; the human board leg NEEDS-LIVE.
grep -q "pf1: read-only state PASS, the human board decision NEEDS-LIVE" "$tmp/self-test" \
  || fail "the pf1 judge did not PASS its read state with NEEDS-LIVE named"
[ -f "$evidence/pf1-20261210T200252Z.json" ] \
  || fail "ART.14 receipt is not committed: $evidence/pf1-20261210T200252Z.json"

# @verify=ART.13 — the recorded live phase advance's end state; the write chain NEEDS-LIVE.
grep -q "phase-advance: end state PASS, the write chain NEEDS-LIVE" "$tmp/self-test" \
  || fail "the phase-advance judge did not PASS its end state with NEEDS-LIVE named"
[ -f "$evidence/phase-advance-live-20261210T205459Z.json" ] \
  || fail "ART.13 receipt is not committed: $evidence/phase-advance-live-20261210T205459Z.json"

# Every documented claim is admitted and refuses when the operator transport is absent.
for claim in architecture-reads pf1 phase-advance; do
  if env -u CONVEYOR_SSH_KEY -u CONVEYOR_HOST bash "$proof" --claim "$claim" \
    > "$tmp/claim-$claim" 2>&1; then
    fail "claim $claim passed without the operator transport"
  fi
  grep -q "CONVEYOR_SSH_KEY is unset" "$tmp/claim-$claim" \
    || fail "claim $claim did not refuse by name without the operator transport"
done

# An unknown claim and an empty claim are refused with the usage, never run.
if bash "$proof" --claim bogus > "$tmp/unknown" 2>&1; then
  fail "--claim bogus exited 0"
fi
grep -q "REFUSED: unknown claim 'bogus'" "$tmp/unknown" \
  || fail "--claim bogus did not name the unknown claim"
if bash "$proof" --claim > "$tmp/empty" 2>&1; then
  fail "--claim with no name exited 0"
fi
grep -q "usage:.*--claim" "$tmp/empty" \
  || fail "--claim with no name did not print the usage"

echo "ops_live_proof: ok (self-test, three claim guards, three receipts, two refusals)"
