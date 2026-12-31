---
document: ARCH-PRELIM/acceptance-criteria
version: 1
status: draft
project: ARCH-PRELIM
category: acceptance-criteria
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
phase: Preliminary
plateau: psa
---

# ARCH-PRELIM — acceptance criteria

The behavioural acceptance of ARCH-PRELIM is the four scenarios of
`acceptance/programme/ARCH-PRELIM.toml` (`evidence_class = "behavioural"`). Each scenario runs
`bash scripts/ci/tests/arch_projects_acceptance_proof.sh <id>`, which runs the committed offline
harness and prints `ok: <id> …`.

## Feature: ARCH-PRELIM behavioural acceptance

```gherkin
Feature: Preliminary foundations, governance and harness

  @verify=ARCHPRELIM.1
  Scenario: Typed ADM artefacts are model-backed
    Given the committed source and tests of the architecture artefact binding
    When arch_model_artefacts.sh CU3.1 runs
    Then an artefact binds a published model view and artifacts_get reports the binding
    And a draft or stale model binding is refused without writing a row

  @verify=ARCHPRELIM.2
  Scenario: The ADM phase gate requires the mandatory approved artefacts
    Given the committed source and tests of the phase gate
    When t9_adm_phase_gate.sh ADMP1.1 runs
    Then phase_progress marks a phase cell evidenced only by the shared gate rule
    And a live delivery contract without an approved implementation_migration_plan is not-evidenced

  @verify=ARCHPRELIM.3
  Scenario: A model-bound stale mandatory artefact is reported not-evidenced
    Given the committed source and tests of phase_progress and stale_bound_artifact_refusal
    When arch_phase_model_stale.sh PGST.1 runs
    Then a stale bound mandatory artefact produces refusal code architecture_artifact_model_stale
    And the evidenced cell requires stale_refusal.is_none()

  @verify=ARCHPRELIM.4
  Scenario: The governance baseline is prepared
    Given the Design Board charter, the PR-ARCH procedure drafts and the waiver review calendar
    When governance_followup.sh GOVP.1 runs
    Then the Design Board charter is prepared and the four governance procedures PR-ARCH-11..14 are drafted
    And the governance_integration GOV phrases remain
```

## Gate checks (`acceptance/programme/ARCH-PRELIM.toml`)

| Check id | Requirement | Severity |
|---|---|---|
| `ARCH-PRELIM-project` | the project's live row is recorded; closed only when measured acceptance is green | P0 |
| `ARCH-PRELIM-baseline` | the scope baseline is approved; the close gate reads the approved row | P0 |
| `ARCH-PRELIM-contract` | a live board-approved delivery contract exists | P0 |
| `ARCH-PRELIM-review` | the Phase-G review cites a published standing delegation | P0 |
| `ARCH-PRELIM-waivers` | no active waiver is expired or owned by its reviewer | P0 |
| `ARCH-PRELIM-pi-cadence` | the project's PI has a cadence row and a backlog-refinement row | P0 |
| `ARCH-PRELIM-wsjf` | every WBS deliverable carries the four typed WSJF inputs | P0 |
| `ARCH-PRELIM-demo-credits` | every accepted deliverable has a demo credit carrying its evidence | P0 |
| `ARCH-PRELIM-product` | no open P0 product finding remains | P0 |
| `ARCH-PRELIM-artefact-standard` | every mandatory standard artefact this project owns is evidenced | P1 |
| `ARCH-PRELIM-rework` | no unresolved P0/P1 rework package remains | P0 |
| `ARCH-PRELIM-scope-coverage` | every baseline requirement and declared output maps to @verify scenarios and every scenario has a passing keyed run at the snapshot SHA | P0 |

## Scope map

Requirement `RQ-02`, deliverable `c3c6071f-3f90-567e-9303-8a8883898d5c`, and the 18 declared
outputs (project-brief … closure-review) all map to scenarios ARCHPRELIM.1–4 in the manifest.

## Verify commands and results

- `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRELIM.N` — N = 1..4: all four
  exit 0 (committed receipt).
- Receipt: `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json` — 4/4 `passed`, `exit: 0`
  (its `recorded_at`, `source_sha` and `snapshot.git_sha` are the receipt's own fields).
- `python3 scripts/verify-project.py --project ARCH-PRELIM --snapshot <snap>/data` — the re-probed
  receipt `docs/evidence/rework/ARCH-PRELIM.json` at snapshot `5271e6eaa0…` records 14 checks:
  9 pass (project, baseline, contract, review, waivers, pi-cadence, wsjf, demo-credits,
  scope-coverage) and 5 fail on the programme-wide standards-audit packages (product,
  artefact-standard 24, rework 9, gate, closed-on-red). The project is closed (2026-12-29,
  version 6, `measured_status: built`).
