---
document: CONTENT/statement-of-architecture-work
version: 1
status: draft
project: CONTENT
category: statement-of-architecture-work
owner: solution-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: statement-of-architecture-work
phase: a
plateau: psa
---

# CONTENT — Content production — Statement of architecture work

## Live record

The architecture contract for CONTENT is `architecture.contracts` row
`01a2b65b-43b6-71bf-8f16-218c7c3abf33`: kind `statement_of_architecture_work`, title "Architecture
contract — CONTENT Content production", phase `a`, version 1, status `draft`, created 2026-12-27. It is
unapproved. This document is the repository text of the statement, draft version 1.

The A3 plan records the architecture contract profile: ADM phase `a`, plateau
`psa`, mandatory artefacts `driver_goal_objective`, `requirements_catalog`,
`solution_concept` and `stakeholder_map`, compliance gate phase g, status `pending-baseline (A4)`.

## Statement

The architecture work delivers the channel-neutral content-production core of C-12 Content production:
one content contract (spec `/2` with legacy `/1`, brief, evidence ledger with `supersedes`
corrections, benchmark and leaderboard records), one figure/asset plan and deterministic check
set, one browser QA gate and sandboxed build/verify runner, one git delivery lane that opens one
PR and never merges, fresh-agent roles and a workbench UI, and the channel adapters (website,
blog unchanged, newsletter approval-gated, video-input hand-off, other multimedia).

## Work packages (A3 re-baseline, tranche 0)

| Work package | Title | Requirement | Declared output | Anchor |
|---|---|---|---|---|
| `95abe964-c573-5ab7-82dc-0ce7861ac834` | architecture contract and scope baseline | CON-01 | `CONTENT:architecture-design` | #3896 |
| `ca41a0f6-a36f-5175-b795-5b0462f8a493` | Video/render deferred (CON-01) | CON-01 | `CONTENT:project-brief` | #3897 |
| `0fffd312-8f43-57a7-803b-d28da9d4a8e7` | Every model call ledgered and budgeted (RQ-08) | RQ-08 | `CONTENT:inception-analysis` | #3898 |

## What this draft does not assert

No approval of this statement: the contract stays draft version 1, and its approval by the Architecture
Board is to record. The separate delivery contract, the baselines and the Phase-G review of 2026-12-29
are listed in `compliance-review.md`.
