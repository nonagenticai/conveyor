# Study snapshot — 2026-12-27 (re-baseline design-pack-data bundle d3242e469f9b)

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

This directory is the re-measure on the **2026-12-27 re-baseline** installed design-pack-data
bundle **d3242e469f9b** (`generated_at` **2026-12-27T06:18:36.529657+00:00**, `git_sha`
**4b68fda4a15a798e24dd338f5e65003be9a9d7b0**; bundle manifest `generated_at`
2026-12-27T06:18:36.529657+00:00 / `git_sha` 4b68fda4a15a798e24dd338f5e65003be9a9d7b0, migration
**331** `tranche reopen`, tenant `nonagentic`). No database URL, host name or secret is recorded
here, and there were no supplementary live reads (`supplementary_live_reads: null`).

The record now carries:

- **2,260 documents** (all published: 2,260 of 2,260); **318 governed assets**.
- **18 live tranches (numbers 0–17): 14 planned, 4 retired** (tranches 14–17 retired by the
  2026-12-27 re-baseline), with **18 retained reviews (15 continue, 1 pause, 1 stop, 1 close)**.
- **84 projects** (0 closed / 79 active / 2 paused / 2 draft / 1 archived), against **75 projects in the committed seed**.
- **334 architecture contracts: 155 live, 170 superseded** (170 delivery contracts, 112
  statement-of-architecture-work, 46 statement-of-intent, 6 request-for-architecture), with **174**
  compliance reviews (104 live contracts without a compliance review).
- **13 benefit profiles** (4 active / 5 realized / 4 draft), 19 benefit-map links, 35 measurements,
  13 transitions; realization 5 `baselined` and 8 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan bindings**,
  **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 23 unassigned projects**.
- ADM phase: a 12, b 1, c 1, g 58, preliminary 8, unset 4; programme stage: capability 25,
  definition 8, delivery 42, unset 9.

Compared with the prior measure (`docs/evidence/study-snapshot-2026-12-26` on bundle 7c3cb9eeb081,
the 2026-12-26 post-reset record):
- `artefacts.documents`: 2259 → 2260
- `artefacts.documents_published`: 2259 → 2260
- `artefacts.governed_assets`: 317 → 318
- `contracts.kinds.statement_of_architecture_work`: 107 → 112
- `contracts.kinds.statement_of_intent`: 43 → 46
- `contracts.total`: 326 → 334
- `projects.adm_phase`: A 12 / B 1 / C 1 / G 55 / Preliminary 8 / unset 7 → a 12 / b 1 / c 1 /
  g 58 / preliminary 8 / unset 4 (the keys are lowercased; g 55 → 58, unset 7 → 4)
- `tranches.states`: 18 planned → 14 planned / 4 retired

## Derivation

The three re-measured sections are read from the snapshot's `architecture.iterations`
(165 iterations / 1,760 focus cells), `msp.benefit_dependencies` (4) and `msp.plan_bindings` (9).

Every figure is a count over the installed snapshot files; no count is typed from memory.
`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.
