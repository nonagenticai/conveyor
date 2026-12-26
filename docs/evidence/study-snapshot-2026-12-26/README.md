# Study snapshot — 2026-12-26 (design-pack-data bundle d0281e071a)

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
**d0281e071a** (`generated_at` **2026-12-25T18:25:06.822182+00:00**, `git_sha`
**3d38a377cf71c0afb8c06846e83e67f083e7143f**; bundle manifest `generated_at`
2026-12-25T18:25:06.822182+00:00 / `git_sha` 3d38a377cf71c0afb8c06846e83e67f083e7143f, migration
**328** `research output guard publication fix`, tenant `nonagentic`). No database URL, host name or secret is
recorded here, and there were no supplementary live reads (`supplementary_live_reads: null`). The source-derived pack build carries the seeded ADR 0043 governed asset from `docs/decisions/0043-work-package-pr-lineage.md` via `PACK_CARRY_REGISTER=1` (`docs/design/scripts/publish-standards.sh`); the figures and projection hashes bind that built pack (bundle d0281e071a plus the ADR 0043 carry).

The record now carries:

- **2,227 documents** (all published: 2,227 of 2,227); **317 governed assets** (the d0281e071a bundle's 316 plus the seeded ADR 0043 carried from `docs/decisions/0043-work-package-pr-lineage.md` by `PACK_CARRY_REGISTER=1`).
- **18 live tranches (numbers 0–17): 16 closed / 2 authorised**, **18 reviews (15 continue, 1 pause, 1 stop, 1 close)**.
- **83 projects** (10 closed / 68 active / 2 paused / 2 draft / 1 archived), against **75 projects in the committed seed**.
- **321 architecture contracts: 153 live, 167 superseded and 168 delivery contracts**, with **174** compliance reviews (101 live contracts without a compliance review).
- **13 benefit profiles** (4 active / 5 realized / 4 draft), 19 benefit-map links, 35 measurements,
  13 transitions; realization 5 `baselined` and 8 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan bindings**,
  **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 22 unassigned projects**.

Compared with the prior measure (`docs/evidence/study-snapshot-2026-12-24`):
- `artefacts.documents`: 2220 → 2227
- `artefacts.documents_published`: 2220 → 2227
- `artefacts.governed_assets`: 315 → 317 (316 in the raw d0281e071a bundle plus the ADR 0043 carry)
- `contracts.kinds.request_for_architecture`: 5 → 6
- `contracts.kinds.statement_of_architecture_work`: 105 → 106
- `contracts.live`: 151 → 153
- `contracts.live_without_compliance_review`: 99 → 101
- `contracts.projects_with_live_contract`: 53 → 54
- `contracts.projects_without_live_contract_keys`: ['A1', 'ARCH-BIZ', 'ARCH-DATA', 'ARCH-MODEL', 'ARCH-PRELIM', 'ARCH-PRINCIPLES', 'ASSET', 'BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING', 'BLOG-PROGRAMME', 'C1', 'C2', 'CODING-DRILL', 'CONTENT', 'M0', 'M1', 'M3', 'M4', 'M5A', 'M5B', 'M5C', 'M5T', 'M5V', 'M6', 'M7', 'M8', 'PROCESS-FLOW-PROBE-2026-12-24', 'S06a', 'W1', 'WEBSITE-PROSPECTS'] → ['A1', 'ARCH-BIZ', 'ARCH-DATA', 'ARCH-MODEL', 'ARCH-PRINCIPLES', 'ASSET', 'BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING', 'BLOG-PROGRAMME', 'C1', 'C2', 'CODING-DRILL', 'CONTENT', 'M0', 'M1', 'M3', 'M4', 'M5A', 'M5B', 'M5C', 'M5T', 'M5V', 'M6', 'M7', 'M8', 'OPENPLANNER-V2-DEMO-PACKAGE-ASSE', 'PROCESS-FLOW-PROBE-2026-12-24', 'S06a', 'W1', 'WEBSITE-PROSPECTS']
- `contracts.total`: 319 → 321
- `projects.adm_phase.unset`: 5 → 6
- `projects.programme_stage.unset`: 7 → 8
- `projects.status.active`: 67 → 68
- `projects.total`: 82 → 83
- `registers.risk.accepted`: None → 2
- `streams.unassigned`: 21 → 22

## Derivation

The three re-measured sections are read from the snapshot's `architecture.iterations`
(165 iterations / 1,760 focus cells), `msp.benefit_dependencies` (4) and `msp.plan_bindings` (9).

Every figure is a count over the installed snapshot files; no count is typed from memory.
`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.
