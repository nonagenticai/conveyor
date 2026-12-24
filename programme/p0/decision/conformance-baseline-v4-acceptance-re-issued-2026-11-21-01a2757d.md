---
document_id: "01a2757d-f844-770f-83b6-4291d14f127b"
version: 1
title: "Conformance baseline v4 — acceptance (re-issued, 2026-11-21)"
project: "P0"
unit: "#526"
category: "decision"
published_at: "2026-12-14T17:04:23.985309+00:00"
---

# Conformance baseline v4 — acceptance (2026-11-21)

## Context

The U5a batch reworked the seven tranche-0 projects through the full lifecycle and re-derived the
ledger from a fresh snapshot of the live record: `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated
`2026-11-21T18:17:55.718331+00:00`, 116 published outputs. The committed v3 ledger was
derived before the batch; the fresh audit reports **196 P0/P1 entries — 30 P0 / 166 P1**.

This is the re-issue of `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`: its evidence line embedded the operator's snapshot path, which
must not appear on the product's public surface. The decision, the counts and the entries are
unchanged.

## Decision

`conveyor-approver` accepts baseline v4 under the U5 delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, with
`conveyor-e2e` as executor. The twelve tranche-0 entries are **deleted, not re-dated**: the batch
fixed them. The 62 new entries are the fresh truth the frozen pack understated — 28 SAFe planning
gaps (13 tranches with no PI cadence or refinement row, and tranche 1's plan and objectives), 3
closure-review gaps (T1–T3) and 31 declared outputs that are not published. Every entry carries a
disposition (`rework`), an owner and an expiry of 2027-02-18.

## Consequences

Strict publish is green against v4: a new or worsened P0/P1, an expired entry, an entry without an
owner, or a baseline without its acceptance header fails the publish. The burn-down is per batch:
U5b–U5h delete their entries, U6 measures the benefits, and U7 requires zero unwaived P0/P1 before
the programme is called viable.

## Evidence

- the retained snapshot: `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated `2026-11-21T18:17:55.718331+00:00`, manifest `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`, 116 outputs (the retained directory is named by its SHA, never by an operator path)
- `docs/evidence/conformance-gap-register.json` and `.md`, derived from the same audit
- the tranche-0 records and the seven green manifests at the same SHA
