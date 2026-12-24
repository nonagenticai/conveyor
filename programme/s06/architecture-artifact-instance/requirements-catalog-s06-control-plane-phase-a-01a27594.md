---
document_id: "01a27594-d156-7691-9127-df860ed41178"
version: 1
title: "Requirements Catalog — S06 Control Plane (Phase A)"
project: "S06"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:45:10.187567+00:00"
---

# Requirements Catalog — S06 Control Plane (Phase A)

## Metadata

Type catalog; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d2a-7007-bcd8-29bb24f36b54; tranche 5; retrospective under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3.

## Entries

Twelve requirements: the seven plan §7 gate properties (golden path, dual control, retry, andon, delivery retry, no timers, human versus agent) plus the six tables and FORCE RLS, the 17 actions, the 17 events and three SSE topics, the channel bindings and Telegram inbound path, and the notification preferences and inbox.

## Links

Derives from SPEC §8 S6 and the slice plan §5, §6, §7 and §8; realizes the Phase A requirements view; reuses the S03 schema and claim columns, the S04 registry, the S05 comment and cards.move actions and the S02 event, job and SSE primitives.

## Document

The artefact sits under the slice plan; the acceptance instrument is `acceptance/programme/S06.toml` and the gate commands are plan §7. The snapshot records no run of these properties, so the requirements are specified here and not yet verified.
