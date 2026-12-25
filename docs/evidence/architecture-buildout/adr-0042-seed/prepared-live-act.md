# ADR 0042 live act (conveyor#3342) — operator runbook, EXECUTED 2026-12-23

**Status: EXECUTED 2026-12-23 (owner-authorized session-28 run).** The live seed ran: `decisions.list` precondition 119 rows (adr-0041 approved v3 6f4632…, no adr-0042/spec-d100); `seed-adr-register.py --apply` over the operator CLI reported `created=2 updated=7 unchanged=102 transitions=4`; read-back 121 rows (adr-0042 approved v3 `77cc60d0…`, id `01a2a4fc-4d12-7706-86a3-9b5ce57130af`; spec-d100 approved v3 `880035c3…`, id `01a2a4fc-9cbf-74cc-9a5d-fe40938326ff`); idempotent re-run `created=0 updated=0 unchanged=111 transitions=0`. The 121-row data-only bundle commit `472a5de788f2` was force-with-lease pushed to `refs/heads/design-pack-data` (previous `d63966eb6c`) and §4d read-backs all passed on it; the staging ref was then restored to `d63966eb6c` (119 rows) because PR #3471's branch installs the staging branch as the no-tag bootstrap and reported `adr_orphan_row adr-0042` with main lacking the 0042 source — the 121-row bundle must be re-pushed (or published by the post-merge publisher) only after the ADR-0042 source is on main. Measured evidence: [`live-seed-executed.json`](live-seed-executed.json). The post-merge `design-pack-publish` dispatch (§4c) remains pending until PR #3449 merges (main lacks docs/decisions/0041-0042 and the rebuilt claims ledger). The original prepared-only text follows for the record. Every command below is a prepared live step; none ran in
this local-only session. No live row and no published-pack change exist yet. No approval or owner
row is written: ADR 0042 is the owner's own accepted decision record (Accepted 2026-12-22, issue
#3342) and the `decisions.*` actions have no approval gate.

**Owner decision (2026-12-23):** the operator runs the live seed and the design-pack-data refresh.
This session prepared and verified only the runbook and source-side checks; no session ran
`--apply`, `publish-data.sh`, or a data-branch push.

Prepared row: `adr-0042`, title `C1-D1: improvement baseline decision record`, status `approved`,
expected version 3 after create + two transitions, `meta.content_sha256`
`77cc60d0915a552ae8dd9d8efdca82a69a084fb2c377b197dfd0e320e2dfe811` (sha256 of
`docs/decisions/0042-c1-d1-improvement-baseline.md`). Full content:
`adr-0042-seed-row.json` (`row`, `create_payload`, `governed_asset_expected`).

## 0. Preconditions (read-only, before any write)

```bash
python3 -I scripts/seed-adr-register.py --check
# expected: ADR sources: 42 · rows: 111 (42 adr + 69 spec) ·
#           dispositions: approved=106, draft=4, in_review=0, superseded=1, archived=0 · check: OK

# read the live register (actions.decisions.list, paged limit 200):
# baseline (2026-12-20): 118 rows; last SPEC decision row spec-d99; no adr-0041/0042/spec-d100.
# current published bundle: refs/heads/design-pack-data is now bf709b61bf (2026-12-22T21:03Z),
#   119 adr rows including adr-0041 (approved, version 3, content_sha256 6f46321b…), still no
#   adr-0042 and no spec-d100; its generated_at manifest predates the refresh needed for 0042.
# live state to confirm read-only before writing:
#   - adr-0041: the prompt-lane record (commit e2e57dbbf3 on
#     origin/issue/3392-prompt-parts-preparation, docs/evidence/record/adr-0041-live-seed.json)
#     observed id 01a29f84-dcf7-7d86-a97a-7fff8b684951, approved, version 3, content_sha256
#     6f46321bcfaf2d663eb8bef3a75a7b102f6ea82618ef5630fcf3ded77b829085 — matches this tree's
#     docs/decisions/0041-prompt-parts-preparation-and-improvement-loop.md; the 119-row bundle
#     confirms it is live.
#   - adr-0042 and spec-d100: confirm both absent (the 119-row bundle lacks both).
#   - The live DB schema is at migration 0238 (the data-only snapshot manifest records it); no
#     schema migration is needed for the decisions rows.
```

## 1. Seed the live row — EXECUTED 2026-12-23 (created=2 updated=7 unchanged=102 transitions=4)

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
an unchanged-key row whose content hash differs. Expected first apply on the current 119-row
live register (bundle `bf709b61bf`: adr-0041 present; adr-0042 and spec-d100 absent):

```
apply: created=2 updated=7 unchanged=102 transitions=4
```

- `created=2`: `adr-0042` and `spec-d100`, each advanced `draft` → `in_review` → `approved`
  (4 transitions).
- `updated=7`: the seven seed rows whose `meta.content_sha256` on the live record predates
  SPEC_V2 edits — `spec-d24`, `spec-d26`, `spec-d27`, `spec-d50`, `spec-d68`, `spec-d79`,
  `spec-d85` (measured against the 119-row bundle) — updated through `decisions.update`
  with `If-Match`.
