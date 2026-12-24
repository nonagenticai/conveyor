---
document_id: "01a26618-ebb1-7694-8922-a0040038d1df"
version: 1
title: "Statement of Architecture Work — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)"
project: "S09"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-11T17:59:50.758880+00:00"
---

# Statement of Architecture Work — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)

## Assignment

Rework the V1 slice S09 (SPEC §8 S9) by the reconstituted TOGAF/MSP lifecycle: author and publish the seven mandatory Phase A–D artefacts, this charter, this Statement of Architecture Work and the delivery contract, take the scope baseline with one WBS deliverable, record a retrospective Phase-G review at level consistent, and publish the expected outputs project-brief and evidence. Because all nine linked issues are recorded closed, this rework re-closes the project at level consistent through the acceptance manifest, with the closure and closure review dated 2026-11-24.

## Scope

the four tables document, repository, project_repository and secret in migrations/0013_documents.sql; the integrations module (object_store, external, breaker, ingest); documents.create/get/list/download/update/delete/report, 26 of the front matter's 27 actions in all; the nine event types; MinIO bucket conveyor-documents with key t/<tenant>/<document>/<version>; the KEK/HKDF/XChaCha20-Poly1305 secret envelope; repositories as references; the read-only workers, billing and observability displays; report queries over local tables; and the strata handoff. Out of scope: billing logic and metering writes, worker scheduling, artifact objects, code analysis, licence issuance, ingestion and embeddings as services, screens (S12) and project_request.repository_url (S07).

## Responsibilities

The programme architect (conveyor-e2e) owns the slice plan and this retrospective set; the Architecture Board (conveyor-architecture-board) approves the Phase A–D artefacts and the delivery contract; the approver (conveyor-approver) decides the Phase-G level; the S03 team supplies tenancy, trace_link and revision, and the S04 team supplies the action registry with its OpenAPI and MCP projection. Operators own the KEK source in the pod environment and the MinIO bucket policy.

## Acceptance criteria

The plan §7 gate: (a) round-trip — a 1 MiB upload, list and download with sha256 equal to content_hash, then delete yields GET 404 and object_store::head NotFound, asserted in documents_roundtrip; (b) cap — 10,485,760 bytes accepted and one byte more refused 413 application/problem+json with a stable type in documents_limits; (c) secret — rotate to version 2 and GET returns no plaintext, value key or ciphertext in secrets_never_revealed; (d) workers — the page renders live rows and a stopped service yields a banner with the breaker open after five failures; (e) reports — every number equals its SQL count on the same snapshot in reports_match_sql; (f) externals — GET /api/actions carries timeout_ms on every external and zero reqwest:: outside the executor in externals_declared; (g) billing — no write action and no metering event in the manifest. The same instrument also requires migration 0013 applied twice as a no-op, FORCE RLS on all four tables, and the nine declared event types. The snapshot records no run of these properties.

## Contract

The delivery contract for S09 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The Phase A–D artefacts and this contract are approved by the Architecture Board (conveyor-architecture-board); the Phase-G level is decided by the approver (conveyor-approver) under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This retrospective re-closes the project because all nine linked issues are recorded closed: the closure and closure review are dated 2026-11-24, and the c
