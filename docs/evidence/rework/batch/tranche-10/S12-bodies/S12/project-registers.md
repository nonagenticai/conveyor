# Project Registers — UI build-out

## Risks

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "A spec that asserted only the happy path could not fail when the empty or error state disappeared. The `ea03b188a` audit measured three such specs and eight missing one state; #965's repair at `9ef678e0f` added the assertions, and the suite now fails a screen that loses a state. The risk is closed on its measurement.",
      "code": "S12-R1",
      "created_at": "2026-11-30T07:28:16.539912+00:00",
      "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R2"
        ]
      },
      "meta": {
        "owner": "the UI owner"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": "the gap was closed by #965's test-only repair and the audit re-run at `9ef678e0f`",
      "review_at": "2027-02-28",
      "severity": null,
      "status": "open",
      "title": "A screen loses a state and still passes its suite",
      "updated_at": "2026-11-30T07:28:16.539912+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A screen that reads the database or caches a model it does not own would fork the read path and drift from the slice that serves it. The action client is the only write path; the design records the rule and the specs assert the requests.",
      "code": "S12-R2",
      "created_at": "2026-11-30T07:28:19.53966+00:00",
      "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
      "impact": 5,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R3"
        ]
      },
      "meta": {
        "owner": "the UI owner"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": "no client database; writes through the action invocation path only",
      "review_at": "2027-02-28",
      "severity": null,
      "status": "open",
      "title": "A screen becomes a second store",
      "updated_at": "2026-11-30T07:28:19.53966+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Runtime request mocking would let the suite pass while the real API disagrees. The harness runs the real binary against a seeded database, and the deployed run uses the OIDC helper rather than the dev cookie.",
      "code": "S12-R3",
      "created_at": "2026-11-30T07:28:22.657985+00:00",
      "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
      "impact": 5,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R5"
        ]
      },
      "meta": {
        "owner": "the UI owner"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": "real binary, seeded database, no runtime mocks",
      "review_at": "2027-02-28",
      "severity": null,
      "status": "open",
      "title": "A mocked suite green-lights a broken screen",
      "updated_at": "2026-11-30T07:28:22.657985+00:00",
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
      "body": "board, prompt-audit and eval-audit asserted only a happy path; the project's gate sentence says such a spec fails review. #965 (PR #973) added their empty and error assertions at `9ef678e0f`; the issue is closed.",
      "code": "S12-I1",
      "created_at": "2026-11-30T07:28:25.794802+00:00",
      "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The gate's state half was repaired by #965",
      "updated_at": "2026-11-30T07:28:25.794802+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Six specs had no empty-state assertion and two rendered no refusal; the eval-run screen was covered only inside evals.spec.ts. #965's parts P2 and P3 closed them at `9ef678e0f`, and screen 16 has its own eval-run.spec.ts.",
      "code": "S12-I2",
      "created_at": "2026-11-30T07:28:28.828173+00:00",
      "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Eight specs missed one state; screen 16 lacked a dedicated spec",
      "updated_at": "2026-11-30T07:28:28.828173+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The record's row is closed while `meta.closure_outputs` is empty and no closure review is published. This pack authors both the closure and its review; the factory's steps 3 and 8 declare and publish them, and step 11 decides the closure gate.",
      "code": "S12-I3",
      "created_at": "2026-11-30T07:28:32.148055+00:00",
      "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The row was closed with no published closure review and no declared outputs",
      "updated_at": "2026-11-30T07:28:32.148055+00:00",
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
      "body": "S12 renders what S05\u2013S20 serve. The assumption holds while those slices' contracts stand; a change to a read model is their unit's, re-read by this app rather than forked.",
      "code": "S12-A1",
      "created_at": "2026-11-30T07:28:35.333186+00:00",
      "id": "01a22b5b-072b-75bb-a914-1048aee06768",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The declaring slices' read models are stable",
      "updated_at": "2026-11-30T07:28:35.333186+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The row's `status_source` records that it was derived from issue state, measured coverage and plan frontmatter, not from a closure decision. This pack authors the documents, the closure and its review; the closure gate itself is the factory's step 11.",
      "code": "S12-A2",
      "created_at": "2026-11-30T07:28:38.616247+00:00",
      "id": "01a22b5b-13fa-73cd-acde-269049f36473",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The record's closed status is a derived status",
      "updated_at": "2026-11-30T07:28:38.616247+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The screens render their empty and error states, and #965's repair at `9ef678e0f` made the suite assert them. Its open question records the exception: a screen found without such a state becomes a product finding on that unit, not a workaround in the test.",
      "code": "S12-A3",
      "created_at": "2026-11-30T07:28:41.745325+00:00",
      "id": "01a22b5b-2028-7908-b575-ac591a83991a",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The gate gap is a test gap, not a product gap",
      "updated_at": "2026-11-30T07:28:41.745325+00:00",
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
      "body": "The improvement screen renders benchmark_runs.trend over S18's rows; the dependency is a `needs` edge in the project row.",
      "code": "S12-D1",
      "created_at": "2026-11-30T07:28:44.892765+00:00",
      "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S18 supplies the improvement view",
      "updated_at": "2026-11-30T07:28:44.892765+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The benchmarks screen renders S17's suites, runs and cases; S12 renders the report, it does not produce it.",
      "code": "S12-D2",
      "created_at": "2026-11-30T07:28:48.06007+00:00",
      "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S17 supplies the benchmark view",
      "updated_at": "2026-11-30T07:28:48.06007+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Tranche 10 is planned; this pack and the readiness rows claim no authorisation. The closure review is authored at the met gate, and the closure gate stays the factory's step 11.",
      "code": "S12-D3",
      "created_at": "2026-11-30T07:28:51.259326+00:00",
      "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The tranche authorisation is the review's",
      "updated_at": "2026-11-30T07:28:51.259326+00:00",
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
      "body": "The cockpit renders each decision's decider kind and channel, and the eval sign-off screens render every input as data. That is `B1` auditable decisions at the point a person acts.",
      "code": "S12-B1",
      "created_at": "2026-11-30T07:28:54.267383+00:00",
      "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Decisions are visible where they are taken",
      "updated_at": "2026-11-30T07:28:54.267383+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The signed parity contract and the real-binary suite make the UI's coverage measurable, which is `B6` predictable delivery's UI half.",
      "code": "S12-B2",
      "created_at": "2026-11-30T07:28:57.261238+00:00",
      "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The delivery is predictable",
      "updated_at": "2026-11-30T07:28:57.261238+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The cutover reuses the same suite against the deployed app, so the host switch is a configuration change over a tested product rather than a second UI.",
      "code": "S12-B3",
      "created_at": "2026-11-30T07:29:00.268586+00:00",
      "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One app, one cutover",
      "updated_at": "2026-11-30T07:29:00.268586+00:00",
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
      "baseline_ref": "01a22b5b-765b-7d30-9769-5f53d16ca02a",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S12-e5b629",
      "created_at": "2026-11-30T07:30:39.711378+00:00",
      "id": "01a22b5c-edfb-7691-8617-824958e5b629",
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
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S12",
      "updated_at": "2026-11-30T07:30:47.61849+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
