---
document_id: "01a27594-e997-7440-b5a6-5d2063e8e7e7"
version: 1
title: "Technology Standards Catalog — S06 Control Plane (Phase D)"
project: "S06"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:45:15.061040+00:00"
---

# Technology Standards Catalog — S06 Control Plane (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d2a-7007-bcd8-29bb24f36b54; tranche 5; retrospective under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3.

## Entries

Twelve standards: Postgres 18 FORCE RLS, text plus CHECK enumeration, the conditional claim with If-Match and the fence, idempotent job rows, approval closure and expiry, delivery retry and retention, the control-plane event topics, schedule rows with three timers deleted, Telegram secret-token inbound and sender resolution, the worker-scraped andon gauge, the andon effect, and the verification route.

## Links

Derives from the slice plan §5–§8, the S03 standards and the repository's current delivery rules; realizes the Phase D standards view; reuses the S03 claim columns and tenancy, the S04 registry and the S02 job, event and SSE primitives.

## Document

The artefact sits under the slice plan; the standards are exercised by `migrations/0005_control_plane.sql`, the ten gate test binaries and the empty `setInterval` assertion, and the acceptance instrument is `acceptance/programme/S06.toml`.
