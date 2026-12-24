---
document_id: "01a2662b-08ac-72d3-a31e-436a5a9d5ba6"
version: 1
title: "Compliance Review — One organisation loop"
project: "T12"
unit: "artefact:T12:compliance-review:1bb7614fb217f74b"
category: "compliance-review"
published_at: "2026-12-11T18:08:05.414058+00:00"
---

# Compliance Review — One organisation loop

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22d2a-0d0c-7a4c-b513-6bd7f9929335",
      "created_at": "2026-11-30T15:56:32.084226+00:00",
      "evidence": {
        "artefacts": 7,
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": 9,
        "manifest": "acceptance/programme/T12.toml",
        "open_acceptance_items": 4,
        "packages_left_standing": [
          "project_in_unauthorised_tranche:T12"
        ],
        "packages_resolved": [
          "closed_without_closure_review:T12",
          "unpublished_declared_output:T12",
          "contract_missing:T12",
          "mandatory_artefacts:T12",
          "pi_cadence_missing:tranche-13",
          "backlog_refinement_missing:tranche-13"
        ],
        "record": "replay copy at schema 110, [redacted-ip]:55458",
        "registers": 5,
        "sha": "2540de504ae5d7ed729b22fb720cb0d6f105f5f7",
        "snapshot": "/tmp/snap-13"
      },
      "findings": "This retrospective Phase-G review records the level consistent for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. The register's measured set for T12 is seven open packages. The replay record carries T12 closed at version 12 with `updated_at` 2026-11-27T03:02:59Z \u2014 a timestamp older than today's record, so the row arrived with the record copy taken at 2026-11-28T17:04:57.486Z rather than being written on this record \u2014 with meta.measured_status built and closure_outputs [closure-review] unpublished, which the audit carries as closed_without_closure_review:T12 and unpublished_declared_output:T12. The pack authors the closure and the closure review, which publish the declared closure output when the factory runs. It carries the delivery contract that clears contract_missing:T12, and the seven Phase A\u2013D artefacts, the Statement of Architecture Work, the charter, the five register kinds and the WBS deliverable that mandatory_artefacts:T12 requires, together with both declared output bodies. It does not clear project_in_unauthorised_tranche:T12, which is P0 and clears only on the sponsoring group's authorisation recorded by #755; the two tranche-scope cadence packages are resolved by the readiness rows in this same unit. The level is consistent rather than compliant because the acceptance is open on four items \u2014 P7's live half unexercised, the rollback not run, no conveyor-side budget refusal and no live benefit delta \u2014 and the closure carries them as open items. Naming those is the honest level; a compliant claim would overstate a record whose acceptance the evidence document itself states is open.",
      "id": "01a22d2c-11cc-71a4-81a3-c7544eb59121",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "reviewed_at": "2026-11-30T15:56:32.084226+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T15:56:32.084226+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22d2a-0d0c-7a4c-b513-6bd7f9929335",
      "created_at": "2026-11-30T15:56:32.084226+00:00",
      "evidence": {
        "artefacts": 7,
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": 9,
        "manifest": "acceptance/programme/T12.toml",
        "open_acceptance_items": 4,
        "packages_left_standing": [
          "project_in_unauthorised_tranche:T12"
        ],
        "packages_resolved": [
          "closed_without_closure_review:T12",
          "unpublished_declared_output:T12",
          "contract_missing:T12",
          "mandatory_artefacts:T12",
          "pi_cadence_missing:tranche-13",
          "backlog_refinement_missing:tranche-13"
        ],
        "record": "replay copy at schema 110, [redacted-ip]:55458",
        "registers": 5,
        "sha": "2540de504ae5d7ed729b22fb720cb0d6f105f5f7",
        "snapshot": "/tmp/snap-13"
      },
      "findings": "This retrospective Phase-G review records the level consistent for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. The register's measured set for T12 is seven open packages. The replay record carries T12 closed at version 12 with `updated_at` 2026-11-27T03:02:59Z \u2014 a timestamp older than today's record, so the row arrived with the record copy taken at 2026-11-28T17:04:57.486Z rather than being written on this record \u2014 with meta.measured_status built and closure_outputs [closure-review] unpublished, which the audit carries as closed_without_closure_review:T12 and unpublished_declared_output:T12. The pack authors the closure and the closure review, which publish the declared closure output when the factory runs. It carries the delivery contract that clears contract_missing:T12, and the seven Phase A\u2013D artefacts, the Statement of Architecture Work, the charter, the five register kinds and the WBS deliverable that mandatory_artefacts:T12 requires, together with both declared output bodies. It does not clear project_in_unauthorised_tranche:T12, which is P0 and clears only on the sponsoring group's authorisation recorded by #755; the two tranche-scope cadence packages are resolved by the readiness rows in this same unit. The level is consistent rather than compliant because the acceptance is open on four items \u2014 P7's live half unexercised, the rollback not run, no conveyor-side budget refusal and no live benefit delta \u2014 and the closure carries them as open items. Naming those is the honest level; a compliant claim would overstate a record whose acceptance the evidence document itself states is open.",
      "id": "01a22d2c-11cc-71a4-81a3-c7544eb59121",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "reviewed_at": "2026-11-30T15:56:32.084226+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T15:56:32.084226+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

