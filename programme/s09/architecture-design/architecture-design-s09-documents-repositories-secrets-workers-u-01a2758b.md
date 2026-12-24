---
document_id: "01a2758b-c65b-770f-9d0f-6cf42ec72b67"
version: 1
title: "Architecture Design — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)"
project: "S09"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:35:43.816103+00:00"
---

# Architecture Design — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)

## Context and boundary

The four tables document, repository, project_repository and secret in migrations/0013_documents.sql; the integrations module (object_store, external, breaker, ingest); documents.create/get/list/download/update/delete/report, 26 of the front matter's 27 actions in all; the nine event types; MinIO bucket conveyor-documents with key t/<tenant>/<document>/<version>; the KEK/HKDF/XChaCha20-Poly1305 secret envelope; repositories as references; the read-only workers, billing and observability displays; report queries over local tables; and the strata handoff. Out of scope: billing logic and metering writes, worker scheduling, artifact objects, code analysis, licence issuance, ingestion and embeddings as services, screens (S12) and project_request.repository_url (S07).

## Aggregates, tables and actions

The Data Entity/Data Component Catalog names the stores: ArtifactRef, app_licence, document, document.purge, event row, inference_call and tool_call, object key, project_repository, repository, run.external_ref, secret, strata_ingest.token. The actions and read projections are the ones the Requirements Catalog scores (R1 Property (a) round-trip, R2 Property (b) cap, R3 Property (c) secret, R4 Property (d) workers, R5 Property (e) reports, R6 Property (f) externals), and every write is an action rather than a bespoke route.

## Decisions

- D1 Bytes live in MinIO behind one authorized stream
- D2 Secrets are write-only and never revealed
- D3 Every adjacent service is a declared action
- D4 Documents.ingest is an internal action over the strata service
- D5 Repositories are references
- D6 Every report number is a live query
- D7 Workers, billing and observability are read-only displays
- D8 The served spec strips marked examples and asserts

## Acceptance

The feature-list items are green — a 1 MiB round-trip whose sha256 equals `content_hash` with the object key gone after delete, a 10 MiB upload refused `413`, secrets never returning plaintext, the workers page rendering live rows, every report number equal to its SQL count, `timeout_ms` on every external, and billing with no write action and no metering event. The instrument is `acceptance/programme/S09.toml`; the expected state is `closed`.

## Architecture artefacts

Stakeholder Map — S09 Documents and integrations (Phase A); Driver/Goal/Objective Catalog — S09 Documents and integrations (Phase A); Requirements Catalog — S09 Documents and integrations (Phase A); Solution Concept Diagram — S09 Documents and integrations (Phase A); Business Capability Map — S09 Documents and integrations (Phase B); Data Entity/Data Component Catalog — S09 Documents and integrations (Phase C); Technology Standards Catalog — S09 Documents and integrations (Phase D)
