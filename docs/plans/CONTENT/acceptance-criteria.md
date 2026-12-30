---
document: CONTENT/acceptance-criteria
version: 1
status: draft
project: CONTENT
category: acceptance-criteria
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
artifact_kind: acceptance-criteria
phase: a
plateau: psa
---

# CONTENT — Content production — Acceptance criteria

The behavioural acceptance bound by `acceptance/programme/CONTENT.toml`. Each scenario has one unique
`@verify` id and runs `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh <id>`.

```gherkin
Feature: a tenant brief becomes a reviewed, evidence-backed, channel-neutral content package that passes deterministic checks and browser QA and is delivered through one governed path to its channel adapter

  @verify=CONTENT.1
  Scenario: a content spec is valid at /2 and legacy /1 stays accepted
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.1` runs
    Then it exits 0 and prints `ok: CONTENT.1`

  @verify=CONTENT.2
  Scenario: claims trace to pinned evidence and corrections supersede
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.2` runs
    Then it exits 0 and prints `ok: CONTENT.2`

  @verify=CONTENT.3
  Scenario: benchmarks and leaderboards carry caveats and never an official rank
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.3` runs
    Then it exits 0 and prints `ok: CONTENT.3`

  @verify=CONTENT.4
  Scenario: figures carry source-to-render provenance and freshness
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.4` runs
    Then it exits 0 and prints `ok: CONTENT.4`

  @verify=CONTENT.5
  Scenario: deterministic checks gate copy, evidence, SEO/a11y and links
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.5` runs
    Then it exits 0 and prints `ok: CONTENT.5`

  @verify=CONTENT.6
  Scenario: browser QA produces a report that gates delivery
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.6` runs
    Then it exits 0 and prints `ok: CONTENT.6`

  @verify=CONTENT.7
  Scenario: build/verify runs in a sandbox and delivery opens exactly one PR and never merges
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.7` runs
    Then it exits 0 and prints `ok: CONTENT.7`

  @verify=CONTENT.8
  Scenario: the website adapter emits the renderer contract and keeps the W1 seam
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.8` runs
    Then it exits 0 and prints `ok: CONTENT.8`

  @verify=CONTENT.9
  Scenario: a newsletter issue sends only behind a distinct approval and suppression
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.9` runs
    Then it exits 0 and prints `ok: CONTENT.9`

  @verify=CONTENT.10
  Scenario: a video-input pack hands off to the video studio without rendering
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.10` runs
    Then it exits 0 and prints `ok: CONTENT.10`

  @verify=CONTENT.11
  Scenario: the blog programme is reused unchanged and other multimedia shares the asset plan
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.11` runs
    Then it exits 0 and prints `ok: CONTENT.11`

  @verify=CONTENT.12
  Scenario: the CONTENT row is registered without duplicating a row or unit
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.12` runs
    Then it exits 0 and prints `ok: CONTENT.12`

  @verify=CONTENT.13
  Scenario: a deterministic vertical slice proves the pipeline end to end
    Given the repository at HEAD
    When `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.13` runs
    Then it exits 0 and prints `ok: CONTENT.13`
```

## Checks (29, from the manifest; 27 are gate checks)

`CONTENT-project`, `CONTENT-plan`, `CONTENT.1`–`CONTENT.13` (CONTENT.1–11 and CONTENT.13 require the CI
evidence pin; CONTENT.4–11 and CONTENT.13 also run the offline harnesses; CONTENT.12 runs
`check-content-plan.py --continuity`), `PIN.1` and `PIN.2` (not gate checks), `CONTENT-baseline` (P0, approved baseline
required), `CONTENT-contract`, `CONTENT-review`, `CONTENT-waivers`, `CONTENT-pi-cadence`, `CONTENT-wsjf`,
`CONTENT-demo-credits`, `CONTENT-product`, `CONTENT-artefact-standard` (P1), `CONTENT-rework`,
`CONTENT-scope-coverage` (P0), `CONTENT-benefit-measurement` (P1).

## Scope map

No scope item is mapped: `acceptance/programme/CONTENT.toml` has no `[[scope]]` row, because no
scenario tests the whole subject of a scope item. `CONTENT-scope-coverage` was
red on 2026-12-30 at `7a5d97c6b1`. The open gaps:

- CON-01 (video/render deferred): CONTENT.10 proves only that one video-input pack creates no render
  output and that no other `content.*` action has "video" in its name. The media scope, the
  owner-decision rule and rendering elsewhere (`studio.render_start`) are not tested.
- RQ-08 (every model call ledgered and budgeted): no scenario reads a ledger row or a budget refusal
  for a model call.
- Deliverable `724327ce-b3e2-56ed-83fc-be2c8f937d8f`: all thirteen scenarios pass in tests when no
  content package is delivered to its channel.
- The 18 declared outputs: no scenario reads their content.

The manifest's `OPEN GAP` list names every item, the live WBS nodes included, and BCMC.1 refuses a
scope row for any of them. The A3 plan's `scenario_inventory` and the project's `scenario_ids` name
exactly these thirteen ids.
