# T10 SAFe record — tranches 15, 16 and 17 — live act journal (issue #3654, executed 2026-12-25)

All writes went through the deployed engine (`scripts/programme-record.py` service actor) or the
human-actor HTTP route as `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`); no
credential or token is recorded here.

## 1. Cadences (transactions 1–7)

| # | Action | Target | Result | Evidence |
|---|---|---|---|---|
| 1 | `cadences.create` | `pi`, period `tranche-15`, tranche `01a249bc-72cf-700f-b323-eea5181a52b1`, timebox 2026-12-15 → 2026-12-21 | cadence `01a2ac9f-5a83-7704-9e55-eb237eed3167`, state `planned` v1 | `cadences/01-pi-tranche-15-create-input.json`, `.out` |
| 2 | `cadences.create` | `pi`, period `tranche-16`, tranche `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`, timebox 2026-12-15 → 2026-12-21 | cadence `01a2ac9f-80e3-7407-b494-3c5e2224d5ec` | `cadences/02-pi-tranche-16-create-*` |
| 3 | `cadences.create` | `pi`, period `tranche-17`, tranche `01a29281-cf55-7e8a-82bb-903f1b6a28e5`, timebox 2026-12-21 → 2027-01-04 | cadence `01a2ac9f-9386-72fb-8273-73ed554c5984` | `cadences/03-pi-tranche-17-create-*` |
| 4 | `cadences.create` | `refinement`, periods `tranche-15`, `tranche-16`, `tranche-17` | `01a2ac9f-a248-…`, `01a2ac9f-b125-…`, `01a2ac9f-bfb9-…` | `cadences/*-refinement-tranche-*-create-*` |
| 5 | `cadences.create` | `retro`, period `tranche-16`, tranche `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6` | cadence `01a2ac9f-d01e-75e4-a590-3d351a610936` | `cadences/04-retro-tranche-16-create-*` |
| 6 | `cadences.approve_plan` (human HTTP route, `X-Active-Tenant: nonagentic`) | decision `approve` for each PI cadence | approvals `01a2aca0-64cd-7f45-8d25-813593092d45` (15), `01a2aca0-7090-7de1-8919-41fc764c3c66` (16), `01a2aca0-7a42-79e7-b7da-ece96f819383` (17): status `approved` | `cadences/05-pi-tranche-*-approve-plan-input.json`, `.out`, `.code` |
| 7 | `cadences.plan` | each PI cadence | state `materialised`, `card_ids: []`, `backlog_left: 0`; `meta.drafted` 0 (the programme has no open deliverable without a card, so nothing was drafted) | `cadences/06-pi-tranche-*-plan-input.json`, `.out`, `.err`, `06b-pi-cadences-readback.json` |

Note on step 7: the first `cadences.plan` invocation applied the write (all three cadences are
`materialised`, version 4, `meta.drafted: 0`) but `programme-record.py` refused the read-back
because the action has no default mapping (`06-pi-tranche-*-plan-firstattempt.err`); the call was
repeated with `--read-action cadences.list --read-match id=<cadence>` and returned `state:
materialised` (idempotent, no second draft). `06b-pi-cadences-readback.json` is the live
`cadences.list` read-back of the seven new rows.

## 2. Tranche-16 retro (act 8)

| # | Action | Target | Result | Evidence |
|---|---|---|---|---|
| 8 | `cadences.retro` | cadence `01a2ac9f-d01e-75e4-a590-3d351a610936`, two findings (`L-1`, `L-2`) each with three evidence refs | retro `closed` v3; lessons `01a2aca1-7f9b-7976-9412-f350262c7509` (L-1) and `01a2aca1-8009-70e5-94b0-e1336bf01079` (L-2), state `proposed`, source `retro`, `independent_count` 3 | `cadences/07-retro-tranche-16-findings-input.json`, `.out` |

## 3. Documents (acts 9–18)

