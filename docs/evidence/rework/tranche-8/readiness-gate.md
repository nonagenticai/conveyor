# Tranche-8 readiness gate — measured 2026-11-28

> **The staging record this gate measured was destroyed at 2026-11-28T17:04:57Z.** See
> *The record the gate measured no longer exists* below before acting on any line of it.

snapshot: `/tmp/snap-8` — taken at `44aecddc2`, generated `2026-11-28T15:09:49Z`, manifest
sha256 `f8f428d8d1937bf9d7e4ebe048cb8bcd97b5a22e7c302d9577a9d72b6aec9523`. The manifest's
`files` count (999 at this cut) drifts as the shared replay record grows — its sha256 is the
snapshot's identity, never the count.

## Content packs

```
rework-content-check: S06d content is consistent with the facts
exit=0
rework-content-check: S13 content is consistent with the facts
exit=0
rework-content-check: S19 content is consistent with the facts
exit=0
```

Commands (all at the pinned snapshot):

- `python3 scripts/rework-content-check.py --project S06d --content docs/evidence/rework/tranche-8/rework-content-S06d.json --snapshot /tmp/snap-8/data --wsjf 7,6,7,8 --closes true`
- `python3 scripts/rework-content-check.py --project S13 --content docs/evidence/rework/tranche-8/rework-content-S13.json --snapshot /tmp/snap-8/data --wsjf 9,7,9,13 --closes true`
- `python3 scripts/rework-content-check.py --project S19 --content docs/evidence/rework/tranche-8/rework-content-S19.json --snapshot /tmp/snap-8/data --wsjf 8,6,8,8 --closes false`

## Record readiness (replay record, schema 110)

- Four `programme_cadence` rows at `period='tranche-8'`: `pi` `01a2229e-29a7-7c97-82bb-07e11fd358dc`,
  `refinement` `01a2229e-3862-7591-9819-c009d7d9615b`, `demo` `01a2229e-391f-75c4-a165-d3af214b4989`,
  `retro` `01a2229e-39c5-787f-9e98-8f148bc74ad2`.
- The `pi` row carries `meta.pi_plan` (scope, capacity, WIP, objectives, dependencies) and
  `meta.documents`: `pi-plan` `01a2229e-663b-7081-816f-da0c5557549a`, `pi-objectives`
  `01a2229e-66df-7557-b881-9f29be775395` — both published and **P0-scoped**, unit `tranche-8`.
- The `refinement` row carries `meta.refinement.wsjf_inputs` — S19 8/6/8/8, S06d 7/6/7/8,
  S13 9/7/9/13 — matching the three packs' WSJF.
- The PI-plan gate is `approved` (approval `01a2229e-bdf3-74ca-bf5f-17f28543c095`) as a `rule`
  under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.
- The tranche lesson `01a2229e-ca74-7da8-b5db-c807b58d4036` is linked to the retro cadence with
  `independent_count=2` (card anchors `01a20ea0-7dec-79d0-b350-e193e9778941` and
  `01a20ec4-d2f2-7dbc-a0c7-417e484a32f0`).
- Ten readiness acts are journaled (`docs/evidence/record/journal.jsonl`, 508 entries,
  `promote-record.py --check` green), with their inputs under `docs/evidence/record/inputs/tr8/`.
- The PI-plan body was corrected in place after this cut: `documents.update` version 4 (same id
  `01a2229e-663b-7081-816f-da0c5557549a`, `published_at` preserved) — the Backlog-refinement
  paragraph now reads 13/14/11 and the Evidence paragraph no longer pins a file count. The
  correction is a local repair on the replay copy, not a new journaled act: the journal's
  `documents.compose` entry names the corrected input file, so the promotion replay composes the
  corrected body. Evidence: `evidence/pi-plan-body-correction.md`.

## Batch gate — the expected authorisation precondition

```
$ python3 scripts/rework-batch.py --tranche 8 --snapshot /tmp/snap-8/data \
    --content-dir docs/evidence/rework --journal docs/evidence/rework/batch/tranche-8.jsonl --dry-run
tranche 8 is 'planned'; only authorised/closed/in_review may be reworked
exit=1
```

