---
document_id: "01a2758e-014e-751e-9dbb-1f6be3bebac9"
version: 1
title: "Architecture design — S00 usage inventory (retrospective, 2026-11-26)"
project: "S00"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:40:35.224382+00:00"
---

# Architecture design — S00 usage inventory (retrospective, 2026-11-26)

## Context and boundary

S00 sits at the boundary between the legacy estate and the rebuild. Inside: every fr served
operation plus handlers absent from the served spec, all RM routes, all Planka OpenAPI paths, the
distinct `(package, resource, operation)` tuples of active n8n workflows, four named flows, and the
row counts that evidence them. Outside: coding-*, artifacts, worker_management, inference-router,
licenses and billing_service (D12/D14); n8n flows as features (S13 re-authors them);
procedure_management's 54 endpoints (one SUMMARY line, D10); UI screens (S12); performance; data
migration (D7).

## Aggregates, tables and actions

The slice adds no table, action or event to the product. Its design is a record shape:

- `parity/parity.yaml` — one row per surface, nine required keys and no others: `id`, `app`, `area`,
  `surface`, `source`, `evidence`, `evidence_class`, `acceptance`, `status`.
- `parity/schema.json` — the JSON Schema that fixes those keys.
- `parity/surfaces/{fr,rm,planka,n8n}.txt` and `parity/inventory.tsv` — the normalised surface lists.
- `parity/evidence/*` — two Loki samples 24 h apart, the execution census, the row counts and
  `matched.tsv`.
- `parity/SUMMARY.md` — counts per area × status, the gate output and the sign block.

## Decisions

- **D2/R5** — zero-usage surface is dropped, not ported; the drop is a recorded decision, not a
  silent omission.
- **Evidence classes A > B > C > D > E** — the highest class wins and is stored per row; A alone
  makes `used`, B needs repetition, C/D/E never do.
- **One list for the programme** — later slices cite `parity_ids`; no private feature lists.
- **D7** — no data migration; the inventory records, it does not move rows.

## Acceptance

The executable gate G1–G7 plus the schema check: unique ids; id shape `P-[0-9]{4}`; every `used` row
carries a `test:`, `e2e:` or `probe:` acceptance; every surface appears exactly once; the manifests
reconcile to the row count; two B-class samples exist when any B `used` remains; every `dropped` row
starts with `decision:` or `replacement:`; `check-jsonschema` passes. The signed hash of
`parity/parity.yaml` is recorded in `SUMMARY.md` and the reviewer signs that every `used` id will be
built and every `dropped` id will not.

## Architecture artefacts

The seven mandatory Phase A–D artefacts (stakeholder map, driver/goal/objective, requirements
catalog, solution concept, business capability map, data entity catalog, technology standards) carry
the analysis this design rests on, each an approved row with a published body, and this document is
their index at design level.
