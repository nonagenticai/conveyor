# Tranche-8 readiness gate — measured 2026-11-28

The readiness the first cut of this gate measured lived on a staging record that was destroyed at
`2026-11-28T17:04:57Z` (history in *The staging record the first cut measured* below). This gate
now measures the **live production record**, where the ten readiness acts were replayed at
`2026-11-28T19:20Z`. The tranche is still `planned`; none of this authorises it.

| | value |
|---|---|
| pre-write snapshot | `/tmp/snap-8-live`, generated `2026-11-28T17:09:25Z` (newest published-row stamp), manifest sha256 `28ca316c4d51a75d2f8f2d14dbcbda749af4b87c6e105d92c25f37f339e0a78e`, 434 files |
| post-write snapshot | `/tmp/snap-8-live-post`, generated `2026-11-28T19:22:29Z`, manifest sha256 `71d1a8386df0d247bcd1bb4e09330953c1ed293f4c06eec151032895c013ad83`, 439 files |
| snapshot `git_sha` | `fb71dca59f0bbffd064d47614d95add40c0e1722` (the merge commit of `origin/main`; the record moved, the code did not) |
| transport | the deployed pod binary (`CONVEYOR_GIT_SHA 9ef678e0f`), ssh → `kubectl exec deploy/conveyor`; snapshots from the strato-side probe with the pod's 0600 env |
| replay input | `docs/evidence/rework/tranche-8/live-readiness-journal.jsonl` (the ten acts, copied from the branch journal; the journal itself is unmodified) |
| verdict | `live-readiness-promotion.json` (pass 2: the creation) · `live-readiness-replay.json` (the final pass with the checked-in journal path, `complete: true`, 10/10 skipped) |

## Content packs — re-validated against the live record

```
rework-content-check: S06d content is consistent with the facts   exit=0
rework-content-check: S13 content is consistent with the facts    exit=0
rework-content-check: S19 content is consistent with the facts    exit=0
```

- `python3 scripts/rework-content-check.py --project S06d --content docs/evidence/rework/tranche-8/rework-content-S06d.json --snapshot /tmp/snap-8-live-post/data --wsjf 7,6,7,8 --closes true`
- `python3 scripts/rework-content-check.py --project S13 --content docs/evidence/rework/tranche-8/rework-content-S13.json --snapshot /tmp/snap-8-live-post/data --wsjf 9,7,9,13 --closes true`
- `python3 scripts/rework-content-check.py --project S19 --content docs/evidence/rework/tranche-8/rework-content-S19.json --snapshot /tmp/snap-8-live-post/data --wsjf 8,6,8,8 --closes false`

The packs are unchanged since the first cut; only their verification subject moved from the dead
staging snapshot to the live one.

## Record readiness (live record, schema 110)

- Four `programme_cadence` rows at `period='tranche-8'`: `pi` `01a22399-f85e-7187-93d1-a5152a2a8ae7`,
  `refinement` `01a2239a-0803-72eb-8f6a-6d18233495d6`, `demo` `01a2239a-1600-773d-a35f-554d4f8c8c81`,
  `retro` `01a2239a-2408-7694-9918-32f04275fdc0` (recorded in `cadences.json`).
- The `pi` row carries `meta.pi_plan` (scope, capacity, WIP, objectives, dependencies) and
  `meta.documents`: `pi-plan` `01a2239a-31d1-762c-b3ff-fe637bc38544`, `pi-objectives`
  `01a2239a-419e-7261-9f63-5b3e70b1da40` — both published, **P0-scoped**
  (`project_id 01a1dcb8-d24b-76de-b901-56fd56e001bc`), unit `tranche-8`. The ids resolve: the
  replay maps the staging document ids through the compose outputs before the meta write (see
  *Replay order* below).
- The `refinement` row carries `meta.refinement.wsjf_inputs` — S19 8/6/8/8, S06d 7/6/7/8,
  S13 9/7/9/13 — matching the three packs' WSJF.
