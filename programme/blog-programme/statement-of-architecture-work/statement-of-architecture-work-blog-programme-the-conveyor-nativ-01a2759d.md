---
document_id: "01a2759d-8c23-75b4-8879-07c050382ecc"
version: 1
title: "Statement of architecture work — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "statement-of-architecture-work"
published_at: "2026-12-14T17:49:07.296150+00:00"
---

# Statement of architecture work — BLOG-PROGRAMME the conveyor-native blog programme

## Assignment

The programme office assigns the implementation of `BLOG-SPEC.md` v1 (2026-12-06) to project
`BLOG-PROGRAMME` (`01a24d28-ff17-713e-9270-5e00b83ee86a`), a project of type `architecture` inside
the `conveyor buildout` programme (`01a1d039-0d24-7d16-ae52-4841e96ccfac`). The assignment is
carried by inception unit #1711 under rollup #1709, with phase 2 (unit #1941, rollup #1940) and phase
3 (unit #1979) extending it. The commissioning body is the programme; the delivery body is the
project and its ten B-plan work packages.

## Scope

The assignment covers BLOG-SPEC §1–§16, each section owned by exactly one plan in
`docs/plans/blog/00-INDEX.md`: B01 owns §1 and §15; B02 §14's duplicate-subject rule and §15 step 1;
B03 §4 and §5; B04 the evidence data model; B05 §2 and §3; B06 §13 and §14; B07 §8; B08 the engine
enablers; B09 §6, §7, §9, §10, §11 and §12; B10 §16. Phase 2 closes the production seam (render,
figures, typed ingestion, two defects, end-to-end run); phase 3 lifts the v1 ceilings with fan-out,
convergence and the five typed evidence tables. Excluded: the homepage registers themselves, which
remain authoritative in `nonagenticai/nonagentic_homepage`.

## Responsibilities

- The owner carries the programme decision and the spec; no session signs an approval row on the
  owner's behalf.
- The architect produces the analysis, design and typed artefacts; the Board approves the contract
  under separation of duties.
- The builder delivers one issue, one lane and one PR per unit; the verifier is a fresh role for
  live and end-to-end parts.
- B07's publish PR is the only writer of a homepage register; B10 owns governance, metrics and spec
  change. Reconciliation of register drift is a person or B10's governance run, recorded as a
  `project_register_item(kind='issue')` on `BLOG-PROGRAMME`.

## Acceptance criteria

The statement is accepted against the plan-set gate `python3 -I scripts/ci/check-blog-plans.py
--plan B0N` for each plan, the diff gate `bash scripts/ci/gate-affected.sh` for action changes, and
the Gherkin scenarios B01.1–B04.7 plus the R-plan scenarios. A completed plan must show its stories,
its `@verify` ids and a per-scenario DoD; a plan without them is not acceptable work.

## Contract

The live record has no architecture-contract row for this project: `architecture.json` holds 269
contract rows and none names `BLOG-PROGRAMME`. The statement therefore exists as the project row
plus the plan set and is **prepared, not signed**; the record's `draft` status and the empty
contract collection are the evidence. The determination is that the SoAW must be registered as a
contract and approved by a distinct approver before the project can be treated as baselined.
