---
document_id: "01a2757c-1e97-718b-a459-b6066c4edb79"
version: 1
title: "Evidence — DESIGN-PUBLISH Publish the SPEC_V2 studio design pack, live"
project: "DESIGN-PUBLISH"
unit: "DESIGN-PUBLISH"
category: "evidence"
published_at: "2026-12-14T17:02:25.306377+00:00"
---

# Evidence — DESIGN-PUBLISH (retrospective, 2026-11-26)

## Claim

The claim is that DESIGN-PUBLISH published the SPEC_V2 studio design pack live and re-closed through the reconstituted lifecycle. The record carries ten project documents, a board-approved delivery contract, an approved scope baseline, a compliant Phase-G review and a closure gate decided by an approver other than its requester. The claim is retrospective and dated 2026-11-26; the live window remains 102 outputs against 165 in the pack.

## Evidence

The ten documents are the Project Brief 01a1ff3e-b21f-7453-aec6-03779a26bda0, Evidence 01a1e686-6efd-7683-9d5a-27e5b05081de, Closure review 01a1ff3e-7ef1-717a-8854-c5883a8b68f5, and the seven A–D artefact documents dated 2026-11-22. The governance record carries the scope baseline 01a1ff3e-51c4-75b1-9db1-a2f729dd10b8, the contract 01a1ff3c-7aad-7dda-820e-1c7d85fe70a8 with board decision 01a1ff3c-8f0f-7326-b8a7-2de4d2eb6597, the review 01a1ff3f-2d51-7091-bacb-e7a5cb7b016c and the closure gate 01a1ff3f-cc40-7000-bce5-85f41c4c0b13.

## Verification

scripts/verify-project.py --project DESIGN-PUBLISH --snapshot <fresh> is green with 11 checks and 0 failures at d7293f96, and the strict audit on the same snapshot carries no P0/P1 entry. The 37 acts are in transcript.jsonl and each write was read back by programme-record.py. The 2026-11-25 acceptance record generated at 37f99108 is red on 12 mandatory packages and on the closed-on-red check; that red is the artefact-standard finding this pack remediates, not a contradiction of the verification above.

## Links

docs/evidence/rework/DESIGN-PUBLISH.md is the rework note with the residuals; docs/evidence/rework/DESIGN-PUBLISH.json is the 2026-11-25 acceptance record; docs/evidence/rework/DESIGN-PUBLISH/acts.md records the delegation and the 37 acts; acceptance/programme/DESIGN-PUBLISH.toml is the manifest; docs/evidence/rework/tranche-0/rework-content-DESIGN-PUBLISH.json is this content pack.

## Gap

Two gaps are recorded and neither is closed by this pack: the live public window is 102 outputs against 165 in the committed pack, and the project-brief URL returns 404 live until U7's republish from live rows runs. Separately, the 2026-11-25 acceptance record is red on the mandatory artefact standard; the pack authors the missing content, but the packages clear only when scripts/rework-batch.py --tranche 0 applies it and the acceptance record is regenerated.
