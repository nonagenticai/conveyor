---
document_id: "01a2757e-d9f9-70bd-9974-519ff45272f1"
version: 1
title: "Evidence — T15 Tool authoring and BYO"
project: "T15"
unit: "T15"
category: "evidence"
published_at: "2026-12-14T17:05:21.924261+00:00"
---

# Evidence — T15 Tool authoring and BYO (retrospective, 2026-11-28)

## Claim

T15 delivers the tool authoring front door: a tool generated from a spec is published and called by a job, publication approval defaults to a human and is tenant-configurable, a BYO MCP server is bound, narrowed and audited, and a tenant cannot exceed its effect ceiling. The record marks the project closed and measured built; the delivered merge is PR #666 at `a2ef9194eb2c`.

## Evidence

The merged scenarios are `crates/actions/tests/tool_authoring.rs::a_tool_generated_from_a_spec_is_published_and_called`, `::a_scaffolded_service_registers_its_own_openapi`, `::publication_waits_for_a_human_by_default`, `::a_tenant_policy_changes_the_publication_gate_without_a_code_change`, `::the_publishing_job_cannot_widen_its_own_effect_ceiling`, `::publication_refuses_an_unbounded_draft_and_defaults_the_class_to_read`, `::a_destructive_tool_needs_a_named_approver` and `crates/actions/tests/byo_tools.rs::only_the_bound_subset_is_callable_and_each_call_is_audited`, `::a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped`. The design's promotion refusal is proved by `tool_authoring.rs::promotion_is_not_an_admin_toggle`.

## Verification

The verification route is the GitHub-hosted preflight for the compile and lint verdict and the PR's `ci-public` as the final gate at the merge commit. The targeted binaries are `tool_authoring` and `byo_tools` in `conveyor-actions`, can be run through `[redacted-path] for an interactive check, while the acceptance evidence is the merged suite at PR #666, whose preflight, dco, checks and image checks all concluded SUCCESS at merge `a2ef9194eb2c`. rbuild was retired on 2026-11-20 and no retired command is claimed in this record.

## Links

- `docs/plans/inception/T15/00-project-brief.md`, `01-inception-analysis.md`, `02-architecture-design.md`
- `docs/plans/T15/evidence.md`, `docs/plans/T15/closure-review.md`
- Issue #86; PR #666; `acceptance/programme/T15.toml`; `docs/evidence/v2-coverage.md`

## Gap

The V1 `/tools` surface is the legacy surface and is not evidence for T15. A promotion returns `requested`; no platform version is stamped. Caller-supplied URLs and an archived-kag binding are refused or unclaimed by design. No other delivery gap is named by the record; the remaining open package is the tranche authorisation, which is #1044's act.
