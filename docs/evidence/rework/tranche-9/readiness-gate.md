# Tranche-9 readiness gate — measured 2026-11-28 (re-staging slice), live chain and step 0 corrected 2026-11-29

snapshot: `/tmp/snap-9c` — 461 data files, `generated_at` `2026-11-28T19:20:49Z`, `git_sha`
`23cdd0489`, migration 110, taken from the rebuilt replay record. The branch is rebased onto
`main@491be125e`; the earlier `/tmp/snap-9` and `/tmp/snap-9b` reads, and every record id they
cite, are superseded by this slice. **The live-chain, production-gap and step-0 sections were
corrected on 2026-11-29 by the production-shaped rehearsal in `execution-rehearsal.md`; the replay
ids remain the provenance of the journals and the committed inputs.**

**Re-qualified 2026-11-29 at `cc5215257` (merge of `origin/main@47f0565c8`, migration 0114); the
section § Re-qualification at the end of this file supersedes the head, snapshot pin and gate
counts below. The live chain is re-measured there, not assumed.**

## The replay rebuild — why this slice exists

Measured at 19:11Z on the replay record `conveyor-restore` (`127.0.0.1:55458`, Postgres 18,
schema 110):

| table | measurement |
|---|---|
| `programme_tranche` | tr0–3 `closed`, **tr4 `authorised`**, tr5–13 `planned` |
| `programme_cadence` | **0** rows at `period='tranche-9'` (tr6–tr12 also 0; tr13's rows exist, written 17:06Z/19:06Z by a sibling) |
| `document` | **0** rows at `unit='tranche-9'` |
| `project` | S18 `active`, S20 `closed`, S21 `closed`; ids unchanged |
| standing delegation | document `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` published under P0 |

The record was rebuilt from a fresh production dump after the previous session staged the readiness.
Sibling sessions measured the rebuild at 17:04Z, and the container log shows the missing-table
windows at 17:03–17:05 and 17:43–17:44Z. The previous handoff (17:13:53Z) was written from a
16:03:37Z snapshot taken **before** the rebuild, so every record-side claim in it — four cadences,
two published PI documents, the plan approval, the lesson, "two reviews away" — was already stale.

The ten readiness acts were re-applied with new ids; the two PI documents were composed with the
corrected bodies and then updated to the rebuilt record's measured counts; the refinement's S21
re-estimate was corrected at version 3; the plan gate is re-approved as a `rule` under the same
standing delegation; the lesson is re-proposed on the new retro cadence. `restage.json` records
every act, the new ids and the superseded set.

| artefact | pre-rebuild id | rebuilt id |
|---|---|---|
| pi cadence | `01a222b4-5097-…` | `01a22396-79af-7b5c-b9a7-ecc0de937c88` |
| refinement cadence | `01a222b4-513e-…` | `01a22396-8467-7b25-9958-1c7632c913f4` |
| demo cadence | `01a222b4-51df-…` | `01a22396-84fe-7a01-aba8-f610889b37ec` |
| retro cadence | `01a222b4-5278-…` | `01a22396-8596-7733-a3f3-2af7f9b0062b` |
| pi-plan document | `01a222b4-5dee-…` | `01a22396-a518-7613-b481-abdafa8dbf71` |
| pi-objectives document | `01a222b4-5eb7-…` | `01a22396-a5cd-7419-b139-e399b60482bb` |
| plan approval | `01a222b4-f15c-…` | `01a22397-27d3-70d4-b29a-cc6835ddab66` |
| lesson | `01a222b5-1061-…` | `01a22397-8d3c-7b87-9f11-1243b87cee24` |

**The journal is untouched.** Its ten tranche-9 lines remain the history of the first staging, and
the journal's two `documents.compose` lines carry the pre-correction bodies. The readiness acts do
**not** reach execution through a promotion: #852 closed at 15:52Z on 2026-11-28, before the 19:20Z
restage, so it cannot carry `restage.json`. They are re-applied to the target record by execution
step 0, below, from `docs/evidence/record/inputs/tr9-exec/`.

## Content packs

```
rework-content-check: S18 content is consistent with the facts   exit=0
rework-content-check: S20 content is consistent with the facts   exit=0
rework-content-check: S21 content is consistent with the facts   exit=0
```

Commands (all at `/tmp/snap-9c/data`):

- `python3 scripts/rework-content-check.py --project S18 --content docs/evidence/rework/tranche-9/rework-content-S18.json --snapshot /tmp/snap-9c/data --wsjf 9,6,9,13 --closes false`
- `python3 scripts/rework-content-check.py --project S20 --content docs/evidence/rework/tranche-9/rework-content-S20.json --snapshot /tmp/snap-9c/data --wsjf 7,5,6,5 --closes true`
- `python3 scripts/rework-content-check.py --project S21 --content docs/evidence/rework/tranche-9/rework-content-S21.json --snapshot /tmp/snap-9c/data --wsjf 9,6,7,8 --closes false`

Each pack authors the nine documents the post-v4 class binds (the tranche-7 S16 pack is the
exemplar): `architecture-artifact`, `inception-analysis`, `architecture-analysis`,
`architecture-design`, `statement-of-architecture-work`, `user-stories`, `acceptance-criteria`,
`definition-of-ready`, `definition-of-done`. S18 (level `consistent`) and S21 (`compliant`) carry
no closure key; S20 (`compliant`) carries `closure` and `closure_review`.

### Why the nine: S20's close gate reads published documents per class category

`crates/actions/src/programme.rs::assert_mandatory_artefacts` (the `projects.close` gate) reads the
standard class's `now` + `closure` categories. The readiness report on the fixed composer lists 17
due categories for S20; the gate enforces **14 documents**, because `change-control` and
`project-baseline` are typed rows and `delivery-contract` / `compliance-review` are bound by the
Phase-G block and skipped.

The seven delivery documents are `document_authored: true` in `seed/output-standard.json`, and
`scripts/publish-artefact-bodies.py` never composes an authored row — an authored template "is
satisfied only by a written body" (`state: authored`). The pack is therefore the only source for
`inception-analysis`, `architecture-analysis`, `architecture-design`, `user-stories`,
`acceptance-criteria`, `definition-of-ready` and `definition-of-done`. Without them the close is
refused `409 closure_mandatory_artefacts_missing`, and the batch's publish-and-resume cannot clear
it.

Coverage measured on the corrected pack (14/14):

| category | source |
|---|---|
| project-brief, evidence | `meta.expected_outputs`; the factory publishes each from the pack's `project_brief_output` / `evidence_output` (`rework-project.py` step 8b) — present in all three packs |
| inception-analysis, architecture-analysis, architecture-design | pack document |
| architecture-artifact, statement-of-architecture-work | pack document |
| user-stories, acceptance-criteria, definition-of-ready, definition-of-done | pack document |
| project-wbs, project-registers | publisher composes from the record rows, on the batch's publish-and-resume path (both are non-authored templates) |
| closure-review | factory close step: it declares `meta.closure_outputs = ["closure-review"]` and publishes the review before closing |

The composer fix does not create a second published body per category: it only makes `applies()`
true for class-declared categories, and the publisher skips any category that already has a
published document (a second row needs an explicit `--republish-stale`). The pack publishes first,
so the resume pass sees those rows present and composes only what is still due.

### The S21 correction

The production-derived record carries **S21 `closed`** (the pre-rebuild replay had it `active`).
The manifest `acceptance/programme/S21.toml` pins `S21-project` `active`, and `rework-project.py`
reopens any closed project as its first act, so the rework runs and ends with S21 active — the
manifest is right, but the record's starting state and the measured package set changed:

| member | measured at `/tmp/snap-9c` | disposition |
|---|---|---|
| S18 | 4 packages: P1 `project_in_unauthorised_tranche`, `unpublished_declared_output`, `mandatory_artefacts`; P2 `wbs_absent` | the pack supplies the outputs, artefacts and WBS; the unauthorised package clears on authorisation |
| S20 | 5 packages: P0 `project_in_unauthorised_tranche`; P1 `closed_without_closure_review`, `closure_outputs_undeclared`, `unpublished_declared_output`, `mandatory_artefacts` | the pack supplies the closure review, the declared closure outputs, the outputs and artefacts; the P0 clears on authorisation |
| S21 | 5 packages: P0 `project_in_unauthorised_tranche` (P0 because the record carries S21 closed in an unauthorised tranche); P1 `closed_without_closure_review`, `closure_outputs_undeclared`, `unpublished_declared_output`, `mandatory_artefacts` | the factory's reopen clears the two closure packages before the rework; the pack supplies the outputs and artefacts; the unauthorised package clears on authorisation; no `wbs_absent` is measured for S21 on this record |

The S21 pack was corrected to that measured set (its `documents` 6–8, the Issue register rows, the
charter status, the SoAW retrospective and the Phase-G findings no longer claim eleven/four
packages or an active record), and the two published PI documents and the refinement re-estimate
were corrected to S18 4 / S20 5 / S21 5 (14 packages). The verify commands in the pack now cite
`/tmp/snap-9c/data` and `--closes false`, matching the manifest.

## S20's manifest — two changes, both recorded

1. **The pin is aligned, not weakened.** `S20-project` expected `active` while the record row was
   `closed`; it now states `closed`, which is what the factory's close step leaves behind and what
   `check_project` asserts. A failed close reddens the check.
2. **Two closure checks are added**, mirroring the closed `v1-built` exemplar S13:
   `S20-closure-outputs` and `S20-closure-gate`. The manifest now has 17 checks, all named in
   `gate_checks`.

## Record readiness (rebuilt replay, schema 110)

- Four `programme_cadence` rows at `period='tranche-9'`: `pi` `01a22396-79af-7b5c-b9a7-ecc0de937c88`
  (version 2, `awaiting_approval`), `refinement` `01a22396-8467-7b25-9958-1c7632c913f4` (version 3),
  `demo` `01a22396-84fe-7a01-aba8-f610889b37ec`, `retro` `01a22396-8596-7733-a3f3-2af7f9b0062b`.
- The `pi` row carries `meta.pi_plan` and `meta.documents`: `pi-plan`
  `01a22396-a518-7613-b481-abdafa8dbf71`, `pi-objectives` `01a22396-a5cd-7419-b139-e399b60482bb` —
  both published, P0-scoped and `unit: tranche-9`, with the corrected bodies (version 2).
- The `refinement` row carries `meta.refinement.wsjf_inputs` — S18 9/6/9/13, S20 7/5/6/5,
  S21 9/6/7/8 — matching the packs' WBS integers and the `--wsjf` each checker ran with, and the
  corrected S21 re-estimate.
- The PI-plan gate is `approved` as `kind=plan` (approval `01a22397-27d3-70d4-b29a-cc6835ddab66`)
  under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the row's state stays
  `awaiting_approval`, as tranche 7's and tranche 8's do.
- The lesson `01a22397-8d3c-7b87-9f11-1243b87cee24` is linked to the retro cadence with
  `independent_count=2`.

Reading the replay requires `SET app.current_tenant='01a1cf6d-23af-7e0e-8b07-89c8f06bafb4'`
(RLS is forced); without it every table reads empty.

## The measured register — 14 packages across the three members

Source: `scripts/rework_register.py --snapshot /tmp/snap-9c/data --out /tmp/rework9c.json` (the
same derivation the receipt's `rework` check uses). The register carries 611 packages programme-wide;
the three members' sets are S18 4, S20 5, S21 5. `project_in_unauthorised_tranche` is measured at
P0 for S20 and S21 only because both records are `closed`; for S18 it is P1.

`project_in_unauthorised_tranche` clears only on authorisation — no pack can discharge it; at
execution the tranche is `authorised`, so the package is absent from the receipt's snapshot.

## The production gap and execution step 0 (measured 2026-11-29)

Production (schema 111) carries **0** `programme_cadence` rows at `period='tranche-9'` and **0**
`document` rows at `unit='tranche-9'`: every row in the table above lives on the replay only.
`rework-batch.py` refuses such a record — `wsjf_for()` first (*"neither the tranche 9 refinement
nor the WBS has a WSJF for project S18"*), then `demo_cadence()` (*"tranche 9 has no demo cadence;
the tranche readiness step is missing"*). The 2026-11-28 rehearsal ran on the replay, which already
carried the acts, so it masked the gap.

Execution **step 0** closes it: `scripts/rework-readiness.py` (vendored byte-identical from
`issue/963-tranche-11`) re-applies the ten acts with the target record's own ids. It adopts rows a
prior attempt created (resumable through the transport's pool-timeout trap), remaps every embedded
id, passes If-Match on updates, resolves the lesson's two `rework_key` refs from a fresh snapshot,
and reads the four cadences back.

```
python3 scripts/rework-readiness.py --tranche 9 \
    --inputs docs/evidence/record/inputs/tr9-exec \
    --snapshot <fresh snapshot>/data \
    --out docs/evidence/rework/tranche-9/cadences-exec.json \
    --bin <branch-built conveyor>
```

Inputs: `docs/evidence/record/inputs/tr9-exec/` — the canonical ten slots (base metadata plus the
`_v3_update` bodies for the two documents; the `_v3` refinement with WSJF 9/6/9/13, 7/5/6/5,
9/6/7/8; the `_v2` pi meta and approval; the lesson as two card refs). Provenance is in its README.

**Audit correction (2026-11-29).** The independent audit found the refinement slot was the
`_correction` layer, whose S21 re-estimate still said 4 packages and `wbs_absent` — superseded
prose. The canonical slot is the **`_v3`** layer (5 packages: the two closure packages clear on the
factory's reopen). The WSJF inputs are identical across the layers, which is why every gate stayed
green; step 0 was re-applied to the copy on its adopt path and the record reads back the 5-package
prose. A resumed run also re-invokes `cadences.approve_plan`; the engine kept one approval row
(measured: 1).

Two defects this slice closed. **The lesson evidence:** the historical input carried
`{kind:"path"}` evidence, which `lessons.propose` refuses today (`LessonEvidenceIn` requires
`{kind: card|run, id}` to live rows); the canonical input names `mandatory_artefacts:tranche-9` and
`unpublished_declared_output:tranche-9` by `rework_key` and the driver resolves them. **The schema:**
the lane ended at 0110 while production is 111; the lane now merges main and builds 0111.

The fleet has a second variant, #961's `scripts/tranche-readiness-apply.py` (self-tested, but it
refuses a record that already carries the rows). This lane consumes #963's resumable driver
byte-identical; consolidating the two into one standard asset is a programme decision, not a third
fork.

## Authorisation — four tranche exits away

The **live** record (measured 2026-11-29) is at tr0–4 `closed`, **tr5 `authorised`** (2026-11-28
22:46+01), tr6–13 `planned`. Tranche 9 needs **four tranche exits** — tr5 (#958), tr6 (#959), tr7
and tr8 (#755's reviews and #952's lane) — before its own review can authorise it. The chain is
typed and sequential: #854 (tr4 → tr5, PR #986) → #958 (tr5 → tr6) → #959 (tr6 → tr7) → #755.
The previous handoff's "two reviews away" and the tranche-8 plan's "tr7 already authorised" both
read the pre-rebuild record and are retired.

## Batch gate — the refusal, and the rehearsal that used to be missing

```
$ python3 scripts/rework-batch.py --tranche 9 --snapshot /tmp/snap-9c/data \
    --content-dir docs/evidence/rework --journal docs/evidence/rework/batch/tranche-9.jsonl --dry-run
tranche 9 is 'planned'; only authorised/closed/in_review may be reworked
exit=1
```

The refusal is the expected precondition and is never recorded as a pass. The branch the previous
gate left unproven — "exit 0 with all three members reported DRY" — is now measured on a copy of
the snapshot whose `msp.json` has `tranches[9].state` flipped to `authorised` (the record is
untouched; a dry run writes no journal):

```
$ python3 scripts/rework-batch.py --tranche 9 --snapshot /tmp/snap-9r/data \
    --content-dir docs/evidence/rework --journal /tmp/t9-rehearsal.jsonl --dry-run
rework-batch: S18 DRY
rework-batch: S20 DRY
rework-batch: S21 DRY
{"blocked": 0, "green": 0, "red": 0}
exit=0
```

The rehearsal also proves the roster order (S18, S20, S21 — `rework-batch.py` sorts by key, not by
the refinement's WSJF order), the demo cadence lookup on the re-created row, and the `--closes`
flags the factory will run with (`--keep-active` for S18 and S21, absent for S20).

### The full execution rehearsal (2026-11-28)

The dry run proves the preflight; the execution itself was proved end to end on a **private copy**
of the rebuilt replay — a 15.8 MB dump restored into a throwaway `postgres:18` on
`127.0.0.1:55472`, with tranche 9 authorised in the copy by the shape the real chain produces (a
tranche-8 `programme_tranche_review` with decision `continue`, linked as tranche 9's
`authorisation_review_id`), and the lane's own binary (`cargo-guard` build at `2c6c80538`) as both
`PROGRAMME_RECORD_BIN` and `PROGRAMME_RECORD_LOCAL_BIN`. The real record was not written.

`execution-rehearsal.md` records the run and its findings; in short: **S18 green (16 checks), S20
green (18), S21 green (16)**, and `check-tranche-exit.py --tranche 9` exits 0 at one snapshot sha
with `ready: true` (`execution-rehearsal-exit.json`). Two traps were found and one fixed on this
branch:

- the factory's reads use the deployed SSH→kubectl transport unless `PROGRAMME_RECORD_LOCAL_BIN`
  is set; `rework-batch.py` now derives it from `PROGRAMME_RECORD_BIN` and `rework-project.py`
  binds it at import, so a replay run cannot read production while it writes the copy (the batch
  self-test asserts both the derivation and that an explicit value is never overwritten);
- a bare `authorised` state is not enough for `projects.close`: the close gate reads
  `authorisation_review_id` and requires a linked `continue` review of the tranche or its
  predecessor — S20 was refused `closure_tranche_not_authorised` at act 114 until the link
  existed. The real authorisation always carries it.

The publisher exits 1 on the non-required compliance-review / statement-of-intent / waiver
categories (`EMPTY_POINTER`: 3, 6 and 3 refusals for S18, S20, S21) while every required category
applies and the receipts stay green — the known standards defect, not a tranche-9 blocker.

## Delivery gates (at `180f8eb02`, main `19042b246` merged)

```
python3 docs/design/scripts/build-docs.py --check   -> exit 0 (613 sources, 0 failure(s))
node docs/design/scripts/check-docs.cjs             -> 12 checks passed
node docs/design/scripts/check-data.cjs             -> 465 checks passed
python3 scripts/check-evidence-ratchet.py --base origin/main -> required_absent 300 -> 300; optional_absent 149 -> 149
python3 scripts/promote-record.py --check           -> 525 entries; journal is well formed
python3 scripts/ci/board.py --contract-body …       -> the issue content contract is complete
python3 scripts/ci/board.py --dor 954 --repo …      -> the Programme, INVEST, acceptance and story contract is complete; ready
bash scripts/ci/no-private-refs.sh                  -> 8,528 tracked files clean (34 allowlisted)
git diff --check origin/main...HEAD                 -> clean (a bare `git diff --check` on a clean tree proves nothing)
```

The execution rehearsal is the gate the earlier slices lacked: on a production-shaped copy without
the readiness rows, step 0 → three `DRY` → three green receipts → `check-tranche-exit` exit 0
(`execution-rehearsal.md` § 2026-11-29).

## Corrections from the independent evaluation (superseded where noted)

- **D1 — issue contract.** #948 requires `## User story` and one DoD row per `@verify` id; the body
  carries both, and `board.py --contract-body` / `--dor 954` exit 0.
- **D2 — base.** The branch was rebased onto `main@491be125e` for this slice (the evidence ratchet
  compares the working tree against that ref; the six commits since `e9628d61a` include the
  standards evidence that keeps the required gap flat).
- **D3 — the nine documents.** Added to all three packs; the S20 coverage proof above closes the
  close-gate hole.
- **D4 — S20's closure checks.** Added, mirroring S13.
- **Q1 — S20's closure text** states the record and conditions the re-close on authorisation.
- **Q2 — S18's findings** name the measured 4 packages.
- **Q3 — S21's suite inventory** is reconciled against the tree (14 names, each a test target;
  `ladder_laya` is stale and dropped), and the `(prompt_ref, prompt_sha256)` pair is recorded as a
  design claim with no suite asserting it at this date.
- **Superseded:** the pre-rebuild correction's 4/5/4 package counts. The rebuilt record measures
  4/5/5 (14), and the packs, the PI documents and the refinement row now state that measurement.

## Open items (recorded, not this pack's to clear)

- `project_in_unauthorised_tranche:S20` is P0 and clears only on the sponsoring group's
  authorisation of tranche 9 (#755); `project_in_unauthorised_tranche:S21` is P0 for the same
  reason while the record carries S21 closed, and its severity follows the factory's reopen.
- S20's gate text still names `rbuild --gate`, retired by the owner on 2026-11-20; the replacement
  is the repository's `preflight.yml`. The text is the owner's acceptance statement and is not
  edited here.
- S18's live katas proof is issue #12's; the project stays active and its manifest pins it active.
- The record can be rebuilt again; `restage.json` and this section are the re-staging recipe, and
  a rebuild requires re-running the ten acts before any snapshot is trusted.

## Re-qualification (2026-11-29, merged main 47f0565c8)

The head is `cc5215257` (merge of `b76564724` + `origin/main@47f0565c8`; the lane now embeds
migration **0114**, matching production's 114). The rehearsal was re-run from a fresh production
dump and the full chain is green at that head — `execution-rehearsal.md` § 2026-11-29
(re-qualification) and `execution-rehearsal-exit-2026-11-29-requal.json`. The snapshot pin for the
re-qualified gates is `/tmp/t9-requal/snap-post` (post-step-0); the planned-state refusal was
measured on `/tmp/t9-requal/snap-pre`.

Gates at `cc5215257`: build-docs 703 sources/0 · check-docs 12 · check-data 466 ·
repin-manifest 444 entries/0 changed · check-evidence-ratchet 174→174 (base `origin/main`) ·
promote-record 526 entries well formed · content checks 0 ×3 (S18/S20/S21 at snap-post) ·
no-private-refs 9,109 files clean · `git diff --check origin/main...HEAD` clean · batch and
project self-tests green · planned-state dry-run exit 1 (exact refusal) · exit check 0
`ready: true`.

The live chain is unchanged: tr0–4 closed, **tr5 authorised**, tr6–13 planned; #958 (tr5 exit) is
claimed elsewhere, #959 (tr6) is blocked, then #755 and #952. Tranche 9 is four exits away and the
record carries **0** tranche-9 readiness rows — step 0 remains the first execution act.

What main's #986/#930 changed and the rehearsal exercised: the delivery contract is selected by
`kind=delivery_contract` (all three contracts PASS); the active projects' stale `closure_outputs`
meta was cleared (`closure outputs: not applicable (the project stays active)`); the publisher's
dry run skipped 9 authored rows without crashing; the snapshot sha cited the lane head.

The S20 manifest's two DoD-declared changes are unchanged at this head (`S20-project` pinned
`closed`, `closure-outputs` + `closure-gate` added); no other acceptance check was edited.

## Re-qualification at schema 116 on main@5183c30ed (2026-11-29, third slice)

This section supersedes the head, the snapshot pin, the chain statement and the gate counts above.

- **Head.** `dba2aa370` (merge of `origin/main@5183c30ed`; 0 behind at measurement).
- **Copies.** Two fresh `postgres:18` restores of a read-only production dump at schema **116**:
  `t9b-pg` (`127.0.0.1:59799`, the rehearsal copy) and `t9b-pristine` (`127.0.0.1:59802`). Record
  before any act: tr0–7 `closed`, tr8 `authorised`, tr9–13 `planned`; **0** `programme_cadence`
  rows at `period='tranche-9'`; S18 `active`, S20/S21 `closed`.
- **Binary.** `/tmp/t9b-bin/conveyor` from `dba2aa370`, sha256 `97da0d3a…`; embeds 0115 and 0116;
  `conveyor migrate` exit 0 and the copy stayed at 116.
- **Snapshot pin.** `/tmp/t9b/snap-pre` — 1134 files, `generated_at` `2026-11-29T21:15:35.923095Z`,
  manifest sha256 `a6b40015…`, `git_sha` `dba2aa370…`; `snap-fixture` and `snap-post` follow the
  fixture and step 0.
- **Step 0.** exit 0, ten acts, four cadences read back; `cadences-exec.json` re-minted with the
  ids named in `execution-rehearsal.md` § third slice.
- **Rehearsal.** planned refusal exit 1; gap proof exit 1 (`no WSJF for project S18`); dry run
  exit 0 with three `DRY`; factory exit 0 with three `RECEIPT_GREEN` (S18 16 / S20 18 / S21 16);
  exit check exit 0, every member green and fresh. The content checks are exit 0 for all three at
  `snap-post`.
- **Production gap.** Unchanged and by design: this slice never writes the live record. The live
  chain is tr8 `authorised` (tr7 `closed`) at dump time; step 0 remains the execution's first act.
- **Gates at the final head.** Recorded in the handoff and in the PR/issue evidence: static gates
  (docs/data/record/ratchet/private-refs/whitespace) and the rework self-tests re-run after this
  section and `execution-rehearsal.md` were written.

## Final re-qualification after main@d23efc0e8 (2026-11-30)

Supersedes the head and snapshot pin above.

- **Head.** `d8c421125` — merge of `origin/main@d23efc0e8`, which carries the tranche-7 review
  (#1059) and the tranche-8 live factory/exit (#1060, Rust included). The journal is a union:
  main's ten tranche-8 acts first, then the lane's ten tranche-9 acts; `promote-record.py --check`
  reads 536 entries, well formed.
- **Copies.** Fresh read-only production dump at 2026-11-30 (22.6 MB, schema **116**, the live tr8
  execution included): `t9c-pg` (`127.0.0.1:59901`) and `t9c-pristine` (`127.0.0.1:59902`). Record
  before any act: tr0–7 `closed`, tr8 `authorised`, tr9–13 `planned`; **0** `programme_cadence`
  rows at `period='tranche-9'`; S18 `active`, S20/S21 `closed`.
- **Binary.** `/tmp/t9c-bin/conveyor` rebuilt at `d8c421125`, sha256 `1d27f4e4…`; embeds 0116 and
  the #1060 catalogue; `conveyor migrate` exit 0 and the copy stayed at 116.
- **Snapshot pin.** `/tmp/t9c/snap-pre` — `git_sha` `d8c421125…`, `generated_at`
  `2026-11-29T21:45:45.496539Z`; `snap-fixture` and `snap-post` follow the fixture and step 0.
- **Step 0.** exit 0; ten acts; four cadences adopted/created and read back; one plan approval row.
  The first invocation adopted a stale lesson id from the lane's previous `--out` file (a different
  record); the state file was cleared and step 0 re-run so the lesson is genuinely proposed
  (`01a22afd-5929…`). See `execution-rehearsal.md` § final re-qualification.
- **Rehearsal.** planned refusal exit 1; gap proof exit 1; dry run exit 0 with three `DRY`; factory
  exit 0 with three `RECEIPT_GREEN` (S18 16 / S20 18 / S21 16); exit exit 0, every member green and
  fresh at `d8c421125…`; content checks exit 0 for all three at `snap-post`.
- **Production gap.** Unchanged: the live record reads tr8 `authorised`; tranche 9 becomes
  `authorised` only through #755's tranche-8 review, and step 0 remains the execution's first act.
- **Gates at the final head.** Recorded in the handoff.
