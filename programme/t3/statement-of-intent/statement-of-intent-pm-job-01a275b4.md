---
document_id: "01a275b4-5f5b-7246-ab68-7270eab18c43"
version: 1
title: "Statement Of Intent — PM job"
project: "T3"
unit: "artefact:T3:statement-of-intent:044afd69d908b593"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:47.584852+00:00"
---

# Statement Of Intent — PM job

## Intended use

The statement of intent records the intended use of the work as follows: T3 builds the PM job: charter, WBS, baseline, staffing, gate routing and closure. It is the only job that may create or close a project, and it routes the gates it does not decide. The statement is recorded in `architecture.json#/contracts` as contract `01a23f96-a892-7dbd-ad37-7e342ee1e5f6` (titled "Statement of Intent — T3", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d33-7915-8833-75f4dc31cc07`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:46:12.157799+00:00`.

## Ownership

The statement records ownership as follows: T3 is the owning V2 delivery project; the PM is an ordinary job in the catalogue whose authority is the §6.7 matrix as data, and it may never approve its own gates or change an approved baseline without a change request. The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:46:07.753927+00:00` and updated at `2026-12-04T05:46:12.157799+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-fc5c-7eaa-9ccd-13ed3d116d87`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:46:12.157799+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T3 builds the PM job: charter, WBS, baseline, staffing, gate routing and closure. It is the only job that may create or close a project, and it routes the gates it does not decide.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T3 gate: the PM runs a request end to end; it cannot approve its own gate; a baseline change requires a change request.",
        "Ownership": "T3 is the owning V2 delivery project; the PM is an ordinary job in the catalogue whose authority is the \u00a76.7 matrix as data, and it may never approve its own gates or change an approved baseline without a change request."
      },
      "created_at": "2026-12-04T05:46:07.753927+00:00",
      "enacting_actions": [],
      "id": "01a23f96-a892-7dbd-ad37-7e342ee1e5f6",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T3",
      "updated_at": "2026-12-04T05:46:12.157799+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/SPEC_V2.md` §12 T3 gate: the PM runs a request end to end; it cannot approve its own gate; a baseline change requires a change request. The statement is the Phase `a` contract `01a23f96-a892-7dbd-ad37-7e342ee1e5f6` for project `01a1d039-0d33-7915-8833-75f4dc31cc07`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:46:12.157799+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
