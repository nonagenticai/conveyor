# Study snapshot — 2026-12-24 (live public design snapshot)

`figures.json` is the evidence behind every live figure in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §5 and the §7 realization sentence.
It carries the measured values, the exact command, the transport, the manifest stamp and the
sha256 of the four projection files (`programme.json`, `msp.json`, `architecture.json`,
`artefacts.json`), each serialized as canonical JSON (sorted keys, compact separators, UTF-8) and
reconstructed from the snapshot's four sections plus `schema` and `generated_at` before hashing.

The source is the **live public snapshot** served at `/design/data/snapshot.js` (`generated_at`
**2026-12-24T15:24:35.500425+00:00**, `git_sha`
**8640da776ad05a75f110ea09de59c2ce3359b986**, `deployed_at` 2026-12-24T13:52:51Z,
`payload_sha256` `b5f6cfd2c7e1bf6c71249c8e631bfd809233ea7549645b36a327323d17d8ac0b`, tenant
`nonagentic`), fetched once at 2026-12-24T15:2xZ; the live database migration at the same window
is version **272** (`slot sync secret trigger`). No database URL, host name or secret is recorded
here, and there were no supplementary live reads (`supplementary_live_reads: null`).
`scripts/ci/check-study-freshness.py --live` implements exactly the figure derivation below.

The record now carries:

- **2,220 documents** (all published: 2,220 of 2,220); **315 governed assets**.
- **18 live tranches (numbers 0–17): 16 closed / 2 authorised**, **18 reviews (15 continue, 1 pause,
  1 stop, 1 close)**.
- **82 projects** (10 closed, 67 active, 2 paused (`M2`, `M6`), 2 draft (`BLOG-PROGRAMME`, `M7`),
  1 archived (`S06a`)), against **75 projects in the committed seed**. ADM phase G 55,
  Preliminary 8, A 12, B 1, C 1, 5 unset; programme stage delivery 42, capability 25,
  definition 8, 7 unset.
- **319 architecture contracts: 151 live, 167 superseded and 1 draft** (168 delivery contracts),
  with **174** compliance reviews (99 live contracts without a compliance review); **53 of the
  82 projects carry a live contract; 29 do not**, including the new
  `PROCESS-FLOW-PROBE-2026-12-24`.
- **13 benefit profiles** (4 active, 5 realized, 4 draft), 19 benefit-map links, 35 measurements,
  13 transitions; realization 5 `baselined` and 8 `realised`.
- **165 architecture iterations with 1,760 focus cells**, **4 benefit dependencies**, **9 plan
  bindings**, **8 approved strategy assets**, the six approved plan kinds, and one published
  document in each of the four guide-paired plan categories.
- P0's definition set: all **36** declared outputs published, plus the `evidence` and
  `closure-review` closure outputs. **5 streams, 90 cells, 18 tranches and 21 unassigned
  projects**.

Compared with the earlier same-day measure (`docs/evidence/study-snapshot-2026-12-24/`, bundle
4a205e3633, measured_at 2026-12-24T13:09:27Z, 2,219 documents, 315 governed assets, 82
projects): **documents 2,219→2,220 (all published)**; every other figure is unchanged
(projects 82, governed assets 315, contracts 319, tranches 18, benefits 13, streams 21
unassigned, iterations 165, benefit dependencies 4, plan bindings 9). The live public snapshot
was regenerated at 2026-12-24T15:24:35Z (git_sha 8640da776a) with one more published document;
this snapshot pins the figures the live freshness check compared at that stamp.

## Derivation

The three re-measured sections are read from the snapshot's `architecture.iterations`
(165 iterations / 1,760 focus cells), `msp.benefit_dependencies` (4) and `msp.plan_bindings` (9).

Every figure is a count over the installed snapshot files; no count is typed from memory.
