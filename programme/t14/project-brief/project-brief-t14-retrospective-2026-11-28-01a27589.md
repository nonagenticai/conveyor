---
document_id: "01a27589-457b-72cd-b2fd-6e70bda18600"
version: 1
title: "Project Brief — T14 (retrospective, 2026-11-28)"
project: "T14"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:32:23.313915+00:00"
---

# Project brief — T14 Estate toolkits (retrospective, 2026-11-24)

## Outcome

T14 is the estate-toolkit import wave on T13's tool platform: the live services named in SPEC_V2 §12 are imported as `tool`, `toolkit`, `tool_binding` and `tool_call` rows and called only through the broker, with `evidence_review`, `discovery` :8807 and the planned AHTAPol services entering as `draft`. The record claims the slice built (`meta.measured_status: built`), but the 2026-11-24 snapshot carried no toolkit rows for T14 and no gate receipt, so that retrospective did not claim a pass; the live gate was executed on 2026-11-26 — six published toolkits each with a probe and one live call, the scientific_processor scale receipt, the zero-use report and the outage-unbind run — and its receipts are in the evidence output.

## Boundary

Out of scope: rebuilding the broker, the tool family, effect classes or credential profiles (T13 owns them), tool authoring and BYO (T15), the V1 external-action retirement beyond the provenance gate, and any toolkit UI. T14 creates no second registry and no second call path; a toolkit that calls a backend directly is not a T14 toolkit.

## Reuse sources

- `docs/plans/04-TOOL-ESTATE-INVENTORY.md`: the live service inventory the wave is read from.
- `docs/plans/06-TOOL-PROVENANCE.md`: the provenance and retirement direction behind issue 558.
- `docs/plans/05-W2V-ABSORPTION.md`: the w2v orchestrator absorption the wave inherits.
- T13's tool platform: `tool`, `toolkit`, `tool_binding`, `tool_call`, the broker, effect classes, credential profiles, and its contract and compliance review against `acceptance/programme/T13.toml`.
- The SPEC_V2 §12 T14 row: the import list, the three draft services and the four gate clauses.

## Inception units

The project row records `meta.measured_status: built`, `meta.plan_status: draft`, `meta.viability: rework`, `meta.depends_on: [T13, P0]` and `meta.issues: [83, 558, 560, 561]`. There is no inception analysis or architecture design document for T14 in the snapshot, and no published output; issue 83 (T14 — Estate toolkits) is closed, 558 (the executable tool-provenance and retirement gate) and 560 (the scientific toolkit as a draft) are closed, and 561 (research and Lean toolkits, first wave) is open.

## Dependencies

- blocked-by: T13 — the `tool`/`toolkit`/`tool_binding`/`tool_call` family, the broker `tools.call`, effect classes and credential profiles, and the schema-valid-input refusal.
- blocked-by: P0 — the batch protocol and the standing delegation under which this retrospective runs.
- blocks: governed estate tool use by jobs; the retirement loop that consumes the zero-use report.
- related: issue 561's research and Lean wave, still open, and the w2v absorption in `docs/plans/05-W2V-ABSORPTION.md`.

## Acceptance

The gate is the SPEC_V2 §12 T14 row: each published toolkit has a probe and one live call; `scientific_processor` is scaled up for its probe and one live call, then scaled back; a zero-use report exists; a backend outage unbinds new runs and in-flight runs finish. The instrument is `acceptance/programme/T14.toml`. None of the four clauses has a recorded run in the 2026-11-24 snapshot, so the acceptance is stated as the outstanding obligation and not as a delivered property.

## Capabilities

Governed estate import; publication proof; scientific-compute discipline; zero-use retirement; outage resilience; draft intake; broker-only execution; and receipt-backed evidence. Maturity at the snapshot: the record claims built, seven capabilities are declared or partly progressed, and only broker-only execution is evidenced — at T13, whose compliance review records the tool platform passing at lane head 582e2dc6 against its own manifest. No T14 receipt exists for any of the other seven.

## Plan

Held to the SPEC_V2 §12 T14 row, whose frontmatter is `status: draft`; there is no standalone T14 slice plan file. Tranche 4 is authorised in the live record by the tranche-3 review `01a22231-474d-7ce9-bc57-8bb7c99c2dbb` (recorded 2026-11-28T12:46Z); the tranche-4 refinement cadence `01a202a2-2705-7392-a2d1-03ca2b3a174e` records the WSJF inputs 10/9/10/8 and a re-estimate of 10 open packages (2 P0, 5 P1, 3 P2). The project closed on 2026-11-27 at version 13 on the live closure review `01a21ca3-bfd4-739f-828d-4972d2b801ea`; the 2026-11-28 v4 rework re-opens and re-closes it to carry the mandatory artefact set, with the closure's open item 1 (scientific_processor) recorded, not waived.
