# Study snapshot — 2026-12-31 (design-pack-data bundle d93d77a9e1)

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

This directory is the re-measure on the **2026-12-30T07:19Z** installed design-pack-data bundle
**d93d77a9e1** (`generated_at` **2026-12-30T07:19:56.067332+00:00**, `git_sha`
**8d5494d8dd919e56a472a8fb45180325251dfb4c**; bundle manifest `generated_at`
2026-12-30T07:19:56.067332+00:00 / `git_sha` 8d5494d8dd919e56a472a8fb45180325251dfb4c, migration
**332** `wbs dependency`, tenant `nonagentic`, manifest sha256
60df5797027877b48307f06df172b7fc11d82cbce2831bb36e0583829e478a14). The bundle is the 2026-12-30
live-record snapshot — 21 data files and 2,717 pages — plus `docs/design/data/rework.json`
(carried as the bundle child commit `d93d77a9e1`, 298 open packages derived from the same
snapshot, replacing the 2026-12-27-era register). No database URL, host name or secret is recorded
here, and there were no supplementary live reads (`supplementary_live_reads: null`).

The record now carries:

- **2,716 documents** (all published: 2,716 of 2,716); **371 governed assets**.
- **18 live tranches (numbers 0–17): 1 authorised / 13 planned / 4 retired**, **18 reviews
  (15 continue, 1 pause, 1 stop, 1 close)**.
- **87 projects** (5 closed / 76 active / 4 paused / 1 draft / 1 archived); the 2026-12-29
  record's 85 plus `PROMPT-PARTS` and `2013-THE-RESEARCHER-TOOL-SCHEMAS`, both active.
- **435 architecture contracts: 180 live, 174 superseded and 198 delivery contracts**, with
  **204** compliance reviews (102 live contracts without a compliance review; non-conformant 4);
  78 of the 87 projects carry a live contract and 9 do not.
- **44 benefit profiles** (14 active / 7 realized / 23 draft), 50 benefit-map links, 75
  measurements, 17 transitions; realization 32 `baselined` and 12 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan
  bindings**, **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 26 unassigned projects**.
- ADM phase: a 12, b 1, c 1, g 61, preliminary 8, unset 4; programme stage: capability 25,
  definition 8, delivery 42, unset 12.
- Registers: risks 199 (184 open, 10 archived, 3 mitigated, 2 accepted), issues 195 (151 open,
  21 accepted, 22 closed, 1 cancelled), benefits 145, assumptions 155 (87 open, 12 accepted,
  2 closed, 49 held, 2 met, 3 satisfied), dependencies 150 (112 open, 12 accepted, 1 at-risk,
  2 closed, 10 met, 13 satisfied) and changes 152 (138 approved, 12 accepted, 2 open).

Compared with the prior measure (`docs/evidence/study-snapshot-2026-12-29`, the 2026-12-29
11:45Z record on bundle 0572b41fd0):
- `artefacts.documents`: 2,279 → 2,716
- `artefacts.governed_assets`: 353 → 371 (charters 81→86, closures 76→89)
- `benefits.links`: 15 → 50
- `benefits.measurements`: 61 → 75
- `benefits.profiles`: 39 → 44
- `benefits.transitions`: 13 → 17
- `benefits.realisation`: 31 baselined → 32; 8 realised → 12
- `benefits.status`: active 4→14, draft 30→23, realized 5→7
- `contracts.total`: 411 → 435; live 159→180; superseded 171→174; delivery contracts 175→198;
  statement_of_intent 101→102
- `contracts.compliance_reviews`: 182 → 204 (compliant 127→149)
- `contracts.projects_with_live_contract`: 58 → 78;
  `contracts.projects_without_live_contract`: 27 → 9
- `projects.total`: 85 → 87 (active 75→76, paused 2→4, draft 2→1)
- `projects.adm_phase.g`: 59 → 61; `projects.programme_stage.unset`: 10 → 12
- `registers.*.open`: risks 147→184, issues 102→151, assumptions 58→87, dependencies 80→112,
  changes 1→2 (approved 69→138)
- `streams.unassigned`: 24 → 26
- iterations 165, focus cells 1,760, benefit dependencies 4 and plan bindings 9 unchanged.

## Derivation

The three re-measured sections are read from the snapshot's `architecture.iterations`
(165 iterations / 1,760 focus cells), `msp.benefit_dependencies` (4) and `msp.plan_bindings` (9).

Every figure is a count over the installed snapshot files; no count is typed from memory.
`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.
