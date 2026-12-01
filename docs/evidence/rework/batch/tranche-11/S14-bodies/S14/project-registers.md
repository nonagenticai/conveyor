# Project Registers — Cutover — deploy, seed, rehearse, decommission fr / RM / Planka

## Risks

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The rehearse-then-cutover sequence the plan specified produced no in-tree receipt, and the systems it rehearsed are decommissioned. A later reader can therefore be shown an acceptance claim with no rehearsal record behind it.",
      "code": "S14-R1",
      "created_at": "2026-11-30T08:39:53.695296+00:00",
      "id": "01a22b9c-4f89-70f0-96b6-f36ef13bfa22",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S14-cutover.md#7"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "certain",
      "programme_id": null,
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "response": "Record the gap in the plan and this register, and accept the project on the surviving instruments only \u2014 the native harness and the parity map \u2014 never on a reconstructed receipt.",
      "review_at": "2026-12-19",
      "severity": "high",
      "status": "open",
      "title": "The R0\u2013R7 cutover receipts were never committed and cannot be reconstructed",
      "updated_at": "2026-11-30T08:39:53.695296+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Traffic sampling cannot prove the absence of a path. A surviving service, ingress host or PgBouncer entry could keep a legacy surface reachable while the plan claims it is gone.",
      "code": "S14-R2",
      "created_at": "2026-11-30T08:39:56.761415+00:00",
      "id": "01a22b9c-5b75-76f6-a41f-ccb012038b3e",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S14-cutover.md#7"
        ]
      },
      "meta": {
        "owner": "the release manager (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "response": "Decommission is accepted only by object absence \u2014 namespaces, services, ingress hosts and PgBouncer entries \u2014 and the check refuses a traffic-based claim.",
      "review_at": "2026-12-19",
      "severity": "high",
      "status": "open",
      "title": "A hidden path could still reach a legacy system after the decommission is claimed",
      "updated_at": "2026-11-30T08:39:56.761415+00:00",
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
      "body": "The owner directed on 2026-11-22 that the S14 cutover residual is accepted: the rehearsals R1, R2, R4 and R6 predate the record and cannot be reconstructed honestly. The surviving evidence is the native SWE-bench harness and the live deployment. The missing rehearsal receipts stay NOT PROVEN; no receipt is invented. The direction was relayed to the lane by the retrospective-rework session. S06b remains an open environment gap: the external agent app is still absent and is not closed by this decision.",
      "code": "U5-RESIDUAL-S14",
      "created_at": "2026-11-22T06:53:30.955718+00:00",
      "id": "01a20208-0c30-7f4f-a3b7-ab1b467e2b46",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          {
            "kind": "issue",
            "number": 526
          },
          {
            "id": "v1-s14-1",
            "kind": "finding"
          }
        ]
      },
      "meta": {
        "decision": {
          "decided_at": "2026-11-22",
          "decided_by": "the programme owner",
          "decision": "accepted",
          "record": "#526",
          "relayed_by": "retrospective-rework-msp-togaf"
        },
        "residual": {
          "invented_receipts": false,
          "not_proven": [
            "R1",
            "R2",
            "R4",
            "R6"
          ],
          "surviving_evidence": [
            "the native SWE-bench harness",
            "the live deployment"
          ]
        },
        "s06b": "open environment gap: the external agent app is absent; not closed"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "response": null,
      "review_at": null,
      "severity": "P0",
      "status": "accepted",
      "title": "S14 cutover residual accepted by the owner (2026-11-22)",
      "updated_at": "2026-11-22T06:53:30.955718+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan still describes the historical sequence and the absent receipt set. #29 is the unit that rewrites it for independent deployment and coexistence; until it lands the project cannot close.",
      "code": "S14-I1",
      "created_at": "2026-11-30T08:39:59.829569+00:00",
      "id": "01a22b9c-679b-7f35-8dc0-33d6b9ac794e",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S14-cutover.md"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Issue #29 remains open: the cutover plan rewrite for independent deployment",
      "updated_at": "2026-11-30T08:39:59.829569+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan names a P6 release receipt as the in-tree record that the live run happened. It does not exist, so the release identity is proved by this rework's Phase-G review and the deployed service's own probes instead.",
      "code": "S14-I2",
      "created_at": "2026-11-30T08:40:02.800544+00:00",
      "id": "01a22b9c-7314-7246-820e-b9219495298c",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S14-cutover.md#7"
        ]
      },
      "meta": {
        "owner": "the release manager (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The P6 release receipt is absent at HEAD",
      "updated_at": "2026-11-30T08:40:02.800544+00:00",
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
      "body": "This rework reads the record and the repository; it does not redeploy. The assumption is that the live service has not silently drifted from the cutover's deployed digest, and the Phase-G review names the probes a later session would use to check it.",
      "code": "S14-A1",
      "created_at": "2026-11-30T08:40:05.785913+00:00",
      "id": "01a22b9c-7eaf-7a72-a3a6-d5addb71b39a",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S14-cutover.md#5"
        ]
      },
      "meta": {
        "owner": "the release manager (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The deployed service still runs the digest the cutover shipped",
      "updated_at": "2026-11-30T08:40:05.785913+00:00",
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
      "body": "The project row records the edges: S00 supplies the contract and the native map, S06b the agent task surface, S12 the UI that exercises it, and S13 the flow dispositions that made the legacy flows retire-able. Each delivered in an earlier tranche.",
      "code": "S14-D1",
      "created_at": "2026-11-30T08:40:08.769914+00:00",
      "id": "01a22b9c-8a62-772d-a987-e98ada553a44",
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
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S14 depends on S00, S06b, S12 and S13",
      "updated_at": "2026-11-30T08:40:08.769914+00:00",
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
      "body": "Before the cutover the agent platform's conveyor path crossed fr, requirements_management and a Planka board through n8n. After it, one native service serves the path and the legacy names are absent by object, so the programme carries one surface and one rollback.",
      "code": "S14-B1",
      "created_at": "2026-11-30T08:40:11.780817+00:00",
      "id": "01a22b9c-9618-711d-8996-de418e936dc5",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S14-cutover.md#1"
        ]
      },
      "meta": {
        "owner": "the SRO (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One live service replaces a three-service legacy chain",
      "updated_at": "2026-11-30T08:40:11.780817+00:00",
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
      "baseline_ref": "01a22b9c-a430-7509-81d8-42714d4fe5f2",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S14-667686",
      "created_at": "2026-11-30T08:41:44.624144+00:00",
      "id": "01a22b9e-01cb-783f-a37a-2c7c9a667686",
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
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S14",
      "updated_at": "2026-11-30T08:41:52.584673+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
