---
document_id: "01a2758a-22ca-7430-b179-1817d9b47fa9"
version: 1
title: "Definition of done — Model and contracts (T0)"
project: "T0"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:33:42.307333+00:00"
---

# Definition of done — Model and contracts (T0)

## Acceptance criteria

| Criterion | Verify |
|---|---|
| The five spine tables and the extended `department` exist with FORCE RLS; `run.job_binding_id` and `run.release_hash` are nullable | `organisation_tables_are_forced_rls`; `job_departments_are_ordered_and_placement_is_validated` |
| The release hash is deterministic over the canonical snapshot and publish is idempotent | `release_hash_is_deterministic_and_publish_is_idempotent` |
| A binding agrees with its release's executor anatomy | `a_binding_must_agree_with_the_release_executor` |
| A retired or mismatched binding is refused `409 job_binding_stale` before the insert, naming both hashes, with no row written | `run_on_a_retired_binding_is_refused_409_before_the_insert`; `a_run_pins_its_binding_and_a_retired_or_mismatched_pin_is_refused` |
| An active binding pins `job_binding_id` and `release_hash` on the run | `a_run_on_an_internal_agent_binding_records_its_pinned_agent`; `a_run_without_a_binding_records_no_agent` |
| A binding with no executor is `422`; a viewer publish is `403` and writes no row | `a_binding_without_an_executor_is_422_and_a_viewer_is_403` |
| Every organisation action is one `ActionSpec` over HTTP and MCP, with `served-spec.lock.json` matching | `cargo test -p conveyor-actions --test registry --test parity_http_mcp` |
| A test-only third executor kind registers without editing the run path | `third_executor_kind_registers_without_editing_the_run_path` |
| The five decision tables exist with FORCE RLS and no evaluation path | `migrations/0040_organisation.sql`; the registry carries no decision evaluation action |
| The seed is idempotent and the seeded anatomy compiles | `seed_organisation_is_idempotent_and_the_seeded_anatomy_compiles` |
| `organisation.json` is populated for a seeded tenant | `organisation_is_populated_for_a_seeded_tenant` |
| The design site renders the live rows | `node docs/design/scripts/check-data.cjs` |
| The project closes through the one gate | `acceptance/programme/T0.toml`; `docs/evidence/rework/T0.json` |

## Evidence at completion

PR #65 merged `1f48e2685e333ef2f6704e677afaae9f80e664f1` on 2026-11-14T18:40:13Z and closed #34 as COMPLETED at 18:40:15Z. The tree carries `migrations/0040_organisation.sql`, `seed/organisation.json`, `crates/domain/src/executor.rs`, `crates/store/src/organisation.rs`, `crates/actions/src/organisation.rs`, the organisation, gate and snapshot tests, and the regenerated `served-spec.lock.json`. `crates/store/src/migrate.rs` carries `(40, "organisation")`.

The rework record `docs/evidence/rework/T0.json` is green at snapshot `7f0df874e7c26681ee36923b5c17e76a99254b24` (2026-11-26): baseline approved; charter gate approved; 1 closure output published; delivery contract board-approved by an approver distinct from the requester; Phase-G review compliant and citing the published standing delegation; closure gate decided by a distinct approver; 0 active waivers; PI cadence and refinement rows for tranche-0; 1 WBS node with the four WSJF inputs; 1 accepted deliverable with a demo credit; no open P0 product finding; no open standard artefact package; no unresolved P0/P1 rework package; 14 checks pass, 0 failures.

At the 2026-11-14 closure the original charter, SoAW, delivery contract, Phase-G review and closure review had not been authored; the contemporaneous record was evidence document `01a1e688-678d-76fd-8ae7-6ca2712b64c2` and the git history. The 2026-11-26 rework authored and evidenced the governance chain above.

## Repo gate

The unit gate: `cargo test -p conveyor-store --test organisation`, `cargo test -p conveyor-server --test organisation_gate`, `cargo test -p conveyor-server --test snapshot_deterministic`, `cargo test -p conveyor-actions --test registry --test parity_http_mcp`, and `node docs/design/scripts/check-data.cjs`. The embedded migration-set test in `crates/store/src/migrate.rs` carries `(40, "organisation")`. The historical issue's P3.1 names `rbuild`; that route is retired, and the compile and lint verdict is the repository's preflight and the PR's CI. The project gate is `python3 scripts/verify-project.py --project T0`.

## Merge and closure

One unit of work: issue #34, one branch, one non-draft PR #65, merged 2026-11-14T18:40:13Z, with the issue closed COMPLETED at 18:40:15Z. The tranche-0 retrospective rework re-verified the project on 2026-11-26, and the verdict green at snapshot `7f0df874e7c26681ee36923b5c17e76a99254b24` is the closure evidence. No waiver was taken.

## Links

- Issue #34; PR #65; `docs/evidence/rework/T0.json` and `docs/evidence/rework/T0.md`; `acceptance/programme/T0.toml`.
- Spec: `docs/SPEC_V2.md` §4.1–§4.6, §10.3–§10.5, §12 T0; D38, D40, D60, D61.
