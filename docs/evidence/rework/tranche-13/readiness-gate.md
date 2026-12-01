# Tranche-13 readiness gate — measured 2026-11-28

snapshot: `/tmp/snap-13` — 17 data files, 441 published outputs, taken from
`issue/968-tranche-13` at `2d5770b7cf1a5196b73434b6b0967d9b07619f2f`. The manifest's
`generated_at` is `2026-11-28T17:11:31.852415+00:00`; it is **not** the run clock — the product
derives it from the newest `updated_at` among the `documents` artefacts, so it pins the artefact
set, not the instant. The snapshot was taken after the pack was committed and again after the ten
record acts, at the same commit.

**The record was replaced mid-run, and the pack follows the record that now exists.** The
`/tmp/snap-13-pre` snapshot (manifest `generated_at` 2026-11-28T16:10:15Z, written 17:03Z) read T12
as `active` v12 with `updated_at` 2026-11-26T10:40:28Z. At **2026-11-28T17:04:57.486Z** the record
was replaced by a copy of the promoted production state — the database's `base` directory carries
that creation time, and the first writes on the new copy are the tranche-13 cadence rows at
17:06:48Z. The copy now present carries T12 as **`closed` at version 12 with `updated_at`
2026-11-27T03:02:59Z**, `meta.measured_status` built.

Two independent measurements make this a replacement rather than an act:

- **The row's timestamp predates today.** A close written on this record today would carry today's
  `updated_at`; this row's is 2026-11-27T03:02:59Z. The audit holds six events for T12 (all reads,
  2026-11-19…21) and **no** `projects.close` at any date. The only refused `projects.close` on
  2026-11-28 (`details.outcome: refused`, `gate_refusal` row `01a22323-949a-…`) carries no resource
  id and belongs to T14's sequence: request 17:11:03.378Z, refused 17:11:04.087Z, success
  17:12:09.139Z.
- **The state moved backwards.** The pre-reset copy had tranches 0–6 `closed` and 7 `authorised`;
  the present copy has 0–3 `closed`, 4 `authorised`, 5–13 `planned`. No forward-only action
  un-closes a tranche or un-authorises one, so the two snapshots are different records, not two
  readings of one.

The pack is therefore built on the state the factory will see — `closed` — with `--closes true`,
`closure`/`closure_review`, and a `closed` manifest pin. An earlier draft argued a `closed`-vs-
`active` divergence between the published snapshot and the replay; both now read `closed`, and that
draft's `--closes false` premise was a stale measurement.

## Content packs

```
rework-content-check: T12 content is consistent with the facts
exit=0
```

Command (at the pinned snapshot):

```
python3 scripts/rework-content-check.py --project T12 \
  --content docs/evidence/rework/tranche-13/rework-content-T12.json \
  --snapshot /tmp/snap-13/data --wsjf 9,5,8,8 --closes true
```

The pack carries the seven A–D artefacts (Stakeholder Map, Driver/Goal/Objective Catalog,
Requirements Catalog, Solution Concept Diagram, Business Capability Map, Data Entity/Data Component
Catalog, Technology Standards Catalog), nine documents (the four BDD delivery documents, the TOGAF
architecture-artifact / inception-analysis / architecture-analysis / architecture-design /
statement-of-architecture-work set), the five registers, the charter, the Statement of Architecture
Work, the delivery contract, the WBS deliverable, both declared output bodies, and the `closure`
and `closure_review` the closed record requires. The closure review carries its four required
sections and states the four open acceptance items.

## T12's manifest — the pin and the gate text

