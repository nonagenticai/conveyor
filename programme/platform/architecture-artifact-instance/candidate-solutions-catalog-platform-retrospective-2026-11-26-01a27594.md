---
document_id: "01a27594-9af4-76dd-a4d8-3d9a594eece7"
version: 1
title: "Candidate Solutions Catalog — PLATFORM (retrospective, 2026-11-26)"
project: "PLATFORM"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:44:42.514894+00:00"
---

## Metadata

The catalog records the platform's choices with their criteria, including doing nothing. It is short because the platform's shape is deliberately singular: one CI node, one registry, one primary. The rejected options are recorded so a later session does not re-open a settled decision as a fresh idea.

## Entries

S1 is the owner's 2026-11-20 direction: the compile verdict comes from the hosted preflight, not from a local cargo. S2 is the cluster's own runner pool for the service workflows. S3 was rejected because a second CI node doubles the failure surface without addressing the queue's cause, which was too many miniature PRs. S0 was rejected on the measured waste and the direction.

## Links

The criteria are the platform's own: no local compilation, no queue behind miniature units, one failure model and a measurable budget. An option that fails a criterion is recorded as rejected rather than silently dropped; the record is the argument the next session reads.

## Document

The chosen options are the platform's live shape. The rejected ones are decisions with their reasons, not open questions. A reversal needs a new decision and this catalogue keeps the old one visible so the reversal is explicit.
