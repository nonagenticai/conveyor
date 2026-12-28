---
document: BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING/evidence
version: 1
status: draft
project: BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING
category: evidence
artifact_kind: evidence
phase: g
plateau: hld
---

# Blog article: visual-management-visible-without-asking — Evidence

## Committed evidence

| Artefact | What it shows |
|---|---|
| `acceptance/programme/BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.toml` | 12 gate checks, 1 scenario and 11 scope rows |
| `scripts/ci/tests/blog_b023_acceptance_proof.sh` | the registration proof for `BLOG-B-023.1` |
| `scripts/ci/tests/blog_b023_manifest_coverage.sh` | manifest coverage, with altered copies refused |
| `scripts/ci/tests/blog_b023_closure_package.sh` | the document set and the receipt check |
| `docs/plans/architecture/a3-remediation-plan.json` | the project, WBS and scenario inventory rows |
| `docs/plans/architecture/a2-trace-matrix.json` | the C-10 and RQ-13 traces |
| `docs/evidence/architecture-buildout/phase-g-compliance-coverage/evidence.json` | the earlier finding that the live project had no ADM phase |

## Live observations, 2026-12-28

| Observation | Result |
|---|---|
| `runs.get` for `01a2bb27-b451-7b24-b6eb-40edb002c8eb` | status `failed`, error class `workflow_failed`, final step `review_terminal_fail`, finished 2026-12-28T06:10:24Z |
| `runs.list` for the article's card | no later run and no run in progress |
| `projects.get` | status `active`, backlog lane `DOING` |
| `wbs.list`, `baselines.list`, `architecture.contracts_list`, `architecture.reviews_list` | 0 rows each |
| GET `https://nonagentic.ai/blog/visual-management-visible-without-asking/` at 18:16Z | HTTP 404 |

These are one-time readings. The offline fixtures do not repeat them, so read them again before any
closure decision.

## Generated at the final head

`docs/evidence/rework/BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING/scenario-runs.json`,
`docs/evidence/rework/BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.json` and the project's row in
`docs/evidence/claims.json` are generated after the last content commit.

## Limits

- The offline scenario proves registration, not publication.
- The B-023 Rust regression tests were not compiled or run for this package. They run in CI.
- No measurement of reader benefit exists, and the A3 plan records no benefit for the project.
