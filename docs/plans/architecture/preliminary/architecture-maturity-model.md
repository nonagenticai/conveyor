---
document: architecture/preliminary/architecture-maturity-model
version: 1
status: adopted
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, P0
rationale: the Preliminary-phase 9-dimension architecture maturity model — the dimensions, the 0–5 scale, the recorded baseline and the Stage 1 / Stage 2 milestones the Board holds the capability to — adopted by the owner on 2026-12-19 (Table B #2) and deconflicted with AS-06.
---

# Architecture maturity model — nine dimensions, 0–5 scale, baseline and milestones

**Adopted under the Preliminary phase by the owner on 2026-12-19** (decision `Table B #2`,
`DECISION-REGISTER.md` §2b on the #3100 package; decision date and adoption date 2026-12-19). This
page authors the nine-dimension maturity model; the `architecture_maturity` rows are its dated
record (`migrations/0054_architecture.sql:309-335`). No score or target is invented below: the
baseline is the recorded receipt and the milestones are the owner deck's adopted definitions.

## 1. The nine dimensions

The dimension keys are the schema and domain vocabulary
(`crates/domain/src/architecture.rs` `MATURITY_DIMENSIONS`, `migrations/0054_architecture.sql:314-318`;
`SPEC_V2.md` §8.1):

| key | Dimension (TOGAF) | What the dimension reads |
|---|---|---|
| `architecture_process` | Architecture process | The architecture process is documented, communicated and followed; roles and responsibilities have a RACI. |
| `architecture_development` | Architecture development | Architecture processes, documents, standards, baseline and target states exist and link to targets. |
| `business_linkage` | Business linkage | The connection between architecture and business strategy and drivers is explicit. |
| `senior_management` | Senior-management involvement | Management understands and is involved in the architecture work. |
| `operating_unit_participation` | Operating-unit participation | Responsibilities are assigned and the process is accepted beyond the technology function. |
| `architecture_communication` | Architecture communication | Architecture artefacts are updated and shared periodically. |
| `it_security` | IT security | Security roles and responsibilities are clear and the process is part of architecture. |
| `architecture_governance` | Architecture governance | Governance covers standards and patterns (the Board, compliance and waivers). |
| `investment_strategy` | IT investment and acquisition strategy | Investment and acquisition decisions adhere to patterns and standards. |

The schema CHECK on `architecture_maturity.dimension` (`migrations/0054_architecture.sql:314-318`)
and the domain constant `MATURITY_DIMENSIONS` (`crates/domain/src/architecture.rs`) carry these nine
keys; a row for any other key is refused.

## 2. The 0–5 scale

| Score | Label | Meaning |
|---:|---|---|
| 0 | None | The practice does not exist. |
| 1 | Initial | Ad hoc, informal, individual initiative. |
| 2 | Under development | Basic process documented; limited or implicit connection. |
| 3 | Defined | Process implemented, communicated and generally followed. |
| 4 | Managed | The practice is measured and managed. |
| 5 | Measured | The practice is measured and improved from evidence. |

The scale is the schema CHECK `score BETWEEN 0 AND 5` on `architecture_maturity`
(`migrations/0054_architecture.sql:319`) and the TOGAF scale named in `SPEC_V2.md` §8.1 ("none,
initial, under development, defined, managed, measured") and the owner deck 1 slide 20.

## 3. Baseline (measured, recorded)

The recorded baseline is the one dated assessment in the live receipt
`docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` (`maturity_list`, stage
`under development (baseline 2026-11-19)`, assessed 2026-11-19). It is the baseline the Board
adopts; no score is re-typed from memory.

| key | Dimension | Baseline (2026-11-19) |
|---|---|---:|
| `architecture_process` | Architecture process | 3 |
| `it_security` | IT security | 3 |
| `senior_management` | Senior-management involvement | 3 |
| `architecture_development` | Architecture development | 2 |
| `business_linkage` | Business linkage | 2 |
| `architecture_communication` | Architecture communication | 2 |
| `architecture_governance` | Architecture governance | 2 |
| `investment_strategy` | IT investment and acquisition strategy | 2 |
| `operating_unit_participation` | Operating-unit participation | 1 |

**Recorded defect (ART.16).** The 2026-12-10 receipt carries two `assessment_id`s with identical
dimension rows (`01a1f2ca-fdf6-7698-b685-e1e94dd454be` and
`01a1f2c2-3e8c-730f-906d-cd2baf65722a`), recorded as ART.16 in `docs/evidence/t9-live/README.md`.
The baseline above is that single measured state. The removal path is present in the code
(#3154): `architecture.assessments_remove` (destructive, approval-gated) with
`remove_duplicate_assessment_tx` removes a group only when another group in the tenant has the
same stage and all nine identical scores, refusing a group with no identical twin; the local
behavioural test is
`crates/api/tests/architecture_capability.rs::a_duplicate_maturity_group_is_removed_against_its_identical_twin`.
**Removed live, read-back 2026-12-29.** The duplicate group `01a1f2ca-fdf6-7698-b685-e1e94dd454be`
was removed through `architecture.assessments_remove` under approval
`01a2c1cc-f73b-7d38-b9e5-a58c51cb812c` (decision `rule` under delegation
`01a2757d-d272-74c5-ba5e-0c063c799f5b`), retaining `01a1f2c2-3e8c-730f-906d-cd2baf65722a`; the
live read-back shows nine `architecture_maturity` rows in one group (assessment
`01a1f2c2-3e8c-730f-906d-cd2baf65722a`, stage `under development (baseline 2026-11-19)`,
`owner_role` `architect`). Evidence:
`docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/3154/`.

## 4. Milestones — Baseline, Stage 1, Stage 2

The owner deck (slide 20) gives the development stages as an illustrative plan: **Architecture
process 2 → 3 → 4; the other eight dimensions 1 → 2 → 3** (Baseline → Stage 1 → Stage 2). The
milestone *definitions* below are the deck's adopted descriptions (slide 22 baseline, slide 23
Stage 1). The Board records the dated target score per dimension with `architecture.maturity_plan`;
a target is a recorded Board decision, never asserted here.

| Dimension | Baseline description (slide 22) | Stage 1 milestone (slide 23) |
|---|---|---|
| Architecture process | 2 — Basic process documented using internal control standards, with a RACI of roles and responsibilities. | 3 — Process implemented, communicated to business and IT, and generally followed. |
| Architecture development | 1 — Architecture processes, documents and standards established informally and ad hoc. | 2 — IT vision, principles, business–IT alignment, baseline and target states documented; standards exist but do not always link to targets; technical reference model and patterns defined. |
| Business linkage | 1 — Minimal or implicit connection to business strategy and drivers. | 2 — Explicit connection to business strategy. |
| Senior-management involvement | 1 — Limited management awareness of, or involvement in, the architecture process. | 2 — Management understands the architecture work. |
| Operating-unit participation | 1 — Limited acceptance of the architecture process within technology and change functions. | 2 — Responsibilities assigned. |
| Architecture communication | 1 — Documents stored in a shared repository, with little attention to the process or its improvement. | 2 — Architecture artefacts updated and shared periodically. |
| IT security | 1 — Security involvement depends on individual initiative and ad hoc requests. | 2 — Clear security roles and responsibilities. |
| Architecture governance | 1 — No explicit governance of architecture standards. | 2 — Governance covers selected standards and patterns. |
| IT investment and acquisition strategy | 1 — Limited strategy and portfolio involvement in architecture, with little use of standards. | 2 — Limited investment and acquisition strategy, with some adherence to patterns and standards. |

**Stage 2** is the next development stage in the deck's plan: the capability is *defined and
managed* against the Stage 1 milestone (score 4 for Architecture process, 3 for the other eight
dimensions in the deck's illustrative table, slide 20).

The measured baseline is ahead of the deck's illustrative baseline on eight of the nine
dimensions (three at 3, five at 2) and equal on `operating_unit_participation` (1 = 1), so the
milestone schedule is read against the measured baseline row-by-row, not against the illustrative
numbers. **Recorded live, read-back 2026-12-29.** The dated plan was recorded through
`architecture.maturity_plan` on the ARCH-PRELIM project
(`01a29281-ea0a-765f-8ef6-2b5f0d015b7e`) against the retained baseline group
(`01a1f2c2-3e8c-730f-906d-cd2baf65722a`): four milestone `wbs_node` rows
(`01a2c1cd-5fb1-79f6-8e1d-254358b42f0e`, `01a2c1cd-5fcc-7ffe-926d-357548aef7ad`,
`01a2c1cd-5fe7-7880-8172-631a6b7ce4d1`, `01a2c1cd-6001-7097-9c36-1768b4e61e17`), kind
`milestone`, status `open`, each with `meta.assessment_id`
`01a1f2c2-3e8c-730f-906d-cd2baf65722a`. The recorded milestone strings express targets above the
measured baseline and mark the Stage 1 / Stage 2 reviews "Board decision pending": the dated
target scores remain a Board decision.

## 5. Deconfliction with AS-06

AS-06 is an **assessment element of the prior Motivation analysis** (`01-prior/02 §3.3`):
"Architecture capability baseline — maturity and skills · Nine maturity dimensions 0–5; seven skill
categories; P0 baseline documents proposed · T9 §2 L47–50; SPEC §8.1; 0054 maturity/skills tables ·
CLAIMED (rows/actions BUILT)"; `TRACEABILITY.md` GAP-09 records it as an orphan with no influence
edge.

Deconflicted position:

- **AS-06 stays the assessment element in the Motivation model.** It is not deleted, re-keyed or
  duplicated by this model; GAP-09 (no influence edge) stays a TRACEABILITY gap and is not invented
  here.
- **This page is the method + baseline record; the dated `architecture_maturity` row is the
  evidence.** AS-06's status is corrected from "P0 baseline documents proposed" to: instrument
  BUILT (`architecture.maturity_assess|maturity_plan|maturity_list`, `migrations/0054_architecture.sql:309-335`)
  and a **recorded baseline** (2026-11-19, `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json`),
  superseding the P0 `maturity-assessment` (MA-1) proposal.
- **No second score set is created.** The architecture capability has exactly one maturity
  assessment family: `architecture_maturity` (this model), distinct from the per-capability
  `maturity:{as_is,to_be}` (`03` §3.3) and from `metrics.maturity` (C0–C5 process evidence) and
  the data-maturity roadmap (`docs/plans/architecture/data-maturity-roadmap.md`).

## 6. Instrument and evidence

| Aspect | Where |
|---|---|
| Schema (9 dimensions, score 0–5, `assessed_at`, `stage`, `evidence`, `owner_role` default `architect`) | `migrations/0054_architecture.sql:309-335`; `migrations/0287_skill_assessment_links.sql` |
| Domain vocabulary | `crates/domain/src/architecture.rs` `MATURITY_DIMENSIONS` |
| Actions | `architecture.maturity_assess`, `architecture.maturity_plan`, `architecture.maturity_list`, `architecture.assessments_remove` (destructive, approval-gated) |
| Runtime owner | `architect` (seeded role in `seed/organisation.json`; holds the maturity/skills grants and the destructive, approval-gated `architecture.assessments_remove` grant; `owner_role` defaults to `architect`; never a person or an approval) |
| Test proving a dimension is required and driving `maturity_plan` | `crates/api/tests/architecture_capability.rs::a_maturity_assessment_needs_every_dimension` (201, node ids, `wbs_node` milestone rows with `meta.assessment_id`, unknown assessment refused with no node) |
| Duplicate removal behavioural test | `crates/api/tests/architecture_capability.rs::a_duplicate_maturity_group_is_removed_against_its_identical_twin` (twin groups → one retained baseline; non-duplicate refused 409 `architecture_assessment_not_duplicate`) |
| Recorded dated target plan (executed-live 2026-12-29) | `docs/evidence/architecture-preliminary/maturity-target-plan-prepared.md` (`status: executed-live`, live read-back 2026-12-29: recorded through `architecture.maturity_plan` on ARCH-PRELIM `01a29281-ea0a-765f-8ef6-2b5f0d015b7e` against the retained baseline `01a1f2c2-3e8c-730f-906d-cd2baf65722a`, four milestone `wbs_node` ids `01a2c1cd-5fb1-79f6-8e1d-254358b42f0e`, `01a2c1cd-5fcc-7ffe-926d-357548aef7ad`, `01a2c1cd-5fe7-7880-8172-631a6b7ce4d1`, `01a2c1cd-6001-7097-9c36-1768b4e61e17`; the dated target scores remain a Board decision) |
| Recorded baseline receipt | `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` (`maturity_list`) |
| Duplicate assessment defect | `docs/evidence/t9-live/README.md` (ART.16) |

**Live state (read-back 2026-12-29).** The duplicate assessment group (ART.16) was removed on
the live record on 2026-12-29 through `architecture.assessments_remove` under approval
`01a2c1cc-f73b-7d38-b9e5-a58c51cb812c`: `01a1f2ca-fdf6-7698-b685-e1e94dd454be` removed, the
retained baseline `01a1f2c2-3e8c-730f-906d-cd2baf65722a` kept; the read-back shows nine
`architecture_maturity` rows in one group. The dated target plan was recorded on 2026-12-29
through `architecture.maturity_plan` on ARCH-PRELIM (`01a29281-ea0a-765f-8ef6-2b5f0d015b7e`)
against the retained baseline, returning four milestone `wbs_node` ids
(`01a2c1cd-5fb1-79f6-8e1d-254358b42f0e`, `01a2c1cd-5fcc-7ffe-926d-357548aef7ad`,
`01a2c1cd-5fe7-7880-8172-631a6b7ce4d1`, `01a2c1cd-6001-7097-9c36-1768b4e61e17`); the record is
`docs/evidence/architecture-preliminary/maturity-target-plan-prepared.md` (`status:
executed-live`). The issue's live Then — "a dated target plan is recorded" — is satisfied by that
recording. **Open gap:** the dated target scores remain a Board decision (the recorded Stage 1 /
Stage 2 milestone strings carry "Board decision pending"); this model asserts no target score.
