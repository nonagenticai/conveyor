---
document_id: "01a27598-4d45-77d1-8512-c0c305303ddc"
version: 1
title: "Requirements Catalog — S14 Cutover (Phase A)"
project: "S14"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:32.313615+00:00"
---

# Requirements Catalog — S14 Cutover (Phase A)

## Metadata

Type: requirements catalogue. Version 1, retrospective at tranche 11 (2026-11-28). Owner: the programme architect; reviewer: the Architecture Board. Phase A, PSA plateau, project S14.

## Entries

Six requirements carry the cutover: the repository rename, the runtime shape (namespace, service on 8930, PgBouncer to the primary), identity and ingress, the native parity map, decommission by object absence, and a rehearsed rollback with a timed runbook.

## Links

Derives the Business Capability Map: the requirements cluster into the two capabilities the cutover exists to leave behind — a live native service and a rehearsed rollback — and the map records them at the HLD plateau.

## Document

Each requirement names its disposition and the surviving evidence. R5 is decided by `parity/native.tsv` and `scripts/check-parity.py`, not by the legacy probe record; R6 is decided by object absence in the cluster; R7 by the runbook and its rehearsal rather than a promise.
