# Tranche-11 readiness gate — measured 2026-11-28

snapshot: `/tmp/snap-11` — 17 data files, 987 published outputs, taken from
`issue/963-tranche-11` at `0f72a3deda00a74bbe1eaccda826e42ceff78a54`. The manifest's
`generated_at` is `2026-11-28T16:09:13.158006Z` and its sha256 is
`804baf81e4d582063062e69ecc6b8b23e1d6e5708f323cac0252c56d0807cce0`. `generated_at` is **not** the
run clock — the product derives it from the newest `updated_at` among the `documents` artefacts
(`crates/pack/src/snapshot.rs::snapshot_generated_at`), so it pins the artefact set, not the
instant. The run was made after the readiness rows and the three packs were committed.

## Content packs

```
rework-content-check: S14 content is consistent with the facts
exit=0
rework-content-check: T6 content is consistent with the facts
exit=0
rework-content-check: T8 content is consistent with the facts
exit=0
```

Commands (all at the pinned snapshot):

- `python3 scripts/rework-content-check.py --project S14 --content docs/evidence/rework/tranche-11/rework-content-S14.json --snapshot /tmp/snap-11/data --wsjf 8,7,9,8 --closes false`
- `python3 scripts/rework-content-check.py --project T6 --content docs/evidence/rework/tranche-11/rework-content-T6.json --snapshot /tmp/snap-11/data --wsjf 9,6,8,8 --closes true`
- `python3 scripts/rework-content-check.py --project T8 --content docs/evidence/rework/tranche-11/rework-content-T8.json --snapshot /tmp/snap-11/data --wsjf 8,5,7,5 --closes true`

Each pack carries the seven A–D artefacts in the standard's order, the five registers, the charter,
the Statement of Architecture Work, the delivery contract, the Phase-G review, both declared output
bodies, and the case's document set: S14 (active) carries the architecture-artifact index and the
four BDD delivery documents plus the analysis/design/SoAW documents; T6 and T8 (closed) carry the
same nine and add `closure` and `closure_review`.

## T6 and T8 — the acceptance-standard change

