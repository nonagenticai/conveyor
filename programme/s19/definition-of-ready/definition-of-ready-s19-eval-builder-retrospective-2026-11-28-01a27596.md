---
document_id: "01a27596-4167-706e-af47-77b44b8ad547"
version: 1
title: "Definition of Ready — S19 Eval Builder (retrospective, 2026-11-28)"
project: "S19"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:40:07.993095+00:00"
---

# Definition of Ready — S19 Eval Builder (retrospective, 2026-11-28)

## Independent

S19 ports no old surface: its `parity_ids` is `PENDING-S0` because there is no legacy id to port, and its tables, modules and actions are net-new rather than a rewrite of another member's work. The only couplings are additive contract changes to S03's `approval` and S16's `inference_call`, each recorded in the plan's §9 decisions, so the member can be built and reviewed on its own lane without editing another member's behaviour.

## Negotiable

The scope boundary is explicit and was negotiable in the plan's own terms: no UI is built here — screens 15–20 are declared so S12 cannot invent them — no model call of S19's own, no hosting, no embeddings; the hillclimb loop and the cost search belong to S20; the benchmark instrument stays S17/S18's; and `inference-router` and `billing_service` are not absorbed. What remains negotiable inside the boundary is the implementation shape, not the surface.

## Valuable

The value is one sentence with a number behind it: did this prompt, model or procedure change help? The instrument answers with a confidence interval, a per-case transcript behind every score, and a health audit that says whether the number can be believed. That replaces a directory of `results.jsonl`, `traces/` and `report.html` with rows a person and an agent can both read under the same scopes.

## Estimable

The plan estimates the work as seventeen ordered steps across three parts, each naming its modules and its test target: migration and domain, store, actions, the case driver, the four runner properties, the jobs, the graders, the served-model assertion, the report, the audit, the interop round trip, the scope sites, and the lock regeneration. The module list is explicit — `crates/domain/src/eval`, `crates/store/src/eval`, `crates/actions/src/eval` — so the work can be sized against named files rather than a theme.

## Small

Each part is independently demonstrable: Part A proves an eval reaches `inputs_approved` and a run is refused until it does; Part B proves a five-case pilot yields five complete result rows with a transcript and a grade object; Part C proves a report recomputes from raw rows and an audit reproduces. The copy-on-write version is cheap at the plan's own ceiling of about one hundred cases, and the four jobs reuse S06's queue rather than adding a second one.

## Testable

Every acceptance item is a named test binary with an exact filter, and several are deliberately negative: a column count that must be zero, an index that must refuse a duplicate, a slot that must stay empty after a failure, an oracle that must score near 100 percent and a null that must score near 0 percent. The plan also warns that a libtest filter matching zero tests exits zero, so each filter is listed before it runs; that warning is itself part of testability.

## Dependencies

The project's recorded dependencies are S02, S03, S04, S06, S09, S10, S11 and S16. S04 supplies the registry and invocation engine, S06 the approval and job primitives, S10 the one model call, S11 the procedure and run-step trace sources, S09 the document and object store for export, S02 and S03 the platform schema and control plane, and S16 the inference ledger. S16 is planned and not built at the snapshot — migration 0024 is reserved and unapplied — which is the plan's open question 1 and the reason the cost derivation is the first risk row.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
