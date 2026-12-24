---
document_id: "01a2a33f-123f-7147-a70c-e6eea8b1eba4"
version: 1
title: "Closure review — T15 Tool authoring and BYO (reconciliation, 2026-12-23)"
project: "T15"
unit: "T15"
category: "closure-review"
published_at: "2026-12-23T14:12:41.649646+00:00"
---

# Closure review — T15 Tool authoring and BYO (reconciliation, 2026-12-23)

Supersedes the published closure review output `01a27599-5d15-761d-bb82-c6b3c3a43e26`
(2026-12-14, gate `01a27599-7aa5-7f69-8676-73957462851a`). Reconciled 2026-12-23 against the
merged evidence at main@2389a9f0e0; the measurement of every open item is in
`docs/evidence/rework/T15/2026-12-23-reconcile/evidence.md`.

## Outcome vs acceptance

| Acceptance criterion | Evidence | Result |
|---|---|---|
| A tool generated from a spec is published and called by a job | `crates/actions/tests/tool_authoring.rs::a_tool_generated_from_a_spec_is_published_and_called`, `::a_scaffolded_service_registers_its_own_openapi`; OpenAPI 3.1 typed-refusal fixture `crates/actions/tests/openapi31.rs::an_openapi31_typed_ref_is_refused` (`@verify=TOOL.10`) | pass |
| Publication approval defaults to a human and is tenant-configurable | `tool_authoring.rs::publication_waits_for_a_human_by_default`, `::a_tenant_policy_changes_the_publication_gate_without_a_code_change`, `::the_tools_publish_policy_row_is_the_gate_the_action_reads`, `::publication_refuses_an_unbounded_draft_and_defaults_the_class_to_read` | pass |
| A BYO MCP server is bound, narrowed and audited | `crates/actions/tests/byo_tools.rs::only_the_bound_subset_is_callable_and_each_call_is_audited`, `::a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped`; `crates/actions/tests/tool_byo_publication.rs::a_byo_toolkit_publishes_or_is_waived`; BYO tenant-endpoint probe `crates/actions/tests/jeveration_text_to_image.rs::tools_probe_reads_the_tenant_jeveration_endpoint`, `::tools_probe_does_not_fall_back_to_env_for_byo` | pass |
| A tenant cannot exceed its effect ceiling | `tool_authoring.rs::the_publishing_job_cannot_widen_its_own_effect_ceiling`; `crates/actions/tests/tool_bindings.rs::the_ceiling_narrows_and_the_version_conflicts`; `crates/actions/tests/tool_budget.rs::an_over_budget_tool_is_refused_before_the_backend`; `crates/actions/tests/tool_spend_budget.rs::a_spend_call_with_no_budget_is_refused_tool_budget_exceeded` | pass |
| #3139 contract — `tools.publish` requires a passing recorded-replay contract test | `tool_authoring.rs::publication_refuses_a_draft_with_no_passing_recorded_replay`, `::a_failing_replay_is_recorded_and_a_passing_replay_admits_publication`, `::publication_requires_a_passing_replay_for_every_operation` | pass |
| #3139 contract — the authoring job's binding effect ceiling cannot be skipped | `tool_authoring.rs::publishing_without_a_binding_is_refused_without_a_version_or_gate`, `::the_publishing_job_cannot_widen_its_own_effect_ceiling` | pass |
| The delivery is on main and gated | issue #86 closed by PR #666, merge `a2ef9194eb2c`; issue #3139 closed, delivered in merge `6b56c67aa7` (PR #3266); `actions:tools` is `exists` in `docs/evidence/v2-coverage.md`; `scripts/check-t15-tool-gate.py --self-test` exits 0 at HEAD mapping 4 capability clauses (12 tests), 2 contract clauses (5 tests) and 3 reconciled open-item clauses (4 tests) | pass |

## Evidence

- The 2026-12-23 reconciliation of every open item in the superseded closure review:
  `docs/evidence/rework/T15/2026-12-23-reconcile/evidence.md`.
- Delivery evidence: PR #666 (merge `a2ef9194eb2c`); issue #3139 (merge `6b56c67aa7`);
  `acceptance/programme/T15.toml`; `scripts/check-t15-tool-gate.py`;
  `scripts/ci/tests/t15_publish_contract.sh`; `docs/evidence/rework/T15.json` (verdict green,
  17 checks, snapshot `72c77c5a27489948b2b6206ed51f05f20bb28f02`).
