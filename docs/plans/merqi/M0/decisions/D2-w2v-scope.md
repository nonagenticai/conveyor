---
document: merqi/M0-decisions/D2-w2v-scope
version: 1
status: draft
project: M0
category: decision
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# D2 — w2v scope: tools, projects and converted procedures

Status: decided 2026-12-04; superseded in part by D8 (M5 is delivered as M5A, M5B and M5C; the tool
and procedure decisions below stand).

## Context

`05-W2V-ABSORPTION.md` disposes of the w2v stack: the media executor group, `analyse.*`,
`decks.render` and `produce.script` are absorbed; the orchestrator's role becomes **procedures and
project types, not a second scheduler**; the Studio SPA is out. The blueprint manifest and sixteen
blueprints are measured on main; `produce.still`, `produce.render` and `produce.qc` are absent
(`M0/reuse-and-dependency-map.md` §2). The reuse map recorded an open boundary question: is "w2v
fully in scope" the production-layer toolset, or something broader? The owner answered on
2026-12-04.

## Decision

**Decided by the owner, 2026-12-04.** Every w2v analysis or content-creation job is a **conveyor
project or work package** that can be part of a marketing/sales programme. The campaign/programme
model carries the work; there is no separate w2v project model, run store or client.

**Only the tools need to be available.** `produce.still`, `produce.render` and `produce.qc` join the
existing `produce.*`, `media.*`, `analyse.*`, `decks.*`, `youtube.*` and `webscraper.*` actions as
registered conveyor tools.

**The `w2v_orchestrator` procedures are converted/translated into conveyor procedures, knowledge and
other artefacts the fabric already has — all in the database, not hardcoded anywhere.** No
orchestrator service, scheduler or Studio SPA is a target. A stage/step definition, project type,
deliverable template or blueprint binding that lives in application code instead of a procedure or
knowledge row is a defect.

M1 inventories the orchestrator's procedure set (stage and step definitions, project types,
deliverable templates, blueprint bindings) as the migration source. M2 designs the storage and the
action wiring. M5 delivers the tools and the conversion. M3/M4 consume them from campaign
programmes.

## Consequences

- M5's scope is no longer only three actions: it is the three actions **plus** the
  procedure/knowledge conversion. Its acceptance M5.2 ("a blueprint runs end to end as a procedure")
  now has a named source in the orchestrator's converted procedures.
- M2 designs procedure and knowledge rows, not a workflow engine; the existing procedures and
  blueprints are reused rather than duplicated.
- M1's inventory measures the procedure set, not just the service code; an unreadable source blocks
  the unit and is recorded, never guessed.
- Nothing is hardcoded: a procedure or template maintained in a repository file is out of contract.

## Evidence

- Owner clarification, 2026-12-04 (this session): "every w2v analysis or content creation is a
  project or a work package which can be part of a marketing/sales program; only the tools need to be
  available and the procedures from w2v_orchestrator need to be converted/translated into the
  necessary procedures and knowledge and other artifacts that the conveyor fabric already has (all
  in the database, not hardcoded anywhere)."
- `docs/plans/05-W2V-ABSORPTION.md` line 49: the orchestrator's role "becomes procedures and project
  types, not a second scheduler".
- `M0/reuse-and-dependency-map.md` §2 (dispositions and the open boundary question).
- Measured: `crates/produce/src/manifest.rs`, `crates/produce/blueprints/` exist;
  `produce.still`/`produce.render`/`produce.qc` do not.

## Alternatives

- **Absorb the whole Studio stack as a service** — orchestrator, run viewer and admin as conveyor
  services. Rejected: the owner's direction converts the procedures and keeps only the tools; a
  second scheduler is explicitly out.
- **Missing actions only** — deliver `produce.still/render/qc` and leave every other w2v surface
  untouched. Rejected: the orchestrator's procedures and knowledge are in scope as conveyor data.
- **Defer to M1** — rejected: the owner gave the boundary now; M1 verifies the inventory inside it.

## Links

- `docs/plans/merqi/M0/briefs/M1-as-is-analysis.md` (the procedure inventory)
- `docs/plans/merqi/M0/briefs/M2-target-architecture.md` (storage and wiring)
- `docs/plans/merqi/M0/briefs/M5A-content-creation.md` (delivery; the former single M5 brief is
  removed and superseded by D8)
- `docs/plans/05-W2V-ABSORPTION.md`
- `docs/plans/merqi/M0/decisions/DECISION-REGISTER.md`
