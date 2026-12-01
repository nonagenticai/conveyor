---
document: GEMBA-WALK/statement-of-architecture-work
version: 2
status: draft
project: GEMBA-WALK
category: statement-of-architecture-work
phase: A
plateau: PSA
owner: programme-architect
reviewer: SRO
review_date: 2026-12-03
---

# GEMBA-WALK — Statement of Architecture Work

> **Version 2 — 2026-11-27 (CR-WALK-001, ADR 0024).** The assignment is amended: the client is
> served at `https://game.nonagentic.ai/` at the root with its own public client `conveyor-game`,
> and the production sign-in is part of the delivery. The v1 contract is superseded, not edited in
> place; the change re-opens the Phase-A gate.

> **Version 3 — 2026-12-01 (CR-WALK-002, ADR 0025/0026).** The assignment is amended: the client is
> a **permanent second UI** beside the operator app (two peers, one contract, different audiences);
> the world is the nine-level building with role assumption, the andon cord and a 3D renderer
> selected by ADR 0026. There is no primacy decision. The v2 contract is superseded, not edited in
> place; the change re-opens the Phase-A gate.

## Assignment

The Architecture Board assigns the GEMBA-WALK project to design and build the conveyor's game-style
client at `https://game.nonagentic.ai/` as a **permanent second UI** beside `apps/web`, under ADR
0021, ADR 0024, ADR 0025 and the owner's directions of 2026-11-26, 2026-11-27 and 2026-12-01. The
assignment is the Phase-A contract: it authorises the architecture work; it does not authorise a
backend change, a primacy claim or the retirement of either client.

## Scope

**In:** the game host and its boundary (one image and service); route parity with the census
`apps/web` patterns at the host root; the operator `/walk/*` 308; reachability and schema-rendering
of the registered actions; the nine-floor building (SPEC §4.1), the Kata tower, stairs and lifts;
roles assumed from the tenant's configuration; the andon cord; DOM sheets; the `WorldView` port,
the 3D adapter and the canvas baseline; the frozen census and completeness instrument;
per-destination Playwright specs; accessibility and performance budgets; deployment in the existing
image; the dedicated public client `conveyor-game`, its realm-patch Job and read-back; the live
sign-in proof.

**Out:** any new table, action, event, port or decision store; a second backend, read model, realm,
deployment or image; SSR; native mobile; free-form chat/audio/video; a fixture or embedded snapshot;
`/design/` changes; the retirement or primacy of either client; the backend features the building
needs (presence, strategy, cluster and hardware reads) are not invented here.

**Boundary rule:** a capability the server does not expose is an honest gate. A need for new
backend surface stops the work and escalates; it is never added by this project.

## Responsibilities

| Role | Responsibility |
|---|---|
| Architecture Board | reviews this set and records one compliance level; approves the contract when the repository is used |
| SRO / sponsoring group | accepts the benefit and the completeness evidence; the owner signs the game UI's acceptance |
| programme-architect | owns the architecture set, the artefact register and the contract; never signs its own contract |
| programme-manager | owns the WBS, baseline, registers, the issue queue and the instrument's operation |
| business-analyst | owns the brief and the analysis inception |
| BCM | owns the benefit profile, the baseline and the transition measurement |
| delivery sessions (G0, S1–S4) | own their files and specs; a seam change stops and asks the parent's owner |
| platform / security | owns the serving, identity, headers and secret hygiene |

## Acceptance criteria

1. The completeness gate in `docs/plans/GEMBA-WALK.md` §7 and §13: every §10.5 destination and
   retained V1 route has a walk route and a spec asserting empty, error, happy and one refusal or
   write; the building map assigns every census route a home room.
2. Every action in the frozen census is reachable and schema-rendered; an expired exemption fails.
3. The named write flows round-trip with the standard envelope, `If-Match`, `Idempotency-Key` and
   approval; a refusal is shown verbatim with no optimistic mutation.
4. Accessibility: keyboard path for every capability, focus return, contrast, 200 % zoom and
   390 px with no horizontal scroll.
5. Performance: the budgets in the spec §9, with a 5-minute soak; the engine protocol recorded for
   ADR 0022.
5a. Host and identity: the game host serves only the walk and the API, the operator origin is
   unchanged and 308s `/walk/*`, the client `conveyor-game` is read back from the admin API, and a
   real `conveyor-e2e` sign-in lands on the Portfolio read.
6. The owner's acceptance of the game UI is recorded; `apps/web` remains the operator UI and
   neither client is retired.
7. The P7 building gates: the nine-floor walk, the lift ride, role assumption, the andon cord, and
   ADR 0026's measured renderer selection.
8. The closure review records the outcome against this assignment; a deviation is a change request.

## Contract

This document is the **Phase-A Statement of Architecture Work**. When the T9 repository is used,
`architecture.contracts_request` records it, `architecture.board_decide` records the Board's
decision with a published `delegation_ref`, and `architecture.contracts_approve` is performed by a
**distinct approver** — never the requester, never a claimed human.

**Live record (read back 2026-11-27).** The v2 contract `01a21bf7-f6f5-7a41-a88e-12389b89b42d` is
`live`, approved at 2026-11-27T07:46:25Z by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` through gate
`01a21bf8-0bd5-779e-9a2d-9824bb1e2b41`; the Phase-F delivery contract
`01a21bfb-1241-7db1-9874-eacca12914b4` is `live`, approved by the same distinct approver through
gate `01a21bfb-2710-7e9c-b872-90ccac7f68ec`. Both were read through `architecture.contracts_get`.

The approved body is immutable;
a change is a new version and re-opens the gate.

The design gate and the Phase-G compliance review use a live **delivery contract**, not this SoAW
(programme-architect, #395). The delivery contract is created in G0 under this amended assignment (CR-WALK-001).

## Links

- Brief: `00-project-brief.md`
- Architecture: `02-architecture-design.md`
- Register: `03-artifact-register.md`
- Plan: `docs/plans/GEMBA-WALK.md` §7, §11
- ADR: `docs/decisions/0021-gemba-walk-client.md`; `docs/decisions/0024-gemba-walk-host-and-identity.md`;
  `docs/decisions/0025-two-client-uis.md`; `docs/decisions/0026-nine-floor-renderer.md`
- Change requests: `08-change-request-001-host-and-identity.md`,
  `10-change-request-002-nine-floor-building.md`
- Standard: `docs/plans/T9-architecture-capability.md` §4.3–§4.5; `#395`
