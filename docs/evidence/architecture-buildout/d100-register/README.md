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
| Seed check `python3 -I scripts/seed-adr-register.py --check` | exit 0 — `ADR sources: 40`, `SPEC_V2 decisions: 88 (19 recorded by an ADR, 69 unrecorded)`, `rows: 109 (40 adr + 69 spec)`, `check: OK` |
| Seed contains `spec-d100` | yes (SPEC §15.1 D100, line 2871) |
| Prepared row key / title | `spec-d100` / `D100 — PF-1 v5 principles catalogue — AP-01…AP-33` |
| Prepared row status | `approved` (`status_line: approved`, date `2026-12-20`) |
| Prepared `meta.content_sha256` | `880035c3831fdd5df97015fa05fce121830392b46009500e663a67d76e0af0b8` |
| Published pack `docs/design/data/artefacts.json` | `generated_at` `2026-12-21T08:18:20Z`, 311 governed assets, 118 `adr` rows, last spec key `spec-d99`, **`spec-d100` absent** |
| `python3 -I scripts/check-registers.py --snapshot docs/design/data --only adr` | exit 0 — 0 findings, `adr_rows` 118. **Not a clean pass for D100**: `check_adrs` compares file-backed `docs/decisions/*.md` rows only; for SPEC `spec-dNN` rows it iterates keys/status only and never checks presence or content against SPEC |
| `bash scripts/ci/tests/seed_adr_register.sh docs/design/data` | exit 0 (17 self-test checks, pack adr rows 118 >= 111, no missing/mismatch). Does not check SPEC rows in the pack; its summary text is stale (`103 seed rows`) |
| Live register (issue #3183 baseline, `decisions.list` 2026-12-20) | 118 rows, `spec-d99` last SPEC decision row, no `spec-d100`; not re-read here — `live-pending` |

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
   idempotent-update path for a changed row). Expected first apply on the 118-row register:
   `created=1 updated=0 unchanged=108 transitions=2`. A second apply writes nothing:
   `created=0 updated=0 unchanged=109 transitions=0`. Exact commands:
   [`prepared-live-act.md`](prepared-live-act.md).
2. **Refresh and read back the published pack** — after the live row exists, regenerate the
   data-only bundle from the live record into the leased design-pack publisher, then read back
   `spec-d100` in `governed_assets` and a clean `check-registers --only adr`. Expected `adr`
   rows 118 -> 119. `live-pending`.

## 4. Harness

`bash scripts/ci/tests/d100_live_register.sh D100REG.1` and `D100REG.2` — offline/static,
exit 0 for this prepared state. They verify the SPEC source row and prepared row hash, the
109-row seed expectation, the honest missing-`spec-d100` pack state, the prepared live act
(`--apply`, `decisions.create`/`decisions.update`, idempotent re-run), and refuse four
negative fixtures: an invented live row claimed present, a missing `spec-d100` pack claimed
clean, a hash mismatch, and a session-signed owner/approval.

## 5. What is not claimed

- No live `spec-d100` row exists yet (not measured here; status `live-pending`).
- The published pack does not carry `spec-d100`; a 0-finding `check-registers` run is not
  evidence that it does.
- No owner disposition, `approved_by`, SRO or approval row is written by this pack.
