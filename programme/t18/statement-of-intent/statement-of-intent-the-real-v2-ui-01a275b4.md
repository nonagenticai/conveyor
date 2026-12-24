---
document_id: "01a275b4-5815-702d-a0bf-1a017c4b4fbd"
version: 1
title: "Statement Of Intent — The real V2 UI"
project: "T18"
unit: "artefact:T18:statement-of-intent:e0b62ac8f7c67efa"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:34.908127+00:00"
---

# Statement Of Intent — The real V2 UI

## Intended use

The statement of intent records the intended use of the work as follows: T18 builds the real V2 UI: every V2 destination is a route in `apps/web` with its screen module, read/write contract, honest empty, partial, error and denied states and a Playwright spec, under one shell and navigation, including the L1–L4 delivery view. The design pack remains only the public programme site and the reviewed design reference. The statement is recorded in `architecture.json#/contracts` as contract `01a23f96-1f16-7c21-a69c-1d6228f57280` (titled "Statement of Intent — T18", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a20c80-b734-748a-b299-879ea19be681`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:45:37.127977+00:00`.

## Ownership

The statement records ownership as follows: T18 is the owning V2 delivery project; the real UI is the app (D64), no production screen renders a fixture, and the coverage instrument resolves a destination against the real route and its named spec (D65). The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:45:32.554377+00:00` and updated at `2026-12-04T05:45:37.127977+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-f51f-72b3-835d-2c0639e364bd`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:45:37.127977+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T18 builds the real V2 UI: every V2 destination is a route in `apps/web` with its screen module, read/write contract, honest empty, partial, error and denied states and a Playwright spec, under one shell and navigation, including the L1\u2013L4 delivery view. The design pack remains only the public programme site and the reviewed design reference.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T18 gate: a signed-in tenant drives portfolio \u2192 programme \u2192 project \u2192 work package (with its \u00a75.8 story, scenarios, INVEST and DoD), organisation \u2192 release \u2192 binding, procedures intake \u2192 publish, tools call \u2192 ledger, improve \u2192 kata \u2192 adoption, operations incident \u2192 postmortem, and the ADM phase rail; every destination's spec asserts empty, error, happy and one refusal; the V2 coverage record (`scripts/build-v2-coverage.py`) reports `exists` only from a real route plus spec; no production screen renders a fixture.",
        "Ownership": "T18 is the owning V2 delivery project; the real UI is the app (D64), no production screen renders a fixture, and the coverage instrument resolves a destination against the real route and its named spec (D65)."
      },
      "created_at": "2026-12-04T05:45:32.554377+00:00",
      "enacting_actions": [],
      "id": "01a23f96-1f16-7c21-a69c-1d6228f57280",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T18",
      "updated_at": "2026-12-04T05:45:37.127977+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/SPEC_V2.md` §12 T18 gate: a signed-in tenant drives portfolio → programme → project → work package (with its §5.8 story, scenarios, INVEST and DoD), organisation → release → binding, procedures intake → publish, tools call → ledger, improve → kata → adoption, operations incident → postmortem, and the ADM phase rail; every destination's spec asserts empty, error, happy and one refusal; the V2 coverage record (`scripts/build-v2-coverage.py`) reports `exists` only from a real route plus spec; no production screen renders a fixture. The statement is the Phase `a` contract `01a23f96-1f16-7c21-a69c-1d6228f57280` for project `01a20c80-b734-748a-b299-879ea19be681`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:45:37.127977+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
