# T12 acceptance decision — 2026-12-20 (issue #3132)

Evidence pack for the governed acts that record the T12 close-or-reopen decision.

## Measured state before the decision (origin/main e78c8420f0; live pod sha256:8fbfb7c1)

- Live project row T12 `01a1d039-0d36-7de8-891c-4d3dcf110cf5`: `status: closed`, version 17,
  `meta.viability: rework`, status reconciled 2026-12-16
  (`docs/evidence/rework/T12/2026-12-16-projects-get.json`).
- Closure gate `01a22d33-bd2a-70a8-832c-bc593fde2618`: approved `rule` by `conveyor-approver`
  (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.
- Published closure reviews `01a2662a-dd41-7597-8e7d-4b248a4ba7a3` and
  `01a27599-a47c-7289-99a4-2f33b9e5e75e` both list the four open acceptance items.
- `acceptance/programme/T12.toml` records `acceptance_open` with the four items;
  `docs/evidence/rework/T12.json` verdict `red`; `docs/evidence/claims.json` `project:T12`
  `UNPROVEN` (reason: acceptance-open).

## The four recorded open items — measured outcome on the recorded evidence

1. **P7's live half** — DISCHARGED. `docs/evidence/t12-live-953ee444.md` records the live exercise
   on 2026-12-04 → 2026-12-06 (issue #1471, PR #1638): failed deploy at 18:33Z (`ErrImagePull`),
   incident card `01a24255-5f16-77b0-babe-502652edd438`, triage, promoted lesson
   `01a24258-585e-7c3b-b932-a191e31117df`, engine-gated mitigation, postmortem
   `01a249bd-34a6-7f6f-aaa6-3ea2aab6ec46`, resolution 2026-12-06T05:04:30Z.
2. **The rollback exercise** — OPEN. T12.P2.1 records two rollback exercises (before rev 609
   `sha256:953ee444…` → predecessor `sha256:39527fcb…` at 18:37:23Z, `/health` 200 at 18:37:44Z;
   2026-12-06 `2e576b8a…` → `42c1ee91…`, `/health` 200 05:04:15Z, rolled forward 05:05:22Z), but
   the receipt does not record the command run, and the production rollback through the deployment
   repository and GitOps remains GATED (`docs/evidence/receipts/2094/P4-runtime-rollback.md`,
   `p42: applier`). Remaining item carried by open issue #3136.
3. **The budget refusal observed is the inference router's rather than a conveyor-side spend gate**
   — DISCHARGED. T12.P3.2 records `tools.call` → `429 tool_budget_exceeded` on `speech.synthesize`
   before any destination call (run `01a249cc-06f0-7cad-902d-d23ace90d522`, binding
   `01a249cc-1e1a-7a23-a066-ff10a2c2e6fe`; `tools.usage` 0 calls), and the budget binding is decided
   by ADR 0032 (2026-12-10): tenant-default with programme and job overrides
   (`docs/decisions/0032-budget-binding.md`, `docs/evidence/v4-budget-binding.md`).
4. **No live benefit delta is claimed** — OPEN. The B-LOOP baseline (10.0 h) is withdrawn as
   unsupported (`docs/plans/T12/evidence.md` Correction 2026-12-11); the measured post is 34.51 h
   (measurement `01a249be-43e0-7fd6-b9b7-e87836dadb71`, transition
   `01a249be-4bfd-74b8-8bc5-4aaa434d58d6`) against the 15 h target (missed; benefit row `draft`).
   B8 (0 → 59, target 52, `realized`) and B7 (0 → 1) measured deltas are sound, but the T12/BCM
   owners' acceptance verdict on the benefit clause is not recorded. Remaining item carried by open
   issue #3134.

## Decision

REOPEN T12: two of the four items remain open and are carried by open issues (#3136 for the
rollback receipt/production exercise; #3134 for the benefit-clause verdict). Recorded as a rule
decision under the published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`
(`conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from the requester
`georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`).
