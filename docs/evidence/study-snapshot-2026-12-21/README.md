# Study snapshot — 2026-12-21 (design-pack-data bundle ba0a0ec5a5c4)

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

This directory is the re-measure on the **2026-12-21** installed design-pack-data bundle
**ba0a0ec5a5c4** (`generated_at` **2026-12-21T20:41:58.858628+00:00**, `git_sha`
**19aaf470b5dbe14bbde83f5e5e6b199114e37332**; bundle manifest `generated_at`
2026-12-21T20:41:58.858628+00:00 / `git_sha` 19aaf470b5dbe14bbde83f5e5e6b199114e37332, migration
**238** `context manifest anchors`, tenant `nonagentic`). No database URL, host name or secret is
recorded here, and there were no supplementary live reads (`supplementary_live_reads: null`).

The record now carries:

- **2,209 documents** (all published: 2,209 of 2,209); **311 governed assets**.
- **18 live tranches (numbers 0–17): 16 closed / 2 authorised**,
  **18 reviews (15 continue, 1 pause, 1 stop, 1 close)** — tranche 16 was reviewed `continue` on
  2026-12-21, closing it and authorising tranche 17 (Architecture buildout).
- **81 projects** (10 closed, 66 active, 2 paused (`M2`, `M6`), 2 draft (`BLOG-PROGRAMME`, `M7`),
  1 archived (`S06a`)), against **75 projects in the committed seed**: the 75 seed rows plus the
  six live-only projects `BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING`, `ARCH-PRELIM`,
  `ARCH-PRINCIPLES`, `ARCH-DATA`, `ARCH-MODEL` and `ARCH-BIZ`; 53 have a live architecture contract
  and 28 do not (`A1`, `ARCH-BIZ`, `ARCH-DATA`, `ARCH-MODEL`, `ARCH-PRELIM`, `ARCH-PRINCIPLES`,
  `ASSET`, `BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING`, `BLOG-PROGRAMME`, `C1`, `C2`,
  `CODING-DRILL`, `CONTENT`, `M0`, `M1`, `M3`, `M4`, `M5A`, `M5B`, `M5C`, `M5T`, `M5V`, `M6`,
  `M7`, `M8`, `S06a`, `W1`, `WEBSITE-PROSPECTS`). ADM phase: G 55, A 12, B 1, C 1, Preliminary 8,
  unset 4; programme stage: delivery 42, capability 25, definition 8, unset 6.
- **319 architecture contracts: 151 live, 167 superseded and 1 draft** (168 delivery contracts),
  with **174** compliance reviews (99 live contracts without a compliance review).
- **13 benefit profiles** (4 active, 5 realized, 4 draft), 19 benefit-map links, 35 measurements,
  13 transitions; realisation 5 `baselined`, 4 `realised`, 4 `transitioned`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan
  bindings**, **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 20 unassigned projects**.

Compared with the prior measure (`docs/evidence/study-snapshot-2026-12-20/`, bundle 7867867c1f,
2,204 documents, 310 governed assets, 173 compliance reviews, 31 measurements): documents
2,204→2,209, governed assets 310→311, compliance reviews 173→174 (consistent 39→40, live contracts
without a compliance review 100→99), benefit links 18→19, measurements 31→35, benefit profiles
draft 6→4 and realized 3→5, benefit register open 93→99, and realisation rows moved from
4 transitioned / 5 baselined / 4 realised to 8 realised and 5 baselined in the first 2026-12-21
measure and then to 5 baselined / 4 realised / 4 transitioned after the later 2026-12-21 refresh
(bundle ba0a0ec5a5c4), which also moved documents 2,208→2,209, projects active 61→66 and draft
7→2 (the five ARCH projects activated), tranches 15 closed / 1 authorised / 2 planned → 16 closed
/ 2 authorised and reviews 17→18 (continue 14→15). Contracts, streams, iterations, dependencies
and plan bindings are unchanged.

## Derivation

Every figure is a count over the installed snapshot files; no count is typed from memory.
`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.

| Figure | Source |
|---|---|
| `projects.*` | `programme.json` `projects[]`: `status`; `meta.adm_phase`; `programme_stage`; `meta.plateau` |
| `tranches.*` | `msp.json` `tranches[]` (`state`, `number`) and `tranche_reviews[]` (`decision`) |
| `benefits.*` | `msp.json` `benefit_profiles[]` (`status`), `benefit_links`, `benefit_measurements`, `benefit_transitions`, `benefit_realisation[]` (`state`) |
| `contracts.*` | `architecture.json` `contracts[]` (`status`, `kind`, `project_id`), `compliance_reviews[]` (`level`, `contract_id`) |
| `registers.*` | `msp.json` `register_items[]`, grouped by `kind` and `status` |
| `artefacts.*` | `artefacts.json` `governed_assets[]`, `documents[]` (`published_at`), strategies and plans |
| `streams.*` | `msp.json` `stream_matrix` |
| `iterations.*` | `architecture.json` `iterations[]` and their focus cells (`architecture.iterations`) |
| `benefit_dependencies.total` | `msp.json` `benefit_dependencies` (`msp.benefit_dependencies`) |
| `plan_bindings.total` | `msp.json` `plan_bindings` (`msp.plan_bindings`) |
