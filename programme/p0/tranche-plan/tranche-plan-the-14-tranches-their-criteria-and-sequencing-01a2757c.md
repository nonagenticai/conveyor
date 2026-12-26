---
document_id: "01a2757c-c9a9-71e9-98c2-499288963244"
version: 2
title: "Tranche plan — the tranches, their criteria and sequencing (reconciled 2026-12-26)"
project: "P0"
unit: "P0"
category: "tranche-plan"
published_at: "2026-12-14T17:03:10.762461+00:00"
---

> **A2 reconciliation (2026-12-26).** Current record (reconciled 2026-12-26): 83 projects, 18 tranches, 13 benefit profiles. The figures below describe the 2026-11-22 retrospective snapshot (48 projects, 14 tranches, 7 benefit profiles) — the superseded historical baseline, not current; the definition seed carries 75 projects, 17 tranches and 12 benefit profiles.


# Tranche plan — P0 (reconciled 2026-12-26)

## Tranches

**Current measured record (2026-12-25 snapshot, `docs/design/data/msp.json`,
`generated_at` 2026-12-25T10:10:40.957342+00:00): 18 tranches (0–17)** — 2 `authorised`
(tranches 15 and 17) and 16 `closed` — over **83 projects** and **13 benefit profiles**. The
definition seed `seed/programme-definition.json` carries 17 tranches (0–16) over 75 projects.
The superseded historical baseline (48-project / 14-tranche / 7-profile) is kept only as
history; the 2026-12-16 record stated 73 projects in 17 tranches. A tranche is the unit the
programme manages and reviews together, distinct from the PI cadence that supplies the delivery
rhythm inside it. Each tranche carries its number, state, entry and exit criteria, baseline
reference and review date in the `programme_tranche` record.

## Entry and exit criteria

Tranche 1's record `01a1e9e0-d787-7f5c-b5ed-15b05f3dc531` states its entry criterion as the
tranche 0 review deciding continue and its exit criteria being met. Its exit criterion is that
every project in tranche 1 — S02, T1 and T11 — meets its acceptance with published evidence, and
that the review records continue, pause or stop. That is a measurable test, and on 2026-12-26 it
is the delivery programme's open obligation. The 2026-12-25 evidence audit records that 51 of 61
projects inside the closed tranches are not closed; the re-baseline (A3/A4) re-derives the
tranche entry and exit criteria as the capabilities delivered and the benefit transitions proven.

## Review dates

The tranche 0 review was published on 2026-11-17 at 20:00:13 (`01a1eb18-6752-72ff-9c28-cd4a94217de7`,
with a second document), and the tranche 1 authorisation followed on 2026-11-21 at 01:11:46. The
two authorised tranches (15 and 17) carry `review_at: null` in the 2026-12-25 snapshot — the live
gap is that neither has a review scheduled; this plan does not invent a date.

## Sequencing

The sequencing rule is definition before delivery: no project starts before the first tranche is
authorised, and tranche 1 was authorised only after the definition set was accepted. Within
tranche 1 the three projects S02, T1 and T11 run under their briefs, and the next tranche's
preparation is the review-and-close activity that follows. The order is enforced by the plan's
gates, not by session memory. The A3 re-derived plan replaces the tranche order with the
topological order of the typed `needs` edges.
