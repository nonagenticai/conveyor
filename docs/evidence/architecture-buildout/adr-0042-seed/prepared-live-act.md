# ADR 0042 prepared live act (conveyor#3342) — LIVE-PENDING

**Status: prepared, not executed.** Every command below is a prepared live step; none ran in
this local-only session. No live row and no published-pack change exist yet. No approval or owner
row is written: ADR 0042 is the owner's own accepted decision record (Accepted 2026-12-22, issue
#3342) and the `decisions.*` actions have no approval gate.

Prepared row: `adr-0042`, title `C1-D1: improvement baseline decision record`, status `approved`,
expected version 3 after create + two transitions, `meta.content_sha256`
`77cc60d0915a552ae8dd9d8efdca82a69a084fb2c377b197dfd0e320e2dfe811` (sha256 of
`docs/decisions/0042-c1-d1-improvement-baseline.md`). Full content:
`adr-0042-seed-row.json` (`row`, `create_payload`, `governed_asset_expected`).

## 0. Preconditions (read-only, before any write)

```bash
python3 -I scripts/seed-adr-register.py --check
# expected: ADR sources: 41 · rows: 110 (41 adr + 69 spec) ·
#           dispositions: approved=105, draft=4, in_review=0, superseded=1, archived=0 · check: OK

# read the live register (actions.decisions.list, paged limit 200):
# baseline (2026-12-20): 118 rows; last SPEC decision row spec-d99; no adr-0042 / spec-d100
```

## 1. Seed the live row — LIVE-PENDING

Transport choice: the transport the seed script documents, with an actor id for `--local-bin`;
no approval is invented.

```bash
# HTTP transport
python3 -I scripts/seed-adr-register.py --apply \
  --url "$CONVEYOR_URL" --token "$CONVEYOR_TOKEN" --tenant nonagentic

# or branch-built binary against DATABASE_MIGRATE_URL (records --actor-id):
python3 -I scripts/seed-adr-register.py --apply \
  --local-bin "$PROGRAMME_RECORD_LOCAL_BIN" --actor-id <uuid> --tenant nonagentic
```

The seed script speaks `decisions.list`, then for the absent keys `decisions.create` and
`decisions.transition` (`draft` → `in_review` → `approved`); `decisions.update` is the path for
an unchanged-key row whose content hash differs. Expected first apply on the 118-row baseline:

```
apply: created=2 updated=0 unchanged=108 transitions=4
```

(One created `adr-0042` and one created `spec-d100`, each with two transitions to `approved`; the
other 108 seed rows are content-unchanged and never updated. No pre-existing row is altered. If
spec-d100 is already present, adr-0042 alone is `created=1 updated=0 unchanged=109 transitions=2`.)

## 2. Read-back — LIVE-PENDING

Read `decisions.list` back and assert:

- `adr-0042` exists, kind `adr`, status `approved`, version 3, title
  `C1-D1: improvement baseline decision record`, `meta.content_sha256`
  `77cc60d0915a552ae8dd9d8efdca82a69a084fb2c377b197dfd0e320e2dfe811`, `meta.adr_number` 42,
  `meta.date` `2026-12-22`;
- the register has 120 rows (118 baseline + adr-0042 + spec-d100); every pre-existing row keeps
  its id and `meta.content_sha256`.

## 3. Idempotent re-run — LIVE-PENDING

Re-run the same `--apply` command. Expected:

```
apply: created=0 updated=0 unchanged=110 transitions=0
```

`apply_register` skips `decisions.update` when `meta.content_sha256` is unchanged and
`advance_to_approved` returns for a row already `approved`, so the second apply writes nothing.

## 4. Pack refresh and read-back — LIVE-PENDING

The published pack is generated from the live record; it is never fabricated or spec-edited.

```bash
# regenerate the data-only bundle from the live DB (read-only snapshot transaction):
CONVEYOR_BIN=<branch-built conveyor> SNAPSHOT_DATABASE_URL=<read-only url> \
  docs/design/scripts/publish-data.sh --data-only
# install the bundle through the leased design-pack publisher (the workflow's one writer)
```

Then read back:

```bash
python3 -I scripts/check-registers.py --snapshot docs/design/data --only adr
# expected: no adr_missing_row, no adr_content_mismatch; adr rows 118 -> 120
# direct presence check over docs/design/data/artefacts.json governed_assets:
#   adr-0042 present, approved, version 3, meta.content_sha256 77cc60d0...
bash scripts/ci/tests/seed_adr_register.sh docs/design/data
# expected: 110 seed rows, no missing/mismatch
bash scripts/ci/tests/register_review.sh
# expected: exit 0 once the published pack carries adr-0042
```

## 5. Live-pending reds today (measured 2026-12-22, offline)

Before the live apply and pack refresh:

- `bash scripts/ci/tests/register_review.sh` exits **1** — REGREV.3's
  `check-registers --check` over the published pack reports 1 P1 finding `adr_missing_row
  adr-0042` (the pack snapshot generated 2026-12-21T20:41:58.858628+00:00 carries no adr-0042 row).
- `bash scripts/ci/tests/seed_adr_register.sh docs/design/data` exits **1** for the same
  `adr_missing_row adr-0042` finding.
- `design-pack --data` therefore carries these adr-0042 reds; they stay `live-pending` until the
  live `--apply` and the pack refresh above run. No harness was weakened and no pack file was
  edited to hide them.

## What is not done here

- No live write of any kind (no `decisions.create`, `decisions.update`,
  `decisions.transition`, `--apply`, or pack publish).
- No owner disposition, no `approved_by`, no SRO or approval row.
- No edit to `docs/design/data/**`; the pack is refreshed from the live record in step 4.
