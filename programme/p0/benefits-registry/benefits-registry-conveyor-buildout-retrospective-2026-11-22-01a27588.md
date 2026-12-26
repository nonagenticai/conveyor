---
document_id: "01a27588-35e7-7200-ad8b-bf7c786a6df5"
version: 2
title: "Benefits Registry — conveyor buildout (reconciled 2026-12-26)"
project: "P0"
unit: ""
category: "benefits-registry"
published_at: "2026-12-14T17:30:57.044678+00:00"
---

> **A2 reconciliation (2026-12-26).** Current record (reconciled 2026-12-26): 83 projects, 18 tranches, 13 benefit profiles. The figures below describe the 2026-11-22 retrospective snapshot (48 projects, 14 tranches, 7 benefit profiles) — the superseded historical baseline, not current; the definition seed carries 75 projects, 17 tranches and 12 benefit profiles.


# Benefits Registry — conveyor buildout (reconciled 2026-12-26)

Programme-level benefits registry for the conveyor buildout, recorded under programme id
`01a1d039-0d24-7d16-ae52-4841e96ccfac` (MSP §8.3). **Current measured record (2026-12-25
snapshot, `docs/design/data/msp.json`, `generated_at` 2026-12-25T10:10:40.957342+00:00): 13
benefit profiles** — `B1`–`B12` and `B-LOOP` — with 19 benefit links, 13 transitions and 13
realisation rows, over **83 projects** across **18 tranches**. The definition seed
`seed/programme-definition.json` carries 12 benefit profiles (`B1`–`B12`) and 16 benefit links
over 75 projects and 17 tranches. The superseded historical baseline (48-project / 14-tranche /
7-profile) is kept only as history; the 2026-12-16 record stated 73 projects in 17 tranches with
13 benefit profiles.

The 12 seed profiles and the re-linked benefits map (each profile linked to a real output of a
traced project, with the baseline measured before the transition) are in
`docs/plans/benefits/benefits-map-2026-12-26.md` and
`docs/plans/architecture/a2-trace-matrix.json` `benefits`.

## Benefit profiles

The live record holds **13 benefit profiles**: `B1`–`B12` and `B-LOOP`. `B1`–`B8` carry
measured baselines from 2026-11-22 to 2026-11-27 (before their transitions); `B9`–`B12` are
registered `draft`, baselined on 2026-12-16; `B-LOOP` carries the T12 baseline of 10.0 hours
measured 2026-12-04. The 12 seed profiles are the programme definition; the live record's `B8`
is the Gemba Walk enabling benefit and collides with the seed `B8` (marketing and sales outcomes)
— the collision is recorded in `docs/plans/benefits/README.md` and resolved in the trace matrix
as `B8` (seed, M3/M4) and `B8-LIVE-GEMBA` (live, GEMBA-WALK). All profiles name the BCM as
benefit owner.

## Map

The map links each benefit to a project output, a capability, an operational outcome and a
strategic objective. The re-linked map (`docs/plans/benefits/benefits-map-2026-12-26.md`) names
the real output for every profile: the accepted WBS deliverable where one exists (`wbs:<id>`) and
the project's declared output categories (`<KEY>:<category>`) for the projects that have no WBS
deliverable yet (M3, M4, W1, M5A, C1, A1). One live link is mis-filed under `B7` (the inference
ledger, owned by T13) and is excluded from the B7 trace and routed to A4.

## Ownership

Every profile attributes its improvement to "the conveyor programme"; the benefit owner seat is
the BCM (`owner_job_key: bcm` in `seed/programme-definition.json`). The seed profile whose
`project_key` is null is `B1`; it resolves its projects through its links (T2 and T18). `B7`
names `T19` and its links also cover T19F and T20. All three are recorded in
`docs/plans/architecture/a2-trace-matrix.json`.
