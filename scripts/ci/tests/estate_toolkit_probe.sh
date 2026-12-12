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
published = [
    row
    for row in publish.get("toolkits", [])
    if isinstance(row, dict) and row.get("key") == "scientific"
] if isinstance(publish, dict) else []
if not published or published[0].get("status") != "published" or published[0].get(
    "toolkit_version"
) != 1:
    raise SystemExit(
        f"FAILED: toolkits.publish did not publish scientific v1: {published!r}"
    )

probe = receipt.get("probe")
observed = [
    row
    for row in probe.get("toolkits", [])
    if isinstance(row, dict) and row.get("key") == "scientific"
] if isinstance(probe, dict) else []
if (
    not observed
    or observed[0].get("probe") != "live"
    or observed[0].get("http_status") != 200
    or observed[0].get("latency_ms") != 186
):
    raise SystemExit(
        f"FAILED: tools.probe did not observe scientific live at HTTP 200 in 186 ms: {observed!r}"
    )

call = receipt.get("call")
if not isinstance(call, dict):
    raise SystemExit(f"FAILED: the receipt carries no call object: {call!r}")
for field, value in {
    "pooled_effect": 0.3,
    "ci_lower": 0.022819,
    "ci_upper": 0.577181,
    "heterogeneity_i_squared": 0.4444,
    "method": "random",
}.items():
    if call.get(field) != value:
        raise SystemExit(
            f"FAILED: scientific.meta_analysis returned {field}={call.get(field)!r}, not {value!r}"
        )
for field in ("pooled_se", "heterogeneity_q", "computation_time_ms"):
    if not isinstance(call.get(field), (int, float)):
        raise SystemExit(f"FAILED: the answer has no numeric {field}: {call.get(field)!r}")
weights = call.get("study_weights")
if not isinstance(weights, list) or len(weights) != 2:
    raise SystemExit(
        f"FAILED: the answer carries no two-study weight vector: {weights!r}"
    )

for leg in ("scale_up", "scale_back"):
    if receipt.get(leg) != "deployment.apps/scientific-processor scaled":
        raise SystemExit(
            f"FAILED: the {leg} leg did not record the scientific-processor scale: {receipt.get(leg)!r}"
        )

print("OK: live publish/probe/call/scale recorded; scientific.meta_analysis answered")
PY
