---
document_id: "01a27589-86e8-72ae-95fa-454afa9f9a94"
version: 1
title: "Definition of ready — Usage inventory → parity/parity.yaml (S00)"
project: "S00"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:32:55.382109+00:00"
---

# Definition of ready — Usage inventory → parity/parity.yaml (S00)

## Independent

S00 has `depends_on: []` and changes no table, action, event or module (plan frontmatter: `adds_tables`, `adds_actions`, `adds_events` and `adds_modules` are all empty). The measurement is read-only against four running systems; the only write is the new `parity/` tree. No other slice writes it; every slice reads it.

## Negotiable

The outcome is fixed — one signed inventory and zero-usage surface dropped, not ported. The method was settled at delivery: five evidence classes, precedence A > B > C > D > E, two 24 h Loki samples with a positive control per zero, and five open questions each carrying a stated default.

## Valuable

S00 removes the named gap: without a measured inventory a rework ports surface on guesswork, and features can be built before the inventory that should have gated them. It maps to SPEC §11 R5 / D2 — zero-usage surface is dropped, not ported — and gives every slice its `parity_ids` and S14 its 100 % `used` gate. The seven tables built before S00 and then dropped by it are the measured cost of the gap.

## Estimable

The plan names 15 steps of at most one day each, every source query and every pin: fr@4a579e91d355, rm@191086942ce5, kanban@aafb771cea4c, n8n 348 workflows / 332 active. The starting counts are measured (785 served fr operations, 314 RM decorators, 67 Planka openapi paths) and the acceptance is executable.

## Small

One slice, one artifact set — `parity/parity.yaml`, `schema.json`, four surface manifests, the evidence files and `SUMMARY.md` — with no code tables, actions, events or modules. The measurement is read-only; the only follow-on change is the recorded drop migration.

## Testable

Slice §7 is an executable gate over the artifact (G1–G7 plus the schema); every `used` row carries an acceptance string; the signed sha256 is enforced by `scripts/check-parity.py`; the project-level check is the S00 acceptance manifest.

## Dependencies

- blocked-by: none — `depends_on: []`.
- blocks: every slice that consumes `parity_ids`; S14's 100 % `used` gate.
- related: SPEC §4, §8 S0, §9, §11 R5; the four source systems (fr, RM, Planka, n8n).
- external reads: master Postgres for row counts, Loki for traffic, the n8n database for workflows and executions — read-only, never through PgBouncer.

## Notes

Reconstructed for standard v4 on 2026-11-28 from the plan and the signed record; the project's closed state is the record's.
