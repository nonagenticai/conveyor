# Project Registers — Organisational memory

## Risks

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The rule counts references, not their independence. Two refs copied from one source satisfy the count while giving no corroboration; the reviewer is the only check on that, and a hasty review could promote it.",
      "code": "T8-R1",
      "created_at": "2026-11-30T09:03:15.465596+00:00",
      "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "crates/actions/tests/lessons.rs"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "response": "The review's evidence is the record of how the refs were produced; a later reader can challenge it, and the lesson's provenance is visible in the row rather than inferred.",
      "review_at": "2026-12-19",
      "severity": "medium",
      "status": "open",
      "title": "A lesson could be promoted without its references being truly independent",
      "updated_at": "2026-11-30T09:03:15.465596+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "A lesson proposed from an incident cannot cite an incident reference, because the table is T7's scope. The lifecycle is complete without it, but the memory cannot yet record that class of evidence.",
      "code": "T8-I1",
      "created_at": "2026-11-30T09:03:18.51483+00:00",
      "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/T8/closure-review.md"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Incident-reference lessons are a typed 422 until T7's table exists",
      "updated_at": "2026-11-30T09:03:18.51483+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The approval primitive records whoever decides. The assumption is that a promotion's approver is a human seat; a session acting as its own reviewer would satisfy the row while defeating the gate's purpose.",
      "code": "T8-A1",
      "created_at": "2026-11-30T09:03:21.614478+00:00",
      "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "crates/actions/tests/lessons.rs"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The promotion's reviewer is a person, not a service identity",
      "updated_at": "2026-11-30T09:03:21.614478+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project row records the edges: T5 supplies measured lessons from the execute \u2192 memory \u2192 lesson chain, and P0 the programme definition and its gates. Both delivered in earlier tranches; T7's incident references are a limitation, not a blocker.",
      "code": "T8-D1",
      "created_at": "2026-11-30T09:03:24.691069+00:00",
      "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "seed/programme-definition.json"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "T8 depends on T5 and P0",
      "updated_at": "2026-11-30T09:03:24.691069+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Before T8, learning was lost with the session and a bad run could become policy by repetition. After it, a lesson carries two independent references and a person's review before it can change how the programme acts, so the memory is both durable and auditable.",
      "code": "T8-B1",
      "created_at": "2026-11-30T09:03:27.827274+00:00",
      "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/T8/project-brief.md"
        ]
      },
      "meta": {
        "owner": "the SRO (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The programme keeps what its runs taught it, with provenance",
      "updated_at": "2026-11-30T09:03:27.827274+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22bb1-f1ef-73f9-9329-610cb0e37da5",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-T8-4b0889",
      "created_at": "2026-11-30T09:05:13.689007+00:00",
      "id": "01a22bb3-81e2-75a7-96cb-d5ee8b4b0889",
      "impact": null,
      "kind": "change",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {
        "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "impact": {
          "scope": "the retrospective rework's record acts"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of T8",
      "updated_at": "2026-11-30T09:05:21.755297+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
