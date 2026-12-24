# Study snapshot — 2026-12-23 (design-pack-data bundle 472a5de788f2)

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

This directory is the re-measure on the **2026-12-23** installed design-pack-data bundle
**472a5de788f2** (`generated_at` **2026-12-23T14:18:40.584036+00:00**, `git_sha`
**f118b11c87ce77ce1ac6b1f6ec8edea2d85fbe74**; bundle manifest `generated_at`
2026-12-23T14:18:40.584036+00:00 / `git_sha` f118b11c87ce77ce1ac6b1f6ec8edea2d85fbe74, migration
**277** `capability domain vocabulary`, tenant
`nonagentic`). No database URL, host name or secret is recorded here, and there were no
supplementary live reads (`supplementary_live_reads: null`).

The record now carries:

- **2,215 documents** (all published: 2,215 of 2,215); **315 governed assets**.
- **18 live tranches (numbers 0–17): 16 closed / 2 authorised**;
  **18 reviews (15 continue, 1 pause, 1 stop, 1 close)**.
- **81 live projects** (the 75 seed rows plus six live-only projects
  `BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING`, `ARCH-PRELIM`, `ARCH-PRINCIPLES`,
  `ARCH-DATA`, `ARCH-MODEL` and `ARCH-BIZ`), status {"active": 66, "archived": 1, "closed": 10, "draft": 2, "paused": 2}.
- **319 architecture contracts: 151 live and 167 superseded**
  (plus drafts), 174 compliance reviews, 53
  projects with a live contract and 28 without.
- **13 benefit profiles** ({"active": 4, "draft": 4, "realized": 5}),
  19 benefit-map links, 35 measurements, 13 transitions;
  the realization projection reads {"baselined": 5, "realised": 8}.
- Registers: {"assumption": {"accepted": 12, "held": 49, "met": 2, "open": 52, "satisfied": 3}, "benefit": {"accepted": 12, "baselined": 8, "claimed": 2, "identified": 3, "open": 99, "planned": 1, "realized": 4}, "change": {"accepted": 12, "approved": 56, "open": 1}, "dependency": {"accepted": 12, "at-risk": 1, "closed": 2, "met": 10, "open": 74, "satisfied": 13}, "issue": {"accepted": 21, "cancelled": 1, "closed": 19, "open": 96}, "risk": {"archived": 10, "mitigated": 3, "open": 141}}.
- Iterations, benefit dependencies and plan bindings: `architecture.iterations` total
  165, `msp.benefit_dependencies` total 4,
  `msp.plan_bindings` total 9.

## Changes since study-snapshot-2026-12-22 (bundle ba0a0ec5a5c4, generated 2026-12-21)

A `python3 -I scripts/ci/check-study-freshness.py --snapshot docs/design/data/snapshot.js --evidence docs/evidence/study-snapshot-2026-12-22`
run before this re-measure reported exactly five moved figures: `artefacts.documents` and
`artefacts.documents_published` 2,209 → **2,215**; `artefacts.governed_assets` 311 → **315**;
`benefits.realisation.realised` 4 → **8**; `benefits.realisation.transitioned` 4 → absent
(the bucket is empty in the live record). Every other cited figure is unchanged.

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
