---
document_id: "01a2758b-be7b-7542-8663-3350704eba2d"
version: 1
title: "Architecture Analysis — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)"
project: "S09"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:35:42.657848+00:00"
---

# Architecture Analysis — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)

## Current state

Documents, repositories, secrets, coding jobs, external declarations, workers, billing, reports and the strata ingest handoff. The data the design owns is catalogued in the Data Entity/Data Component Catalog: ArtifactRef, app_licence, document, document.purge, event row, inference_call and tool_call, object key, project_repository, repository, run.external_ref, secret, strata_ingest.token.

## Options considered

The Driver/Goal/Objective Catalog records the options the slice settled: D1 Bytes live in MinIO behind one authorized stream; D2 Secrets are write-only and never revealed; D3 Every adjacent service is a declared action; D4 Documents.ingest is an internal action over the strata service; D5 Repositories are references; D6 Every report number is a live query; D7 Workers, billing and observability are read-only displays; D8 The served spec strips marked examples and asserts. The rejected alternative is consistently a second implementation — a second store, registry or write path — because the gate is read from the single record this slice already owns.

## Risks

- S09-R1: The seven gate properties a to g have no recorded run, so the built claim is unproven — The Phase-G review findings, the delivery contract compliance statement, the closure review's Outcome vs acceptance and the evidence Gap all record that at the 2026-11-24 snapshot no run of the plan section 7 properties exists: round-trip, cap, secret, workers, reports, externals and billing are each named with a test target, but no receipt is recorded. The project row is closed with meta.measured_status built, but built is a record claim, not a gate pass.
- S09-R2: The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven — The Solution Concept Diagram and the Business Capability Map record the deployed MinIO credentials and bucket policy as unproven, with scripts/prove-s3.sh proving only the S3 wire; strata_ingest is not reachable from a local gate, and documents.ingest is the one declared action of 27 that is not registered. The round-trip property may pass against an ephemeral bucket while the store the product will use stays unestablished.
- S09-R3: The strata_rag path contract is unresolved: /query versus /api/query — The Solution Concept Diagram's Links section and the Phase-G review findings both record that the strata_rag base-URL contract and the /query versus /api/query discrepancy remain a stated risk rather than a verified contract. Until the path is measured against a live target, any external action that reaches strata_rag rests on an unconfirmed interface.

## Dependency map

S03, S04 → S09. S09 supplies: Sponsoring group; SRO; Programme architect (conveyor-e2e); Architecture Board; S03 delivery team. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['S03', 'S04'].
