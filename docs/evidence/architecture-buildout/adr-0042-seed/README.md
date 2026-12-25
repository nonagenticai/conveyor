---
document: architecture-buildout/adr-0042-seed
version: 1
status: executed-live
category: evidence-pack
owner: programme-architect
reviewer: programme owner / Architecture Board
review_date: 2027-01-15
---

# ADR 0042 offline seed prep — C1-D1 improvement baseline decision record (conveyor#3342)

**Status: executed 2026-12-23 (owner-authorized session 28).** The live apply ran against the
live register: `decisions.list` precondition 119 rows (adr-0041 approved v3 `6f46321b…`, no
adr-0042/spec-d100); `seed-adr-register.py --apply` returned `created=2 updated=7 unchanged=102
transitions=4`; read-back 121 rows with `adr-0042` approved v3 `77cc60d0…` and `spec-d100`
approved v3 `880035c3…` (ids `01a2a4fc-4d12-7706-86a3-9b5ce57130af` and
`01a2a4fc-9cbf-74cc-9a5d-fe40938326ff`); the idempotent re-run returned `created=0 updated=0
unchanged=111 transitions=0` — see [`live-seed-executed.json`](live-seed-executed.json) and
[`prepared-live-act.md`](prepared-live-act.md). The 121-row data bundle commit `472a5de788f2`
was pushed to `refs/heads/design-pack-data` and then **rolled back** to the previous staging head
`d63966eb6c` (`rolled_back: true` in `live-seed-executed.json`): the concurrent PR #3471 branch
installs the staging branch as its no-tag bootstrap and its policy job failed
`adr_orphan_row adr-0042` because `docs/decisions/0042-c1-d1-improvement-baseline.md` is not yet
on `main`. The 121-row bundle was therefore rolled back and the publisher is pending PRs
#3647/#3648 (the `design-pack-publish` shallow-clone DBT.2 fix); re-push the 121-row bundle to the
staging ref once the decision sources land on main (and before the post-merge
`design-pack-publish` dispatch). No owner or approval row is written:
ADR 0042 is the owner's own accepted decision record and the `decisions.*` actions have no
approval gate. The row for
`docs/decisions/0042-c1-d1-improvement-baseline.md` matches
`scripts/seed-adr-register.py` (key `adr-0042`, status `approved`, version 3).

Machine-readable prepared row: [`adr-0042-seed-row.json`](adr-0042-seed-row.json). Prepared live
act: [`prepared-live-act.md`](prepared-live-act.md).

## 1. Seed register state (offline, 2026-12-22)

`python3 -I scripts/seed-adr-register.py --check` exits 0:

