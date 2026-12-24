---
document_id: "01a27599-582f-724c-9b26-60cca2ed0d2e"
version: 1
title: "Definition of Ready — T15 Tool authoring and BYO (retrospective, 2026-11-28)"
project: "T15"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:43:42.380816+00:00"
---

# Definition of Ready — T15 Tool authoring and BYO (retrospective, 2026-11-28)

## Independent

The unit is issue #86 and its files: `crates/actions`' toolkit importer, MCP client and tool actions, the migrations that extend T13's rows, and the two test binaries. It needs no other unit's files. The real orderings are typed: T13 supplies the aggregates and broker, T6 the approval policy and service registration, P0 the programme definition, and the record marks all three closed.

## Negotiable

The outcome — the four gate criteria and the design's eight scenarios — is fixed. The importer's internal shape, the exact action names, the test fixtures and the wording of the record are negotiable and were settled at delivery, not in the brief. The retrospective packing does not re-open any of them.

## Valuable

The delivery maps to benefit B2 (less bespoke tooling: a tenant publishes a spec or a bound MCP subset instead of bespoke glue) and B6 (predictable delivery: the receipt, the exit and the record set). Its value is that a tenant can author tools without a platform release while publication, ceiling and audit stay under platform control.

## Estimable

The baseline is `main@70d31773`, the design names every table, column and action, the two test binaries are named, and issue #86 carries the delivery scope. Every acceptance command is a test path, and the review date and owner of each risk are recorded in the register.

## Small

One unit, one issue #86, one branch and one PR #666. The delivery adds columns, actions and tests to one binary — not a new service, port or control plane — and the retrospective packing is one content pack plus the readiness rows for tranche 12.

## Testable

Every scenario names its test in `crates/actions/tests/tool_authoring.rs` or `byo_tools.rs`; the gate sentence is executable; the 3.1 residual is named as risk T15-R1 rather than hidden. A scenario with no test is reported as open, not marked ready.

## Dependencies

T15 declares `needs` on T13, T6 and P0, all closed on the record; no blocked-by edge remains. The tranche-level ordering is the programme owner's authorisation of tranche 12, recorded by #1044, which gates execution but not the delivered build.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
