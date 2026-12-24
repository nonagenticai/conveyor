---
document_id: "01a275b4-5624-721c-b16d-564e52aee1c9"
version: 1
title: "Statement Of Intent — Tenant asset authoring"
project: "T17"
unit: "artefact:T17:statement-of-intent:8d0d23657d68d813"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:34.830656+00:00"
---

# Statement Of Intent — Tenant asset authoring

## Intended use

The statement of intent records the intended use of the work as follows: T17 generalises the intake pipeline to every tenant asset: chat and documents produce drafts of the organisation, jobs, capabilities, procedures, knowledge packs, project templates, policies and tool requests, through a review queue and a publication gate. Asset creation is dependency-ordered: industry → department → job/capability → procedure → knowledge pack → policies/templates → tools. The statement is recorded in `architecture.json#/contracts` as contract `01a23f95-ff9f-7023-957e-0be810737f0e` (titled "Statement of Intent — T17", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d38-7db1-b685-d76bd4cebf47`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:45:28.412747+00:00`.

## Ownership

The statement records ownership as follows: T17 is the owning V2 delivery project; every output is a draft behind a review gate, the authoring job family is ordinary jobs on the two executors, and a chat message or document can never grant a tool, widen an effect ceiling, approve its own artefact or change an approval policy. The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:45:24.510331+00:00` and updated at `2026-12-04T05:45:28.412747+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-f322-7e37-8518-fd8400f96546`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:45:28.412747+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T17 generalises the intake pipeline to every tenant asset: chat and documents produce drafts of the organisation, jobs, capabilities, procedures, knowledge packs, project templates, policies and tool requests, through a review queue and a publication gate. Asset creation is dependency-ordered: industry \u2192 department \u2192 job/capability \u2192 procedure \u2192 knowledge pack \u2192 policies/templates \u2192 tools.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T17 gate: a tenant supplies a short brief plus documents, and a reviewed catalogue of departments, jobs, procedures and policies is published; no asset can publish itself or widen a tool grant. The instruments are drafts accepted vs rejected, revisions per artefact and time from intake to first published job; an asset no procedure uses is retired (P10).",
        "Ownership": "T17 is the owning V2 delivery project; every output is a draft behind a review gate, the authoring job family is ordinary jobs on the two executors, and a chat message or document can never grant a tool, widen an effect ceiling, approve its own artefact or change an approval policy."
      },
      "created_at": "2026-12-04T05:45:24.510331+00:00",
      "enacting_actions": [],
      "id": "01a23f95-ff9f-7023-957e-0be810737f0e",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T17",
      "updated_at": "2026-12-04T05:45:28.412747+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/SPEC_V2.md` §12 T17 gate: a tenant supplies a short brief plus documents, and a reviewed catalogue of departments, jobs, procedures and policies is published; no asset can publish itself or widen a tool grant. The instruments are drafts accepted vs rejected, revisions per artefact and time from intake to first published job; an asset no procedure uses is retired (P10). The statement is the Phase `a` contract `01a23f95-ff9f-7023-957e-0be810737f0e` for project `01a1d039-0d38-7db1-b685-d76bd4cebf47`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:45:28.412747+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
