---
document_id: "01a2757c-913d-722a-a202-5d1162727d11"
version: 1
title: "Evidence — S21 S21"
project: "S21"
unit: "S21"
category: "evidence"
published_at: "2026-12-14T17:02:56.572745+00:00"
---

# Evidence — S21 Message Construction (retrospective, 2026-11-28)

## Claim

S21 delivers the compiled prompt as product rows: recipe authoring with draft and active versions; a selector over kinds, limits and the knowledge query; one compiler that renders every source in trust order, measures budgets and hashes the text without storing it; an `internal_agent` executor that dispatches on the release anatomy under a closed tool grant; an L1 laya gate that makes and verifies its own call; an L3 human gate that applies a draft and a resume worker that never calls the model; memory that carries prior steps and the handoff note; and a release that compiles its knowledge layers or refuses.

## Evidence

`acceptance/programme/S21.toml` is the manifest of record. The plan's build records name the measured suites — `prompt_compile` 7/7, store `prompt_catalogue` 5, `prompt_recipes` 7/7, domain `prompt_memory` 8, `prompt_knowledge` 4/4, store `memory` 4, `executor_runtime` 5/5, `internal_agent_runtime` 16 with two ignored live proofs, `draft_apply` 7, `card_binding`, `run_memory`, `card_handoff`, `decision_ladder` 7, `organisation` — with reversal proofs fired and reverted for each. The migrations are 0030, 0031, 0032, 0062, 0071 and 0074; the receipts are `docs/evidence/S21-PLAN.md`, `S21-WORKPACKAGE.md`, `S21-EXECUTOR.md`, `S21-APPLY.md`, `S21-RUN.md`, `S21-MEMORY.md`, `S21-REQUEST.md`, `S21-HANDOFF.md`, `S21-LAYA.md`, `S21-EXECUTION.md` and `T0-RELEASE-LAYERS.md`.

## Verification

The manifest is read at the pinned snapshot through the programme record, and this Phase-G review reads the same receipt. The plan's rbuild lines are the historical gate: since the 2026-11-20 owner direction retired local compilation, the compile and lint verdict comes from the repository's GitHub-hosted preflight and the PR's CI, with `cargo-guard.py` on m4 only for interactive work. Every libtest filter is listed by exact name first, because a filter that selects zero tests exits zero and would read as a pass, and a piped command's exit status is the pipeline's, so the gate log is captured to a file.

## Links
The source of truth is `docs/plans/slices/S21-message-construction.md`; the acceptance is `acceptance/programme/S21.toml`; the artefact set is indexed by the architecture-artifact document in this pack; the decisions are ADR 0009 (prompt selection and recipe authoring), ADR 0015, ADR 0018, ADR 0019 and ADR 0020. The open packages the pack answers are named in the Phase-G review's findings, including the PMP and TOGAF keys and the project-scoped output and WBS rows.

## Gap
The project stays active and this pack does not close it. The live wire proof against the real inference-router and laya bridge is blocked on the estate's licensed caller, and the receipt records it blocked rather than passing a stub. `project_in_unauthorised_tranche:S21` needs the sponsoring group's or programme owner's tranche-9 decision, which no content pack can supply. The budget mechanism stays the #526 lane's, and no green product gate or deployed receipt is claimed here.
