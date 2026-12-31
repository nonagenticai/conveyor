# Study snapshot — 2026-12-28 (design-pack-data bundle ecc8e60520)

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

This directory is the re-measure on the **2026-12-27** live record installed as design-pack-data
bundle **ecc8e60520** (`generated_at` **2026-12-27T08:55:44.640130+00:00**, `git_sha`
**0233ef455da561b144e34d4ec137709d4d5d0cf8**; bundle manifest `generated_at`
2026-12-27T08:55:44.640130+00:00 / `git_sha` 0233ef455da561b144e34d4ec137709d4d5d0cf8, migration
**331** `tranche reopen`, tenant `nonagentic`). The bundle was built read-only from the live
primary by `docs/design/scripts/publish-data.sh --data-only` on `main@0233ef455d` and its figures
equal the served live record's (0 gaps). No database URL, host name or secret is recorded here,
and there were no supplementary live reads (`supplementary_live_reads: null`).

Re-measured 2026-12-28 on the same bundle after the build's ADR carry (see
`docs/design/scripts/publish-standards.sh`): the branch adds
`docs/decisions/0044-hierarchical-branch-merge-ci.md` and adopts ADR 0043, so the installed
`artefacts.json` / `snapshot.js` carry the ADR 0044 governed-asset row and the refreshed
ADR 0043 row (318 → 319 governed assets; the `artefacts.json` source hash is the post-carry
projection).

The record now carries:

- **2,261 documents** (all published: 2,261 of 2,261); **319 governed assets** (318 from the bundle plus the carried ADR 0044 row).
- **18 live tranches (numbers 0–17): 14 planned, 4 retired** (tranches 14–17 retired by the
  2026-12-27 record reset; no tranche is authorised), with **18 reviews (15 continue, 1 pause, 1 stop, 1 close)**.
- **84 projects** (0 closed / 79 active / 2 paused / 2 draft / 1 archived), against **75 projects in the committed seed**.
- **406 architecture contracts: 155 live, 170 superseded** (170 delivery contracts, 129
  statement-of-architecture-work, 101 statement-of-intent, 6 request-for-architecture), with **174**
  compliance reviews (104 live contracts without a compliance review).
- **13 benefit profiles** (4 active, 5 realized, 4 draft), 12 benefits-map links, 35 measurements,
  13 transitions; realization 5 `baselined` and 8 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan bindings**,
  **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 23 unassigned projects**.
- ADM phase: a 12, b 1, c 1, g 58, preliminary 8, unset 4; programme stage: capability 25,
  definition 8, delivery 42, unset 9.

Compared with the prior measure (`docs/evidence/study-snapshot-2026-12-26` on bundle d0281e071a0f,
the 2026-12-25 record):
- `artefacts.documents`: 2227 → 2261
- `artefacts.documents_published`: 2227 → 2261
- `artefacts.governed_assets`: 317 → 319 (318 from the bundle plus the carried ADR 0044 row)
- `benefits.links`: 19 → 12
- `contracts.kinds.delivery_contract`: 168 → 170
- `contracts.kinds.statement_of_architecture_work`: 106 → 129
- `contracts.kinds.statement_of_intent`: 41 → 101
- `contracts.live`: 153 → 155
- `contracts.live_without_compliance_review`: 101 → 104
- `contracts.projects_without_live_contract`: 29 → 30 (adds `OPENPLANNER-V2-DEMO-PACKAGE-ASSE-2`)
- `contracts.superseded`: 167 → 170
- `contracts.total`: 321 → 406
- `projects.adm_phase`: A 12 / B 1 / C 1 / G 55 / Preliminary 8 / unset 6 → a 12 / b 1 / c 1 /
  g 58 / preliminary 8 / unset 4 (the keys are lowercased)
- `projects.programme_stage.unset`: 8 → 9
- `projects.status`: 10 closed / 68 active → 0 closed / 79 active (the 2026-12-27 record reset
  reopened the closed projects)
- `projects.total`: 83 → 84
- `streams.unassigned`: 22 → 23
- `tranches.states`: 16 closed / 2 authorised → 14 planned / 4 retired

## Derivation

The three re-measured sections are read from the snapshot's `architecture.iterations`
(165 iterations / 1,760 focus cells), `msp.benefit_dependencies` (4) and `msp.plan_bindings` (9).

Every figure is a count over the installed snapshot files; no count is typed from memory.
`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.
