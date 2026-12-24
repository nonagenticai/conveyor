---
document_id: "01a275b3-9791-7320-8d46-284ea98825b5"
version: 1
title: "Information plan — programme definition"
project: "P0"
unit: ""
category: "information-plan"
published_at: "2026-12-14T18:01:00.285577+00:00"
---

# Information plan — programme definition

The dates, templates and responsibilities that make the information strategy operational. Recorded retrospectively from the 2026-12-09 approved plan texts. This record is derived from the document `01a25c33-715a-72ea-87f7-f5330bbae5bc` (`derived_from`, kind `document`).

## Schedule

The design pack publishes on every merge from the deployed record through the strict `publish-data.sh` gate; the daily acceptance run re-reads the record and compares its §5 figures with the newest committed evidence (06:20Z, with an hourly catch-up behind it). Configuration and release management follow the repository's lane protocol — one branch, one pull request, the merge queue — with each baseline recorded as a `project_baseline` row. Information change control is the change register item carrying a `baseline_ref` and an impact block. Naming follows the output standard's categories; confidentiality is the public-repository rule, and no credential, private reference or host detail reaches a published page.

## Reviews and templates

The governance templates are the unit issue contract and the pull-request template; the records a review consumes are the published pack, the register items and the GitHub facts. A review therefore reads from the two templates named here — the unit issue contract and the pull-request template — and from the published pack, the register items and the GitHub facts that make up the record under review.

## Responsibilities

The PMO lead owns the record's flow and the assurance calendar; each role skill owns its artefact's extraction; the owner owns credentials and approvals. Responsibility is therefore divided by role: the PMO lead for the record's flow and the assurance calendar, each role skill for its own artefact's extraction, and the owner for credentials and approvals.

## Monitoring

The acceptance workflow alarms on drift; a breach is an issue row with an owner and a review date, never a silent edit. When the acceptance workflow alarms on drift, the breach is recorded as an issue row that names an owner and a review date, so it is tracked rather than changed by a silent edit.

## Links

The strategy this plan implements: **Programme Strategies — conveyor buildout (retrospective, 2026-11-22)** (`01a21a15-98f9-708c-8b5c-cb8a937f5956`), Information strategy.
