---
document: merqi/M0-decisions/D5-marketing-sales-operating-model
version: 1
status: draft
project: M0
category: decision
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# D5 — Marketing and Sales: work and role presets, not line management

## Context

The Gemba Walk names Marketing and Sales as fixed core staff roles and the Go-To-Market room on
Strategic 2, but neither department has a room, route or destination (`docs/design/GEMBA-WALK-SPEC.md`
§3, §4.1). D1 (2026-12-04) placed CCO/CMO tactical rooms and Sales/Marketing staff rooms, and made
every campaign a regular MSP programme with SAFe projects. The owner then questioned the value of
Marketing and Sales as line-management roles in the operations department and did not want the
conveyor fabric overcomplicated. The 2026-12-04 interview answered the operating model.

## Decision

**No line-management structure.** Marketing and Sales do not become departments, jobs, positions,
authority/RACI rows or hiring paths in conveyor's organisation model. The organisation model is left
as it is. Nothing in this increment requires an org unit.

**Marketing and Sales exist as work and as walk role presets.** A campaign is a programme with
projects, WBS nodes, work packages, cards, runs and approvals; the people and agents doing the work
are principals assigned to those units. The walk's Marketing and Sales roles are presets that change
the avatar's title, default floor and HUD emphasis — never a permission (GEMBA §3). A tenant that
wants campaign accountability can use the existing seat-addressed RACI over the programme, project
or work package; no new subject kind is required.

**A lead is a typed card with linked contact/company cards.** The card carries typed fields —
company, contact, value, stage, source, next action — and links to contact and company cards. The
proposal, pricing and contract are documents attached to the card. A pipeline is a board whose
columns are the stages. The design must close the gaps this needs: today a card type is seed/import
only, custom fields are board-scoped and scalar, a card has one same-board parent or a generic
`trace_link`, and there is no contact or company entity. These are M2 design items, not existing
capabilities.

**No Marketing or Sales rooms in the walk.** Campaign, lead and pipeline work rides the existing
Portfolio & plan destinations: `/portfolio`, `/portfolio/:programme_id`, `/programme`, `/plan`,
`/validation`, `/execution`, `/boards`, `/board/:board_id`, `/card/:card_id`. D1's room placement is
withdrawn in part; D1's "campaign is an MSP programme with SAFe projects" stands. The Go-To-Market
room remains the honest not-yet-live gate for strategy; no strategy read is invented.

## Consequences

- M2's client-surface work is a reuse map of existing destinations, not a set of new rooms or
  routes; no GEMBA spec amendment for a CCO/CMO placement is proposed.
- Because a board belongs to a project, a campaign pipeline is a project board under the campaign
  programme; the design names the project type and board template it uses.
- M2 must design the lead card type, its typed fields and its links inside the existing board model,
  and decide whether a per-type field schema or board custom fields carry the typed data.
- M3 and M4 acceptance use the existing destinations; no new walk destination family is created.
- The organisation model, departments, jobs, positions and RACI are untouched by this increment.

## Evidence

- Owner answers, 2026-12-04 (this session): "Work + role presets only"; "Typed card + links";
  "Portfolio & plan only".
- `docs/design/GEMBA-WALK-SPEC.md` §3 (a role is a view preset, not a privilege), §4.1 (no
  Marketing/Sales room), §14 (do not invent strategy reads).
- `M0/autonomy-governance-coverage.md` §2 — measured card, board, custom-field, link and RACI
  primitives, and the absent CRM entities.
- Measured action census: `card_types.list` is the only card-type action; `custom_fields.*`;
  `cards.create` accepts one birth trace edge; `trace_links.*`; `board.project_id NOT NULL`.

## Alternatives

- **Departments, no line management** — add Marketing/Sales departments, jobs and positions without
  hiring. Rejected: no named benefit and it grows the org model.
- **Full line management** — departments, positions, authority/RACI, hiring and reporting. Rejected:
  the owner's concern is exactly this overcomplication.
- **New Marketing/Sales walk rooms** — rejected: build cost with no capability that the existing
  destinations do not carry.
- **Plain card and board columns** — rejected in favour of typed fields and linked contact/company
  cards.

## Links

- `D1-gemba-marketing-sales-placement.md` (amended in part by this record)
- `D4-fresh-build-posture.md`
- `D6-design-first-delivery.md`
- `../owner-vision-coverage.md`
- `../briefs/M2-target-architecture.md`, `../briefs/M3-sales-capability.md`,
  `../briefs/M4-marketing-capability.md`
