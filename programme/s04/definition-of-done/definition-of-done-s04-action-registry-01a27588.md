---
document_id: "01a27588-9d77-759d-ae09-5db298f7cf15"
version: 1
title: "Definition of Done — S04 Action registry"
project: "S04"
unit: "S04"
category: "definition-of-done"
published_at: "2026-12-14T17:31:28.506333+00:00"
---

# Definition of Done — S04 Action registry

## Acceptance criteria

The `acceptance/programme/S04.toml` gate executes green: the ActionSpec derive crate exists and
registers its actions; the registry and spec vocabularies are generated; HTTP and MCP parity
holds; the served-spec lock matches; the external ingest fold round-trips.

## Evidence at completion

The acceptance receipt (`verify-project.py --project S04`) at the deployed sha; the published
project brief, evidence and closure review; the two deliverables accepted under change
`01a2054b-3f86-7959-b2ad-f1edc5b0bb55`; the tranche-3 demo credits on the tranche-3 cadence.

## Repo gate

`cargo fmt --all -- --check`, `cargo metadata --locked`, and the repository's preflight are the
compile verdict; the PR's CI and its merge are the final gate. No local compile.

## Merge and closure

One issue (#3), one branch, one PR that closes it; merged only on the full suite; the closure
gate decided by an actor other than its requester; the tranche review reads the receipt at the
snapshot's head sha.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #3 — S04 — the external action execution contract (import → invoke → restart)
  - #812 — S04 P4.1 — the live coding, worker and billing receipts
- This document's published page: `docs/design/docs/output-01a2221d-c709-7327-bd86-bbc382819379.html`.
