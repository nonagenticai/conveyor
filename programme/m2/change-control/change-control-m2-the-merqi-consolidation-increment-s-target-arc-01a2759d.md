---
document_id: "01a2759d-21ad-766d-a2e2-33fb7cf0f271"
version: 1
title: "Change Control — M2 the merqi consolidation increment's target architecture"
project: "M2"
unit: "M2"
category: "change-control"
published_at: "2026-12-14T17:48:38.602723+00:00"
---

# Change Control — M2 the merqi consolidation increment's target architecture

Project M2 (`01a260f9-567f-7bf9-a803-d62df315f434`), status `paused`. This document is derived
from the live record and the M2 brief; where the record carries no change-control row, the
absence is stated as a determination.

## Change requests

- **Determination — no M2 change-control register exists.** The MSP `register_items` collection
  carries no row for project `01a260f9-567f-7bf9-a803-d62df315f434`, and no M2 `change-control`
  document is published. The record therefore holds no request id, impact assessment or decision
  row for this project.
- One recorded scope change is cited by the brief: **CR-M5T-004**, under the D10 amendment of
  2026-12-06, defers `produce.render` to the M5V project (#1749). The brief records it inside the
  M2 scope statement; it is not stored as an M2 change request and has no M2 register code.
- The brief also records the owner decisions of 2026-12-04 (D4 input-only, D5 operating model,
  D6 design-first) and the 2026-12-10 decision that one design covers M5A–M5C with the full
  video studio in scope. These are decisions, not change requests, and are not baselined as
  changes against M2.

## Impact

- **Determination — no measured impact is recorded.** With no M2 baseline rows
  (`project_baselines` carries none) and no change rows, there is no recorded scope, schedule or
  cost impact to compare.
- The CR-M5T-004 deferral would reduce M2's design scope by `produce.render` and move that
  delivery to M5V #1749; the return path is the M5V lane. The record does not quantify schedule
  or cost impact.
- The M2 contract body names the affected surfaces: flows (five content flows), aggregates
  (existing primitives only), actions (present families plus gap units #2105–#2122), and the
  per-programme budget gate `enforce_run_budget`. Any change to those surfaces is a contract
  change under the deviations rule, not an M2-local edit.

## Decisions

- **Deviation rule (recorded):** a deviation from D2/D4/D5/D6/D7/D9/D10 is a decision record,
  never a silent fork. The contract body states this verbatim.
- **D10 amendment (2026-12-06):** v1 keeps video/render through the tenant-registered external
  provider; `media.generate_video` is delivered by M5T; `produce.render` is deferred to M5V
  under CR-M5T-004.
- **D6 gate (owner):** M1 first, then one full design, then fresh-agent validation, then the
  owner's implementation decision. The decision is not a session write.
- **Determination — no M2 approval row.** No change decision for M2 is recorded in
  `msp.register_items`; the constrained route is a new decision record plus the owner's
  implementation decision after validation. The project remains `paused` until then.
