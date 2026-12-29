# Study snapshot — 2026-12-29 (design-pack-data bundle e579cd6255)

`figures.json` is the evidence behind every live figure in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §5 and the §7 realization sentence.
It carries the measured values, the exact command, the transport, the bundle's manifest stamp
and the sha256 of the four projection files (`programme.json`, `msp.json`, `architecture.json`,
`artefacts.json`), each serialized as canonical JSON (sorted keys, compact separators, UTF-8, no
trailing newline) before hashing.

The raw snapshot is **not** committed: it is the whole tenant projection, far larger than the
evidence it carries. The four hashes bind the installed projections; the figures are read from the
installed `docs/design/data/snapshot.js`, whose four sections equal the projection files apart from
each file's top-level `schema` and `generated_at` fields.

This directory is the re-measure on the **2026-12-29T07:24Z** live record installed as
design-pack-data bundle **e579cd625571f065556ba61bdef36b21d3b45721** (`generated_at`
**2026-12-29T07:24:36.496369+00:00**, `git_sha` **5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5**;
bundle manifest `generated_at` 2026-12-29T07:24:36.496369+00:00 / `git_sha`
5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5, migration **332** `wbs dependency`, tenant
`nonagentic`). The bundle was built read-only from the live primary by
`docs/design/scripts/publish-data.sh --data-only` on `main@5271e6eaa0` and its figures equal the
served live record's (0 gaps). No database URL, host name or secret is recorded here, and there
were no supplementary live reads (`supplementary_live_reads: null`).

Before the build the live ADR register was seeded from `docs/decisions` on main
(`scripts/seed-adr-register.py --apply`, issue #4400: `created=1 updated=2 unchanged=110
transitions=2` — `adr-0043` refreshed to its accepted source and approved, `adr-0044` created
draft, `spec-d79` content refreshed; the idempotent re-run returned `created=0 updated=0
unchanged=113 transitions=0`). The bundle therefore carries `adr-0043` approved and `adr-0044`
draft itself, and the build's ADR carry (`docs/design/scripts/publish-standards.sh`) adds no row
(the prior measure carried the ADR 0044 row over the bundle). The five `ARCH-*-R1` risks were
given their `owner_job_id` on the live record the same day (`registers.update`).

The record now carries:

- **2,281 documents** (all published: 2,281 of 2,281); **329 governed assets** (all from the
  bundle; the ADR carry adds no row).
- **18 live tranches (numbers 0–17): 1 authorised (Tranche 0, authorised 2026-12-29T06:45Z), 13 planned, 4 retired** (tranches 14–17 retired by the
  2026-12-27 record reset), with **18 reviews (15 continue, 1 pause, 1 stop, 1 close)**.
- **84 projects** (5 closed / 74 active / 2 paused / 2 draft / 1 archived), against **75 projects in the committed seed**.
  The five closed are `ARCH-BIZ`, `ARCH-DATA`, `ARCH-MODEL`, `ARCH-PRELIM` and `ARCH-PRINCIPLES`
  (closed 2026-12-29 with their brief, WBS, registers and closure-review outputs).
- **411 architecture contracts: 159 live, 171 superseded** (175 delivery contracts, 129
  statement-of-architecture-work, 101 statement-of-intent, 6 request-for-architecture), with **181**
  compliance reviews (102 live contracts without a compliance review); 58 projects with a live
  contract and 26 without.
- **13 benefit profiles** (4 active, 5 realized, 4 draft), 12 benefits-map links, 35 measurements,
  13 transitions; realization 5 `baselined` and 8 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan bindings**,
  **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 23 unassigned projects**.
- ADM phase: a 12, b 1, c 1, g 58, preliminary 8, unset 4; programme stage: capability 25,
  definition 8, delivery 42, unset 9.

Compared with the prior measure (`docs/evidence/study-snapshot-2026-12-28` on bundle ecc8e60520,
the 2026-12-27 record):
- `artefacts.documents`: 2,261 → 2,281 (the five ARCH-* closure packs: brief, WBS, registers and
  closure-review)
- `artefacts.governed_assets`: 319 → 329 (the five ARCH-*-CHARTER assets and the five
  ARCH-*-CLOSURE-4 assets; the ADR rows are in the bundle)
- `contracts.compliance_reviews`: 174 → 181
- `contracts.kinds.delivery_contract`: 170 → 175
- `contracts.levels.consistent`: 40 → 47
- `contracts.live`: 155 → 159
- `contracts.live_without_compliance_review`: 104 → 102
- `contracts.projects_with_live_contract`: 54 → 58
- `contracts.projects_without_live_contract`: 30 → 26 (drops `ARCH-BIZ`, `ARCH-DATA`, `ARCH-MODEL`, `ARCH-PRINCIPLES`)
- `contracts.superseded`: 170 → 171
- `contracts.total`: 406 → 411
- `projects.status`: 0 closed / 79 active → 5 closed / 74 active
- `registers.assumption.open`: 52 → 57
- `registers.change.approved`: 56 → 62
- `registers.dependency.open`: 74 → 79
- `registers.issue.open`: 96 → 101
- `registers.risk.open`: 141 → 146
- `tranches.states`: 14 planned / 4 retired → 1 authorised / 13 planned / 4 retired

## Derivation

The three re-measured sections are read from the snapshot's `architecture.iterations`
(165 iterations / 1,760 focus cells), `msp.benefit_dependencies` (4) and `msp.plan_bindings` (9).

Every figure is a count over the installed snapshot files; no count is typed from memory.
`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.
