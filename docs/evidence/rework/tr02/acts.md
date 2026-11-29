# The tranches 0–2 rework — P2 acts (2026-11-29)

Unit #996, branch `issue/996-v4-backlog-zero`. Live-record writes, measured by a fresh snapshot and
the conformance audit before and after.

## P2 — the programme-level closure and output records (7 packages)

| Act | Target | Action | Result |
|---|---|---|---|
| closure_outputs | P0 | `projects.programme_meta` | version 14 → 15 (`closure-review`), then 15 → 16 (`tranche-review`, the corrected declaration) |
| closure_outputs | S00 | `projects.programme_meta` | version 11 → 12 |
| closure_outputs | S01 | `projects.programme_meta` | version 12 → 13 |
| closure_outputs | S02 | `projects.programme_meta` | version 14 → 15 |
| closure_outputs | S03 | `projects.programme_meta` | version 11 → 12 |
| closure_outputs | SPEC-V2 | `projects.programme_meta` | version 14 → 15 |
| compose | P0:project-brief | `documents.compose` | `01a22689-192c-7299-803c-f26012a8429c` (replayed from transcript act 100) |
| compose | P0:architecture-artifact | `documents.compose` | `01a22689-2101-7399-810c-637538544665` (replayed from transcript act 102) |
| compose | P0:architecture-design | `documents.compose` | `01a2268a-6862-754c-992e-e558bc840dda` |
| compose | P0:change-control | `documents.compose` | `01a2268a-707f-700b-9208-44d166a3933e` |
| compose | P0:compliance-review | `documents.compose` | `01a2268a-7848-77ab-9d64-722550356f6b` |
| compose | P0:delivery-contract | `documents.compose` | `01a2268a-8044-74a6-abd6-5e2d575ca4d8` |
| compose | P0:inception-analysis | `documents.compose` | `01a2268a-8862-74b2-9a82-ed7b3e9d3df4` |
| compose | P0:project-baseline | `documents.compose` | `01a2268a-9032-7223-8b76-29c956388794` |
| compose | P0:project-registers | `documents.compose` | `01a2268a-982c-7216-a549-5d8dcfa29c08` |
| compose | P0:project-wbs | `documents.compose` | `01a2268a-9fff-7511-ba7e-08153d424713` |
| compose | P0:statement-of-architecture-work | `documents.compose` | `01a2268a-a7de-7296-9fc5-4fd82bbd14b8` |

The compose payloads are checked in under `p0-documents/`.

## Measured

- Before: 600 open packages programme-wide; 146 scoped to the twelve members.
- After: 593 open; 139 scoped. The seven P2 packages closed and no new package appeared
  (`scoped-before.json` / `scoped-after.json`).
- The six declarations name the category that is actually published **with a body**: `closure-review`
  for S00/S01/S02/S03/SPEC-V2, and `tranche-review` for P0, whose `closure-review` row is byte-backed
  and therefore invisible to the output index. Declaring `closure-review` on P0 first produced a new
  `unpublished_declared_output` package — the declaration was corrected, not the check.
- Two P0 documents (`project-brief`, `architecture-artifact`) were composed and published on
  2026-11-26 (transcript acts 100/102) and had disappeared from the live record; they were replayed
  unchanged from `docs/evidence/rework/P0/transcript.jsonl`.
- Nine P0 documents were authored from the live record (two contracts, the Phase G review, the scope
  baseline, the registers, the WBS, the project's own design and inception) and published; each
  carries the output standard's required headings.

## Remaining (not this slice)

139 scoped packages: `std-delivery-*` 48 · TOGAF 46 · PMP 16 · MSP 19 · `mandatory_artefacts` 7 ·
SAFe 2 · `v1-s03-2` 1.

## Measure correction (2026-11-29)

The unit's scope is measured by the invocation its own acceptance commands run — `--snapshot …
--findings … --deep-review …`. Under that invocation the twelve members carried **76** packages at
the published `main` snapshot and **64** remain at `ea8945a0e`. The raw audit, without the findings
and deep-review ledgers, reads 600 programme-wide / 146 scoped on the same snapshot; that is a
different instrument and must not be quoted as this unit's measure.

A fresh live snapshot at 13:15Z (`scripts/snapshot-live.sh`) reproduced the committed register
exactly, package for package: **392 packages, 64 scoped**, zero additions or removals.
