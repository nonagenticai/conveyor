# Tranche-13 readiness gate — measured 2026-11-28

snapshot: `/tmp/snap-13` — 17 data files, 441 published outputs, taken from
`issue/968-tranche-13` at `2d5770b7cf1a5196b73434b6b0967d9b07619f2f`. The manifest's
`generated_at` is `2026-11-28T17:11:31.852415+00:00`; it is **not** the run clock — the product
derives it from the newest `updated_at` among the `documents` artefacts, so it pins the artefact
set, not the instant. The snapshot was taken after the pack was committed and again after the ten
record acts, at the same commit.

## Content packs

```
rework-content-check: T12 content is consistent with the facts
exit=0
```

Command (at the pinned snapshot):

```
python3 scripts/rework-content-check.py --project T12 \
  --content docs/evidence/rework/tranche-13/rework-content-T12.json \
  --snapshot /tmp/snap-13/data --wsjf 9,5,8,8 --closes false
```

The pack is the seven A–D artefacts (Stakeholder Map, Driver/Goal/Objective Catalog, Requirements
Catalog, Solution Concept Diagram, Business Capability Map, Data Entity/Data Component Catalog,
Technology Standards Catalog), ten documents (the four BDD delivery documents, the TOGAF
architecture-artifact / inception-analysis / architecture-analysis / architecture-design /
statement-of-architecture-work / phase-level set, and the closure review), the five registers, the
charter, the Statement of Architecture Work, the delivery contract, the WBS deliverable and both
declared output bodies.

`--closes false` is correct: the replay record carries T12 as **active**, so the checker's
non-closing branch applies and the pack carries no `closure`/`closure_review` keys. The declared
closure output is published as the `closure-review` **document** instead.

## T12's manifest — the pin and the gate text

`acceptance/programme/T12.toml`: the `T12-project` pin stays **`active`**, which matches the replay
row the factory verifies against. The gate text no longer claims "T12 is NOT built"; it states the
delivered harness (PR #670, merge `64f3d6e`) and the four open acceptance items. Verified:

```
T12 manifest: pin active, gate text reconciled
```

**Record divergence, recorded not resolved.** The published snapshot
`docs/design/data/programme.json` (generated 2026-11-28T12:46Z) says T12 is `closed` at version 12
while the replay copy says `active` at the same version. The register's
`closed_without_closure_review:T12` and `unpublished_declared_output:T12` derive from the published
snapshot, not the replay. This lane prepares against the replay (the factory's only source) and
publishes the closure review as a document; which status production carries is #852's promotion
question and #755's review question. Neither record's status was edited.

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
| P0 | `closed_without_closure_review:T12` | the pack's closure-review document; production-side until #852 promotes |
| P1 | `unpublished_declared_output:T12` | the pack's closure-review document |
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

## Delivery gates

| Gate | Result |
|---|---|
| `promote-record.py --check` | exit 0, 525 entries, journal well formed |
| `build-docs.py` render | exit 0, 598 documents → `docs/design/docs`; only the index and the new tranche-13 pages changed |
| `build-docs.py --check` | exit 0, `check-docs: 598 sources, 0 failure(s)` |
| `check-docs.cjs` | exit 0, `check-docs: 12 checks passed` |
| `check-data.cjs` | exit 0, `check-data: 48 checks passed` |
| `check-standards.cjs` | exit 0, `check-standards: 1300 artefacts, 489 evidenced, 239 partial, 572 absent` |
| `git diff --check` | clean |

The evidence markdown for every record act is under
`docs/evidence/rework/tranche-13/evidence/`; `pi-corrections.md` records the three action refusals
that shaped the final rows (If-Match on `cadences.update`, the document links at the top of the
cadence meta, and the PI bodies' required sections).
