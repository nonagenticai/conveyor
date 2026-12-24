---
document_id: "01a2757c-684c-734e-b2c5-85c7e315def3"
version: 1
title: "Evidence — S14 Cutover — deploy, seed, rehearse, decommission fr / RM / Planka"
project: "S14"
unit: "S14"
category: "evidence"
published_at: "2026-12-14T17:02:43.188128+00:00"
---

# Evidence — S14 Cutover

## Claim

S14 executed the cutover: one native service serves the agent platform's conveyor path, the legacy fr, requirements and Planka surfaces are absent by object, and a rollback runbook exists with its rehearsal record. The project is `partial` because issue #29 — the plan rewrite — remains open.

## Evidence

- `docs/plans/slices/S14-cutover.md` — the plan, its §7 gate and the §9.9 decommission order.
- `acceptance/native.toml`, `scripts/acceptance.py`, `.github/workflows/acceptance.yml` — the native harness shipped by #8 (PR #483).
- `parity/native.tsv`, `scripts/check-parity.py` — the parity map and its gate.
- GitOps #5333 — the decommission merge; the n8n namespace and database measured absent on 2026-11-19.

## Verification

Run `python3 scripts/acceptance.py --self-test` for the hermetic harness, then `python3 scripts/check-parity.py --require-native` at a checked-out main. The live harness needs `BASE`, `TOK`, `CARD` and the k3s kubeconfig exported; the plan's §7 lists every probe. The R0–R7 receipts do not exist and are not claimed.

## Links

- Plan: `docs/plans/slices/S14-cutover.md`
- Artefact index: the published `architecture-artifact` document for S14.
- Units: #8 (closed), #29 (open).

## Gap

The R0–R7 receipts and the P6 release receipt were never committed and the systems they rehearsed are decommissioned; the plan records them as requirements, not receipts. The closure set is outstanding because #29 is open, so the project stays active and no closure review is claimed.