Both record rows are `closed` and their only linked issues (#80, #79) are closed, while
`acceptance/programme/{T6,T8}.toml` pinned `<KEY>-project` `active`. That pin failed
`verify-project.py::check_project` as P0 and made `rework-batch.py::closes_project` return false, so
an active pack could not carry the closure review each close requires.

Both pins now state `closed`, the record's measured status (the S20 precedent). Verified two ways:

- the regex read-back in `pins.json` → `T6-project pin: closed`, `T8-project pin: closed`;
- `importlib`-loaded `rework-batch.py` → `manifest_status('T6')='closed'`,
  `manifest_status('T8')='closed'`, `manifest_status('S14')='active'`; `closes_project` true for
  T6/T8 and false for S14.

A `closed` pin returns true unconditionally, so `--closes true` proves the pin, not the content. The
factory still refuses a close without `content["closure"]` and `content["closure_review"]`, which is
why both packs author them. S14 stays `active` because #29 is open; the factory takes the
`--keep-active` route for it.

## Record readiness (replay record, schema 110)

- Four `programme_cadence` rows at `period='tranche-11'`: `pi` `01a222e7-0eb9-7386-8e46-4b8f39fb8302`
  (version 2), `refinement` `01a222e7-1b99-7069-90d9-c34763ac508b` (version 2), `demo`
  `01a222e7-1c46-7ffe-94d3-983ede8ad40e`, `retro` `01a222e7-1cff-79d4-92b4-9f979eb4dd4b`.
- The `pi` row carries `meta.pi_plan` (scope S14/T6/T8, capacity, WIP limits, four objectives, nine
  dependency edges) and `meta.documents`: `pi-plan` `01a222e7-31e3-738a-a4a6-854970f4bff2`,
  `pi-objectives` `01a222e7-42de-739b-9381-6f5743287704` — both published, **P0-scoped**
  (`01a1dcb8-d24b-76de-b901-56fd56e001bc`) and `unit` `tranche-11`, read back from `outputs.js`.
- The `refinement` row carries `meta.refinement.wsjf_inputs` — S14 8/7/9/8, T6 9/6/8/8, T8 8/5/7/5 —
  matching the three packs' WBS integers and the `--wsjf` each checker ran with.
- The PI-plan gate is `approved` (approval `01a222e7-9198-7400-8633-d3542cb68347`) as a `rule`
  decision under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the `pi` row's own
  state stays `awaiting_approval`, as tranches 8 and 9 do.
- The tranche lesson `01a222e7-9249-743b-96cb-d2bd520092a2` is linked to the retro cadence with
  `independent_count=2`. **Correction (2026-11-28 evening):** that row was written by a foreign
  branch binary that accepted path-shaped evidence; `lessons.propose` on this tree requires
  `{kind: card|run, id}` refs to live rows (schema checked at `LessonEvidenceIn`, unchanged since
  the lane base). The committed lesson input now names two tranche-11 register cards by
  `rework_key` — `mandatory_artefacts:tranche-11` and `wbs_absent:tranche-11` — and
  `scripts/rework-readiness.py` resolves them to the target record's card ids from a fresh
  snapshot before proposing.
- Ten readiness acts are journaled (`docs/evidence/record/journal.jsonl`, 524 entries,
  `promote-record.py --check` green), with their inputs under `docs/evidence/record/inputs/tr11/`.
- The PI objectives document was revised once after its first publication to carry the MSP benefit
  mapping; the record holds version 2, and the input files committed here are the version-2 bodies.

The snapshot assertion in the issue's P1.1 passes:

```
python3 -c '… msp.json + outputs.js readiness assertion …'
tranche-11 readiness: ok
```

## Record durability — re-measured 2026-11-28 17:07Z

The replay copy is a **shared sandbox**, and the rows above did not survive on it. The evidence is
a before/after pair of snapshots of the same record:

- `/tmp/snap-11-base` (before, 16:02 UTC) — cadence periods `tranche-0`…`tranche-10` and
  `tranche-12`; **no `tranche-11` row**.
- `/tmp/snap-11` (after, 16:10 UTC) — all four `tranche-11` cadences, both PI documents and the
  lesson. This is the write proof for every id on this page.

Re-measured at 17:07 UTC on the same container (`conveyor-restore`, `Created` 2026-11-26,
`RestartCount=0` — it was not restarted), the `conveyor` database holds a different programme
state: tranches 0–3 `closed`, 4 `authorised`, 5–13 `planned`; cadence periods `tranche-0`…`5` plus
`tranche-13` (written 17:06 UTC by another lane). A peer lane measured the database recreated in
place at 17:04:57 UTC and now holding the **promoted production state**; none of the ids recorded
here resolves. The database inside the container was replaced after the snapshot.

The journal's `readback: copy:55458` lines describe the state at 16:05–16:07 UTC and are anchored
by the 16:10 UTC snapshot; the journal is append-only history and is **never rewritten**. The
execution session must therefore:

1. take the authorisation record it is given and verify its state (the tranche-11 row and
   S14/T6/T8's rows);
2. **re-apply the ten inputs** in `docs/evidence/record/inputs/tr11/` with
   `python3 scripts/rework-readiness.py --tranche 11 --inputs docs/evidence/record/inputs/tr11
   --out docs/evidence/rework/tranche-11/cadences-exec.json --snapshot <fresh snapshot>` — the
   actions mint **new ids**; the driver writes them to `cadences-exec.json` and never reuses the
   ids on this page. It adopts rows a prior attempt already created (resumable), passes If-Match
   on every update, and resolves the lesson's two card refs from the snapshot;
3. re-run the P1.1 assertion against the fresh snapshot, then the dry run and the factory.

The receipts at `docs/evidence/rework/{S14,T6,T8}.json` are the stale 2026-11-25 red run
(`37f99108`). The packs' `review.evidence.receipt` names the path `verify-project.py` rewrites at
execution — the delivered S06c convention, not a claim that the on-disk file is green.

## Execution preflight — merge order

`origin/main` has moved since the lane base and already differs on files this lane touches:
`docs/evidence/record/journal.jsonl` (append-only; main has one more entry) and the generated
`docs/design/docs/documents.{js,json}`. Before the fresh snapshot:

1. `git fetch origin && git rebase origin/main`.
2. Resolve `docs/evidence/record/journal.jsonl` by **union**: the header line first, then main's
   entries, then this lane's ten; never reorder or rewrite an entry. Re-run
   `python3 scripts/promote-record.py --check`.
3. Do **not** hand-merge `documents.{js,json}`; regenerate them with
   `python3 docs/design/scripts/build-docs.py`.
4. Re-run the three content checkers and the docs gates, take the fresh snapshot, and run the dry
   run — it must exit 0 with the three members `PREFLIGHTED` once #755 authorises tranche 11.

**Merge state — 2026-11-28 evening.** The lane is already merged up to `origin/main@491be125e`
(merge commit `70ed25522`): the journal union is 526 lines (525 entries, `promote-record --check`
green), `documents.{js,json}` were regenerated by `build-docs.py` (never hand-merged), and the docs
gates were re-run green on the merged tree. Execution must still repeat steps 1–4 against whatever
`origin/main` is then — the union rule and the regenerate rule stand.

## The tranche's gaps at the pinned snapshot

The live audit (`python3 scripts/audit-programme-conformance.py --snapshot /tmp/snap-11/data
--report --out /tmp/audit11`) reports 63 gaps programme-wide, **ten** of which name a tranche-11
subject. This corrects the earlier "exactly three": the control run on `origin/main@491be125e`, on
the pre-merge lane `40001f35c` and on the merged tree returns the same 63 gaps and the same ten
rows, so the count is neither a merge artefact nor lane drift. Split by what clears them:

| rule | subject | severity | cleared by |
|---|---|---|---|
| `project_in_unauthorised_tranche` | T6 (closed in a `planned` tranche) | P0 | #755's tranche-10 review, then tranche 11's authorisation |
| `project_in_unauthorised_tranche` | T8 (closed in a `planned` tranche) | P0 | the same |
| `project_in_unauthorised_tranche` | S14 (active in a `planned` tranche) | P1 | the same |
| `contract_missing` | T6, T8 | P1 | the pack's delivery contract, published by the factory |
| `mandatory_artefacts` | S14, T6, T8 | P1 | the packs' authored artefacts (the seven named categories), published by the factory |
| `unpublished_declared_output` | S14 (`project-brief`) | P1 | the pack's declared output body, published by the factory |
| `wbs_absent` | S14 | P2 | the pack's WBS document, published by the factory |

Only the three `project_in_unauthorised_tranche` rows are outside the packs' reach; the other seven
are the work the packs author and the factory publishes at execution. Neither
`pi_cadence_missing:tranche-11` nor `backlog_refinement_missing:tranche-11` appears (both fire only
for tranche 13): the four cadence rows cleared them, which is the readiness half of this gate.

The committed register at the lane base (`docs/evidence/rework-register.json`,
`main@ea03b188a`) carries 629 open packages, of which the tranche-11 subset was exactly those two
cadence packages (both `scope: tranche-11`, `owner_project: T10`). Per member the package count is
zero, but the standard's `scope.through_tranche: 8` marks the artefact packages `scheduled`; the
register's `kinds` rows at the snapshot carry the real work the packs author:

| member | declared `now` categories | missing at the snapshot | the pack's route |
|---|---|---|---|
| S14 | 17 (+ closure) | 16 (+ closure-review, not claimed while active) | published documents, baseline, registers, WBS, contract and Phase-G review |
| T6 | 17 (+ closure) | 13 | the same, plus the retrospective closure review |
| T8 | 17 (+ closure) | 15 | the same, plus the retrospective closure review |

This gap is the lesson recorded at `lesson:tranche-11:k1`: the package count is scope-filtered, so a
tranche preparation reads each project's missing list rather than the package list.

## Batch gate — the expected authorisation precondition

```
$ python3 scripts/rework-batch.py --tranche 11 --snapshot /tmp/snap-11/data \
    --content-dir docs/evidence/rework --journal docs/evidence/rework/batch/tranche-11.jsonl --dry-run
tranche 11 is 'planned'; only authorised/closed/in_review may be reworked
exit=1
```

This is the **only** refusal: `rework-batch.py::ensure_authorised` refuses a `planned` tranche
before it reads the roster or the packs. #964 prepares tranche 10; #755 records its review and
authorises tranche 11; on a fresh snapshot after that, the same command must exit 0 with all three
members `PREFLIGHTED`. Exit 0 is not claimed here — the refusal is construction's boundary, not a
readiness proof.

## Delivery gates

```
python3 docs/design/scripts/build-docs.py                -> build-docs: 598 documents -> docs/design/docs
python3 docs/design/scripts/build-docs.py --check        -> check-docs: 598 sources, 0 failure(s)
node docs/design/scripts/check-docs.cjs                  -> check-docs: 12 checks passed
node docs/design/scripts/check-data.cjs                  -> check-data: 465 checks passed
node docs/design/scripts/check-standards.cjs             -> check-standards: 1300 artefacts, 490 evidenced, 240 partial, 570 absent (exit 0)
python3 scripts/promote-record.py --check                -> 525 entries; journal is well formed
git diff --check                                         -> clean (working tree)
```

Measured on the merged tree (`70ed25522`, `origin/main` = `491be125e`) on 2026-11-28; the lane-base
counts (567 sources, 12/48/1300, 524 entries) are superseded by main's drift. `git diff --cached
--check` flags three main-carried `docs/evidence/rework/batch/tranche-7/*.log` files for a trailing
blank line — theirs, not this lane's.

## Merge-readiness — re-measured 2026-11-28 evening

- **Main merged.** `origin/main@491be125e` (9 commits since the lane base `ea03b188a`) merged into
  the lane as `70ed25522`. The only collisions were `docs/evidence/record/journal.jsonl` and the
  generated `docs/design/docs/documents.{js,json}`. The journal union is main's 516 lines plus this
  lane's ten (526 lines, 525 entries); `promote-record.py --check` is green and no existing line was
  rewritten. `documents.{js,json}` were regenerated, never hand-merged.
- **Gates at the merged tree.** build-docs --check 598/0; check-docs 12; check-data 465;
  check-standards 1300 (exit 0); the three content checkers exit 0; the dry run still refuses with
  exactly `tranche 11 is 'planned'; only authorised/closed/in_review may be reworked` (exit 1, no
  journal written); the audit reports 63 gaps, ten of them tranche-11 (see the corrected table).
- **Authorisation re-measured.** #755 records only the tranche-3 review; its last substantive
  comment (2026-11-28 15:47Z) names the live chain #854 → #958 → #959 → #755 and records that
  tranche 7 is not authorised. #963's last comment (17:41Z) records the factory refusal. Nothing
  authorises tranche 11; no session may write the sponsoring group's decision.
- **Record re-measured** on `conveyor-restore` (DB `conveyor`, `127.0.0.1:55458`): tranches 0–3
  `closed`, 4 `authorised`, 10–13 `planned` (T11 `authorised_at=null`); the four tranche-11 cadence
  rows are absent. Other lanes wrote at 17:06–17:08Z. The re-apply step with new ids
  (`cadences-exec.json`) stands for execution.
- **The trigger is unchanged:** #755 records the tranche-10 review and authorises tranche 11; then
  execution verifies the authorisation record, re-applies the ten inputs, takes a fresh snapshot,
  runs the dry run to exit 0 with three `PREFLIGHTED`, and runs the factory with `--publish`.

## Readiness re-apply — rehearsed 2026-11-28 evening

`scripts/rework-readiness.py` now carries execution step 0 as code: it lists what the record
already carries (cadence rows by kind, the PI documents by title/category/unit), adopts it so a run
interrupted by the known pool-timeout trap resumes instead of duplicating, creates the missing
cadences, composes the missing documents, rewrites the ids embedded in the pi-meta,
refinement-meta, approval and lesson payloads, passes If-Match on every update, resolves the
lesson's two card refs from a fresh snapshot, and reads the four cadences back.

Rehearsed on the current generation of the shared sandbox copy (`conveyor-restore`, DB `conveyor`,
`127.0.0.1:55458`), the record the durability section says no longer carries this preparation:

- Ten acts green; the rows minted for the sandbox are `pi` `01a223c2-6d18-74f3-9552-143e7112f535`,
  `refinement` `01a223c2-6d58-714b-af7f-f736be1d9bd8`, `demo` `01a223c2-6d98-7827-bd6c-248281018981`,
  `retro` `01a223c2-6dd3-75ea-aa66-a236bdaa4489`, documents
  `01a223c2-6e18-76af-83c8-8135dec3d7a2` / `01a223c2-6e70-735c-8db9-8b7132d367aa`, lesson
  `01a223c5-6940-7728-bd32-e1605ff9e299`.
- A fresh snapshot of that copy (`/tmp/snap-11-exec`, manifest sha256 `598cc678…`, 465 data files
  plus `docs/outputs.js`) passes the issue's own P1.1 assertion: `tranche-11 readiness: ok`.
- These ids are the **sandbox's**, not execution's. Execution runs the same command against its
  authorisation record and records its own ids in `cadences-exec.json`.

The authorisation half was rehearsed separately: a `/tmp` copy of the preparation snapshot with
**only** the tranche-11 state flipped to `authorised` (`/tmp/snap-11-auth`, marked
`fixture_authorisation: true`) makes `rework-batch.py --tranche 11 … --dry-run` exit 0 and schedule
all three members. The unmodified snapshot still exits 1 with exactly the planned-tranche refusal,
so the refusal is the only difference between the prepared lane and execution. The fixture is a
rehearsal, not a programme decision, and no review row was written anywhere.

**The publish half is transport-bound.** `rework-project.py` reads through the deployed engine
(the SSH transport, `CONVEYOR_SSH_KEY`/`CONVEYOR_HOST`); only branch-only actions take
`PROGRAMME_RECORD_BIN`. A copy-based `--publish` rehearsal therefore cannot be faithful. Attempted
at the fresh snapshot anyway: the driver passed its own pre-write content gate for all three
packs, then blocked every member on `architecture.board_list` with exactly
`CONVEYOR_SSH_KEY is required for the real transport` — an instrument gap, no write and no
receipt. Execution runs the factory from the deployed transport, exactly as #854's live runs do.

## Merge-readiness — re-measured 2026-11-29

- **Main merged.** `origin/main@19042b246` (7 commits since `491be125e`: four registry refreshes,
  the eval-instrument-digest migration `0111`, the chooser queue, the 4-lane cap) merged into the
  lane as `05105bdde` from tip `ddb938f75`. `git merge-tree` predicted and the merge confirmed
  exactly two files changed on both sides: the generated `docs/design/docs/documents.{js,json}`.
  They were **regenerated** with `build-docs.py` and never hand-merged; the regeneration produced
  no delta beyond the automatic union, and `build-docs.py --check` is green afterwards, which is
  the proof that the committed projection is the sources' fixed point.
- **The journal union was vacuous, not skipped.** Main did not touch
  `docs/evidence/record/journal.jsonl` since the merge-base `491be125e`; the union rule (header,
  main's entries, then this lane's ten) still stands for any later merge that does.
  `promote-record.py --check` is green at **525 entries**, no line rewritten.
- **Merge, not rebase — a recorded deviation from the preflight above.** The lane already carries
  merge commit `70ed25522`; a rebase would rewrite the history the two 2026-11-28 snapshots cite.
  Execution must still repeat preflight steps 1–4 against whatever `origin/main` is then.
- **Gates at the merged tree (`05105bdde`), measured this run:**
  `build-docs.py --check` 598 sources / 0 failures; `check-docs.cjs` 12; `check-data.cjs` 465;
  `check-standards.cjs` 1300 artefacts (490 evidenced, 240 partial, 570 absent), exit 0;
  the three content checkers exit 0 at `/tmp/snap-11`; `git diff --check` clean. The page rebuild
  this section itself requires is re-checked before each commit that carries it:
  `build-docs.py --check` 598/0, `check-docs.cjs` 12, `check-standards.cjs` 1300, all exit 0.
- **Pinned snapshot, deliberately.** The content checkers and the audit run at `/tmp/snap-11`,
  the 2026-11-28 snapshot the preparation was validated on. The record's *current* state is
  measured directly (below); a fresh snapshot is execution's re-pin, because the shared copy no
  longer carries the tranche-11 cadences until step 0 re-applies them — a fresh snapshot today
  would red the P1.1 assertion for a reason that is already known and scheduled, not a regression.
- **The dry run is still the pre-authorisation refusal**, not the execution gate:
  ```
  $ python3 scripts/rework-batch.py --tranche 11 --snapshot /tmp/snap-11/data \
      --content-dir docs/evidence/rework --journal docs/evidence/rework/batch/tranche-11.jsonl --dry-run
  tranche 11 is 'planned'; only authorised/closed/in_review may be reworked
  exit=1
  ```
  No journal was written. Exit 0 with three `PREFLIGHTED` remains the post-authorisation gate.
- **Audit unchanged.** `--report --out /tmp/audit11` (never into the repo) reports **63 gaps**,
  the same ten naming a tranche-11 subject (the table above: three `project_in_unauthorised_tranche`
  — T6 P0, T8 P0, S14 P1 — and the seven pack-dischargeable rows for T6/T8/S14). The committed
  `docs/evidence/conformance-gap-register.{json,md}` were byte-identical after the run
  (`git hash-object` `a05f0af9…` / `40f100f1…`); the `--out` trap did not fire.
- **Authorisation re-measured 2026-11-29 06:2xZ — unchanged.** The record (`conveyor-restore`,
  DB `conveyor`, `127.0.0.1:55458`) holds tranches 10–13 `planned` with `authorised_at=null`
  (tranche 4 is the newest authorised, 2026-11-28T12:46:24Z). #755 is open and carries only the
  tranche-3 review (last substantive comment 2026-11-28T15:47Z). The chain has not advanced:
  #854's PR #986 is open (last updated 2026-11-28T22:00Z), and no `issue/958-*` or `issue/959-*`
  branch exists. Nothing authorises tranche 11; no session may write the sponsoring group's
  decision.
- **Execution preconditions, named exactly** (from the estate machine table and
  `scripts/programme-record.py`):
  `CONVEYOR_SSH_KEY=~/.ssh/strato-vps`, `CONVEYOR_HOST=admin@100.81.177.99`, `TENANT=nonagentic`
  for the deployed transport the factory's publish half needs. The branch binary
  (`PROGRAMME_RECORD_BIN`) covers the branch-only actions (readiness re-apply, snapshots).
- **Two main-side conventions the execution PR must satisfy** (new since the packs were authored):
  the `.github/pull_request_template.md` **Ratchet delta** row — a `docs/design/data/standards.js`
  change must state its due-absent count before → after — and the 4-lane cap / 12-24-48 h idle
  ladder in `docs/plans/03-DELIVERY.md`. The packs themselves are unaffected; the gates above are
  the same ones the PR runs.
- **The trigger is unchanged:** #755 records the tranche-10 review and authorises tranche 11; then
  execution verifies the authorisation record, re-applies the ten inputs
  (`scripts/rework-readiness.py`), takes a fresh snapshot, runs the dry run to exit 0 with three
  `PREFLIGHTED`, and runs the factory with `--publish` from the deployed transport.

## Merge-readiness — re-measured 2026-11-29 (second)

- **Main merged again.** `origin/main@9be99bc9c` (10 commits since `19042b246`: #854's tranche-4
  exit `7f3a0e416` — PR #986, tranche 5 authorised; the lane-cap withdrawal `d0e3e8727` (#994);
  the work-package spec (#960/#999, migration 0112); the kata tenant (#988, migration 0113); the
  readiness summary (#979)) merged into the lane as **`bf056b893`**. The overlap probe named
  exactly three files changed on both sides: `docs/evidence/record/journal.jsonl` and the
  generated `docs/design/docs/documents.{js,json}`.
- **The journal union was not vacuous this time.** Main appended one entry since the last merge —
  `tranches.review`, natural key `tranche-review:4` — so the union is main's 517 lines plus this
  lane's ten (**527 lines, 526 entries**; no natural key duplicated). `promote-record.py --check`
  is green and no existing line was rewritten.
- **Documents regenerated.** `documents.{js,json}` were regenerated with `build-docs.py` (**688
  documents**, up from 598); `build-docs.py --check` is green afterwards (688 sources, 0
  failures) — the committed projection is the sources' fixed point.
- **Gates at the merged tree, measured this run.** `check-docs.cjs` 12; `check-data.cjs` **49**
  (main rewrote the script, +79 lines, so the count is not comparable with the earlier 465);
  `check-standards.cjs` **1370 artefacts** (707 evidenced, 232 partial, 431 absent), exit 0; the
  three content checkers exit 0 at `/tmp/snap-11`; `promote-record.py --check` 526 entries;
  `git diff --check` clean.
- **Dry runs.** Unmodified snapshot: exit 1, exactly `tranche 11 is 'planned'; only
  authorised/closed/in_review may be reworked`, no journal written. Fixture-authorised
  `/tmp/snap-11-auth` (its `msp.json` tranche-11 row carries `meta.fixture_authorisation: true` —
  a rehearsal, not a decision): exit 0, three members `DRY` (S14, T6, T8), summary
  `{"blocked": 0, "green": 0, "red": 0}`, tree clean. (`PREFLIGHTED` is the journal state of a
  real run; a dry run writes nothing.)
- **Audit.** `--report --out /tmp/audit11` reports **64 gaps** (P0 8 / P1 50 / P2 6), the same
  **ten** naming a tranche-11 subject (the table above, unchanged). The +1 over the earlier 63 is
  main-side data: re-running the audit against the pre-merge `output-standard.json` returns the
  identical 64-gap set, so the standard change is not the cause and no tranche-11 row moved. The
  committed `conformance-gap-register.{json,md}` were byte-identical after the run
  (`72a5e7b2…` / `4fe07597…`); the `--out` trap did not fire.
- **Issue contract at the new checker.** `board.py --repo nonagenticai/conveyor --contract 963`
  and `--dor 963` both exit 0 (the new `issue_contract.py` derives `readiness_summary` and counts
  DoD evidence cells; the body passes unchanged).
- **Instrument deltas and what execution inherits.**
  - `verify-project.py::check_contract` now selects a live contract **with
    `kind='delivery_contract'`**, so the SoAW can no longer pass as the delivery contract.
    `rework-project.py` requests the contract with that kind (`rework-project.py:934`) and the
    three packs' `delivery_contract` bodies carry `commitments`/`compliance`/`approval`; the
    receipt check therefore reads the row the factory writes. No pack edit.
  - `rework-project.py` now clears a stale `closure_outputs` declaration on a project that stays
    active (the S14 `--keep-active` route) and handles the dry-run supersede placeholder
    (`DryValue`) that previously crashed a preflight.
  - `publish-artefact-bodies.py` skips authored rows in its dry run instead of crashing on the
    missing `_summary`.
  - `rework-batch.py` falls back to the lane head when a snapshot's `git_sha` is `unknown`;
    `snapshot-live.sh` already passes `--git-sha`, so execution's receipts cite its head.
  - Migrations **0112/0113** put main at schema **113**; the replay copies are at 110. Execution
    migrates its record forward (the branch binary's runtime migrator) before the readiness
    re-apply.
- **Lane cap — correcting the previous section.** `docs/plans/03-DELIVERY.md` (main `d0e3e8727`,
  #994) **withdrew the four-lane cap**; the 12/24/48 h idle ladder remains as a report, not a
  refusal. The bullet above that names a "4-lane cap" is superseded.
- **Chain re-measured 2026-11-29 12:2xZ.** #854 merged (`7f3a0e416`, PR #986) — tranche 5
  `authorised`; #958 is claimed by its own session with branch `issue/958-tranche-5` @
  `6d6a96c1b`; #959 is open, `status:blocked`, with no branch. Tranche 11 remains the last link
  (#958 → #959 → #755 slice 1 (tranche 7) → #952 (tranche 8) → #954 (tranche 9) → tranche 10
  authorised → #964 → **#963**). Nothing authorises tranche 11; no session may write the
  sponsoring group's decision.
- **The trigger is unchanged:** #755 records the tranche-10 review and authorises tranche 11;
  execution then verifies the authorisation record, re-applies the ten inputs with
  `scripts/rework-readiness.py` (new ids, `cadences-exec.json`), takes a fresh snapshot, runs the
  dry run, and runs the factory with `--publish` from the deployed transport
  (`CONVEYOR_SSH_KEY=~/.ssh/strato-vps`, `CONVEYOR_HOST=admin@100.81.177.99`,
  `TENANT=nonagentic`).

## Merge-readiness — re-measured 2026-11-29 (third): tranche 8 is authorised

- **Main merged.** `origin/main@5183c30ed` (24 commits since the lane's last merge at
  `9be99bc9c`) merged as `42a5cc68b`; conflict-free, tree clean.
- **Journal.** main's `docs/evidence/record/journal.jsonl` is the superset; taking its side loses
  nothing. `scripts/promote-record.py --check` is green at **526 entries**, and the ten
  tranche-11 readiness rows are present verbatim — the four cadences
  (`cadence:tranche-11/pi|refinement|demo|retro`), their two `meta` updates, the two PI
  documents, `pi-plan:tranche-11` and `lesson:tranche-11:k1`. The lane's own journal file
  predates their promotion to main. The journal's `tranches.review` rows are `:3` and `:4` only
  because the tranche-5 and tranche-6 reviews were **live acts**, not replay entries.
- **Documents.** `docs/design/scripts/build-docs.py` regenerated
  `docs/design/docs/documents.{js,json}` byte-for-byte unchanged; `--check` green.
- **Gates at `42a5cc68b`, all measured this run:** `build-docs.py --check` 726 sources / 0
  failures; `check-docs.cjs` 12 checks; `check-data.cjs` 49; `check-standards.cjs` 1370
  artefacts (749 evidenced, 223 partial, 398 absent); the three content checkers exit 0 at
  `/tmp/snap-11` (S14 `8,7,9,8 --closes false`; T6 `9,6,8,8`; T8 `8,5,7,5`); `git diff --check`
  clean.
- **Chain measured 2026-11-29T21:15Z.** Live record: tranches 0–7 `closed`, **8
  `authorised`**, 9–13 `planned`. #958 (PR #1036) and #959 (PR #1040) merged; #952 (tranche 8)
  is the live link, held by its session. Tranche 11 stays `planned`; execution is blocked on
  #755 recording the tranche-10 review and authorising tranche 11 — no session may write that
  decision.
- **The trigger is unchanged:** the paragraph above.

## Execution — 2026-11-30 (tranche 11 authorised 09:10Z)

- **Authorisation verified.** Live `programme_tranche` 11 `authorised` at 2026-11-30T09:10:51+01
  by review `01a22b81-b988-7e56-9e59-663baf15b359`; tranche 10 `closed`, 12 `planned`.
- **Readiness re-applied to the live record.** `scripts/rework-readiness.py --tranche 11` minted
  four cadences (`01a22b97-0a26|1085|16da|1d37`), composed both PI documents
  (`01a22b97-2855|35b5`), applied both `meta` updates and the lesson (`01a22b97-74c7`); the plan
  approval row was adopted `awaiting_approval`. The id map is `cadences-exec.json`. The P1.1
  assertion on the post-readiness snapshot `/tmp/963-snap-exec` prints **`tranche-11 readiness:
  ok`**.
- **Factory `--publish`.** Dry run: three `DRY`. Publish: S14 green; T6 and T8 **closed** with
  every closure check green, receipts red on four P1 audit packages — `v1-p91-1`, `v1-p93-2`,
  `v1-u5-merge-gate-quorum` (T6) and `v1-w3c-4` (T8).
- **The four findings discharged.** `v1-u5-merge-gate-quorum` was real: `request_gate` now reads
  the gate's `approval_policy` row for its quorum (commit `7bfe5b9e1`, test
  `the_merge_gate_quorum_comes_from_the_tenant_policy_row`). The other three are stale against
  code already on main: the development cycle is the `development_projects.*` family (#80,
  `000941941`) with the two required refusals tested, and T8's memory gate is `lesson.rs` (#79,
  `57d8ef8fe`) with its four acceptance tests. Measured binaries: `development_project` **18
  passed**, `lessons` **12 passed**; receipts re-rendered green at a fresh post-factory record.
- **Exit.** `check-tranche-exit.py --tranche 11 --snapshot /tmp/963-snap-exit/data --json-out
  docs/evidence/rework/tranche-11/tranche-exit.json` → **exit 0, `ready: true`**; S14/T6/T8 each
  16 checks green at the snapshot's `git_sha` `4115873f4`.
- **The review is not this lane's act.** Tranche 11's review — continue/pause/stop and the
  authorisation of tranche 12 — is the sponsoring group's decision, recorded on the live record;
  this lane prepares the exit evidence and stops at it.
