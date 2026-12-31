#!/usr/bin/env bash
# #3416 (gap unit governance-claims) — dedicated Rust tests bind every unbound closed-unit key of
# #2069, #2178, #2214, #2497, #2509, #2549, #2554, #2722 and #2983.
#
# @verify=KBR.GOVCLAIMS.2069 — #2069 RUP-GOV.1..RUP-GOV.5 tagged on dedicated S18 governance tests
# @verify=KBR.GOVCLAIMS.2178 — #2178 ADRSRC.1, ADRSRC.2 tagged on dedicated ADR source/register tests
# @verify=KBR.GOVCLAIMS.2214 — #2214 EXEMPTDATE.1 tagged on a dedicated date-independent self-test
# @verify=KBR.GOVCLAIMS.2497 — #2497 RUP-RECORD.1..RUP-RECORD.6 tagged on dedicated record tests
# @verify=KBR.GOVCLAIMS.2509 — #2509 RESEED.1, RESEED.2 tagged on dedicated carrier ledger tests
# @verify=KBR.GOVCLAIMS.2549 — #2549 CLM.R2, CLM.R4 tagged on dedicated claims ledger tests
# @verify=KBR.GOVCLAIMS.2554 — #2554 CONSIST.1 tagged on a dedicated screen/coverage consistency test
# @verify=KBR.GOVCLAIMS.2722 — #2722 ADRR.1, ADRR.2 tagged on dedicated ADR decision register tests
# @verify=KBR.GOVCLAIMS.2983 — #2983 GOV.5 tagged on a dedicated walk parity /governance test
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "$0")/../../.." && pwd))"
cd "$ROOT"

TEST_FILE="crates/actions/tests/keybind_gap_governance_claims.rs"
if [ ! -f "$TEST_FILE" ]; then
  echo "FAIL: $TEST_FILE is missing" >&2
  exit 1
fi

# Every listed unbound key carries a literal @verify tag in the dedicated Rust test file.
for key in \
  RUP-GOV.1 RUP-GOV.2 RUP-GOV.3 RUP-GOV.4 RUP-GOV.5 \
  ADRSRC.1 ADRSRC.2 \
  EXEMPTDATE.1 \
  RUP-RECORD.1 RUP-RECORD.2 RUP-RECORD.3 RUP-RECORD.4 RUP-RECORD.5 RUP-RECORD.6 \
  RESEED.1 RESEED.2 \
  CLM.R2 CLM.R4 \
  CONSIST.1 \
  ADRR.1 ADRR.2 \
  GOV.5
do
  if ! grep -qF "@verify=${key}" "$TEST_FILE"; then
    echo "FAIL: literal @verify=${key} is missing from $TEST_FILE" >&2
    exit 1
  fi
done

# The dedicated Rust tests must actually run and pass before any verdict is emitted.
cargo test -p conveyor-actions --test integration keybind_gap_governance_claims

# The harness must be able to emit every scenario id it declares (no missing-id verdict).
python3 -I "$ROOT/scripts/ci/verify_id_audit.py" --fail-on missing-id --json "$0" >/dev/null

echo "ok: KBR.GOVCLAIMS.2069 RUP-GOV.1..5 are tagged on executed dedicated S18 governance tests"
echo "ok: KBR.GOVCLAIMS.2178 ADRSRC.1 and ADRSRC.2 are tagged on executed dedicated ADR register tests"
echo "ok: KBR.GOVCLAIMS.2214 EXEMPTDATE.1 is tagged on an executed dedicated date-independent self-test"
echo "ok: KBR.GOVCLAIMS.2497 RUP-RECORD.1..6 are tagged on executed dedicated record tests"
echo "ok: KBR.GOVCLAIMS.2509 RESEED.1 and RESEED.2 are tagged on executed dedicated carrier ledger tests"
echo "ok: KBR.GOVCLAIMS.2549 CLM.R2 and CLM.R4 are tagged on executed dedicated claims ledger tests"
echo "ok: KBR.GOVCLAIMS.2554 CONSIST.1 is tagged on an executed dedicated screen/coverage consistency test"
echo "ok: KBR.GOVCLAIMS.2722 ADRR.1 and ADRR.2 are tagged on executed dedicated ADR decision register tests"
echo "ok: KBR.GOVCLAIMS.2983 GOV.5 is tagged on an executed dedicated walk parity /governance test"