Bodies in `bodies/` were composed (`documents.compose`, `project_id` P0 `01a1dcb8-d24b-76de-b901-56fd56e001bc`),
requested (`documents.request_publish`), gated (`approvals.request` gate `documents.publish`,
kind `document.publish`), approved by `conveyor-approver` over the human-actor HTTP route
(`X-Active-Tenant: nonagentic`) with `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`, and
published (`documents.publish`) as the georgiedekker actor `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`.

| Document | Final id | Publish gate | Published (UTC) |
|---|---|---|---|
| `pi-plan` tranche-16 (`PI Plan — tranche-16`) | `01a2acac-4b83-769e-9b29-365067d39f48` | `01a2acac-bc16-7065-a988-1e30e0f785a6` | 2026-12-25T10:09:53Z |
| `pi-plan` tranche-17 (`PI Plan — tranche-17`) | `01a2acac-59b4-73db-8b23-74eee9701cd1` | `01a2acac-dd3d-71b2-ad04-8611f2e795be` | 2026-12-25T10:09:57Z |
| `pi-objectives` tranche-15 (`PI Objectives — tranche-15`) | `01a2acac-6833-7222-b52f-6f1222300147` | `01a2acac-fc41-7f64-aea9-e3957c3c339e` | 2026-12-25T10:10:01Z |
| `pi-objectives` tranche-16 (`PI Objectives — tranche-16`) | `01a2acac-7637-761a-9ea3-5f2e2ba42835` | `01a2acad-1b85-7bb6-a1f4-1091c08cb717` | 2026-12-25T10:10:06Z |
| `pi-objectives` tranche-17 (`PI Objectives — tranche-17`) | `01a2acac-8531-7177-a018-3f6fe98ae86b` | `01a2acad-39da-73de-9519-bc62fa6ddd99` | 2026-12-25T10:10:10Z |

All five read back `status: active`, `publishable: true`, `created_by_name: georgiedekker` in
`documents/<name>-documents-get.json`. Per-document inputs and outputs are
`documents/<name>-{compose-input.json,compose.out,request-publish-input.json,request-publish.out,gate-request-input.json,gate-request.out,gate-decide-input.json,gate-decide.out,gate-decide.code,publish-input.json,publish.out,documents-get.json}`.

**Identity correction.** The first compose/publish pass omitted `--actor-id` and recorded the
operator identity `FR Test` as `created_by`; those five documents (`01a2aca3-…`) and the first
closure review (`01a2aca5-…`) were unpublished (`documents.publish` `publish: false`, no new
decision required) and the same bodies re-composed and published as `georgiedekker`. The unedited
first-attempt files are in `documents/superseded-fr-test/` and
`../2026-12-25-closure-review/superseded-fr-test/` with their READMEs.

