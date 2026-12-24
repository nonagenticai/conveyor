---
document_id: "01a27589-14e2-73d2-b1ad-e2750dd5b5ed"
version: 1
title: "Definition of done — T14 Estate toolkits (retrospective, 2026-11-28)"
project: "T14"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:32:20.825242+00:00"
---

# Definition of done — T14 Estate toolkits (retrospective, 2026-11-28)

## Acceptance criteria

The five criteria in the acceptance-criteria document (AC1–AC5), each with its named verify: the probe and one live call per published toolkit, the scientific_processor scale (open item 1), the zero-use report, the outage unbind with in-flight completion, and the published-set measurement at closure (four published toolkits, five tools, 28 calls).

## Evidence at completion

The published closure review `01a21ca3-bfd4-739f-828d-4972d2b801ea` (2026-11-27); the checked-in receipts under `docs/evidence/t14/live/2026-11-26/`; `crates/actions/tests/t14_live_receipts.rs`, `estate_toolkits.rs` and `tool_platform.rs`; `acceptance/programme/T14.toml` at the pinned snapshot; T14's row closed at version 13; and the v4 rework's audit showing the 14 packages cleared or named (AC2) at the snapshot the receipt cites.

## Repo gate

The #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally, `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0. No test is skipped and no scenario is waived.

## Merge and closure

One PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T14's own closure is the live closure review of 2026-11-27; the 2026-11-28 rework re-closes under the delegation and records AC2 as its open item with the owner and next step.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #83 — T14 — Estate toolkits
  - #557 — add: binding and catalogue actions, and the full published tool contract
  - #558 — add: the executable tool-provenance and retirement gate
  - #560 — add: the scientific toolkit as a draft
  - #561 — add: research and Lean toolkits, first wave
  - … and 12 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a2239e-8015-70eb-94b2-58792a71a9b6.html`.
