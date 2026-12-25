---
document: architecture-buildout/d100-register
version: 1
status: prepared-live-pending
category: evidence-pack
owner: programme-architect
reviewer: programme owner / Architecture Board
review_date: 2027-01-15
---

# D100 live decision register and published pack — prepared act and evidence (conveyor#3183)

**Status: prepared, live-pending.** This pack prepares the two parts of #3183: seeding the
PF-1 v5 decision row `spec-d100` into the live decision register, and refreshing the published
design pack so it carries that live row.

- **No live `spec-d100` row is written.** No `decisions.create`, `decisions.update`,
  `decisions.transition` or `scripts/seed-adr-register.py --apply` call ran. The live register
  state below is the issue's 2026-12-20 read-only `decisions.list` baseline; a fresh live
  read-back is `live-pending`.
- **No published pack change is made.** `docs/design/data/artefacts.json` is generated from the
  live record; it is not fabricated or spec-edited. Measured today, it carries no `spec-d100`.
- **No owner or approval row is written.** D100 is already decided 2026-12-19 (owner decisions
  R-01/R-02); the `decisions.*` actions have no approval gate. No session signs for the owner.

Machine-readable evidence: [`evidence.json`](evidence.json). Exact prepared commands:
[`prepared-live-act.md`](prepared-live-act.md).

## 1. Measured state (2026-12-22, local, read-only)

