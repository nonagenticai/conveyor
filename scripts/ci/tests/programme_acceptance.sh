#!/usr/bin/env bash
# #2094 REL.5 — S07's properties (a)-(g) are recorded on one run, the three search_eval
# invocations are named, the §5.6 decision is written, the S07 lesson is recorded and the §10.3
# assumption is corrected.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# @verify=REL.5
python3 -I scripts/ci/receipts_check.py programme
