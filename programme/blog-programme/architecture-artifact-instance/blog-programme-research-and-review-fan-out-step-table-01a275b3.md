---
document_id: "01a275b3-9fbd-74f6-be7e-f655f2da37f1"
version: 1
title: "BLOG-PROGRAMME — Research and review fan-out — step table"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "architecture-artifact-instance"
published_at: "2026-12-14T18:01:15.412216+00:00"
---

# BLOG-PROGRAMME — Research and review fan-out — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `blog-research-review-fanout`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `blog-research-review-fanout` in unit `BLOG-PROGRAMME`. It was produced by converter `bpmn@2` from source asset `01a26148-0d21-777c-a1b0-1dcad9224ed3` under authoring key `blog-programme-process-blog-research-review-fanout-v1`, with procedure id `01a26148-0d2e-77e2-9a75-860337ceed8c` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 12 steps of `blog-research-review-fanout` in sequence-flow order, from step 1 (`Partition the brief into at most eight research items`) to step 12 (`Publish: open one branch and one PR`). Each row gives the step number, the step name, its kind (`computed`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Partition the brief into at most eight research items | computed | Partition the brief into at most eight research items |
| 2 | Plan has at most eight items? | computed | Plan has at most eight items? |
| 3 | One researcher per item (serial) | computed | One researcher per item (serial) |
| 4 | Flatten the collected researcher outputs | computed | Flatten the collected researcher outputs |
| 5 | Merge once into one dossier (rows and document in one transaction) | computed | Merge once into one dossier (rows and document in one transaction) |
| 6 | Map the claims to sentences; keep the unresolved set | computed | Map the claims to sentences; keep the unresolved set |
| 7 | One verifier per unresolved sentence (serial) | computed | One verifier per unresolved sentence (serial) |
| 8 | Converge N verdicts to pass or fail | computed | Converge N verdicts to pass or fail |
| 9 | Converged pass? | computed | Converged pass? |
| 10 | Certify; write one blog_review row | computed | Certify; write one blog_review row |
| 11 | Prepare publish; write article evidence only after a pass | computed | Prepare publish; write article evidence only after a pass |
| 12 | Publish: open one branch and one PR | computed | Publish: open one branch and one PR |

## Links

- `derivation` → `process_application_realization`

The bullet above records the typed relationship for this process flow in unit `BLOG-PROGRAMME` for process key `blog-research-review-fanout`; it ties the instance to the named target, and it is the link carried by this artefact alongside the step table and the source BPMN document.

## Document

The source of record is the ingested BPMN document `processes/blog-research-review-fanout.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `blog-research-review-fanout` for unit `BLOG-PROGRAMME` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
