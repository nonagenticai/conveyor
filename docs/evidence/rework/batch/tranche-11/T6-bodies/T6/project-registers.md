# Project Registers — Development project

## Risks

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The refusals are enforced in the action layer and the store. A hand merge outside the queue, or a direct database write, bypasses them; the record would then claim a gate that never ran.",
      "code": "T6-R1",
      "created_at": "2026-11-30T08:50:16.198838+00:00",
      "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "crates/actions/tests/development_project.rs"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "response": "The merge queue and branch protection are the enforcement; the receipt records the gate, and a bypass is an incident rather than a permitted route.",
      "review_at": "2026-12-19",
      "severity": "high",
      "status": "open",
      "title": "A gate could exist in code and still be bypassed by a hand merge",
      "updated_at": "2026-11-30T08:50:16.198838+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The 2026-11-27 live rollback exercised a binary embedding migrations through 0080 against a database at 0081. A different boundary \u2014 a destructive or non-additive migration \u2014 has the refusal test but no live exercise.",
      "code": "T6-R2",
      "created_at": "2026-11-30T08:50:19.229427+00:00",
      "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/evidence/2026-11-27-rollback-migration-boundary.md"
        ]
      },
      "meta": {
        "owner": "the release manager (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "response": "The refusal test covers the non-additive case; a second live exercise is recorded as a candidate for the applier unit the closure review names.",
      "review_at": "2026-12-19",
      "severity": "medium",
      "status": "open",
      "title": "The rollback behaviour is proved for one migration boundary only",
      "updated_at": "2026-11-30T08:50:19.229427+00:00",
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
      "body": "The capability's deploy and rollback columns are proved, but the exercise used the GitOps path rather than conveyor's own applier. The applier's implementation remains another unit's scope.",
      "code": "T6-I1",
      "created_at": "2026-11-30T08:50:22.199394+00:00",
      "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/evidence/2026-11-27-rollback-migration-boundary.md"
        ]
      },
      "meta": {
        "owner": "the release manager (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier",
      "updated_at": "2026-11-30T08:50:22.199394+00:00",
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
      "body": "Auto-merge off is the default, and the project reads the tenant policy row rather than a repository setting. The assumption is that no tenant-level change silently arms it; the test reads the row on every decision.",
      "code": "T6-A1",
      "created_at": "2026-11-30T08:50:25.293302+00:00",
      "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "crates/actions/tests/development_project.rs"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The tenant auto-merge policy row is authoritative",
      "updated_at": "2026-11-30T08:50:25.293302+00:00",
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
      "body": "The project row records the edges: T5 supplies the kata loop that reads the record, T13 the governed tool platform the deploy path uses, and P0 the programme definition and its gates. Each delivered in an earlier tranche.",
      "code": "T6-D1",
      "created_at": "2026-11-30T08:50:28.366493+00:00",
      "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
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
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "T6 depends on T5, T13 and P0",
      "updated_at": "2026-11-30T08:50:28.366493+00:00",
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
      "body": "Before T6 a change was delivered by an ad-hoc process; after it, a delivery is a governed row with a recorded CI verdict, an independent approver and a tested rollback. B3's target \u2014 one self-development run reaches live verification on evidence, and a second is repeatable \u2014 is measured by this record.",
      "code": "T6-B1",
      "created_at": "2026-11-30T08:50:31.435948+00:00",
      "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "seed/programme-definition.json"
        ]
      },
      "meta": {
        "owner": "the SRO (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "B3 Self-development: the conveyor changes itself with rollback",
      "updated_at": "2026-11-30T08:50:31.435948+00:00",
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
      "baseline_ref": "01a22ba6-1875-7512-a137-dda6f97d9f25",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-T6-6a88e7",
      "created_at": "2026-11-30T08:52:16.344566+00:00",
      "id": "01a22ba7-a56d-7e79-9f96-f9ec6c6a88e7",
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
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of T6",
      "updated_at": "2026-11-30T08:52:24.576792+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
