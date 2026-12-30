---
document: ARCH-MODEL/acceptance-criteria
version: 1
status: draft
project: ARCH-MODEL
category: acceptance-criteria
phase: A
plateau: PSA
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Acceptance criteria

Gherkin for the six behavioural scenarios declared in `acceptance/programme/ARCH-MODEL.toml`.
Each scenario carries a unique `@verify=<id>` tag bound by
`scripts/ci/tests/arch_projects_acceptance_proof.sh` to its command. The `Given`/`When`/`Then`
wording is drawn from the manifest descriptions and the canonical harness `@verify` statements;
no criterion is invented beyond them.

## Feature: Motivation & Strategy model core and trace (ARCH-MODEL)

### Scope map (manifest)

| Kind | Id | Scenarios |
|---|---|---|
| requirement | RQ-04 | ARCHMODEL.1, ARCHMODEL.2, ARCHMODEL.6 |
| requirement | RQ-12 | ARCHMODEL.3, ARCHMODEL.4, ARCHMODEL.5 |
| output | the 18 declared outputs and deliverable `79198578-f2af-5831-a039-df8ef37feeb4` | ARCHMODEL.1–6 |

### ARCHMODEL.1 — the model core validates structurally

```gherkin
@verify=ARCHMODEL.1
Scenario: the programme Motivation/Strategy model core validates structurally
  Given the authored programme Motivation/Strategy model document
  And the PF-1 v5 principles catalogue snapshot
  When the canonical harness arch_programme_model_core.sh CU9.1 runs against committed files
  Then the 7 Motivation / 4 Strategy kinds are legal under conveyor-archimate-3.2-v1
  And COA-01..COA-07 are course_of_action, VS-01..VS-03 and ST-01..ST-14 are value_stream elements
  And the 21 active capability elements (c-01..c-10, c-12..c-22; c-11 absent) are grounded
  And the Motivation spine and AP-01..AP-33 (PF-1 v5) are present
```

### ARCHMODEL.2 — the mirror binds the model revision by content hash

```gherkin
@verify=ARCHMODEL.2
Scenario: the published mirror binds the model revision by content hash
  Given the committed mirror docs/architecture/programme/manifest.json (programme-model-mirror/v1)
  And the source model is at most 512 KiB
  When the canonical harness arch_programme_model_bindings.sh CU6.1 runs
  Then the mirror checker accepts a manifest whose content_hash equals the published revision hash
  And the live authoring actions exist in crates/actions/src/model/
```

### ARCHMODEL.3 — strategy sets and campaigns join by tenant-composite keys

```gherkin
@verify=ARCHMODEL.3
Scenario: strategy sets and campaigns join the programme and project by tenant-composite keys
  Given the expand-only join-anchors migration 0281_strategy_architecture_join.sql
  When the canonical harness arch_strategy_join.sh CU4.1 runs
  Then the tenant-composite unique keys, nullable model/strategy_set/campaign anchors,
       composite model_project_fk, at-most-one CHECKs and partial indexes are present
  And the migration adds no table and the migrate.rs ledger names (281, "strategy architecture join")
  And check-migration-ledger.py --check exits 0
```

### ARCHMODEL.4 — benefits.trace reads the motivation-to-benefit path

```gherkin
@verify=ARCHMODEL.4
Scenario: benefits.trace reads the motivation-to-benefit path as a tenant read
  Given the benefits.trace read action (kind internal, scope portfolio:read, effect read,
        idempotent, tenancy tenant) in the benefit_trace module
  When the canonical harness arch_benefits_trace.sh CU5.1 runs
  Then benefits.trace is registered in the registry mirrors and check-registry-invariants.py --check exits 0
  And its input is benefit_profile_id
  And a linked outcome walks the model graph and the campaign trace links
```

### ARCHMODEL.5 — the strategy-architect allowlist

```gherkin
@verify=ARCHMODEL.5
Scenario: the strategy-architect allowlist holds only machine-grantable actions and not strategy.claim.approve
  Given .claude/skills/strategy-architect/SKILL.md lists machine-grantable actions from
        models.*, model_elements.create, model_relationships.create, architecture.artifacts_*,
        strategy.*, campaign.create, trace_links.*, benefits.trace, capabilities.* and value_streams.*
  When the canonical harness arch_strategy_architect.sh CU7.1 runs
  Then every listed action is in the action registry
  And no approve/decide action is listed
```

### ARCHMODEL.6 — a model element traces to the operational record

```gherkin
@verify=ARCHMODEL.6
Scenario: a model element traces to the operational record it governs
  Given trace_link END_TYPES admits the model_element and operational ends (10->18)
  And the trace_link.meta column (migration 0233, nullable jsonb default '{}')
  When the canonical harness arch_trace_ends.sh CU2.1 runs
  Then an outcome model_element traces to a benefit_profile (realises)
  And models.traceability counts one outgoing edge for the element
```

## Manifest gate checks (12, from acceptance/programme/ARCH-MODEL.toml)

project, project_baseline (require_approved), contract, review, waivers, pi_cadence, wsjf,
demo_credits, product_findings, artefact_standard (P1), rework_resolution, scope_coverage.

## Links

- Manifest: `acceptance/programme/ARCH-MODEL.toml`
- Proof harness: `scripts/ci/tests/arch_projects_acceptance_proof.sh`
- Receipt: `docs/evidence/rework/ARCH-MODEL/scenario-runs.json`
- Stories: `docs/plans/ARCH-MODEL/user-stories.md`