- The PI-plan gate `01a2239a-69e9-70b9-a00e-68712c047657` is `approved` as a **`rule`** decision
  under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` (`approval_decision`, not
  `service`).
- The tranche lesson `01a2239a-8339-706f-a7a1-76d4f93fd956` is linked to the retro cadence with
  two card anchors (`01a20ea0-7dec-79d0-b350-e193e9778941`, `01a20ec4-d2f2-7dbc-a0c7-417e484a32f0`).
- Tranche 7 and tranche 8 are both still `planned`; the tranche-4 review that starts the chain is
  unrecorded.

### P1 assertion (post snapshot)

```
cadences: ['demo', 'pi', 'refinement', 'retro']
documents: {'pi-objectives': '01a2239a-419e-…', 'pi-plan': '01a2239a-31d1-…'}
lesson: 01a2239a-8339-706f-a7a1-76d4f93fd956
tranche-8 readiness: ok          exit=0
```

`verify-project.py --project S06d --snapshot /tmp/snap-8-live-post/data --evidence-dir
/tmp/tr8-verify-live` PASSes the readiness subset with the live ids (`S06d-pi-cadence`,
`S06d-pi-plan`, `S06d-pi-objectives`, `S06d-lessons`) and is red only on the factory's future acts
(18 checks, 12 failures) — the same pre-factory shape the first cut recorded.

## Replay and its two real findings

Pass log (`promote-record.py --apply --local-bin <pod shim> --journal live-readiness-journal.jsonl`):

1. **Pass 1** — 9 created; `cadence:tranche-8/pi/meta` refused **412** *the cadence row changed
   since it was read*. Cause: the live engine bumps a newly created cadence's version on its
   state transition, while the create's output carries the pre-transition version, so the
   recorded `If-Match` is stale. A re-run reads fresh state and applies the act.
2. **Pass 2** — 9 skipped, `pi/meta` created. Exit 0.
3. **Pass 3** — 10/10 skipped, `complete: true`, run with the checked-in journal path
   (`live-readiness-replay.json`). Its journal sha256 `b0cc6aa2…` is the same file the creation
   pass consumed from `/tmp/journal-tr8-ord.jsonl`; the two copies are byte-identical.

**Replay order.** The ten acts are replayed `creates → documents.compose → meta updates →
approve_plan → lesson`, not the journal's historical order. The `pi/meta` input names the two PI
documents by their staging ids; `promote-record.py` remaps such ids only from outputs produced
earlier in the same run, so the composes must precede the meta write or the cadence would point at
documents that do not exist on this record (measured: the first ordering test left exactly that
dangling reference on the restore copy). The journal is unmodified; the reordered copy is the
checked-in replay input.

## Batch gate — the expected authorisation precondition (live snapshot)

```
$ python3 scripts/rework-batch.py --tranche 8 --snapshot /tmp/snap-8-live-post/data \
    --content-dir docs/evidence/rework --journal /tmp/tr8-batch-dry-live.jsonl --dry-run
tranche 8 is 'planned'; only authorised/closed/in_review may be reworked
exit=1
```

This is the **only** refusal: `rework-batch.py:113-123` refuses a `planned` tranche before it
reads the roster or the packs. When #755 records the tranche-7 review and tranche 8 is authorised,
a fresh pre-write snapshot (`/tmp/snap-8-exec`) must make the same command exit 0 with three
`rework-batch: <KEY> DRY` lines and `{"blocked": 0, "green": 0, "red": 0}` — `PREFLIGHTED` is the
journal state of the real run, never a dry-run output. Exit 0 is not claimed here. The real act is
the factory command with `--publish`; receipts and the exit then verify against `/tmp/snap-8-post`.

## The staging record the first cut measured (historical)

The first cut measured `/tmp/snap-8` (`2026-11-28T15:09:49Z`, manifest `f8f428d8…`) on the
`conveyor-restore` staging copy, which held tranches 0–6 `closed`, 7 `authorised`, 8 `planned`,
four tranche-7 and four tranche-8 cadences, and the prepared PI documents. At `17:04:57Z` that
database was recreated from a production dump; it now holds the promoted production record. The
staging ids in the first cut (`01a2229e-…`) no longer exist anywhere and are superseded by the
live ids above. What survived, and was used here: the three packs, the pinned snapshots
`/tmp/snap-7` and `/tmp/snap-8`, and the journal's ten tranche-8 acts with their inputs under
`docs/evidence/record/inputs/tr8/`.

Consequence, unchanged: tranche 8 is authorised only by a tranche-7 review, and tranche 7 cannot
be reviewed until tranche 4 is reworked and reviewed on this record (**#854 → #958 → #959 →
#755**).

## 2026-11-29 re-measurement

The live record has moved past this gate's snapshot: tranche 4 is `closed`, tranche 5 is
`authorised` (review `01a2241f`), and tranches 6–13 are `planned`. Tranche 7's readiness rows are
live now (#1020: four cadences, both PI documents, the rule approval and the lesson), so the chain
is at tranche 5 → tranche 6 → tranche 7's factory and review → this tranche.

- The three content checks were re-run against `/tmp/snap-8-live-post/data` at
  `2026-11-29T13:56Z` — S06d 7,6,7,8 closes true; S13 9,7,9,13 closes true; S19 8,6,8,8 closes
  false — all exit 0.
- The batch dry run refuses exactly `tranche 8 is 'planned'; only authorised/closed/in_review may
  be reworked` (exit 1) — the authorisation gate, not a pack failure.
- The committed register (`docs/evidence/rework-register.json`, generated
  `2026-11-29T09:37:40Z`) carries **50 open packages, 8 P0** on the three members (S06d 17, S13
  18, S19 15). The issue body's earlier 38/13/14/11 is superseded.
- The factory's pre-write snapshot must be taken at the act, after #755 slice 1 authorises tranche
  8; this gate's snapshot predates #854 and is not a receipt source.