This is the **only** refusal: `rework-batch.py:113-123` refuses a `planned` tranche before it
reads the roster or the packs. #755 records the tranche-7 review and authorises tranche 8; on a
fresh pre-write snapshot (`/tmp/snap-8-exec`) after that, the same command must exit 0 with three
`rework-batch: <KEY> DRY` lines and `{"blocked": 0, "green": 0, "red": 0}` — `PREFLIGHTED` is the
journal state of the real run, never a dry-run output. Exit 0 is not claimed here — the refusal is
construction's boundary, not a readiness proof. The real act is the factory command with
`--publish` (the close gate reads the publisher's documents); receipts and the exit then verify
against `/tmp/snap-8-post`, the snapshot taken after that run.

## Verifier preview (S06d, same snapshot)

`python3 scripts/verify-project.py --project S06d --snapshot /tmp/snap-8/data --kind snapshot
--evidence-dir /tmp/tr8-verify` (the receipt is written outside the repository):

```
PASS  S06d-pi-cadence      PI cadence 01a2229e-29a7-… and refinement 01a2229e-3862-… for tranche-8
PASS  S06d-pi-plan         the tranche-8 PI plan is published
PASS  S06d-pi-objectives   the tranche-8 PI objectives are published
PASS  S06d-lessons         lesson 01a2229e-ca74-… carries a statement and evidence from the tranche-8 retro
S06d: red — 18 checks, 12 failures, 0 warnings
```

The red is the expected pre-factory state: baseline, charter, contract, review, closure gate,
WBS, demo credit, product and the artefact/rework standard are the factory's acts. The four PASS
lines are the readiness subset — the receipt the factory writes after applying the pack, not this
preview, is the acceptance.

## The record the gate measured no longer exists — 2026-11-28T17:04:57Z

Measured before and after:

| | before (15:09Z snapshot, re-read 16:05Z) | after (17:05Z onward) |
|---|---|---|
| tranches | 0–6 `closed`, 7 `authorised`, 8 `planned` | 0–3 `closed`, 4 `authorised`, 5–13 `planned` |
| `programme_cadence` | four tranche-7 and four tranche-8 rows | none after tranche 5 |
| S06c/S15/S16 (tr7) | 9 baselines, 9 risks, 15 documents | 2 documents each, 0 baselines |
| tranche-8 PI documents | two, published, P0-scoped | absent |
| `workflow` rows | — | 0 |

The `conveyor` database in the `conveyor-restore` container (`127.0.0.1:55458`) was recreated at
17:04:57Z (`pg_database`'s `PG_VERSION` mtime, and the container log's forced checkpoint); it now
holds the **promoted production** record — the state #852/#945 lifted live at 12:46Z. Two peer
sessions were asked; neither restored it and neither holds a dump.

**What survives.** The three content packs and every repository artefact on this branch; the
pinned snapshots `/tmp/snap-7` (`7e93a325f`) and `/tmp/snap-8` (`44aecddc2`), which carry the
pre-loss rows as read-only JSON; and the journal's **ten tranche-8 readiness acts**, each with
its input file under `docs/evidence/record/inputs/tr8/` (`promote-record.py --dry-run` exit 0).

**What does not.** The tranche-5–7 closures and their members' factory rows. The journal's 129
`documents.compose` acts target P0, PLATFORM, T3, T13, S04 and tranche-4 members only — none
target S06/S08/S17/T17, S06b/S10/S11/T19F or S06c/S15/S16 — and it carries exactly one
`tranches.review` (tranche 3) and one `tranches.authorise` (tranche 4). A journal replay onto the
current record therefore reproduces the promoted production state, not the rework replay.

**Consequence for this unit.** Tranche 8 can only be authorised by a tranche-7 review, and
tranche 7 cannot be reviewed until tranche 4 is reworked and reviewed on the current record
(#854 → #958 → #959 → #755). The tranche-8 readiness acts replay in order once that chain puts
tranche 7 back at `closed` and tranche 8 at `planned`; nothing else here needs re-authoring.
