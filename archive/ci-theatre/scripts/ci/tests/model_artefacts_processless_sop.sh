#!/usr/bin/env bash
# conveyor#1724 — the model-artefacts harness applies and verifies a process-less SOP.
#
# @verify=SOPNP.1 — a human-task BPMN's ingest returns a procedure and no process (#1639); the
#   harness must not index a process_id, must derive the steps from the procedure's acceptance
#   criteria, and verify must accept the resulting row; a predecessor whose entry keys the
#   source no longer draws is replaced by a fresh row and retired, never left with stale keys.
#
# The path and its fixtures live in `scripts/model-artefacts.py --self-test`, which the
# design-pack list already runs; this pins the evidence line the issue counts.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

out="$(python3 -I scripts/model-artefacts.py --self-test)"
printf '%s\n' "$out" | grep -qF "SOPNP.1 a process-less SOP applies and verifies without a process"
printf '%s\n' "$out" | grep -qF "SOPNP.2 a stale predecessor is replaced by a fresh procedure-backed row"
printf '%s\n' "$out" | grep -qF "SOPNP.3 a re-apply resumes the process-less SOP without a second ingest"
echo "ok: a process-less SOP applies and verifies without a process; a stale predecessor is replaced"
