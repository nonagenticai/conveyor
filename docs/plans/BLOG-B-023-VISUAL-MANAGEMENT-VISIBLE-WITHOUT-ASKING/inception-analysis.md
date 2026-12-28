---
document: BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING/inception-analysis
version: 1
status: draft
project: BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING
category: inception-analysis
artifact_kind: inception-analysis
phase: g
plateau: hld
---

# Blog article: visual-management-visible-without-asking — Inception analysis

Output of work package #4253 (`wp:c8eaedea-24f5-550c-8472-0c5c80dd3270`). Measured 2026-12-28.
Live facts were read through the read-only operator path.

## Current state

| Subject | Measured state | Source |
|---|---|---|
| Registration | one project in tranche 0 under C-10, traced to RQ-13 | `docs/plans/architecture/a3-remediation-plan.json`; `scripts/ci/tests/blog_b023_acceptance_proof.sh` |
| Live project row | status `active`, version 2, type `blog_article`, backlog lane `DOING`; no programme link and no tranche on the live row | `projects.get` |
| Live WBS, baselines, contracts, reviews | 0 rows each | `wbs.list`, `baselines.list`, `architecture.contracts_list`, `architecture.reviews_list` |
| Plan WBS | 2 phases, 2 work packages, 1 deliverable, all `open` | A3 plan `wbs_nodes` |
| Article review | last review run `01a2bb27-b451-7b24-b6eb-40edb002c8eb` failed | `runs.get` |
| Public page | HTTP 404 | `https://nonagentic.ai/blog/visual-management-visible-without-asking/` |

The A3 plan and the live record therefore differ: the plan has a tranche and a WBS, and the live
project has neither.

## RQ-13 applied to one article

RQ-13 asks that a campaign run as a regular MSP programme with SAFe projects. For this project that
means the article has a project row, a tranche, work packages, a deliverable and a gate like any
other project. The A3 plan provides them. The live baseline, contract and review do not exist yet.
The A2 trace matrix records the source status of RQ-13 as "CLAIMED (not built)".

## Why the last review failed

Run `01a2bb27-b451-7b24-b6eb-40edb002c8eb` started 2026-12-28T05:37:49Z and finished
2026-12-28T06:10:24Z. Its final step stopped with `review_terminal_fail` after 3 review attempts.
Five sentences failed fact verification:

| Finding code | Sentences | Meaning |
|---|---:|---|
| `uncited_external` | 2 | an external or classical statement has no citation marker |
| `claim_not_grounded` | 2 | the cited lexicon page does not support the sentence |
| `unbuilt_as_built` | 1 | an adopted requirement is presented as built |

The gate worked as designed: it refused an article with unsupported statements.

## Existing work to reuse

- `docs/plans/blog/B06-review-and-validation.md` defines the review checklist and correction loop.
- `docs/plans/blog/B07-publish-and-retrieval.md` defines the one-PR publication and retrieval check.
- `crates/blog/tests/b023_*.rs`, `crates/actions/tests/b023_*.rs` and
  `crates/workflow/tests/b023_*.rs` hold the regression tests from earlier B-023 defects.
- Commit `74f21a9299` (#4323) changes slice coverage, retargeting and the fixer's grounding rule.
  Whether the failed run used that code was not measured.

## Risks

- A repeat review can fail again; no run has shown the current draft passing.
- The plan still contains an older note that routes this row to `archive`
  (`solution_blocks.duplicate_resolutions`, finding A2-F-16, "DEC-PROBES pending"). `DEC-PROBES` is
  now decided and the row is registered. The note is stale and is left unchanged here.
