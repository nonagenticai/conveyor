---
document_id: "01a275b3-d293-77c7-9ff6-20905d16b5fe"
version: 1
title: "Statement Of Intent — Publish the SPEC_V2 studio design pack, live"
project: "DESIGN-PUBLISH"
unit: "artefact:DESIGN-PUBLISH:statement-of-intent:5c372d3d7617e844"
category: "statement-of-intent"
published_at: "2026-12-14T18:01:44.502241+00:00"
---

# Statement Of Intent — Publish the SPEC_V2 studio design pack, live

## Intended use

The studio design pack is the public programme site at https://conveyor.nonagentic.ai/design/ and the reviewed design reference: it shows V1-implemented surfaces, V2 destinations marked V2 · PROPOSED until live, and legacy study surfaces, so reviewers can walk portfolio → plan, organisation → jobs → binding → run, procedures → authoring, and operations. Its signed-in console is the operator surface over the same pack and API, while the offline studio remains a no-build, no-account study.

This statement is recorded on the live `statement_of_intent` contract `01a23f92-1c67-7c9b-bb7a-bdd3c16da97d` titled "Statement of Intent — DESIGN-PUBLISH" at phase `a`, version 2, for project `01a1d039-0d39-7414-b43c-450de170ffe1`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:41:13.963156+00:00; the record was created at 2026-12-04T05:41:09.733658+00:00 and last updated at 2026-12-04T05:41:13.963156+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-b7b0-72e5-aaf1-0db08fa93916`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-b7b0-72e5-aaf1-0db08fa93916`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:41:13.963156+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "The studio design pack is the public programme site at https://conveyor.nonagentic.ai/design/ and the reviewed design reference: it shows V1-implemented surfaces, V2 destinations marked V2 \u00b7 PROPOSED until live, and legacy study surfaces, so reviewers can walk portfolio \u2192 plan, organisation \u2192 jobs \u2192 binding \u2192 run, procedures \u2192 authoring, and operations. Its signed-in console is the operator surface over the same pack and API, while the offline studio remains a no-build, no-account study.",
        "Measures of effectiveness": "Six headless Chrome passes must stay green: `docs/design/scripts/check-studio.cjs` (233 checks), `check-learning.cjs` (139), `check-v2.cjs` (180), `check-workbench.cjs` (119), `check-architecture.cjs` (146) and `check-data.cjs`; each V2 destination and workbench surface is checked at 1440, 1024 and 390 px with no runtime errors, failed assets or external page requests. `docs/design/scripts/check-console.cjs` asserts the signed-out pack makes zero API requests, the signed-in pack sends intake/move/comment/claim/release, and 401/412 are rendered; `check-data.cjs` verifies the manifest schema, every file's SHA-256 and byte length, secret-metadata-only, no emails or credential-shaped strings, and that `studio.html` loads the snapshot before `v2.js`. JavaScript syntax, local asset resolution and `git diff --check` are part of the final gate.",
        "Ownership": "The DESIGN-PUBLISH programme project owns the pack; it is served from the conveyor app image, and publication goes through `publish.design`, which builds the pack and opens a pull request that the console never merges. Every screen states its V1, V2-proposed or legacy status, and the pack adds no action, table or event."
      },
      "created_at": "2026-12-04T05:41:09.733658+00:00",
      "enacting_actions": [],
      "id": "01a23f92-1c67-7c9b-bb7a-bdd3c16da97d",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7414-b43c-450de170ffe1",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 DESIGN-PUBLISH",
      "updated_at": "2026-12-04T05:41:13.963156+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

The DESIGN-PUBLISH programme project owns the pack; it is served from the conveyor app image, and publication goes through `publish.design`, which builds the pack and opens a pull request that the console never merges. Every screen states its V1, V2-proposed or legacy status, and the pack adds no action, table or event.

