---
document_id: "01a27599-4afe-75ee-a168-698d519a9e81"
version: 1
title: "Acceptance Criteria — T15 Tool authoring and BYO (retrospective, 2026-11-28)"
project: "T15"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:43:42.063721+00:00"
---

# Acceptance Criteria — T15 Tool authoring and BYO (retrospective, 2026-11-28)

## Scenarios

The gate's four criteria are: A1 a tool generated from a spec is published and called by a job; A2 publication approval defaults to a human and is tenant-configurable; A3 a BYO MCP server is bound, narrowed and audited; A4 a tenant cannot exceed its effect ceiling. The design adds four refusal scenarios: A5 an unbounded draft is refused and an undeclared class defaults to `read`; A6 a destructive tool needs a named approver; A7 promotion is not an admin toggle; A8 a 3.1 document parses or is refused with a typed error and never imports partially.

## Verify commands

A1: `crates/actions/tests/tool_authoring.rs::a_tool_generated_from_a_spec_is_published_and_called` and `::a_scaffolded_service_registers_its_own_openapi`. A2: `::publication_waits_for_a_human_by_default` and `::a_tenant_policy_changes_the_publication_gate_without_a_code_change`. A3: `crates/actions/tests/byo_tools.rs::only_the_bound_subset_is_callable_and_each_call_is_audited` and `::a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped`. A4: `tool_authoring.rs::the_publishing_job_cannot_widen_its_own_effect_ceiling`. A5–A6: `::publication_refuses_an_unbounded_draft_and_defaults_the_class_to_read` and `::a_destructive_tool_needs_a_named_approver`. A7: `::promotion_is_not_an_admin_toggle`. A8: the 3.1 samples in `tool_authoring.rs`; the design's dedicated `openapi31.rs` fixture was not created.

## Results

A1, A2, A3, A4, A5, A6 and A7 pass on ten named merged tests at PR #666 (merge `a2ef9194eb2c`), whose preflight, dco, checks and image checks all concluded SUCCESS. A8 is partial: the 3.1 sample in `a_tool_generated_from_a_spec_is_published_and_called` proves that a 3.1 document imports, while the typed-refusal half and the dedicated `openapi31.rs` fixture were not created, so the refusal half is unproven and risk T15-R1 remains open in the register.

## Status

The gate is met: A1–A4 each carry a merged test and the closure review records the same mapping. A5–A7 are proved refusals. A8 is the one named residual — a design-level proof whose dedicated fixture was not created — recorded as an open risk and carried in the closure review's Open items, not as a passing acceptance row because the record does not manufacture proof it does not have.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #86 — T15 — Tool authoring and BYO
  - #961 — programme: tranche 12 — T15 pack, readiness and its closure record
- This document's published page: `docs/design/docs/output-01a22c6e-8dec-72dd-9922-c8f533f55d0d.html`.
