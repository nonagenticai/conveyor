---
document_id: "01a26631-4b2e-7248-8d59-ff374d940fd6"
version: 1
title: "Choice analysis — the programme's choices, the gate metrics and the shortcut register (issue #1485)"
project: "P0"
unit: "P0"
category: "evidence"
published_at: "2026-12-11T18:10:58.345730+00:00"
---

# Choice analysis — the programme's choices, the gate metrics and the shortcut register

## Claim

Every project's choices are analysable from one dossier, every tranche's decisions are readable in one summary, and every measured shortcut in the record has exactly one owner or a recorded determination.

## Evidence

- Projects: 52 ({'active': 3, 'archived': 1, 'closed': 48}).
- Tranches: 14; tranche reviews: 16.
- Compliance reviews: 124, of which 3 non-conformant; active waivers: 0.
- Published documents the record carries: 1737.
- The shortcut register: `docs/evidence/choice-analysis/shortcut-register.json` — 18 findings, 11 owned by issues #853, #1478, #1547, #1555, #1556.

## Verification

- `python3 -I scripts/build-choice-analysis.py --check --snapshot docs/design/data` — the register builds and every finding has one disposition.
- `python3 -I scripts/audit-programme-conformance.py --snapshot docs/design/data --report` — the audit's gap register the analysis reads.
- `python3 scripts/check-registers.py --snapshot docs/design/data` — the register checker's findings the analysis reads.
- `bash scripts/ci/tests/choice_analysis.sh` — the unit's bound test.

## Links

- The per-project dossiers (category `project-dossier`, 52) and the per-tranche summaries (category `tranche-summary`, 14) are authored by `scripts/publish-choice-documents.py` and published by the post-deploy run.
- The register: `docs/evidence/choice-analysis/shortcut-register.json`.

## Gap

- The three benefit findings (B1 identification, B8 responsibility, B7 post) are owned by #853 and #1478; the register gate flip (#1485 P5) waits on them and is its own issue.
- The 66 choice documents publish after the image that carries their categories deploys.
