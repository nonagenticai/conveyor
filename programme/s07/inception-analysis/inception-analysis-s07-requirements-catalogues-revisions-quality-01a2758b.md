---
document_id: "01a2758b-24f6-7685-adeb-72b4a27619c8"
version: 1
title: "Inception Analysis — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)"
project: "S07"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:35:05.793099+00:00"
---

# Inception Analysis — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)

## Current state

The live row at the 2026-11-28 snapshot: `closed` at version 7, track `v1`, ADM phase `G`, plateau `delivery`, tranche 4. Phase B capability view: requirement lifecycle, principle governance and conflicts, decisions, catalogue management, quality scoring, search, traceability, project intake and revision comparison. The v4 audit derives 13 open packages: closed_without_closure_review, std-delivery-acceptance-criteria-s07, std-delivery-definition-of-done-s07, std-delivery-definition-of-ready-s07, std-delivery-user-stories-s07, std-pmp-change-control-s07, std-pmp-project-baseline-s07, std-pmp-project-registers-s07, std-pmp-project-wbs-s07, std-togaf-architecture-artifact-s07, std-togaf-compliance-review-s07, std-togaf-delivery-contract-s07, std-togaf-phase-g-s07-g.

## Reuse sources

- S03: `governed_asset` with its generated `tsv` and `gin(tsv)`, `revision`, `catalogue_entry`, `trace_link`, `card_type` and `card.tsv`.
- S04: the action registry, `/api/actions` and the OpenAPI plus MCP projection.
- S02: `migrate`, `event` and `job`, for the outbox and the post-commit quality job.
- 02-DATA-ARCHITECTURE §2.4, §2.7, §3.4, §4 and §5: columns, indexes, the state machine and the JSONB policy verbatim.
- 02-source-map/30-rm §1 (RM `9ee72ab`) and 20-fr `6f7c509`: the 28 routers, asset shape, traceability and intake — not `bulk`, `pm_card_ledger` or promote/project-copy.

## Build vs reuse

Out of scope: the TOC API and screens and ArchiMate/UML/renders (S08), project CRUD (S05), `bulk` and RM's `promote`/`project-copy` (dropped), and the UI (S12). `outline` and `outline_node` were built by 0007 and dropped by 0011 after S00 measured zero usage, and this project does not recreate them. S07 must not filter in Rust, must not score quality inside the mutation transaction, and must not create a second writer of `trace_link` or a second lifecycle table. The Phase-G review records the level `consistent` for the contract this pack requests; its finding names the historical record set as the gap the rework closes rather than claiming a gate pass.

## Risks

- S07-R1: The plan §7 functional gate has no recorded run — The charter, the Phase-G review, the closure and its review all record that plan §7's seven properties (a)–(g), the six named test targets and the EXPLAIN index check have no run at the snapshot; the close stands on the record-level checks of acceptance/programme/S07.toml alone. The slice could therefore close with a gate that has never refused anything outside this pack's checker.
- S07-R2: The §5.6 relevance targets have no measured eval numbers — No A/B/C/D numbers and no completion record exist for the 40-query eval. The Phase-G review records the level consistent rather than compliant because recall@5 ≥ 0.75, MRR ≥ 0.60 and B ≥ C are unmeasured, and the pgvector contingency (loss above 0.05 or C unreachable) cannot be decided without them.
- S07-R3: Both GIN indexes are dead if the trigram operators are not LEAKPROOF — The Technology Standards Catalog records that ts_match_vq and word_similarity_op must be LEAKPROOF or both GIN indexes are dead under FORCE ROW LEVEL SECURITY, and that the 2026-11-08 measurement showed a degraded plan satisfying a loose grep before the check was tightened. No run at the snapshot proves the operators are provisioned.
