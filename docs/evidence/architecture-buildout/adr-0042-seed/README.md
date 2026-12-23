---
document: architecture-buildout/adr-0042-seed
version: 1
status: prepared-live-pending
category: evidence-pack
owner: programme-architect
reviewer: programme owner / Architecture Board
review_date: 2027-01-15
---

# ADR 0042 offline seed prep — C1-D1 improvement baseline decision record (conveyor#3342)

**Status: prepared, live-pending.** This pack prepares the `governed_asset(kind='adr')` row for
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

See [`prepared-live-act.md`](prepared-live-act.md). On the 118-row live-register baseline
(read-only `decisions.list`, 2026-12-20), a first `scripts/seed-adr-register.py --apply` with the
now 111-row seed expects `created=3 updated=0 unchanged=108 transitions=6` (adr-0042 and
spec-d100, each advanced draft → in_review → approved); a second apply writes nothing:
`created=0 updated=0 unchanged=111 transitions=0`. Actual live read-back remains `live-pending`.

## 3. Live-pending reds recorded (not hidden, not fabricated)

The published design-pack snapshot `docs/design/data/artefacts.json` was generated
2026-12-21T20:41:58.858628+00:00, before ADR 0042 existed; it carries 118 `adr` rows and no `adr-0042` row.
Until the live row is seeded and the published pack is refreshed from the live record:

| Harness | Measured today | Status | Cause |
|---|---|---|---|
| `bash scripts/ci/tests/register_review.sh` | exit 1 | live-pending | REGREV.3 runs `check-registers --check` over the published pack; 2 P1 findings `adr_missing_row adr-0041` and `adr_missing_row adr-0042` |
| `bash scripts/ci/tests/seed_adr_register.sh docs/design/data` | exit 1 | live-pending | the 42-source / 111-row seed is checked against the 118-row published pack; `adr_missing_row adr-0042` |
| `python3 -I scripts/check-registers.py --snapshot docs/design/data --only adr` | exit 0 with 2 P1 findings `adr_missing_row adr-0041` and `adr_missing_row adr-0042` (118 adr rows) | live-pending | the pack lacks the adr-0042 row until the live seed + pack refresh |
| `design-pack --data` adr-0042 red | red (as above) | live-pending | carried by the two harnesses above until the live acts run |

These are the honest live-pending reds; no harness assertion is weakened, no published pack file
is spec-edited, and no receipt is claimed green. After the live apply and pack refresh the
expected read-back is `adr-0042` present (`kind='adr'`, `status='approved'`, version 3, meta
content hash `77cc60d0…`), `adr` rows 118 → 120 (adr-0042 plus spec-d100 once both are seeded), and
`check-registers --only adr` with no `adr_missing_row` or `adr_content_mismatch`.

## 4. What is not claimed

- No live `adr-0042` row exists yet and no live row id is invented.
- No live seed apply, pack refresh, publish or GitHub write ran.
- No owner disposition, `approved_by`, SRO or approval row is written by this pack; ADR 0042 is
  the owner's own accepted decision record and the `decisions.*` actions have no approval gate.
