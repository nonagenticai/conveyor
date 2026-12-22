# D100 prepared live act (conveyor#3183) — LIVE-PENDING

**Status: prepared, not executed.** Every command below is the prepared live step; none ran in
this local-only session. No live row and no published-pack change exist yet. No approval or
owner row is written: D100 is already decided 2026-12-19 (owner decisions R-01/R-02) and the
`decisions.*` actions have no approval gate.

Prepared row: `spec-d100`, title `D100 — PF-1 v5 principles catalogue — AP-01…AP-33`, status
`approved`, `meta.content_sha256`
`880035c3831fdd5df97015fa05fce121830392b46009500e663a67d76e0af0b8` (derived from SPEC §15.1
D100). Full content: `evidence.json` `d100_source_row`.

## 0. Preconditions (read-only, before any write)

```bash
python3 -I scripts/seed-adr-register.py --check
# expected: ADR sources: 40 · rows: 109 (40 adr + 69 spec) · check: OK

# read the live register (actions.decisions.list, paged limit 200):
# expected baseline: 118 rows, spec-d99 the last spec row, no spec-d100
```

## 1. Seed the live row — LIVE-PENDING

Transport choice (issue #3183 open question 1, default): the transport the seed script
documents, with an actor id for `--local-bin`; no approval is invented.

```bash
# HTTP transport
python3 -I scripts/seed-adr-register.py --apply \
  --url "$CONVEYOR_URL" --token "$CONVEYOR_TOKEN" --tenant nonagentic

# or branch-built binary against DATABASE_MIGRATE_URL (records --actor-id):
python3 -I scripts/seed-adr-register.py --apply \
  --local-bin "$PROGRAMME_RECORD_LOCAL_BIN" --actor-id <uuid> --tenant nonagentic
```

The seed script speaks `decisions.list`, then for the absent key `decisions.create` and
`decisions.transition` (`draft` -> `in_review` -> `approved`); `decisions.update` is the path
for an unchanged-key row whose content hash differs. Expected first apply on the 118-row
register:

```
apply: created=1 updated=0 unchanged=108 transitions=2
```

(One created `spec-d100`, two transitions to `approved`; the other 108 seed rows are
content-unchanged and never updated. No pre-existing row is altered.)

## 2. Read-back — LIVE-PENDING

Read `decisions.list` back and assert:

- `spec-d100` exists, kind `adr`, status `approved`, title
  `D100 — PF-1 v5 principles catalogue — AP-01…AP-33`, `meta.content_sha256`
  `880035c3831fdd5df97015fa05fce121830392b46009500e663a67d76e0af0b8`;
- the register has 119 rows; every pre-existing row keeps its id and `meta.content_sha256`.

## 3. Idempotent re-run — LIVE-PENDING

Re-run the same `--apply` command. Expected:

```
apply: created=0 updated=0 unchanged=109 transitions=0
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
# expected: no adr_missing_row, no adr_content_mismatch
# direct presence check over docs/design/data/artefacts.json governed_assets:
#   spec-d100 present, approved, meta.content_sha256 880035c3...; adr rows 118 -> 119
bash scripts/ci/tests/seed_adr_register.sh docs/design/data
# expected: 109 seed rows, no missing/mismatch
```

Note: `check-registers.py --only adr` checks file-backed `docs/decisions/*.md` rows only, so
its 0 findings must be paired with the direct `governed_assets` presence check for `spec-d100`.

## What is not done here

- No live write of any kind (no `decisions.create`, `decisions.update`,
  `decisions.transition`, `--apply`, or pack publish).
- No owner disposition, no `approved_by`, no SRO or approval row.
- No edit to `docs/design/data/**`; the pack is refreshed from the live record in step 4.
