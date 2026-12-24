---
document_id: "01a2759d-7466-775d-b607-0a90704e3817"
version: 1
title: "Delivery contract — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "delivery-contract"
published_at: "2026-12-14T17:48:58.213047+00:00"
---

# Delivery contract — BLOG-PROGRAMME the conveyor-native blog programme

## Commitments

- Every article is one unit of delivery: one `blog_article` project, one work-package card, one
  story, Gherkin scenarios with unique `@verify` ids, an INVEST DoR and a scenario-per-row DoD
  (`docs/SPEC_V2.md` §5.8).
- The project delivers ten plan units B01–B10 plus the phase-2 seam R01–R05 and phase-3 R06–R11,
  each with its own acceptance command.
- Backlog prerequisites are `project_dependency` edges (`blocks|needs|supersedes|informs`), never
  a parent link; a cycle is refused.
- The homepage registers have one source of truth and one write path: B07's publish PR. Conveyor
  reads at a pinned ref and records drift rather than editing a register.
- Absence is typed (`unavailable` / `not_found`); a partial read never reports `unclaimed`; a
  split is recorded as `NEEDS-SPLIT`, never auto-performed.

## Compliance method

Compliance is proved per plan by `python3 -I scripts/ci/check-blog-plans.py --plan B0N`; for action
changes by `bash scripts/ci/gate-affected.sh`; and by the named Gherkin `Verify:` tests (nextest
tests run through `[redacted-path] interactively, with the repository's
preflight as the compile verdict). The delivery follows the lane contract: one issue, one branch,
one PR, the full CI run at the PR and again at merge, and no push or draft PR to probe CI.

## Approval

No delivery-contract row exists for `BLOG-PROGRAMME`: the `architecture.json` `contracts`
collection has 269 rows and zero BLOG-bound rows, and the project row is `draft` at version 1. The
determination is that this contract is **prepared and unapproved**. Under the separation-of-duties
rule, the role that builds the gate's subject does not certify it; the Board or owner signs, and
no session writes `owner`, `approved_by` or an approval row on the owner's behalf. Until that
signature, the commitments above are the plan set's stated obligations, not a signed contract.
