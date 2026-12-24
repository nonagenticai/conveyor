---
document_id: "01a275b4-41f8-776a-84d2-5e5122a73abb"
version: 1
title: "Statement Of Intent — Estate toolkits"
project: "T14"
unit: "artefact:T14:statement-of-intent:d7c140ec6a48452b"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:34.318525+00:00"
---

# Statement Of Intent — Estate toolkits

## Intended use

The statement of intent records the intended use of the work as follows: T14 imports the estate toolkit wave over the live services: the coding fleet, strata, billing and licence reads, webscraper, media_discovery, scientific_processor, lean4_prover, video-compiler, the w2v orchestrator and ops read tools; `evidence_review`, `discovery` :8807 and the planned AHTAPol services enter as `draft`. Each published toolkit gives jobs a closed, effect-classed operation through the broker. The statement is recorded in `architecture.json#/contracts` as contract `01a23f95-be06-7c0f-bbdf-c491e2307471` (titled "Statement of Intent — T14", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d37-7896-adfb-fa7bd2279dfd`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:45:11.876477+00:00`.

## Ownership

The statement records ownership as follows: T14 is the owning V2 delivery project; each service has one toolkit owner, a planned tool cannot be called until its slice deploys it and a probe passes, and the broker is the one call path. The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:45:07.716334+00:00` and updated at `2026-12-04T05:45:11.876477+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-ef39-734e-91ae-47620e40eb80`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:45:11.876477+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T14 imports the estate toolkit wave over the live services: the coding fleet, strata, billing and licence reads, webscraper, media_discovery, scientific_processor, lean4_prover, video-compiler, the w2v orchestrator and ops read tools; `evidence_review`, `discovery` :8807 and the planned AHTAPol services enter as `draft`. Each published toolkit gives jobs a closed, effect-classed operation through the broker.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T14 gate: each published toolkit has a probe and one live call; `scientific_processor` is scaled up for its probe and one live call and then scaled back; a zero-use report exists; a backend outage unbinds new runs and in-flight runs finish.",
        "Ownership": "T14 is the owning V2 delivery project; each service has one toolkit owner, a planned tool cannot be called until its slice deploys it and a probe passes, and the broker is the one call path."
      },
      "created_at": "2026-12-04T05:45:07.716334+00:00",
      "enacting_actions": [],
      "id": "01a23f95-be06-7c0f-bbdf-c491e2307471",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T14",
      "updated_at": "2026-12-04T05:45:11.876477+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/SPEC_V2.md` §12 T14 gate: each published toolkit has a probe and one live call; `scientific_processor` is scaled up for its probe and one live call and then scaled back; a zero-use report exists; a backend outage unbinds new runs and in-flight runs finish. The statement is the Phase `a` contract `01a23f95-be06-7c0f-bbdf-c491e2307471` for project `01a1d039-0d37-7896-adfb-fa7bd2279dfd`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:45:11.876477+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
