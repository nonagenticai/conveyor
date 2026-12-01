# Tranche-13 execution rehearsal — private copy, 2026-11-28

**Not the execution.** This rehearsal ran on a private copy of the record, never on the shared
replay or production. It exists to prove the post-#755 path and to name what still stands in it.

## Setup

- `t13_rehearsal`: a `pg_dump`/`pg_restore` copy of the replay (`conveyor-restore`, 128 MB, 85
  projects) taken 2026-11-28 after the record's replacement; no other session writes to it.
- Fixture on the copy only: a `programme_tranche_review` for tranche 12 with `decision='continue'`
  (`01a223c0-d842-78c7-a484-9cc5cd0dfc9d`), tranche 12 set `closed`, and tranche 13 `authorised`
  with `authorisation_review_id` pointing at that review — the link the close gate requires.
- Scratch worktree `/tmp/t13-reh` at `8229f8cfd`; record binary `/tmp/conv968-bin/conveyor`;
  snapshot `/tmp/snap-13-exec`.

## Results

1. **Dry run, authorised copy:** exit 0, `T12 DRY` — the authorisation gate is the only refusal
   (the same command on the shared record exits 1 with the planned-tranche message).
2. **Factory run** (`--publish`): the pack applied — charter, seven A–D artefacts, nine documents,
   five registers, delivery contract, WBS deliverable, closure and closure review — and T12 closed
   through the gate with a distinct approver.
3. **Receipt:** `verdict: red`, 17 checks, **14 PASS / 3 FAIL** (full receipt beside this file):
   - 14 PASS: `T12-project` (closed), baseline, charter, contract, review (consistent, citing the
     delegation), waivers, PI cadence, PI plan, PI objectives, WSJF, demo credits, lessons,
     artefact standard, rework.
   - 3 FAIL, one cause: `T12-product` reports **17 open P0 `project_in_unauthorised_tranche`
     packages**; the derived `gate` check and `closed-on-red` follow from it.
4. **Exit gate:** `check-tranche-exit.py --tranche 13` exits 1, `ready: false`, `T12: red` — the
   negative control behaves.

## The cause, and what it means

`governance/conformance.json` declares the `project_in_unauthorised_tranche` rule with
`scope: "tranche"`, `severity: "P0"` and **`owner_project: "T12"`** (longstanding, since #504). The
derived register therefore assigns every closed project's unauthorised-tranche package to T12, and
`check_product_findings` counts them against T12. The 17 belong to S06b, S06c, S06d, S08, S10, S11,
S12, S13, S16, S17, S20, S21, T17, T5, T6, T7 and T8 — every closed project in tranches 5–11,
which the fixture left `planned`.

**The 17 are an artifact of the fixture, not a standing #755 debt.** The fixture closed tranche 12
and authorised tranche 13 without the earlier exits — a state the real record cannot reach. The
real sequence is the typed chain `#854 → #958 → #959 → #755`: #854 exits tranche 4 and authorises
tranche 5; #958 exits tranche 5 and authorises tranche 6; #959 exits tranche 6 and authorises
tranche 7; #755 then reviews tranches 7–12 in order. By the time the tranche-12 review — the one
that authorises tranche 13 — runs, tranches 5–11 are already closed, so their packages have
cleared along the way.

Consequence, measured: **authorising tranche 13 alone does not make T12 green, and the chain cannot
be skipped.** The rehearsal thus moves the blocker from "unknown" to "the review chain": the pack,
the close and 14 of the 17 checks are already proved on a copy.

## Hygiene

The private database is dropped after this record; the receipt and exit JSON beside this file are
its outputs. No shared record, no seed, no manifest and no journal was touched by the rehearsal.

## The rehearsal's limit — and the step-0 proof (2026-11-29)

This copy already carried the ten readiness acts, so this rehearsal never proved the step that
creates them. Production carries zero tranche-13 rows; `execution-readiness.md` proves the
production-shaped path (step 0 exits 0, four cadences, `T12 DRY`, factory closes T12, receipt
14/17 and exit `ready:false` as the structural control) on a disposable dump of the primary.
Execution begins with that step.