## Findings

The evidence for each finding, against the contract.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22d2a-0d0c-7a4c-b513-6bd7f9929335",
      "created_at": "2026-11-30T15:56:32.084226+00:00",
      "evidence": {
        "artefacts": 7,
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": 9,
        "manifest": "acceptance/programme/T12.toml",
        "open_acceptance_items": 4,
        "packages_left_standing": [
          "project_in_unauthorised_tranche:T12"
        ],
        "packages_resolved": [
          "closed_without_closure_review:T12",
          "unpublished_declared_output:T12",
          "contract_missing:T12",
          "mandatory_artefacts:T12",
          "pi_cadence_missing:tranche-13",
          "backlog_refinement_missing:tranche-13"
        ],
        "record": "replay copy at schema 110, [redacted-ip]:55458",
        "registers": 5,
        "sha": "2540de504ae5d7ed729b22fb720cb0d6f105f5f7",
        "snapshot": "/tmp/snap-13"
      },
      "findings": "This retrospective Phase-G review records the level consistent for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. The register's measured set for T12 is seven open packages. The replay record carries T12 closed at version 12 with `updated_at` 2026-11-27T03:02:59Z \u2014 a timestamp older than today's record, so the row arrived with the record copy taken at 2026-11-28T17:04:57.486Z rather than being written on this record \u2014 with meta.measured_status built and closure_outputs [closure-review] unpublished, which the audit carries as closed_without_closure_review:T12 and unpublished_declared_output:T12. The pack authors the closure and the closure review, which publish the declared closure output when the factory runs. It carries the delivery contract that clears contract_missing:T12, and the seven Phase A\u2013D artefacts, the Statement of Architecture Work, the charter, the five register kinds and the WBS deliverable that mandatory_artefacts:T12 requires, together with both declared output bodies. It does not clear project_in_unauthorised_tranche:T12, which is P0 and clears only on the sponsoring group's authorisation recorded by #755; the two tranche-scope cadence packages are resolved by the readiness rows in this same unit. The level is consistent rather than compliant because the acceptance is open on four items \u2014 P7's live half unexercised, the rollback not run, no conveyor-side budget refusal and no live benefit delta \u2014 and the closure carries them as open items. Naming those is the honest level; a compliant claim would overstate a record whose acceptance the evidence document itself states is open.",
      "id": "01a22d2c-11cc-71a4-81a3-c7544eb59121",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "reviewed_at": "2026-11-30T15:56:32.084226+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T15:56:32.084226+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22d2a-0d0c-7a4c-b513-6bd7f9929335",
      "created_at": "2026-11-30T15:56:32.084226+00:00",
      "evidence": {
        "artefacts": 7,
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": 9,
        "manifest": "acceptance/programme/T12.toml",
        "open_acceptance_items": 4,
        "packages_left_standing": [
          "project_in_unauthorised_tranche:T12"
        ],
        "packages_resolved": [
          "closed_without_closure_review:T12",
          "unpublished_declared_output:T12",
          "contract_missing:T12",
          "mandatory_artefacts:T12",
          "pi_cadence_missing:tranche-13",
          "backlog_refinement_missing:tranche-13"
        ],
        "record": "replay copy at schema 110, [redacted-ip]:55458",
        "registers": 5,
        "sha": "2540de504ae5d7ed729b22fb720cb0d6f105f5f7",
        "snapshot": "/tmp/snap-13"
      },
      "findings": "This retrospective Phase-G review records the level consistent for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. The register's measured set for T12 is seven open packages. The replay record carries T12 closed at version 12 with `updated_at` 2026-11-27T03:02:59Z \u2014 a timestamp older than today's record, so the row arrived with the record copy taken at 2026-11-28T17:04:57.486Z rather than being written on this record \u2014 with meta.measured_status built and closure_outputs [closure-review] unpublished, which the audit carries as closed_without_closure_review:T12 and unpublished_declared_output:T12. The pack authors the closure and the closure review, which publish the declared closure output when the factory runs. It carries the delivery contract that clears contract_missing:T12, and the seven Phase A\u2013D artefacts, the Statement of Architecture Work, the charter, the five register kinds and the WBS deliverable that mandatory_artefacts:T12 requires, together with both declared output bodies. It does not clear project_in_unauthorised_tranche:T12, which is P0 and clears only on the sponsoring group's authorisation recorded by #755; the two tranche-scope cadence packages are resolved by the readiness rows in this same unit. The level is consistent rather than compliant because the acceptance is open on four items \u2014 P7's live half unexercised, the rollback not run, no conveyor-side budget refusal and no live benefit delta \u2014 and the closure carries them as open items. Naming those is the honest level; a compliant claim would overstate a record whose acceptance the evidence document itself states is open.",
      "id": "01a22d2c-11cc-71a4-81a3-c7544eb59121",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "reviewed_at": "2026-11-30T15:56:32.084226+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T15:56:32.084226+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

