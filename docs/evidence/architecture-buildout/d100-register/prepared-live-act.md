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
# expected: ADR sources: 42 · rows: 111 (42 adr + 69 spec) ·
#           dispositions: approved=106, draft=4, in_review=0, superseded=1, archived=0 · check: OK

# read the live register (actions.decisions.list, paged limit 200):
# expected baseline: 118 rows, spec-d99 the last spec row, no spec-d100 and no adr-0042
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

The seed script speaks `decisions.list`, then for the absent keys `decisions.create` and
`decisions.transition` (`draft` -> `in_review` -> `approved`); `decisions.update` is the path
for an unchanged-key row whose content hash differs. Expected first apply on the measured
118-row register with the 111-row seed (42 adr + 69 spec, ADR 0041/0042 and spec-d100 included):

```
apply: created=3 updated=7 unchanged=101 transitions=6
```

(Three created: `adr-0041`, `adr-0042` and `spec-d100`, each with two transitions to
`approved`; seven seed rows whose live `meta.content_sha256` predates SPEC_V2 edits —
`spec-d24`, `spec-d26`, `spec-d27`, `spec-d50`, `spec-d68`, `spec-d79`, `spec-d85` — are
updated through `decisions.update` with `If-Match`; the other 101 seed rows are content-unchanged
and the 10 extra live rows are never touched. On the measured 119-row bundle `bf709b61bf`
(`adr-0041` already staged) the apply is `created=2 updated=7 unchanged=102 transitions=4`.)

## 2. Read-back — LIVE-PENDING

Read `decisions.list` back and assert:

- `spec-d100` exists, kind `adr`, status `approved`, title
  `D100 — PF-1 v5 principles catalogue — AP-01…AP-33`, `meta.content_sha256`
  `880035c3831fdd5df97015fa05fce121830392b46009500e663a67d76e0af0b8`;
- `adr-0042` exists, kind `adr`, status `approved`, version 3, title
  `C1-D1: improvement baseline decision record`, `meta.content_sha256`
  `77cc60d0915a552ae8dd9d8efdca82a69a084fb2c377b197dfd0e320e2dfe811`;
- the register has 121 rows (118 baseline + adr-0041 + adr-0042 + spec-d100); every pre-existing
  row keeps its id, and every row outside the seven updated spec rows keeps its `meta.content_sha256`.

## 3. Idempotent re-run — LIVE-PENDING

Re-run the same `--apply` command. Expected:

```
apply: created=0 updated=0 unchanged=111 transitions=0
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
#   spec-d100 present, approved, meta.content_sha256 880035c3...;
#   adr-0042 present, approved, meta.content_sha256 77cc60d0...; adr rows 118 -> 119 -> 121
bash scripts/ci/tests/seed_adr_register.sh docs/design/data
# expected: 111 seed rows, no missing/mismatch
```

Today (2026-12-22, before the live apply and pack refresh) the published 118-row pack reports
two P1 findings `adr_missing_row adr-0041` and `adr_missing_row adr-0042` from
`check-registers --only adr`, and `seed_adr_register.sh docs/design/data` exits 1 for the same
findings. That is recorded as `live-pending`; no harness was weakened and no pack file was
edited beyond the harness accepting the measured intermediate 119-row state (`adr-0041` only,
1 P1 finding `adr_missing_row adr-0042`, as on `refs/heads/design-pack-data` at `bf709b61bf`)
and the executed 121-row refreshed state (`d100_live_register.sh` accepts exactly the prepared
118-row, intermediate 119-row and executed 121-row shapes with exact pinned rows and refuses
any other shape).

Note: `check-registers.py --only adr` checks file-backed `docs/decisions/*.md` rows only, so
its 0 findings must be paired with the direct `governed_assets` presence check for `spec-d100`.

## What is not done here

- No live write of any kind (no `decisions.create`, `decisions.update`,
  `decisions.transition`, `--apply`, or pack publish).
- No owner disposition, no `approved_by`, no SRO or approval row.
- No edit to `docs/design/data/**`; the pack is refreshed from the live record in step 4.
