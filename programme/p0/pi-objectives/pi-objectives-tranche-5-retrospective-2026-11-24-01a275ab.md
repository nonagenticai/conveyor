---
document_id: "01a275ab-2ace-71c9-98a9-f78e9b61ac4e"
version: 1
title: "PI objectives — tranche 5 (retrospective, 2026-11-24)"
project: "P0"
unit: "tranche-5"
category: "pi-objectives"
published_at: "2026-12-14T17:51:38.356947+00:00"
---

# PI objectives — tranche 5

## Objectives

The tranche-5 PI carries five objectives. O1 closes T7's record and manifest; O2 proves the operations gate executes; O3 proves the four write verbs are callable and read back; O4 is the deploy-bound live proof; O5 assesses the tranche's other projects against their manifests.

- O1 — T7's record is complete and its manifest green, closed by a distinct approver.
- O2 — The operations gate executes: triage with no write, approved mitigation read-back, resolve
  with a postmortem, and a destructive call without approval refused.
- O3 — restart, scale, rollback and flag-flip are callable and read back; an undeclared verb is
  refused; a dry run makes no write.
- O4 — The cluster live proof runs once the deployed operator CLI exists; deploy-bound.
- O5 — Tranche 5's other projects are assessed against their manifests; the tranche review
  decides on the evidence.

## Business value

O1 10, O2 9, O3 8, O4 7, O5 6 (committed: O1–O3). The values recorded for the five objectives rank O1 highest at 10 and descend through O2 at 9, O3 at 8, O4 at 7 and O5 at 6, and the committed set for this PI is O1–O3.

## Measurement

O1 by `acceptance/programme/T7.toml`; O2 and O3 by the executed suite (`/tmp/u5a-r9/evidence/T7-acceptance.md`); O4 by the live proof when its prerequisites exist; O5 by the tranche review. Each objective is therefore measured by the named instrument or record: T7's manifest for O1, the executed suite transcript for O2 and O3, the live proof for O4 when its prerequisites exist, and the tranche review for O5.

## Evidence

The PI plan's ids and paths (`01a1d039-0d34-7f89-a0be-f3de3c9f540e`, `01a1e9e0-fe45-77e0-993a-d571fecc5ec1`, the journal) and the acceptance transcript. Those records — the PI plan, the project and tranche ids, the journal and the acceptance transcript — are the evidence this PI objectives record names.
