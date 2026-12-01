# Architecture Design — T9 TOGAF ADM capability (retrospective, 2026-11-28)

## Context and boundary

The Preliminary phase record (the principles catalogue, the tailored ADM profile and the artefact standard), the typed artefact repository for phases A–D at plateaus psa and hld, the phase contract lifecycle (a live Statement of Architecture Work in phase a and a live delivery contract in phase f, with the superseded predecessor retained), the compliance review and waiver path, the scope baseline, and the published output set named by meta.expected_outputs. Out of scope: re-running the runtime acceptance of the `/design/adm` surface, superseding any of the three recorded compliance reviews, and re-closing the project.

## Aggregates, tables and actions

The Data Entity/Data Component Catalog names the stores: artefact, baseline, compliance review, contract, gate, output, project, tranche. The actions and read projections are the ones the Requirements Catalog scores (R1 The Preliminary phase produces principles, a tailored ADM profile and the artefact standard, R2 The four Phase A artefacts are approved, R3 Phase A closes on a live contract, R4 Phases B, C and D each carry their mandatory artefact, R5 A compliance review records exactly one level, R6 A waiver names its owner and review date), and every write is an action rather than a bespoke route.

## Decisions

- D1 One typed artefact standard and repository
- D2 An executable refusal at the gate
- D3 Contracts carry a live or superseded state and an approval
- D4 One level per review
- D5 Every waiver names an owner and a review date
- D6 Exactly one change or kata
- D7 One stated precedence for status
- D8 Dated assessments with named dimensions

## Acceptance

An architecture project passes Preliminary and A–F with each phase's mandatory artefacts approved and its contract live; a phase missing a mandatory artefact is refused; a delivery project without a live contract is refused at design; a compliance review records one level and a waiver names its owner and review date; an H review produces exactly one change or kata. The instrument is `acceptance/programme/T9.toml`; the expected state is `closed`.

## Architecture artefacts

Stakeholder Map — T9 TOGAF ADM capability (Phase A); Driver/Goal/Objective Catalog — T9 TOGAF ADM capability (Phase A); Requirements Catalog — T9 TOGAF ADM capability (Phase A); Solution Concept Diagram — T9 TOGAF ADM capability (Phase A); Business Capability Map — T9 TOGAF ADM capability (Phase B); Data Entity/Data Component Catalog — T9 TOGAF ADM capability (Phase C); Technology Standards Catalog — T9 TOGAF ADM capability (Phase D)
