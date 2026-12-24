---
document_id: "01a26642-53a1-73bb-9acd-888c21567dfb"
version: 1
title: "Evidence — S07 Requirements, catalogues, revisions, quality scoring, search"
project: "S07"
unit: "S07"
category: "evidence"
published_at: "2026-12-11T18:13:07.449815+00:00"
---

# Evidence — S07 Requirements and search (retrospective, 2026-11-24)

## Claim

At the 2026-11-24 snapshot S07 is closed at version 7 with `meta.measured_status: built` and `meta.plan_status: planned`, its only publication is the evidence page 01a1e687-4d95-70a0-8cf9-a624a30dcb36, and no gate run, baseline row, linked issue, contract or review is recorded; this retrospective reconstructs the lifecycle record and re-closes the project on that record, not on a claimed pass of the functional gate.

## Evidence

- **Project row:** 01a1d039-0d2c-7322-b2f9-4dd041153894, key S07, `status: closed`, version 7, created 2026-11-12T14:46:02Z, last updated 2026-11-21T01:06:16Z; meta `adm_phase: G`, `plateau: delivery`, `track: v1`, `tranche: 4`, `viability: rework`, `depends_on: [S03, S04]`, `measured_status: built`, `plan_status: planned`, `issues: []`, `expected_outputs: [project-brief, evidence]`, `closure_outputs: []`.
- **Tranche:** tranche 4 (01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce) created 2026-11-17T14:19:56Z and authorised 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue).
- **Publication:** the active evidence page 01a1e687-4d95-70a0-8cf9-a624a30dcb36, created 2026-11-16T22:43:09Z, published 2026-11-16T22:43:11Z, unit S07, attached to the project.
- **Build artefacts present at HEAD:** `migrations/0007_requirements.sql`; `crates/domain/src/governance.rs`, `quality.rs` and `compare.rs`; the test targets `s07_store`, `s07_seed`, `s07_governance`, `s07_assets`, `s07_requests`, `search_index` and `search_eval`; `seed/catalogue.json`; `tests/eval/search_queries.json`; `acceptance/programme/S07.toml`.
- **Gap in the record:** the snapshot contains no charter, Statement of Architecture Work, delivery contract, Phase A–D artefact set, Phase-G compliance review, closure review, baseline row, linked issue or gate run for S07.

## Verification

An independent reader repeats the record checks against the 2026-11-24 snapshot (the artefacts, programme, msp and work rows) and then the plan §7 gate: `source [redacted-path] `docker compose up -d db`; run the six named API and store test targets and `cargo test -p conveyor-api --test search_eval -- --ignored --nocapture`; then the EXPLAIN block under `enable_seqscan=off`, which must match `governed_asset_tsv_idx` or `governed_asset_title_trgm_idx` by name. The compile and test verdict comes from the repository's GitHub-hosted preflight, never a local compiling cargo. This pack itself is refused or accepted by `scripts/rework-content-check.py --project S07 --closes true` before `scripts/rework-project.py` writes it.

## Links

- Plan: `docs/plans/slices/S07-requirements-search.md`
- Acceptance instrument: `acceptance/programme/S07.toml`
- Project: 01a1d039-0d2c-7322-b2f9-4dd041153894
- Tranche 4: 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce; authorising review: 01a22231-474d-7ce9-bc57-8bb7c99c2dbb
- Published evidence page: 01a1e687-4d95-70a0-8cf9-a624a30dcb36
- Standing delegation: 01a1ff1f-e4ba-72dc-9c1a-13049933cf14

## Gap

No recorded run of plan §7's gate or of §5.6's eval targets exists in the snapshot; there is no baseline row, no linked issue, no Phase-G review and no closure review before this pack. The plan's open questions §10 remain open: whether Loki's 24-hour sample carries query strings, whether RM's semantic search is reproducible, whether S08 references or recreates `outline`/`outline_node` (0011 dropped both, so §10.3 is stale), and the `project_request.timeout` window. These are carried as open items, not converted into claims.
