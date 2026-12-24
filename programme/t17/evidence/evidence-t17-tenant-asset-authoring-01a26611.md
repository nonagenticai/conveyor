---
document_id: "01a26611-dc4a-778c-a36d-f3b2f13566f6"
version: 1
title: "Evidence — T17 Tenant asset authoring"
project: "T17"
unit: "T17"
category: "evidence"
published_at: "2026-12-11T17:56:42.940053+00:00"
---

# Evidence — T17 Tenant Asset Authoring (retrospective, 2026-11-27)

## Claim

T17 is built and its acceptance is proven by `acceptance/programme/T17.toml`: a brief plus documents draft the catalogue, documents yield linked procedure and policy drafts, an unpublished dependency is refused, a reviewed catalogue publishes with its decisions, no asset publishes itself, a non-human decision cannot complete a gate, no asset widens a tool grant, and the real-app E2E creates a draft and sees it render.

## Evidence

The evidence is `crates/actions/tests/authoring.rs` (P1.1–P1.4), `asset_review.rs` (P2.1–P2.3), `authoring_standard.rs`, `apps/web/e2e/authoring.spec.ts`, the merged PRs #632 (c29c7f52d939), #659 (38334552e9b8) and #687 (ca392a97d7d8), the published `docs/plans/T17/evidence.md` and `docs/plans/T17/closure-review.md`, and `actions:authoring = exists` in `docs/evidence/v2-coverage.md`.

## Verification

Verification is `verify-project.py --project T17` at a fresh snapshot: 15 checks plus the gate, 0 failures. The behaviour commands are `cargo test -p conveyor-actions --test authoring --test asset_review --test authoring_standard` and the Playwright authoring spec; the CI equivalent is the PRs' preflight, ci-public and web runs at the merge commits.

## Links

The links are the inception set (`docs/plans/inception/T17/`), the evidence and closure-review documents, the acceptance manifest, the seven A–D artefacts and the architecture-artefact index, the delivery contract and the Phase-G review. Issues #87, #629 and #655; PRs #632, #659 and #687.

## Gap

The gap is the dependency order: it is refused at the draft attempt, not at publish, and no publish-time check is claimed. The live procedure/policy ingestion is T16's capability; T17 proves the linked drafts and the refusals. Neither gap is a non-conformance; both are named risks T17-R1 and T17-R2.
