---
document: merqi/M0-decisions/D1-gemba-marketing-sales-placement
version: 1
status: draft
project: M0
category: decision
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# D1 — Gemba Walk placement of the Marketing and Sales work surfaces

## Context

The Gemba Walk names Marketing and Sales as fixed core staff roles (GEMBA-WALK-SPEC §3) and places
the Go-To-Market room on Strategic 2 with no route, but neither department has a room, route or
destination (§4.1). The blueprint delta left the placement to M2 with the owner deciding
(`M0/blueprint-delta.md` §2, §5). The owner was asked for the placement principle on 2026-12-04.

## Decision

**Decided by the owner, 2026-12-04.** Marketing and Sales use the building's existing tactical and
staff floors: the Chief Commercial Officer and Chief Marketing Officer occupy tactical-level space,
and Sales staff and Marketing staff occupy the staff-level rooms. No new wing and no bespoke
campaign room is created.

**Every marketing and sales campaign is a regular MSP programme with SAFe projects.** A campaign
registers in the existing programme model — a programme row, its projects, WBS and work packages,
cards, runs and approvals — and the walk renders it through the existing Portfolio & plan
destinations. A campaign is not a new aggregate, table, action or client.

The Go-To-Market room on Strategic 2 remains the **honest not-yet-live gate** for strategy until the
strategy slices name their reads; it is not a Marketing or Sales work surface (GEMBA-WALK-SPEC §4.1,
§14).

M2 designs the exact rooms, routes and sheets within GEMBA-WALK-SPEC §4.1 and **proposes** the spec
amendment where §2 and §4.1 place the C-level on Strategic 2 while this decision places the CCO/CMO
on the tactical floor. The owner approves the amendment; until then the spec is unchanged.

**Amended in part by D5 (2026-12-04).** The room placement above is withdrawn: the walk gets no
Marketing or Sales rooms, and campaign, lead and pipeline work rides the existing Portfolio & plan
destinations. The campaign-as-programme decision and the Go-To-Market gate stand; M2 no longer
proposes a CCO/CMO spec amendment.

## Consequences

- **Superseded in part by D5:** M2 no longer produces a `gemba-destination-map.md`; it produces the
  client-surface reuse map over the existing destinations. No CCO/CMO spec amendment is proposed,
  and no Marketing/Sales room is built.
- Campaign work rides the existing `/portfolio`, `/portfolio/:programme_id`, `/programme`, `/plan`,
  `/execution` destinations; no new destination family is created for "campaigns".
- The GTM room's gate stays honest: no strategy read is invented for the walk.

## Evidence

- Owner direction, 2026-12-04 (this session): "marketing and sales have their own tactical and
  operational/staff floor space already (CCO / CMO) (Sales staff / Marketing staff); every marketing
  and sales campaign is a regular MSP program with SAFe projects."
- `docs/design/GEMBA-WALK-SPEC.md` §2 (the nine floors), §3 (Marketing and Sales as staff roles),
  §4.1 (Strategic 2 GTM room; no Marketing/Sales room).
- `M0/blueprint-delta.md` §2 and §5.

## Alternatives

- **Operations 2 Kanban organisations** — campaigns as boards on `/boards`. Rejected: a campaign is
  a programme with SAFe projects; boards remain the work-package surface, not the programme record.
- **Operations 1 work packages only** — leads and proposals as cards on `/card/:card_id`. Rejected:
  it loses the tactical and staff ownership the owner names and gives the departments no home room.
- **Defer to M2** — rejected: the owner gave the placement now; M2 designs the routes inside it.

## Links

- `docs/plans/merqi/M0/briefs/M2-target-architecture.md` (M2.3 destination map)
- `docs/plans/merqi/M0/blueprint-delta.md`
- `docs/design/GEMBA-WALK-SPEC.md`
- `docs/plans/merqi/M0/decisions/DECISION-REGISTER.md`
