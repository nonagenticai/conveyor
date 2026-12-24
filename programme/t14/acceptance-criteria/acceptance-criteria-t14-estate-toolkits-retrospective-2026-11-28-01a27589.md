---
document_id: "01a27589-1296-7773-b38c-162a728d4ebb"
version: 1
title: "Acceptance criteria — T14 Estate toolkits (retrospective, 2026-11-28)"
project: "T14"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:32:18.042026+00:00"
---

# Acceptance criteria — T14 Estate toolkits (retrospective, 2026-11-28)

## Scenarios

AC1 Given a published toolkit, when its probe and one live call run, then the probe answers live and exactly one `tool_call` row carries a real destination answer. AC2 Given `scientific_processor` is in the live catalogue, when its probe and call run, then it is scaled up for them and scaled back, and both receipts exist. AC3 Given the call ledger, when the 30-day zero-use report is produced, then every published tool's call count, including zero, is readable. AC4 Given a backend outage, when a new run is proposed, then the binding is disabled and the call is refused before any network call, while an in-flight run finishes. AC5 Given the live catalogue at closure, when the published set is read, then the published toolkits are `coding`, `speech`, `transcription` and `image_gen`, with five published tools and the calls the closure review records.

## Verify commands

- `python3 scripts/verify-project.py --project T14 --kind snapshot --snapshot <snap>/data`
- `cargo test -p conveyor-actions --test t14_live_receipts --test estate_toolkits --test tool_platform` (preflight for the compile verdict; targeted tests through `[redacted-path]
- `docs/evidence/t14/live/2026-11-26/01-probe.json`, `14-call-*.json`, `02b-zero-use-after.json`, `32-probe-outage-2.json`, `33-call-outage-2.json`, `23-`…`34-scale-*.log`
- `documents.get 01a21ca3-bfd4-739f-828d-4972d2b801ea` — the published closure review

## Results

AC1 PASS — the live closure records a probe and a live call for each published toolkit, with 28 `tool_call` rows at 2026-11-27. AC2 OPEN ITEM 1 — the live catalogue has no `scientific_processor` row; #560 delivered the scientific toolkit as a draft and it is unpublished, so the clause is recorded with an owner (the T14/T15 estate lane) and a next step, not waived. AC3 PASS — the zero-use report is readable from `tools.list` and `tool_calls.list` and rendered by the metering screen. AC4 PASS — `32-probe-outage-2.json` disables two bindings, `33-call-outage-2.json` is refused 409, and `an_in_flight_run_finishes_after_the_unbind` proves the in-flight half. AC5 PASS — the live catalogue carried eight toolkits (four published; four draft: `worker_management`, `billing`, `artifacts`, `retrieval`), five published tools and 28 calls when the closure was recorded.

## Status

Closed. T14 was closed on 2026-11-27 at version 13 by the closure review `01a21ca3-bfd4-739f-828d-4972d2b801ea`, which carries AC2 as open item 1 with its owner and next step. The 2026-11-28 v4 rework re-opens the record, publishes the mandatory artefact set and re-closes it under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the closure's finding is repeated here rather than weakened.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #83 — T14 — Estate toolkits
  - #557 — add: binding and catalogue actions, and the full published tool contract
  - #558 — add: the executable tool-provenance and retirement gate
  - #560 — add: the scientific toolkit as a draft
  - #561 — add: research and Lean toolkits, first wave
  - … and 12 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a2239e-33de-77be-a5f2-3dacd1fedd8e.html`.
