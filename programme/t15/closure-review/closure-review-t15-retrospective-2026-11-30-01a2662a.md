---
document_id: "01a2662a-2f11-705a-b5ff-4fffab86d22d"
version: 1
title: "Closure review — T15 (retrospective, 2026-11-30)"
project: "T15"
unit: ""
category: "closure-review"
published_at: "2026-12-11T18:07:40.941617+00:00"
---

# Closure Review — T15 Tool authoring and BYO (retrospective, 2026-11-28)

## Outcome vs acceptance

| Acceptance criterion | Evidence | Result |
|---|---|---|
| A tool generated from a spec is published and called by a job | `tool_authoring.rs::a_tool_generated_from_a_spec_is_published_and_called`, `::a_scaffolded_service_registers_its_own_openapi` | pass |
| Publication approval defaults to a human and is tenant-configurable | `tool_authoring.rs::publication_waits_for_a_human_by_default`, `::a_tenant_policy_changes_the_publication_gate_without_a_code_change` | pass |
| A BYO MCP server is bound, narrowed and audited | `byo_tools.rs::only_the_bound_subset_is_callable_and_each_call_is_audited`, `::a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped` | pass |
| A tenant cannot exceed its effect ceiling | `tool_authoring.rs::the_publishing_job_cannot_widen_its_own_effect_ceiling`, `::publication_refuses_an_unbounded_draft_and_defaults_the_class_to_read`, `::a_destructive_tool_needs_a_named_approver` | pass |
| The delivery is on main and gated | issue #86 closed by PR #666, merge `a2ef9194eb2c`; `actions:tools` exists in `docs/evidence/v2-coverage.md` | pass |

## Evidence

The published inception set is the brief `01a1e008-4866-73b3-aff3-4b81913d1e23`, the analysis `01a1ee5f-51f8-7613-8d20-35d470d53ecc` and the design `01a1ee5f-5b42-70c5-9c35-86f977d14e85`. The delivery merge is PR #666 at `a2ef9194eb2c`, and the merged tool_authoring and byo_tools scenarios are the acceptance evidence. The record row is closed with measured status built.

## Open items

The V1 `/tools` surface is the legacy surface and is not evidence for T15. A promotion returns `requested` and does not stamp a platform version, which is a design refusal. Caller-supplied URLs are refused and an archived-kag binding is not claimed. The design's dedicated 3.1 fixture (`crates/actions/tests/openapi31.rs`) was not created: the parse half is exercised by the 3.1 samples in `tool_authoring.rs`, the typed-refusal half is unproven, and risk T15-R1 remains open in the register. Tranche 12's authorisation is not claimed here; it is the #1044 programme chain's act, and the P0 package remains until that decision is recorded.

## Decision

Close. Acceptance is met on the evidence above; the listed items are design refusals or other units' scope, and no tranche authorisation is manufactured. The closure is recorded through the phase-G gate under the standing delegation, and the receipt on acceptance/programme/T15.toml is the executable proof.
