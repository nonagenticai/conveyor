# Study snapshot — 2026-12-26 (post-reset design-pack-data bundle 7c3cb9eeb0)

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

This directory is the re-measure on the **2026-12-26 post-reset** installed design-pack-data
bundle **7c3cb9eeb0** (`generated_at` **2026-12-26T22:16:10.612777+00:00**, `git_sha`
**4b68fda4a15a798e24dd338f5e65003be9a9d7b0**; bundle manifest `generated_at`
2026-12-26T22:16:10.612777+00:00 / `git_sha` 4b68fda4a15a798e24dd338f5e65003be9a9d7b0, migration
**331** `tranche reopen`, tenant `nonagentic`). No database URL, host name or secret is recorded
here, and there were no supplementary live reads (`supplementary_live_reads: null`).

The record now carries:

- **2,259 documents** (all published: 2,259 of 2,259); **317 governed assets**.
- **18 live tranches (numbers 0–17): 18 planned**, with **18 retained reviews (15 continue, 1 pause, 1 stop, 1 close)**.
- **84 projects** (0 closed / 79 active / 2 paused / 2 draft / 1 archived), against **75 projects in the committed seed**.
- **326 architecture contracts: 155 live, 170 superseded and 170 delivery contracts**, with **174** compliance reviews (104 live contracts without a compliance review).
- **13 benefit profiles** (4 active / 5 realized / 4 draft), 19 benefit-map links, 35 measurements,
  13 transitions; realization 5 `baselined` and 8 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan bindings**,
  **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 23 unassigned projects**.

Compared with the prior measure (`docs/evidence/study-snapshot-2026-12-26` on bundle d0281e071a0f,
the 2026-12-25 record):
- `artefacts.documents`: 2227 → 2259
- `artefacts.documents_published`: 2227 → 2259
- `contracts.kinds.delivery_contract`: 168 → 170
- `contracts.kinds.statement_of_architecture_work`: 106 → 107
- `contracts.kinds.statement_of_intent`: 41 → 43
- `contracts.live`: 153 → 155
- `contracts.live_without_compliance_review`: 101 → 104
- `contracts.projects_without_live_contract`: 29 → 30
- `contracts.superseded`: 167 → 170
- `contracts.total`: 321 → 326
- `projects.adm_phase.unset`: 6 → 7
- `projects.programme_stage.unset`: 8 → 9
- `projects.status.active`: 68 → 79
- `projects.status.closed`: 10 → none (the ten closed projects were reopened by the U2 reset)
- `projects.total`: 83 → 84
- `streams.unassigned`: 22 → 23
- `tranches.states`: 16 closed / 2 authorised → 18 planned

## Derivation

The three re-measured sections are read from the snapshot's `architecture.iterations`
(165 iterations / 1,760 focus cells), `msp.benefit_dependencies` (4) and `msp.plan_bindings` (9).

Every figure is a count over the installed snapshot files; no count is typed from memory.
`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.
