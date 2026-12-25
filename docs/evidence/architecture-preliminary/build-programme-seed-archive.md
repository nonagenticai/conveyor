---
document: evidence/architecture-preliminary/build-programme-seed-archive
version: 1
status: prepared
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3117
rationale: archive and retirement record for the retired scripts/build-programme-seed.py (R-16, DECISION-REGISTER.md §1/§1a 2026-12-19; conveyor#3117 DBT.2); the script is absent at HEAD (retired by design) and no script runs on it or on retired build products; documentary record only — no live DB act is claimed.
---

# Retired seed script — archive record (`scripts/build-programme-seed.py`)

**Status: archived/retired record — retired by design; the file is absent at HEAD.** This record
archives the retirement of `scripts/build-programme-seed.py` per owner decision R-16
(`docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md` §1/§1a, 2026-12-19:
"retired; if retired, archive the script and stop running scripts on retired artifacts"). No live
database act is claimed; no script is restored.

## Retirement facts (measured at HEAD)

| Fact | Evidence |
|---|---|
| File at HEAD | **absent** — `test ! -e scripts/build-programme-seed.py` passes (retired by design) |
| Deletion commit | `5a7d02ddd5edf9af7a0381eb50b184be0ce4b4a1` (2026-11-27), "#782: the unit record on the public site, and the seed freeze (#841)"; 641 lines deleted |
| Decision | `docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md` §1 R-16 and §1a R-16 (retired; archive the script; stop running scripts on retired artifacts) |
| Architecture principle | `docs/SPEC_V2.md` §3 AP-16 enforcement: "`scripts/build-programme-seed.py` retired by design (not restored)"; re-pointed to `crates/store/src/seed_programme.rs`, `scripts/build-coverage.py --check`, `scripts/audit-programme-conformance.py`, `scripts/check-output-standard.py` |
| Code note | `crates/store/src/seed_programme.rs:7`: "`build-programme-seed.py` is retired"; `crates/actions/src/portfolio/programmes.rs:618` notes the seed path retired |
| Data script note | `docs/design/scripts/publish-data.sh:413` records the programme seed freeze (#782 P4) and that `build-programme-seed.py` is retired; the mention is a comment, not an invocation |

## Re-pointed evidence (live targets)

- `crates/store/src/seed_programme.rs` — the programme seed now compiled into the image.
- `scripts/build-coverage.py --check` — the deterministic coverage check; `docs/design/data/coverage.json`
  is a gitignored build product (not committed), verified by `--check` (owner decision R-16).
- `scripts/audit-programme-conformance.py` and `scripts/check-output-standard.py` — the remaining
  evidence paths named by AP-16.

## No script runs on retired artifacts (check at HEAD)

- Scan of `scripts/**` (excluding the WP-5 acceptance harness `scripts/ci/tests/db_not_seed_refactor.sh`,
  whose check asserts this) for `build-programme-seed`: **0 references** — no script invokes or
  imports the retired path.
- `docs/design/scripts/publish-data.sh` mentions the retired name only inside a `#` comment; it
  never invokes it.
- The retired build product `docs/design/data/coverage.json` is not committed (`git ls-files`
  empty); `scripts/build-coverage.py --check` is the check that reads it.

## What this does not claim

- No live database or tenant state was read or changed; the archive record is documentary.
- The script is not restored and no seed import is re-introduced (DB is truth, C-U1 / R-12 / R-14).
- The `business_capability` drop is not performed here; it is gated on DU4 (#3165) — see
  `db-truth-remainder-prepared.md`.

## Verify

`bash scripts/ci/tests/db_not_seed_refactor.sh DBT.2`
