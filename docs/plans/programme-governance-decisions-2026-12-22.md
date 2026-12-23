---
document: programme-governance-decisions
title: Programme governance decisions — 2026-12-22
version: 1
status: recorded
category: programme-governance
programme: conveyor buildout
owner: owner
review_date: 2027-01-15
---

# Programme governance decisions — 2026-12-22

- Issue: #3398
- Owner: owner (conveyor programme owner)
- Recorded: 2026-12-22
- Baseline: `origin/main@16997d2dbfa583831074a3f9f121219beb259b65`; live design-pack snapshot generated `2026-12-21T08:18:20Z` (`git_sha` `6f9428ac72bdeaf2eb153f92f6740631bf70af45`), measured 2026-12-22.
- Status: recorded by the owner; the live acts below are pending operator execution. The snapshot is report-only evidence — `bash scripts/ci/tests/programme_governance_decisions.sh GOVDEC.2` reports `pending-live` and exits 3 until the refreshed snapshot observes every decision, and never attests a live state it did not observe.

## Issue ledger

The decisions below answer the 2026-12-22 programme-structure audit recorded on issue #3398: tranche 15
is `authorised` with no review (`review_missing`), tranches 16 and 17 are `planned` while carrying
units, closed tranches 0–14 still carry 49 active projects, and T18/T20 were used as tranche
numbers although both are project keys (T18 project in tranche 4, T20 project in tranche 10).

## Decisions

### D1 — Tranche 15 review = continue

