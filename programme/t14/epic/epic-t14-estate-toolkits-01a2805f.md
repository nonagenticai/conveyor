---
document_id: "01a2805f-362f-7209-b174-a14d0fae153f"
version: 1
title: "Epic — T14 Estate toolkits"
project: "T14"
unit: "T14"
category: "epic"
published_at: "2026-12-16T19:41:09.311686+00:00"
---

# Epic — T14 Estate toolkits

## Epic

each published toolkit has a probe and one live call; `scientific_processor` is scaled up for its probe and one live call, then scaled back; a zero-use report exists; a backend outage unbinds new runs and in-flight runs finish

The project row `01a1d039-0d37-7896-adfb-fa7bd2279dfd` is `active` at version 21 (tranche 4, phase G). SPEC_V2 slice T14 (docs/SPEC_V2.md §12)

Acceptance is discharged by `acceptance/programme/T14.toml` and its executable capability check `T14-toolkit-gate` (`scripts/check-t14-toolkit-gate.py --self-test`): the named tests and live receipts exercise the declared gate clause by clause: each published toolkit has a probe and one live call; `scientific_processor` is scaled up for its probe and one live call, then scaled back; a zero-use report exists; a backend outage unbinds new runs and in-flight runs finish

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| each published toolkit has a probe and one live call | proved by the named executable tests, bound by `T14-toolkit-gate` | `crates/actions/tests/t14_live_receipts.rs::every_published_toolkit_carries_a_live_probe_and_one_live_call`, `crates/actions/tests/t14_live_receipts.rs::every_internal_published_toolkit_carries_a_serve_route_receipt`, `crates/actions/tests/t14_live_receipts.rs::the_lean4_toolkit_carries_its_2026_12_07_receipts`, `crates/actions/tests/t14_live_receipts.rs::the_discovery_toolkit_is_published_with_its_dated_receipts`, `crates/actions/tests/t14_live_receipts.rs::the_unlimited_svg_toolkit_carries_its_2026_12_13_receipts`, `crates/actions/tests/t14_live_receipts.rs::the_recorded_ops_receipt_is_the_serve_routes_own_answer`, `crates/actions/tests/estate_toolkits.rs::the_scientific_toolkit_publishes_published_and_calls`, `crates/actions/tests/estate_toolkits.rs::a_probe_green_toolkit_is_callable` |
| `scientific_processor` is scaled up for its probe and one live call, then scaled back | proved by the named executable tests, bound by `T14-toolkit-gate` | `crates/actions/tests/t14_live_receipts.rs::the_scale_zero_use_and_outage_receipts_exist` |
| a zero-use report exists | proved by the named executable tests, bound by `T14-toolkit-gate` | `crates/actions/tests/estate_toolkits.rs::the_zero_use_report_flags_only_uncalled_tools` |
| a backend outage unbinds new runs and in-flight runs finish | proved by the named executable tests, bound by `T14-toolkit-gate` | `crates/actions/tests/estate_toolkits.rs::a_failed_probe_unbinds_and_the_call_is_409`, `crates/actions/tests/estate_toolkits.rs::an_in_flight_run_finishes_after_the_unbind` |

## Enablers

- Execution: `scripts/check-t14-toolkit-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_t14.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/T14.toml` (16 checks, 16 gate_checks).

- Live delivery contract `01a23ac5-5a4f-76ce-a3b7-444b6ec94268` (version 2, status `live`).

- Phase-G compliance review `01a2800e-8d0c-7232-8cae-404bb3a5db91` (level `consistent`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 36 outputs for `T14` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/T14.json` and `docs/evidence/rework/T14/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 10 |
| Time criticality | 9 |
| Risk reduction / opportunity enablement | 10 |
| Job size | 8 |
| **WSJF** | **(10 + 9 + 10) / 8 = 3.6** |

The inputs are 1 accepted WBS deliverable(s): `01a223a0-5762-74b2-954c-348dd6a88cd4` — The estate-toolkit import wave — live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts.


## Dependencies

- needs `T13` Tool platform
- needs `P0` Programme definition — vision, blueprint, plan and project briefs


## Links

- Plan: `docs/SPEC_V2.md#12`.

- Acceptance: `acceptance/programme/T14.toml`, `scripts/check-t14-toolkit-gate.py`, `scripts/ci/tests/test_audit_t14.py`, evidence `docs/evidence/rework/T14.json`.

- Issues: #83, #558, #560, #561, #688, #776.

- Review and contract: review `01a2800e-8d0c-7232-8cae-404bb3a5db91`, contract `01a23ac5-5a4f-76ce-a3b7-444b6ec94268`.
