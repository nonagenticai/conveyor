---
document_id: "01a26640-8d25-75ca-aaaf-d070ee2641cc"
version: 1
title: "Evidence — S00 Usage inventory → parity/parity.yaml"
project: "S00"
unit: "S00"
category: "evidence"
published_at: "2026-12-11T18:12:16.052887+00:00"
---

# Evidence — S00 usage inventory (retrospective, 2026-11-26)

## Claim

S00 measured which fr, RM, Planka and n8n operations are actually used and published one signed contract for the rebuild: parity/parity.yaml holds 1,300 surfaces classified as 218 used, 295 rare, 543 unused and 244 dropped, sampled on 2026-11-07 and 2026-11-08. Every used row carries an acceptance string, every dropped row carries a named reason, the gate G1 to G7 and the schema check passed at sign-off, and every later slice consumes parity_ids from this one list with S14 gating on 100 % of used.

## Evidence

The contract is parity/parity.yaml with parity/schema.json, which fixes nine required keys and admits no others. The surface sets are the four manifests under parity/surfaces/: fr from served-spec.lock.json at fr@4a579e91d355, 785 operations over 616 paths; RM from src/routers at rm@191086942ce5, 314 decorators; Planka from docs/openapi.json at kanban@aafb771cea4c, 67 paths; and n8n from the active workflow tuples plus conveyor.start, wip.pull, ask_fr and err.card. The evidence under parity/evidence/ holds the two Loki samples, the execution census, the row counts, matched.tsv and the preflight. parity/SUMMARY.md carries the counts per area and status, the gate output and the sign block.

## Verification

The gate in the plan's §7 was run under bash with set -euo pipefail: G1 found no duplicate id, G2 every id matched ^P-[0-9]4$, G3 every used row carried a test:, e2e: or probe: string, G4 the manifest union and the contract agreed with no diff, G5 the count reconciled at 1,300, G6 two samples supported the B-class used rows, G7 no dropped row lacked a reason, and check-jsonschema validated the contract against its schema. The rework note records scripts/verify-project.py --project S00 --snapshot <fresh> green with 11 checks and 0 failures at d7293f96 and no P0/P1 entry on the strict audit. This content pack is checked offline by scripts/rework-content-check.py --project S00 before the factory reads it.

## Links

The plan is docs/plans/slices/S00-usage-inventory.md, against SPEC §4, §8 S0, §9 and §11 R5. The governance record is the Statement of Architecture Work 01a1ff37-e240-779b-aab5-74a3fa86ecad, the delivery contract 01a1ff39-4ee0-7ecc-93cc-eeaf21fb9738 approved by 01a1ff39-637a-7a73-b91f-f95a02e804da, the scope baseline 01a1ff39-8d6e-7270-b2ba-9d235eb28b83, the Phase-G review 01a1ff3a-6a97-7c12-841c-1c4f803cffb6 and the rework note docs/evidence/rework/S00.md. The published outputs are the evidence 01a1e686-9769-7793-93fb-d9fcee2f578d, the project brief 01a1ff39-ec59-70c2-91a0-45f2e9de1086 and the closure review 01a1ff39-b527-7056-a57f-300ed217f58d.

## Gap

Two limits are recorded and neither is closed by this pack. The samples are dated 2026-11-07 and 2026-11-08 and the live sources have moved on; a re-measurement is not recoverable and is not claimed, so the counts describe those two windows and nothing later. Within those windows the measurement is bounded by its instruments: Loki covers ingress traffic for 24 hours per sample, the execution census covers three days and 470 rows, and Planka holds four boards and five test cards, so its surfaces are classified from call sites rather than from stored rows.