- `unchanged=102`: the remaining 111 − 2 − 7 seed rows; the 10 extra live rows
  (`blueprint_states`, narrative notes, `spec-d22`, `spec-d52`, `spec-d57`) are not in the seed
  and are never touched.

Do not hard-code one count: read the `decisions.list` precondition first and assert the observed
created/updated/unchanged/transitions match the absent and mismatched keys you actually saw. If
the live record differs (e.g. prompt-lane already seeded spec-d100), record the observed counts.

## 2. Read-back — EXECUTED 2026-12-23 (121 rows: adr-0041 6f4632…, adr-0042 77cc60d0…, spec-d100 880035c3…)

Read `decisions.list` back and assert:

- `adr-0042` exists, kind `adr`, status `approved`, version 3, title
  `C1-D1: improvement baseline decision record`, `meta.content_sha256`
  `77cc60d0915a552ae8dd9d8efdca82a69a084fb2c377b197dfd0e320e2dfe811`, `meta.adr_number` 42,
  `meta.date` `2026-12-22`;
- the register has **121 rows** (119 current + adr-0042 + spec-d100); every pre-existing row keeps
  its id, and every row not in the 7 updated spec rows keeps its `meta.content_sha256`.

## 3. Idempotent re-run — EXECUTED 2026-12-23 (created=0 updated=0 unchanged=111 transitions=0)

Re-run the same `--apply` command. Expected:

```
apply: created=0 updated=0 unchanged=111 transitions=0
```

`apply_register` skips `decisions.update` when `meta.content_sha256` is unchanged and
`advance_to_approved` returns for a row already `approved`, so the second apply writes nothing.

## 4. Pack refresh and read-back — PARTIAL: bundle 472a5de788f2 pushed to staging then rolled back to d63966eb6c; post-merge dispatch pending

The published pack is generated from the live record; it is never fabricated or spec-edited.
There is a **publisher deadlock to respect**: `publish-data.sh --data-only` refuses unless HEAD is
on `origin/main`, and dispatching `design-pack-publish.yml` on main fails until main carries
`docs/decisions/0041-*.md`, `docs/decisions/0042-*.md` and the lane's claims ledger (it reports
`adr_orphan_row` for adr-0041/0042 and a missing published output). PR #3449's policy/design-data
gates read the `design-pack-data` ref, so the **pre-merge operator act is the staging push** to
that ref; the leased publisher dispatch runs **after PR #3449 merges**.

### 4a. Build the data-only bundle from the live record — EXECUTED 2026-12-23 (bundle `472a5de788f2`)

Use a detached `origin/main` checkout (e.g. `/tmp/c4-main-snapshot` at the current origin/main)
with a binary built from this lane or main, and a read-only tunnel to the live primary:

```bash
# from the on-main checkout; HEAD must be a commit on origin/main (publish-data guard)
CONVEYOR_BIN=<branch-built conveyor> SNAPSHOT_DATABASE_URL=<read-only live url> \
  docs/design/scripts/publish-data.sh --data-only
# expected: bundle written with ~2,200 outputs, 121 adr rows (119 current incl. adr-0041 +
#           adr-0042 + spec-d100), includes adr-0042 (approved, version 3, meta.content_sha256
#           77cc60d0…) and spec-d100 (approved, 880035c3…); the script prints the bundle commit
#           SHA and the exact push/dispatch lines.
```

### 4b. Pre-merge operator staging push — PR gates read the tracked pin (session 29)

`refs/heads/design-pack-data` is a staging ref (the protected live ref is `design-pack-live`).
Since #3463 PR gates install the immutable `design-pack-data-at/<main-sha>` tag at/below their
base, never the mutable staging ref; the tag `design-pack-data-at/f126073c62` (bundle
`546c5200cd`) still carries 119 ADR rows and lacks adr-0042. A register-advancing PR therefore
pins its bundle commit in the tracked file `docs/evidence/design-pack/pin.json`
(`schema: design-pack-pin/v1`, `bundle: 472a5de788f219bd330c2f09bc829bb02a6f560f`, the 121-row
bundle from 4a). `scripts/ci/resolve-design-pack-data.sh` reads that file before the base-tag
walk and accepts the pinned commit when it is reachable from (or equal to)
`refs/heads/design-pack-data` — the freshly fetched remote-tracking ref or a local branch ref.
A malformed pin fails closed (exit 1); an unreachable or absent pinned commit warns and falls
through to the base-tag walk (the pin is a self-expiring override, so the file can stay in a
merged tree once a published tag carries the row). In the lane the pin file was added in
session 29 (`77a41025bf`).

**Pre-merge operator act (GitHub write — next session):** push the pinned bundle commit to the
staging ref, force-with-lease on the observed sha, so CI's fetch of
`refs/heads/design-pack-data` contains it:

```bash
git ls-remote origin refs/heads/design-pack-data
# observed d63966eb6c… (119 rows) at session 29; push the pinned 121-row bundle commit:
git push origin "472a5de788f219bd330c2f09bc829bb02a6f560f:refs/heads/design-pack-data" \
  --force-with-lease=refs/heads/design-pack-data:<sha-from-ls-remote>
```

