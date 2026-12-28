---
document: BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING/architecture-design
version: 1
status: draft
project: BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING
category: architecture-design
artifact_kind: architecture-design
phase: g
plateau: hld
---

# Blog article: visual-management-visible-without-asking — Architecture design

Output of work package #4252 (`wp:35fcc6f3-294d-5ecb-934b-c0997c730cab`).

## Boundary

The A3 plan states that this project "owns no application-service, component, interface or data
subject". It is a consumer of the blog service AS-32
(`docs/plans/architecture/services/AS-32-blog.md`), which BLOG-PROGRAMME delivers. This design adds
no action, table, workflow or interface.

| Attribute | Value in the A3 plan |
|---|---|
| Capability | C-10 Marketing |
| ADM phase and plateau | `g` / `hld` (derived default, owner decision 2026-12-27) |
| Mandatory artefact | `compliance_review` |
| Compliance gate | `pending-baseline (A4)` |

## Path of the article

1. **Commission:** `blog.start` creates the project, card, brief document and run.
2. **Research:** `blog.research_*` and `blog.dossier_*` build the evidence dossier.
3. **Author:** `blog.framings_plan`, `blog.cores_compose` and `blog.contract_build` produce the draft.
4. **Review:** `blog.review` checks each sentence against the dossier. The correction loop is
   bounded, and a draft that still fails ends the run. **The article is stopped here.**
5. **Publish:** `blog.publish` opens one branch, one commit and one website pull request.
6. **Verify retrieval:** `blog.verify_retrieval` checks the page after that pull request is merged.

Steps 5 and 6 require a passing step 4. The article must not be published by hand to avoid the
review.

## Architecture contract and scope baseline

The live record holds no architecture contract, scope baseline or compliance review for this project
(0 rows each, read 2026-12-28). The proposed baseline content is requirement RQ-13 and deliverable
`dc56155c-0a24-5979-b489-c0b518ce937e` with its 9 outputs, exactly as mapped in
`acceptance/programme/BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.toml`.

This document is a design input. It does not approve a contract or a baseline.

## Acceptance design

- `scripts/ci/tests/blog_b023_acceptance_proof.sh` reads the A3 plan and the A2 trace matrix, and fails
  naming each trace that differs.
- `scripts/ci/tests/blog_b023_manifest_coverage.sh` checks the manifest against the plan.
- `scripts/ci/tests/blog_b023_closure_package.sh` checks this document set and the run receipt.