- Owner: owner (2026-12-22)
- Decision: the tranche 15 review is **continue**.
- Live-app operator act: record the review through `tranches.review` on tranche 15
  (`01a249bc-72cf-700f-b323-eea5181a52b1`) with `{"decision":"continue"}`. The act requires:
  1. a published `tranche-review` document composed with `documents.compose` and published with
     `documents.publish` on P0 project `01a1dcb8-d24b-76de-b901-56fd56e001bc` (category
     `tranche-review`, unit `tranche-15`);
  2. an approval gate opened with `approvals.request` for gate `tranches.review`, action
     `tranches.review`, target `tranche/01a249bc-72cf-700f-b323-eea5181a52b1/review`, decided
     `approve` by the distinct approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) through
     `approvals.decide` under delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`;
  3. the pinned evidence object carrying a 40-character `snapshot_sha` plus the programme
     baselines, benefit status and risk register citations;
  4. the action invocation through `python3 scripts/programme-record.py --action tranches.review
     --input '{"id":"01a249bc-72cf-700f-b323-eea5181a52b1","decision":"continue","document_id":"<doc-id>","delegation_ref":"01a2021d-cca2-757c-bfc2-21bd4e4b6d85","evidence":{...}}'
     --approval-id <approval-id> --evidence <evidence-path>`.
  The `continue` review closes tranche 15 and authorises tranche 16 in the same write;
  `tranches.review` refuses a second review of a closed tranche.
- Snapshot evidence expected: tranche 15 has a recorded `continue` review and no
  `review_missing` flag.

### D2 — Tranches 16 and 17 authorised

- Owner: owner (2026-12-22)
- Decision: tranches 16 and 17 are **authorised**.
- Live-app operator act:
  1. tranche 16 (`01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`) becomes `authorised` in the same write as
     the tranche 15 `tranches.review` `continue` decision above;
  2. tranche 17 (`01a29281-cf55-7e8a-82bb-903f1b6a28e5`) is authorised by the governed
     `tranches.review` `continue` path on tranche 16: compose/publish a `tranche-review`
     document (unit `tranche-16`), request and decide the `approvals.request`/`approvals.decide`
     gate with target `tranche/01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6/review`, then invoke
     `tranches.review` on tranche 16 with `decision: continue` through
     `python3 scripts/programme-record.py --action tranches.review ...`; that review closes
     tranche 16 and authorises tranche 17 in the same write;
  3. if a `continue` review exists without the authorisation link, repair the link with
     `tranches.authorise` and `{"review_id":"<continue-review-id>"}` (it never manufactures a
     review).
  The live journal `docs/evidence/architecture-buildout/t17-activation/journal.md` already records
  the tranche 16 `continue` review closing tranche 16 and authorising tranche 17 on 2026-12-21;
  the operator verifies the current rows with `tranches.list` before any repeat, because a closed
  tranche has one review.
- Snapshot evidence expected: tranches 16 and 17 are both `authorised` (or `closed` where already
  reviewed through the governed path).

### D3 — Reopen closed tranches 1–14 that still carry active projects

- Owner: owner (2026-12-22)
- Decision: **reopen** the closed tranches that still carry **active projects** (tranches 1–14 per
  the owner decision; the 2026-12-21 snapshot also shows tranche 0 `closed` with 5 active projects —
  15 closed tranches carry 49 active projects in total).
- Live-app operator act: the deployed action registry has no `tranches.reopen`; `tranches.update`
  edits plan fields (name, entry/exit criteria, baseline_ref, review_at) only and cannot change
  state, `tranches.review` refuses a closed tranche with `409 tranche_not_reviewable`, and
  `tranches.resume` moves only `paused` → `in_review`. The served operator acts are:
  1. `projects.programme_meta` with `{"id":"<project-id>","meta":{"tranche":<authorised-tranche>}}`
     (and its `If-Match` version precondition) for each active project in a closed tranche, to
     rescope it into an authorised tranche; and
  2. creating/authorising extension or successor tranches with `tranches.create` and
     `tranches.review` where the closed tranche's active work belongs to new scope;
  3. the recorded reopen of the closed tranche row itself requires a new reviewed action or an
     approved owner change request — writing the live database directly is out of scope (#3398),
     so the tranche state remains pending-live until that governed act exists or lands.
- Snapshot evidence expected: no `closed` tranche carries active projects in the refreshed snapshot
  (every such tranche is reopened/rescoped or carries zero active projects).

### D4 — Extension tranches for the extended T18/T20 scope (and/or rescope branches)

- Owner: owner (2026-12-22)
- Decision: T18 and T20 are project keys that were used as tranche numbers (T18 project in tranche
  4, T20 project in tranche 10); the owner ruled the scope was extended after the initial spec, so
  **extension tranches** are added for the extended **T18** / **T20** scope and/or the owning
  branches are rescoped; they are **not** remapped to T4/T10.
- Live-app operator act:
  1. `tranches.create` on programme `01a1d039-0d24-7d16-ae52-4841e96ccfac` with the extension
     tranche numbers after the current plan — the open units already cite Programme Tranche 18
     and Tranche 20 — e.g.
     `{"programme_id":"01a1d039-0d24-7d16-ae52-4841e96ccfac","number":18,"name":"Tranche 18 — T18 extended scope",...}`
     and the matching tranche for T20, which creates each extension tranche `planned`; authorise
     it through the governed `tranches.review` `continue` path on its predecessor (or
     `tranches.authorise` repair);
  2. `projects.programme_meta` with
     `{"id":"01a20c80-b734-748a-b299-879ea19be681","meta":{"tranche":18}}` for project T18 and
     `{"id":"01a249bc-6380-7de8-bf09-8367397aa880","meta":{"tranche":20}}` for project T20 (and/or
     rescope the owning branch in the repository on its lane).
- Snapshot evidence expected: extension tranche row(s) numbered after 17 exist in the refreshed
  snapshot.

### D5 — Refresh the design-pack snapshot after recording (#3350)

- Owner: owner (2026-12-22)
- Decision: **refresh** the design-pack **snapshot** after recording the decisions above
  (#3350), so the served tranche/review rows and the progress dossier reflect the recorded acts.
- Live-app operator act: build a fresh bundle from the live primary with
  `CONVEYOR_BIN=<main-built conveyor> SNAPSHOT_DATABASE_URL=<read-only-live-url> BUNDLE_DIR=<fresh-bundle-dir> docs/design/scripts/publish-data.sh --data-only`,
  push it to `refs/heads/design-pack-data` with
  `git push --force-with-lease=refs/heads/design-pack-data:<sha> origin <bundle-commit>:refs/heads/design-pack-data`,
  dispatch `gh workflow run design-pack-publish.yml -R nonagenticai/conveyor --ref main -f data_ref=refs/heads/design-pack-data`,
  and refresh the derived records with `python3 scripts/verify-claims.py --build`,
  `python3 scripts/verify-claims.py --projects` and `python3 scripts/build-programme-progress.py`
  (the exact sequence is the #3350 plan).
- Snapshot evidence expected: the snapshot stamp (`msp.json` `generated_at`, or the
  `PROGRAMME-PROGRESS.md` snapshot stamp) is dated on/after 2026-12-22 and the decisions above are
  observed in it.
