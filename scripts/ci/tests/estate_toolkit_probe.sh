#!/usr/bin/env bash
# conveyor#2092 P4.1 (TOOL.18) — the scientific_processor live-proof binding.
#
# What this proves: the probe harness's four self-test cases pass, and the committed
# 2026-12-11 execute receipt records a real live run against the estate:
#   - `toolkits.publish` republished the embedded manifests and recorded `scientific`;
#   - `tools.probe` observed the `scientific` destination live;
#   - one `tools.call` to `scientific.meta_analysis` returned the pooled effect;
#   - the `scientific-processor` deployment was scaled up and back to its own replicas.
#
# Run: bash scripts/ci/tests/estate_toolkit_probe.sh
#
# @verify=TOOL.18
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

bash scripts/ci/tools/estate_toolkit_probe.sh --self-test

receipt="docs/evidence/t14/live/2026-12-11/scientific_processor.json"
if [ ! -s "$receipt" ]; then
  echo "estate_toolkit_probe: missing LIVE receipt $receipt" >&2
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
if receipt.get("mode") != "execute":
    raise SystemExit(f"FAILED: receipt mode is {receipt.get('mode')!r}, not execute")
result = str(receipt.get("result", ""))
if "NEEDS-LIVE" in result:
    raise SystemExit("FAILED: the receipt still admits the live proof as NEEDS-LIVE")
if "LIVE PROOF" not in result:
    raise SystemExit(f"FAILED: receipt result is not a live proof: {result!r}")

publish = receipt.get("publish")
if not isinstance(publish, dict) or not any(
    row.get("key") == "scientific" for row in publish.get("toolkits", [])
):
    raise SystemExit("FAILED: toolkits.publish did not record the scientific toolkit")

probe = receipt.get("probe")
if not isinstance(probe, dict) or not any(
    row.get("key") == "scientific" and row.get("probe") == "live"
    for row in probe.get("toolkits", [])
):
    raise SystemExit("FAILED: tools.probe did not observe scientific live")

if "pooled_effect" not in json.dumps(receipt.get("call")):
    raise SystemExit(
        f"FAILED: the call is not the scientific.meta_analysis answer: {receipt.get('call')!r}"
    )

for leg in ("scale_up", "scale_back"):
    if "scaled" not in str(receipt.get(leg, "")):
        raise SystemExit(f"FAILED: the {leg} leg did not record a scale: {receipt.get(leg)!r}")

print("OK: live publish/probe/call/scale recorded; scientific.meta_analysis answered")
PY
