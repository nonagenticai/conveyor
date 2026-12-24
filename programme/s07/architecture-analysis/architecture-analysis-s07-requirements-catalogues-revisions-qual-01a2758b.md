---
document_id: "01a2758b-2852-74c8-8159-1e5d2628131b"
version: 1
title: "Architecture Analysis — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)"
project: "S07"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:35:06.106743+00:00"
---

# Architecture Analysis — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)

## Current state

Phase B capability view: requirement lifecycle, principle governance and conflicts, decisions, catalogue management, quality scoring, search, traceability, project intake and revision comparison. The data the design owns is catalogued in the Data Entity/Data Component Catalog: catalogue_entry, governed_asset, outline and outline_node, pg_trgm indexes, principle_conflict, project_request, quality_evaluation, revision, trace_link.

## Options considered

The Driver/Goal/Objective Catalog records the options the slice settled: D1 One governed_asset lifecycle for requirements, principles and decisions; D2 One revision per mutation with a working compare; D3 An advisory rubric scored on an immutable revision; D4 Ranked full-text plus trigram search measured against a baseline; D5 An idempotent catalogue import and a governed project-request intake; D6 Trace_links.* is the single writer and reads work both ways. The rejected alternative is consistently a second implementation — a second store, registry or write path — because the gate is read from the single record this slice already owns.

## Risks

- S07-R1: The plan §7 functional gate has no recorded run — The charter, the Phase-G review, the closure and its review all record that plan §7's seven properties (a)–(g), the six named test targets and the EXPLAIN index check have no run at the snapshot; the close stands on the record-level checks of acceptance/programme/S07.toml alone. The slice could therefore close with a gate that has never refused anything outside this pack's checker.
- S07-R2: The §5.6 relevance targets have no measured eval numbers — No A/B/C/D numbers and no completion record exist for the 40-query eval. The Phase-G review records the level consistent rather than compliant because recall@5 ≥ 0.75, MRR ≥ 0.60 and B ≥ C are unmeasured, and the pgvector contingency (loss above 0.05 or C unreachable) cannot be decided without them.
- S07-R3: Both GIN indexes are dead if the trigram operators are not LEAKPROOF — The Technology Standards Catalog records that ts_match_vq and word_similarity_op must be LEAKPROOF or both GIN indexes are dead under FORCE ROW LEVEL SECURITY, and that the 2026-11-08 measurement showed a degraded plan satisfying a loose grep before the check was tightened. No run at the snapshot proves the operators are provisioned.

## Dependency map

S03, S04 → S07. S07 supplies: Sponsoring group; SRO; Programme architect (conveyor-e2e); Architecture Board; S03 owner. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['S03', 'S04'].
