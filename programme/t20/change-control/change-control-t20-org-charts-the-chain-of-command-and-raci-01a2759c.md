---
document_id: "01a2759c-8ffc-7062-8daa-026a7a79e979"
version: 1
title: "Change control — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "change-control"
published_at: "2026-12-14T17:48:03.884086+00:00"
---

# Change control — T20 Org charts, the chain of command and RACI

## Change requests

No change request (`CR-T20-00n`) is recorded against T20 in the live record. The rule is `docs/plans/T20/project-wbs-baseline-registers.md` §5: while the set is draft version 1, corrections are versioned edits made through the review; once the baseline is approved live, a change to the WBS, the scope in/out lists, the stage order, the cost shape, an approved artefact or the dependency typing is a change request, never an edit in place.

One scope question was resolved without a change request because it predates baseline approval: D78 (owner, 2026-12-02) makes portfolios first-class, and the owner resolved on 2026-12-07 that `portfolio` joins `scope_kind` as **design only** — no migration; the portfolio mechanics are built by D78/U2–U16 (`docs/plans/T20/inception-analysis.md`, "One timing gap"). This is a design determination under the draft, not an approved baseline change.

A change request would use the GEMBA-WALK precedent (`docs/plans/inception/GEMBA-WALK/08-change-request-001-host-and-identity.md`, `CR-WALK-001`): driver, from → to, why the accepted position no longer meets direction, options assessed, impact (scope, schedule, cost, benefit, risk rows, contracts, decisions, typed artefacts), the decision (never the requester), implementation order, per-scenario acceptance evidence, and rollback.

## Impact

No live change has an impact block. The template the record expects for each request:

- **Scope:** which WBS node and which scope-baseline in/out line moves.
- **Schedule:** the stage order `0.1 → 1.1 → 1.2 → 1.3 → 1.4 → 1.5 (U7) → 1.6 (U5) → 1.7 (U6) → 2.1 → 2.2` and the affected nodes.
- **Cost:** the existing image, service, database and migration runner; no new runtime, service, queue, store, dependency or frontend; no token-spend KPI (owner 2026-11-25).
- **Benefit:** the B7 profile in `docs/plans/T20/msp-profile.md`, or "no benefit claimed".
- **Risk and dependency rows:** which register rows open or close; which contracts, decisions and typed artefacts are superseded.

A deviation accepted without a scope change is an `architecture_waiver` under the delivery-contract §4, not a change request.

## Decisions

The live decision path is `changes.request` with the current `baseline_ref`, then a re-baseline via `projects.baseline` with that `change_id`, as the engine's `baseline_change_guard` requires (`project-wbs-baseline-registers.md` §5.3). The decision is taken by a seat other than the requester — the SRO or the Architecture Board as the affected artefact's review assigns.

Live T20 baseline state: no `project_baseline` row for project `01a249bc-6380-7de8-bf09-8367397aa880` appears in `/tmp/u3-live/data/msp.json`; the WBS work package `01a26f28-ed8e-7c0e-a1d3-5f958eeecd58` is `open` with its acceptance criteria `met: false`. Therefore the baseline approvals and any change decision are **not yet recorded**. Determination: no change has been requested, no change row exists, and no approval is claimed; the draft review is the only authority until a live baseline is taken.

A decision is never taken by the requester and never signed on the owner's behalf: the session prepares the evidence and the recommendation, and the SRO or Architecture Board records the decision. A refused baseline write (`human_only_gate` or 409) is recorded against the current baseline and routed through the change, not worked around. Once the baseline is live, an approved artefact is superseded (version +1), never rewritten.

The change control register is the live `project_register_item(kind='change')` with its impact block; the markdown plan's §5 is the rule and the template, not a substitute for the row. Because T20 has no live baseline row and no change row, the honest determination is that change control is defined and dormant: it activates on the first approved baseline, and nothing in the merged U1–U7 work has required it so far.
