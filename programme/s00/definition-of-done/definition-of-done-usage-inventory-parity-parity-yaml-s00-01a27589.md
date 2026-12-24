---
document_id: "01a27589-a931-715e-98de-cfbc672f6cd4"
version: 1
title: "Definition of done — Usage inventory → parity/parity.yaml (S00)"
project: "S00"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:32:55.321297+00:00"
---

# Definition of done — Usage inventory → parity/parity.yaml (S00)

## Acceptance criteria

| Criterion | Verify |
|---|---|
| One row per surface, each exactly once; ids unique and `P-NNNN` | G1, G2, G4, G5 |
| Every `used` row carries `test:`/`e2e:`/`probe:` acceptance | G3 |
| B-class `used` justified by at least 5 hits in each of the two samples | the operative G6 assertion; `parity/evidence/surface-counts-sample1.tsv` and `surface-counts-sample2.tsv` |
| Every `dropped` row starts `decision:` or `replacement:` | G7 |
| The closed schema validates | `check-jsonschema --schemafile parity/schema.json parity/parity.yaml` |
| The file matches the signed hash | `python3 scripts/check-parity.py`; `parity/SUMMARY.md` |
| The drop list was executed, not just written | migration 0011: 7 tables and 24 actions, registry 177 → 153 |
| The project closes through the one gate | `docs/evidence/rework/S00.json` — verdict green |

## Evidence at completion

`parity/parity.yaml` (1,300 surfaces), `parity/schema.json`, `parity/surfaces/{fr,rm,planka,n8n}.txt`, `parity/evidence/` (preflight, day-2 method, two surface-count samples, executions, row counts, Keycloak clients, matches, reclassification), and `parity/SUMMARY.md` signed on 2026-11-08 with sha256 `2d7b93c56a07703ffb4293d9425f447339e151a09a036771d2d708ae7786e4e8`, sanitised on 2026-11-12. The project record is green at snapshot 7f0df874e7c26681ee36923b5c17e76a99254b24: charter approved, baseline approved, delivery contract board-approved by an approver distinct from the requester, Phase-G review compliant and citing the standing delegation, closure gate decided by a distinct approver, 0 waivers, 1 WBS node with the four WSJF inputs, and 1 accepted deliverable with a demo credit.

## Repo gate

The plan §7 gate is the repo gate: G1–G7 as assertions, then `check-jsonschema --schemafile parity/schema.json parity/parity.yaml` and `scripts/check-parity.py`. `check-jsonschema` was absent on 2026-11-07 and was installed with `uv tool install check-jsonschema`. No Rust compile is involved in S00; the repository's preflight and PR CI remain the compile and lint verdict for the campaign branch.

## Merge and closure

S00 carries no issue list — the plan is its build record. The artifact set landed in the tree and the inventory was signed on 2026-11-08; acceptance was recorded on the project row. The project closed through the one gate: closure review published, closure gate decided by an approver distinct from the requester, and the verdict re-checked green on 2026-11-26. The plan §5 sign block — `signed_off`, date and sha256 — is in `parity/SUMMARY.md`.

## Links

- Plan: `docs/plans/slices/S00-usage-inventory.md` §5, §7.
- Artifact: `parity/parity.yaml`, `parity/SUMMARY.md`.
- Record: `docs/evidence/rework/S00.json`; `acceptance/programme/S00.toml`.
