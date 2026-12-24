---
document_id: "01a2758b-dc9f-74a1-b394-b8df01dd3865"
version: 1
title: "User stories — T9 TOGAF ADM capability (retrospective, 2026-11-28)"
project: "T9"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:39:28.202875+00:00"
---

# User stories — T9 TOGAF ADM capability (retrospective, 2026-11-28)

## Personas

The slice's Stakeholder Map names: Sponsoring group — tranche-4 authorisation, the T9 gate and the decision to keep the record open under this rework (engagement: decide); Architecture Board (conveyor-architecture-board) — approves the phase artefact set and each phase contract; the board is named in the T9 capability row of SPEC_V2 §12 (engagement: approve); Programme architect (conveyor-e2e) — owns the capability, the tailored ADM profile and this seven-artefact A–D set (engagement: responsible); Programme approver (conveyor-approver) — records the compliance level against the live contracts; the 2026-11-22 and 2026-11-24 reviews are recorded under this reviewer name (engagement: approve); Tranche-4 delivery teams — S05, S07, S09, T10, T14, T16 and T4 are held by the tranche exit criteria to live contracts and compliance reviews that T9 supplies (engagement: consult). The live row is `closed` at version 13; the instrument each story is proved through is `acceptance/programme/T9.toml`.

## Stories

- As the Sponsoring group, I want one typed artefact standard and repository, removing the driver: architecture was carried in free-form documents with no typed artefact record.
- As the Architecture Board (conveyor-architecture-board), I want an executable refusal at the gate, removing the driver: a phase gate expressed only as prose cannot refuse anything.
- As the Programme architect (conveyor-e2e), I want contracts carry a live or superseded state and an approval, removing the driver: a contract with no state cannot govern a phase.
- As the Programme approver (conveyor-approver), I want one level per review, removing the driver: compliance was asserted rather than recorded at one level.
- As the Tranche-4 delivery teams, I want every waiver names an owner and a review date, removing the driver: a waiver without an owner and a review date is permanent.
- As the Senior responsible owner, I want exactly one change or kata, removing the driver: a Phase H review that returns a list of changes has no stopping point.
- As the Seed and record maintainers, I want one stated precedence for status, removing the driver: project status drifted from plan status.
- As the Tenants and downstream readers, I want dated assessments with named dimensions, removing the driver: maturity and skills claims without a dated baseline cannot be compared.

## Scenarios

S1 R1 Three published pages, each under its own category — acceptance: the architecture principles 01a1f2dc-db53-7729-b0f1-686bcf81a1e4, the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a and the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa are published on 2026-11-22 under the categories architecture-principles, adm-profile and artifact-standard.
S2 R2 Stakeholder map, driver/goal/objective catalog, requirements catalog and solution concept — acceptance: 01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, 01a2027e-e784-7a23-9098-ca96a7610047, 01a2027f-1a9a-78d0-bddb-1f7d1898d3f8 and 01a2027f-4e4b-72dc-88de-d3ae876995c3 all carry status approved at phase a and plateau psa.
S3 R3 The Statement of Architecture Work is live and approved — acceptance: 01a2023e-4e59-75ad-b2ab-fd7d014511d2 is status live, re-issued 2026-11-22, under approval 01a2023f-11ac-7fe6-bf6f-101ced8f4ba2; the superseded predecessor 01a1f2c2-0e1a-787f-9011-46b424d1ec71 is retained, not deleted.
S4 R4 Capability map, data entity catalog and technology standards catalog — acceptance: 01a2027f-835a-7682-922b-a5ed89a1c39e (phase b, plateau hld, diagram), 01a2027f-b71a-753f-adec-3d7c8185de80 (phase c, hld, catalog) and 01a2027f-e9b2-7af9-9758-acc4947a9122 (phase d, hld, catalog) all carry status approved.
S5 R5 The level is one of the six allowed values — acceptance: the three reviews 01a1f357-69eb-7716-811e-ce22ea93d496, 01a20284-debf-7149-ba0d-d59c876255f7 and each record the single level compliant; the checker refuses any level outside irrelevant, consistent, compliant, conformant, fully_conformant and non_conformant.
S6 R6 The register waiver is a governed record, not a note — acceptance: the published waiver 'Architecture waiver — the register at 2026-11-19' (01a1f2e0-d72c-776e-b137-a48ad1560663) is under the waiver category, and the gate requires the accepting owner and the reassessment date.
S7 R7 The H outcome is bounded — acceptance: the clause is part of the gate recorded in the project meta; an H review returning several changes would fail the gate and no such review is recorded for T9 in the facts.
S8 R8 One baseline of kind scope — acceptance: 01a20280-71de-7b06-9086-ae0158bfd36f is the single baseline, kind scope, taken 2026-11-22T09:05:00Z against the project.
S9 R9 The twelve expected categories and the two closure categories — acceptance: meta.expected_outputs names project-brief, inception-analysis, architecture-design, architecture-principles, adm-profile, artifact-standard, architecture-artifact, statement-of-architecture-work, compliance-review, waiver, maturity-assessment and skills-assessment, and meta.closure_outputs names evidence and closure-review; the facts list twenty-four published outputs covering them, including the project brief 01a20280-9490-7278-88dc-af487c379f55 and the evidence page 01a1f35f-1032-72bf-a2ee-4ee1a9375550.
S10 R10 Issues and the stated status precedence — acceptance: the project meta names issues #81 'T9 — the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance' and #503 'programme: the seed records tranche 1 as authorised after the continue review', both CLOSED, and meta.status_source orders GitHub issue state before measured coverage and plan frontmatter.
 The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: an architecture project passes Preliminary and A–F with each phase's mandatory artefacts approved and its contract live; a phase missing a mandatory artefact is refused; a delivery project without a live contract is refused at design; a compliance review records one level and a waiver names its owner and review date; an H review produces exactly one change or kata

## Verify

`python3 scripts/verify-project.py --project T9 --snapshot <snap>/data` runs the 17 gate checks; `docs/evidence/rework/T9.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T9`; the live record is the snapshot the receipt cites.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #81 — T9 — the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance
  - #503 — programme: the seed records tranche 1 as authorised after the continue review
  - #831 — T4/T9/T10: the tranche-4 P0 residuals — six code findings and the two missing reviews
  - #1090 — architecture: seed the Phase C artefact set and refuse empty diagrams
  - #1101 — skills: ArchiMate, UML and BPMN modelling artefacts
  - … and 6 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22416-8186-77bb-9220-fde3e2e8e8ff.html`.

## Notes

- Scope: the stories of T9 — TOGAF ADM capability; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
