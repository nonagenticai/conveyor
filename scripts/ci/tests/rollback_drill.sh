#!/usr/bin/env bash
# #2094 REL.7 / REL.8 — the runtime proofs and the deploy, migration and budget boundaries are
# recorded (measured, gated with the refusal, or a decision the owner owes), and the rollback
# bound is present.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# @verify=REL.7
# @verify=REL.8
python3 -I scripts/ci/receipts_check.py rollback