- `ADR sources: 42` — includes `docs/decisions/0042-c1-d1-improvement-baseline.md` (Accepted
  2026-12-22, issue #3342, owner decision Option A).
- `SPEC_V2 decisions: 88 (19 recorded by an ADR, 69 unrecorded)`.
- `rows: 111 (42 adr + 69 spec)`.
- `dispositions: approved=106, draft=4, in_review=0, superseded=1, archived=0`.
- `check: OK`.

The ADR row is derived from the source file exactly as `parse_adr` builds it: key `adr-0042`,
title `C1-D1: improvement baseline decision record`, status `approved`, `meta.adr_number` 42,
`meta.date` / `meta.decided_at` `2026-12-22`, `meta.content_sha256`
`77cc60d0915a552ae8dd9d8efdca82a69a084fb2c377b197dfd0e320e2dfe811` = sha256 of the file bytes,
`meta.deciders` `["the programme owner"]`. The prepared `governed_asset` shape carries
`kind='adr'`, `status='approved'`, `id: null` (assigned by `decisions.create` live) and expected
`version: 3` (create as draft version 1, then `decisions.transition` draft → in_review →
approved). The prepared row was validated offline against `build_register` and the file digest
(see the validation note in this session's handoff); no fabricated id or version row is written
to the live record.

## 2. Prepared live act — live-pending

See [`prepared-live-act.md`](prepared-live-act.md). On the current 119-row published record
(`bf709b61bf`, `adr-0041` staged; adr-0042 and spec-d100 absent), a first
`scripts/seed-adr-register.py --apply` with the 111-row seed expects
`created=2 updated=7 unchanged=102 transitions=4` (adr-0042 + spec-d100 created, two transitions
each; seven content-mismatched spec rows updated through `decisions.update`); a second apply
writes nothing: `created=0 updated=0 unchanged=111 transitions=0`. The live read-back is recorded in
[`live-seed-executed.json`](live-seed-executed.json): 121 adr rows with `adr-0041` (`6f46321b…`),
`adr-0042` (`77cc60d0…`, approved, version 3) and `spec-d100` (`880035c3…`, approved).

## 3. Snapshot state, read-backs and the staging rollback

The live seed is executed (121 rows); the published staging ref `refs/heads/design-pack-data` was
rolled back to `d63966eb6c` (119 rows, 2026-12-22T14:18Z) after the 121-row bundle `472a5de788f2`
tripped the unrelated PR #3471 branch policy (`adr_orphan_row adr-0042`, since removed on the lane
by the decision sources). `design-pack-live` stays at `e17e5f33` (118 rows) until the post-merge
publisher dispatch, which requires the lane's `docs/decisions/0041`–`0042` and this claims ledger
to be on `main` first; the publisher is pending PRs #3647/#3648 (the `design-pack-publish`
shallow-clone DBT.2 fix). The staging re-push of `472a5de788f2` is held until then (do not re-push
while PR #3471's branch is the bootstrap). Full command pack: [`prepared-live-act.md`](prepared-live-act.md)
§0–§4.

Measured against the 121-row bundle installed locally as `docs/design/data` (gitignored):

| Harness | Measured | Status | Cause |
|---|---|---|---|
| `python3 -I scripts/check-registers.py --snapshot docs/design/data --only adr` | exit 0, 0 findings, 121 adr rows | green | adr-0042 + spec-d100 present and content-matched |
| `bash scripts/ci/tests/register_review.sh` | exit 0, REGREV.3 PASS | green | four-group gate agrees the gap did not grow |
| `bash scripts/ci/tests/seed_adr_register.sh docs/design/data` | exit 0, OK — 17 self-test checks, 111 seed rows, live adr rows >= 111 | green | no missing/mismatch |
| `bash scripts/ci/tests/record_hygiene.sh` | exit 0, all fixtures passed | green | REC.1 seed check passes on 121 rows |
| `bash scripts/ci/tests/d100_live_register.sh` | exit 0, D100REG.2 executed pack 121 adr rows | green | adr-0041, adr-0042 and spec-d100 approved v3 |
| `design-pack --data` adr checks on the rolled-back staging bootstrap | live-pending | red on the 119-row bootstrap | the staging ref carries the rolled-back 119-row bundle; resolved by the re-push after the decision sources land on main |

No harness assertion is weakened and no published pack file is spec-edited. The live apply on the
119-row record returned `created=2 updated=7 unchanged=102 transitions=4`; after the staging
re-push the read-back is `adr-0041` (`6f46321b…`), `adr-0042` (`77cc60d0…`, approved, version 3)
and `spec-d100` (`880035c3…`, approved), **121 `adr` rows**, `check-registers --only adr` with no
`adr_missing_row` or `adr_content_mismatch`, and `d100_live_register.sh` accepting the 119-row
intermediate and 121-row executed states.

## 4. What is not claimed

- The live `adr-0042` row exists (id `01a2a4fc-4d12-7706-86a3-9b5ce57130af`, approved v3, content
  sha256 `77cc60d0…`), created by the executed seed; `spec-d100` likewise
  (`01a2a4fc-9cbf-74cc-9a5d-fe40938326ff`). No row id is invented.
- The live seed apply ran 2026-12-23; the staging-ref push of the 121-row bundle was rolled
  back to `d63966eb6c`; no publish to `design-pack-live` ran and the post-merge publisher is
  pending PRs #3647/#3648 (the `design-pack-publish` shallow-clone DBT.2 fix).
- No owner disposition, `approved_by`, SRO or approval row is written by this pack; ADR 0042 is
  the owner's own accepted decision record and the `decisions.*` actions have no approval gate.
