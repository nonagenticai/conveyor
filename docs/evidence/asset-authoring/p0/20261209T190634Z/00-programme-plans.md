# Programme Plans — conveyor buildout (retrospective, 2026-12-09)

The plan half of the MSP strategy/plan set, recorded retrospectively: each plan states what the programme schedules, who is responsible, and the evidence that shows it running. The strategies are the sibling "Programme Strategies" document; the typed plan assets compose from these sections.

## Information plan

**Schedule.** The design pack publishes on every merge from the deployed record through the strict `publish-data.sh` gate; the daily acceptance run re-reads the record and compares its §5 figures with the newest committed evidence (06:20Z, with an hourly catch-up behind it). Configuration and release management follow the repository's lane protocol — one branch, one pull request, the merge queue — with each baseline recorded as a `project_baseline` row. Information change control is the change register item carrying a `baseline_ref` and an impact block. Naming follows the output standard's categories; confidentiality is the public-repository rule, and no credential, private reference or host detail reaches a published page.

**Reviews and templates.** The governance templates are the unit issue contract and the pull-request template; the records a review consumes are the published pack, the register items and the GitHub facts.

**Responsibilities.** The PMO lead owns the record's flow and the assurance calendar; each role skill owns its artefact's extraction; the owner owns credentials and approvals.

**Monitoring.** The acceptance workflow alarms on drift; a breach is an issue row with an owner and a review date, never a silent edit.

## Communications plan

**Schedule.** Each published page changes with its pull request and the design-pack publish; the PMO review card (05:30Z, `pmo-review.py`) names the register rows due within seven days; audit outcomes and closure packages are announced at the tranche review.

**Audience and reaction.** The audiences are the owner/SRO, the programme board seats and the operating sessions that consume the record; sensitivities are the public repository and the live record. Objections and feedback are recorded as issue rows or decisions, never as private notes.

**Effort and cost.** The communications run inside the existing CI jobs and sessions; there is no standing cost beyond the runner budget.

**Sources of record.** The design pack under `docs/design/`, the GitHub issues and pull requests, and this programme's register items.

## Quality plan

**Schedule.** The design-pack gate (fixtures and data checks) runs on every pull request and merge; the daily acceptance harness runs the required contexts, the deployed probes and the freshness check; the strict conformance audit runs with the publish; the tranche review is the end-of-stage assurance.

**Assigned activities.** Each role skill owns its reviews — the quality manager the standards fixpoint, the programme architect the Phase-G compliance, the release manager the deployed identity and the live probe; CI carries the mechanical checks.

**Audits and health checks.** The four-group register gate, the evidence ratchet, the conformance audit's self-test, and an independent validator's verdict on each unit.

**Monitoring and cost.** CI runs are the measurement; a red gate is the trigger; the cost is the existing runner budget.

## Resource plan

**Schedule.** The unit queue (issues) is the plan's unit of work; the merge queue serialises merges; tranche reviews re-baseline scope and dates.

**Responsibilities.** The programme office owns the board, the review cadence and the WIP cap; the owner owns credentials and approvals; each session claims one issue and one lane.

**Pooled resources.** The shared cluster (the Postgres primary, the registry, the CI node) is pooled across services and is not assigned to one project; the model hosts are pooled through the router.

**Effort and cost.** Recorded in the billing roll-up and the tranche baselines; the programme does not claim a token-spend KPI.

## Programme plan

The definitive project list and its sequencing are the live programme rows — 56 projects grouped into 17 tranches — with each tranche's entry criterion the previous review's `continue` and its exit the recorded review decision. The gates are the design-pack and merge-queue required contexts plus the tranche review. The first three months are the closed seed tranches and their closed units. This section states the plan's standing shape and defers the per-project detail to the live programme-plan document.
