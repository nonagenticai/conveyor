---
document_id: "01a2758b-a3f0-7361-b84b-3280cf021148"
version: 1
title: "Inception Analysis — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)"
project: "S09"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:35:42.247558+00:00"
---

# Inception Analysis — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)

## Current state

The live row at the 2026-11-28 snapshot: `closed` at version 10, track `v1`, ADM phase `G`, plateau `delivery`, tranche 4. Documents, repositories, secrets, coding jobs, external declarations, workers, billing, reports and the strata ingest handoff. The v4 audit derives 13 open packages: closed_without_closure_review, std-delivery-acceptance-criteria-s09, std-delivery-definition-of-done-s09, std-delivery-definition-of-ready-s09, std-delivery-user-stories-s09, std-pmp-change-control-s09, std-pmp-project-baseline-s09, std-pmp-project-registers-s09, std-pmp-project-wbs-s09, std-togaf-architecture-artifact-s09, std-togaf-compliance-review-s09, std-togaf-delivery-contract-s09, std-togaf-phase-g-s09-g.

## Reuse sources

- SPEC sections 2, 3 D12/D14, 5.2, 5.5 and 8 S9 for the nine-service list and the boundary.
- 01-CONTRACT sections 6, 9 and 14 for external-action fields, timeout and breaker, and tenant from membership.
- 02-DATA-ARCHITECTURE sections 2.10, 5 and 8 for the four tables' DDL and the meta read-whole rule.
- 02-source-map/20-fr account, admin, operate, settings and integrations for the repository registry, secret store and display shapes; kag.ts, licensing, pricing, billing sync and project-requests are not carried.
- 02-source-map/30 section 4 for artifacts and observability as external nodes only.

## Build vs reuse

Out of scope and never absorbed: billing logic and metering writes (billing_service), worker scheduling (worker_management), artifact objects, code analysis (coding-*), licence issuance (licenses), ingestion and embeddings as services (strata_ingest and strata_rag), screens (S12) and project_request.repository_url (S07). The slice also refuses bytes in Postgres, local disk, presigned URLs, a reveal endpoint, repository clones, a rollup metrics table and a direct read of any neighbour's database. The Phase-G review records the level `consistent` for the contract this pack requests; its finding names the historical record set as the gap the rework closes rather than claiming a gate pass.

## Risks

- S09-R1: The seven gate properties a to g have no recorded run, so the built claim is unproven — The Phase-G review findings, the delivery contract compliance statement, the closure review's Outcome vs acceptance and the evidence Gap all record that at the 2026-11-24 snapshot no run of the plan section 7 properties exists: round-trip, cap, secret, workers, reports, externals and billing are each named with a test target, but no receipt is recorded. The project row is closed with meta.measured_status built, but built is a record claim, not a gate pass.
- S09-R2: The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven — The Solution Concept Diagram and the Business Capability Map record the deployed MinIO credentials and bucket policy as unproven, with scripts/prove-s3.sh proving only the S3 wire; strata_ingest is not reachable from a local gate, and documents.ingest is the one declared action of 27 that is not registered. The round-trip property may pass against an ephemeral bucket while the store the product will use stays unestablished.
- S09-R3: The strata_rag path contract is unresolved: /query versus /api/query — The Solution Concept Diagram's Links section and the Phase-G review findings both record that the strata_rag base-URL contract and the /query versus /api/query discrepancy remain a stated risk rather than a verified contract. Until the path is measured against a live target, any external action that reaches strata_rag rests on an unconfirmed interface.
