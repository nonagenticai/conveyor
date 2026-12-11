#!/usr/bin/env bash
# #2094 REL.3 / REL.4 — the two licence-gated legs are recorded (measured or gated with their
# refusal), S21's plan has its one reproducing Gate command, and v1-p66-1 carries the
# delivery-card marker its lane-refusal clause names.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# @verify=REL.3
# @verify=REL.4
python3 -I scripts/ci/receipts_check.py licence
