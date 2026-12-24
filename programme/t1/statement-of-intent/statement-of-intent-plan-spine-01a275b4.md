---
document_id: "01a275b4-353e-74c5-918f-f4326b84d42b"
version: 1
title: "Statement Of Intent — Plan spine"
project: "T1"
unit: "artefact:T1:statement-of-intent:ccc72c3ae68dbadf"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:30.728507+00:00"
---

# Statement Of Intent — Plan spine

## Intended use

The statement of intent records the intended use of the work as follows: T1 builds the plan spine: `wbs_node`, `project_baseline`, `project_register_item`, `project_dependency`, programme `shared_config` and cadence, plus `programme_tranche`, `benefit_profile`, `benefit_link`, the programme-definition kinds, project types and the DoD. It turns the work hierarchy into typed rows. The statement is recorded in `architecture.json#/contracts` as contract `01a23f95-56ae-7ea5-86ef-9c41f936b130` (titled "Statement of Intent — T1", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d32-7c81-8365-371217d16ef7`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:44:45.593607+00:00`.

## Ownership

The statement records ownership as follows: T1 is the owning V2 delivery project; the PM job owns project creation, baselines and gates, the BCM owns each benefit and the SRO is accountable for the coherent capability and its benefits, and the programme board is the SRO's decision forum. The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:44:41.260498+00:00` and updated at `2026-12-04T05:44:45.593607+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-e8d4-7546-b5fe-ba70f9b9f1a9`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:44:45.593607+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T1 builds the plan spine: `wbs_node`, `project_baseline`, `project_register_item`, `project_dependency`, programme `shared_config` and cadence, plus `programme_tranche`, `benefit_profile`, `benefit_link`, the programme-definition kinds, project types and the DoD. It turns the work hierarchy into typed rows.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T1 gate: one project with a baseline, a change request and a refused self-approval; WSJF recomputes from its four typed inputs; the portfolio view lists the in-flight set; a dependency cycle is refused; a benefit profile without baseline, target, method or owner is refused; a benefit-map edge names all five levels (output \u2192 capability \u2192 operational outcome \u2192 benefit/disbenefit \u2192 strategic objective).",
        "Ownership": "T1 is the owning V2 delivery project; the PM job owns project creation, baselines and gates, the BCM owns each benefit and the SRO is accountable for the coherent capability and its benefits, and the programme board is the SRO's decision forum."
      },
      "created_at": "2026-12-04T05:44:41.260498+00:00",
      "enacting_actions": [],
      "id": "01a23f95-56ae-7ea5-86ef-9c41f936b130",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T1",
      "updated_at": "2026-12-04T05:44:45.593607+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/SPEC_V2.md` §12 T1 gate: one project with a baseline, a change request and a refused self-approval; WSJF recomputes from its four typed inputs; the portfolio view lists the in-flight set; a dependency cycle is refused; a benefit profile without baseline, target, method or owner is refused; a benefit-map edge names all five levels (output → capability → operational outcome → benefit/disbenefit → strategic objective). The statement is the Phase `a` contract `01a23f95-56ae-7ea5-86ef-9c41f936b130` for project `01a1d039-0d32-7c81-8365-371217d16ef7`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:44:45.593607+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
