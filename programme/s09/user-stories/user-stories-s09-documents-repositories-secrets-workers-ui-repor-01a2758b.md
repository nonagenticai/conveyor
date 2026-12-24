---
document_id: "01a2758b-9468-71c1-9693-1ce9ae59ec1b"
version: 1
title: "User stories — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)"
project: "S09"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:35:36.610156+00:00"
---

# User stories — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)

## Personas

The slice's Stakeholder Map names: Sponsoring group — tranche-4 authorisation and the retrospective disposition (engagement: decide); SRO — accountable for the boundary and the tranche's outcome (engagement: accountable); Programme architect (conveyor-e2e) — owns the slice plan, the Phase A–D set and the object-store and secret design (engagement: responsible); Architecture Board — approves the Phase A–D set and the delivery contract (engagement: approve); S03 delivery team — supplies tenant, trace_link, revision and the tenancy convention (engagement: consult). The live row is `closed` at version 10; the instrument each story is proved through is `acceptance/programme/S09.toml`.

## Stories

- As the Sponsoring group, I want bytes live in MinIO behind one authorized stream, removing the driver: bytes stored in Postgres TOAST every row and every dump.
- As the SRO, I want secrets are write-only and never revealed, removing the driver: a secret returned once for convenience is the whole leak.
- As the Programme architect (conveyor-e2e), I want every adjacent service is a declared action, removing the driver: one direct read of a neighbour's database owns its schema and its outages.
- As the Architecture Board, I want documents.ingest is an internal action over the strata service, removing the driver: ingestion could become a second local pipeline.
- As the S03 delivery team, I want repositories are references, removing the driver: cloning repositories would make the conveyor a git host.
- As the S04 delivery team, I want every report number is a live query, removing the driver: rolled-up metrics drift from the operational tables.
- As the S12 UI team, I want workers, billing and observability are read-only displays, removing the driver: worker scheduling and billing logic are other systems' authority.
- As the Strata and coding service owners, I want the served spec strips marked examples and asserts, removing the driver: a marked secret leaking into a published OpenAPI example.

## Scenarios

S1 R1 A 1 MiB document keeps its bytes, hash and deletion — acceptance: upload 1 MiB, list and download: sha256 equals content_hash; delete yields GET 404 and object_store::head returns NotFound; documents_roundtrip asserts it and mc stat is only the manual cross-check (plan 7).
S2 R2 10 MiB is the boundary and one byte more is refused — acceptance: 10,485,760 bytes accepted, 10,485,761 refused 413 application/problem+json with a stable type; documents_limits; the router's 16 MiB layer is an envelope and the action's cap remains the check (plan 7, trap 0).
S3 R3 Rotation returns no plaintext — acceptance: rotate to version 2; GET has no plaintext, no value key and no ciphertext; secrets_never_revealed; the envelope is HKDF-SHA256 per tenant with XChaCha20-Poly1305 and key_id kek:v1 (plan 5.4, 7).
S4 R4 The workers display is live and read-only — acceptance: the page renders live rows; a stopped service yields last-known values plus a banner and the breaker opens after five failures; externals_declared proves the declaration and the absence of writes (plan 7).
S5 R5 Every report number equals its SQL count — acceptance: each number in the report document equals its SQL count on the same snapshot; reports_match_sql; the five sources are event, card join list, run, approval, approval_decision and delivery (plan 5.5, 7).
S6 R6 Every external declares its timeout and only the executor calls out — acceptance: GET /api/actions shows timeout_ms on every external and zero reqwest:: usages outside the executor; externals_declared plus the registry and parity_http_mcp wire-shape tests (plan 7).
S7 R7 Billing is display only — acceptance: no write action and no metering event in the manifest; billing.summary reads inference_call and tool_call; the display adds app_licence status, expires_at and checked_at with no arithmetic (plan 5.5, 7).
S8 R8 0013 owns the schema with FORCE RLS — acceptance: migrations/0013_documents.sql creates document, repository, project_repository and secret with their foreign keys, indexes and FORCE ROW LEVEL SECURITY; the server binary applies migration 0013 twice and the second run is a no-op (plan 6 step 2).
S9 R9 The one gap is named, not hidden — acceptance: the front matter lists 27 actions; 26 are registered through the S04 registry; documents.ingest is the single unregistered action because it needs a live strata_ingest target, and it is recorded as a follow-up with a live target rather than as proven code (plan 6).
S10 R10 Every mutation writes its outbox row in its transaction — acceptance: document.created/updated/deleted/ingested, repository.created/linked and secret.created/rotated/deleted are written one per mutation in the same transaction with the payload keys of plan 5.7; no event is emitted by a read path.
 The plan of record is `docs/plans/slices/S09-documents-integrations.md`; the gate sentence is: the feature-list items are green — a 1 MiB round-trip whose sha256 equals `content_hash` with the object key gone after delete, a 10 MiB upload refused `413`, secrets never returning plaintext, the workers page rendering live rows, every report number equal to its SQL count, `timeout_ms` on every external, and billing with no write action and no metering event

## Verify

`python3 scripts/verify-project.py --project S09 --snapshot <snap>/data` runs the 17 gate checks; `docs/evidence/rework/S09.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project S09`; the live record is the snapshot the receipt cites.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #156 — console: give programme outputs provenance — authors, revisions, attachments and an admin publish gate
  - #168 — integrations: the coding jobs actions reach the live coding service — tenant header, typed inputs and the URL
  - #183 — programme: one output standard, completeness and the next-output queue
  - #195 — test: the bus harness accepts a runner-provided private Redis
  - #231 — console: the programme store is operable — workspace, project class, review requests and public feedback
  - … and 4 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a223f1-e084-71fb-a6fd-2c34cea850d3.html`.

## Notes

- Scope: the stories of S09 — Documents, repositories, secrets, workers UI, reports/metrics, billing display; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