- Open items from the superseded review, all discharged on merged evidence:
  - V1 `/tools` is the legacy surface and is not evidence for T15 — scope boundary; the gate binds only the v2 authoring/import/BYO actions.
  - Promotion stamps a platform version — `crates/actions/src/tool_authoring.rs` `PromoteOut.platform_version` (line 1220), handler stamps `toolkit.toolkit_version` (lines 2584-2601), `crates/store/src/tool_authoring.rs::open_promotion_tx` (865-913) writes `meta.platform_version`; `crates/actions/tests/tool_promotion.rs::a_promotion_stamps_the_platform_version` (`@verify=TOOL.9`) asserts the integer `platform_version` output field. The action still returns `status: "requested"` alongside the stamped version. The row-readback test named in the test's doc comment (`crates/api/tests/tool_promotion.rs`) is not in the HEAD tree; the proof at HEAD is the action-surface schema test plus the implementation.
  - Caller-supplied URLs refused and archived-kag not claimed — `crates/actions/tests/byo_tools.rs::a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped` (422 field `url`, zero destination calls, empty ledger, tenant-scoped toolkit); no archived-kag binding in `seed/toolkits/*.json`; excluded by `docs/plans/inception/T15/02-architecture-design.md`.
  - Dedicated OpenAPI 3.1 fixture — `crates/actions/tests/openapi31.rs::an_openapi31_typed_ref_is_refused` (`@verify=TOOL.10`) exists at HEAD (added in `2214ac3d40`), wired `crates/actions/tests/all.rs:557-558`, shard `scripts/ci/shard_packages.py:397`; it refuses a 3.1 document carrying `{"$ref": …, "type": …}` with HTTP 422 `openapi_typed_ref`. The parse half is covered by the 3.1 samples in `crates/actions/tests/tool_authoring.rs`. The risk row `T15-R1` (`01a22c6f-61a1-7535-ad4a-193aa70ce875`) still reads `open` in the last recorded live snapshot (`docs/evidence/t10/live/msp.json`, 2026-12-04); closing the row is a live record act, not a proof gap.
  - Tranche 12 authorisation — tranche 12 `01a1e9e1-3c15-7bd6-9249-1327c195635d` is `closed` with `authorisation_review_id` `01a22c66-d056-70af-80e9-68a039fa983b` and `authorised_at` `2026-11-30T12:21:03.752Z` (`docs/evidence/t20/tranche-review/live/tranches-list.json`); issues #1044 and #961 are `CLOSED`; `docs/evidence/rework/tranche-12/tranche-exit.json` is `ready: true` at `7f0fed9447c2cdfd42604378c132ebd698ab3bbd`.
- Later media follow-ups merged at HEAD: #3286 (`a92ae2d037`) published `media_production` with live serve-route call `docs/evidence/t14/live/2026-12-21/14-call-media_production.json`; #3436/#3438/#3444 (`5c9fc1d2ae`) record `docs/evidence/t14/live/2026-12-23/00-publish.json`, `01-probe-media_production.json`, `02-bindings-media_producer.json` and `docs/evidence/demo-film/2026-12-23/live-proof.json`; #3431 (`c70dee31ff`) adds the BYO tenant-endpoint probe tests. #3439 and #3443 are not merged at main@2389a9f0e0 and are not relied on.
- Live record state: project row `01a1d039-0d37-7f20-9959-979c31daeb5e` (`T15`) is `active` at version 18 (`docs/evidence/rework/T15/2026-12-16-projects-get.json`); the 2026-12-21 snapshot records 36 T15 outputs, all 36 with `provenance.commit` `9f38514dae2516c9ba2775143f66f22aeb95dd2f`.

## Open items

None.

## Decision

Close T15 on delivered acceptance: every item listed open in the superseded closure review
`01a27599-5d15-761d-bb82-c6b3c3a43e26` is discharged on merged evidence at main@2389a9f0e0,
including the OpenAPI 3.1 typed-refusal fixture, the promotion `platform_version` stamp and the
tranche-12 authorisation recorded by `01a22c66-d056-70af-80e9-68a039fa983b`. Recorded 2026-12-23
under the published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (rule decision
by `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from the requester).
The live project row remains `active` at version 18; updating the record status and the T15-R1
register row are separate live record acts.
