---
document: T17/evidence
version: 1
status: published
project: T17
category: evidence
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-11-25
artifact_kind: evidence
phase: G
plateau: capability
---

# T17 — Tenant asset authoring: evidence

## Claim

T17 delivers tenant asset authoring: a short brief plus documents drafts a reviewed catalogue of
departments, jobs, procedures and policies, which publishes with its decisions; no asset can
publish itself and none can widen a tool grant.

## Evidence

- `crates/actions/tests/authoring.rs::a_chat_brief_drafts_the_org_and_job_catalogue`,
  `::documents_yield_linked_procedure_and_policy_drafts`,
  `::a_draft_that_references_an_unpublished_asset_is_refused`,
  `::a_reviewed_catalogue_publishes_with_its_decisions`
- `crates/actions/tests/authoring_standard.rs` (the output-standard checks)
- `crates/actions/tests/asset_review.rs::the_authoring_job_cannot_publish_its_own_asset`,
  `::a_non_human_decision_cannot_complete_an_asset_gate`,
  `::an_asset_never_widens_a_tool_grant`
- T16/T17 P2–P3 (#3138, `migrations/0232_authoring_materialisation.sql`):
  `crates/actions/tests/authoring.rs::a_reviewed_organisation_asset_publishes_its_owning_row`,
  `::job_procedure_and_policy_publish_through_their_owning_actions`,
  `::every_asset_kind_is_mapped_or_refused_and_no_publish_widens_authority`,
  `::a_brief_and_documents_draft_the_catalogue_through_the_authoring_procedure`,
  `::the_authoring_pipeline_is_a_seeded_procedure_that_generates_payloads`,
  `::the_authoring_pipeline_cannot_publish_self_review_or_skip_dependencies`;
  `crates/store/tests/authoring.rs::publish_materialises_each_owned_kind_and_refuses_knowledge_pack`,
  `::a_policy_asset_cannot_widen_a_tool_grant`,
  `::the_pipeline_drafts_the_briefs_catalogue_in_dependency_order`
- Merges `c29c7f52d939` (PR #632), `38334552e9b8` (PR #659), `ca392a97d7d8` (PR #687);
  `actions:authoring` = `exists` in `docs/evidence/v2-coverage.md`. The P2/P3 unit (#3138) adds
  `authoring.draft_catalogue` and the seeded `authoring.catalogue` process beside `procedure.author`.

## Verification

`cargo test -p conveyor-actions --test authoring --test asset_review --test authoring_standard`
and `npx playwright test apps/web/e2e/authoring.spec.ts` on a checked-out main; the CI equivalent is
the PRs' `preflight`, `ci-public` and `web` at the merge commits. The P2/P3 scenarios are proved by
`bash scripts/ci/tests/t16_t17_ingest_authoring.sh T17P2.1` … `T17P3.3` at the PR head.

## Links

- `docs/plans/inception/T17/00-project-brief.md`, `01-inception-analysis.md`,
  `02-architecture-design.md`
- Issues #87, #629, #655; PRs #632, #659, #687; `docs/evidence/v2-coverage.md`.

## Gate

The five gate clauses are reproduced by one command:

```sh
bash scripts/ci/tests/t17_gate.sh
```

The command asserts the clause test targets exist in the tree (brief/draft, reviewed catalogue,
no self-publish, no grant widening), that this document carries the Gate section naming it, and
that the publish-time dependency check exists.

## Gap

The dependency order is refused at the draft attempt and re-checked at publish:
`crates/store/src/authoring.rs::asset_publish_tx` re-checks `ensure_dependencies_published`, with
`scripts/check-claims.py --publish-order` (STD.3) and `scripts/ci/tests/asset_authoring_register.sh`
holding the publish-time refusal. Every one of the nine asset kinds is now mapped in
`asset_publish_tx` to its owning aggregate in the same transaction (industry, department, job with
its published `job_release`, capability, procedure through `procedures.publish`, policy through
`approval_policies.set`, the `asset_template` project template and the inert `tool_request`), and
`knowledge_pack` is refused by name (`authoring_not_ready`, `knowledge_packs.publish` missing)
because no knowledge-pack publish action exists: the procedure's publish carries the pin. The
seeded `authoring.catalogue` procedure drafts payloads from the intake brief and documents in the
`authoring.draft_catalogue` computed step, and no step or asset can review or publish itself. The
live procedure/policy ingestion is T16's capability; this project proves the linked drafts and the
refusals. No tool-grant widening is possible and none is claimed.
