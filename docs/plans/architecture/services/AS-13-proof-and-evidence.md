---
document: architecture/services/AS-13-proof-and-evidence
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T1
---

# AS-13 — Proof and evidence

Layer: application · Capability: **C-04** Work-package completion · Business service: **BS-04** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `proofs.record`, `proofs.get`, `proofs.list` | recorded proof certificates and their reads |
| `proofs.attest`, `proofs.reverify`, `proofs.render` | derive a unit's facts, re-verify a certificate and render its source |
| `proofs.catalogue` | the tenant's recorded certificates with the extraction index's extractions and gaps |

## User story

As a **quality manager**, I want **a proof certificate built only from the engine's persisted facts
and a fresh prover invocation, re-verified against its stored source and listed honestly by
tenant**, so that **a verdict is never taken from the caller and a missing extraction is a named
gap rather than a silent absence**.

## Gherkin acceptance

```gherkin
Feature: Proof and evidence
  # source: capability-model.md §5 (AS-13); action family proofs.*

  @verify=svc-13.1
  Scenario: a caller-supplied verdict is ignored by proofs.record
    Given a declared lean4.check invocation whose stub prover answered valid false
    When proofs.record is invoked with verdict proven and a supplied facts_sha256
    Then the stored certificate records verdict unproven and the prover's timing
    And the supplied facts_sha256 is not accepted
    And a source that is not the rendering of the facts is refused with a 422 proof_source_not_rendered

  @verify=svc-13.2
  Scenario: proofs.attest derives a unit's facts and writes no certificate
    Given a chartered unit driven through live verify
    When proofs.attest is invoked for the unit
    Then the derived facts name the issue_ref, lane, pull_number and gates
    And no proof row is written
    And an unchartered development_project_id is refused with a 422 proof_project_not_found

  @verify=svc-13.3
  Scenario: a certificate re-verifies unchanged and a tampered source is refused
    Given a recorded certificate and a fresh lean4.check invocation on its source
    When proofs.reverify is invoked naming the certificate and the new invocation
    Then the same certificate_sha256 is returned and no second row is written
    And a tampered stored source is refused with a 422 proof_digest_mismatch
    And reusing the original invocation is refused with a 422 proof_reverify_same_invocation

  @verify=svc-13.4
  Scenario: the proofs catalogue lists only the tenant's recorded rows and names a missing index
    Given three proof rows for tenant A and one for tenant B
    When proofs.catalogue is invoked with a limit of 2
    Then it returns the two newest tenant-A rows with link_grade, link and certificate_sha256
    And tenant B's row is never included
    And a missing extraction index returns no extractions and one named gap EXTRACTION-INDEX
```

## Verification

| @verify | Verify |
|---|---|
| `svc-13.1` | `cargo test -p conveyor-actions --test integration proofs_record` |
| `svc-13.2` | `cargo test -p conveyor-actions --test integration proofs_attest` |
| `svc-13.3` | `cargo test -p conveyor-actions --test integration proofs_reverify` |
| `svc-13.4` | `cargo test -p conveyor-actions --test integration proofs_catalogue` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | proof rows are owned here; a certificate cites the engine invocation, facts digest and development-project steps by pinned id without copying their rows |
| **Negotiable** | the outcome (a certificate derived from persisted facts and a fresh check) is fixed; the theorem vocabulary settles at delivery |
| **Valuable** | realises C-04's evidence half and gives AS-08 closure and AS-09 delivery records their certificate surface |
| **Estimable** | the `proofs.*` family (7 actions) is in `actions.json`; `proofs_record`, `proofs_attest`, `proofs_reverify` and `proofs_catalogue` tests already exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing integration test modules |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-13.1` | stored verdict `unproven` despite input `proven`; `facts_sha256` recomputed; hand-written source 422 `proof_source_not_rendered` | `cargo test -p conveyor-actions --test integration proofs_record` |
| `svc-13.2` | facts carry `kind: unit_record`, issue_ref, lane, pull_number and gates; zero certificates written; unchartered 422 `proof_project_not_found` | `cargo test -p conveyor-actions --test integration proofs_attest` |
| `svc-13.3` | same `certificate_sha256`, one row; tampered source 422 `proof_digest_mismatch`; same invocation 422 `proof_reverify_same_invocation` | `cargo test -p conveyor-actions --test integration proofs_reverify` |
| `svc-13.4` | two newest tenant-A rows with `link_grade`, `link` and digest; tenant B row absent; missing index returns empty extractions and the `EXTRACTION-INDEX` gap | `cargo test -p conveyor-actions --test integration proofs_catalogue` |

Invariant proved: **INV-SVC-1** (pinned references, never copied), **INV-SVC-3** (tenant scope)
and **INV-SVC-6** (no completion without evidence).
