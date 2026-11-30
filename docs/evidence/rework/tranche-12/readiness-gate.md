# Tranche-12 readiness gate — measured 2026-11-28

snapshot: `/tmp/snap-12` — 17 data files, 987 published outputs, taken from the replay record at
`2026-11-28T16:10:15Z` while the branch was at `16c4c7cd3f6166a66c87b8f0eb1ae7f57202889b`. The
manifest's `generated_at` is **not** the run clock — the product derives it from the newest
`updated_at` among the `documents` artefacts
(`crates/pack/src/snapshot.rs::snapshot_generated_at`), so it pins the artefact set. The snapshot
is the **record** measurement; the pack is repo content checked against it, so the pack may move
to a later branch head while this snapshot's `git_sha` stays `16c4c7cd3`.

## Content pack

```
rework-content-check: T15 content is consistent with the facts
exit=0
```

Command (at the pinned snapshot):

- `python3 scripts/rework-content-check.py --project T15 --content docs/evidence/rework/tranche-12/rework-content-T15.json --snapshot /tmp/snap-12/data --wsjf 8,5,8,8 --closes true`

The pack carries the seven A–D artefacts in the standard's order, the five registers, the charter,
the Statement of Architecture Work, the delivery contract (with its change-control clause), the
Phase-G review, both declared output bodies, the closure and the closure review, and the nine
authored category documents below. T15 is closed, so `--closes true`; the content checker proves
the pack's content, not the pin.

## The v4 authored document set — why nine documents

Standards **v4** (`seed/output-standard.json`) binds T15's class (`track: v2`) to 17 `now`
categories plus `closure-review`. `projects.close → assert_mandatory_artefacts` refuses
`closure_mandatory_artefacts_missing` for every category with no **published** document, except
`delivery-contract` and `compliance-review` (Phase G binds them), `project-baseline` (a baseline
row) and `change-control` (a register row). The close therefore needs fourteen published
documents: project-brief, evidence, inception-analysis, architecture-analysis, architecture-design,
architecture-artifact, statement-of-architecture-work, project-wbs, project-registers,
user-stories, acceptance-criteria, definition-of-ready, definition-of-done and closure-review.

