---
document_id: "01a2758a-1d1d-71ac-b28d-adfd6e8bddf2"
version: 1
title: "Acceptance criteria — Model and contracts (T0)"
project: "T0"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:33:28.988533+00:00"
---

# Acceptance criteria — Model and contracts (T0)

## Scenarios

- The SPEC §12 T0 acceptance holds: a job is created in the conveyor, a release is published, a binding pins its hash, a run on a retired binding refuses `409 job_binding_stale`, no concept has two stores, and a test-only third executor kind registers without editing the run path.
- `migrations/0040_organisation.sql` creates `industry`, `job_catalogue`, `job_department`, `job_release` and `job_binding` with FORCE RLS and tenant policies; `department` gains `industry_id`, `ordinal` and `is_primary`; `run.job_binding_id` and `run.release_hash` are nullable and shape-checked.
- `job_release.release_hash` is SHA-256 over the canonical snapshot (explicit recursive key sort), stored under a 64-character lowercase-hex shape check; the frozen hash and snapshot cannot be rewritten.
- `job_binding` pins one release hash and one `executor_kind`; the kind is an open slug with no value check because the code registry is the authority, and `retired_at` ends its life.
- A retired or mismatched binding is refused before the insert: `RunStoreError::JobBindingStale` maps to `409 job_binding_stale`, the refusal names both hashes, and no `run` or `job` row is written.
- An active binding records `job_binding_id` and `release_hash` on the run; an internal-agent binding records its pinned agent.
- `industries.*`, `departments.*`, `job_catalogue.*`, `job_releases.*` and `job_bindings.*` are served with the new `organisation:read` and `organisation:write` scopes; each action is one `ActionSpec` over HTTP and MCP, and `served-spec.lock.json` matches the registry.
- A binding with neither executor is refused `422`; a viewer publishing a release is refused `403` with no row written.
- The decision-ladder types — `decision`, `decision_option`, `decision_policy`, `decision_policy_refinement`, `laya_inference_config` — exist as schema and contracts with FORCE RLS, and no evaluation path exists yet.
- The internal `Executor` contract lives in `crates/domain/src/executor.rs` with `procedure` and `internal_agent` implementations; a test-only third kind registers without touching the run path.
- `seed/organisation.json` loads idempotently: three industries (software, health-technology-assessment, media), the five ordered software departments (delivery, verification, operations, project_office, improvement) and 22 jobs — the five fully described jobs plus the SPEC §4.6 drafts.
- `conveyor snapshot` populates `organisation.json` for a seeded tenant with no secret value or email; the Organisation design page renders the live rows with a LIVE ribbon.
- The project closes through the one gate: charter approved, baseline approved, board-approved delivery contract with an approver distinct from the requester, compliant Phase-G review citing the published standing delegation, closure gate decided by a distinct approver, 0 waivers, 1 WBS node with the four WSJF inputs and 1 accepted deliverable with a demo credit.

## Verify commands

- `cargo test -p conveyor-store --test organisation` — `organisation_tables_are_forced_rls`, `job_departments_are_ordered_and_placement_is_validated`, `release_hash_is_deterministic_and_publish_is_idempotent`, `a_binding_must_agree_with_the_release_executor`, `a_run_pins_its_binding_and_a_retired_or_mismatched_pin_is_refused`, `third_executor_kind_registers_without_editing_the_run_path`, `seed_organisation_is_idempotent_and_the_seeded_anatomy_compiles`.
- `cargo test -p conveyor-server --test organisation_gate` — `run_on_a_retired_binding_is_refused_409_before_the_insert`, `a_run_on_an_internal_agent_binding_records_its_pinned_agent`, `a_run_without_a_binding_records_no_agent`, `a_binding_without_an_executor_is_422_and_a_viewer_is_403`.
- `cargo test -p conveyor-actions --test registry --test parity_http_mcp` — the organisation actions and the lock parity.
- `cargo test -p conveyor-server --test snapshot_deterministic organisation_is_populated_for_a_seeded_tenant`.
- `node docs/design/scripts/check-data.cjs`.
- `python3 scripts/verify-project.py --project T0` — the manifest `acceptance/programme/T0.toml`.

## Results

Met. PR #65, "feat(organisation): T0 — the organisation spine", merged `1f48e2685e333ef2f6704e677afaae9f80e664f1` on 2026-11-14T18:40:13Z and closed #34 as COMPLETED at 18:40:15Z. The merge carried `migrations/0040_organisation.sql`, `seed/organisation.json`, `crates/domain/src/executor.rs`, the store, actions and server tests, and the regenerated `served-spec.lock.json`; 41 files in total. The tranche-0 retrospective rework re-verified the project on 2026-11-26: verdict green at snapshot `7f0df874e7c26681ee36923b5c17e76a99254b24`, 14 checks pass, 0 failures, 0 active waivers, 1 closure output published, PI cadence and refinement rows for tranche-0, 1 WBS node with the four WSJF inputs, and 1 accepted deliverable with a demo credit. The 2026-11-14 closure had no contemporaneous charter, SoAW, delivery contract, Phase-G review or closure review; the rework authored and evidenced that governance chain, with the contract approver and the closure-gate approver distinct from the requester.

## Status

met — the organisation spine and the Executor seam are on `main`; the project re-closed green on 2026-11-26. Decision evaluation and decision behaviour are T2's, not carry-over from T0.

## Links

- Issue #34; PR #65; `docs/evidence/rework/T0.json`; `acceptance/programme/T0.toml`.
- Spec: `docs/SPEC_V2.md` §4.1–§4.6, §10.3–§10.5, §12 T0.
