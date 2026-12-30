---
document: architecture/preliminary/rcda-practice
version: 1
status: adopted
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, P0
rationale: the RCDA (Risk and Cost Driven Architecture) solution-architecture decision cycle and the architecture-runway practice adopted under C-02/C-19 by the owner on 2026-12-19 (P-BA-07), with the owning unit and procedure map named.
---

# RCDA practice — decision cycle and architecture runway

**Adopted under C-02 (Enterprise architecture design (ADM)) and C-19 (Architecture governance and
compliance) by the owner on 2026-12-19** (decision `P-BA-07`, `DECISION-REGISTER.md` §2b and §2a
on the #3100 package; decision date and adoption date 2026-12-19). This page names the
**procedure map** and the **owning unit** the decision asks for, and documents the architecture
runway practice. No new table, no new action family and no new service is introduced.

## 1. The RCDA decision cycle

RCDA — Risk and Cost Driven Architecture — drives solution-architecture decisions by prioritising
risk and cost: solution architecture "focuses on the most expensive or risky aspects of the
solution" (owner deck 2, slides 32 and 35; the RCDA cycle image on slide 35). The cycle:

1. **Architectural concerns (backlog).** Concerns are raised from delivery, incidents, reviews,
   risk and cost into one architectural-concerns backlog.
2. **Identify and prioritise architectural concerns.** Order the backlog by **risk and cost**
   first; the most expensive or riskiest aspect is worked next.
3. **Research possible solutions.** Investigate candidate solutions for the prioritised concern.
4. **Decide the best-fitting solution → architectural decision.** Record the decision with the
   concern and the evidence; the decision is taken through the architecture governance gate when
   it changes a contract, a principle or a deviation (`ARCHITECTURE-VISION.md` §8; `SPEC_V2 §8.1`).
5. **Architecture within delivery (the architecture microcycle).** The decision is delivered in
   the same delivery rhythm as user features: architectural runway improvements enter the
   **product backlog** beside user features, the **sprint backlog** carries both, the
   architecture microcycle runs on the daily/sprint cadence, and a **solution increment** carries
   the runway increments with the user features (owner deck 2 slide 35).

The cycle repeats: decisions respond to prioritised concerns throughout delivery.

## 2. Owning unit and procedure map

**Owning unit (capabilities):** `C-02 Enterprise architecture design (ADM)` owns the RCDA
decision cycle and the architecture runway as an architecture process; `C-19 Architecture
governance and compliance` owns the gate the decisions pass when they touch a contract, a
principle or a waiver. The canonical delivery unit that carries the capability is `C-U3`
(Model-backed ADM artefacts + staleness gate; the RCDA decisions are typed artefacts/governed
assets the model records). The roles are the `programme-architect` and `solution-architect`
harness skills for the practice, and the runtime `architect` / `solution_architect` positions.

The procedure map extends the architecture/programme procedure drafts in
`docs/plans/procedures/architecture-and-pm-procedures.md` (`PR-ARCH-01…PR-ARCH-08`, and the two
RCDA procedure drafts `PR-ARCH-09` and `PR-ARCH-10` now authored in that document, citable in
`docs/design/data/actions.json`):

| Procedure id | Procedure | Capability | Trigger | Gate | Output |
|---|---|---|---|---|---|
| **PR-ARCH-09** | RCDA decision cycle | C-02, C-19 | an architectural concern is raised or prioritised | Board decision when the decision changes a contract/principle; compliance review where a deviation is accepted | architectural-concerns backlog item, options analysis, architectural decision (ADR), evidence |
| **PR-ARCH-10** | Architecture runway | C-02, C-19 | a concern needs a runway improvement delivered beside user features | enabler feature accepted into the product/sprint backlog; NFR measurable | enabler `feature` row (`enabler_kind` set), `nonfunctional_requirement` row, `trace_link` to the `architecture_artifact` |

Both procedures were authored (local, checked) in
`docs/plans/procedures/architecture-and-pm-procedures.md` as `PR-ARCH-09` and `PR-ARCH-10` and
were **published in the tenant on 2026-12-26** through the governed route of
`docs/SPEC_V2.md` §5.6–§5.7 (the T16/T17 conversion/authoring route ends at a human review gate
and `procedures.publish`): PR-ARCH-09 `01a2b152-84a1-7759-917e-26ec5586cc5a` and PR-ARCH-10
`01a2b152-9999-719e-8a9a-492a60d45341` (read back with `procedures.get` on 2026-12-29: status
`published`, version 1, lock_version 2; the reopen finding "still drafts, no
procedures.publish" was stale at the live version). The live read-back is recorded in
`docs/evidence/architecture-preliminary/rcda-procedures-publication-prepared.md` (live read-back
2026-12-29). Existing mechanisms they use:
governed assets `governed_asset(kind='adr')` carry architectural decisions
(`migrations/0044_plan_spine.sql:415`; `crates/domain/src/validate.rs:121`), the Board is
`governance_body(kind='architecture_board')` (`migrations/0054_architecture.sql:75-101`), and the
requirements/principle/ADR trace chain is `trace_link` (`crates/store/src/trace_link.rs`).

## 3. Architecture runway practice

The runway practice is modelled on the existing SAFe runway surface (`SPEC_V2 §8.2`, D79;
#1595 P9):

- **The unit of runway is an enabler feature.** A `feature` row is a business feature when
  `enabler_kind` is null and an enabler when set; the enabler kinds are `exploration`,
  `architecture`, `infrastructure`, `compliance` (`migrations/0145_safe_work_items.sql:65-78`).
  An architecture runway improvement enters the product backlog as an `architecture` enabler
  feature, scheduled in its tranche beside user features — never as a separate shadow backlog.
- **The requirement is a measurable NFR.** A `nonfunctional_requirement` row carries the
  ISO/IEC 25010 `quality_attribute` (functional_suitability, performance_efficiency,
  compatibility, usability, reliability, security, maintainability, portability), a non-blank
  `target` and `measurement`, and is scoped to exactly one programme, project or enabler
  feature (`migrations/0148_safe_runway.sql:16-55`; the one-scope CHECK). Actions:
  `nonfunctional_requirements.create|get|list|update` (`crates/actions/src/governance/runway.rs`).
- **The trace is the existing trace_link.** The enabler → `architecture_artifact` trace rides
  `trace_link`, whose admitted ends include `feature` and `architecture_artifact`
  (`crates/store/src/trace_link.rs:35-46`); the enabler traces to the typed architecture
  artifact it builds.
- **Carried alongside user features.** The product backlog carries the runway enabler next to
  the user features; the sprint backlog carries both; the solution increment includes the runway
  increment. The Board sees the runway set through the existing Board and contract gates, not a
  second approval path.

## 4. Open gaps (recorded, not concealed)

- `PR-ARCH-09` and `PR-ARCH-10` were published in the tenant on 2026-12-26: PR-ARCH-09
  `01a2b152-84a1-7759-917e-26ec5586cc5a`, PR-ARCH-10
  `01a2b152-9999-719e-8a9a-492a60d45341` (read back with `procedures.get`: status `published`,
  version 1, lock_version 2; `procedure.published` events 2026-12-26). The live read-back is
  recorded in `docs/evidence/architecture-preliminary/rcda-procedures-publication-prepared.md`
  (live read-back 2026-12-29).
- BDD acceptance is authored in the procedure documents and checked by the harness
  `scripts/ci/tests/rcda_procedure_publication.sh` (RCDAP.1–RCDAP.2); the procedure `Verify:`
  lines name the existing acceptance tests `crates/actions/tests/pr-arch-09.rs` and
  `crates/actions/tests/pr-arch-10.rs` (wired in `crates/actions/tests/all.rs`, checked by
  `scripts/ci/tests/arch_procedure_acceptance.sh` PRARCH.1–3).
- The architecture-runway table (`nonfunctional_requirement`), the enabler kind (`enabler_kind`)
  and the trace end are built and their actions exist; the runway backlog was **executed live on
  2026-12-29** in tranche `01a1e9e0-ced2-7769-b12f-f6fba0997914`: enabler feature
  `RUNWAY-ART16` `01a2c1cc-239d-79d0-a109-975638e8a28b` (`enabler_kind: architecture`, active
  v1), typed artefact `01a2c1cc-38c8-7fdf-b830-013635a1cc3d` (ARCH-PRELIM
  `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, `principles_catalog`
  `01a1f2c1-1399-75fe-b9ec-33018daf4067`, phase `preliminary`, plateau `psa`, draft v1), NFR
  `NFR-ART16-UNIQUE-GROUP` `01a2c1cc-4eb6-7282-b42c-6ecea02d7fbc` (`functional_suitability`,
  proposed v1) and trace link `01a2c1cc-5619-71bf-90d3-05a59535662c`
  (feature → architecture_artifact, kind `traces`), read back from both ends; recorded in
  `docs/evidence/architecture-preliminary/rcda-runway-backlog-prepared.md` (live read-back
  2026-12-29). The artefact stays draft v1 and the NFR proposed v1 — approval is not claimed.
