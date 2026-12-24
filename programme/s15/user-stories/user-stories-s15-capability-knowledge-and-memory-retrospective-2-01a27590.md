---
document_id: "01a27590-2ed1-7101-ac09-7212e084e4b7"
version: 1
title: "User stories — S15 Capability, Knowledge and Memory (retrospective, 2026-11-28)"
project: "S15"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:37:27.554608+00:00"
---

# User stories — S15 Capability, Knowledge and Memory (retrospective, Phase G)

## Personas

A capability author who declares what a capability can do, which executor runs it and which pinned knowledge it may read; and an operator who needs a run to refuse before its first step when the capability is not ready, rather than degrade silently mid-run. Both read the capability row and the run record the conveyor already owns.

## Stories

- As a capability author, I want a capability to exist as a persisted aggregate with an executor spec and a versioned knowledge binding, so that a card's run resolves one capability rather than reconstructing intent from prompt text.
- As an operator, I want readiness checked before the first step with `409 capability_not_ready`, so that an unready capability fails visibly instead of producing an ungrounded answer.
- As a run, I want cited passages to come from a pinned `strata` pack and memory to be recalled by `source_id`, so that retrieval and memory are the same binding rather than two routes.

## Scenarios

S1 a run resolves capability, executor and binding; S2 readiness refuses before the first step; S3 a cited passage comes from the pinned pack; S4 memory is written, consolidated and recalled by `source_id`; S5 a degraded source mid-run reports `knowledge_degraded`. Steps 1–4 are delivered; step 5's actions and two gate properties remain open and are recorded as open, not as met.

## Verify

`python3 scripts/rework-content-check.py --project S15 --content docs/evidence/rework/tranche-7/rework-content-S15.json --snapshot /tmp/snap-7/data --wsjf 10,8,7,13 --closes false`, then the factory run with `--keep-active` and the receipt assertion; the review level is `consistent` because the open step-5 work is named rather than rounded up.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #9 — S15 — live strata proof and native memory provenance
  - #969 — S15: prove the memory write'\''s transaction boundary and amend the gate
- This document's published page: `docs/design/docs/output-01a22911-3d28-735c-9809-9b86c03713b7.html`.

## Notes

- Scope: the stories of S15 — Capability, knowledge and memory; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
