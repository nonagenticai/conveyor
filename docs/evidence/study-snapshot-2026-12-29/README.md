# Study snapshot — 2026-12-29 (design-pack-data bundle 0572b41fd0)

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

This directory is the re-measure on the **2026-12-29** installed design-pack-data bundle
**0572b41fd0** (`generated_at` **2026-12-29T11:45:22.347708+00:00**, `git_sha`
**8098254717528539a201b79e0de1bae95d448602**; bundle manifest `generated_at`
2026-12-29T11:45:22.347708+00:00 / `git_sha` 8098254717528539a201b79e0de1bae95d448602, migration
**332** `wbs dependency`, tenant `nonagentic`). The bundle was built read-only from the live primary
by `docs/design/scripts/publish-data.sh --data-only` on `main@8098254717`. No database URL, host
name or secret is recorded here, and there were no supplementary live reads
(`supplementary_live_reads: null`).

The live ADR register was seeded earlier the same day from `docs/decisions`
(`scripts/seed-adr-register.py --apply`, issue #4400: `created=1 updated=2 unchanged=110
transitions=2` — `adr-0043` approved, `adr-0044` draft, `spec-d79` refreshed; evidence
`docs/evidence/rework/4400/adr-seed/`), so the bundle carries those rows itself and the build's ADR
carry (`docs/design/scripts/publish-standards.sh`) adds no row. The live-record repairs made for
this refresh are recorded in `docs/evidence/rework/4400/live-repairs/` (the `T0-R1` risk's
`owner_job_id`; the baseline readings for the 26 draft benefit profiles).

The record now carries:

- **2,279 documents** (all published: 2,279 of 2,279); **353 governed assets**.
- **18 live tranches (numbers 0–17): 1 authorised / 13 planned**, **18 reviews (15 continue, 1 pause, 1 stop, 1 close)**.
- **85 projects** (5 closed / 75 active / 2 paused / 2 draft / 1 archived), against **86 projects in
  the committed seed** (84 of them live; `PROMPT-PARTS` and `RESEARCH` are seed-only; the live-only
  project is `OPENPLANNER-V2-DEMO-PACKAGE-ASSE-2`). The five closed are `ARCH-BIZ`, `ARCH-DATA`,
  `ARCH-MODEL`, `ARCH-PRELIM` and `ARCH-PRINCIPLES`; `REMED` (programme remediation) is the new
  active project admitted by owner decision OD-49.
- **411 architecture contracts: 159 live, 171 superseded and 175 delivery contracts**, with **182** compliance reviews (101 live contracts without a compliance review; non-conformant 4); 58 of the 85 projects carry a live contract and 27 do not.
- **39 benefit profiles** (4 active / 5 realized / 30 draft), 15 benefit-map links, 61 measurements,
  13 transitions; realization 31 `baselined` and 8 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan bindings**,
  **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 24 unassigned projects**.
- ADM phase: a 12, b 1, c 1, g 59, preliminary 8, unset 4; programme stage: capability 25,
  definition 8, delivery 42, unset 10.
- Registers: risks 162 (147 open, 10 archived, 3 mitigated, 2 accepted), issues 143 (102 open, 21
  accepted, 19 closed, 1 cancelled), benefits 129, assumptions 124 (58 open), dependencies 118 (80
  open) and changes 82 (69 approved, 12 accepted, 1 open).

Compared with the prior measure (`docs/evidence/study-snapshot-2026-12-28`, the 2026-12-27 record on
bundle ecc8e60520):
- `artefacts.documents`: 2,261 → 2,279
- `artefacts.governed_assets`: 319 → 353
- `benefits.links`: 12 → 15
- `benefits.measurements`: 35 → 61
- `benefits.profiles`: 13 → 39
- `benefits.realisation.baselined`: 5 → 31
- `benefits.status.draft`: 4 → 30
- `contracts.compliance_reviews`: 174 → 182
- `contracts.kinds.delivery_contract`: 170 → 175
- `contracts.levels.consistent`: 40 → 47
- `contracts.levels.non_conformant`: 3 → 4
- `contracts.live`: 155 → 159
- `contracts.live_without_compliance_review`: 104 → 101
- `contracts.projects_with_live_contract`: 54 → 58
- `contracts.projects_without_live_contract`: 30 → 27 (drops `ARCH-BIZ`, `ARCH-DATA`, `ARCH-MODEL`, `ARCH-PRINCIPLES`; adds `REMED`)
- `contracts.superseded`: 170 → 171
- `contracts.total`: 406 → 411
- `projects.status`: 0 closed / 79 active → 5 closed / 75 active
- `projects.total`: 84 → 85
- `projects.adm_phase.g`: 58 → 59
- `projects.programme_stage.unset`: 9 → 10
- `registers.assumption.open`: 52 → 58
- `registers.change.approved`: 56 → 69
- `registers.dependency.open`: 74 → 80
- `registers.issue.open`: 96 → 102
- `registers.risk.open`: 141 → 147
- `streams.unassigned`: 23 → 24
- `tranches.states`: 14 planned / 4 retired → 1 authorised / 13 planned / 4 retired

## Derivation

The three re-measured sections are read from the snapshot's `architecture.iterations`
(165 iterations / 1,760 focus cells), `msp.benefit_dependencies` (4) and `msp.plan_bindings` (9).

Every figure is a count over the installed snapshot files; no count is typed from memory.
`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.
