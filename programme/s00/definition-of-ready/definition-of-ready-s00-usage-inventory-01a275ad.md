---
document_id: "01a275ad-5688-7430-9d99-879f9f4cde33"
version: 1
title: "Definition of ready — S00 usage inventory"
project: "S00"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:54:23.717417+00:00"
---

# Definition of ready — S00

## Independent

S00 produces the parity baseline and nothing else; its only dependency is the source systems'
evidence. Its plan (`docs/plans/slices/S00-usage-inventory.md`) adds no table, action, event or
module (`adds_tables: []`, `adds_actions: []`, `adds_events: []`, `adds_modules: []`).
The slice stands on its own as a signed baseline: no later slice's code is needed to produce it, and its empty add lists confirm it touches no schema, action, event or module. Its only input is the source systems' evidence, so a claim on any other unit would be a false coupling.

## Negotiable

The outcome is fixed — a signed `parity/parity.yaml` every later slice consumes. The measurement
sampling and the file's exact rows are settled at delivery.
The fixed outcome is the signed parity/parity.yaml that every later slice consumes; the sampling method and the exact rows within the file are matters for delivery, not conditions fixed before the work begins. This leaves room to change how the inventory is measured without reopening what it must produce.

## Valuable

It drops zero-usage surface rather than porting it (D2/R5) and gives every later slice one id source;
S14's 100 %-of-used gate reads it.
Without this baseline each later slice would have to decide for itself what is used, rare or dropped, and dropped surface would risk being ported or decided twice. S14's 100 %-of-used gate reads the signed file directly, so the value carries through to every later acceptance.

## Estimable

Baseline `docs/plans/slices/S00-usage-inventory.md` with its four spec sections (§4, §8 S0, §9,
§11 R5); the measured starting state is recorded in §2 of the plan (25 files, no `Cargo.toml`, no
`parity/`).
The starting state is measured in §2 of the plan (25 files, no Cargo.toml, no parity directory), so the size of the work is known before it starts and the effort rests on the recorded baseline rather than on an estimate of the source systems.

## Small

One slice, one signed artefact and its supporting files; no schema, action or module.
The whole slice is one signed artefact with its supporting files; it adds no table, action, event or module, so it cannot disturb the schema, the action registry or any running surface. There is no sub-slice to split out and no migration to review.

## Testable

The manifest `acceptance/programme/S00.toml` (14 checks) and the receipt
`docs/evidence/rework/S00.json` are the test.
The manifest acceptance/programme/S00.toml carries 14 checks, and docs/evidence/rework/S00.json is the receipt that records their outcome. Each check is an executable condition over parity/parity.yaml, so the slice is done when the manifest and receipt read green.

## Dependencies

None in the plan (`depends_on: []`); every later slice depends on this one.
The plan records depends_on: [] for S00, so the slice blocks on nothing and can start first; every later slice depends on S00, because it is the one id source the programme consumes. There is no incoming dependency and no circular relation to resolve.
