# Study snapshot — 2026-12-22 (design-pack-data bundle bf709b61bf)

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

This directory is the re-measure on the **2026-12-22** installed design-pack-data bundle
**bf709b61bf** (`generated_at` **2026-12-21T20:41:58.858628+00:00**, `git_sha`
**9f38514dae2516c9ba2775143f66f22aeb95dd2f**; bundle manifest `generated_at`
2026-12-21T20:41:58.858628+00:00 / `git_sha` 9f38514dae2516c9ba2775143f66f22aeb95dd2f, migration
**238** `context manifest anchors`, tenant `nonagentic`). No database URL, host name or secret is
recorded here, and there were no supplementary live reads (`supplementary_live_reads: null`).

The record now carries:

- **2,209 documents** (all published: 2,209 of 2,209); **312 governed assets**.
- **18 live tranches (numbers 0–17): 16 closed / 2 authorised**,
  **18 reviews (15 continue, 1 pause, 1 stop, 1 close)** — tranche 15 was authorised at
  2026-12-15T10:53:46Z and tranche 17 (Architecture buildout) at 2026-12-21T20:42:25Z; the
  reconciliation marks tranches 15 and 17 `review_missing`.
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
  13 transitions; realisation 5 `baselined`, 4 `realised` and 4 `transitioned`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan
  bindings**, **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 20 unassigned projects**.

Compared with the prior measure (`docs/evidence/study-snapshot-2026-12-21/`, bundle 4d317d19c9,
2,208 documents, 15 closed / 1 authorised / 2 planned tranches, 17 reviews — 14 continue, 1 pause,
1 stop, 1 close; 61 active / 7 draft projects; realisation 5 baselined / 8 realised): documents
2,208→2,209, projects active 61→66 and draft 7→2, tranches 15 closed / 1 authorised / 2 planned →
16 closed / 2 authorised, reviews 17→18 (continue 14→15), and realisation 8 realised → 4 realised
with 4 transitioned (5 baselined unchanged) and governed assets 311→**312** (the live ADR 0041
governed_asset row; contracts, benefits, registers, streams, iterations, dependencies and plan
bindings unchanged).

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
