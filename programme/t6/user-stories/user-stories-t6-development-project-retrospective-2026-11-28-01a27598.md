---
document_id: "01a27598-b198-71d9-8b68-df65ea1c20d8"
version: 1
title: "User stories — T6 Development project (retrospective, 2026-11-28)"
project: "T6"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:42:58.749465+00:00"
---

# User stories — T6 Development project (retrospective, 2026-11-28)

## Personas

The implementer, who runs a lane and must not decide the gates that judge it; the reviewer, who reads the project row rather than a chat summary; the release manager, who proves a deployed digest; and the sponsoring group, which decides the close on the record.

## Stories

- As the implementer, I want every step of my delivery recorded on one row, so that the review reads the record and not my description of it.
- As the reviewer, I want a red CI run to refuse the merge, so that a green claim cannot overrule the instrument.
- As the release manager, I want a deploy without a tested rollback refused, so that every deploy I approve is reversible.
- As the sponsoring group, I want the gates decided by an approver distinct from the builder, so that the close is a governance act.

## Scenarios

- Given a delivery in flight, when each step completes, then the project row carries lane, PR, CI, review, merge, deploy and live verify.
- Given a red CI run, when the merge gate is requested, then it refuses and the refusal is recorded.
- Given a deploy without a rollback, when it is attempted, then it is refused; given an exercised rollback, then both digests and the schema generation are recorded.
- Given an approval gate, when the implementer attempts to decide it, then the store refuses.

## Verify

- `cargo test -p conveyor-actions --test development_project` — the six named scenarios.
- `python3 scripts/verify-project.py --project T6` — the receipt.
- The 2026-11-27 live rollback record — the behaviour against a later migration.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #80 — T6 — Development project
  - #963 — programme: tranche 11 — S14, T6, T8 packs, readiness and the two closures
  - #1333 — record: T19F — the 3 open rework packages as one project work package
- This document's published page: `docs/design/docs/output-01a22ba4-8f6f-72e4-a2b1-eae48393113b.html`.

## Notes

- Scope: the stories of T6 — Development project; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