Locally the same act is mirrored without a push: `git update-ref refs/heads/design-pack-data
472a5de788f219bd330c2f09bc829bb02a6f560f`; then `bash scripts/ci/resolve-design-pack-data.sh`
prints the pinned commit and `PACK_DATA_PIN=1 bash scripts/ci/design-pack.sh --data` installs it
(the installer still hash-verifies the bundle manifest and refuses branch refs; a PR without the
pin file keeps the base-tag path unchanged). With the bundle reachable, PR #3449 CI's `policy`,
`design-data` and `design-pack` install the 121-row bundle (adr-0041 + adr-0042 + spec-d100).

### 4c. Post-merge leased publisher dispatch

After PR #3449 merges to main (sources + claims ledger on main) and the pinned 121-row bundle
is on `refs/heads/design-pack-data` (4b):

```bash
gh workflow run design-pack-publish.yml -R nonagenticai/conveyor --ref main \
  -f data_ref=refs/heads/design-pack-data
python3 scripts/ci/check-study-freshness.py --live
```

The publisher installs the staging bundle on main (now carrying `docs/decisions/0042-*.md`, so
`adr_orphan_row` no longer fires), rebuilds the source-derived half, publishes
`design-pack-live` (121 ADR rows, governed assets 313 → 315) and tags
`design-pack-data-at/<main-sha>`; after that a follow-up can drop the pin file from the lane
because the base tag carries the row.

### 4d. Read-back and verification

On the lane/PR checkout with the refreshed bundle installed (`bash scripts/ci/fetch-design-pack.sh
&& bash scripts/ci/install-design-pack-data.sh refs/heads/design-pack-data`):

```bash
python3 -I scripts/check-registers.py --check
# expected: exit 0, findings 0, adr rows 121 (no adr_missing_row / adr_content_mismatch)
python3 -I scripts/check-registers.py --snapshot docs/design/data --only adr
# expected: no findings; adr-0041 and adr-0042 present, approved, version 3
# direct presence check over docs/design/data/artefacts.json governed_assets:
#   adr-0041 content_sha256 6f46321b…, adr-0042 content_sha256 77cc60d0…, spec-d100 approved
bash scripts/ci/tests/seed_adr_register.sh docs/design/data
# expected: exit 0 (111 seed rows, no missing/mismatch)
bash scripts/ci/tests/register_review.sh
# expected: exit 0
bash scripts/ci/tests/record_hygiene.sh
# expected: exit 0
bash scripts/ci/tests/d100_live_register.sh
# expected: exit 0 — the harness accepts the prepared 118-row state, the intermediate 119-row
#           state (adr-0041 staged) and the executed 121-row state with exact content/status
#           assertions; any other pack shape fails closed
```

Note: `d100_live_register.sh` and `docs/evidence/architecture-buildout/d100-register/` were
originally prepared-state-only (118 rows). The PR updates the harness to accept the 119-row
intermediate state (prompt-lane adr-0041 staged — the current `design-pack-data` ref `bf709b61bf`)
and the executed 121-row state with exact fail-closed assertions, so the refreshed snapshot does
not red CI.

## 5. Post-execution state (measured 2026-12-24, offline on the local 121-row snapshot)

The live apply is executed; with the 121-row bundle `472a5de788f2` installed locally as
`docs/design/data`, `check-registers.py --snapshot docs/design/data --only adr` reports 0 findings
(121 adr rows), `register_review.sh`, `seed_adr_register.sh docs/design/data`, `record_hygiene.sh`
and `d100_live_register.sh` all exit 0 (see README §3). The staging ref is rolled back to the
119-row head `d63966eb6c`, so CI reading the staging bootstrap stays on the pre-seed state until
the 121-row bundle is re-pushed. For the historical record, before the live apply and pack refresh:

- On the current published 119-row `design-pack-data` bundle (`bf709b61bf`, adr-0041 staged),
  `check-registers --check` reports **1** P1 finding `adr_missing_row adr-0042` (the bundle still
  carries no adr-0042 row and no spec-d100 row). The gitignored local planning snapshot was
  118 rows and reported 2 (adr-0041 + adr-0042).
- `bash scripts/ci/tests/register_review.sh` exits **1** — REGREV.3's `check-registers --check`
  over the installed pack carries that finding.
- `bash scripts/ci/tests/seed_adr_register.sh docs/design/data` exits **1** for the same
  `adr_missing_row adr-0042` finding (plus adr-0041 on a 118-row snapshot).
- `bash scripts/ci/tests/record_hygiene.sh` exits **1** through REC.1's seed test.
- `design-pack --data` therefore carries these adr reds; they stay `live-pending` until the live
  `--apply` and the 121-row pack refresh above run. No harness was weakened and no pack file was
  edited to hide them.

## What is not done here

- The live write did run (decisions.create/update/transition via `--apply`, 121 rows); no pack
  publish to `design-pack-live` and no post-merge publisher dispatch has run.
- No owner disposition, no `approved_by`, no SRO or approval row.
- No edit to `docs/design/data/**`; the pack is refreshed from the live record in step 4.
