# Statement Of Intent — Publish the SPEC_V2 studio design pack, live

## Intended use

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
