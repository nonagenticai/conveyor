---
document_id: "01a2758b-4a41-7414-a7d1-e2de8ac59db0"
version: 1
title: "Closure review — S07 (retrospective, 2026-11-28)"
project: "S07"
unit: ""
category: "closure-review"
published_at: "2026-12-14T17:35:08.945521+00:00"
---

# Closure review — S07 Requirements and search (retrospective, 2026-11-24)

## Outcome vs acceptance

Judged against SPEC §8 S7 and plan §7, the seven properties are: (a) three revisions with max(seq)=3 and a compare that shows the status change; (b) an idempotent seed returning {0,0,N}; (c) both GIN indexes used under `enable_seqscan=off` with `idx_scan` rising on a 50k-row load; (d) relevance where B meets §5.6's recall@5 ≥ 0.75, MRR ≥ 0.60 and B ≥ C; (e) traceability in both directions with zero cross-tenant rows; (f) quality scoring read-only with version and status untouched; (g) no orphan over RM's 28 modules. The snapshot records no run of any of them, so none is marked pass; the outcome this review can evidence is the record-level outcome, that the project is closed, its meta claims built, and its governance record is now complete. The instrument `acceptance/programme/S07.toml` carries 17 checks, 15 P0 and two P1 (`lessons`, `artefact-standard`), and the re-close is judged on the record checks this rework supplies.

## Evidence

The project row 01a1d039-0d2c-7322-b2f9-4dd041153894 is closed at version 7 (last updated 2026-11-21T01:06:16Z) with meta `measured_status: built`, `plan_status: planned`, `viability: rework`, `issues: []`, `expected_outputs: [project-brief, evidence]` and `closure_outputs: []`. Tranche 4 (01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce) was authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The only publication is the active evidence page 01a1e687-4d95-70a0-8cf9-a624a30dcb36, published 2026-11-16T22:43:11Z, and the repository carries the build's files: migration 0007, the domain and store modules, the six gate test targets, `seed/catalogue.json`, `tests/eval/search_queries.json` and `acceptance/programme/S07.toml`. The snapshot carries no baseline row, no linked issue, no contract, no Phase-G review and no gate run; those absences are the basis for the level consistent rather than higher.

## Open items

- **Functional gate:** plan §7 properties (a)–(g) have no recorded run. Owner: the programme architect. Next step: run the six targets and the EXPLAIN block in the lane and attach the output to the project's evidence page.
- **Relevance eval:** no A/B/C/D numbers and no completion record exist. Owner: the programme architect. Next step: run `search_eval` with `BASELINE=ab`, `BASELINE=c` and `GRID=1`, then record the §5.6 decision on pgvector.
- **Artefact standard (P1):** the seven A–D artefacts are supplied by this pack; `S07-artefact-standard` must be re-run after publication.
- **Lessons (P1):** the tranche retro holds no S07 lesson; the unrecorded gate is the candidate lesson.
- **Stale plan question:** §10.3 assumes `outline`/`outline_node` still exist, but 0011 dropped them; S08 must not recreate them by assumption.
- **No linked issues:** any defect found on the gate run needs a new issue, not a silent fix.

## Decision

Close, retrospectively. The project was already closed before the authorised record existed, and this rework supplies the charter, the Statement of Architecture Work, the seven artefacts, the delivery contract, the Phase-G review, the project brief, the evidence statement and this closure review under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the record checks of `acceptance/programme/S07.toml` are the re-close criteria, and the close gate is decided by an approver other than the requester. The review verdict is consistent: the pack matches the snapshot, and the historical record carries no artefact, contract, review, baseline or gate run. The unrecorded functional gate and relevance eval are open verification items, not a waiver and not a claim of pass; if the gate run fails, the project returns to the tranche queue for a defect issue. Decision date 2026-11-24.
