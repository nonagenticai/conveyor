---
document: T15/evidence
version: 1
status: published
project: T15
category: evidence
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-12-23
artifact_kind: evidence
phase: G
plateau: capability
---

# T15 — Tool authoring and BYO: evidence

## Claim

T15 delivers the tool-authoring route: a tool generated from a spec is published and called, the
publication approval defaults to a human and is tenant-configurable, a BYO MCP server is bound,
narrowed and audited, and no publishing job can exceed its effect ceiling.

## Evidence

- `crates/actions/tests/tool_authoring.rs::a_tool_generated_from_a_spec_is_published_and_called`,
  `::a_scaffolded_service_registers_its_own_openapi`
- `::publication_waits_for_a_human_by_default`,
  `::a_tenant_policy_changes_the_publication_gate_without_a_code_change`
- `crates/actions/tests/byo_tools.rs::only_the_bound_subset_is_callable_and_each_call_is_audited`,
  `::a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped`
- `::the_publishing_job_cannot_widen_its_own_effect_ceiling`,
  `::publication_refuses_an_unbounded_draft_and_defaults_the_class_to_read`,
  `::a_destructive_tool_needs_a_named_approver`
- PR #666, merge `a2ef9194eb2c`; `actions:tools` = `exists` in `docs/evidence/v2-coverage.md`.
- Issue #3139 contract clauses (`SPEC_V2` §11.5 item 1, §11.6 final sentence):
  `::publication_refuses_a_draft_with_no_passing_recorded_replay`,
  `::a_failing_replay_is_recorded_and_a_passing_replay_admits_publication`,
  `::publication_requires_a_passing_replay_for_every_operation`,
  `::publishing_without_a_binding_is_refused_without_a_version_or_gate` and the extended
  `::the_publishing_job_cannot_widen_its_own_effect_ceiling`; the contract clauses are mapped by
  `scripts/check-t15-tool-gate.py` (`T15-tool-gate`).
- Reconciled 2026-12-23 open items: `crates/actions/tests/openapi31.rs::an_openapi31_typed_ref_is_refused`
  (`@verify=TOOL.10`, the dedicated OpenAPI 3.1 typed-refusal fixture),
  `crates/actions/tests/tool_promotion.rs::a_promotion_stamps_the_platform_version`
  (`@verify=TOOL.9`), and the BYO tenant-endpoint probe
  `crates/actions/tests/jeveration_text_to_image.rs::tools_probe_reads_the_tenant_jeveration_endpoint`,
  `::tools_probe_does_not_fall_back_to_env_for_byo` (`@verify=BYOPROBE.1-2`); mapped as
  `RECONCILED_CLAUSES` (3 clauses, 4 tests).
- Later toolkit/media proofs merged at HEAD: `docs/evidence/t14/live/2026-12-21/14-call-media_production.json`
  (#3286 `a92ae2d037`); `docs/evidence/t14/live/2026-12-23/00-publish.json`,
  `01-probe-media_production.json`, `02-bindings-media_producer.json`,
  `docs/evidence/demo-film/2026-12-23/live-proof.json` (#3436/#3438/#3444 `5c9fc1d2ae`); tests
  `crates/actions/tests/media_production_toolkit.rs::published_media_production_toolkit_serves_the_tools_call_route`,
  `::committed_serve_route_receipt_is_accepted_for_the_published_toolkit`,
  `::production_publication_evidence_records_published_probe_and_binding`.

## Verification

`cargo test -p conveyor-actions --test tool_authoring --test byo_tools` on a checked-out main; the
CI equivalent is the PR's `preflight` and `ci-public` at the merge commit.
`python3 -I scripts/check-t15-tool-gate.py
--self-test` checks the T15 gate binding (4 clauses / 12 tests, 2 contract clauses / 5 tests,
3 reconciled clauses / 4 tests); the Rust tests run in `ci-public`.

## Requirement RQ-07 — fail closed on missing configuration

Added 2026-12-30, work package `af5c6e07` (#4082). RQ-07: an unresolved binding, pack, prompt or
tool refuses `409 *_not_ready` before the first call. For an authored tool:

Missing configuration | Refusal | Test
---|---|---
no binding for the tool | `409 tool_not_ready` | `crates/actions/tests/byo_tools.rs::only_the_bound_subset_is_callable_and_each_call_is_audited`
a binding that names no secret for a credentialed toolkit | `409 tool_not_ready` | `crates/actions/tests/tool_platform.rs::a_binding_without_a_credential_cannot_call_a_credentialed_toolkit`
a binding or source whose secret is not sealed | `409 tool_not_ready` | `crates/actions/tests/byo_tools.rs::an_unsealed_binding_secret_is_not_ready_before_the_destination` (`@verify=t15-wp2.1`)
no authoring binding on `tools.publish` | `422 binding_required` | `crates/actions/tests/tool_authoring.rs::publishing_without_a_binding_is_refused_without_a_version_or_gate`
no `approval_policy` row | a human gate opens | `crates/actions/tests/tool_authoring.rs::publication_waits_for_a_human_by_default`

Before this work package the third row answered `422 not_found` from inside the dispatch and left a
`tool_call` row for a call that was never made.

## Links

- `docs/plans/inception/T15/00-project-brief.md`, `01-inception-analysis.md`,
  `02-architecture-design.md`
- `docs/plans/T15/closure-review.md`; `docs/evidence/rework/T15/2026-12-23-reconcile/`
- Issue #86; PR #666; Issue #3139; `docs/evidence/v2-coverage.md`.

## Gap

`/tools` is the V1 legacy surface and is not evidence for this project. Caller-supplied URLs are
refused by design and an archived-kag binding is not claimed. The remaining items in the
2026-12-14 closure review are discharged on merged evidence at main@2389a9f0e0 (verdict table:
`docs/evidence/rework/T15/2026-12-23-reconcile/evidence.md`): promotion stamps `platform_version`
(`crates/actions/src/tool_authoring.rs`, `crates/actions/tests/tool_promotion.rs::a_promotion_stamps_the_platform_version`);
the dedicated OpenAPI 3.1 typed-refusal fixture exists
(`crates/actions/tests/openapi31.rs::an_openapi31_typed_ref_is_refused`) with the parse half
covered by the 3.1 samples in `tool_authoring.rs`; tranche 12 is authorised
(`01a22c66-d056-70af-80e9-68a039fa983b`; tranche row `01a1e9e1-3c15-7bd6-9249-1327c195635d`
state `closed`).

Open item: **T15-R1** (`01a22c6f-61a1-7535-ad4a-193aa70ce875`). The fixture above covers one
construct. Measured 2026-12-30 on the image built from main@`ccadabac0b`, other OpenAPI 3.1
constructs still imported with content dropped and `tool_authoring.validate` called the draft valid.
The fix is #4689 (#4605), merged into `project/T15` as `7cd37ca035`; it replaces the import code first
written on work package `9a034f8d` (#4080). Closing the row is a live record act.
