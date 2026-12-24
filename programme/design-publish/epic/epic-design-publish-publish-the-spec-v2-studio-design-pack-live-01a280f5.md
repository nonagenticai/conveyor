---
document_id: "01a280f5-d951-77c6-aa99-975879d8164f"
version: 1
title: "Epic — DESIGN-PUBLISH Publish the SPEC_V2 studio design pack, live"
project: "DESIGN-PUBLISH"
unit: "DESIGN-PUBLISH"
category: "epic"
published_at: "2026-12-16T22:25:40.026357+00:00"
---

# Epic — DESIGN-PUBLISH Publish the SPEC_V2 studio design pack, live

## Epic

The closure review exists and every declared closure output is published; the project re-closes through the one gate.

The project row `01a1d039-0d39-7414-b43c-450de170ffe1` is `active` at version 15 (tranche 0, phase Preliminary). Programme-level unit (plan: docs/design/STUDIO-SPEC.md)

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| `DESIGN-PUBLISH-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `acceptance/programme/DESIGN-PUBLISH.toml` binds the manifest's clauses to the named checks; the receipt `docs/evidence/rework/DESIGN-PUBLISH.json` records the live read-back.

- Acceptance manifest: `acceptance/programme/DESIGN-PUBLISH.toml` (14 checks, 14 gate_checks).

- Live delivery contract `01a23f9b-f0d8-7949-9494-33ba46b79ad1` (version 2, status `live`).

- Phase-G compliance review `01a28001-4b59-7eee-b35b-0b2ffc2361ac` (level `compliant`), recorded under published delegation `01a2757d-b30b-7256-990c-b6bed029befa`.

- Published record: 48 outputs for `DESIGN-PUBLISH` across 26 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, benefits-diagram, candidate-solutions, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, ...).

- Evidence: `docs/evidence/rework/DESIGN-PUBLISH.json` and `docs/evidence/rework/DESIGN-PUBLISH/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 8 |
| Time criticality | 5 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 3 |
| **WSJF** | **(8 + 5 + 8) / 3 = 7.0** |

The inputs are 1 accepted WBS deliverable(s): `01a1ff3e-50d7-74e4-bf2c-5e866b75cc86` — Publish the studio design pack and its retrospective closure record.


## Links

- Plan: `docs/design/STUDIO-SPEC.md`.

- Acceptance: `acceptance/programme/DESIGN-PUBLISH.toml`, evidence `docs/evidence/rework/DESIGN-PUBLISH.json`.

- Issues: #32, #33, #36, #37, #89, #97, #103, #149.

- Review and contract: review `01a28001-4b59-7eee-b35b-0b2ffc2361ac`, contract `01a23f9b-f0d8-7949-9494-33ba46b79ad1`.