The content checker does **not** require the four delivery documents or the four analysis/design
documents, so a pack can pass preflight and still be refused at the close. The tranche-9 packs
(#954) were corrected for exactly this on 2026-11-28; tranche 7, 8 and 10 packs carry the same
nine. T15's pack now authors, in `documents`:

| category | required headings (v4 template) |
|---|---|
| `architecture-artifact` | Metadata · Entries · Links · Document |
| `inception-analysis` | Current state · Reuse sources · Build vs reuse · Risks |
| `architecture-analysis` | Current state · Options considered · Risks · Dependency map |
| `architecture-design` | Context and boundary · Aggregates, tables and actions · Decisions · Acceptance · Architecture artefacts |
| `statement-of-architecture-work` | Assignment · Scope · Responsibilities · Acceptance criteria · Contract |
| `user-stories` | Personas · Stories · Scenarios · Verify |
| `acceptance-criteria` | Scenarios · Verify commands · Results · Status |
| `definition-of-ready` | Independent · Negotiable · Valuable · Estimable · Small · Testable · Dependencies |
| `definition-of-done` | Acceptance criteria · Evidence at completion · Repo gate · Merge and closure |

The remaining close-gate categories come from the factory: project-brief and evidence are the two
declared output bodies; project-wbs and project-registers are the artefact-repair publications
read from the WBS and register rows; closure-review is composed from the pack's `closure_review`;
and change-control is the execution change request the WBS acceptance opens.

## T15's pin and gate text — the one acceptance-standard change

T15's record row is `closed` (measured `built`, `closure_outputs` `[closure-review]`) while
`acceptance/programme/T15.toml` pinned `T15-project` `active` and its gate text said "T15 is NOT
built". The pin failed `verify-project.py::check_project` as P0 and made
`rework-batch.py::closes_project` return false; the text is not machine-read, but it contradicted
the record and the published closure review.

The manifest now pins `closed`, and the gate text states the delivered acceptance, cites PR #666
(merge `a2ef9194eb2c`) and the published closure review `01a2121b-2e58-7407-84a3-3329dc2c1a8c`.
Verified two ways:

- `python3 -c '<T15-project regex>'` → `T15 manifest: closed, gate text reconciled`
- the record row `01a1d039-0d37-7f20-9959-979c31daeb5e` reads `closed`, `meta.measured_status
  built`, `meta.closure_outputs ["closure-review"]`.

This is the unit's **only** acceptance-standard change; the change-control disposition is the
delivery contract's `change_control` clause, and no other baseline, contract or manifest changes.

**Independent-review note (2026-11-28T19:30Z).** A fresh deep audit at `91044cf9e` accepted the
change as documented and an advance over the pin, not a relaxation, and flagged the separation-of-
duties issue: the lane that edits a pin must not be its only certifier. The external anchors are
measured, not asserted — PR #666 merged `2026-11-24T14:27:42Z` at `a2ef9194eb2c`; the record row
`01a1d039-0d37-…` reads `closed`, `measured_status built`, `closure_outputs ["closure-review"]`; and
the published closure review `01a2121b-2e58-7407-84a3-3329dc2c1a8c` (category `closure-review`,
published 2026-11-25T09:48:26Z) exists. The owner's signature on #961's open question 2 remains
outstanding and is not claimed here.

The factory composes a **retrospective** closure review from the pack (the dedupe key is the word
"retrospective" in the title); the existing published closure review stays as the historical
authored record. Both are published, the newest is the pack's restatement, and nothing is deleted.

## Record readiness at the preparation snapshot

These rows are present in `/tmp/snap-12/data` (the 16:10Z snapshot):

- Four `programme_cadence` rows at `period='tranche-12'`: `pi` `01a222e1-ece8-74d3-aa15-b2dd57f9be5f`,
  `refinement` `01a222e1-edb2-797f-9d93-80964422b34f`, `demo` `01a222e1-ee63-742d-a9ad-95624a5f87ea`,
  `retro` `01a222e1-ef0d-7bf9-8480-a0f4a64133ee`.
- The `pi` row (version 3) carries `meta.pi_plan` (scope T15, capacity, WIP limits, objectives O1–O3,
  the refinement cadence link and T15's three delivered dependency edges) and `meta.documents`:
  `pi-plan` `01a222e2-4939-767c-9536-4ca371526284`, `pi-objectives`
  `01a222e2-2b3e-72a8-b886-45d213dc0768` — both published, **P0-scoped**
  (`01a1dcb8-d24b-76de-b901-56fd56e001bc`) and `unit` `tranche-12`, carried by the snapshot's
  `outputs.js` with published paths.
- The `refinement` row (version 3) carries `meta.refinement.wsjf_inputs` — T15 8/5/8/8 — matching
  the pack's WBS integers and the `--wsjf` the checker ran with.
- The PI-plan gate is `approved` (approval `01a222e2-a316-723c-afae-0fdde7df187a`) as a `rule`
  decision under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the `pi` row's own
  state stays `awaiting_approval`, as tranches 8 and 9 do.
- The tranche lesson `01a222e2-d4e6-76fe-a524-32355e0e920d` is linked to the retro cadence with
  `finding_key k1` and two **card** refs — the T15 delivery card
  `01a1d3e7-b34b-7ba6-b2a1-8db7796effa2` and the T15 artefact-gap card
  `01a20ecc-c417-7f7d-b801-1e4f070a3d77`; the statement records the measured manifest trap.
  **Corrected 2026-11-28:** the committed input carried path evidence (`{kind: "path", value}`),
  which `lessons.propose` refuses at HEAD (`LessonEvidenceIn` requires `{kind, id}` resolved to a
  live card or run), so the step-0 act would have failed 422. The two cards above were proved on
  the private rehearsal record (`independent_count 2`).
- Ten readiness acts are journaled (`docs/evidence/record/journal.jsonl` — **525 lines = one
  schema header + 524 acts** at the preparation head; after the `origin/main` merge at
  `329fbea78` the journal is **526 lines = one schema header + 525 acts**, and
  `promote-record.py --check` reads 525 entries), with their inputs under
  `docs/evidence/record/inputs/tr12/`.
- The two PI documents were composed with the title "Pi Plan"/"Pi Objectives" and corrected in place
  by `documents.update` (same ids, version 2) to the house title, then their bodies were corrected
  (version 3) to the baseline's 3-package count; the inputs, the mirrors and the journal carry the
  final title and body. The unit was unchanged.

## Record loss — measured, and the execution step 0

**The shared replay was recreated in place after this snapshot, so none of the ten readiness rows
is live today.** Measured independently by the tranche-11 lane and re-measured here:

- `/tmp/snap-12` (16:10:15Z) carries the four cadence rows, the two PI documents, the plan approval
  and the lesson above; the three executable DoD rows (P1.1, P2.1, P2.2) pass against it.
- The `conveyor` database in `conveyor-restore` (`127.0.0.1:55458`) was recreated in place at
  `2026-11-28T17:04:57Z` holding the promoted production state: tranches 0–3 `closed`, 4
  `authorised`, 5–13 `planned`; 29 cadence rows (tranches 0–5 and 13) and **no** tranche-6…12 rows.
  A tranche-13 cadence was written into it at 17:06:52Z. None of the recorded ids resolves in any
  of the container's 1,494 databases.
- The recreated record **does** still carry T15's published documents — brief `01a1e008-4866-…`,
  inception analysis `01a1ee5f-51f8-…`, design `01a1ee5f-5b42-…`, closure review `01a2121b-2e58-…`
  — and the published delegation `01a1ff1f-e4ba-…`, so the pack's citations and the Phase-G
  review's delegation stay valid. Only the ten preparation acts are gone.

**Execution step 0** (before any fresh snapshot): apply the ten committed inputs under
`docs/evidence/record/inputs/tr12/` to the **production record in which #1044's tranche-11 review
and tranche-12 authorisation are readable**, read at execution time through the deployed transport.
This is the record #964's tranche-10 factory wrote and #1043 reviewed; #963 follows the same recipe.
The committed journal carries the staging tr3 `tranches.review`/`tranches.authorise` acts, which
must never be replayed; step 0 uses `scripts/rework-readiness.py`, not a journal replay.

Read each act back and record the **new ids** in
`docs/evidence/rework/tranche-12/cadences-exec.json`. Never reuse the old ids. The mechanism matters:
`promote-record.py --apply` remaps embedded staging ids in the cadence metas (`map_ids`) and
overrides `cadence_id` for `approve_plan`/`lessons.propose`; a raw re-application through the binary
must substitute them by hand. The four id-bearing inputs are:

| input | ids it embeds |
|---|---|
| `cadence_tranche-12_pi_meta.json` | its own id, the refinement `cadence_id`, the two PI `documents` ids |
| `cadence_tranche-12_refinement_meta.json` | its own id |
| `lesson_tranche-12_k1.json` | the retro `cadence_id` |
| `pi-plan_tranche-12.json` | the pi `cadence_id` |

Never rewrite the seed/programme/tranche/delegation ids (`01a1dcb8…`, `01a1d039…`, `01a1e9e1…`,
`01a1ff1f…`), and replay **ten entries**, never the whole journal. Update the PI meta's `documents`
array with the new PI output ids, re-run this gate's P1.1 assertion against the new snapshot, and
assert the lineage reads tranche 11 `closed` and tranche 12 `authorised` with a non-null
`authorisation_review_id`.

`scripts/rework-readiness.py` is the live driver (used by #954's and #964's executions): it adopts
rows the record already carries, creates the missing cadences, composes the PI documents, substitutes
every minted id (pi/refinement/demo/retro, the two PI documents, the `cadence_id` in the approve and
lesson payloads) and writes the mapping to `--out`. It is resumable — a 412 on the pi cadence after
its create is adopted on the next pass. Its dry-run over this lane's inputs was proved on
2026-11-30 (all ten acts construct). The command step 2 should use is:

```bash
python3 scripts/rework-readiness.py --tranche 12 \
  --inputs docs/evidence/record/inputs/tr12 \
  --snapshot /tmp/tr12-live/snap-pre \
  --bin /tmp/tr12-live/bin.sh \
  --out docs/evidence/rework/tranche-12/cadences-exec.json
```

The older `scripts/tranche-readiness-apply.py` remains the private-copy fallback; it was
`--self-test`ed and re-proved on a fresh private record (ten acts applied, `script-applied
readiness: ok`).

**Live transport, proved 2026-11-30T09:45Z.** `set -a; . /tmp/conv-deliver/env.local; set +a`
(0600), `PROGRAMME_RECORD_BIN=/tmp/conv-deliver/conveyor`, `SNAPSHOT_DATABASE_URL=$DATABASE_URL`,
`TENANT=nonagentic`, `APP_KEY=conveyor`; the tunnel `127.0.0.1:55440` to the primary is up. A
read-only `scripts/snapshot-live.sh /tmp/tr12-live/snap-probe` wrote **1,410 files** (17 data
files), manifest `432655c2…`, `generated_at 2026-11-30T09:08:09Z`. Against that live snapshot the
T15 content check exits 0 and the dry run exits 1 with exactly the planned-tranche refusal. The
local-binary route needs no pod shim; the shim's `--input`-to-stdin trap applies only if the pod
binary is used.

**Live divergence to handle at step 0 (measured on tr9, 2026-11-30).** The live worker moves a new
`pi` cadence to `awaiting_approval` before the driver's approve branch, so `rework-readiness.py`
prints `cadences.approve_plan: adopted (awaiting_approval)` and records **no approval row**. After
the driver, invoke `cadences.approve_plan` directly with the live pi cadence id, `decision:
approve`, delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, actor `conveyor-approver`, and append
the act to `cadences-exec.json`. One call opens and decides the gate; one approval row.

**Substrate resolved (2026-11-30).** #964 promoted the tranche-10 readiness rows to production, ran
the live factory there and #1043 consumed its post-write snapshot; #963 follows the same recipe for
tranche 11. This lane does the same for tranche 12 on production. If the live transport cannot be
reached, stop and hand off; never simulate a live run.

**Measured state (re-read 2026-11-28T19:18Z):** the `conveyor` database holds `programme_tranche`
0–3 `closed`, 4 `authorised` (review `01a22231-474d-…` at `12:46:24Z`), 5–13 `planned`; five
`programme_tranche_review` rows; no tranche-12 cadence. That is the promoted production state, not a
prepared tranche-12 record.

## Preflight rehearsal — construction only (2026-11-28 at `329fbea78`)

The pack's preflight was rehearsed without any record write. `/tmp/snap-12` was copied to
`/tmp/snap-12-rehearsal`, and **only** tranche 12's `state` was changed to `authorised` in the copy's
`data/msp.json`. `diff -rq` reports that file as the sole difference, and the original tree hash is
identical before and after (`487b5e07…`). The dry run ran with the record-transport variables
cleared:

```bash
env -u PROGRAMME_RECORD_BIN -u SNAPSHOT_DATABASE_URL python3 scripts/rework-batch.py \
  --tranche 12 --snapshot /tmp/snap-12-rehearsal/data --content-dir docs/evidence/rework \
  --journal /tmp/snap-12-rehearsal/tranche-12.jsonl --dry-run
```

```
rework-content-check: T15 content is consistent with the facts
DRY-RUN …/scripts/rework-project.py --project T15 …
DRY-RUN …/scripts/verify-project.py --project T15 --snapshot /tmp/snap-12-rehearsal/data …
rework-batch: T15 DRY
{"blocked": 0, "green": 0, "red": 0}
exit=0
```

**This is a construction rehearsal, not evidence.** It exercises the roster, the authorisation gate,
WSJF/demo-cadence resolution, `closes_project`, the real content check and command construction —
not the factory, publisher, verifier, receipt, exit or step 0. It flips one bit in a temp copy; the
real run still needs #1044's record fact, and this is **not** P1.2's exit-0 half.

## Full execution rehearsal — private record, construction only (2026-11-28)

The whole execution path was then rehearsed on a **private record**, not the shared one, so that the
only remaining unknown is #1044's authorisation.

**Record and engine.** A private `postgres:18` container (`conveyor-tr12-rehearsal`,
`127.0.0.1:55464`) was restored from the shared replay's `conveyor` database (the promoted production
state: 85 projects, 37 cadences, 818 documents). The restore needs the runtime roles first
(`conveyor_migrate`, `conveyor_runtime`, `process`) or the RLS policies fail, and the environment
takes the record's `APP_KEY`. The shared `target/claude/debug/conveyor` was **not** used: its strings
reference `work_package_spec`, a table absent from this HEAD — it is another branch's build. The
branch binary was built with `cargo-guard.py build -p conveyor-server --bin conveyor` (1m33s), copied
to `/tmp/tr12r/conveyor`, `migrate` applied to the private record, and set as **both**
`PROGRAMME_RECORD_BIN` and `PROGRAMME_RECORD_LOCAL_BIN` — the second is what forces every factory
read and write through the private DB instead of the SSH deployment.

**Step 0, for real.** The ten committed inputs were re-applied with new ids by direct
`admin action invoke` calls (`--if-match` on the two cadence updates): four cadences
(`pi` `01a223bf-5379-…`, `refinement` `-7441-…`, `demo` `-7493-…`, `retro` `-74e5-…`), the two PI
documents (`01a223bf-75a0-…`, `-761f-…`, published on compose), the PI meta with the new refinement
and document ids, the refinement meta, the plan approval, and the lesson (`01a223c0-f4db-…`,
`independent_count 2`). The ids are recorded in `/tmp/tr12r/cadences-exec.json`. The same ten acts
are now implemented by `scripts/tranche-readiness-apply.py`; its self-test passes and a fresh
private-record run applied all ten and passed the readiness assertion (`script-applied readiness:
ok`).

**The synthetic authorisation — a fixture, not a decision.** Tranche 12 was set `authorised` on the
private copy only, and a `programme_tranche_review` row (`01a223c5-6579-…`, decision `continue`, on
tranche 11, evidence marked construction) was inserted so `authorisation_review_id` resolves. That
mirrors the engine's rule (`assert_project_tranche_authorised_tx`): a bare state flip is not enough,
the authorising review must exist. Nothing was written to the shared record or production.

**Result.** A fresh snapshot (`git_sha c63fdb96e`, 17 data files) → dry run exit 0 with `T15 DRY`.
`rework-batch.py --tranche 12 … --publish` ran the factory to **`T15: green — 16 checks, 0 failures,
0 warnings` / `RECEIPT_GREEN`**, then `check-tranche-exit.py --tranche 12` → exit 0,
`tranche 12 exit criteria hold: every member is green and fresh`, `ready: true`. The factory needed
the documented resumable path once (the first `projects.close` refused on the publisher's
`project-registers`/`project-wbs`; the publish and the second pass then closed). The post snapshot
must carry the **full** receipt sha (`c63fdb96e5c181…`): with a short sha the exit check reports the
receipt as stale — an artefact trap for the real run, not a product defect.

**Two defects this surfaced, both now fixed:**

1. `lessons.propose` at HEAD requires `{kind: "card"|"run", id}` evidence resolved to live rows
   (`crates/actions/src/lesson.rs::LessonEvidenceIn`); the committed input carried
   `{kind: "path", value}`, so the step-0 lesson act would have failed 422. The input now names the
   two T15 cards (delivery `01a1d3e7-b34b-…`, artefact gap `01a20ecc-c417-…`), proved at
   `independent_count 2`.
2. The shared debug binary is a foreign build; execution must use a binary built from the branch
   head (above). Same staleness rule as `conveyor-record-binary-staleness`.

**Not evidence.** The receipt and exit above are construction artefacts of a private copy with a
synthetic authorisation. P3.1/P4.1 stay blocked on #1044; the real run repeats this recipe against
the production record that carries the actual tranche-11 review, with no fixture.

## Execution readiness — the fifteen `T15-*` gate checks

T15 currently has **no** scope baseline, WBS node, charter asset or live contract on the record,
so the factory's create paths run rather than skip. Each check maps to an act or an existing row;
no check is left to chance.

| check | satisfied by | red risk |
|---|---|---|
| `T15-project` | the record row is `closed`; the factory's reclose keeps it closed | no |
| `T15-baseline` | no scope baseline today → `projects.baseline` creates it with the WBS node, then approves it after acceptance; schedule and cost baselines follow | no |
| `T15-charter` | `programme-record.py` `pm.get` lacks the charter → `projects.charter` creates the asset and the factory approves the charter gate | no |
| `T15-contract` | the live contract is requested, board-decided and approved from the pack's `delivery_contract` under the delegation | no |
| `T15-review` | the Phase-G review is recorded with `delegation_ref` `01a1ff1f-…`, a **published** `decision` output | no |
| `T15-waivers` | no waivers exist | no |
| `T15-pi-cadence` | the four `tranche-12` cadence rows (re-applied at step 0) | no, after step 0 |
| `T15-pi-plan` | published `pi-plan` output, `project_key P0`, `unit tranche-12`, path present (re-applied at step 0) | no, after step 0 |
| `T15-pi-objectives` | published `pi-objectives` output, `project_key P0`, `unit tranche-12` (re-applied at step 0) | no, after step 0 |
| `T15-wsjf` | the WBS node is created from the pack's four integers 8/5/8/8 and accepted | no |
| `T15-demo-credits` | the same deliverable is credited with the acceptance evidence | no |
| `T15-lessons` | the retro lesson carries a statement and evidence (re-applied at step 0) | no, after step 0 |
| `T15-product` | authorisation clears the P0 `project_in_unauthorised_tranche`; the factory clears the two P1s; the register is rebuilt from the snapshot | no, after authorisation |
| `T15-artefact-standard` | the nine authored documents publish; the repair loop publishes project-wbs/project-registers; `mandatory_artefacts` disappears | no |
| `T15-rework` | `contract_missing` and `mandatory_artefacts` disappear; no unresolved P0/P1 remains | no, after the factory |

Two reachability claims were checked and **refuted** rather than chased: the PI outputs are not
missing `project_key` (the snapshot's `outputs.js` rows carry `project_key: "P0"` and
`unit: "tranche-12"`), and the absence of a WBS node is the create path, not a dead end. Precedent:
identical-shape packs produced green receipts for T14, T4, T16, T19, T19F, S05 and S07
(2026-11-26/28).

## The open packages and the route that clears each

| scope | P0 | P1 | P2 | cleared by |
|---|---|---|---|---|
| T15 | 1 | 2 | 0 | `project_in_unauthorised_tranche` by authorisation only (#1044); `contract_missing` by the delivery contract; `mandatory_artefacts` by the seven A–D artefacts, the SoAW, the charter, the nine authored documents and both declared output bodies |

The register at the baseline (`generated_at` `2026-11-28T12:46:29Z`, `git_sha` `4f771d53`) carries
these 3 open packages. The 2026-11-25 receipt named 10: its seven P2 standard packages
(change-control, project-baseline, project-registers, project-wbs, architecture-artifact,
compliance-review, phase-g) are no longer open at this baseline, and the pack still authors their
subjects.

The P0 is not a pack's to discharge: only the programme owner's gate decision authorises the
tranche, and the package clears when the audit next reports on an authorised tranche. The dry-run
refusal below is construction's boundary, not a readiness failure.

## WSJF rationale — T15 8/5/8/8

No T15 integers exist elsewhere in the record; the refinement row, the pack's WBS and the checker's
`--wsjf` carry this one set and cannot disagree. The rationale, recorded here because the record
row has no rationale field and a rewrite would invalidate the pinned snapshot:

- **Business value 8** — B2 (less bespoke tooling): every service a job uses becomes a toolkit, so
  the value is portfolio-wide rather than project-local.
- **Time criticality 5** — T15 is already delivered, so no delivery deadline is at risk; the
  residual is the tranche-12 record, not the capability.
- **Risk reduction 8** — the effect ceiling and the publication gate are platform-safety controls;
  leaving them unreviewed keeps the estate's highest-consequence surface ungoverned.
- **Job size 8** — one project spanning importers, a broker change, a policy extension and two test
  binaries; large relative to the tranche's other work.

## Open questions — defaults applied

The issue's two open questions were answered by their stated defaults: the PI plan records T15's
closed dependencies as delivered edges rather than manufacturing an open one; and the manifest's
gate text is the delivered acceptance statement plus the closure citation, because the pin is
machine-read and the text was not. No owner signature is claimed for those defaults; the owner may
override either.

## Batch gate — the expected authorisation precondition

```
$ python3 scripts/rework-batch.py --tranche 12 --snapshot /tmp/snap-12/data \
    --content-dir docs/evidence/rework --journal docs/evidence/rework/batch/tranche-12.jsonl --dry-run
tranche 12 is 'planned'; only authorised/closed/in_review may be reworked
exit=1
```

This is the **only** refusal: `rework-batch.py::ensure_authorised` refuses a `planned` tranche
before it reads the roster or the pack. #1044 records the tranche-11 review and authorises tranche
12; on a fresh snapshot after that, the same command must exit 0 with **T15 `DRY`**
(`PREFLIGHTED` is the non-dry journal state, never a dry-run output). Exit 0 is not claimed here;
the rehearsal above proves every other step of the preflight path.

## Delivery gates (at the merged head, after the `origin/main` merge)

```
python3 docs/design/scripts/build-docs.py --check        -> check-docs: 598 sources, 0 failure(s)
node docs/design/scripts/check-docs.cjs                  -> check-docs: 12 checks passed
node docs/design/scripts/check-data.cjs                  -> check-data: 465 checks passed
node docs/design/scripts/check-standards.cjs             -> check-standards: 1300 artefacts, 490 evidenced, 240 partial, 570 absent (exit 0)
python3 scripts/generate-standards.py --check            -> 1300 artefacts, 490 evidenced, 240 partial, 570 absent, 454 findings (exit 0)
python3 scripts/promote-record.py --check                -> 525 entries; journal is well formed
git diff --check                                         -> clean
```

The pre-merge head `303a49257` read 567 docs sources, 48 data checks, 489/239/572 standards and 524
journal acts; the merge with `origin/main` (`491be125e`) accounts for the difference.

## Peer lanes and merge order

Tranches 10 (#964) and 11 (#963) prepare on their own branches and append to
`docs/evidence/record/journal.jsonl` and regenerate `docs/design/docs/documents.json` /
`documents.js`. `origin/main` was merged into this lane at `329fbea78`: the journal was resolved as
a union — one schema header, the merge-base acts, main's `lesson:tranche-7:k1`, then this lane's ten
— for **526 lines = one schema header + 525 acts**, no duplicate natural key; `documents.{js,json}`
auto-merged and `build-docs.py` reproduced them byte-for-byte (no diff). At the eventual PR, re-merge
`origin/main`, keep every journal block with the schema header first, then regenerate
`documents.{js,json}` with `build-docs.py` — never hand-edit the index. `T15.toml` and the
`output-<uuid>.html` pages are lane-unique.

## Post-authorisation (not claimed)

After #1044 records the tranche-11 review and authorises tranche 12:

1. Re-merge `origin/main` if it moved; resolve the journal as above; re-run every gate in this file.
2. **Execution step 0:** run `scripts/rework-readiness.py --tranche 12 --inputs
   docs/evidence/record/inputs/tr12 --snapshot <pre> --out
   docs/evidence/rework/tranche-12/cadences-exec.json --bin <live shim>` against the production
   record that carries #1044's review. It is resumable (a 412 on the pi cadence is adopted on pass 2),
   substitutes every minted id — including the two PI document ids — and asserts the four cadence
   ids. Verify the lineage authorises tranche 12. The older `tranche-readiness-apply.py` remains the
   private-copy fallback.
3. Take a fresh snapshot at the branch head (`/tmp/snap-12-exec`); record its **full** `git_sha` and
   `generated_at`; re-run the P1.1 assertion against it.
4. Dry run against the fresh snapshot → exit 0 with **T15 `DRY`** and
   `{"blocked": 0, "green": 0, "red": 0}`.
5. `python3 scripts/rework-batch.py --tranche 12 --snapshot /tmp/snap-12-exec/data --content-dir docs/evidence/rework --journal docs/evidence/rework/batch/tranche-12.jsonl --publish`.
   On `BLOCKED`, read `docs/evidence/rework/batch/tranche-12/T15.log`'s `rework:` line, fix the
   named cause, re-run with `--repair` — never the check.
6. `python3 scripts/verify-project.py --project T15 --snapshot /tmp/snap-12-exec/data` → the
   receipt `docs/evidence/rework/T15.json` is `green` at the snapshot's `git_sha`.
7. `python3 scripts/check-tranche-exit.py --tranche 12 --snapshot /tmp/snap-12-exec/data --json-out docs/evidence/rework/tranche-12/tranche-exit.json` → exit 0, `ready: true`. The snapshot handed to the exit must carry the **full** receipt sha, or the check reports the receipt stale.
8. Commit the receipt, the exit, the batch journal and the rendered pages; fill P3.1/P4.1 in #961;
   open the one PR `Closes #961`; merge; delete the branch.

P3 and P4 of #961 are acceptance-blocked on #1044 and on step 0, not on any content gap.
