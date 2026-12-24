---
document_id: "01a26610-ce5a-73ab-a458-6991109d8d02"
version: 1
title: "Evidence — T6 Development project"
project: "T6"
unit: "T6"
category: "evidence"
published_at: "2026-12-11T17:56:11.454721+00:00"
---

# Evidence — T6 Development project

## Claim

T6 delivered the conveyor's governed development capability: every step of a delivery is recorded on one project row, a red CI run refuses the merge, the implementer cannot decide the gates that judge it, and a deploy without a tested rollback is refused.

## Evidence

- `crates/actions/tests/development_project.rs` — the six named scenarios.
- `migrations/0068_development_project.sql` — the project and rollback schema.
- Merges `00094194` (PR #658) and `a8c22f8e` (PR #672); issue #80 closed.
- `docs/evidence/2026-11-27-rollback-migration-boundary.md` — the live rollback with both digests and health checks.

## Verification

Run `cargo test -p conveyor-actions --test development_project` at a checked-out main; the CI equivalent is the merged PRs' preflight and ci-public runs. The coverage agreement is `python3 scripts/build-coverage.py --check` at `7d5ef094`.

## Links

- Closure review: `docs/plans/T6/closure-review.md` — the decision and its outcome table.
- Evidence document: `docs/plans/T6/evidence.md` — the claim, the tests and the stated gap.
- Unit: #80 — the delivery issue, closed by the two merges.
- Plan: `docs/SPEC_V2.md` §12 T6 — the gate sentence this evidence answers.

## Gap

The live rollback ran through the deployment repository, not conveyor's own deploy applier; the applier gap is another unit's scope. The rollback proof covers one migration boundary; a destructive boundary has the refusal test but no live exercise.
