---
document: merqi/M2-artifact-review-surfaces
version: 1
status: draft
project: M2
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M2 — the artefact review surfaces

conveyor#2122 P1 asks one question of every reviewable artefact class: **which read reaches it,
and at which kind?** The table below is the answer, and the proof is mechanical: the test
`every_artefact_class_has_a_review_route` parses this table and fails on any row whose read is
neither a registered action nor an existing screen file. A class with no route is a hole, not a
decision.

The four `review.artifacts` kinds are one cross-project `UNION ALL`: a document awaiting a publish
decision, a `delivery-manifest` export, a run with an open `review_item`, and an open
`run_annotation` on a run stage. A pruned run leaves its open annotation in place as a detached
row (`run_id` and `run_step_id` set null by migration 0218), titled `Detached annotation`, and it
stays in the `annotation` queue. A run's output artefact is the exception — it is opened from the
run it belongs to through the Studio's existing artefact screen, so it has no queue row.

| class | read | kind |
|---|---|---|
| run review item | `review.artifacts` | run-review |
| document awaiting publish | `review.artifacts` | document |
| delivery manifest | `review.artifacts` | delivery-manifest |
| run output artefact | `apps/web/src/screens/studio/artifact.rs` reader (existing screen) | — |
| annotated stage | `review.artifacts` + `annotations.list` | annotation |

## The decisions each item carries

A queue item is only useful if the opener has what the decision acts on. For the two document
classes that is `document_id`; for a run review it is `run_id` + the `review_item` `item_id`; for
an annotation it is the `run_annotation` `item_id`, its own `body`, `author_id` and `timecode_ms`,
and the `run_id` + annotated `stage_id` (`run_step_id`) while the run and stage still exist. A
detached annotation — left behind when `run.prune` deletes its run (migration 0218) — queues with
`item_id` and its content fields intact, `run_id` and `stage_id` null, and the title `Detached
annotation`. `body`, `author_id` and `timecode_ms` are returned only for the `annotation` class
(and `timecode_ms` only when the annotation carries one); they are null for every other class. The
matrix's `kind` is the discriminator the console uses to choose which of those ids it navigates
by, and the queue never invents one the class does not carry.

## Filtering

`review.artifacts` is tenant-scoped on every branch, so the union never crosses a tenant. The two
optional filters narrow without changing the set of classes: `project_id` keeps one project's
artefacts across all four kinds, and `kind` keeps one class across every project. A detached
annotation has no project, so it is returned only when `project_id` is omitted.
