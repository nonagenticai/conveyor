---
document_id: "01a2759d-3b73-74dd-a7fb-39e950384945"
version: 1
title: "Project Baseline — M2 the merqi consolidation increment's target architecture"
project: "M2"
unit: "M2"
category: "project-baseline"
published_at: "2026-12-14T17:48:44.922856+00:00"
---

# Project Baseline — M2 the merqi consolidation increment's target architecture

Project M2 (`01a260f9-567f-7bf9-a803-d62df315f434`), live status `paused`, measured `proposed`,
version 5, created 2026-12-10T17:21:22Z and updated 2026-12-13T11:28:24Z. The live MSP
`project_baselines` collection carries 141 rows across the programme but **none** for M2, so
this document states the recorded scope and marks the unbaselined sections as determinations.

## Scope

- **In (brief §Boundary):** TOGAF ADM A–F artefacts (PSA/HLD/SD sets) through the modeller
  skills; the `architecture_contract`; the full capability design (flows, destinations, action
  families, aggregates/tables, procedures, tools, schemas, licence gates, per-programme budget);
  the client-surface reuse map; the input-only dependency confirmation; the fresh-agent
  validation evidence.
- **Out:** implementation, migrations, UI code, new walk rooms (D5), new org units (D5), any
  Twenty or growth runtime (D4), and any implementation decision — the owner decides after
  validation (D6).
- The delivery contract `01a26100-44bd-70f7-bd43-3d1701600ed8` fixes the design surfaces: five
  flows, existing aggregates only, baseline action families plus gap units, tenant service
  endpoints, licence gates and `enforce_run_budget`.
- **Determination — no frozen scope baseline exists.** There is no M2 `project_baselines` row of
  kind `scope`; the scope above is the brief and contract, not a signed snapshot.

## Schedule

- **Recorded position:** tranche 14 is `planned`; its exit criteria require M1 and M2 to publish
  their inception outputs and the review to record continue, pause or stop. M2 was created
  2026-12-10 and moved to `paused` by 2026-12-13.
- **Determination — no schedule baseline exists.** No M2 `kind: schedule` snapshot, start/finish
  date, milestone or dependency-based plan is recorded. The M2 brief names the plan input as
  `docs/plans/merqi/M0/blueprint-delta.md`; it does not set dates.

## Cost

- **Determination — no cost baseline exists.** No M2 `kind: cost` snapshot or cost figure is
  recorded in MSP. The only budget fact in the record is the design rule: D9 allows autonomous
  content generation with an audit, each programme carries a spend budget, and crossing it needs
  a person; enforcement is `enforce_run_budget` (D45), not a second meter.
- Any implementation cost is out of M2's boundary and belongs to the delivery projects M3–M5C.

## Approval

- **Determination — not approved as a baseline.** With no M2 `project_baselines` rows, there is
  no `approved_by`, `taken_at` or frozen snapshot for scope, schedule or cost. The project row's
  version is 5 and its `status_source` is `github issue state > measured coverage > plan
  frontmatter`.
- The approval route is the conveyor-approver seat (the contract was approved there on
  2026-12-10); a baseline, if taken, must be a distinct decision with its own approver. No
  session writes that approval. The project remains `paused` until the design completes and the
  owner decides implementation.
