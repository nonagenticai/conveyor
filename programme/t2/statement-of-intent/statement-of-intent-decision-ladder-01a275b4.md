---
document_id: "01a275b4-5e6a-74ad-9f19-b20999de1f07"
version: 1
title: "Statement Of Intent — Decision ladder"
project: "T2"
unit: "artefact:T2:statement-of-intent:3837c45f8a1520b4"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:47.190872+00:00"
---

# Statement Of Intent — Decision ladder

## Intended use

The statement of intent records the intended use of the work as follows: T2 builds the decision ladder: `decision`/`decision_option`/`decision_policy`/`decision_policy_refinement`, `laya_inference_config`, the laya client, policy evaluation and the generation split. It keeps rule → laya → generation → human, with every decision recorded and reproducible. The statement is recorded in `architecture.json#/contracts` as contract `01a23f96-86f6-77cc-a589-8dc6afc9525d` (titled "Statement of Intent — T2", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d33-7282-b7b0-6dde32c38ab1`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:46:03.325118+00:00`.

## Ownership

The statement records ownership as follows: T2 is the owning V2 delivery project. The conveyor owns every decision it evaluates; a generated draft has no path to a card transition; tenant refinements and laya configurations are versioned and gated, and every decision pins the versions it used (D51). The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:45:59.156007+00:00` and updated at `2026-12-04T05:46:03.325118+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-faac-71d4-8958-d6018c5680cc`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:46:03.325118+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T2 builds the decision ladder: `decision`/`decision_option`/`decision_policy`/`decision_policy_refinement`, `laya_inference_config`, the laya client, policy evaluation and the generation split. It keeps rule \u2192 laya \u2192 generation \u2192 human, with every decision recorded and reproducible.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T2 gate: a rule, a laya decision and a human decision produce the same audit shape; a tenant refinement changes a threshold without a code change; every decision pins the refinement and laya config versions; a generated draft cannot transition a card.",
        "Ownership": "T2 is the owning V2 delivery project. The conveyor owns every decision it evaluates; a generated draft has no path to a card transition; tenant refinements and laya configurations are versioned and gated, and every decision pins the versions it used (D51)."
      },
      "created_at": "2026-12-04T05:45:59.156007+00:00",
      "enacting_actions": [],
      "id": "01a23f96-86f6-77cc-a589-8dc6afc9525d",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d33-7282-b7b0-6dde32c38ab1",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T2",
      "updated_at": "2026-12-04T05:46:03.325118+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/SPEC_V2.md` §12 T2 gate: a rule, a laya decision and a human decision produce the same audit shape; a tenant refinement changes a threshold without a code change; every decision pins the refinement and laya config versions; a generated draft cannot transition a card. The statement is the Phase `a` contract `01a23f96-86f6-77cc-a589-8dc6afc9525d` for project `01a1d039-0d33-7282-b7b0-6dde32c38ab1`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:46:03.325118+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