## Waivers

Each accepted deviation with its owner, reason, cost, risk and reassessment date.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "kind": "waiver_status",
      "title": "None recorded \u2014 0 waivers for this project",
      "waivers": 0
    }
  ],
  "source": "computed:waiver_status"
}
```

## Decision

The outcome and the conditions that attach to it.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "conditions": "none recorded",
      "decision": "consistent",
      "findings": "This retrospective Phase-G review records the level consistent for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. The register's measured set for T12 is seven open packages. The replay record carries T12 closed at version 12 with `updated_at` 2026-11-27T03:02:59Z \u2014 a timestamp older than today's record, so the row arrived with the record copy taken at 2026-11-28T17:04:57.486Z rather than being written on this record \u2014 with meta.measured_status built and closure_outputs [closure-review] unpublished, which the audit carries as closed_without_closure_review:T12 and unpublished_declared_output:T12. The pack authors the closure and the closure review, which publish the declared closure output when the factory runs. It carries the delivery contract that clears contract_missing:T12, and the seven Phase A\u2013D artefacts, the Statement of Architecture Work, the charter, the five register kinds and the WBS deliverable that mandatory_artefacts:T12 requires, together with both declared output bodies. It does not clear project_in_unauthorised_tranche:T12, which is P0 and clears only on the sponsoring group's authorisation recorded by #755; the two tranche-scope cadence packages are resolved by the readiness rows in this same unit. The level is consistent rather than compliant because the acceptance is open on four items \u2014 P7's live half unexercised, the rollback not run, no conveyor-side budget refusal and no live benefit delta \u2014 and the closure carries them as open items. Naming those is the honest level; a compliant claim would overstate a record whose acceptance the evidence document itself states is open.",
      "id": "01a22d2c-11cc-71a4-81a3-c7544eb59121",
      "kind": "governing_review",
      "level": "consistent",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-30T15:56:32.084226+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22d2c-11cc-71a4-81a3-c7544eb59121: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)"
    }
  ],
  "source": "computed:governing_review"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22d2a-0d0c-7a4c-b513-6bd7f9929335",
      "created_at": "2026-11-30T15:56:32.084226+00:00",
      "evidence": {
        "artefacts": 7,
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": 9,
        "manifest": "acceptance/programme/T12.toml",
        "open_acceptance_items": 4,
        "packages_left_standing": [
          "project_in_unauthorised_tranche:T12"
        ],
        "packages_resolved": [
          "closed_without_closure_review:T12",
          "unpublished_declared_output:T12",
          "contract_missing:T12",
          "mandatory_artefacts:T12",
          "pi_cadence_missing:tranche-13",
          "backlog_refinement_missing:tranche-13"
        ],
        "record": "replay copy at schema 110, [redacted-ip]:55458",
        "registers": 5,
        "sha": "2540de504ae5d7ed729b22fb720cb0d6f105f5f7",
        "snapshot": "/tmp/snap-13"
      },
      "findings": "This retrospective Phase-G review records the level consistent for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. The register's measured set for T12 is seven open packages. The replay record carries T12 closed at version 12 with `updated_at` 2026-11-27T03:02:59Z \u2014 a timestamp older than today's record, so the row arrived with the record copy taken at 2026-11-28T17:04:57.486Z rather than being written on this record \u2014 with meta.measured_status built and closure_outputs [closure-review] unpublished, which the audit carries as closed_without_closure_review:T12 and unpublished_declared_output:T12. The pack authors the closure and the closure review, which publish the declared closure output when the factory runs. It carries the delivery contract that clears contract_missing:T12, and the seven Phase A\u2013D artefacts, the Statement of Architecture Work, the charter, the five register kinds and the WBS deliverable that mandatory_artefacts:T12 requires, together with both declared output bodies. It does not clear project_in_unauthorised_tranche:T12, which is P0 and clears only on the sponsoring group's authorisation recorded by #755; the two tranche-scope cadence packages are resolved by the readiness rows in this same unit. The level is consistent rather than compliant because the acceptance is open on four items \u2014 P7's live half unexercised, the rollback not run, no conveyor-side budget refusal and no live benefit delta \u2014 and the closure carries them as open items. Naming those is the honest level; a compliant claim would overstate a record whose acceptance the evidence document itself states is open.",
      "id": "01a22d2c-11cc-71a4-81a3-c7544eb59121",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "reviewed_at": "2026-11-30T15:56:32.084226+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T15:56:32.084226+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
