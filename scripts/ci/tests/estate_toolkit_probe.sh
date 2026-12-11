#!/usr/bin/env bash
# conveyor#2092 P4.1 (TOOL.18) — the scientific_processor live-proof binding.
#
# What this proves, honestly:
#   - the probe harness's four self-test cases pass: read-only success, a missing-toolkit
#     refusal, the execute path (publish, probe, one call, scale-up/scale-back) against a fake
#     transport, and the missing `--inputs` refusal;
#   - the committed 2026-12-10 receipt observes a published scientific toolkit row.
#
# What it does NOT prove: the live publish/probe/call/scale against the estate GPU endpoint.
# The receipt records that explicitly as NEEDS-LIVE, and this binding refuses a receipt that
# silently drops that admission. The live run is `--execute` with the operator's inputs.
#
# Run: bash scripts/ci/tests/estate_toolkit_probe.sh
#
# @verify=TOOL.18
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

bash scripts/ci/tools/estate_toolkit_probe.sh --self-test

receipt="docs/evidence/t14/live/2026-12-10/scientific_processor-readonly.json"
if [ ! -s "$receipt" ]; then
  echo "estate_toolkit_probe: missing receipt $receipt" >&2
  exit 1
fi

python3 -I - "$receipt" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as handle:
    receipt = json.load(handle)
if receipt.get("toolkit") != "scientific":
    raise SystemExit(
        f"FAILED: receipt names {receipt.get('toolkit')!r}, not scientific"
    )
if receipt.get("published") is not True:
    raise SystemExit("FAILED: the receipt does not observe a published toolkit row")
if "NEEDS-LIVE" not in str(receipt.get("result", "")):
    raise SystemExit(
        "FAILED: the read-only receipt does not record the unexecuted live proof"
    )
print("OK: scientific published row observed; live publish/probe/call/scale remain NEEDS-LIVE")
PY
