---
document_id: "01a2757e-30aa-76da-ba9e-f21d795cc242"
version: 1
title: "PI objectives — tranche 2 (retrospective, 2026-11-21)"
project: "P0"
unit: "tranche-2"
category: "pi-objectives"
published_at: "2026-12-14T17:04:36.716163+00:00"
---

# PI objectives — tranche 2 (retrospective, 2026-11-21)

## Objectives

- **O1 — S03 carries the programme's own evidence and closes on it.** After this increment, S03's
  charter, Statement of Architecture Work, seven Phase A–D artefacts, delivery contract, Phase-G
  review, two expected outputs and closure review exist as published rows, and
  `acceptance/programme/S03.toml` is green at the closing snapshot.
- **O2 — T2's record exists and its blocking gate is named.** The same record is produced for T2,
  and its Phase-G review records that `v1-t2-1` blocks closure: a generated draft can be attached
  to a card by `documents.compose`, so §7.4's "only through a gated action" is not enforceable.
- **O3 — tranche 2 is reviewed on evidence, not on summary.** The review cites each project's
  manifest result at the closing snapshot and ends in one typed outcome.

## Business value

| Objective | Planned business value | Basis |
|---|---|---|
| O1 | 8 | S03 is the schema and invariant layer every later slice builds on; an unproven claim here is inherited by all of them |
| O2 | 8 | the decision ladder is V2's "laya first, LLM last" promise; an ungated attach path voids it |
| O3 | 5 | the tranche gate is what makes the rest of the programme's reviews credible |
| **Total** | **21** | |

Achieved value is assessed at the tranche review against the same measures, and is not claimed
here. An objective whose proof did not land is scored zero, not partially.

## Measurement

- **O1** — `python3 scripts/verify-project.py --project S03` against the closing snapshot: every
  check green, exit 0, with the evidence file at `docs/evidence/rework/S03.json`.
- **O2** — the same verifier for T2 reports the record checks green and `T2-product` red on
  `v1-t2-1`; that red is the objective's evidence, not a failure of the increment.
- **O3** — the tranche review row names the decision and carries the two manifest results in its
  evidence.

## Evidence

- `docs/evidence/rework/tranche-2/findings.json` — the audit, quote-verified at `7fa223b6`.
- `docs/evidence/rework/tranche-2/acts.md` — every live write of this increment with its row id.
- `acceptance/programme/S03.toml`, `acceptance/programme/T2.toml` — the two gates.
