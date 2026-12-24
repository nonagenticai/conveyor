# Study snapshot — 2026-12-18 (design-pack-data bundle 289b12db0b)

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

This directory is the re-measure on the **2026-12-18** installed design-pack-data bundle
**289b12db0b** (`generated_at` **2026-12-18T17:11:17.022881+00:00**, `git_sha`
**e8e55be70dd111e8a83532858960434af875ed60**; bundle manifest `generated_at`
2026-12-18T17:11:17.022881+00:00 / `git_sha` e8e55be70dd111e8a83532858960434af875ed60, migration
**225** `autonomy ceiling`, tenant `nonagentic`). No database URL, host name or secret is
recorded here, and there were no supplementary live reads (`supplementary_live_reads: null`).

The record now carries:

- **2,203 documents** (all published: 2,203 of 2,203); **310 governed assets** (+7: ADR 0040 and
  the SPEC D95–D99 rows seeded from docs/decisions and docs/SPEC_V2.md).
- **17 live tranches (numbers 0–16): 15 closed / 1 authorised / 1 planned**,
  **17 reviews (14 continue, 1 pause, 1 stop, 1 close)** — unchanged.
- **76 projects** (11 closed, 60 active, 2 paused (`M2`, `M6`), 2 draft (`BLOG-PROGRAMME`, `M7`),
  1 archived (`S06a`)), against **71 projects in the committed seed**: the seed rows plus
  `CODING-DRILL`, `WEBSITE-PROSPECTS`, `BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING`,
  `C2` and `CONTENT`; 53 have a live architecture contract and 23 do not (`A1`, `ASSET`,
  `BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING`, `BLOG-PROGRAMME`, `C1`, `C2`,
  `CODING-DRILL`, `CONTENT`, `M0`, `M1`, `M3`, `M4`, `M5A`, `M5B`, `M5C`, `M5T`, `M5V`, `M6`,
  `M7`, `M8`, `S06a`, `W1`, `WEBSITE-PROSPECTS`). ADM phase: G 55, A 11, Preliminary 6, unset 4;
  programme stage: delivery 42, capability 25, definition 8, unset 1.
- **319 architecture contracts: 151 live, 167 superseded and 1 draft** (168 delivery contracts),
  with 173 compliance reviews (100 live contracts without a compliance review).
- **13 benefit profiles** (4 active, 3 realized, 6 draft), 18 benefit-map links, 31 measurements,
  13 transitions; realisation 4 `transitioned`, 5 `baselined`, 4 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan
  bindings**, **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 85 cells, 17 tranches and 20 unassigned projects**.

The prior measure is `docs/evidence/study-snapshot-2026-12-16/`
(bundle b72fa98e9c, 2,203 documents, 303 governed assets, 73 projects).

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
