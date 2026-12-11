#!/usr/bin/env bash
# #2094 REL.6 — S09's properties a-g are recorded with the deployed MinIO endpoint, the bucket
# policy and the credential source (by reference, never a value), and the nine linked issues.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# @verify=REL.6
python3 -I scripts/ci/receipts_check.py s09
