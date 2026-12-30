---
document: BLOG-PROGRAMME/acceptance-criteria
version: 1
status: draft
project: BLOG-PROGRAMME
category: acceptance-criteria
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
artifact_kind: acceptance-criteria
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Acceptance criteria

The acceptance scenarios bound by `acceptance/programme/BLOG-PROGRAMME.toml`. Each scenario has one unique
`@verify` id and runs `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh <id>`.

```gherkin
Feature: the blog production seam publishes a commissioned article end to end

  @verify=BLOG-PROGRAMME.1
  Scenario: the declared gate is discharged by an executable capability check
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.1` runs
    Then it exits 0 and prints `ok: BLOG-PROGRAMME.1`

  @verify=BLOG-PROGRAMME.2
  Scenario: every closure output names its real gate and commit (OPEN: recorded, not claimed)
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.2` runs
    Then it exits 0 and prints `ok: BLOG-PROGRAMME.2`

  @verify=BLOG-PROGRAMME.3
  Scenario: the live status is corrected to the measured state (held open, gaps recorded)
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.3` runs
    Then it exits 0 and prints `ok: BLOG-PROGRAMME.3`

  @verify=svc-32.1
  Scenario: starting a commissioned row writes one brief and replays idempotently
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.1` runs
    Then it exits 0 and prints `ok: svc-32.1`

  @verify=svc-32.2
  Scenario: a draft renders into the article shape and refuses an unregistered citation
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.2` runs
    Then it exits 0 and prints `ok: svc-32.2`

  @verify=svc-32.3
  Scenario: publication opens one branch, one commit and one pull request, never a merge
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.3` runs
    Then it exits 0 and prints `ok: svc-32.3`

  @verify=svc-32.4
  Scenario: retrieval verification refuses an unmerged pull request
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.4` runs
    Then it exits 0 and prints `ok: svc-32.4`
```

## Gate checks (15, from the manifest)

`BLOG-PROGRAMME-project`, `BLOG-PROGRAMME-baseline` (P0, approved baseline required), `BLOG-PROGRAMME-contract`, `BLOG-PROGRAMME-review`,
`BLOG-PROGRAMME-waivers`, `BLOG-PROGRAMME-pi-cadence`, `BLOG-PROGRAMME-wsjf`, `BLOG-PROGRAMME-demo-credits`, `BLOG-PROGRAMME-product`,
`BLOG-PROGRAMME-artefact-standard` (P1), `BLOG-PROGRAMME-rework`, `BLOG-PROGRAMME-scope-coverage` (P0), `BLOG-PROGRAMME-capability-gate` (P0),
`BLOG-PROGRAMME-benefit-measurement` (P1), `BLOG-PROGRAMME-ci-evidence-pin` (P0).

## Scope map

No scope item is mapped: `acceptance/programme/BLOG-PROGRAMME.toml` has no `[[scope]]` row, because no
scenario tests the whole subject of a scope item. `BLOG-PROGRAMME-scope-coverage` was red
on 2026-12-30 at `7a5d97c6b1`. The open gaps:

- CON-01 (video/render deferred): no scenario asserts that nothing is rendered.
- RQ-08 (every model call ledgered and budgeted): no scenario reads a ledger row or a budget refusal
  for a model call.
- RQ-13 (campaign is a regular MSP programme with SAFe projects): tested for M4 only, by no scenario
  of this project.
- Deliverable `a84b6841-10c7-5f67-81c2-cefe3840fe26`: all seven scenarios pass when no article is
  published.
- The 18 declared outputs: no scenario reads their content; BLOG-PROGRAMME.2 only
  records that their provenance gap is open.

The manifest's `OPEN GAP` list names every item, the live WBS nodes included, and BCMC.1 refuses a
scope row for any of them.

## Scenario ids in the A3 plan

`docs/plans/architecture/a3-remediation-plan.json` counts only svc-32.1 to svc-32.4 as behavioural:
its `scenario_inventory` and the project's `scenario_ids` hold these four. It records BLOG-PROGRAMME.1
to .3 under `dispositions` as administrative rows, because they run the audit test
`test_audit_blog_programme.py`. `dispositions.scenario_replacements` names both sets: .1 to
.3 as removed and svc-32.1 to .4 as their replacement. Each of the four work packages names all seven
ids in its `acceptance` text and in its `evidence.scenarios` list, because the proof harness runs all
seven.

For svc-32.1 to .4 the harness checks that the named Rust tests are defined and not ignored; it does
not run them. The check `BLOG-PROGRAMME-ci-evidence-pin` records that they passed in CI.
