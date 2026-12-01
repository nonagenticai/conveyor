# Project Registers — Kata

## Risks

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "A completed run can be read as evidence about a version whose cases, metric or harness have moved. The risk is not that the digest is absent from the sign-off; it is that the run row does not carry it. R6 closes it with a test that edits a cited case and asserts the run still identifies what it measured.",
      "code": "T5-R1",
      "created_at": "2026-11-30T07:42:01.274825+00:00",
      "id": "01a22b67-535c-734c-940f-1c414aceceac",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R6"
        ]
      },
      "meta": {
        "owner": "the kata owner (coach seat)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": "store the digest on the run row at completion; edits leave the recorded digest intact",
      "review_at": "2027-02-28",
      "severity": null,
      "status": "open",
      "title": "A measurement names an instrument that has since changed",
      "updated_at": "2026-11-30T07:42:01.274825+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "If the kata row inherits the coached tenant, the improvement can read and write the target's scope and its approvals. R7 closes it: the kata row carries tenant kata with the kata tenant's policy, and adoption needs a resolved approval by a distinct human.",
      "code": "T5-R2",
      "created_at": "2026-11-30T07:42:04.430992+00:00",
      "id": "01a22b67-5fb1-7554-add4-ecafbdb955ef",
      "impact": 5,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R7"
        ]
      },
      "meta": {
        "owner": "the programme architect"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": "create the systemic kata under tenant kata; test the row's tenant",
      "review_at": "2027-02-28",
      "severity": null,
      "status": "open",
      "title": "A systemic kata runs inside the tenant it coaches",
      "updated_at": "2026-11-30T07:42:04.430992+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A 422 drift can be fixed by hand and leave no measurement, so the same drift recurs. R8 closes it: a contract-test instrument class and a kata whose threshold is the drift refusal plus a green contract test.",
      "code": "T5-R3",
      "created_at": "2026-11-30T07:42:07.609389+00:00",
      "id": "01a22b67-6c10-7579-8453-b316a0730c25",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R8"
        ]
      },
      "meta": {
        "owner": "the coach seat"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": "open the kata from the drift signature with the contract-test instrument",
      "review_at": "2027-02-28",
      "severity": null,
      "status": "open",
      "title": "A schema drift is patched without an instrument",
      "updated_at": "2026-11-30T07:42:07.609389+00:00",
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
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project row is closed while `acceptance/programme/T5.toml` pinned `T5-project` active, so the verifier failed the pin and the close path could not preflight. The pin now states closed, the record's measured status; the fix is recorded in the tranche's pin evidence.",
      "code": "T5-I1",
      "created_at": "2026-11-30T07:42:10.703554+00:00",
      "id": "01a22b67-7823-7692-af60-ac452193c780",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The manifest pinned active against a closed row",
      "updated_at": "2026-11-30T07:42:10.703554+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The audit registered the instrument digest, the kata tenant and the schema-drift instrument as unresolved P1 packages. The instrument digest landed at `8588c1edf` (#962, PR #978); the kata tenant and the schema-drift instrument are carried by #975 and #976 and red the receipt until they land; the closure review names them open rather than claiming them.",
      "code": "T5-I2",
      "created_at": "2026-11-30T07:42:13.797795+00:00",
      "id": "01a22b67-843d-70d9-a29f-05ac5e86ae62",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Two P1 code findings are open after delivery",
      "updated_at": "2026-11-30T07:42:13.797795+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The register carried `contract_missing:T5`: no live architecture contract for the project. This pack supplies the delivery contract the factory composes and the compliance review cites.",
      "code": "T5-I3",
      "created_at": "2026-11-30T07:42:16.907221+00:00",
      "id": "01a22b67-906e-7e9d-8e0e-385c1d4697be",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The project's delivery contract was missing",
      "updated_at": "2026-11-30T07:42:16.907221+00:00",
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
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The kata reads eval and benchmark versions and never defines a metric. The assumption holds because the instrument rows are owned by those projects and the kata actions carry no metric writer.",
      "code": "T5-A1",
      "created_at": "2026-11-30T07:42:20.128659+00:00",
      "id": "01a22b67-9d00-71c5-9948-a7507c61e044",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The instruments stay S16\u2013S20's",
      "updated_at": "2026-11-30T07:42:20.128659+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The project row is closed and the closure review is the retrospective record of delivery. This pack does not re-open the project; it authors the documents the v4 close gate requires.",
      "code": "T5-A2",
      "created_at": "2026-11-30T07:42:23.302593+00:00",
      "id": "01a22b67-a96a-7796-9444-369a151a725e",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The record's closed status is authoritative",
      "updated_at": "2026-11-30T07:42:23.302593+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Two open findings are P1 and the receipt is red until #975 and #976 land; the instrument digest landed at `8588c1edf` (#962). The tranche exit assumes the remaining code units are delivered or their claims withdrawn with evidence; nothing in this pack changes that dependency.",
      "code": "T5-A3",
      "created_at": "2026-11-30T07:42:26.402975+00:00",
      "id": "01a22b67-b58e-75d6-a395-d1cefb63ee60",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The remaining code units land before the tranche exit",
      "updated_at": "2026-11-30T07:42:26.402975+00:00",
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
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The kata measures on eval versions and runs; S19 owns their creation, splits and metrics. The dependency is a `needs` edge in the project row.",
      "code": "T5-D1",
      "created_at": "2026-11-30T07:42:29.530914+00:00",
      "id": "01a22b67-c1bd-7274-bdcc-8981a919f6f4",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S19 supplies the eval instrument",
      "updated_at": "2026-11-30T07:42:29.530914+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The kept-or-reverted vocabulary and the benchmark comparison are S18's; the kata reuses them rather than writing a second verdict.",
      "code": "T5-D2",
      "created_at": "2026-11-30T07:42:32.659457+00:00",
      "id": "01a22b67-cded-71db-a5e6-76822973b930",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S18 supplies the improvement verdict",
      "updated_at": "2026-11-30T07:42:32.659457+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Tranche 10 is planned; #755, the review that records the tranche-9 decision, is the only writer of its authorisation (the 2026-11-25 closure review's #526 reference is the earlier programme chain). This pack and the readiness rows do not claim it.",
      "code": "T5-D3",
      "created_at": "2026-11-30T07:42:35.775356+00:00",
      "id": "01a22b67-da18-70e7-8ceb-2c1bc0e51cf1",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The tranche authorisation is #755's",
      "updated_at": "2026-11-30T07:42:35.775356+00:00",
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
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Each kata carries its instrument, its prediction and its measurement, so an adoption can be re-read by a person who was not present. This is `B1` auditable decisions in the kata's own terms.",
      "code": "T5-B1",
      "created_at": "2026-11-30T07:42:38.906726+00:00",
      "id": "01a22b67-e653-7b56-af60-1bf8917460b3",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A measured improvement is auditable",
      "updated_at": "2026-11-30T07:42:38.906726+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The kata is `B3` self-development's first instrument: a procedure change measured on a held-out instrument, adopted only on a win. The rework completes the record the benefit is measured from.",
      "code": "T5-B2",
      "created_at": "2026-11-30T07:42:41.940109+00:00",
      "id": "01a22b67-f234-731f-a360-34347997b00e",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The programme improves itself on evidence",
      "updated_at": "2026-11-30T07:42:41.940109+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A measured regression restores the recorded base version and records the reason, so the next unit starts from a known state rather than a warning in a document.",
      "code": "T5-B3",
      "created_at": "2026-11-30T07:42:45.048444+00:00",
      "id": "01a22b67-fe69-76c8-abab-ce633afbdade",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A regression is reverted, not remembered",
      "updated_at": "2026-11-30T07:42:45.048444+00:00",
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
      "baseline_ref": "01a22b68-0c9c-7944-83e6-5577bfd1b5b1",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-T5-78aa8d",
      "created_at": "2026-11-30T07:44:30.35643+00:00",
      "id": "01a22b69-9ab6-7b07-b701-1dc3d678aa8d",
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
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of T5",
      "updated_at": "2026-11-30T07:44:38.396638+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