| Fact | Measured value |
|---|---|
| Seed check `python3 -I scripts/seed-adr-register.py --check` | exit 0 — `ADR sources: 42` (ADR 0042 landed 2026-12-22), `SPEC_V2 decisions: 88 (19 recorded by an ADR, 69 unrecorded)`, `rows: 111 (42 adr + 69 spec)`, `dispositions: approved=106, draft=4, in_review=0, superseded=1, archived=0`, `check: OK` |
| Seed contains `spec-d100` | yes (SPEC §15.1 D100, line 2871) |
| Prepared row key / title | `spec-d100` / `D100 — PF-1 v5 principles catalogue — AP-01…AP-33` |
| Prepared row status | `approved` (`status_line: approved`, date `2026-12-20`) |
| Prepared `meta.content_sha256` | `880035c3831fdd5df97015fa05fce121830392b46009500e663a67d76e0af0b8` |
| Published pack `docs/design/data/artefacts.json` | `generated_at` `2026-12-21T20:41:58.858628+00:00`, 311 governed assets, 118 `adr` rows, last spec key `spec-d99`, **`spec-d100` absent** |
| `python3 -I scripts/check-registers.py --snapshot docs/design/data --only adr` | exit 0 — 2 P1 findings `adr_missing_row adr-0041` and `adr_missing_row adr-0042`, `adr_rows` 118 (the 2026-12-21 published pack lacks the ADR 0042 row; live-pending until refresh). **Also not a clean pass for D100**: `check_adrs` compares file-backed `docs/decisions/*.md` rows only; for SPEC `spec-dNN` rows it iterates keys/status only and never checks presence or content against SPEC |
| `bash scripts/ci/tests/seed_adr_register.sh docs/design/data` | exit 1 — the 17 self-test checks and `pack adr rows 118 >= 111` checks pass, then `check-registers` reports 2 P1 findings `adr_missing_row adr-0041` and `adr_missing_row adr-0042` on the 118-row published pack (live-pending until the pack refresh; the seed test's pin checks are the 111-row / 41-adr register). Does not check SPEC rows in the pack |
| Live register (issue #3183 baseline, `decisions.list` 2026-12-20) | 118 rows, `spec-d99` last SPEC decision row, no `spec-d100` and no `adr-0042`; not re-read here — `live-pending` |

## 2. The prepared `spec-d100` row (derived from SPEC §15.1 D100)

- `key`: `spec-d100`
- `title`: `D100 — PF-1 v5 principles catalogue — AP-01…AP-33`
- `status`: `approved`
- `meta`: `source=docs/SPEC_V2.md`, `spec_section=15.1`, `spec_decision=D100`,
  `status_line=approved`, `date=2026-12-20`,
  `content_sha256=880035c3831fdd5df97015fa05fce121830392b46009500e663a67d76e0af0b8`
- `body`: the SPEC §15.1 D100 answer cell verbatim (see `evidence.json`
  `d100_source_row.body`), naming AP-01…AP-33, the PF-1 v5 artefact
  `01a29265-dc42-7a32-9421-fda93f18518e`, project PLATFORM
  `01a1d039-0d39-79ce-84b6-1173b94bc67f`, superseding v4
  `01a26a20-e88e-71d6-87b4-8aaacace8015`, the snapshot
  `docs/architecture/principles/catalogue.v5.json`, and the old-to-new crosswalk.

The `content_sha256` is the seed script's `sha256_text(key, decision_title, decision_body,
status, superseded_by, amended_by)` digest over the SPEC source, not a file digest.

## 3. The two live-pending steps

1. **Seed the live row** — `scripts/seed-adr-register.py --apply` through `decisions.list`,
   `decisions.create`, `decisions.transition` (advance to `approved`; `decisions.update` is the
   idempotent-update path for a changed row). The 111-row seed (42 adr + 69 spec, ADR 0041/0042
   and spec-d100 included) against the measured 118-row snapshot creates 3 (adr-0041, adr-0042,
   spec-d100), updates the 7 content-mismatched spec rows (spec-d24, 26, 27, 50, 68, 79, 85) and
   leaves 101 unchanged: `created=3 updated=7 unchanged=101 transitions=6`. Against the measured
   119-row bundle `bf709b61bf` (adr-0041 staged) it is `created=2 updated=7 unchanged=102
   transitions=4`. A second apply writes nothing: `created=0 updated=0 unchanged=111
   transitions=0`. Exact commands: [`prepared-live-act.md`](prepared-live-act.md).
2. **Refresh and read back the published pack** — after the live rows exist, regenerate the
   data-only bundle from the live record into the leased design-pack publisher, then read back
   `spec-d100` (and `adr-0042`) in `governed_assets` and a clean `check-registers --only adr`.
   Expected `adr` rows 118 -> 119 once `adr-0041` is carried (measured on
   `refs/heads/design-pack-data` at `bf709b61bf`) and 119 -> 121 once `adr-0042` and
   `spec-d100` are seeded (plus the 7 updated spec rows). Until then the published 118-row pack
   reports 2 P1 findings (`adr_missing_row adr-0041` and `adr_missing_row adr-0042`); the
   current 119-row bundle reports 1 (`adr_missing_row adr-0042`) — live-pending.

## 4. Harness

`bash scripts/ci/tests/d100_live_register.sh D100REG.1` and `D100REG.2` — offline/static,
exit 0 for the prepared 118-row state, the measured intermediate 119-row state and the
executed 121-row refreshed pack. They verify the SPEC source row and prepared row hash, the
111-row seed expectation (42 adr + 69 spec, approved 106), the prepared live act (`--apply`,
`decisions.create`/`decisions.update`, idempotent re-run), and the published pack against
exactly three accepted shapes:

- **A — prepared:** 118 adr rows, no `adr-0041`/`adr-0042`/`spec-d100`, last spec key
  `spec-d99`; `check-registers --only adr` exit 0 with exactly the 2 P1 findings
  `adr_missing_row adr-0041` and `adr_missing_row adr-0042`; `seed_adr_register.sh` exits 1
  for the same rows.
- **B — intermediate:** 119 adr rows carrying `adr-0041` only (`approved`, version 3,
  `meta.content_sha256 6f46321bcfaf2d663eb8bef3a75a7b102f6ea82618ef5630fcf3ded77b829085`),
  no `adr-0042`, no `spec-d100`, last spec key `spec-d99`; `check-registers --only adr`
  exit 0 with exactly 1 P1 finding `adr_missing_row adr-0042`; `seed_adr_register.sh`
  exits 1 naming `adr-0042`. (Measured on `refs/heads/design-pack-data` at `bf709b61bf`,
  119 adr rows.)
- **C — executed:** 121 adr rows including `adr-0041` (`approved`, version 3, `content_sha256
  6f46321bcfaf2d663eb8bef3a75a7b102f6ea82618ef5630fcf3ded77b829085`), `adr-0042`
  (`approved`, version 3, `content_sha256
  77cc60d0915a552ae8dd9d8efdca82a69a084fb2c377b197dfd0e320e2dfe811`) and `spec-d100`
  (`approved`, version 3, `content_sha256
  880035c3831fdd5df97015fa05fce121830392b46009500e663a67d76e0af0b8`), last spec key
  `spec-d100` (compared numerically, so `spec-d100` > `spec-d99`); `check-registers --check`
  exits 0 with 0 findings and `adr_rows` 121; `seed_adr_register.sh` exits 0.

Any other pack shape (118+`adr-0042`, 119+`adr-0042` without `spec-d100`, 120, 122, missing
row, wrong hash/status/version, content mismatch, stale `spec-d99` last spec key) fails
closed with a reason. The snapshot directory defaults to `docs/design/data`; set
`VERIFY_SNAPSHOT=<data dir>` to check another materialised snapshot (missing files still fail
closed).

Negative fixtures: an invented live row claimed present, a hash mismatch, a session-signed
owner/approval, a missing `spec-d100` pack claimed present or clean, a 0-finding claim while
2 findings are measured, an evidence block pinning a wrong executed version, and 21
other-shape pack fixtures (wrong `adr-0041`/`adr-0042`/`spec-d100` content hash, status and
version; 118+`adr-0042`; 119+`adr-0042` without `spec-d100`; 120; 122; 119 with no
`adr-0041`; 119 with `spec-d100` only; 118 carrying `adr-0041`; 121 missing `adr-0041`,
`adr-0042` or `spec-d100`; stale `spec-d99` last spec key; intermediate wrong `adr-0041`
hash/version) are all refused.

## 5. What is not claimed

- No live `spec-d100` row exists yet (not measured here; status `live-pending`).
- The prepared published pack (`docs/design/data`) carries none of `adr-0041`, `adr-0042`
  or `spec-d100`; the 2-finding `check-registers` run (`adr_missing_row adr-0041` and
  `adr_missing_row adr-0042`) is recorded honestly as live-pending, not as a clean pass.
- `refs/heads/design-pack-data` at `bf709b61bf` was measured at 119 adr rows (adr-0041 only,
  1 P1 finding `adr_missing_row adr-0042`); the harness accepts that intermediate shape.
- The prepared 111-row seed includes ADR 0041 and ADR 0042; the pack refresh and fresh live
  read-back remain live-pending. The harness accepts the executed 121-row shape once the
  operator's refresh lands; this evidence pack does not claim that refresh happened.
- No owner disposition, `approved_by`, SRO or approval row is written by this pack.
