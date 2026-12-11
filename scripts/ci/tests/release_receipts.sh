#!/usr/bin/env bash
# #2094 REL.1 / REL.2 — the V4 release receipt is at the deployed revision, and an incomplete or
# mismatched receipt is refused. REL.1's live acceptance run is recorded in the receipt; REL.2 is
# the negative contract this script proves through the checker's self-test.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# @verify=REL.1
# @verify=REL.2
if ! python3 -I scripts/ci/receipts_check.py self-test; then
  exit 1
fi
python3 -I scripts/ci/receipts_check.py release
