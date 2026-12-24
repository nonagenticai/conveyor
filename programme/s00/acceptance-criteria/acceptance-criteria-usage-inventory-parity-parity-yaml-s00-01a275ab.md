---
document_id: "01a275ab-755b-7191-ba32-6cd161115221"
version: 1
title: "Acceptance criteria — Usage inventory → parity/parity.yaml (S00)"
project: "S00"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:51:57.449982+00:00"
---

# Acceptance criteria — Usage inventory → parity/parity.yaml (S00)

## Scenarios

- The inventory holds one row per surface — 1,300 in all: fr 798, rm 314, planka 96, n8n 92.
- Every id is unique, matches `P-NNNN` and is never reused; a dropped row keeps its id.
- Every `used` row carries `test:<crate>::<name>`, `e2e:<spec>::<name>` or `probe:<METHOD> <path>`.
- Every `dropped` row names its reason: `evidence` starts `decision:` or `replacement:`.
- Every B-class `used` row has at least 5 hits in each of the two 24 h Loki samples — the operative G6 assertion (G6 as written only counted files).
- Every surface appears exactly once, and the parity row count equals the union of the four manifests.
- The schema is closed (`additionalProperties: false`, 9 required keys) and every row validates.
- `parity/SUMMARY.md` carries the signed block, the sha256 and the counts per area × status.
- The recorded status mix is 218 `used`, 295 `rare`, 543 `unused`, 244 `dropped`; evidence classes A 173, B 66, D 1061.
- The zero-usage decision was executed, not only written: migration 0011 removed 7 built tables and 24 actions (registry 177 → 153).
- The project closed through the one gate: charter approved, baseline approved, board-approved delivery contract with a distinct approver, compliant Phase-G review citing the standing delegation, closure gate decided by a distinct approver, 0 waivers.

## Verify commands

- `yq 'length' parity/parity.yaml` — 1300 (G5).
- `yq -r '.[].id' parity/parity.yaml | sort | uniq -d` — empty (G1).
- Each of the 1,300 ids matches `P-NNNN` — 0 bad (G2).
- `yq -r '.[] | select(.status == "used") | select(.acceptance | test("^(test|e2e|probe):") | not) | .id' parity/parity.yaml` — empty (G3).
- `diff <(cat parity/surfaces/*.txt | sort -u) <(yq -r '.[] | [.app, .surface] | @tsv' parity/parity.yaml | sort)` — empty (G4).
- `yq -r '.[] | select(.status == "dropped") | .evidence' parity/parity.yaml | grep -Ev '^(decision:|replacement:)'` — empty (G7).
- `check-jsonschema --schemafile parity/schema.json parity/parity.yaml` — ok.
- `shasum -a 256 parity/parity.yaml` and `python3 scripts/check-parity.py` — the signed hash.
- `yq -r '.[] | [.area, .status] | @tsv' parity/parity.yaml | sort | uniq -c` — the SUMMARY count table.

## Results

Met and signed. `parity/parity.yaml` holds 1,300 surfaces: 218 `used`, 295 `rare`, 543 `unused`, 244 `dropped` (classes A 173, B 66, D 1061). G1–G5 and G7 passed, the schema validated, and G6 was replaced by its real assertion — all 24 B-class `used` rows have at least 5 hits in each sample. The SUMMARY is signed off as georgedekker on 2026-11-08 (recorded by the agent on owner instruction), sha256 `2d7b93c56a07703ffb4293d9425f447339e151a09a036771d2d708ae7786e4e8`; the public file was sanitised on 2026-11-12 (ef8302b, 2c51115) with ids, counts and statuses unchanged. Migration 0011 executed the drop list. The project re-closed green on 2026-11-26 at snapshot 7f0df874.

## Status

met — the inventory is signed, schema-checked and enforced by `scripts/check-parity.py`; S14 gates on 100 % of `used`.

The status is met: `parity/parity.yaml` holds the signed 1,300-row inventory (sha256 `2d7b93c56a07703ffb4293d9425f447339e151a09a036771d2d708ae7786e4e8`), the schema check passed and `scripts/check-parity.py` enforces it, and S14 gates on 100 % of the `used` rows. The project re-closed green on 2026-11-26 at snapshot 7f0df874.

## Links

- Plan §7 (gate), §9 (classification), §11 (closed decisions).
- Artifact: `parity/SUMMARY.md`, `parity/schema.json`, `parity/parity.yaml`.
- Record: `docs/evidence/rework/S00.json`.
