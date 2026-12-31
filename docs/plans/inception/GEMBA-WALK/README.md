# GEMBA-WALK — inception record

The durable MSP/TOGAF/SAFe set for the Gemba Walk, the game client: a **permanent second UI** beside
the Leptos operator app, for a different audience and with the same core feature set (ADR 0025). It
is modelled on the T19 precedent (`docs/plans/T19/`) and the standard in
`docs/plans/inception/README.md`.

## Status

Drafted 2026-11-26 under the owner's direction; amended 2026-11-27 by CR-WALK-001 and ADR 0024
(the game host and its own public client), 2026-12-01 by CR-WALK-002, ADR 0025 and ADR 0026
(two permanent clients; the nine-floor building; the 3D renderer re-decision) and 2026-12-02 by
CR-WALK-003 and ADR 0027 (the Bevy-only game UI; scope, effort, the agent shard schedule and the P8 sequence; Leptos is the normal web UI) and 2026-12-02 by CR-WALK-004 (the F-UI0 transfer rows re-baselined; 12.0 MB bytes and the split load row, the six runtime rows unchanged). ADR 0021
and ADR 0024 are **Accepted** as delegated rule decisions (the build's approver under the published
delegation, 2026-11-22, expiry 2027-02-18); ADR 0025 is **Accepted** on the owner's 2026-12-01
direction; ADR 0026 and ADR 0027 are **Proposed** pending the nine-floor spike. `apps/web` and the
walk are permanent peers; there is no primacy decision. The documents are drafts until the
Architecture Board reviews them (target 2026-12-03, after the P0 spike) and this unit publishes
them on the project. The live publication ids are recorded on issue #792.

## Reading order

1. `00-project-brief.md` — outcome, boundary, reuse, acceptance.
2. `01-inception-analysis.md` — the measured current state and the build-vs-reuse decision.
3. `02-architecture-design.md` — the PSA and HLD set (A1–A6, B1–B2, C1–C3, D1, F1).
4. `03-artifact-register.md` — the typed TOGAF rows and the contract kinds.
5. `04-msp-profile.md` — business case, benefit, risks, stakeholders, tranche, transition.
6. `05-safe-epic.md` — epic, features, enablers, WSJF, PI objectives.
7. `06-statement-of-architecture-work.md` — the Phase-A contract.
8. `07-governance-and-evidence.md` — WBS, baseline, registers, change control, evidence, closure.
9. `08-change-request-001-host-and-identity.md` — CR-WALK-001: the host and identity change, its
   options, impact, decision and rollback.
10. `10-change-request-002-nine-floor-building.md` — CR-WALK-002: the nine-floor building, the two
    permanent UIs, role assumption, the andon cord and the 3D renderer re-decision.
11. `12-change-request-003-bevy-game-ui.md` — CR-WALK-003: the Bevy-only game UI, the effort
    (75–121 person-weeks; a 10–14 day agent shard schedule), the P8 sequence and the Leptos normal web UI.
12. `13-change-request-004-fui0-transfer-ceilings.md` — CR-WALK-004: the F-UI0 transfer rows
13. `14-change-request-005-look3-transfer-ceiling.md` — CR-WALK-005: the LOOK-3 transfer ceiling (accepted, owner 2026-12-04)
    re-baselined (12.0 MB bytes; the load row split into app first interactive and game ready after
    the lazy fetch) on the measured proof that the superseded pair was arithmetically inconsistent.

Then the plan (`docs/plans/GEMBA-WALK.md`) for stages and the issue split, and
`docs/design/GEMBA-WALK-SPEC.md` for the client architecture.

## Category map

| File | `seed/output-standard.json` category(ies) |
|---|---|
| `00-project-brief.md` | `project-brief` |
| `01-inception-analysis.md` | `inception-analysis` |
| `02-architecture-design.md` | `architecture-design`; carries the A–D artefact content |
| `03-artifact-register.md` | `artifact-standard`, `architecture-artifact`; the 10 mandatory types |
| `04-msp-profile.md` | `business-case`, `benefit-profile`, `benefits-map`, `stakeholder-profiles` |
| `05-safe-epic.md` | `safe-portfolio`, `safe-art`, `safe-cadence` (epic-level) |
| `06-statement-of-architecture-work.md` | `statement-of-architecture-work` |
| `07-governance-and-evidence.md` | `project-wbs`, `project-baseline`, `project-registers`, `change-control`, `evidence`, `closure-review` |
| `08-change-request-001-host-and-identity.md` | `change-control` (the MSP change request) |
| `10-change-request-002-nine-floor-building.md` | `change-control` (the MSP change request) |
| `12-change-request-003-bevy-game-ui.md` | `change-control` (the MSP change request) |
| `13-change-request-004-fui0-transfer-ceilings.md` | `change-control` (the MSP change request) |

`candidate-solutions`, `gap-analysis` and the migration plan are sections of the phase-E/F views
inside `02-architecture-design.md`; they are not separate outputs. `statement-of-intent` and
`request-for-architecture-work` are Phase-G/H outputs, named in the register and authored at
completion.

## Rules

- A project output is not a benefit. B-WALK-1's baseline is `unmeasured` until the same scripted
  tasks are timed in `apps/web`; never zero, no token-spend KPI.
- A capability the server does not expose is an honest gate; no new table, action, event or port.
- No session writes a human approval, owner or SRO signature. The Board act is a rule decision
  under the published delegation, with a distinct approver identity.
- The mock is the committed design-pack page `docs/design/game.html` (the nine-floor page, replaced
  2026-12-01); it is a design reference, never the client and never a source of programme state.
  The spec and ADRs are normative.

## Links

- Direction: `docs/decisions/0021-gemba-walk-client.md`; `docs/decisions/0024-gemba-walk-host-and-identity.md`;
  `docs/decisions/0025-two-client-uis.md`; `docs/decisions/0026-nine-floor-renderer.md`;
  `docs/decisions/0027-bevy-game-ui.md`
- Spec: `docs/design/GEMBA-WALK-SPEC.md`
- Plan: `docs/plans/GEMBA-WALK.md`
- [Bevy Studio session handoff](bevy-studio-handoff.md)
- [Bevy gaps against the design reference](bevy-game-reference-gaps.md)
- Standard: `docs/plans/P0-programme-definition.md` §4–§6; `.claude/skills/{business-analyst,programme-architect,benefits-manager,quality-manager}`
