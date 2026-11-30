# Tranche-12 review inputs (#1046)

The review that closes tranche 12 and authorises tranche 13. Its evidence must come from the
**same snapshot** as the exit it consumes — never from memory, never hand-typed ids. This
directory holds the one piece that can be built before the gate opens: `evidence.py`, the
deriver adapted from `../tr5/evidence.py` (same validated classes and strictness; tranche and
members are parameters).

## Fixed values (from #1046 and the tranche-review precedent)

| Field | Value |
|---|---|
| Tranche 12 | `01a1e9e1-3c15-7bd6-9249-1327c195635d` |
| Tranche 13 | authorisation target; id read from the snapshot |
| Member | `T15` |
| P0 project | `01a1dcb8-d24b-76de-b901-56fd56e001bc` |
| Delegation | `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` |
| Requester | `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` |
| Approver (distinct) | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |

## Run order

1. **Snapshot** at the deployed head (read-only):
   `SNAPSHOT_DATABASE_URL=… PROGRAMME_RECORD_BIN=<lane conveyor> scripts/snapshot-live.sh /tmp/tr12-review-snap`
2. **Exit** at that snapshot: `python3 scripts/check-tranche-exit.py --tranche 12
   --snapshot /tmp/tr12-review-snap/data --json-out /tmp/tr12-review-snap/exit.json` → exit 0.
3. **Evidence**: `python3 docs/evidence/tranche-review/inputs/tranche-12/evidence.py
   /tmp/tr12-review-snap/data --tranche 12 --members T15
   --exit /tmp/tr12-review-snap/exit.json > /tmp/tr12-review-snap/evidence.json`.
   It exits 2 if any validated class is empty; never patch around that.
4. **Assemble the five action inputs** under this directory, from `evidence.json`:
   - `01-approval-request-input.json` — `{gate: "tranches.review", kind: "action",
     proposed_answer: "continue", action: "tranches.review", input: <03>}` with a description
     naming the T15 exit, the zero-open register and the tr13 authorisation.
   - `02-approval-decide-input.json` — `{approval_id: <from 01>, decision: "approve",
     delegation_ref, note}`.
   - `03-tranches-review-input.json` — `{id: <tr12>, decision: "continue", delegation_ref,
     evidence: <evidence.json>}`.
   - `06-documents-compose-input.json` — `{title, project_id: <P0>, category: "tranche-review",
     unit: "tranche-12", publishable: true, body}`; the body carries the four required headings
     (Evidence, Benefit status, Risk and issue register, Decision) and every id read live.
   - `07-documents-publish-input.json` — `{id: <compose output>, publish: true}`.
5. **Live acts** through the branch binary (all three `DATABASE_*` URLs literal;
   `PROGRAMME_RECORD_LOCAL_BIN`/`PROGRAMME_RECORD_BIN` on the same build):
   `approvals.request` → `approvals.decide` (approve as a rule under the delegation) →
   `tranches.review` → `documents.compose` → `documents.publish`.
6. **Read-back**: `tranches.list` must show tr12 `closed` and tr13 `authorised` with a non-null
   `authorisation_review_id`; `documents.get` must show `published_at` and the four headings.
   The review id comes from `tranches.list`, not the action output (the tr6/tr7 trap).
7. **Receipt**: `docs/evidence/tranche-review/tranche-12.md`, tr9's shape, every id resolving in
   the read-back. Commit, push, one PR `Closes #1046`.

`evidence.py` was proved on a synthetic fixture: the positive path emits the three classes and
the detail, and an empty class exits 2. It derives nothing from a stale receipt.
