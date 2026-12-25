# Study snapshot — 2026-12-25 (design-pack-data bundle 2513384d)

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

This directory is the re-measure on the **2026-12-25** installed design-pack-data bundle
**2513384d** (`generated_at` **2026-12-24T15:24:35.500425+00:00**, `git_sha`
**e1da7b1dc88cd7b2c6e84eeb8de45d9ab1655bee**; bundle manifest `generated_at`
2026-12-24T15:24:35.500425+00:00 / `git_sha` e1da7b1dc88cd7b2c6e84eeb8de45d9ab1655bee, migration
**289** `produce qc result`, tenant `nonagentic`). No database URL, host name or secret is
recorded here, and there were no supplementary live reads (`supplementary_live_reads: null`).

The record now carries:

- **2,220 documents** (all published: 2,220 of 2,220); **315 governed assets**.
- **18 live tranches (numbers 0–17): 16 closed / 2 authorised**, **18 reviews (15 continue, 1 pause, 1 stop, 1 close)**.
- **82 projects** (10 closed / 67 active / 2 paused / 2 draft / 1 archived), against **75 projects in the committed seed**.
- **321 architecture contracts: 153 live, 167 superseded and 168 delivery contracts**, with **174** compliance reviews (101 live contracts without a compliance review).
- **13 benefit profiles** (4 active / 5 realized / 4 draft), 19 benefit-map links, 35 measurements,
  13 transitions; realization 5 `baselined` and 8 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan bindings**,
  **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 21 unassigned projects**.

Compared with the prior measure (`docs/evidence/study-snapshot-2026-12-24/`, bundle 17b17c4c6d, measured
2026-12-24T21:09:34Z, 319 contracts):
- `contracts.total`: 319 → 321
- `contracts.live`: 151 → 153
- `contracts.live_without_compliance_review`: 99 → 101
- `contracts.kinds.request_for_architecture`: 5 → 6
- `contracts.kinds.statement_of_architecture_work`: 105 → 106
- `contracts.projects_with_live_contract`: 53 → 54
- `contracts.projects_without_live_contract`: 29 → 28
- `contracts.projects_without_live_contract_keys`: ARCH-PRELIM removed
- every other figure unchanged

Against the prior-day measure (`docs/evidence/study-snapshot-2026-12-23`):
- `artefacts.documents`: 2215 → 2220
- `artefacts.documents_published`: 2215 → 2220
- `artefacts.governed_assets`: 313 → 315
- `contracts.projects_without_live_contract`: 28 → 29
- `contracts.projects_without_live_contract_keys`: ['A1', 'ARCH-BIZ', 'ARCH-DATA', 'ARCH-MODEL', 'ARCH-PRELIM', 'ARCH-PRINCIPLES', 'ASSET', 'BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING', 'BLOG-PROGRAMME', 'C1', 'C2', 'CODING-DRILL', 'CONTENT', 'M0', 'M1', 'M3', 'M4', 'M5A', 'M5B', 'M5C', 'M5T', 'M5V', 'M6', 'M7', 'M8', 'S06a', 'W1', 'WEBSITE-PROSPECTS'] → ['A1', 'ARCH-BIZ', 'ARCH-DATA', 'ARCH-MODEL', 'ARCH-PRELIM', 'ARCH-PRINCIPLES', 'ASSET', 'BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING', 'BLOG-PROGRAMME', 'C1', 'C2', 'CODING-DRILL', 'CONTENT', 'M0', 'M1', 'M3', 'M4', 'M5A', 'M5B', 'M5C', 'M5T', 'M5V', 'M6', 'M7', 'M8', 'PROCESS-FLOW-PROBE-2026-12-24', 'S06a', 'W1', 'WEBSITE-PROSPECTS']
- `projects.adm_phase.unset`: 4 → 5
- `projects.programme_stage.unset`: 6 → 7
- `projects.status.active`: 66 → 67
- `projects.total`: 81 → 82
- `streams.unassigned`: 20 → 21

## Derivation

The three re-measured sections are read from the snapshot's `architecture.iterations`
(165 iterations / 1,760 focus cells), `msp.benefit_dependencies` (4) and `msp.plan_bindings` (9).

Every figure is a count over the installed snapshot files; no count is typed from memory.
`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.
