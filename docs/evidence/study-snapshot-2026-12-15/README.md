# Study snapshot — 2026-12-15 (installed bundle 0d8ccfcbce)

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

This directory is the re-measure on the **2026-12-15** installed design-pack-data bundle
**0d8ccfcbce** (first installed as `923d557ac7`; same 2026-12-15 snapshot; snapshot `generated_at` **2026-12-15T18:43:25.930425+00:00**, `git_sha`
**393c8063bc9f2a1847b4eb5491250be94b6c1f92**; bundle manifest `generated_at`
2026-12-15T18:43:25.930425+00:00 / `git_sha` 393c8063bc9f2a1847b4eb5491250be94b6c1f92, migration
**187** `master data`, tenant `nonagentic`). No database URL, host name or secret is recorded here,
and there were no supplementary live reads (`supplementary_live_reads: null`).

The record now carries:

- **2,164 documents** (all published: 2,164 of 2,164), up 33 from the 2,131 of the 2026-12-11
  measure; **303 governed assets**, up 14 from 289.
- **17 live tranches (numbers 0–16): 15 closed / 1 authorised / 1 planned** — tranche 15 was
  authorised 2026-12-15T10:53:46Z by tranche 14's `continue` review; tranche 16 is planned; the
  2026-12-11 measure read 14 closed and 3 planned.
  **17 reviews (14 continue, 1 pause, 1 stop, 1 close)** (up from 16 reviews / 13 continue).
  Tranches 15 and 16 carry the reconciliation `review_missing` flag.
- **58 projects** (49 closed, 6 active, 1 paused (`M2`), 1 archived (`S06a`), 1 draft
  (`BLOG-PROGRAMME`)), against **70 projects in the committed seed**; 53 have a live architecture
  contract and 5 do not (`BLOG-PROGRAMME`, `CODING-DRILL`, `M0`, `S06a`, `WEBSITE-PROSPECTS`).
- **269 architecture contracts: 151 live and 118 superseded**, with 124 compliance reviews (100
  live contracts without a compliance review).
- **9 benefit profiles** (4 active, 3 realized, 2 draft), 12 benefit-map links, 27 measurements,
  9 transitions; realisation 4 `transitioned`, 1 `baselined`, 4 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan
  bindings**, **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 85 cells, 17 tranches and 3 unassigned projects**.

Every other cited figure is unchanged from `docs/evidence/study-snapshot-2026-12-11-p2320/`.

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
| `artefacts.*` | `artefacts.json` `governed_assets[]` (kinds ending `_strategy`; the six plan kinds; the `benefits_realization_plan` rows) and `documents[]` (`published_at`) |
| `artefacts.plans_approved` | `artefacts.json` `governed_assets[]` whose `kind` is one of `benefits_realization_plan`, `information_plan`, `communications_plan`, `quality_plan`, `resource_plan`, `programme_plan` and whose `status` is `approved`; the sorted kind list |
| `artefacts.plan_documents` | `artefacts.json` `documents[]` with `published_at`, counted per `category` over `information-plan`, `communications-plan`, `quality-plan`, `resource-plan` (#2033) |
| `p0_definition_set.*` | P0's `meta.expected_outputs` and `meta.closure_outputs` against the published documents on P0 |
| `streams.*` | `msp.json` `stream_matrix` (`streams`, `cells`, `tranches`, `unassigned`) |
| `iterations.*` | `architecture.json` `architecture.iterations` (`iterations[]`): `total`; `focus_cells` is the sum of `len(row["focus"])` over the snapshot's iteration rows |
| `benefit_dependencies.total` | `msp.json` `msp.benefit_dependencies` (`benefit_dependencies[]`): `total` |
| `plan_bindings.total` | `msp.json` `msp.plan_bindings` (`plan_bindings[]`): `total` |

`scripts/ci/check-study-freshness.py --snapshot docs/design/data/snapshot.js` recomputes these
figures from the installed snapshot and exits 0 on parity with this directory; a difference is
answered by a re-measure with the procedure above — never by editing these figures.