Ownership of this intent is recorded against contract `01a23f92-1c67-7c9b-bb7a-bdd3c16da97d` ("Statement of Intent — DESIGN-PUBLISH", status `live`, phase `a`, version 2, project `01a1d039-0d39-7414-b43c-450de170ffe1`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:41:13.963156+00:00; the record was created at 2026-12-04T05:41:09.733658+00:00 and updated at 2026-12-04T05:41:13.963156+00:00. The live meta gate for this record is `01a26900-b7b0-72e5-aaf1-0db08fa93916`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:41:13.963156+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "The studio design pack is the public programme site at https://conveyor.nonagentic.ai/design/ and the reviewed design reference: it shows V1-implemented surfaces, V2 destinations marked V2 \u00b7 PROPOSED until live, and legacy study surfaces, so reviewers can walk portfolio \u2192 plan, organisation \u2192 jobs \u2192 binding \u2192 run, procedures \u2192 authoring, and operations. Its signed-in console is the operator surface over the same pack and API, while the offline studio remains a no-build, no-account study.",
        "Measures of effectiveness": "Six headless Chrome passes must stay green: `docs/design/scripts/check-studio.cjs` (233 checks), `check-learning.cjs` (139), `check-v2.cjs` (180), `check-workbench.cjs` (119), `check-architecture.cjs` (146) and `check-data.cjs`; each V2 destination and workbench surface is checked at 1440, 1024 and 390 px with no runtime errors, failed assets or external page requests. `docs/design/scripts/check-console.cjs` asserts the signed-out pack makes zero API requests, the signed-in pack sends intake/move/comment/claim/release, and 401/412 are rendered; `check-data.cjs` verifies the manifest schema, every file's SHA-256 and byte length, secret-metadata-only, no emails or credential-shaped strings, and that `studio.html` loads the snapshot before `v2.js`. JavaScript syntax, local asset resolution and `git diff --check` are part of the final gate.",
        "Ownership": "The DESIGN-PUBLISH programme project owns the pack; it is served from the conveyor app image, and publication goes through `publish.design`, which builds the pack and opens a pull request that the console never merges. Every screen states its V1, V2-proposed or legacy status, and the pack adds no action, table or event."
      },
      "created_at": "2026-12-04T05:41:09.733658+00:00",
      "enacting_actions": [],
      "id": "01a23f92-1c67-7c9b-bb7a-bdd3c16da97d",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7414-b43c-450de170ffe1",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 DESIGN-PUBLISH",
      "updated_at": "2026-12-04T05:41:13.963156+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

Six headless Chrome passes must stay green: `docs/design/scripts/check-studio.cjs` (233 checks), `check-learning.cjs` (139), `check-v2.cjs` (180), `check-workbench.cjs` (119), `check-architecture.cjs` (146) and `check-data.cjs`; each V2 destination and workbench surface is checked at 1440, 1024 and 390 px with no runtime errors, failed assets or external page requests. `docs/design/scripts/check-console.cjs` asserts the signed-out pack makes zero API requests, the signed-in pack sends intake/move/comment/claim/release, and 401/412 are rendered; `check-data.cjs` verifies the manifest schema, every file's SHA-256 and byte length, secret-metadata-only, no emails or credential-shaped strings, and that `studio.html` loads the snapshot before `v2.js`. JavaScript syntax, local asset resolution and `git diff --check` are part of the final gate.

These measures are attached to the same contract `01a23f92-1c67-7c9b-bb7a-bdd3c16da97d` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-b7b0-72e5-aaf1-0db08fa93916`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:41:13.963156+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "The studio design pack is the public programme site at https://conveyor.nonagentic.ai/design/ and the reviewed design reference: it shows V1-implemented surfaces, V2 destinations marked V2 \u00b7 PROPOSED until live, and legacy study surfaces, so reviewers can walk portfolio \u2192 plan, organisation \u2192 jobs \u2192 binding \u2192 run, procedures \u2192 authoring, and operations. Its signed-in console is the operator surface over the same pack and API, while the offline studio remains a no-build, no-account study.",
        "Measures of effectiveness": "Six headless Chrome passes must stay green: `docs/design/scripts/check-studio.cjs` (233 checks), `check-learning.cjs` (139), `check-v2.cjs` (180), `check-workbench.cjs` (119), `check-architecture.cjs` (146) and `check-data.cjs`; each V2 destination and workbench surface is checked at 1440, 1024 and 390 px with no runtime errors, failed assets or external page requests. `docs/design/scripts/check-console.cjs` asserts the signed-out pack makes zero API requests, the signed-in pack sends intake/move/comment/claim/release, and 401/412 are rendered; `check-data.cjs` verifies the manifest schema, every file's SHA-256 and byte length, secret-metadata-only, no emails or credential-shaped strings, and that `studio.html` loads the snapshot before `v2.js`. JavaScript syntax, local asset resolution and `git diff --check` are part of the final gate.",
        "Ownership": "The DESIGN-PUBLISH programme project owns the pack; it is served from the conveyor app image, and publication goes through `publish.design`, which builds the pack and opens a pull request that the console never merges. Every screen states its V1, V2-proposed or legacy status, and the pack adds no action, table or event."
      },
      "created_at": "2026-12-04T05:41:09.733658+00:00",
      "enacting_actions": [],
      "id": "01a23f92-1c67-7c9b-bb7a-bdd3c16da97d",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7414-b43c-450de170ffe1",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 DESIGN-PUBLISH",
      "updated_at": "2026-12-04T05:41:13.963156+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
