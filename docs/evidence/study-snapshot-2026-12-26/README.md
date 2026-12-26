# Study snapshot — 2026-12-26 (design-pack-data bundle 17b17c4c6d + the ADR 0043 carry)

`figures.json` is the evidence behind every live figure in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §5 and the §7 realization sentence.
It carries the measured values, the exact command, the transport, the bundle's manifest stamp
and the sha256 of the four projection files (`programme.json`, `msp.json`, `architecture.json`,
`artefacts.json`), each serialized as canonical JSON (sorted keys, compact separators, UTF-8, no
trailing newline) before hashing.

This re-measure keeps the **2026-12-24** installed design-pack-data bundle
**17b17c4c6d** (`generated_at` **2026-12-24T15:24:35.500425+00:00**, `git_sha`
**e4cf308a0d36703257601af4cb2479f18fb95129**; bundle manifest `generated_at`
2026-12-24T15:24:35.500425+00:00 / `git_sha` e4cf308a0d36703257601af4cb2479f18fb95129, migration
**277** `tenant removal`, tenant `nonagentic`) and adds the seeded **ADR 0043** governed asset
carried into the snapshot by `docs/design/scripts/publish-standards.sh` (`PACK_CARRY_REGISTER=1`,
the same carry the PR gate's `build-design-pack.sh` runs). No database refresh happened; there
were no supplementary live reads (`supplementary_live_reads: null`).

The record now carries:

- **2,220 documents** (all published: 2,220 of 2,220); **316 governed assets** (315 before the
  ADR 0043 carry).
- **18 live tranches (numbers 0–17): 16 closed / 2 authorised**, **18 reviews (15 continue, 1 pause, 1 stop, 1 close)**.
- **82 projects** (10 closed / 67 active / 2 paused / 2 draft / 1 archived), against **75 projects in the committed seed**.
- **319 architecture contracts: 151 live, 167 superseded and 168 delivery contracts**, with **174** compliance reviews (99 live contracts without a compliance review).
- **13 benefit profiles** (4 active / 5 realized / 4 draft), 19 benefit-map links, 35 measurements,
  13 transitions; realization 5 `baselined` and 8 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan bindings**,
  **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 21 unassigned projects**.

Compared with the prior measure (`docs/evidence/study-snapshot-2026-12-24`):
- `artefacts.governed_assets`: 315 → 316 (the ADR 0043 carry)
- `source_files.artefacts.json`: the canonical JSON hash of `docs/design/data/artefacts.json` after
  the carry

## Derivation

The three re-measured sections are read from the snapshot's `architecture.iterations`
(165 iterations / 1,760 focus cells), `msp.benefit_dependencies` (4) and `msp.plan_bindings` (9).

Every figure is a count over the installed snapshot files; no count is typed from memory.
`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.