`acceptance/programme/T12.toml`: the `T12-project` pin now reads **`closed`**, matching the replay
row the factory verifies against, and its description reads "T12 is closed". The gate text no
longer claims "T12 is NOT built"; it states the delivered harness (PR #670, merge `64f3d6e`) and
the four open acceptance items. Verified:

```
T12 manifest: pin closed, gate text reconciled
```

The close left `closure_outputs` naming `closure-review` with no closure-review document published —
exactly the `closed_without_closure_review:T12` and `unpublished_declared_output:T12` packages the
pack's `closure`/`closure_review` answer when the factory runs.

## Record readiness (replay record, schema 110)

| Row | Kind | Id | Read-back |
|---|---|---|---|
| tranche-13 PI | `cadence` | `01a2231f-aeb1-75f6-bf64-526f17c462c0` | `copy:55458` |
| tranche-13 refinement | `cadence` | `01a2231f-bc74-7634-ad9b-71c4550af54c` | `copy:55458` |
| tranche-13 demo | `cadence` | `01a2231f-bd40-7857-a3b5-ca156101257f` | `copy:55458` |
| tranche-13 retro | `cadence` | `01a2231f-be52-737a-91f6-9adf429ebf6b` | `copy:55458` |
| PI plan | `document` | `01a22320-52ca-7043-a528-2b33434dd03d` | `documents.compose` |
| PI objectives | `document` | `01a22320-5382-7505-a6ef-ccf61929c0be` | `documents.compose` |
| plan approval | `approval` | `01a22320-dc2b-70b7-a106-36f1d7970918` | `approvals.list`, gate `cadences.approve_plan` |
| retro lesson | `lesson` | `01a2238c-8266-7068-b2eb-7bca850887b9` | `programme_lessons.list`, finding `k1` |

The refinement's WSJF inputs are `9,5,8,8`; the PI cadence's `meta.documents` names both PI
documents; both documents carry `unit: tranche-13`; the lesson names the retro cadence and three
evidence refs. The readiness assertion prints:

```
tranche-13 readiness: ok
```

Ten journal lines were appended to `docs/evidence/record/journal.jsonl` (four creates, two metas,
two composes, the plan approval and the lesson); `promote-record.py --check` reports 525 entries and
"journal is well formed".

## The seven open packages and the route that clears each

| Severity | Package | Route |
|---|---|---|
| P0 | `project_in_unauthorised_tranche:T12` | authorisation only (#755); no pack may claim it |
| P0 | `closed_without_closure_review:T12` | the pack's `closure` and `closure_review` |
| P1 | `unpublished_declared_output:T12` | the pack's `closure_review` publishing the declared output |
| P1 | `contract_missing:T12` | the pack's delivery contract |
| P1 | `mandatory_artefacts:T12` | the pack's seven A–D artefacts, SoAW and both output bodies |
| P1 | `pi_cadence_missing:tranche-13` | the four cadence rows above |
| P1 | `backlog_refinement_missing:tranche-13` | the refinement cadence and its WSJF record |

Six of the seven are answered by this unit; the seventh is the sponsoring group's authorisation.

## Batch gate — the expected authorisation precondition

```
python3 scripts/rework-batch.py --tranche 13 --snapshot /tmp/snap-13/data \
  --content-dir docs/evidence/rework --journal docs/evidence/rework/batch/tranche-13.jsonl --dry-run
exit=1
tranche 13 is 'planned'; only authorised/closed/in_review may be reworked
```

That is the only refusal: the pack passes the checker and the readiness rows read back. After #755
records the tranche-12 review, the same command on a fresh snapshot must exit 0 with T12
`PREFLIGHTED`; the factory run is the post-authorisation act and is not claimed here.

## Execution rehearsal

`rehearsal.md` records the post-authorisation path on a private copy of the record: with a
tranche-12 review as a fixture on the copy only, the factory applied the pack, closed T12 through
the gate with a distinct approver, and the receipt ran **14 PASS / 3 FAIL of 17**. The three
failures have one cause — the `project_in_unauthorised_tranche` packages that
`governance/conformance.json` attributes to T12 (`owner_project: "T12"`, since #504) for every
closed project in a still-planned tranche — plus the derived gate and `closed-on-red`. The exit
check exits 1 (`ready: false`): the honest negative control. **The 17 are an artifact of the
fixture**: it closed tranche 12 and authorised tranche 13 without the earlier exits, so the closed
projects of tranches 5–11 remained unauthorised. The real chain `#854 → #958 → #959 → #755` exits
tranches 4, 5 and 6 in order and then reviews tranches 7–12, so tranches 5–11 are closed before the
tranche-12 review authorises tranche 13. Authorising tranche 13 alone — or skipping any earlier
link — does not make T12 green.

**Transport trap, measured.** `rework-project.py` passes `--local-bin` only for the actions it
marks `local=True`; every other act uses the deployed transport. A rehearsal or factory run aimed
at a copy must export `PROGRAMME_RECORD_LOCAL_BIN` (not only `PROGRAMME_RECORD_BIN`) or it writes
to production. Observed twice: the first attempt died on `CONVEYOR_SSH_KEY is required for the real
transport` and wrote nothing, and `T12-charter` reds with a JSON decode error because its command
check shells the same recorder without the variable.

**The rehearsal's limit, closed 2026-11-29.** That rehearsal ran on a copy that already carried the
ten readiness acts, so it never proved the step that creates them. `execution-readiness.md` closes
the gap on a production-shaped copy (zero tranche-13 rows): step 0 via
`scripts/rework-readiness.py` exits 0 with four cadences and the ten rows, the batch preflights
(`T12 DRY`), the factory applies the pack and closes T12, and the receipt (14/17) and exit
(`ready:false`) reproduce the structural control. Execution's first act is that step 0.

## Delivery gates

| Gate | Result |
|---|---|
| `promote-record.py --check` | exit 0, 525 entries, journal well formed |
| `build-docs.py` render | exit 0, 601 documents → `docs/design/docs` |
| `build-docs.py --check` | exit 0, `check-docs: 601 sources, 0 failure(s)` |
| `check-docs.cjs` | exit 0, `check-docs: 12 checks passed` |
| `check-data.cjs` | exit 0, `check-data: 465 checks passed` |
| `check-standards.cjs` | exit 0, `check-standards: 1300 artefacts, 490 evidenced, 240 partial, 570 absent` |
| `git diff --check` | clean |

**Independent verification.** A fresh `validator-deep` audit of the pack returned **YES with no
findings**: the nine authored categories, `project_brief_output`, `evidence_output`, the
`closure_review` and the seven artefact bodies each carry exactly the standard's heading set; the
shortest required section is 136 characters; no placeholder, boilerplate or duplicated paragraph;
22 register rows across five kinds, each with a unique `code` and `title`; the WSJF quadruple is
9,5,8,8; and the 12 acceptance scenario names match `apps/server/tests/organisation_loop.rs`, with
PR #670's head `e65552f0` and merge `64f3d6e` confirmed through the GitHub API.

The evidence markdown for every record act is under
`docs/evidence/rework/tranche-13/evidence/`; `pi-corrections.md` records the four measurements that
shaped the final rows (If-Match on `cadences.update`, the document links at the top of the cadence
meta, the PI bodies' required sections, and the record replacement that moved the pack from
`--closes false` to `--closes true`).
