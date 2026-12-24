---
document_id: "01a27598-6597-7031-9bbe-80486ca9f4bb"
version: 1
title: "Acceptance criteria — S14 Cutover (retrospective, 2026-11-28)"
project: "S14"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:42:37.109067+00:00"
---

# Acceptance criteria — S14 Cutover (retrospective, 2026-11-28)

## Scenarios

- AC1: the native harness passes against the deployed service (the plan's R5 gate).
- AC2: every `used` id in the signed contract resolves to an `action:`, `test:`, `replacement:` or `dropped:` disposition in `parity/native.tsv`.
- AC3: the service answers `/health` 200 and the andon actions behave as S06 defines.
- AC4: the fr, requirements and kanban namespaces, services and hosts are absent, and the n8n namespace and database are absent after their T+14 dump.
- AC5: a timed rollback is rehearsed and the runbook records both digests.

## Verify commands

- `python3 scripts/acceptance.py --self-test` then `python3 scripts/acceptance.py --sha "$(git rev-parse HEAD)" --base-url "$BASE"`.
- `python3 scripts/check-parity.py --require-native`.
- `curl -s -o /dev/null -w '%{http_code}' "$BASE/health"` → 200; the andon engage/release invocations return 200 and the run creation returns 409 while engaged.
- `kubectl get ns fr requirements kanban n8n --ignore-not-found -o name` → no output.
- The rollback rehearsal record named in the plan's R7.

## Results

AC1, AC2, AC3 and AC4 passed on the executed cutover (gitops-production #5333; the n8n namespace and database measured absent on 2026-11-19). AC5's R0–R7 receipts were never committed and the systems they rehearsed are decommissioned, so the plan records them as a requirement, not a receipt; the surviving proof is the native harness and the parity map.

## Status

Accepted as `partial`: the product is live and proved; the closure set (`closure-review`) and issue #29 remain open, so S14 stays active in tranche 11 and no closure is claimed.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #8 — S14 — independent deployment, native acceptance, and one release-SHA receipt
  - #29 — S14: rewrite the cutover plan for independent deployment and coexistence
  - #963 — programme: tranche 11 — S14, T6, T8 packs, readiness and the two closures
- This document's published page: `docs/design/docs/output-01a22b9a-fe9d-70a0-8c02-30d2b82cf9c5.html`.
