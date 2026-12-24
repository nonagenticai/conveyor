---
document_id: "01a275b4-70af-77cd-984b-c260939d97f1"
version: 1
title: "Project Brief — M2 the merqi consolidation increment's target architecture"
project: "M2"
unit: "M2"
category: "project-brief"
published_at: "2026-12-14T18:02:49.656336+00:00"
---

# Project Brief — M2 the merqi consolidation increment's target architecture

Project M2 (`01a260f9-567f-7bf9-a803-d62df315f434`), key `M2`, live status `paused`, ADM phase
A, tranche 14, track `merqi`. Plan: `docs/plans/merqi/M0/briefs/M2-target-architecture.md`;
project type `development`; measured status `proposed`. The live meta records the project's gate
as `01a26f94-5baa-7be6-ab6b-2109f09b7fc0`.
## Outcome

One live architecture contract and typed artefacts exist for the whole merqi capability: every
marketing and sales flow; the lead/contact/company card model and pipeline board; M5A–M5C;
the converted w2v procedures; the client-surface reuse map; action families, data model,
procedures, licence gates and budget; and any autonomy-governance gap. The design is validated
and approved (D6).

## Boundary

- **In:** TOGAF ADM A–F artefacts (PSA/HLD/SD sets) through the modeller skills; the
  `architecture_contract`; the full capability design (flows, destinations, action families,
  aggregates/tables, procedures, tools, schemas, licence gates, budget); the client-surface
  reuse map; the input-only confirmation; the validation evidence.
- **Out:** implementation, migrations, UI code, new walk rooms/new org units (D5), any Twenty or
  growth runtime (D4), and any implementation decision — the owner decides after validation (D6).
- **Fixed owner directions:** D2 w2v tools plus database-resident procedures/knowledge; D4 the
  four repositories are read-only, Twenty/growth default to no; D5 Marketing/Sales are work plus
  role presets, leads are typed cards linked to contact/company cards; D6 M1, then one design,
  then fresh-agent validation and the owner's decision; D7/D10 video/render in v1 via
  `media.generate_video`, `produce.render` deferred to M5V (CR-M5T-004); D8 M5A–M5C; D9 budget.

## Reuse sources

The reuse sources table records five sources and the question the analysis answers for each: the M1 inventory and disposition register, the conveyor primitives, the existing action families, the GEMBA walk spec sections, and the T9 architecture capability plan with the M0 decisions D4–D10 and the coverage note.


| Source | Question the analysis answers |
|---|---|
| M1 inventory and disposition register | what the design must carry, what is dropped |
| Conveyor primitives (typed cards, custom fields, trace links, boards, programmes, WBS, approvals, documents) | which aggregates are genuinely new and which gaps must close |
| `analyse.*`, `media.*`, `produce.*`, `decks.*`, `youtube.*`, `webscraper.*` | which capability rides on them unchanged |
| `docs/design/GEMBA-WALK-SPEC.md` §3, §4.1, §13 | existing destinations and role presets; the completeness gate |
| `docs/plans/T9-architecture-capability.md`; M0 decisions D4–D10 and the coverage note | the artefact standard, Phase-G compliance and the fixed posture |

## Inception units

`analysis` (current-state rationale) and `architecture` (contract and artefacts); without both published there is an inception gap and no build unit is claimed. Both units are named as the project's inception; no other inception unit is recorded in this brief.

## Dependencies

The dependency table records four relations for M2: blocked-by M0, blocked-by M1, blocks M3, M4, M5A, M5B and M5C, and related to M6.


| Relation | Issue | Why |
|---|---|---|
| blocked-by | M0 | the definition set (`meta.depends_on: needs M0`) |
| blocked-by | M1 | the measured current state and signed drops |
| blocks | M3, M4, M5A, M5B, M5C | no delivery starts without the live contract and owner decision |
| related | M6 | only if M1 confirms a gap the design cannot close |

No delivery starts for M3, M4, M5A, M5B or M5C without the live contract and the owner decision, and M6 is related only if M1 confirms a gap that the design cannot close.

## Acceptance

- `@verify=M2.1` contract live and fits the blueprint; `@verify=M2.2` artefacts typed and valid;
  `@verify=M2.3` every screen reuses an existing destination; `@verify=M2.4` input-only posture
  confirmed; `@verify=M2.5` a fresh agent validates before implementation.
- Verify: the five `docs/plans/merqi/M2/*.md` checks plus
  `python3 -I scripts/ci/check-modelling-skills.py --plan docs/plans/merqi/M2-target-architecture.md --require-model`;
  an empty file fails. Evidence: contract live, four artefacts approved v2, three draft, `paused`.

## Capabilities

Architecture (TOGAF), modelling (ArchiMate/UML/BPMN), programme architecture. The brief records these three capabilities — Architecture (TOGAF), modelling (ArchiMate/UML/BPMN) and programme architecture — as the capability set for M2.

## Plan

`docs/plans/merqi/M0/blueprint-delta.md`; the project registers when its first unit is opened.
Session starter: `docs/plans/merqi/M0/session-playbook.md` §M2. The live row records creation
2026-12-10, `card_count` 2, `board_count` 1 and sixteen expected outputs from brief through
contract, compliance, WBS, baseline, registers, change control, stories and both definitions.
