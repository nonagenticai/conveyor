# Study snapshot — 2026-12-24 (design-pack-data bundle 472a5de788f2)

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

This directory is the re-measure on the **2026-12-24** installed design-pack-data bundle
**472a5de788f2** (the 121-row register bundle: adr-0042 and spec-d100 rows; snapshot
`generated_at` **2026-12-23T14:18:40.584036+00:00**, `git_sha`
**f118b11c87ce77ce1ac6b1f6ec8edea2d85fbe74**; bundle manifest `generated_at`
2026-12-23T14:18:40.584036+00:00 / `git_sha` f118b11c87ce77ce1ac6b1f6ec8edea2d85fbe74, migration
**277** `capability domain vocabulary`, tenant `nonagentic`). No database URL, host name or secret is
recorded here, and there were no supplementary live reads (`supplementary_live_reads: null`).

The record now carries:

- **2,215 documents** (all published: 2,215 of 2,215); **315 governed assets**.
- **18 live tranches (numbers 0–17): 16 closed / 2 authorised**, **18 reviews (15 continue, 1 pause,
  1 stop, 1 close)**.
- **81 projects** (10 closed, 66 active, 2 paused (`M2`, `M6`), 2 draft (`BLOG-PROGRAMME`, `M7`),
  1 archived (`S06a`)), against **75 projects in the committed seed**.
- **319 architecture contracts: 151 live, 167 superseded and 1 draft** (168 delivery contracts),
  with **174** compliance reviews (99 live contracts without a compliance review).
- **13 benefit profiles** (4 active, 5 realized, 4 draft), 19 benefit-map links, 35 measurements,
  13 transitions; realization 5 `baselined` and 8 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan
  bindings**, **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 20 unassigned projects**.

Compared with the prior measure (`docs/evidence/study-snapshot-2026-12-23/`, bundle d63966eb6c,
2,215 documents, 313 governed assets): governed assets 313→315 — the two live-seeded decision
rows adr-0042 (approved v3) and spec-d100 (approved v3) carried by the 121-row bundle. Documents,
projects, tranches, contracts, compliance reviews, benefit profiles, measurements, registers,
streams, iterations, dependencies and plan bindings are unchanged.

The 2026-12-24 measure records the 121-row live register bundle (ADR-0042 and SPEC D100 seeded
under issue #3342) on the same record state as the 2026-12-23 measure.

## Derivation

The three re-measured sections are read from the snapshot's `architecture.iterations`
(165 iterations / 1,760 focus cells), `msp.benefit_dependencies` (4) and `msp.plan_bindings` (9).

Every figure is a count over the installed snapshot files; no count is typed from memory.
`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.
