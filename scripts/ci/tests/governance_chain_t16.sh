#!/usr/bin/env bash
# conveyor#2090 LIFE.16 — the T16 delivery-contract record.
#
# @verify=LIFE.16 the T16 delivery-contract request is raised and signed, its Board approval is
# recorded, and the 2026-11-23 claim is marked superseded and unedited.
#
# T16 has no live delivery contract (GAP-2090-15); ADR 0030 §2 is the record. The check therefore
# reads the repository record only — no live read and no write — and the self-test mutates the
# record to prove the checker refuses each missing fact.
#
# Run: bash scripts/ci/tests/governance_chain_t16.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

out="$(python3 -I scripts/governance-chain.py --self-test 2>&1)" || {
  printf '%s\n' "$out" >&2
  echo "governance_chain_t16: FAIL — the self-test did not pass" >&2
  exit 1
}
if ! grep -qF "T16 self-test: all cases passed" <<<"$out"; then
  printf '%s\n' "$out" >&2
  echo "governance_chain_t16: FAIL — the self-test did not report all cases" >&2
  exit 1
fi

check="$(python3 -I scripts/governance-chain.py --project T16 --check 2>&1)" || {
  printf '%s\n' "$check" >&2
  echo "governance_chain_t16: FAIL — the acceptance check did not pass" >&2
  exit 1
}
if ! grep -qF "all T16 governance-chain checks passed" <<<"$check"; then
  printf '%s\n' "$check" >&2
  echo "governance_chain_t16: FAIL — the acceptance check did not report a pass" >&2
  exit 1
fi

echo "governance_chain_t16: ok — LIFE.16 record is raised, signed and superseded"
