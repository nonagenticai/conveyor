---
document_id: "01a2757c-fe7d-7387-8907-cf34b0582e8d"
version: 1
title: "Inception Analysis — T14 Estate toolkits (retrospective, 2026-11-28)"
project: "T14"
unit: "T14"
category: "inception-analysis"
published_at: "2026-12-14T17:03:20.055414+00:00"
---

# Inception Analysis — T14 Estate toolkits (retrospective, 2026-11-28)

## Current state

T14 is the estate-toolkit import wave on T13's tool platform. The live record at 2026-11-28: the project is closed (version 13), the closure review `01a21ca3-bfd4-739f-828d-4972d2b801ea` was published on 2026-11-27, and the catalogue carries eight toolkits — four published (`coding`, `speech`, `transcription`, `image_gen`) and four draft (`worker_management`, `billing`, `artifacts`, `retrieval`) — with five published tools and 28 `tool_call` rows. One gate clause is open: `scientific_processor` is absent from the live catalogue, and #560 delivered the scientific toolkit as a draft. The v4 audit derives 14 open packages on T14: the four delivery documents, project-brief and evidence unpublished, the WBS and the scope-baseline/change-control rows, the contract and its Phase-G review, the registers and architecture-artifact partials, and the mandatory artefact set.

## Reuse sources

- T13's tool platform: `tool`, `toolkit`, `tool_binding`, `tool_call`, the broker `tools.call`, the effect classes, the credential profiles and the schema-valid-input refusal.
- `docs/plans/04-TOOL-ESTATE-INVENTORY.md` (the service inventory), `06-TOOL-PROVENANCE.md` (the retirement and provenance gate) and `05-W2V-ABSORPTION.md` (the orchestrator absorption).
- The seed toolkits under `seed/toolkits/*.json` and the checked-in receipts under `docs/evidence/t14/live/2026-11-26/`.
- The live closure review `01a21ca3` and `acceptance/programme/T14.toml`; the tranche-4 PI cadence `01a202a1-dbb9-7e49-b64a-cf97c3fab095` and refinement cadence `01a202a2-2705-7392-a2d1-03ca2b3a174e`.

## Build vs reuse

Import onto T13, never a second registry or broker: a toolkit that calls a backend directly is not a T14 toolkit. The draft intake (`evidence_review`, `discovery` on :8807, the planned AHTAPol services, and the four live drafts) reuses T13's draft status rather than a parallel staging state. Building a second call path, a separate credential store or a bespoke meter was rejected: each duplicates a T13 aggregate and splits the governed path. The scientific toolkit is not rebuilt here either — #560's draft is the delivery vehicle, and this project records its absence as open item 1.

## Risks

T14-R1: the four gate clauses had no executed receipt at the 2026-11-24 snapshot — resolved for three clauses by the 2026-11-26 receipts and the 2026-11-27 closure, with the scientific clause still open. T14-R2: `scientific_processor` could be left scaled up or scaled without a receipt, consuming scarce host compute; the scale logs `23-`…`34-scale-*.log` exist, but the live catalogue holds no processor row, which is why the closure records the clause as open. T14-R3: the seed and live catalogues drift (the 2026-11-26 six-toolkit run versus the live four-published set), so every document here cites the live closure rather than the replay. The four draft toolkits remain drafts by design and are outside the published gate.
