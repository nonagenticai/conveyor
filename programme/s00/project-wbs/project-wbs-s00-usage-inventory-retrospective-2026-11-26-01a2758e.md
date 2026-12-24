---
document_id: "01a2758e-000e-7005-a06d-682efe73ac6f"
version: 1
title: "Project WBS — S00 usage inventory (retrospective, 2026-11-26)"
project: "S00"
unit: ""
category: "project-wbs"
published_at: "2026-12-14T17:40:35.529874+00:00"
---

# Project WBS — S00 usage inventory (retrospective, 2026-11-26)

## Work packages

The deliverable is **the usage inventory and its evidence record** (business value 5, time
criticality 5, risk reduction 3, job size 12). Its packages follow the plan's steps 0–14:

1. Preflight and output directories; disk and tool check; any miss stops the run.
2. fr manifest — `served-spec.lock.json` plus handlers absent from the lock.
3. RM manifest — 314 decorators paired with paths and the mount prefix.
4. Planka manifest — 67 OpenAPI paths.
5. n8n operations — distinct `(package, resource, operation)` in active workflows, the 348/332
   census and the four named flows.
6. Keycloak clients — the `client` table, clients only, never tokens.
7. Normalise — UUID/number segments to `:id`, strip queries, dedupe, sort, assign `P-0001…`.
8. Loki sample 1 — 24 h per host with a positive control.
9. Loki sample 2 — ≥24 h later, same command, new file.
10. Execution census — `execution_entity` joined to workflow names.
11. Row counts — all 88 fr base tables, the six conveyor tables, RM's catalogue, Planka's census.
12. Cross-match — n8n call sites to fr/RM/Planka endpoints, `matched.tsv`.
13. Classify and write — `parity/schema.json` and `parity/parity.yaml`.
14. Acceptance and conflicts — an acceptance string per `used` row; re-sample B-only rows.
15. Gate, SUMMARY and sign — G1–G7, the schema check, the signed hash.

## Acceptance

Every package's evidence is a file under `parity/evidence/` or a line in `parity/SUMMARY.md`; the
deliverable is accepted when the gate G1–G7 and the schema check pass, `SUMMARY.md` carries
`signed_off: <reviewer> <date> <sha256 parity.yaml>`, and the reviewer has signed that every `used`
id will be built and every `dropped` id will not. S14 later re-accepts the same list at 100 % of
`used`.

## Status

Delivered and signed on 2026-11-07/08: 1,300 surfaces — 218 used, 295 rare, 543 unused, 244 dropped.
The WBS deliverable is credited to the tranche-0 demo cadence; the project closed on its signed
inventory and was reopened only for this retrospective record.