**Bodies.** Each `bodies/<category>-<unit>.md` is byte-equal to the body that was composed and
published (checked by `safet_tranches_15_17.sh` T10SAFE.2). A later draft of
`bodies/pi-objectives-tranche-15.md` reworded the dependency-risk line (18 incoming edges: 15 from
outside the tranche and 3 internal M3→M6, M4→M6, M4→M8; 5 outgoing into M7). The published body
is immutable and carries the earlier wording ("18 open `blocks` dependency edges enter the
tranche-15 projects from outside the tranche (M0, M1, M2, T9, T11, T17)"), which counts the same
18 edges but labels the three internal ones as external; the bodies file was restored to the
published text and the reworded draft is not part of the record.

## 4. Superseding T10 closure review (act 19)

Composed, requested, gated and published through the same path as the PI documents, with the T10
project id `01a1d039-0d36-70c1-a5e8-f50956c5e3f9`, category `closure-review`, unit `T10`, title
`Closure review — T10 SAFe cadence and MSP tranches (record reconciled, 2026-12-25)`.

| Field | Value |
|---|---|
| Document | `01a2acae-17ca-741d-b85c-4dfb44eeee5e` (v1, `active`, `publishable: true`) |
| Publish gate | `01a2acae-38d8-7ee5-a38c-72d9c30168e7` — approved by `conveyor-approver` under delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` |
| Published (UTC) | 2026-12-25T10:10:40Z |
| Supersedes | `01a2757e-eeed-771e-b6c5-3fbf5adb7311` (2026-12-14) |
| Pack | `docs/evidence/rework/T10/2026-12-25-closure-review/` |


## 5. Snapshot refresh and derived records (2026-12-25)

The fresh design-pack-data bundle **`ff33a12d023b4c7ced236d9e1bf36380e3f12179`** was built
read-only from the live primary at origin/main `e1da7b1dc88cd7b2c6e84eeb8de45d9ab1655bee`
(manifest sha256 `9d35ba14dfa966de4ce1f64be301833f24c1f6d974dd517a42fbd60938e49346`,
generated_at 2026-12-25T10:10:40.957342+00:00, migration 289 `produce qc result`; 2,226
published outputs, 2,227 docs pages, 83 projects, 315 governed assets), pinned in
`docs/evidence/design-pack-snapshot-pin.json` (issue `#3654`), and staged on
`refs/heads/design-pack-data` (the publisher input) with a lease. Evidence pack:
`docs/evidence/rework/3654/snapshot-refresh/` (bundle.txt, manifest.json,
bundle-manifest.json, bundle-summary.json, build.log, regen.log).

- T10 live read-backs `docs/evidence/t10/live/*.json` regenerated from the fresh snapshot and
  live actions (`approvals.list` 4,675 rows, `metrics.programme`, `benefits.realization_plan`):
  19 PI cadences materialised with 19 human approvals, 16 closed retros, 37 retro lessons
  (`t10_live_governance.sh --all` under `T10_REQUIRE_LIVE=1` exit 0). The approvals read-back
  strings are passed through the repository's `scripts/private_refs.py` redaction rule set (the
  live `approvals.list` now returns approval `description` text that names internal hosts); IDs,
  gates, decisions and statuses are untouched. The lessons check now
  scopes to the retro-derived lessons (`source` `retro`/`propose`): execution lessons raised by
  failed runs carry no cadence and are ignored by the retro-lesson rule.
- T10 receipt `docs/evidence/rework/T10.json`: **green**, 18 checks, snapshot `e1da7b1dc88c`.
  All wave-2 receipts re-probed: T6/T7/T13/T14/T15/T16/T20 green, T12 honestly red only on
  `acceptance-open`.
- `docs/evidence/claims.json` rebuilt: **project:T10 PROVEN** (2,226 output rows).
- Strict conformance audit on the fresh snapshot: 37 P0/P1 gaps (2 P0: `closed_without_closure_review`
  A1 and M1; 35 P1); the 12 T10 SAFe gaps are closed (`pi_plan_missing:tranche 16/17 PI` P0,
  `pi_cadence_missing`/`backlog_refinement_missing`/`pi_objectives_missing` tranches 15–17,
  `retro_lesson_missing:tranche 16`). `docs/evidence/conformance-baseline-blocker.json`
  `recorded_from` and gap set updated; accepted baseline untouched; `conformance-gate.sh`
  BLOCKED, not waived.
- Derived records regenerated: `docs/evidence/study-snapshot-2026-12-25/` (2,226 of 2,226
  documents, 83 projects, 321 contracts: 153 live, 167 superseded), page §5 and §8,
  `docs/plans/PROGRAMME-PROGRESS.md`, shortcut register (2,226 documents),
  `docs/evidence/design-pack-snapshot-pin.json`, T13 `output-provenance.json` (45 outputs,
  2,226 pages, commit `e1da7b1dc8…`), T10 `2026-12-16-output-provenance.json` (45 rows incl.
  the superseding closure review), and pins in `claims27.sh` (2,226), `t10_live_governance.sh`
  (19 PI cadences), `programme_progress_docs.sh`, `closure_record_reconciliation.sh`
  (RECON.14–20 retargeted to the 2026-12-25 refresh), `study_snapshot_2026_12_25.sh` and
  `scripts/ci/tests/safet_tranches_15_17.sh` (new harness, wired in `scripts/ci/design-pack.sh`).
- `docs/evidence/rework/3570/snapshot-refresh-residual.md` records the third refresh (bundle
  `ff33a12d…`).
