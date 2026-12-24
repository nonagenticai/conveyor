---
document_id: "01a27598-fb54-7771-b2fc-57f3955e9a06"
version: 1
title: "User stories — T8 Organisational memory (retrospective, 2026-11-28)"
project: "T8"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:43:16.352227+00:00"
---

# User stories — T8 Organisational memory (retrospective, 2026-11-28)

## Personas

The lesson author, who proposes from a run and must not promote alone; the reviewer, whose review promotes or rejects a source draft; the programme manager, who reads promoted lessons as doctrine; and the SRO, accountable for the memory the programme acts on.

## Stories

- As the lesson author, I want to propose a lesson with its evidence, so that what a run taught is not lost with the session.
- As the reviewer, I want a one-reference lesson refused, so that doctrine is never built on a single observation.
- As the programme manager, I want a bad run's lesson recorded as proposed and not promoted, so that a failure cannot quietly become policy.
- As the SRO, I want every promotion to carry its references and its reviewer, so that a later reader can challenge the conclusion.

## Scenarios

- Given a lesson with one evidence reference, when it is proposed, then the action and the store both refuse it.
- Given two independent references, when a person reviews the source draft, then the lesson is promoted; when the person rejects it, then it is rejected and stays out of doctrine.
- Given a failed run, when a lesson is recorded, then it is proposed and not promoted.
- Given the delivery, when the merge head is checked, then the gate that delivered it is green.

## Verify

- `cargo test -p conveyor-actions --test lessons` — the three action scenarios.
- `cargo test -p conveyor-store --test lesson` — the database's independence refusal.
- `python3 scripts/verify-project.py --project T8` — the receipt.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #79 — T8 — Organisational memory
  - #963 — programme: tranche 11 — S14, T6, T8 packs, readiness and the two closures
  - #1334 — record: S19 — the 2 open rework packages as one project work package
- This document's published page: `docs/design/docs/output-01a22bb0-364f-72d5-8106-dae3d6f30ec4.html`.

## Notes

- Scope: the stories of T8 — Organisational memory; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
