---
document_id: "01a26626-bc04-737a-b48a-1c1001734059"
version: 1
title: "GEMBA-WALK — Statement of Architecture Work"
project: "GEMBA-WALK"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-11T18:06:07.187395+00:00"
---

# GEMBA-WALK — Statement of Architecture Work

Version 2 (2026-11-27, CR-WALK-001, ADR 0024). The v1 contract is superseded, not edited in place;
the change re-opens the Phase-A gate. This is the assignment the Architecture Board approves; it
authorises the architecture work, not primacy, a backend change or the retirement of `apps/web`.

## Assignment

The Architecture Board assigns the GEMBA-WALK project to design and build a second, game-style
client at `https://game.nonagentic.ai/` as a candidate primary UI, under ADR 0021, ADR 0024 and the
owner's directions of 2026-11-26 and 2026-11-27. The client consumes the existing action registry,
read routes, identity provider and SSE; it adds no table, action, event, port or decision store. The
assignment is the Phase-A contract: it authorises the architecture work and its delivery, and it
records the boundary that a capability the server does not expose is an honest gate.

## Scope

In scope: the game host and its boundary (one image and service); route parity with the 56 route
patterns at the host root; the operator `/walk/*` 308; reachability and schema-rendering of the 638
registered actions; the seven wings and their rooms; seats as view presets; DOM sheets; the
`WorldView` port and canvas-2D baseline; the frozen census and parity instrument; per-destination
Playwright specs; accessibility and performance budgets; deployment in the existing image; the
dedicated public client `conveyor-game`, its realm-patch Job and read-back; the live sign-in proof.
Out of scope: any new table, action, event, port or decision store; a second backend, read model,
realm, deployment or image; SSR; native mobile; chat/audio/video; a fixture or embedded snapshot;
`/design/` changes; `apps/web` retirement before the P6 gate.

## Responsibilities

The Architecture Board reviews this set and records one compliance level. The SRO and sponsoring
group accept the benefit and the P6 evidence; the owner makes the primacy decision. The programme
architect owns the architecture set, the artefact register and the contract, and never signs its own
contract. The programme manager owns the WBS, baseline, registers, the issue queue and the
instrument. The business analyst owns the brief and the analysis inception. The BCM owns the benefit
profile, baseline and transition. The delivery sessions own their files and specs. Platform and
security own serving, identity, headers and secret hygiene. A live or end-to-end part is accepted by
a fresh verifier, never by its builder.

## Acceptance criteria

1. The P6 gate: every destination and retained V1 route has a walk route and a spec asserting empty, error, happy and one refusal or write.
2. Every action in the frozen census is reachable and schema-rendered; an expired exemption fails.
3. The named write flows round-trip with the standard envelope, `If-Match`, `Idempotency-Key` and approval; a refusal is shown verbatim with no optimistic mutation.
4. Accessibility: keyboard path for every capability, focus return, contrast, 200 % zoom and 390 px with no horizontal scroll.
5. Performance: the budgets in the spec §9, with a 5-minute soak.
6. Host and identity: the game host serves only the walk and the API, the operator origin is unchanged and 308s `/walk/*`, the client `conveyor-game` is read back from the admin API, and a real `conveyor-e2e` sign-in lands on the Portfolio read.
7. The owner's primacy decision is recorded; without it `apps/web` remains the default entry.
8. The closure review records the outcome against this assignment; a deviation is a change request.

## Contract

This document is the Phase-A Statement of Architecture Work. The live record (read back 2026-11-27)
holds the v2 contract `01a21bf7-f6f5-7a41-a88e-12389b89b42d` as `live`, approved through the
distinct approver's gate `01a21bf8-0bd5-779e-9a2d-9824bb1e2b41`, and the Phase-F delivery contract
`01a21bfb-1241-7db1-9874-ecca12914b4` as `live`, approved through its own gate. The approved body is
immutable; a change is a new version and re-opens the gate. The design gate and the Phase-G
compliance review use the live delivery contract, not this statement; the compliance review records
one level against that contract when the project closes.
