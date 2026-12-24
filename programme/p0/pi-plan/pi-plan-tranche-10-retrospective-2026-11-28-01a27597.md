---
document_id: "01a27597-a23b-7729-96d5-cfc475f07e68"
version: 1
title: "PI plan — tranche 10 (retrospective, 2026-11-28)"
project: "P0"
unit: "tranche-10"
category: "pi-plan"
published_at: "2026-12-14T17:41:45.560334+00:00"
---

# PI plan — tranche 10

## Objectives

- **O1 — S12's record is complete, its gate is met and its closure is authored.** The UI build-out is reworked against its record: charter, seven A–D artefacts, five registers, delivery contract, WBS, Phase-G review and both declared outputs. Its closure is authored in the pack because #965 (PR #973) repaired the gate's state half at `9ef678e0f` — the three happy-path-only specs, six missing an empty state, two missing a rendered refusal and the missing eval-run spec.
- **O2 — T5 is accepted, with its code named.** The kata's record is completed by its pack, its manifest states the record's measured status, and its receipt is green once #975 and #976 land (#962 landed at `8588c1edf`). The pack does not pretend to clear code.
- **O3 — the tranche's readiness is a record, not a plan.** Four cadences, two P0-scoped published PI documents with `unit: tranche-10`, a delegated plan approval and a retro lesson exist and read back on the replay record.
- **O4 — the tranche exits on evidence.** Two receipts at one snapshot sha, once #975 and #976 have landed (#962 landed at `8588c1edf`) and both closure reviews are published and their gates decided, and a green `check-tranche-exit`, so the tranche-10 review reads a measured tranche and not a claim.

## Plan

The two members are reworked by the retrospective factory against the same replay record, one pack each, in WSJF order. Readiness is written first because two tranche-scope P1 packages (`pi_cadence_missing`, `backlog_refinement_missing`) are due the moment the tranche is authorised, and every member's `pi_cadence`, `pi_plan`, `pi_objectives` and `lessons` checks read it.

S12's pack bears the nine documents, the close-gate set, its closure and its closure review; #965's repair at `9ef678e0f` met the gate's state half — the audit's three happy-path-only specs (`board`, `prompt-audit`, `eval-audit`), six specs missing an empty state, two missing a rendered refusal and the missing eval-run spec are all repaired, and screen 16 has its own `eval-run.spec.ts`. T5's pack carries the delivery contract `contract_missing` names, the nine documents and its closure; `acceptance/programme/T5.toml` must pin `closed` — the record's measured status — or `check_project` fails the pin and `closes_project` returns false.

T5's three CODE packages (`v1-p119-1`, `v1-p93-1`, `v1-w1b-3`) are not a pack's to clear; #962 landed at `8588c1edf`, #975 and #976 carry the remaining two, and the tranche exit is green only when they have landed, both closure reviews are published and both closure gates are decided. The factory refuses a `planned` tranche; the first legal run is after #755 records the tranche-9 review and authorises tranche 10.

## WSJF order

- S12 — business value 8, time criticality 7, risk reduction 6, job size 8 → (8+7+6)/8 = 2.63 (21/8).
- T5 — business value 9, time criticality 6, risk reduction 9, job size 13 → (9+6+9)/13 = 1.85 (24/13).

The order is S12, then T5. The factory's roster sorts by project key and yields the same order, so the refinement record and the factory agree here rather than being reconciled.

## Capacity and WIP

- Projects: S12, T5. Read agents max 6, build concurrency 1, live record writer 1.
- WIP limit: open batches 2, open cards per writer 1.

## Evidence

- `docs/evidence/rework-register.json` (blob `dfb01374`): S12 5 packages (1 P0, 4 P1), T5 6 (1 P0, 5 P1), and the two tranche-scope P1s.
- `/tmp/snap-10` and the two `rework-content-check.py` outputs (S12 `--wsjf 8,7,6,8 --closes true`, T5 `--wsjf 9,6,9,13 --closes true`).
- #975 and #976 for T5's remaining code packages (#962 landed at `8588c1edf`); #965 (closed 2026-11-28) for S12's spec-state gate; #755 for the authorisation.

## Dependencies

- S12 declares `needs` on S01, S02, S04, S05–S11, S17 and S18; every one is built.
- T5 declares `needs` on P0, T2, S16, S17, S18, S19 and S20; S18 and S20 are tranche 9's members, and S19's remaining lane is #31.
- The tranche waits on #755: the tranche-9 review is the tranche's entry criterion in the seed.

## Backlog refinement

The refinement record (`refinement-wsjf.json`) carries the order, the per-member re-estimate and the four integers. It is written onto the `refinement` cadence row's `meta.refinement`, which is the record `rework-batch.py::wsjf_for` returns and the value every `--wsjf` argument must match.
