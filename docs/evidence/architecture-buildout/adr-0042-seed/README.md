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

**Status: executed 2026-12-23.** The live seed ran (`apply: created=2 updated=7 unchanged=102 transitions=4`; read-back 121 rows; idempotent re-run zero writes) and the 121-row bundle commit `472a5de788f2` was pushed to `refs/heads/design-pack-data` — see [`live-seed-executed.json`](live-seed-executed.json) and [`prepared-live-act.md`](prepared-live-act.md). This pack prepares the `governed_asset(kind='adr')` row for
`docs/decisions/0042-c1-d1-improvement-baseline.md` in the decision register, matching
`scripts/seed-adr-register.py` (key `adr-0042`, status `approved`, expected version 3). **No live
apply ran**: no `decisions.create`, `decisions.update`, `decisions.transition` or
`scripts/seed-adr-register.py --apply` call was made, no live row id is invented, and no owner or
approval row is written.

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
writes nothing: `created=0 updated=0 unchanged=111 transitions=0`. Actual live read-back remains
`live-pending`.

## 3. Live-pending reds recorded (not hidden, not fabricated)

The published design-pack snapshot on `refs/heads/design-pack-data` is now `bf709b61bf`
(2026-12-22T21:03Z): **119 `adr` rows including `adr-0041`** (approved, version 3, content_sha256
`6f46321b…`), still no `adr-0042` and no `spec-d100`. **The operator runs the live seed and the
design-pack-data refresh** (owner decision 2026-12-23); the full command pack, including the
staging push that unblocks PR CI and the post-merge publisher dispatch, is in
[`prepared-live-act.md`](prepared-live-act.md) §0–§4. Until the operator runs it:

| Harness | Measured today | Status | Cause |
|---|---|---|---|
| `bash scripts/ci/tests/register_review.sh` | exit 1 | live-pending | REGREV.3 runs `check-registers --check` over the 119-row pack; 1 P1 finding `adr_missing_row adr-0042` (2 findings on the earlier 118-row snapshot: adr-0041 + adr-0042) |
| `bash scripts/ci/tests/seed_adr_register.sh docs/design/data` | exit 1 | live-pending | the 42-source / 111-row seed is checked against the published pack; `adr_missing_row adr-0042` |
| `bash scripts/ci/tests/record_hygiene.sh` | exit 1 | live-pending | REC.1 invokes the seed test above; same finding |
| `python3 -I scripts/check-registers.py --snapshot docs/design/data --only adr` | exit 0 with 1 P1 finding `adr_missing_row adr-0042` (119 adr rows) | live-pending | the pack lacks the adr-0042 and spec-d100 rows until the live seed + pack refresh |
| `design-pack --data` adr reds | red (as above) | live-pending | carried by the harnesses above until the live acts run |

These are the honest live-pending reds; no harness assertion is weakened, no published pack file
is spec-edited, and no receipt is claimed green. The live apply on the current 119-row record
expects `created=2 updated=7 unchanged=102 transitions=4` (adr-0042 + spec-d100 created; seven
content-mismatched spec rows updated); after the operator's staging push the expected read-back
is `adr-0041` (`6f46321b…`), `adr-0042` (`77cc60d0…`, approved, version 3) and `spec-d100`
(`880035c3…`, approved), **121 `adr` rows**, `check-registers --only adr` with no `adr_missing_row`
or `adr_content_mismatch`, and `d100_live_register.sh` accepting the 119-row intermediate and
121-row executed states.

## 4. What is not claimed

- No live `adr-0042` row exists yet and no live row id is invented.
- No live seed apply, pack refresh, publish or GitHub write ran.
- No owner disposition, `approved_by`, SRO or approval row is written by this pack; ADR 0042 is
  the owner's own accepted decision record and the `decisions.*` actions have no approval gate.
