---
document_id: "01a2758c-f3fc-7732-a515-31318f0617dd"
version: 1
title: "User stories — T18 The real V2 UI (retrospective, 2026-11-28)"
project: "T18"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:37:14.790017+00:00"
---

# User stories — T18 The real V2 UI (retrospective, 2026-11-28)

## Personas

The slice's Stakeholder Map names: Sponsoring group — tranche-4 authorisation, the red acceptance record and the decision to keep T18 active (engagement: decide); SRO — accountable for the V2 UI capability and the tranche outcome (engagement: accountable); Programme architect (conveyor-e2e) — owns the slice, the route table and the Phase A–D set (engagement: responsible); Architecture Board — approves the Phase A–D set and the delivery contract (engagement: approve); Tenant operator — signs in and drives every destination; the user the coverage instrument measures (engagement: consult). The live row is `active` at version 1; the instrument each story is proved through is `acceptance/programme/T18.toml`.

## Stories

- As the Sponsoring group, I want measure the application, never the pack, removing the driver: the design mock is credited as the real UI.
- As the SRO, I want every §10.5 destination is a route in the one application, removing the driver: no V2 route exists in apps/web at main@490ad555.
- As the Programme architect (conveyor-e2e), I want the UI never reaches around the action registry, removing the driver: backend families belong to other slices and may be absent.
- As the Architecture Board, I want sequence the delivery units rather than parallelise them, removing the driver: app.rs and screens/mod.rs are single-writer files.
- As the Tenant operator, I want honest gates, each asserted in a spec, removing the driver: signed-out and forbidden deep links are distinct states.
- As the Owning slices T4, T5, T7, T9, T10, T11, T13, T16 and T17, I want drive the T12 organisation loop from the UI, removing the driver: the app produces no acceptance evidence for the programme.

## Scenarios

S1 R1 T18-1 (issue #562) — acceptance: the gate check.
S2 R2 T18-1 to T18-5 — acceptance: the gate check.
S3 R3 the owning slices and T18 — acceptance: the gate check.
S4 R4 each delivery unit — acceptance: the gate check.
S5 R5 scripts/build-v2-coverage.py — acceptance: the gate check.
S6 R6 every screen module — acceptance: the gate check.
S7 R7 the destination screen — acceptance: the gate check.
S8 R8 T18-1 with T1 and T10 — acceptance: the gate check.
S9 R9 T18-5 (issue #566) with T12 — acceptance: the gate check.
S10 R10 the T18 lane — acceptance: the gate check.
 The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: a signed-in tenant drives portfolio → programme → project → work package, organisation → release → binding, procedures intake → publish, tools call → ledger, improve → kata → adoption, operations incident → postmortem, and the ADM phase rail from the app; every destination's spec asserts empty, error, happy and one refusal; the V2 coverage record reports exists only from a real route and a present spec; no production screen renders a fixture

## Verify

`python3 scripts/verify-project.py --project T18 --snapshot <snap>/data` runs the 15 gate checks; `docs/evidence/rework/T18.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T18`; the live record is the snapshot the receipt cites.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #559 — T18: the real V2 UI — the normative spec, the plan and the programme artefacts
  - #562 — T18-1: the shell, the route registry and the delivery view
  - #563 — T18-2: Organisation, Jobs, Agents, Decisions, Project types, Plan and Validation
  - #564 — T18-3: Procedures, Capabilities, Authoring, Execution and Run history
  - #565 — T18-4: Tools, Metering, Operations and Improve
  - … and 4 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22404-3e65-7131-9106-6b38f616d532.html`.

## Notes

- Scope: the stories of T18 — The real V2 UI; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
