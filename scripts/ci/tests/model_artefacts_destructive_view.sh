#!/usr/bin/env bash
# conveyor#2011 — a placed-view rebuild is an approval-gated destructive action. Without an
# approval the harness refuses and names the gate; with one it deletes the live view under
# If-Match, records the approval id in the write journal, and re-places the view. The live
# half's receipt is the committed evidence file this test also asserts.
#
# @verify=VIEWGATE.1 — a placed view rebuilt from a different source refuses without an
#   approval; the refusal names `approvals.request`, `model_views.delete` and `--approval-id`,
#   and nothing is written.
# @verify=VIEWGATE.2 — the same rebuild under an approval deletes the live view first
#   (If-Match, the approval id) and re-places it; the journal row carries the approval id.
# @verify=VIEWGATE.3 — a source view with no live row, and a matching partial record, are
#   created/resumed without an approval and write no delete; the self-test fixtures assert both.
# @verify=VIEWGATE.4 — the live proof's receipt docs/evidence/2026-12-11-destructive-view-gate.md
#   exists and names model_views.delete and the approval.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

out="$(python3 -I scripts/model-artefacts.py --self-test)"
printf '%s\n' "$out" | grep -qF "self-test: VIEWGATE.1/VIEWGATE.2 a placed-view rebuild refuses without an approval and deletes with one"

grep -qF 'approvals.request' scripts/model-artefacts.py
grep -qF 'model_views.delete' scripts/model-artefacts.py
grep -qF -- '--approval-id' scripts/model-artefacts.py

receipt=docs/evidence/2026-12-11-destructive-view-gate.md
[ -f "$receipt" ]
grep -qF 'model_views.delete' "$receipt"
grep -qF 'approval' "$receipt"
grep -qF '01a26142-f392-76b9-b230-2f7423016ea2' "$receipt"
grep -qF 'unchanged' "$receipt"

echo "ok: a placed-view rebuild refuses without an approval, deletes with one, and the receipt exists"
