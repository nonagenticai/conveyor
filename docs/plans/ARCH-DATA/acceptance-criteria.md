---
document: ARCH-DATA/acceptance-criteria
version: 1
status: draft
project: ARCH-DATA
category: acceptance-criteria
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
phase: C
plateau: HLD
---

# ARCH-DATA — Acceptance criteria

Gherkin per canonical scenario, one unique `@verify` id per scenario, from
`acceptance/programme/ARCH-DATA.toml`. Every scenario command is
`bash scripts/ci/tests/arch_projects_acceptance_proof.sh <id>`, which runs the committed offline
harness with its scenario filter.

```gherkin
Feature: ARCH-DATA — capability catalogue, data truth and structural tenancy

  @verify=ARCHDATA.1
  Scenario: The full-scope data architecture review names the measured landscape
    Given the committed full-scope data architecture review
    When the data architecture review harness runs DATA-REV.1
    Then the review names the record DB, external stores, strata, MinIO, served record and execution surfaces
    And the measured counts and the commands that produced them are present
    And the baseline main@cb09be41de is recorded

  @verify=ARCHDATA.2
  Scenario: Every governed catalogued table carries owner, classification and retention
    Given the data governance read model and the data-entities catalogue
    When the governance harness runs DATA-GOV.1
    Then the coverage total equals the catalogued table count
    And every catalogued table is owned, classified and retained
    And a fixture with ungoverned tables names each table and missing field
    And migration 0210 creates the governance tables with FORCE RLS and approval_state

  @verify=ARCHDATA.3
  Scenario: The capability catalogue maps every legacy capability domain to its corrected new domain
    Given migration 0288_capability_domain_vocabulary.sql and the store mapping test
    When the capability catalogue harness runs CU1.2
    Then each legacy domain maps to its corrected new domain in the seven defaults
    And the store test covers every mapping

  @verify=ARCHDATA.4
  Scenario: An approved request provisions the tenant, the first user and the one-time licence token once
    Given the provisioning seams in crates/api/src/provisioning.rs and the tenant rollup test
    When the tenant rollup harness runs RUP-TENANT.4
    Then provision_tenant and seal_licence_token are bound to the RUP-TENANT.4 test
    And the test is not ignored

  @verify=ARCHDATA.5
  Scenario: A new tenant table carries RLS ENABLE+FORCE and a tenant_isolation policy
    Given migration 0250_improvement_baseline.sql
    When the C1 baseline model harness runs C1BL.1
    Then improvement_baseline carries RLS ENABLE and FORCE and a tenant_isolation policy
    And the migration is forward-only
    And negative fixtures are refused
```

## Scope map (from the manifest)

| Requirement | Scenarios |
|---|---|
| `CON-05` Tenant provisioning outside conveyor | ARCHDATA.4 |
| `CON-07` One service = one database = one database user | ARCHDATA.3, ARCHDATA.4 |
| `RQ-10` Tenant policy rows over code | ARCHDATA.2 |
| `RQ-14` Tenant isolation structural | ARCHDATA.1, ARCHDATA.5 |

The declared deliverable `13af8357-c5cb-5701-b0c5-b7235a466da5` and all 18 declared outputs map to
`ARCHDATA.1`–`ARCHDATA.5` in the manifest's `[[scope]]` rows. The 31 prior `ARCH-CU*` ids are
prior input only and are dropped from the canonical manifest.
