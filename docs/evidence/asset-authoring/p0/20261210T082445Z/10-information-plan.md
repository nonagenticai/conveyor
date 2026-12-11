# Information plan — programme definition

The dates, templates and responsibilities that make the information strategy operational. Recorded retrospectively from the 2026-12-09 approved plan texts.

## Schedule

The design pack publishes on every merge from the deployed record through the strict `publish-data.sh` gate; the daily acceptance run re-reads the record and compares its §5 figures with the newest committed evidence (06:20Z, with an hourly catch-up behind it). Configuration and release management follow the repository's lane protocol — one branch, one pull request, the merge queue — with each baseline recorded as a `project_baseline` row. Information change control is the change register item carrying a `baseline_ref` and an impact block. Naming follows the output standard's categories; confidentiality is the public-repository rule, and no credential, private reference or host detail reaches a published page.

## Reviews and templates

The governance templates are the unit issue contract and the pull-request template; the records a review consumes are the published pack, the register items and the GitHub facts.

## Responsibilities

The PMO lead owns the record's flow and the assurance calendar; each role skill owns its artefact's extraction; the owner owns credentials and approvals.

## Monitoring

The acceptance workflow alarms on drift; a breach is an issue row with an owner and a review date, never a silent edit.

## Links

The strategy this plan implements: **Programme Strategies — conveyor buildout (retrospective, 2026-11-22)** (`01a21a15-98f9-708c-8b5c-cb8a937f5956`), Information strategy.
