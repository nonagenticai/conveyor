---
document_id: "01a275aa-2c8e-73db-9a10-cecfb24a089a"
version: 1
title: "PI plan — tranche 2 (retrospective, 2026-11-21)"
project: "P0"
unit: "tranche-2"
category: "pi-plan"
published_at: "2026-12-14T17:50:32.746250+00:00"
---

# PI plan — tranche 2 (retrospective, 2026-11-21)

Tranche 2 covers S03 (Domain and schema) and T2 (Decision ladder). Both are already delivered as
code; this increment records their programme evidence and burns down what the audit found. It is
planned now and executed now, so the plan is retrospective in the same sense as the tranche-0 and
tranche-1 sets.

## Objectives

The tranche-2 PI carries three objectives: O1 re-records S03 and closes it on its own manifest, O2 records T2's programme record and names its blocking gate `v1-t2-1`, and O3 reviews the tranche on evidence with a typed outcome.

- **O1 — S03 is re-recorded and closed on its own manifest.** Charter, Statement of Architecture
  Work, the seven Phase A–D artefacts, the delivery contract, the Phase-G review, the two expected
  outputs and the closure review all exist and are published; `acceptance/programme/S03.toml` is
  green at the closing snapshot. Its two audit findings are recorded and owned; a P1 does not block
  closure under this programme's P0-only product gate.
- **O2 — T2's programme record exists and names its blocking gate.** The same record is produced
  for T2, and its Phase-G review states that `v1-t2-1` (a generated draft attached by
  `documents.compose` with no `draft.apply` decision) blocks closure. T2 stays open; its status is
  a recorded consequence of that gate, not an omission.
- **O3 — the tranche is reviewed on evidence.** The review reads each project's manifest result at
  the closing snapshot and records a typed outcome: `continue` if both objectives are met, `pause`
  where one is blocked.

## Plan

The plan table lists the deliverables of this increment — the S03 domain-and-schema re-record, T2's decision-ladder record and the audit packages — each with its project, its WSJF inputs (business value, time criticality, risk reduction and size) and the evidence of done.

| Deliverable | Project | WSJF (BV, TC, RR, size) | Evidence of done |
|---|---|---|---|
| The domain and schema — aggregates, state machines, leases and the baseline domain migration | S03 | 8, 5, 8, 8 | `acceptance/programme/S03.toml` green; closure review published |
| The decision ladder — four rungs, the laya contract and the draft gate | T2 | 8, 8, 8, 8 | `acceptance/programme/T2.toml`; Phase-G review naming `v1-t2-1` |
| The compose gate on a generated draft (`v1-t2-1`, P0) | T2 | 8, 8, 9, 5 | a test proving `documents.compose` cannot attach a generated draft to a card |
| Publishing a refinement is a gated policy change (`v1-t2-3`, P1) | T2 | 5, 5, 7, 5 | a test proving an unapproved refinement never reaches evaluation |
| A human decision names its gate, not any approved approval (`v1-t2-6`, P1) | T2 | 5, 6, 7, 8 | a test proving an approval for another gate is refused |
| The claim-exclusivity race proves the lease arm (`v1-s03-1`, P1) | S03 | 5, 5, 6, 5 | 32 distinct principals against one live lease; exactly one grant |
| Budget code and index-claim corrections (`v1-t2-5`, `v1-s03-2`, P2) | T2, S03 | 2, 2, 2, 2 | the exact refusal code asserted; the index claim restated |

## WSJF order

1. `v1-t2-1` — 25 / 5 = **5.0** (the one defect that lets a model's output reach a card ungated)
2. `v1-t2-3` — 17 / 5 = **3.4**
3. `v1-s03-1` — 16 / 5 = **3.2**
4. S03's lifecycle re-record — 21 / 8 = **2.6**
5. `v1-t2-6` — 18 / 8 = **2.25**
6. the two P2 corrections — **3.0** as a pair, released with their owners

The ordering is deliberately not the cheapest-first order: the ungated compose path is first because
it makes a published §7.4 invariant unenforceable, and no amount of evidence work is worth anything
while that is true.

## Capacity and WIP

The work-in-progress limit is three packages: two code packages and one lifecycle record. At the
time of planning, S03's lifecycle and T2's record are the two in-flight records, and `v1-t2-1` is
the only code package in flight. The remaining four packages are queued behind it and are not
started until it lands, because each of them touches the same ladder surface.

## Evidence

The evidence for this tranche is the audit that produced the packages at `docs/evidence/rework/tranche-2/findings.json` with every quote re-verified against the tree at `7fa223b6`, the two acceptance manifests for S03 and T2, the acts record, and the gate definitions in the S03 slice plan and `docs/SPEC_V2.md` §7 and §12 T2.

- The audit that produced the packages: `docs/evidence/rework/tranche-2/findings.json`, every
  evidence quote re-verified line by line against the tree at `7fa223b6`.
- The manifests: `acceptance/programme/S03.toml`, `acceptance/programme/T2.toml`.
- The acts: `docs/evidence/rework/tranche-2/acts.md`.
- The gate definitions: `docs/plans/slices/S03-domain-schema.md`; `docs/SPEC_V2.md` §7 and §12 T2.

## Dependencies

The tranche pairs S03 (Domain and schema) and T2 (Decision ladder); both are already delivered as code, and this increment records their programme evidence and burns down what the audit found. The plan's own ordering carries the sequencing instead of a separate dependency table: the four packages behind `v1-t2-1` are queued until it lands because each touches the same ladder surface, and the two P2 corrections (`v1-t2-5`, `v1-s03-2`) are released with their owners. T2 stays open because `v1-t2-1` blocks closure, while S03 closes on its own manifest.

## Backlog refinement

The tranche-2 audit that produced the packages is `docs/evidence/rework/tranche-2/findings.json`, with every evidence quote re-verified line by line against the tree at `7fa223b6`. Its reordered backlog is the WSJF order above: `v1-t2-1` at 5.0 first because the ungated compose path leaves a published §7.4 invariant unenforceable, then `v1-t2-3` at 3.4, `v1-s03-1` at 3.2, S03's lifecycle re-record at 2.6, `v1-t2-6` at 2.25 and the two P2 corrections at 3.0 as a pair. The ordering is deliberately not cheapest-first, and the remaining four packages wait behind `v1-t2-1`.
