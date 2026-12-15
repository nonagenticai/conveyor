# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.compose ==
{
  "body": "# Project WBS \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Work packages\n\nThe deliverable is **the usage inventory and its evidence record** (business value 5, time\ncriticality 5, risk reduction 3, job size 12). Its packages follow the plan's steps 0\u201314:\n\n1. Preflight and output directories; disk and tool check; any miss stops the run.\n2. fr manifest \u2014 `served-spec.lock.json` plus handlers absent from the lock.\n3. RM manifest \u2014 314 decorators paired with paths and the mount prefix.\n4. Planka manifest \u2014 67 OpenAPI paths.\n5. n8n operations \u2014 distinct `(package, resource, operation)` in active workflows, the 348/332\n   census and the four named flows.\n6. Keycloak clients \u2014 the `client` table, clients only, never tokens.\n7. Normalise \u2014 UUID/number segments to `:id`, strip queries, dedupe, sort, assign `P-0001\u2026`.\n8. Loki sample 1 \u2014 24 h per host with a positive control.\n9. Loki sample 2 \u2014 \u226524 h later, same command, new file.\n10. Execution census \u2014 `execution_entity` joined to workflow names.\n11. Row counts \u2014 all 88 fr base tables, the six conveyor tables, RM's catalogue, Planka's census.\n12. Cross-match \u2014 n8n call sites to fr/RM/Planka endpoints, `matched.tsv`.\n13. Classify and write \u2014 `parity/schema.json` and `parity/parity.yaml`.\n14. Acceptance and conflicts \u2014 an acceptance string per `used` row; re-sample B-only rows.\n15. Gate, SUMMARY and sign \u2014 G1\u2013G7, the schema check, the signed hash.\n\n## Acceptance\n\nEvery package's evidence is a file under `parity/evidence/` or a line in `parity/SUMMARY.md`; the\ndeliverable is accepted when the gate G1\u2013G7 and the schema check pass, `SUMMARY.md` carries\n`signed_off: <reviewer> <date> <sha256 parity.yaml>`, and the reviewer has signed that every `used`\nid will be built and every `dropped` id will not. S14 later re-accepts the same list at 100 % of\n`used`.\n\n## Status\n\nDelivered and signed on 2026-11-07/08: 1,300 surfaces \u2014 218 used, 295 rare, 543 unused, 244 dropped.\nThe WBS deliverable is credited to the tranche-0 demo cadence; the project closed on its signed\ninventory and was reopened only for this retrospective record.\n",
  "card_id": null,
  "category": "project-wbs",
  "content_hash": "5c6372a99185e83ec44fe0c806f72e0ebeaa62e08943aeb96862e63ca2144e73",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:09.925746Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-000e-7005-a06d-682efe73ac6f",
  "kind": "document",
  "meta": {
    "category": "project-wbs",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-wbs",
      "claim_id": "output:01a2277f-7fa7-7033-aac0-2fa3965e803c",
      "document_id": "01a2277f-7fa7-7033-aac0-2fa3965e803c",
      "sha256": "5c6372a99185e83ec44fe0c806f72e0ebeaa62e08943aeb96862e63ca2144e73"
    },
    "sha256": "5c6372a99185e83ec44fe0c806f72e0ebeaa62e08943aeb96862e63ca2144e73",
    "size_bytes": 2143
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2143,
  "status": "active",
  "title": "Project WBS \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:09.925746Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Project WBS \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Work packages\n\nThe deliverable is **the usage inventory and its evidence record** (business value 5, time\ncriticality 5, risk reduction 3, job size 12). Its packages follow the plan's steps 0\u201314:\n\n1. Preflight and output directories; disk and tool check; any miss stops the run.\n2. fr manifest \u2014 `served-spec.lock.json` plus handlers absent from the lock.\n3. RM manifest \u2014 314 decorators paired with paths and the mount prefix.\n4. Planka manifest \u2014 67 OpenAPI paths.\n5. n8n operations \u2014 distinct `(package, resource, operation)` in active workflows, the 348/332\n   census and the four named flows.\n6. Keycloak clients \u2014 the `client` table, clients only, never tokens.\n7. Normalise \u2014 UUID/number segments to `:id`, strip queries, dedupe, sort, assign `P-0001\u2026`.\n8. Loki sample 1 \u2014 24 h per host with a positive control.\n9. Loki sample 2 \u2014 \u226524 h later, same command, new file.\n10. Execution census \u2014 `execution_entity` joined to workflow names.\n11. Row counts \u2014 all 88 fr base tables, the six conveyor tables, RM's catalogue, Planka's census.\n12. Cross-match \u2014 n8n call sites to fr/RM/Planka endpoints, `matched.tsv`.\n13. Classify and write \u2014 `parity/schema.json` and `parity/parity.yaml`.\n14. Acceptance and conflicts \u2014 an acceptance string per `used` row; re-sample B-only rows.\n15. Gate, SUMMARY and sign \u2014 G1\u2013G7, the schema check, the signed hash.\n\n## Acceptance\n\nEvery package's evidence is a file under `parity/evidence/` or a line in `parity/SUMMARY.md`; the\ndeliverable is accepted when the gate G1\u2013G7 and the schema check pass, `SUMMARY.md` carries\n`signed_off: <reviewer> <date> <sha256 parity.yaml>`, and the reviewer has signed that every `used`\nid will be built and every `dropped` id will not. S14 later re-accepts the same list at 100 % of\n`used`.\n\n## Status\n\nDelivered and signed on 2026-11-07/08: 1,300 surfaces \u2014 218 used, 295 rare, 543 unused, 244 dropped.\nThe WBS deliverable is credited to the tranche-0 demo cadence; the project closed on its signed\ninventory and was reopened only for this retrospective record.\n",
  "card_id": null,
  "category": "project-wbs",
  "content_hash": "5c6372a99185e83ec44fe0c806f72e0ebeaa62e08943aeb96862e63ca2144e73",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:09.925746Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-000e-7005-a06d-682efe73ac6f",
  "kind": "document",
  "meta": {
    "category": "project-wbs",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-wbs",
      "claim_id": "output:01a2277f-7fa7-7033-aac0-2fa3965e803c",
      "document_id": "01a2277f-7fa7-7033-aac0-2fa3965e803c",
      "sha256": "5c6372a99185e83ec44fe0c806f72e0ebeaa62e08943aeb96862e63ca2144e73"
    },
    "sha256": "5c6372a99185e83ec44fe0c806f72e0ebeaa62e08943aeb96862e63ca2144e73",
    "size_bytes": 2143
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2143,
  "status": "active",
  "title": "Project WBS \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:09.925746Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Current state\n\nThe estate had four overlapping surfaces with no single record of use. The served sets were\nmeasurable but the usage was not: fr's `served-spec.lock.json` (785 operations / 616 paths) proves\nwhat exists, not what is called; RM's 314 decorators and Planka's 67 paths are the same class of\nevidence; n8n's active workflows prove which operations a live flow reaches. Counts prove a table is\nreal and nothing about route use, and Planka's five test cards prove nothing at all.\n\n## Options considered\n\n1. **Port the full surface.** Rejected: it rebuilds operations with zero usage, against D2/R5\n   (zero-usage surface is dropped, not ported) and against the owner's scope decisions D12/D14.\n2. **Port only what the served specs declare.** Rejected: it drops handlers that are reachable and\n   called but absent from the spec \u2014 fr's route files carry handlers outside the lock.\n3. **Measure from durable and sampled evidence and publish one signed inventory (chosen).** Every\n   surface is classified `used`, `rare`, `unused` or `dropped` with its evidence class; a `used` row\n   needs class A, or repeated class B; `dropped` rows carry a decision or replacement.\n\n## Risks\n\n- A sample that misses a quarterly caller silently drops a used operation. Mitigation: A-class\n  evidence alone makes `used`; B-only `used` rows are re-sampled and demoted if they do not repeat;\n  every Loki zero needs a positive control, else the row is `query_failed`, never `unused`.\n- A decision-dropped surface may still receive live traffic after sign-off. The risk row records it\n  and the acceptance chain names the caller to retire.\n- The inventory is a dated record: the 2026-11-07/08 windows cannot be re-measured.\n\n## Dependency map\n\n- **Upstream:** fr (served spec + live OpenAPI), RM (routers + mount map), Planka (openapi + DB),\n  n8n (workflow nodes + `execution_entity`), Loki (istio-proxy samples), Keycloak (clients).\n- **Downstream:** every later slice consumes `parity_ids` from `parity/parity.yaml`; S12 consumes the\n  UI boundary; S14's cutover gates on 100 % of `used` and on no `dropped` id being built.\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "35792317c0a3369a25a566095f83205cbbb7b66939846e2a1e3e14177af9cf84",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:09.866919Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758d-ffca-7230-b62e-38e8f00051cd",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a2277f-5c85-76fc-aa6c-ba3f8d354498",
      "document_id": "01a2277f-5c85-76fc-aa6c-ba3f8d354498",
      "sha256": "35792317c0a3369a25a566095f83205cbbb7b66939846e2a1e3e14177af9cf84"
    },
    "sha256": "35792317c0a3369a25a566095f83205cbbb7b66939846e2a1e3e14177af9cf84",
    "size_bytes": 2197
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2197,
  "status": "active",
  "title": "Architecture analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:09.866919Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Current state\n\nThe estate had four overlapping surfaces with no single record of use. The served sets were\nmeasurable but the usage was not: fr's `served-spec.lock.json` (785 operations / 616 paths) proves\nwhat exists, not what is called; RM's 314 decorators and Planka's 67 paths are the same class of\nevidence; n8n's active workflows prove which operations a live flow reaches. Counts prove a table is\nreal and nothing about route use, and Planka's five test cards prove nothing at all.\n\n## Options considered\n\n1. **Port the full surface.** Rejected: it rebuilds operations with zero usage, against D2/R5\n   (zero-usage surface is dropped, not ported) and against the owner's scope decisions D12/D14.\n2. **Port only what the served specs declare.** Rejected: it drops handlers that are reachable and\n   called but absent from the spec \u2014 fr's route files carry handlers outside the lock.\n3. **Measure from durable and sampled evidence and publish one signed inventory (chosen).** Every\n   surface is classified `used`, `rare`, `unused` or `dropped` with its evidence class; a `used` row\n   needs class A, or repeated class B; `dropped` rows carry a decision or replacement.\n\n## Risks\n\n- A sample that misses a quarterly caller silently drops a used operation. Mitigation: A-class\n  evidence alone makes `used`; B-only `used` rows are re-sampled and demoted if they do not repeat;\n  every Loki zero needs a positive control, else the row is `query_failed`, never `unused`.\n- A decision-dropped surface may still receive live traffic after sign-off. The risk row records it\n  and the acceptance chain names the caller to retire.\n- The inventory is a dated record: the 2026-11-07/08 windows cannot be re-measured.\n\n## Dependency map\n\n- **Upstream:** fr (served spec + live OpenAPI), RM (routers + mount map), Planka (openapi + DB),\n  n8n (workflow nodes + `execution_entity`), Loki (istio-proxy samples), Keycloak (clients).\n- **Downstream:** every later slice consumes `parity_ids` from `parity/parity.yaml`; S12 consumes the\n  UI boundary; S14's cutover gates on 100 % of `used` and on no `dropped` id being built.\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "35792317c0a3369a25a566095f83205cbbb7b66939846e2a1e3e14177af9cf84",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:09.866919Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758d-ffca-7230-b62e-38e8f00051cd",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a2277f-5c85-76fc-aa6c-ba3f8d354498",
      "document_id": "01a2277f-5c85-76fc-aa6c-ba3f8d354498",
      "sha256": "35792317c0a3369a25a566095f83205cbbb7b66939846e2a1e3e14177af9cf84"
    },
    "sha256": "35792317c0a3369a25a566095f83205cbbb7b66939846e2a1e3e14177af9cf84",
    "size_bytes": 2197
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2197,
  "status": "active",
  "title": "Architecture analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:09.866919Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Business capability map \u2014 usage inventory\n\n## Metadata\n\nRetrospective diagram for S00, authored 2026-11-26 from the slice plan and the rework note. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nSeven capabilities. Surface enumeration turns four application sets into one manifest union. Call-site attribution lets a reachable caller make a surface used without traffic. Traffic measurement reads two adjacent 24-hour Loki windows, each with a positive control. Identity allocates P-NNNN once. Classification applies the precedence to 1,300 rows and yields 218 used, 295 rare, 543 unused and 244 dropped. Gate and sign-off bind the result to a hash and a reviewer. Residual honesty records that the samples are dated and a re-measurement is not recoverable.\n\n## Links\n\nThis artefact carries two typed edges: Solution concept \u2014 usage inventory and Requirements catalog \u2014 usage inventory, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the capabilities the inventory exercises and the evidence each leaves behind. Scope: enumeration, attribution, traffic measurement, identity, classification, sign-off and residual honesty. It is retrospective and dated 2026-11-26; it records the capabilities as delivered at the 2026-11-08 sign-off and does not upgrade the dated samples into a live measurement.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "3c8d2fe5f2a323fde632cf7faa3a87659fcfca0ac75c4da696f871b023da14c6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.302557Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-0125-77fe-9d47-2744c52484fd",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-db68-7435-8ece-ff92aae72d82",
      "document_id": "01a22776-db68-7435-8ece-ff92aae72d82",
      "sha256": "3c8d2fe5f2a323fde632cf7faa3a87659fcfca0ac75c4da696f871b023da14c6"
    },
    "sha256": "3c8d2fe5f2a323fde632cf7faa3a87659fcfca0ac75c4da696f871b023da14c6",
    "size_bytes": 1529
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1529,
  "status": "active",
  "title": "Business capability map \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:10.302557Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Business capability map \u2014 usage inventory\n\n## Metadata\n\nRetrospective diagram for S00, authored 2026-11-26 from the slice plan and the rework note. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nSeven capabilities. Surface enumeration turns four application sets into one manifest union. Call-site attribution lets a reachable caller make a surface used without traffic. Traffic measurement reads two adjacent 24-hour Loki windows, each with a positive control. Identity allocates P-NNNN once. Classification applies the precedence to 1,300 rows and yields 218 used, 295 rare, 543 unused and 244 dropped. Gate and sign-off bind the result to a hash and a reviewer. Residual honesty records that the samples are dated and a re-measurement is not recoverable.\n\n## Links\n\nThis artefact carries two typed edges: Solution concept \u2014 usage inventory and Requirements catalog \u2014 usage inventory, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the capabilities the inventory exercises and the evidence each leaves behind. Scope: enumeration, attribution, traffic measurement, identity, classification, sign-off and residual honesty. It is retrospective and dated 2026-11-26; it records the capabilities as delivered at the 2026-11-08 sign-off and does not upgrade the dated samples into a live measurement.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "3c8d2fe5f2a323fde632cf7faa3a87659fcfca0ac75c4da696f871b023da14c6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.302557Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-0125-77fe-9d47-2744c52484fd",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-db68-7435-8ece-ff92aae72d82",
      "document_id": "01a22776-db68-7435-8ece-ff92aae72d82",
      "sha256": "3c8d2fe5f2a323fde632cf7faa3a87659fcfca0ac75c4da696f871b023da14c6"
    },
    "sha256": "3c8d2fe5f2a323fde632cf7faa3a87659fcfca0ac75c4da696f871b023da14c6",
    "size_bytes": 1529
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1529,
  "status": "active",
  "title": "Business capability map \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:10.302557Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Inception analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Current state\n\nS00 is the measurement slice of the rebuild. At inception the programme held four source systems\nand no inventory of what they serve or what is actually called: fr served 785 operations across 616\npaths, RM declared 314 route decorators, Planka exposed 67 OpenAPI paths and n8n held 348 workflows\n(332 active). Usage evidence was uneven \u2014 n8n's `workflow_entity.nodes` is durable, Loki holds 24 h,\n`execution_entity` holds three days and 470 rows, Planka's database carries five test cards and fr's\n`approvals` table is empty while `conveyor_flow_runs` holds 693 rows. Porting the full surface would\nhave rebuilt operations nothing calls; porting only the served specs would have dropped handlers that\nare called but absent from them.\n\n## Reuse sources\n\nThe inventory reuses, rather than recreates, every surface list: the fr `served-spec.lock.json` plus\nits live OpenAPI, RM's `src/routers` decorators and mount map, Planka's `docs/openapi.json`, and the\nn8n workflow nodes. Its evidence reuses the durable and sampled sources the plan ranks A > B > C > D >\nE and stores the class per row, so a later reader can see why each surface is `used` or `dropped`.\n\n## Build vs reuse\n\nThere was nothing to build: S00 adds no table, action, event or module. The decision was to **reuse\nthe measurement path and publish one signed contract** \u2014 `parity/parity.yaml` with `parity/schema.json`,\nfour per-app surface manifests, and the evidence files. Every later slice consumes the `parity_ids`\nfrom that list instead of keeping a private feature list, and S14 gates on 100 % of `used`.\n\n## Risks\n\n- The measurement window is short: the two Loki samples are 24 h apart and `execution_entity` holds\n  three days, so a quarterly-only caller can read as unused. The plan mitigates this by requiring\n  class A (durable call sites and active n8n nodes) to make `used` on its own, and by re-sampling\n  every B-only `used` row before sign-off.\n- The dated samples cannot be re-measured: the live sources have moved on. The record states the\n  limit rather than hiding it (risk row, 2026-11-26).\n- A `used` id that no later slice builds breaks S14's 100 % gate. The sign-off binds every `used`\n  id to an acceptance string and every `dropped` id to a named decision or replacement.\n",
  "card_id": null,
  "category": "inception-analysis",
  "content_hash": "6c73e0cb659f0f8c7f38b750a4952b87058d125be2b829a6328b685cade9c266",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.221238Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-00d7-7219-8074-5eeb486a6b06",
  "kind": "document",
  "meta": {
    "category": "inception-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "inception-analysis",
      "claim_id": "output:01a2277f-49f6-7733-af17-3c9a22c63483",
      "document_id": "01a2277f-49f6-7733-af17-3c9a22c63483",
      "sha256": "6c73e0cb659f0f8c7f38b750a4952b87058d125be2b829a6328b685cade9c266"
    },
    "sha256": "6c73e0cb659f0f8c7f38b750a4952b87058d125be2b829a6328b685cade9c266",
    "size_bytes": 2358
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2358,
  "status": "active",
  "title": "Inception analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:10.221238Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Inception analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Current state\n\nS00 is the measurement slice of the rebuild. At inception the programme held four source systems\nand no inventory of what they serve or what is actually called: fr served 785 operations across 616\npaths, RM declared 314 route decorators, Planka exposed 67 OpenAPI paths and n8n held 348 workflows\n(332 active). Usage evidence was uneven \u2014 n8n's `workflow_entity.nodes` is durable, Loki holds 24 h,\n`execution_entity` holds three days and 470 rows, Planka's database carries five test cards and fr's\n`approvals` table is empty while `conveyor_flow_runs` holds 693 rows. Porting the full surface would\nhave rebuilt operations nothing calls; porting only the served specs would have dropped handlers that\nare called but absent from them.\n\n## Reuse sources\n\nThe inventory reuses, rather than recreates, every surface list: the fr `served-spec.lock.json` plus\nits live OpenAPI, RM's `src/routers` decorators and mount map, Planka's `docs/openapi.json`, and the\nn8n workflow nodes. Its evidence reuses the durable and sampled sources the plan ranks A > B > C > D >\nE and stores the class per row, so a later reader can see why each surface is `used` or `dropped`.\n\n## Build vs reuse\n\nThere was nothing to build: S00 adds no table, action, event or module. The decision was to **reuse\nthe measurement path and publish one signed contract** \u2014 `parity/parity.yaml` with `parity/schema.json`,\nfour per-app surface manifests, and the evidence files. Every later slice consumes the `parity_ids`\nfrom that list instead of keeping a private feature list, and S14 gates on 100 % of `used`.\n\n## Risks\n\n- The measurement window is short: the two Loki samples are 24 h apart and `execution_entity` holds\n  three days, so a quarterly-only caller can read as unused. The plan mitigates this by requiring\n  class A (durable call sites and active n8n nodes) to make `used` on its own, and by re-sampling\n  every B-only `used` row before sign-off.\n- The dated samples cannot be re-measured: the live sources have moved on. The record states the\n  limit rather than hiding it (risk row, 2026-11-26).\n- A `used` id that no later slice builds breaks S14's 100 % gate. The sign-off binds every `used`\n  id to an acceptance string and every `dropped` id to a named decision or replacement.\n",
  "card_id": null,
  "category": "inception-analysis",
  "content_hash": "6c73e0cb659f0f8c7f38b750a4952b87058d125be2b829a6328b685cade9c266",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.221238Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-00d7-7219-8074-5eeb486a6b06",
  "kind": "document",
  "meta": {
    "category": "inception-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "inception-analysis",
      "claim_id": "output:01a2277f-49f6-7733-af17-3c9a22c63483",
      "document_id": "01a2277f-49f6-7733-af17-3c9a22c63483",
      "sha256": "6c73e0cb659f0f8c7f38b750a4952b87058d125be2b829a6328b685cade9c266"
    },
    "sha256": "6c73e0cb659f0f8c7f38b750a4952b87058d125be2b829a6328b685cade9c266",
    "size_bytes": 2358
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2358,
  "status": "active",
  "title": "Inception analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:10.221238Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture design \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Context and boundary\n\nS00 sits at the boundary between the legacy estate and the rebuild. Inside: every fr served\noperation plus handlers absent from the served spec, all RM routes, all Planka OpenAPI paths, the\ndistinct `(package, resource, operation)` tuples of active n8n workflows, four named flows, and the\nrow counts that evidence them. Outside: coding-*, artifacts, worker_management, inference-router,\nlicenses and billing_service (D12/D14); n8n flows as features (S13 re-authors them);\nprocedure_management's 54 endpoints (one SUMMARY line, D10); UI screens (S12); performance; data\nmigration (D7).\n\n## Aggregates, tables and actions\n\nThe slice adds no table, action or event to the product. Its design is a record shape:\n\n- `parity/parity.yaml` \u2014 one row per surface, nine required keys and no others: `id`, `app`, `area`,\n  `surface`, `source`, `evidence`, `evidence_class`, `acceptance`, `status`.\n- `parity/schema.json` \u2014 the JSON Schema that fixes those keys.\n- `parity/surfaces/{fr,rm,planka,n8n}.txt` and `parity/inventory.tsv` \u2014 the normalised surface lists.\n- `parity/evidence/*` \u2014 two Loki samples 24 h apart, the execution census, the row counts and\n  `matched.tsv`.\n- `parity/SUMMARY.md` \u2014 counts per area \u00d7 status, the gate output and the sign block.\n\n## Decisions\n\n- **D2/R5** \u2014 zero-usage surface is dropped, not ported; the drop is a recorded decision, not a\n  silent omission.\n- **Evidence classes A > B > C > D > E** \u2014 the highest class wins and is stored per row; A alone\n  makes `used`, B needs repetition, C/D/E never do.\n- **One list for the programme** \u2014 later slices cite `parity_ids`; no private feature lists.\n- **D7** \u2014 no data migration; the inventory records, it does not move rows.\n\n## Acceptance\n\nThe executable gate G1\u2013G7 plus the schema check: unique ids; id shape `P-[0-9]{4}`; every `used` row\ncarries a `test:`, `e2e:` or `probe:` acceptance; every surface appears exactly once; the manifests\nreconcile to the row count; two B-class samples exist when any B `used` remains; every `dropped` row\nstarts with `decision:` or `replacement:`; `check-jsonschema` passes. The signed hash of\n`parity/parity.yaml` is recorded in `SUMMARY.md` and the reviewer signs that every `used` id will be\nbuilt and every `dropped` id will not.\n\n## Architecture artefacts\n\nThe seven mandatory Phase A\u2013D artefacts (stakeholder map, driver/goal/objective, requirements\ncatalog, solution concept, business capability map, data entity catalog, technology standards) carry\nthe analysis this design rests on, each an approved row with a published body, and this document is\ntheir index at design level.\n",
  "card_id": null,
  "category": "architecture-design",
  "content_hash": "e07368a973d0bab40ba0ff55bef736b31ba4860a3746dd0ebd59832d1f760095",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.337096Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-014e-751e-9dbb-1f6be3bebac9",
  "kind": "document",
  "meta": {
    "category": "architecture-design",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-design",
      "claim_id": "output:01a2277f-6dac-765c-8f6b-12eb5e69a9ae",
      "document_id": "01a2277f-6dac-765c-8f6b-12eb5e69a9ae",
      "sha256": "e07368a973d0bab40ba0ff55bef736b31ba4860a3746dd0ebd59832d1f760095"
    },
    "sha256": "e07368a973d0bab40ba0ff55bef736b31ba4860a3746dd0ebd59832d1f760095",
    "size_bytes": 2721
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2721,
  "status": "active",
  "title": "Architecture design \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:10.337096Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture design \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Context and boundary\n\nS00 sits at the boundary between the legacy estate and the rebuild. Inside: every fr served\noperation plus handlers absent from the served spec, all RM routes, all Planka OpenAPI paths, the\ndistinct `(package, resource, operation)` tuples of active n8n workflows, four named flows, and the\nrow counts that evidence them. Outside: coding-*, artifacts, worker_management, inference-router,\nlicenses and billing_service (D12/D14); n8n flows as features (S13 re-authors them);\nprocedure_management's 54 endpoints (one SUMMARY line, D10); UI screens (S12); performance; data\nmigration (D7).\n\n## Aggregates, tables and actions\n\nThe slice adds no table, action or event to the product. Its design is a record shape:\n\n- `parity/parity.yaml` \u2014 one row per surface, nine required keys and no others: `id`, `app`, `area`,\n  `surface`, `source`, `evidence`, `evidence_class`, `acceptance`, `status`.\n- `parity/schema.json` \u2014 the JSON Schema that fixes those keys.\n- `parity/surfaces/{fr,rm,planka,n8n}.txt` and `parity/inventory.tsv` \u2014 the normalised surface lists.\n- `parity/evidence/*` \u2014 two Loki samples 24 h apart, the execution census, the row counts and\n  `matched.tsv`.\n- `parity/SUMMARY.md` \u2014 counts per area \u00d7 status, the gate output and the sign block.\n\n## Decisions\n\n- **D2/R5** \u2014 zero-usage surface is dropped, not ported; the drop is a recorded decision, not a\n  silent omission.\n- **Evidence classes A > B > C > D > E** \u2014 the highest class wins and is stored per row; A alone\n  makes `used`, B needs repetition, C/D/E never do.\n- **One list for the programme** \u2014 later slices cite `parity_ids`; no private feature lists.\n- **D7** \u2014 no data migration; the inventory records, it does not move rows.\n\n## Acceptance\n\nThe executable gate G1\u2013G7 plus the schema check: unique ids; id shape `P-[0-9]{4}`; every `used` row\ncarries a `test:`, `e2e:` or `probe:` acceptance; every surface appears exactly once; the manifests\nreconcile to the row count; two B-class samples exist when any B `used` remains; every `dropped` row\nstarts with `decision:` or `replacement:`; `check-jsonschema` passes. The signed hash of\n`parity/parity.yaml` is recorded in `SUMMARY.md` and the reviewer signs that every `used` id will be\nbuilt and every `dropped` id will not.\n\n## Architecture artefacts\n\nThe seven mandatory Phase A\u2013D artefacts (stakeholder map, driver/goal/objective, requirements\ncatalog, solution concept, business capability map, data entity catalog, technology standards) carry\nthe analysis this design rests on, each an approved row with a published body, and this document is\ntheir index at design level.\n",
  "card_id": null,
  "category": "architecture-design",
  "content_hash": "e07368a973d0bab40ba0ff55bef736b31ba4860a3746dd0ebd59832d1f760095",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.337096Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-014e-751e-9dbb-1f6be3bebac9",
  "kind": "document",
  "meta": {
    "category": "architecture-design",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-design",
      "claim_id": "output:01a2277f-6dac-765c-8f6b-12eb5e69a9ae",
      "document_id": "01a2277f-6dac-765c-8f6b-12eb5e69a9ae",
      "sha256": "e07368a973d0bab40ba0ff55bef736b31ba4860a3746dd0ebd59832d1f760095"
    },
    "sha256": "e07368a973d0bab40ba0ff55bef736b31ba4860a3746dd0ebd59832d1f760095",
    "size_bytes": 2721
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2721,
  "status": "active",
  "title": "Architecture design \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:10.337096Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Data entity catalog \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nNine entities. The parity row is the contract's unit and carries exactly nine fields. The manifests hold the raw surface per application. matched.tsv joins an operation to an endpoint as evidence only, never as identity. Two Loki samples hold the traffic record with a positive control each. The execution census is bounded to 72 hours and 470 rows. The table counts cover 88 fr base tables, 57 RM domain tables and 33 Planka domain tables, with the migration tables named beside them. The Keycloak client row supplies client evidence without tokens. The SUMMARY hash binds the whole record.\n\n## Links\n\nThis artefact carries two typed edges: Business capability map \u2014 usage inventory and Solution concept \u2014 usage inventory, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the stored entities the inventory is built from and proved with. Scope: the parity row, the manifests, the matched evidence, the two samples, the execution census, the row counts and the sign-off hash. It was authored retrospectively on 2026-11-26 from the schemas and the evidence paths the plan names, so the catalogue does not invent a table or a key the record does not carry.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "23aaaa239cc1bed67706a04386ed458698bec3eb7efa6a25c441448db437549b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.337130Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-014e-73dc-90ed-f99661909ced",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22777-02dd-7694-90c3-713300d3abad",
      "document_id": "01a22777-02dd-7694-90c3-713300d3abad",
      "sha256": "23aaaa239cc1bed67706a04386ed458698bec3eb7efa6a25c441448db437549b"
    },
    "sha256": "23aaaa239cc1bed67706a04386ed458698bec3eb7efa6a25c441448db437549b",
    "size_bytes": 1577
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1577,
  "status": "active",
  "title": "Data entity catalog \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:10.337130Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data entity catalog \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nNine entities. The parity row is the contract's unit and carries exactly nine fields. The manifests hold the raw surface per application. matched.tsv joins an operation to an endpoint as evidence only, never as identity. Two Loki samples hold the traffic record with a positive control each. The execution census is bounded to 72 hours and 470 rows. The table counts cover 88 fr base tables, 57 RM domain tables and 33 Planka domain tables, with the migration tables named beside them. The Keycloak client row supplies client evidence without tokens. The SUMMARY hash binds the whole record.\n\n## Links\n\nThis artefact carries two typed edges: Business capability map \u2014 usage inventory and Solution concept \u2014 usage inventory, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the stored entities the inventory is built from and proved with. Scope: the parity row, the manifests, the matched evidence, the two samples, the execution census, the row counts and the sign-off hash. It was authored retrospectively on 2026-11-26 from the schemas and the evidence paths the plan names, so the catalogue does not invent a table or a key the record does not carry.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "23aaaa239cc1bed67706a04386ed458698bec3eb7efa6a25c441448db437549b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.337130Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-014e-73dc-90ed-f99661909ced",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22777-02dd-7694-90c3-713300d3abad",
      "document_id": "01a22777-02dd-7694-90c3-713300d3abad",
      "sha256": "23aaaa239cc1bed67706a04386ed458698bec3eb7efa6a25c441448db437549b"
    },
    "sha256": "23aaaa239cc1bed67706a04386ed458698bec3eb7efa6a25c441448db437549b",
    "size_bytes": 1577
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1577,
  "status": "active",
  "title": "Data entity catalog \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:10.337130Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Solution concept \u2014 usage inventory\n\n## Metadata\n\nRetrospective diagram for S00, authored 2026-11-26 from the slice plan and the rework note. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nTwelve rows: eight components and four edges. The four manifests hold the raw surface sets; the evidence sources rank what can make a surface used; the normaliser gives every named thing one identity; the classifier applies the precedence; the contract and its schema make the result machine-checkable; and the SUMMARY carries the gate output and the signature. The four edges record the path from raw list to signed contract, with a refusal at each step rather than a silent repair.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 usage inventory as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: show the components and edges that turn four raw surface lists into one signed inventory. Scope: the manifests, the evidence sources, the normaliser, the classifier, the contract and the gate. It was drawn retrospectively on 2026-11-26 from the plan's build order and the signed record, not from a design session held before the work.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "1e409a8cebd72e9787103e1096150a83253df2dc44f07653636285f83e5803af",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.232822Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-00ef-7264-a4a0-d0500f1cb53e",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-b2e0-7727-a963-2579adcac854",
      "document_id": "01a22776-b2e0-7727-a963-2579adcac854",
      "sha256": "1e409a8cebd72e9787103e1096150a83253df2dc44f07653636285f83e5803af"
    },
    "sha256": "1e409a8cebd72e9787103e1096150a83253df2dc44f07653636285f83e5803af",
    "size_bytes": 1423
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1423,
  "status": "active",
  "title": "Solution concept \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:10.232822Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution concept \u2014 usage inventory\n\n## Metadata\n\nRetrospective diagram for S00, authored 2026-11-26 from the slice plan and the rework note. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nTwelve rows: eight components and four edges. The four manifests hold the raw surface sets; the evidence sources rank what can make a surface used; the normaliser gives every named thing one identity; the classifier applies the precedence; the contract and its schema make the result machine-checkable; and the SUMMARY carries the gate output and the signature. The four edges record the path from raw list to signed contract, with a refusal at each step rather than a silent repair.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 usage inventory as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: show the components and edges that turn four raw surface lists into one signed inventory. Scope: the manifests, the evidence sources, the normaliser, the classifier, the contract and the gate. It was drawn retrospectively on 2026-11-26 from the plan's build order and the signed record, not from a design session held before the work.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "1e409a8cebd72e9787103e1096150a83253df2dc44f07653636285f83e5803af",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.232822Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-00ef-7264-a4a0-d0500f1cb53e",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-b2e0-7727-a963-2579adcac854",
      "document_id": "01a22776-b2e0-7727-a963-2579adcac854",
      "sha256": "1e409a8cebd72e9787103e1096150a83253df2dc44f07653636285f83e5803af"
    },
    "sha256": "1e409a8cebd72e9787103e1096150a83253df2dc44f07653636285f83e5803af",
    "size_bytes": 1423
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1423,
  "status": "active",
  "title": "Solution concept \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:10.232822Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Technology standards \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nEight standards. The schema fixes the row shape with nine required keys and closed enums. The contract is a JSON array with one documented row per surface. The SQL discipline is read-only and direct on master, because a session SET through PgBouncer would poison the next client. LogQL needs a quoted host field and a positive control, and it treats query_failed as a third state. Identity is P-NNNN over a normalised surface. Classification fixes the precedence and the contradiction rule. Acceptance strings exist only on used rows. The evidence standard retains two raw samples and binds the result to a hash.\n\n## Links\n\nThis artefact carries one typed edge: Data entity catalog \u2014 usage inventory as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the formats, disciplines and instruments the inventory relies on. Scope: the JSON contract, the read-only SQL discipline, LogQL sampling, identity, classification, acceptance strings and the signed hash. It was authored retrospectively on 2026-11-26 and names only standards that the plan's steps and the signed record actually apply.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4c033626646d4c1784e3af8a45cbcaec413f3234fd46208ed6d35fb6ba407d4f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:27.101268Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-439c-7139-8b66-8abe4c3ed69d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22777-2e25-70ba-88ca-e1c975143fb5",
      "document_id": "01a22777-2e25-70ba-88ca-e1c975143fb5",
      "sha256": "4c033626646d4c1784e3af8a45cbcaec413f3234fd46208ed6d35fb6ba407d4f"
    },
    "sha256": "4c033626646d4c1784e3af8a45cbcaec413f3234fd46208ed6d35fb6ba407d4f",
    "size_bytes": 1554
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1554,
  "status": "active",
  "title": "Technology standards \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:27.101268Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Technology standards \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nEight standards. The schema fixes the row shape with nine required keys and closed enums. The contract is a JSON array with one documented row per surface. The SQL discipline is read-only and direct on master, because a session SET through PgBouncer would poison the next client. LogQL needs a quoted host field and a positive control, and it treats query_failed as a third state. Identity is P-NNNN over a normalised surface. Classification fixes the precedence and the contradiction rule. Acceptance strings exist only on used rows. The evidence standard retains two raw samples and binds the result to a hash.\n\n## Links\n\nThis artefact carries one typed edge: Data entity catalog \u2014 usage inventory as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the formats, disciplines and instruments the inventory relies on. Scope: the JSON contract, the read-only SQL discipline, LogQL sampling, identity, classification, acceptance strings and the signed hash. It was authored retrospectively on 2026-11-26 and names only standards that the plan's steps and the signed record actually apply.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4c033626646d4c1784e3af8a45cbcaec413f3234fd46208ed6d35fb6ba407d4f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:27.101268Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-439c-7139-8b66-8abe4c3ed69d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22777-2e25-70ba-88ca-e1c975143fb5",
      "document_id": "01a22777-2e25-70ba-88ca-e1c975143fb5",
      "sha256": "4c033626646d4c1784e3af8a45cbcaec413f3234fd46208ed6d35fb6ba407d4f"
    },
    "sha256": "4c033626646d4c1784e3af8a45cbcaec413f3234fd46208ed6d35fb6ba407d4f",
    "size_bytes": 1554
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1554,
  "status": "active",
  "title": "Technology standards \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:27.101268Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Inception analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Current state\n\nS00 is the measurement slice of the rebuild. At inception the programme held four source systems\nand no inventory of what they serve or what is actually called: fr served 785 operations across 616\npaths, RM declared 314 route decorators, Planka exposed 67 OpenAPI paths and n8n held 348 workflows\n(332 active). Usage evidence was uneven \u2014 n8n's `workflow_entity.nodes` is durable, Loki holds 24 h,\n`execution_entity` holds three days and 470 rows, Planka's database carries five test cards and fr's\n`approvals` table is empty while `conveyor_flow_runs` holds 693 rows. Porting the full surface would\nhave rebuilt operations nothing calls; porting only the served specs would have dropped handlers that\nare called but absent from them.\n\n## Reuse sources\n\nThe inventory reuses, rather than recreates, every surface list: the fr `served-spec.lock.json` plus\nits live OpenAPI, RM's `src/routers` decorators and mount map, Planka's `docs/openapi.json`, and the\nn8n workflow nodes. Its evidence reuses the durable and sampled sources the plan ranks A > B > C > D >\nE and stores the class per row, so a later reader can see why each surface is `used` or `dropped`.\n\n## Build vs reuse\n\nThere was nothing to build: S00 adds no table, action, event or module. The decision was to **reuse\nthe measurement path and publish one signed contract** \u2014 `parity/parity.yaml` with `parity/schema.json`,\nfour per-app surface manifests, and the evidence files. Every later slice consumes the `parity_ids`\nfrom that list instead of keeping a private feature list, and S14 gates on 100 % of `used`.\n\n## Risks\n\n- The measurement window is short: the two Loki samples are 24 h apart and `execution_entity` holds\n  three days, so a quarterly-only caller can read as unused. The plan mitigates this by requiring\n  class A (durable call sites and active n8n nodes) to make `used` on its own, and by re-sampling\n  every B-only `used` row before sign-off.\n- The dated samples cannot be re-measured: the live sources have moved on. The record states the\n  limit rather than hiding it (risk row, 2026-11-26).\n- A `used` id that no later slice builds breaks S14's 100 % gate. The sign-off binds every `used`\n  id to an acceptance string and every `dropped` id to a named decision or replacement.\n",
  "card_id": null,
  "category": "inception-analysis",
  "content_hash": "6c73e0cb659f0f8c7f38b750a4952b87058d125be2b829a6328b685cade9c266",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.221238Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-00d7-7219-8074-5eeb486a6b06",
  "kind": "document",
  "meta": {
    "category": "inception-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "inception-analysis",
      "claim_id": "output:01a2277f-49f6-7733-af17-3c9a22c63483",
      "document_id": "01a2277f-49f6-7733-af17-3c9a22c63483",
      "sha256": "6c73e0cb659f0f8c7f38b750a4952b87058d125be2b829a6328b685cade9c266"
    },
    "sha256": "6c73e0cb659f0f8c7f38b750a4952b87058d125be2b829a6328b685cade9c266",
    "size_bytes": 2358
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:32.672775Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2358,
  "status": "active",
  "title": "Inception analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:32.672775Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Inception analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Current state\n\nS00 is the measurement slice of the rebuild. At inception the programme held four source systems\nand no inventory of what they serve or what is actually called: fr served 785 operations across 616\npaths, RM declared 314 route decorators, Planka exposed 67 OpenAPI paths and n8n held 348 workflows\n(332 active). Usage evidence was uneven \u2014 n8n's `workflow_entity.nodes` is durable, Loki holds 24 h,\n`execution_entity` holds three days and 470 rows, Planka's database carries five test cards and fr's\n`approvals` table is empty while `conveyor_flow_runs` holds 693 rows. Porting the full surface would\nhave rebuilt operations nothing calls; porting only the served specs would have dropped handlers that\nare called but absent from them.\n\n## Reuse sources\n\nThe inventory reuses, rather than recreates, every surface list: the fr `served-spec.lock.json` plus\nits live OpenAPI, RM's `src/routers` decorators and mount map, Planka's `docs/openapi.json`, and the\nn8n workflow nodes. Its evidence reuses the durable and sampled sources the plan ranks A > B > C > D >\nE and stores the class per row, so a later reader can see why each surface is `used` or `dropped`.\n\n## Build vs reuse\n\nThere was nothing to build: S00 adds no table, action, event or module. The decision was to **reuse\nthe measurement path and publish one signed contract** \u2014 `parity/parity.yaml` with `parity/schema.json`,\nfour per-app surface manifests, and the evidence files. Every later slice consumes the `parity_ids`\nfrom that list instead of keeping a private feature list, and S14 gates on 100 % of `used`.\n\n## Risks\n\n- The measurement window is short: the two Loki samples are 24 h apart and `execution_entity` holds\n  three days, so a quarterly-only caller can read as unused. The plan mitigates this by requiring\n  class A (durable call sites and active n8n nodes) to make `used` on its own, and by re-sampling\n  every B-only `used` row before sign-off.\n- The dated samples cannot be re-measured: the live sources have moved on. The record states the\n  limit rather than hiding it (risk row, 2026-11-26).\n- A `used` id that no later slice builds breaks S14's 100 % gate. The sign-off binds every `used`\n  id to an acceptance string and every `dropped` id to a named decision or replacement.\n",
  "card_id": null,
  "category": "inception-analysis",
  "content_hash": "6c73e0cb659f0f8c7f38b750a4952b87058d125be2b829a6328b685cade9c266",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.221238Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-00d7-7219-8074-5eeb486a6b06",
  "kind": "document",
  "meta": {
    "category": "inception-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "inception-analysis",
      "claim_id": "output:01a2277f-49f6-7733-af17-3c9a22c63483",
      "document_id": "01a2277f-49f6-7733-af17-3c9a22c63483",
      "sha256": "6c73e0cb659f0f8c7f38b750a4952b87058d125be2b829a6328b685cade9c266"
    },
    "sha256": "6c73e0cb659f0f8c7f38b750a4952b87058d125be2b829a6328b685cade9c266",
    "size_bytes": 2358
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:32.672775Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2358,
  "status": "active",
  "title": "Inception analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:32.672775Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Business capability map \u2014 usage inventory\n\n## Metadata\n\nRetrospective diagram for S00, authored 2026-11-26 from the slice plan and the rework note. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nSeven capabilities. Surface enumeration turns four application sets into one manifest union. Call-site attribution lets a reachable caller make a surface used without traffic. Traffic measurement reads two adjacent 24-hour Loki windows, each with a positive control. Identity allocates P-NNNN once. Classification applies the precedence to 1,300 rows and yields 218 used, 295 rare, 543 unused and 244 dropped. Gate and sign-off bind the result to a hash and a reviewer. Residual honesty records that the samples are dated and a re-measurement is not recoverable.\n\n## Links\n\nThis artefact carries two typed edges: Solution concept \u2014 usage inventory and Requirements catalog \u2014 usage inventory, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the capabilities the inventory exercises and the evidence each leaves behind. Scope: enumeration, attribution, traffic measurement, identity, classification, sign-off and residual honesty. It is retrospective and dated 2026-11-26; it records the capabilities as delivered at the 2026-11-08 sign-off and does not upgrade the dated samples into a live measurement.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "3c8d2fe5f2a323fde632cf7faa3a87659fcfca0ac75c4da696f871b023da14c6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.302557Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-0125-77fe-9d47-2744c52484fd",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-db68-7435-8ece-ff92aae72d82",
      "document_id": "01a22776-db68-7435-8ece-ff92aae72d82",
      "sha256": "3c8d2fe5f2a323fde632cf7faa3a87659fcfca0ac75c4da696f871b023da14c6"
    },
    "sha256": "3c8d2fe5f2a323fde632cf7faa3a87659fcfca0ac75c4da696f871b023da14c6",
    "size_bytes": 1529
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:32.593970Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1529,
  "status": "active",
  "title": "Business capability map \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:32.593970Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Business capability map \u2014 usage inventory\n\n## Metadata\n\nRetrospective diagram for S00, authored 2026-11-26 from the slice plan and the rework note. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nSeven capabilities. Surface enumeration turns four application sets into one manifest union. Call-site attribution lets a reachable caller make a surface used without traffic. Traffic measurement reads two adjacent 24-hour Loki windows, each with a positive control. Identity allocates P-NNNN once. Classification applies the precedence to 1,300 rows and yields 218 used, 295 rare, 543 unused and 244 dropped. Gate and sign-off bind the result to a hash and a reviewer. Residual honesty records that the samples are dated and a re-measurement is not recoverable.\n\n## Links\n\nThis artefact carries two typed edges: Solution concept \u2014 usage inventory and Requirements catalog \u2014 usage inventory, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the capabilities the inventory exercises and the evidence each leaves behind. Scope: enumeration, attribution, traffic measurement, identity, classification, sign-off and residual honesty. It is retrospective and dated 2026-11-26; it records the capabilities as delivered at the 2026-11-08 sign-off and does not upgrade the dated samples into a live measurement.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "3c8d2fe5f2a323fde632cf7faa3a87659fcfca0ac75c4da696f871b023da14c6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.302557Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-0125-77fe-9d47-2744c52484fd",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-db68-7435-8ece-ff92aae72d82",
      "document_id": "01a22776-db68-7435-8ece-ff92aae72d82",
      "sha256": "3c8d2fe5f2a323fde632cf7faa3a87659fcfca0ac75c4da696f871b023da14c6"
    },
    "sha256": "3c8d2fe5f2a323fde632cf7faa3a87659fcfca0ac75c4da696f871b023da14c6",
    "size_bytes": 1529
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:32.593970Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1529,
  "status": "active",
  "title": "Business capability map \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:32.593970Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Project WBS \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Work packages\n\nThe deliverable is **the usage inventory and its evidence record** (business value 5, time\ncriticality 5, risk reduction 3, job size 12). Its packages follow the plan's steps 0\u201314:\n\n1. Preflight and output directories; disk and tool check; any miss stops the run.\n2. fr manifest \u2014 `served-spec.lock.json` plus handlers absent from the lock.\n3. RM manifest \u2014 314 decorators paired with paths and the mount prefix.\n4. Planka manifest \u2014 67 OpenAPI paths.\n5. n8n operations \u2014 distinct `(package, resource, operation)` in active workflows, the 348/332\n   census and the four named flows.\n6. Keycloak clients \u2014 the `client` table, clients only, never tokens.\n7. Normalise \u2014 UUID/number segments to `:id`, strip queries, dedupe, sort, assign `P-0001\u2026`.\n8. Loki sample 1 \u2014 24 h per host with a positive control.\n9. Loki sample 2 \u2014 \u226524 h later, same command, new file.\n10. Execution census \u2014 `execution_entity` joined to workflow names.\n11. Row counts \u2014 all 88 fr base tables, the six conveyor tables, RM's catalogue, Planka's census.\n12. Cross-match \u2014 n8n call sites to fr/RM/Planka endpoints, `matched.tsv`.\n13. Classify and write \u2014 `parity/schema.json` and `parity/parity.yaml`.\n14. Acceptance and conflicts \u2014 an acceptance string per `used` row; re-sample B-only rows.\n15. Gate, SUMMARY and sign \u2014 G1\u2013G7, the schema check, the signed hash.\n\n## Acceptance\n\nEvery package's evidence is a file under `parity/evidence/` or a line in `parity/SUMMARY.md`; the\ndeliverable is accepted when the gate G1\u2013G7 and the schema check pass, `SUMMARY.md` carries\n`signed_off: <reviewer> <date> <sha256 parity.yaml>`, and the reviewer has signed that every `used`\nid will be built and every `dropped` id will not. S14 later re-accepts the same list at 100 % of\n`used`.\n\n## Status\n\nDelivered and signed on 2026-11-07/08: 1,300 surfaces \u2014 218 used, 295 rare, 543 unused, 244 dropped.\nThe WBS deliverable is credited to the tranche-0 demo cadence; the project closed on its signed\ninventory and was reopened only for this retrospective record.\n",
  "card_id": null,
  "category": "project-wbs",
  "content_hash": "5c6372a99185e83ec44fe0c806f72e0ebeaa62e08943aeb96862e63ca2144e73",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:09.925746Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-000e-7005-a06d-682efe73ac6f",
  "kind": "document",
  "meta": {
    "category": "project-wbs",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-wbs",
      "claim_id": "output:01a2277f-7fa7-7033-aac0-2fa3965e803c",
      "document_id": "01a2277f-7fa7-7033-aac0-2fa3965e803c",
      "sha256": "5c6372a99185e83ec44fe0c806f72e0ebeaa62e08943aeb96862e63ca2144e73"
    },
    "sha256": "5c6372a99185e83ec44fe0c806f72e0ebeaa62e08943aeb96862e63ca2144e73",
    "size_bytes": 2143
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:32.673860Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2143,
  "status": "active",
  "title": "Project WBS \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:32.673860Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Project WBS \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Work packages\n\nThe deliverable is **the usage inventory and its evidence record** (business value 5, time\ncriticality 5, risk reduction 3, job size 12). Its packages follow the plan's steps 0\u201314:\n\n1. Preflight and output directories; disk and tool check; any miss stops the run.\n2. fr manifest \u2014 `served-spec.lock.json` plus handlers absent from the lock.\n3. RM manifest \u2014 314 decorators paired with paths and the mount prefix.\n4. Planka manifest \u2014 67 OpenAPI paths.\n5. n8n operations \u2014 distinct `(package, resource, operation)` in active workflows, the 348/332\n   census and the four named flows.\n6. Keycloak clients \u2014 the `client` table, clients only, never tokens.\n7. Normalise \u2014 UUID/number segments to `:id`, strip queries, dedupe, sort, assign `P-0001\u2026`.\n8. Loki sample 1 \u2014 24 h per host with a positive control.\n9. Loki sample 2 \u2014 \u226524 h later, same command, new file.\n10. Execution census \u2014 `execution_entity` joined to workflow names.\n11. Row counts \u2014 all 88 fr base tables, the six conveyor tables, RM's catalogue, Planka's census.\n12. Cross-match \u2014 n8n call sites to fr/RM/Planka endpoints, `matched.tsv`.\n13. Classify and write \u2014 `parity/schema.json` and `parity/parity.yaml`.\n14. Acceptance and conflicts \u2014 an acceptance string per `used` row; re-sample B-only rows.\n15. Gate, SUMMARY and sign \u2014 G1\u2013G7, the schema check, the signed hash.\n\n## Acceptance\n\nEvery package's evidence is a file under `parity/evidence/` or a line in `parity/SUMMARY.md`; the\ndeliverable is accepted when the gate G1\u2013G7 and the schema check pass, `SUMMARY.md` carries\n`signed_off: <reviewer> <date> <sha256 parity.yaml>`, and the reviewer has signed that every `used`\nid will be built and every `dropped` id will not. S14 later re-accepts the same list at 100 % of\n`used`.\n\n## Status\n\nDelivered and signed on 2026-11-07/08: 1,300 surfaces \u2014 218 used, 295 rare, 543 unused, 244 dropped.\nThe WBS deliverable is credited to the tranche-0 demo cadence; the project closed on its signed\ninventory and was reopened only for this retrospective record.\n",
  "card_id": null,
  "category": "project-wbs",
  "content_hash": "5c6372a99185e83ec44fe0c806f72e0ebeaa62e08943aeb96862e63ca2144e73",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:09.925746Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-000e-7005-a06d-682efe73ac6f",
  "kind": "document",
  "meta": {
    "category": "project-wbs",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-wbs",
      "claim_id": "output:01a2277f-7fa7-7033-aac0-2fa3965e803c",
      "document_id": "01a2277f-7fa7-7033-aac0-2fa3965e803c",
      "sha256": "5c6372a99185e83ec44fe0c806f72e0ebeaa62e08943aeb96862e63ca2144e73"
    },
    "sha256": "5c6372a99185e83ec44fe0c806f72e0ebeaa62e08943aeb96862e63ca2144e73",
    "size_bytes": 2143
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:32.673860Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2143,
  "status": "active",
  "title": "Project WBS \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:32.673860Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Current state\n\nThe estate had four overlapping surfaces with no single record of use. The served sets were\nmeasurable but the usage was not: fr's `served-spec.lock.json` (785 operations / 616 paths) proves\nwhat exists, not what is called; RM's 314 decorators and Planka's 67 paths are the same class of\nevidence; n8n's active workflows prove which operations a live flow reaches. Counts prove a table is\nreal and nothing about route use, and Planka's five test cards prove nothing at all.\n\n## Options considered\n\n1. **Port the full surface.** Rejected: it rebuilds operations with zero usage, against D2/R5\n   (zero-usage surface is dropped, not ported) and against the owner's scope decisions D12/D14.\n2. **Port only what the served specs declare.** Rejected: it drops handlers that are reachable and\n   called but absent from the spec \u2014 fr's route files carry handlers outside the lock.\n3. **Measure from durable and sampled evidence and publish one signed inventory (chosen).** Every\n   surface is classified `used`, `rare`, `unused` or `dropped` with its evidence class; a `used` row\n   needs class A, or repeated class B; `dropped` rows carry a decision or replacement.\n\n## Risks\n\n- A sample that misses a quarterly caller silently drops a used operation. Mitigation: A-class\n  evidence alone makes `used`; B-only `used` rows are re-sampled and demoted if they do not repeat;\n  every Loki zero needs a positive control, else the row is `query_failed`, never `unused`.\n- A decision-dropped surface may still receive live traffic after sign-off. The risk row records it\n  and the acceptance chain names the caller to retire.\n- The inventory is a dated record: the 2026-11-07/08 windows cannot be re-measured.\n\n## Dependency map\n\n- **Upstream:** fr (served spec + live OpenAPI), RM (routers + mount map), Planka (openapi + DB),\n  n8n (workflow nodes + `execution_entity`), Loki (istio-proxy samples), Keycloak (clients).\n- **Downstream:** every later slice consumes `parity_ids` from `parity/parity.yaml`; S12 consumes the\n  UI boundary; S14's cutover gates on 100 % of `used` and on no `dropped` id being built.\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "35792317c0a3369a25a566095f83205cbbb7b66939846e2a1e3e14177af9cf84",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:09.866919Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758d-ffca-7230-b62e-38e8f00051cd",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a2277f-5c85-76fc-aa6c-ba3f8d354498",
      "document_id": "01a2277f-5c85-76fc-aa6c-ba3f8d354498",
      "sha256": "35792317c0a3369a25a566095f83205cbbb7b66939846e2a1e3e14177af9cf84"
    },
    "sha256": "35792317c0a3369a25a566095f83205cbbb7b66939846e2a1e3e14177af9cf84",
    "size_bytes": 2197
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:32.552521Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2197,
  "status": "active",
  "title": "Architecture analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:32.552521Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Current state\n\nThe estate had four overlapping surfaces with no single record of use. The served sets were\nmeasurable but the usage was not: fr's `served-spec.lock.json` (785 operations / 616 paths) proves\nwhat exists, not what is called; RM's 314 decorators and Planka's 67 paths are the same class of\nevidence; n8n's active workflows prove which operations a live flow reaches. Counts prove a table is\nreal and nothing about route use, and Planka's five test cards prove nothing at all.\n\n## Options considered\n\n1. **Port the full surface.** Rejected: it rebuilds operations with zero usage, against D2/R5\n   (zero-usage surface is dropped, not ported) and against the owner's scope decisions D12/D14.\n2. **Port only what the served specs declare.** Rejected: it drops handlers that are reachable and\n   called but absent from the spec \u2014 fr's route files carry handlers outside the lock.\n3. **Measure from durable and sampled evidence and publish one signed inventory (chosen).** Every\n   surface is classified `used`, `rare`, `unused` or `dropped` with its evidence class; a `used` row\n   needs class A, or repeated class B; `dropped` rows carry a decision or replacement.\n\n## Risks\n\n- A sample that misses a quarterly caller silently drops a used operation. Mitigation: A-class\n  evidence alone makes `used`; B-only `used` rows are re-sampled and demoted if they do not repeat;\n  every Loki zero needs a positive control, else the row is `query_failed`, never `unused`.\n- A decision-dropped surface may still receive live traffic after sign-off. The risk row records it\n  and the acceptance chain names the caller to retire.\n- The inventory is a dated record: the 2026-11-07/08 windows cannot be re-measured.\n\n## Dependency map\n\n- **Upstream:** fr (served spec + live OpenAPI), RM (routers + mount map), Planka (openapi + DB),\n  n8n (workflow nodes + `execution_entity`), Loki (istio-proxy samples), Keycloak (clients).\n- **Downstream:** every later slice consumes `parity_ids` from `parity/parity.yaml`; S12 consumes the\n  UI boundary; S14's cutover gates on 100 % of `used` and on no `dropped` id being built.\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "35792317c0a3369a25a566095f83205cbbb7b66939846e2a1e3e14177af9cf84",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:09.866919Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758d-ffca-7230-b62e-38e8f00051cd",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a2277f-5c85-76fc-aa6c-ba3f8d354498",
      "document_id": "01a2277f-5c85-76fc-aa6c-ba3f8d354498",
      "sha256": "35792317c0a3369a25a566095f83205cbbb7b66939846e2a1e3e14177af9cf84"
    },
    "sha256": "35792317c0a3369a25a566095f83205cbbb7b66939846e2a1e3e14177af9cf84",
    "size_bytes": 2197
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:32.552521Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2197,
  "status": "active",
  "title": "Architecture analysis \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:32.552521Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture design \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Context and boundary\n\nS00 sits at the boundary between the legacy estate and the rebuild. Inside: every fr served\noperation plus handlers absent from the served spec, all RM routes, all Planka OpenAPI paths, the\ndistinct `(package, resource, operation)` tuples of active n8n workflows, four named flows, and the\nrow counts that evidence them. Outside: coding-*, artifacts, worker_management, inference-router,\nlicenses and billing_service (D12/D14); n8n flows as features (S13 re-authors them);\nprocedure_management's 54 endpoints (one SUMMARY line, D10); UI screens (S12); performance; data\nmigration (D7).\n\n## Aggregates, tables and actions\n\nThe slice adds no table, action or event to the product. Its design is a record shape:\n\n- `parity/parity.yaml` \u2014 one row per surface, nine required keys and no others: `id`, `app`, `area`,\n  `surface`, `source`, `evidence`, `evidence_class`, `acceptance`, `status`.\n- `parity/schema.json` \u2014 the JSON Schema that fixes those keys.\n- `parity/surfaces/{fr,rm,planka,n8n}.txt` and `parity/inventory.tsv` \u2014 the normalised surface lists.\n- `parity/evidence/*` \u2014 two Loki samples 24 h apart, the execution census, the row counts and\n  `matched.tsv`.\n- `parity/SUMMARY.md` \u2014 counts per area \u00d7 status, the gate output and the sign block.\n\n## Decisions\n\n- **D2/R5** \u2014 zero-usage surface is dropped, not ported; the drop is a recorded decision, not a\n  silent omission.\n- **Evidence classes A > B > C > D > E** \u2014 the highest class wins and is stored per row; A alone\n  makes `used`, B needs repetition, C/D/E never do.\n- **One list for the programme** \u2014 later slices cite `parity_ids`; no private feature lists.\n- **D7** \u2014 no data migration; the inventory records, it does not move rows.\n\n## Acceptance\n\nThe executable gate G1\u2013G7 plus the schema check: unique ids; id shape `P-[0-9]{4}`; every `used` row\ncarries a `test:`, `e2e:` or `probe:` acceptance; every surface appears exactly once; the manifests\nreconcile to the row count; two B-class samples exist when any B `used` remains; every `dropped` row\nstarts with `decision:` or `replacement:`; `check-jsonschema` passes. The signed hash of\n`parity/parity.yaml` is recorded in `SUMMARY.md` and the reviewer signs that every `used` id will be\nbuilt and every `dropped` id will not.\n\n## Architecture artefacts\n\nThe seven mandatory Phase A\u2013D artefacts (stakeholder map, driver/goal/objective, requirements\ncatalog, solution concept, business capability map, data entity catalog, technology standards) carry\nthe analysis this design rests on, each an approved row with a published body, and this document is\ntheir index at design level.\n",
  "card_id": null,
  "category": "architecture-design",
  "content_hash": "e07368a973d0bab40ba0ff55bef736b31ba4860a3746dd0ebd59832d1f760095",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.337096Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-014e-751e-9dbb-1f6be3bebac9",
  "kind": "document",
  "meta": {
    "category": "architecture-design",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-design",
      "claim_id": "output:01a2277f-6dac-765c-8f6b-12eb5e69a9ae",
      "document_id": "01a2277f-6dac-765c-8f6b-12eb5e69a9ae",
      "sha256": "e07368a973d0bab40ba0ff55bef736b31ba4860a3746dd0ebd59832d1f760095"
    },
    "sha256": "e07368a973d0bab40ba0ff55bef736b31ba4860a3746dd0ebd59832d1f760095",
    "size_bytes": 2721
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:32.845441Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2721,
  "status": "active",
  "title": "Architecture design \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:32.845441Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture design \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Context and boundary\n\nS00 sits at the boundary between the legacy estate and the rebuild. Inside: every fr served\noperation plus handlers absent from the served spec, all RM routes, all Planka OpenAPI paths, the\ndistinct `(package, resource, operation)` tuples of active n8n workflows, four named flows, and the\nrow counts that evidence them. Outside: coding-*, artifacts, worker_management, inference-router,\nlicenses and billing_service (D12/D14); n8n flows as features (S13 re-authors them);\nprocedure_management's 54 endpoints (one SUMMARY line, D10); UI screens (S12); performance; data\nmigration (D7).\n\n## Aggregates, tables and actions\n\nThe slice adds no table, action or event to the product. Its design is a record shape:\n\n- `parity/parity.yaml` \u2014 one row per surface, nine required keys and no others: `id`, `app`, `area`,\n  `surface`, `source`, `evidence`, `evidence_class`, `acceptance`, `status`.\n- `parity/schema.json` \u2014 the JSON Schema that fixes those keys.\n- `parity/surfaces/{fr,rm,planka,n8n}.txt` and `parity/inventory.tsv` \u2014 the normalised surface lists.\n- `parity/evidence/*` \u2014 two Loki samples 24 h apart, the execution census, the row counts and\n  `matched.tsv`.\n- `parity/SUMMARY.md` \u2014 counts per area \u00d7 status, the gate output and the sign block.\n\n## Decisions\n\n- **D2/R5** \u2014 zero-usage surface is dropped, not ported; the drop is a recorded decision, not a\n  silent omission.\n- **Evidence classes A > B > C > D > E** \u2014 the highest class wins and is stored per row; A alone\n  makes `used`, B needs repetition, C/D/E never do.\n- **One list for the programme** \u2014 later slices cite `parity_ids`; no private feature lists.\n- **D7** \u2014 no data migration; the inventory records, it does not move rows.\n\n## Acceptance\n\nThe executable gate G1\u2013G7 plus the schema check: unique ids; id shape `P-[0-9]{4}`; every `used` row\ncarries a `test:`, `e2e:` or `probe:` acceptance; every surface appears exactly once; the manifests\nreconcile to the row count; two B-class samples exist when any B `used` remains; every `dropped` row\nstarts with `decision:` or `replacement:`; `check-jsonschema` passes. The signed hash of\n`parity/parity.yaml` is recorded in `SUMMARY.md` and the reviewer signs that every `used` id will be\nbuilt and every `dropped` id will not.\n\n## Architecture artefacts\n\nThe seven mandatory Phase A\u2013D artefacts (stakeholder map, driver/goal/objective, requirements\ncatalog, solution concept, business capability map, data entity catalog, technology standards) carry\nthe analysis this design rests on, each an approved row with a published body, and this document is\ntheir index at design level.\n",
  "card_id": null,
  "category": "architecture-design",
  "content_hash": "e07368a973d0bab40ba0ff55bef736b31ba4860a3746dd0ebd59832d1f760095",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.337096Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-014e-751e-9dbb-1f6be3bebac9",
  "kind": "document",
  "meta": {
    "category": "architecture-design",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-design",
      "claim_id": "output:01a2277f-6dac-765c-8f6b-12eb5e69a9ae",
      "document_id": "01a2277f-6dac-765c-8f6b-12eb5e69a9ae",
      "sha256": "e07368a973d0bab40ba0ff55bef736b31ba4860a3746dd0ebd59832d1f760095"
    },
    "sha256": "e07368a973d0bab40ba0ff55bef736b31ba4860a3746dd0ebd59832d1f760095",
    "size_bytes": 2721
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:32.845441Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2721,
  "status": "active",
  "title": "Architecture design \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:32.845441Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Data entity catalog \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nNine entities. The parity row is the contract's unit and carries exactly nine fields. The manifests hold the raw surface per application. matched.tsv joins an operation to an endpoint as evidence only, never as identity. Two Loki samples hold the traffic record with a positive control each. The execution census is bounded to 72 hours and 470 rows. The table counts cover 88 fr base tables, 57 RM domain tables and 33 Planka domain tables, with the migration tables named beside them. The Keycloak client row supplies client evidence without tokens. The SUMMARY hash binds the whole record.\n\n## Links\n\nThis artefact carries two typed edges: Business capability map \u2014 usage inventory and Solution concept \u2014 usage inventory, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the stored entities the inventory is built from and proved with. Scope: the parity row, the manifests, the matched evidence, the two samples, the execution census, the row counts and the sign-off hash. It was authored retrospectively on 2026-11-26 from the schemas and the evidence paths the plan names, so the catalogue does not invent a table or a key the record does not carry.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "23aaaa239cc1bed67706a04386ed458698bec3eb7efa6a25c441448db437549b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.337130Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-014e-73dc-90ed-f99661909ced",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22777-02dd-7694-90c3-713300d3abad",
      "document_id": "01a22777-02dd-7694-90c3-713300d3abad",
      "sha256": "23aaaa239cc1bed67706a04386ed458698bec3eb7efa6a25c441448db437549b"
    },
    "sha256": "23aaaa239cc1bed67706a04386ed458698bec3eb7efa6a25c441448db437549b",
    "size_bytes": 1577
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:34.231006Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1577,
  "status": "active",
  "title": "Data entity catalog \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:34.231006Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data entity catalog \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nNine entities. The parity row is the contract's unit and carries exactly nine fields. The manifests hold the raw surface per application. matched.tsv joins an operation to an endpoint as evidence only, never as identity. Two Loki samples hold the traffic record with a positive control each. The execution census is bounded to 72 hours and 470 rows. The table counts cover 88 fr base tables, 57 RM domain tables and 33 Planka domain tables, with the migration tables named beside them. The Keycloak client row supplies client evidence without tokens. The SUMMARY hash binds the whole record.\n\n## Links\n\nThis artefact carries two typed edges: Business capability map \u2014 usage inventory and Solution concept \u2014 usage inventory, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the stored entities the inventory is built from and proved with. Scope: the parity row, the manifests, the matched evidence, the two samples, the execution census, the row counts and the sign-off hash. It was authored retrospectively on 2026-11-26 from the schemas and the evidence paths the plan names, so the catalogue does not invent a table or a key the record does not carry.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "23aaaa239cc1bed67706a04386ed458698bec3eb7efa6a25c441448db437549b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.337130Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-014e-73dc-90ed-f99661909ced",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22777-02dd-7694-90c3-713300d3abad",
      "document_id": "01a22777-02dd-7694-90c3-713300d3abad",
      "sha256": "23aaaa239cc1bed67706a04386ed458698bec3eb7efa6a25c441448db437549b"
    },
    "sha256": "23aaaa239cc1bed67706a04386ed458698bec3eb7efa6a25c441448db437549b",
    "size_bytes": 1577
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:34.231006Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1577,
  "status": "active",
  "title": "Data entity catalog \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:34.231006Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Solution concept \u2014 usage inventory\n\n## Metadata\n\nRetrospective diagram for S00, authored 2026-11-26 from the slice plan and the rework note. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nTwelve rows: eight components and four edges. The four manifests hold the raw surface sets; the evidence sources rank what can make a surface used; the normaliser gives every named thing one identity; the classifier applies the precedence; the contract and its schema make the result machine-checkable; and the SUMMARY carries the gate output and the signature. The four edges record the path from raw list to signed contract, with a refusal at each step rather than a silent repair.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 usage inventory as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: show the components and edges that turn four raw surface lists into one signed inventory. Scope: the manifests, the evidence sources, the normaliser, the classifier, the contract and the gate. It was drawn retrospectively on 2026-11-26 from the plan's build order and the signed record, not from a design session held before the work.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "1e409a8cebd72e9787103e1096150a83253df2dc44f07653636285f83e5803af",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.232822Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-00ef-7264-a4a0-d0500f1cb53e",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-b2e0-7727-a963-2579adcac854",
      "document_id": "01a22776-b2e0-7727-a963-2579adcac854",
      "sha256": "1e409a8cebd72e9787103e1096150a83253df2dc44f07653636285f83e5803af"
    },
    "sha256": "1e409a8cebd72e9787103e1096150a83253df2dc44f07653636285f83e5803af",
    "size_bytes": 1423
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:34.511938Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1423,
  "status": "active",
  "title": "Solution concept \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:34.511938Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution concept \u2014 usage inventory\n\n## Metadata\n\nRetrospective diagram for S00, authored 2026-11-26 from the slice plan and the rework note. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nTwelve rows: eight components and four edges. The four manifests hold the raw surface sets; the evidence sources rank what can make a surface used; the normaliser gives every named thing one identity; the classifier applies the precedence; the contract and its schema make the result machine-checkable; and the SUMMARY carries the gate output and the signature. The four edges record the path from raw list to signed contract, with a refusal at each step rather than a silent repair.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 usage inventory as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: show the components and edges that turn four raw surface lists into one signed inventory. Scope: the manifests, the evidence sources, the normaliser, the classifier, the contract and the gate. It was drawn retrospectively on 2026-11-26 from the plan's build order and the signed record, not from a design session held before the work.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "1e409a8cebd72e9787103e1096150a83253df2dc44f07653636285f83e5803af",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:10.232822Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-00ef-7264-a4a0-d0500f1cb53e",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-b2e0-7727-a963-2579adcac854",
      "document_id": "01a22776-b2e0-7727-a963-2579adcac854",
      "sha256": "1e409a8cebd72e9787103e1096150a83253df2dc44f07653636285f83e5803af"
    },
    "sha256": "1e409a8cebd72e9787103e1096150a83253df2dc44f07653636285f83e5803af",
    "size_bytes": 1423
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:34.511938Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1423,
  "status": "active",
  "title": "Solution concept \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:34.511938Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Technology standards \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nEight standards. The schema fixes the row shape with nine required keys and closed enums. The contract is a JSON array with one documented row per surface. The SQL discipline is read-only and direct on master, because a session SET through PgBouncer would poison the next client. LogQL needs a quoted host field and a positive control, and it treats query_failed as a third state. Identity is P-NNNN over a normalised surface. Classification fixes the precedence and the contradiction rule. Acceptance strings exist only on used rows. The evidence standard retains two raw samples and binds the result to a hash.\n\n## Links\n\nThis artefact carries one typed edge: Data entity catalog \u2014 usage inventory as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the formats, disciplines and instruments the inventory relies on. Scope: the JSON contract, the read-only SQL discipline, LogQL sampling, identity, classification, acceptance strings and the signed hash. It was authored retrospectively on 2026-11-26 and names only standards that the plan's steps and the signed record actually apply.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4c033626646d4c1784e3af8a45cbcaec413f3234fd46208ed6d35fb6ba407d4f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:27.101268Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-439c-7139-8b66-8abe4c3ed69d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22777-2e25-70ba-88ca-e1c975143fb5",
      "document_id": "01a22777-2e25-70ba-88ca-e1c975143fb5",
      "sha256": "4c033626646d4c1784e3af8a45cbcaec413f3234fd46208ed6d35fb6ba407d4f"
    },
    "sha256": "4c033626646d4c1784e3af8a45cbcaec413f3234fd46208ed6d35fb6ba407d4f",
    "size_bytes": 1554
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:35.472193Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1554,
  "status": "active",
  "title": "Technology standards \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:35.472193Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Technology standards \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nEight standards. The schema fixes the row shape with nine required keys and closed enums. The contract is a JSON array with one documented row per surface. The SQL discipline is read-only and direct on master, because a session SET through PgBouncer would poison the next client. LogQL needs a quoted host field and a positive control, and it treats query_failed as a third state. Identity is P-NNNN over a normalised surface. Classification fixes the precedence and the contradiction rule. Acceptance strings exist only on used rows. The evidence standard retains two raw samples and binds the result to a hash.\n\n## Links\n\nThis artefact carries one typed edge: Data entity catalog \u2014 usage inventory as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the formats, disciplines and instruments the inventory relies on. Scope: the JSON contract, the read-only SQL discipline, LogQL sampling, identity, classification, acceptance strings and the signed hash. It was authored retrospectively on 2026-11-26 and names only standards that the plan's steps and the signed record actually apply.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4c033626646d4c1784e3af8a45cbcaec413f3234fd46208ed6d35fb6ba407d4f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:27.101268Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-439c-7139-8b66-8abe4c3ed69d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22777-2e25-70ba-88ca-e1c975143fb5",
      "document_id": "01a22777-2e25-70ba-88ca-e1c975143fb5",
      "sha256": "4c033626646d4c1784e3af8a45cbcaec413f3234fd46208ed6d35fb6ba407d4f"
    },
    "sha256": "4c033626646d4c1784e3af8a45cbcaec413f3234fd46208ed6d35fb6ba407d4f",
    "size_bytes": 1554
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:35.472193Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1554,
  "status": "active",
  "title": "Technology standards \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:16:35.472193Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:38.514551Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22776-db68-7435-8ece-ff92aae72d82 as a new version with the same body (sha256 3c8d2fe5f2a3), then publish 01a2758e-0125-77fe-9d47-2744c52484fd under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-6fdd-79b9-990a-6ccd86d65049",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-0125-77fe-9d47-2744c52484fd",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-0125-77fe-9d47-2744c52484fd",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:38.514551Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22776-db68-7435-8ece-ff92aae72d82 as a new version with the same body (sha256 3c8d2fe5f2a3), then publish 01a2758e-0125-77fe-9d47-2744c52484fd under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-6fdd-79b9-990a-6ccd86d65049",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-0125-77fe-9d47-2744c52484fd",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-0125-77fe-9d47-2744c52484fd",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:38.996411Z",
  "decisions": [],
  "description": "Re-author the architecture-analysis output 01a2277f-5c85-76fc-aa6c-ba3f8d354498 as a new version with the same body (sha256 35792317c0a3), then publish 01a2758d-ffca-7230-b62e-38e8f00051cd under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-71bd-7b84-bcf8-649f84076662",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758d-ffca-7230-b62e-38e8f00051cd",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758d-ffca-7230-b62e-38e8f00051cd",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:38.996411Z",
  "decisions": [],
  "description": "Re-author the architecture-analysis output 01a2277f-5c85-76fc-aa6c-ba3f8d354498 as a new version with the same body (sha256 35792317c0a3), then publish 01a2758d-ffca-7230-b62e-38e8f00051cd under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-71bd-7b84-bcf8-649f84076662",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758d-ffca-7230-b62e-38e8f00051cd",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758d-ffca-7230-b62e-38e8f00051cd",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:38.855908Z",
  "decisions": [],
  "description": "Re-author the architecture-design output 01a2277f-6dac-765c-8f6b-12eb5e69a9ae as a new version with the same body (sha256 e07368a973d0), then publish 01a2758e-014e-751e-9dbb-1f6be3bebac9 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-713c-70f0-9508-e36686efb85a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-014e-751e-9dbb-1f6be3bebac9",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-014e-751e-9dbb-1f6be3bebac9",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:38.855908Z",
  "decisions": [],
  "description": "Re-author the architecture-design output 01a2277f-6dac-765c-8f6b-12eb5e69a9ae as a new version with the same body (sha256 e07368a973d0), then publish 01a2758e-014e-751e-9dbb-1f6be3bebac9 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-713c-70f0-9508-e36686efb85a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-014e-751e-9dbb-1f6be3bebac9",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-014e-751e-9dbb-1f6be3bebac9",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:39.404384Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22776-b2e0-7727-a963-2579adcac854 as a new version with the same body (sha256 1e409a8cebd7), then publish 01a2758e-00ef-7264-a4a0-d0500f1cb53e under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-7358-7cd7-b0f4-495349b2705e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-00ef-7264-a4a0-d0500f1cb53e",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-00ef-7264-a4a0-d0500f1cb53e",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:39.404384Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22776-b2e0-7727-a963-2579adcac854 as a new version with the same body (sha256 1e409a8cebd7), then publish 01a2758e-00ef-7264-a4a0-d0500f1cb53e under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-7358-7cd7-b0f4-495349b2705e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-00ef-7264-a4a0-d0500f1cb53e",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-00ef-7264-a4a0-d0500f1cb53e",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:38.867968Z",
  "decisions": [],
  "description": "Re-author the project-wbs output 01a2277f-7fa7-7033-aac0-2fa3965e803c as a new version with the same body (sha256 5c6372a99185), then publish 01a2758e-000e-7005-a06d-682efe73ac6f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-7150-7dc0-b089-96308fe49fea",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-000e-7005-a06d-682efe73ac6f",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-000e-7005-a06d-682efe73ac6f",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:38.867968Z",
  "decisions": [],
  "description": "Re-author the project-wbs output 01a2277f-7fa7-7033-aac0-2fa3965e803c as a new version with the same body (sha256 5c6372a99185), then publish 01a2758e-000e-7005-a06d-682efe73ac6f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-7150-7dc0-b089-96308fe49fea",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-000e-7005-a06d-682efe73ac6f",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-000e-7005-a06d-682efe73ac6f",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:38.996403Z",
  "decisions": [],
  "description": "Re-author the inception-analysis output 01a2277f-49f6-7733-af17-3c9a22c63483 as a new version with the same body (sha256 6c73e0cb659f), then publish 01a2758e-00d7-7219-8074-5eeb486a6b06 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-71bd-75da-95c9-e2067d82c7f7",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-00d7-7219-8074-5eeb486a6b06",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-00d7-7219-8074-5eeb486a6b06",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:38.996403Z",
  "decisions": [],
  "description": "Re-author the inception-analysis output 01a2277f-49f6-7733-af17-3c9a22c63483 as a new version with the same body (sha256 6c73e0cb659f), then publish 01a2758e-00d7-7219-8074-5eeb486a6b06 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-71bd-75da-95c9-e2067d82c7f7",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-00d7-7219-8074-5eeb486a6b06",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-00d7-7219-8074-5eeb486a6b06",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:41.690164Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22777-2e25-70ba-88ca-e1c975143fb5 as a new version with the same body (sha256 4c033626646d), then publish 01a2758e-439c-7139-8b66-8abe4c3ed69d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-7d2e-7bbd-a34b-be99547f0ca3",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-439c-7139-8b66-8abe4c3ed69d",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-439c-7139-8b66-8abe4c3ed69d",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:41.690164Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22777-2e25-70ba-88ca-e1c975143fb5 as a new version with the same body (sha256 4c033626646d), then publish 01a2758e-439c-7139-8b66-8abe4c3ed69d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-7d2e-7bbd-a34b-be99547f0ca3",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-439c-7139-8b66-8abe4c3ed69d",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-439c-7139-8b66-8abe4c3ed69d",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:42.511128Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22777-02dd-7694-90c3-713300d3abad as a new version with the same body (sha256 23aaaa239cc1), then publish 01a2758e-014e-73dc-90ed-f99661909ced under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-805c-79e3-84cc-eb6ab09860ab",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-014e-73dc-90ed-f99661909ced",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-014e-73dc-90ed-f99661909ced",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:42.511128Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22777-02dd-7694-90c3-713300d3abad as a new version with the same body (sha256 23aaaa239cc1), then publish 01a2758e-014e-73dc-90ed-f99661909ced under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-805c-79e3-84cc-eb6ab09860ab",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-014e-73dc-90ed-f99661909ced",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-014e-73dc-90ed-f99661909ced",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Statement of Architecture Work \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Assignment\n\nMeasure, from durable and sampled evidence, which fr, RM, Planka and n8n operations the estate\nactually uses, and publish one signed `parity/parity.yaml` that every later slice consumes as\n`parity_ids` and that S14 gates on at 100 % of `used`. Zero-usage surface is dropped rather than\nported (D2/R5). This Statement records the work retrospectively, dated 2026-11-26, under delegation\n`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Scope\n\n**In:** every fr served operation plus handlers absent from the served spec; all RM routes; all\nPlanka OpenAPI paths; distinct `(package, resource, operation)` tuples in active n8n workflows; the\nnamed flows `conveyor.start`, `wip.pull`, `ask_fr`, `err.card`; row counts and Keycloak clients as\nevidence.\n\n**Out:** coding-*, artifacts, worker_management, inference-router, licenses and billing_service\n(D12/D14); n8n flows as features (S13); procedure_management's 54 endpoints (D10); UI screens (S12);\nperformance; data migration (D7).\n\n## Responsibilities\n\n- **Programme architect (author):** the surface lists, the evidence record, the classification and\n  the gate.\n- **Programme owner (reviewer and signatory):** signs the inventory \u2014 every `used` id will be built,\n  every `dropped` id will not.\n- **Later slices (consumers):** cite `parity_ids`; no private feature lists.\n- **S14 (cutover):** gates on 100 % of `used` and on no `dropped` id being built.\n\n## Acceptance criteria\n\nG1 unique ids; G2 id shape; G3 an acceptance string on every `used` row; G4 every surface exactly\nonce; G5 manifests reconcile to the row count; G6 two B-class Loki samples when any B `used`\nremains; G7 a decision or replacement on every `dropped` row; `check-jsonschema` passes against\n`parity/schema.json`. Sign-off records the sha256 of `parity/parity.yaml` in `parity/SUMMARY.md`.\n\n## Contract\n\nThis work is executed under the S00 delivery contract, approved by the Architecture Board and\nreviewed at Phase G; the contract carries this scope, the WBS deliverable and the acceptance above.\nChanges after sign-off are recorded as change-control rows against the scope baseline, not as silent\nedits to the inventory.\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "5646b5d0d5aaa9c3a6d024d945fdcde188feef0e7ff3d344c9994fa4e1b4ee64",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:46.919289Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9028-71c7-9664-dcae95d741eb",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a2277f-914e-7690-a5cc-2c25ca1f2b51",
      "document_id": "01a2277f-914e-7690-a5cc-2c25ca1f2b51",
      "sha256": "5646b5d0d5aaa9c3a6d024d945fdcde188feef0e7ff3d344c9994fa4e1b4ee64"
    },
    "sha256": "5646b5d0d5aaa9c3a6d024d945fdcde188feef0e7ff3d344c9994fa4e1b4ee64",
    "size_bytes": 2244
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2244,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:46.919289Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Statement of Architecture Work \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Assignment\n\nMeasure, from durable and sampled evidence, which fr, RM, Planka and n8n operations the estate\nactually uses, and publish one signed `parity/parity.yaml` that every later slice consumes as\n`parity_ids` and that S14 gates on at 100 % of `used`. Zero-usage surface is dropped rather than\nported (D2/R5). This Statement records the work retrospectively, dated 2026-11-26, under delegation\n`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Scope\n\n**In:** every fr served operation plus handlers absent from the served spec; all RM routes; all\nPlanka OpenAPI paths; distinct `(package, resource, operation)` tuples in active n8n workflows; the\nnamed flows `conveyor.start`, `wip.pull`, `ask_fr`, `err.card`; row counts and Keycloak clients as\nevidence.\n\n**Out:** coding-*, artifacts, worker_management, inference-router, licenses and billing_service\n(D12/D14); n8n flows as features (S13); procedure_management's 54 endpoints (D10); UI screens (S12);\nperformance; data migration (D7).\n\n## Responsibilities\n\n- **Programme architect (author):** the surface lists, the evidence record, the classification and\n  the gate.\n- **Programme owner (reviewer and signatory):** signs the inventory \u2014 every `used` id will be built,\n  every `dropped` id will not.\n- **Later slices (consumers):** cite `parity_ids`; no private feature lists.\n- **S14 (cutover):** gates on 100 % of `used` and on no `dropped` id being built.\n\n## Acceptance criteria\n\nG1 unique ids; G2 id shape; G3 an acceptance string on every `used` row; G4 every surface exactly\nonce; G5 manifests reconcile to the row count; G6 two B-class Loki samples when any B `used`\nremains; G7 a decision or replacement on every `dropped` row; `check-jsonschema` passes against\n`parity/schema.json`. Sign-off records the sha256 of `parity/parity.yaml` in `parity/SUMMARY.md`.\n\n## Contract\n\nThis work is executed under the S00 delivery contract, approved by the Architecture Board and\nreviewed at Phase G; the contract carries this scope, the WBS deliverable and the acceptance above.\nChanges after sign-off are recorded as change-control rows against the scope baseline, not as silent\nedits to the inventory.\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "5646b5d0d5aaa9c3a6d024d945fdcde188feef0e7ff3d344c9994fa4e1b4ee64",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:46.919289Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9028-71c7-9664-dcae95d741eb",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a2277f-914e-7690-a5cc-2c25ca1f2b51",
      "document_id": "01a2277f-914e-7690-a5cc-2c25ca1f2b51",
      "sha256": "5646b5d0d5aaa9c3a6d024d945fdcde188feef0e7ff3d344c9994fa4e1b4ee64"
    },
    "sha256": "5646b5d0d5aaa9c3a6d024d945fdcde188feef0e7ff3d344c9994fa4e1b4ee64",
    "size_bytes": 2244
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2244,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:46.919289Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note. Phase a, plateau psa, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews the set and the programme approver decides the gate.\n\n## Entries\n\nFour driver-to-goal rows. D1 and G1 carry SPEC \u00a75.7's prior and the two forcing conditions that can overturn it. D2 and G2 make the decision durable: ADR 0001 is the only artefact that survives the spike, so every measured number must reach it. D3 and G3 apply the second half of the rule honestly, because both stacks exceed 2 s and the threshold alone cannot decide. D4 and G4 are the rework's own driver: metrics 5\u20137 closed with partial sets, and the record says so instead of inventing a median.\n\n## Links\n\nThe artefact carries one typed edge: Stakeholder map \u2014 UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it places each driver with the actor who holds it; the catalogue does not add a goal the plan and the ADR do not state.\n\n## Document\n\nPurpose: trace why the spike exists and what it was meant to establish. Scope: SPEC \u00a75.7's prior and forcing conditions, the decision rule, ADR 0001 and the metrics the record cannot complete. The catalogue was written retrospectively on 2026-11-26 from the plan and the ADR; it records intent and coverage, not a claim that all eight metric sets completed.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "251f59688907bfd66909cfd7b3f6e307f4dcc1493b26833b72fe3c1387340b29",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.116216Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-90e7-72b6-b8cb-eaff1814fc59",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22783-c47d-733c-bee0-01a6d4ab5290",
      "document_id": "01a22783-c47d-733c-bee0-01a6d4ab5290",
      "sha256": "251f59688907bfd66909cfd7b3f6e307f4dcc1493b26833b72fe3c1387340b29"
    },
    "sha256": "251f59688907bfd66909cfd7b3f6e307f4dcc1493b26833b72fe3c1387340b29",
    "size_bytes": 1533
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1533,
  "status": "active",
  "title": "Driver/goal/objective \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:47.116216Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note. Phase a, plateau psa, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews the set and the programme approver decides the gate.\n\n## Entries\n\nFour driver-to-goal rows. D1 and G1 carry SPEC \u00a75.7's prior and the two forcing conditions that can overturn it. D2 and G2 make the decision durable: ADR 0001 is the only artefact that survives the spike, so every measured number must reach it. D3 and G3 apply the second half of the rule honestly, because both stacks exceed 2 s and the threshold alone cannot decide. D4 and G4 are the rework's own driver: metrics 5\u20137 closed with partial sets, and the record says so instead of inventing a median.\n\n## Links\n\nThe artefact carries one typed edge: Stakeholder map \u2014 UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it places each driver with the actor who holds it; the catalogue does not add a goal the plan and the ADR do not state.\n\n## Document\n\nPurpose: trace why the spike exists and what it was meant to establish. Scope: SPEC \u00a75.7's prior and forcing conditions, the decision rule, ADR 0001 and the metrics the record cannot complete. The catalogue was written retrospectively on 2026-11-26 from the plan and the ADR; it records intent and coverage, not a claim that all eight metric sets completed.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "251f59688907bfd66909cfd7b3f6e307f4dcc1493b26833b72fe3c1387340b29",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.116216Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-90e7-72b6-b8cb-eaff1814fc59",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22783-c47d-733c-bee0-01a6d4ab5290",
      "document_id": "01a22783-c47d-733c-bee0-01a6d4ab5290",
      "sha256": "251f59688907bfd66909cfd7b3f6e307f4dcc1493b26833b72fe3c1387340b29"
    },
    "sha256": "251f59688907bfd66909cfd7b3f6e307f4dcc1493b26833b72fe3c1387340b29",
    "size_bytes": 1533
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1533,
  "status": "active",
  "title": "Driver/goal/objective \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:47.116216Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective matrix artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note docs/evidence/rework/S01.md. Phase a, plateau psa, kind matrix. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the baseline and the gate.\n\n## Entries\n\nSix stakeholders on the influence, interest and engagement axes. The programme architect is responsible for the spike, the ADR and this pack; the Architecture Board approves the Phase A\u2013D set; the programme approver holds the baseline, contract and closure decisions. S12 consumes the decision, S00 supplies the parity ids the UI build will need, and readers of the published site see the ADR through the published outputs. Each row fixes one influence and one interest so the engagement is decidable.\n\n## Links\n\nThe artefact carries one typed edge: Requirements catalog \u2014 UI stack as dependency. The edge names another artefact of this pack, so the set has no orphan, and it records that the requirements bound the actors named here; the matrix does not add a stakeholder the record does not carry.\n\n## Document\n\nPurpose: name who consumes the UI-stack decision, who decides it and what each party needs from ADR 0001. Scope: S12, the design pack, S00's parity ids and the governance roles around the decision. The map was reconstructed retrospectively on 2026-11-26 from the recorded roles rather than from a live elicitation, so it states the engagement the lifecycle implies and no meeting that did not happen.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "df44bb89d448112e0cf21690dec45a9982602e39369e435025eccb62dff39e65",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.084349Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-90c8-76fd-a284-cb15f360080c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22783-9ea3-7036-9615-4630abfa04be",
      "document_id": "01a22783-9ea3-7036-9615-4630abfa04be",
      "sha256": "df44bb89d448112e0cf21690dec45a9982602e39369e435025eccb62dff39e65"
    },
    "sha256": "df44bb89d448112e0cf21690dec45a9982602e39369e435025eccb62dff39e65",
    "size_bytes": 1618
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1618,
  "status": "active",
  "title": "Stakeholder map \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:47.084349Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective matrix artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note docs/evidence/rework/S01.md. Phase a, plateau psa, kind matrix. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the baseline and the gate.\n\n## Entries\n\nSix stakeholders on the influence, interest and engagement axes. The programme architect is responsible for the spike, the ADR and this pack; the Architecture Board approves the Phase A\u2013D set; the programme approver holds the baseline, contract and closure decisions. S12 consumes the decision, S00 supplies the parity ids the UI build will need, and readers of the published site see the ADR through the published outputs. Each row fixes one influence and one interest so the engagement is decidable.\n\n## Links\n\nThe artefact carries one typed edge: Requirements catalog \u2014 UI stack as dependency. The edge names another artefact of this pack, so the set has no orphan, and it records that the requirements bound the actors named here; the matrix does not add a stakeholder the record does not carry.\n\n## Document\n\nPurpose: name who consumes the UI-stack decision, who decides it and what each party needs from ADR 0001. Scope: S12, the design pack, S00's parity ids and the governance roles around the decision. The map was reconstructed retrospectively on 2026-11-26 from the recorded roles rather than from a live elicitation, so it states the engagement the lifecycle implies and no meeting that did not happen.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "df44bb89d448112e0cf21690dec45a9982602e39369e435025eccb62dff39e65",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.084349Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-90c8-76fd-a284-cb15f360080c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22783-9ea3-7036-9615-4630abfa04be",
      "document_id": "01a22783-9ea3-7036-9615-4630abfa04be",
      "sha256": "df44bb89d448112e0cf21690dec45a9982602e39369e435025eccb62dff39e65"
    },
    "sha256": "df44bb89d448112e0cf21690dec45a9982602e39369e435025eccb62dff39e65",
    "size_bytes": 1618
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1618,
  "status": "active",
  "title": "Stakeholder map \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:47.084349Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective diagram artefact for S01, authored 2026-11-26 from ADR 0001, the slice plan and the rework note. Phase b, plateau hld, kind diagram. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nSix capabilities. The board and the chat were each built twice, in CSR and SSR, from the shared tree; the board's first render and drag behaviour is evidenced by metrics 3 and 4, its live SSE move and the chat's streaming by metric 5. Auth passes on both stacks, so it is a capability of either stack and not a reason to choose either. First paint is recorded as an SSR capability that does not survive hydration. Honest evidence and static deployment are recorded at the maturity the record supports, with the CSR decision enabling the second and not building it in the spike.\n\n## Links\n\nThe artefact carries two typed edges: Solution concept \u2014 UI stack and Requirements catalog \u2014 UI stack, both as derivation. Both edges name other artefacts of this pack, so the set has no orphan, and they place each capability against the components that realise it and the requirements that bound it.\n\n## Document\n\nPurpose: name the capabilities the spike demonstrated, their measured maturity and the evidence behind each. Scope: the board, the chat, auth, first paint, honest evidence and the static deployment the CSR decision enables. The map is retrospective and dated 2026-11-26; it records what two builds measured and does not upgrade the spike to a production UI, which is S12's.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "a8fd85d8c6b66296aa5a218fa1a9f18cbfc38652a1f2682a0d0f5b839619855b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.340344Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-91c7-773e-9fbb-0624c0ead3dc",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-2b67-7376-b206-b383fb0f4901",
      "document_id": "01a22784-2b67-7376-b206-b383fb0f4901",
      "sha256": "a8fd85d8c6b66296aa5a218fa1a9f18cbfc38652a1f2682a0d0f5b839619855b"
    },
    "sha256": "a8fd85d8c6b66296aa5a218fa1a9f18cbfc38652a1f2682a0d0f5b839619855b",
    "size_bytes": 1638
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1638,
  "status": "active",
  "title": "Business capability map \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:47.340344Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective diagram artefact for S01, authored 2026-11-26 from ADR 0001, the slice plan and the rework note. Phase b, plateau hld, kind diagram. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nSix capabilities. The board and the chat were each built twice, in CSR and SSR, from the shared tree; the board's first render and drag behaviour is evidenced by metrics 3 and 4, its live SSE move and the chat's streaming by metric 5. Auth passes on both stacks, so it is a capability of either stack and not a reason to choose either. First paint is recorded as an SSR capability that does not survive hydration. Honest evidence and static deployment are recorded at the maturity the record supports, with the CSR decision enabling the second and not building it in the spike.\n\n## Links\n\nThe artefact carries two typed edges: Solution concept \u2014 UI stack and Requirements catalog \u2014 UI stack, both as derivation. Both edges name other artefacts of this pack, so the set has no orphan, and they place each capability against the components that realise it and the requirements that bound it.\n\n## Document\n\nPurpose: name the capabilities the spike demonstrated, their measured maturity and the evidence behind each. Scope: the board, the chat, auth, first paint, honest evidence and the static deployment the CSR decision enables. The map is retrospective and dated 2026-11-26; it records what two builds measured and does not upgrade the spike to a production UI, which is S12's.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "a8fd85d8c6b66296aa5a218fa1a9f18cbfc38652a1f2682a0d0f5b839619855b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.340344Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-91c7-773e-9fbb-0624c0ead3dc",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-2b67-7376-b206-b383fb0f4901",
      "document_id": "01a22784-2b67-7376-b206-b383fb0f4901",
      "sha256": "a8fd85d8c6b66296aa5a218fa1a9f18cbfc38652a1f2682a0d0f5b839619855b"
    },
    "sha256": "a8fd85d8c6b66296aa5a218fa1a9f18cbfc38652a1f2682a0d0f5b839619855b",
    "size_bytes": 1638
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1638,
  "status": "active",
  "title": "Business capability map \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:47.340344Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective diagram artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note. Phase a, plateau psa, kind diagram. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nSeven rows: six components and one edge. The fixture is a single DB-free axum server; the shared tree is the same Rust components compiled into both packages, so the measurement compares stacks and not implementations. CSR and SSR are separate packages on separate ports, each served from its own built output. The harness is Playwright with CDP throttling, and Lighthouse is supplementary. ADR 0001 survives the spike, and the edge names the three metrics whose sets are incomplete.\n\n## Links\n\nThe artefact carries one typed edge: Requirements catalog \u2014 UI stack as realization. The edge names another artefact this pack creates, so the set has no orphan, and it records which components realise the measurement requirements; the diagram claims no component beyond the spike's own deliverables.\n\n## Document\n\nPurpose: show how one fixture and one component tree produced two measured stacks, and which artefact survives. Scope: the fixture, the shared tree, the CSR and SSR packages, the harness, ADR 0001 and the unrecoverable metric set. It was drawn retrospectively on 2026-11-26 from the plan and the ADR, not from a design session, and it records the spike as deleted rather than as available to re-run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "27bc1aaf81d939edf98e5bcae3a1e2926b7915bfd6930d0f4590d945472a7e63",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.238428Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9160-7289-a078-22ab6caaf0fb",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-08a4-72c4-a555-00800ea2021e",
      "document_id": "01a22784-08a4-72c4-a555-00800ea2021e",
      "sha256": "27bc1aaf81d939edf98e5bcae3a1e2926b7915bfd6930d0f4590d945472a7e63"
    },
    "sha256": "27bc1aaf81d939edf98e5bcae3a1e2926b7915bfd6930d0f4590d945472a7e63",
    "size_bytes": 1568
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1568,
  "status": "active",
  "title": "Solution concept \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:47.238428Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective diagram artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note. Phase a, plateau psa, kind diagram. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nSeven rows: six components and one edge. The fixture is a single DB-free axum server; the shared tree is the same Rust components compiled into both packages, so the measurement compares stacks and not implementations. CSR and SSR are separate packages on separate ports, each served from its own built output. The harness is Playwright with CDP throttling, and Lighthouse is supplementary. ADR 0001 survives the spike, and the edge names the three metrics whose sets are incomplete.\n\n## Links\n\nThe artefact carries one typed edge: Requirements catalog \u2014 UI stack as realization. The edge names another artefact this pack creates, so the set has no orphan, and it records which components realise the measurement requirements; the diagram claims no component beyond the spike's own deliverables.\n\n## Document\n\nPurpose: show how one fixture and one component tree produced two measured stacks, and which artefact survives. Scope: the fixture, the shared tree, the CSR and SSR packages, the harness, ADR 0001 and the unrecoverable metric set. It was drawn retrospectively on 2026-11-26 from the plan and the ADR, not from a design session, and it records the spike as deleted rather than as available to re-run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "27bc1aaf81d939edf98e5bcae3a1e2926b7915bfd6930d0f4590d945472a7e63",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.238428Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9160-7289-a078-22ab6caaf0fb",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-08a4-72c4-a555-00800ea2021e",
      "document_id": "01a22784-08a4-72c4-a555-00800ea2021e",
      "sha256": "27bc1aaf81d939edf98e5bcae3a1e2926b7915bfd6930d0f4590d945472a7e63"
    },
    "sha256": "27bc1aaf81d939edf98e5bcae3a1e2926b7915bfd6930d0f4590d945472a7e63",
    "size_bytes": 1568
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1568,
  "status": "active",
  "title": "Solution concept \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:47.238428Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from plan \u00a77, ADR 0001 and the rework note. Phase a, plateau psa, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nNine requirements. R1 is the decision row: interaction TTI at median n=5, where CSR is 310 ms faster than SSR and the ranges do not overlap. R2 and R3 cover the bundle and the 500-card first render, where SSR's 1,444 ms first paint is real but does not survive hydration. R4 records a threshold both stacks missed, symmetrically. R5 and R6 are the partial sets the record carries as partial. R7 is context rather than a decision input, and R8 records auth as a pass on both stacks with the CSR SSE shim counted as work. R9 keeps the ADR and deletes the spike.\n\n## Links\n\nThe artefact carries one typed edge: Driver/goal/objective \u2014 UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it traces each requirement back to the goal it serves; no requirement is added beyond the plan's protocol and the ADR's measured table.\n\n## Document\n\nPurpose: state the measurement requirements the spike had to meet, each with the recorded value and the protocol behind it. Scope: the eight metrics of plan \u00a77, the decision rule and the durable-artefact requirement. The catalogue was reconstructed retrospectively on 2026-11-26; the acceptance lines quote the ADR and deliberately show the rows whose sets are incomplete rather than smoothing them.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "e3e4b81710f6722d1fa0c9754cd1638a7e122a88faa213f2f5a903a2b3896d35",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.347814Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-91d2-76c4-9088-761af8968413",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22783-e69e-763d-ad62-04e0b5ff5dba",
      "document_id": "01a22783-e69e-763d-ad62-04e0b5ff5dba",
      "sha256": "e3e4b81710f6722d1fa0c9754cd1638a7e122a88faa213f2f5a903a2b3896d35"
    },
    "sha256": "e3e4b81710f6722d1fa0c9754cd1638a7e122a88faa213f2f5a903a2b3896d35",
    "size_bytes": 1640
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1640,
  "status": "active",
  "title": "Requirements catalog \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:47.347814Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from plan \u00a77, ADR 0001 and the rework note. Phase a, plateau psa, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nNine requirements. R1 is the decision row: interaction TTI at median n=5, where CSR is 310 ms faster than SSR and the ranges do not overlap. R2 and R3 cover the bundle and the 500-card first render, where SSR's 1,444 ms first paint is real but does not survive hydration. R4 records a threshold both stacks missed, symmetrically. R5 and R6 are the partial sets the record carries as partial. R7 is context rather than a decision input, and R8 records auth as a pass on both stacks with the CSR SSE shim counted as work. R9 keeps the ADR and deletes the spike.\n\n## Links\n\nThe artefact carries one typed edge: Driver/goal/objective \u2014 UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it traces each requirement back to the goal it serves; no requirement is added beyond the plan's protocol and the ADR's measured table.\n\n## Document\n\nPurpose: state the measurement requirements the spike had to meet, each with the recorded value and the protocol behind it. Scope: the eight metrics of plan \u00a77, the decision rule and the durable-artefact requirement. The catalogue was reconstructed retrospectively on 2026-11-26; the acceptance lines quote the ADR and deliberately show the rows whose sets are incomplete rather than smoothing them.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "e3e4b81710f6722d1fa0c9754cd1638a7e122a88faa213f2f5a903a2b3896d35",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.347814Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-91d2-76c4-9088-761af8968413",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22783-e69e-763d-ad62-04e0b5ff5dba",
      "document_id": "01a22783-e69e-763d-ad62-04e0b5ff5dba",
      "sha256": "e3e4b81710f6722d1fa0c9754cd1638a7e122a88faa213f2f5a903a2b3896d35"
    },
    "sha256": "e3e4b81710f6722d1fa0c9754cd1638a7e122a88faa213f2f5a903a2b3896d35",
    "size_bytes": 1640
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1640,
  "status": "active",
  "title": "Requirements catalog \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:47.347814Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from ADR 0001's measured table, the slice plan and the rework note. Phase c, plateau hld, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nNine rows. Metrics 1 to 4 and 8 carry their five-run sets, with metric 1 stating the median and range that decide the stack. Metric 2 is a deterministic bundle size; metric 5 is one CSR run and no SSR run; metric 6 is absent on both stacks; metric 7 is five CSR runs against two SSR runs. Each row pairs the two stack values with the key the number is identified by, so a reader can tell a measured pair from a single value at a glance. The ninth row is ADR 0001 itself, the entity that outlives the spike and the only place these numbers are now held.\n\n## Links\n\nThe artefact carries two typed edges: Business capability map \u2014 UI stack and Solution concept \u2014 UI stack, both as derivation. Both edges name other artefacts of this pack, so the set has no orphan, and they tie each measured row to the capability it evidences and the component that produced it.\n\n## Document\n\nPurpose: record the measured table as data, with both stacks' values, the sample size and the key behind each number. Scope: ADR 0001's eight metrics across CSR and SSR, plus the ADR as the surviving entity. The catalogue was reconstructed retrospectively on 2026-11-26; it does not invent a value for a row whose set is incomplete, and it marks the partial and absent rows as the ADR does.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "9fc838b638fecc39915c6d3d5c6c7fa6c629b6bfbc9635f355562f6acd3315e9",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:49.615154Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9aab-7474-8eac-d890093bbe01",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-4c19-7686-bc2b-2a603ee3f50f",
      "document_id": "01a22784-4c19-7686-bc2b-2a603ee3f50f",
      "sha256": "9fc838b638fecc39915c6d3d5c6c7fa6c629b6bfbc9635f355562f6acd3315e9"
    },
    "sha256": "9fc838b638fecc39915c6d3d5c6c7fa6c629b6bfbc9635f355562f6acd3315e9",
    "size_bytes": 1642
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1642,
  "status": "active",
  "title": "Data entity catalog \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:49.615154Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from ADR 0001's measured table, the slice plan and the rework note. Phase c, plateau hld, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nNine rows. Metrics 1 to 4 and 8 carry their five-run sets, with metric 1 stating the median and range that decide the stack. Metric 2 is a deterministic bundle size; metric 5 is one CSR run and no SSR run; metric 6 is absent on both stacks; metric 7 is five CSR runs against two SSR runs. Each row pairs the two stack values with the key the number is identified by, so a reader can tell a measured pair from a single value at a glance. The ninth row is ADR 0001 itself, the entity that outlives the spike and the only place these numbers are now held.\n\n## Links\n\nThe artefact carries two typed edges: Business capability map \u2014 UI stack and Solution concept \u2014 UI stack, both as derivation. Both edges name other artefacts of this pack, so the set has no orphan, and they tie each measured row to the capability it evidences and the component that produced it.\n\n## Document\n\nPurpose: record the measured table as data, with both stacks' values, the sample size and the key behind each number. Scope: ADR 0001's eight metrics across CSR and SSR, plus the ADR as the surviving entity. The catalogue was reconstructed retrospectively on 2026-11-26; it does not invent a value for a row whose set is incomplete, and it marks the partial and absent rows as the ADR does.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "9fc838b638fecc39915c6d3d5c6c7fa6c629b6bfbc9635f355562f6acd3315e9",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:49.615154Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9aab-7474-8eac-d890093bbe01",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-4c19-7686-bc2b-2a603ee3f50f",
      "document_id": "01a22784-4c19-7686-bc2b-2a603ee3f50f",
      "sha256": "9fc838b638fecc39915c6d3d5c6c7fa6c629b6bfbc9635f355562f6acd3315e9"
    },
    "sha256": "9fc838b638fecc39915c6d3d5c6c7fa6c629b6bfbc9635f355562f6acd3315e9",
    "size_bytes": 1642
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1642,
  "status": "active",
  "title": "Data entity catalog \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:49.615154Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from the slice plan's measurement protocol, ADR 0001 and the rework note. Phase d, plateau hld, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nSeven standards. The version triad is a hard constraint: three Leptos crates on one minor, or the build fails with a type error that names neither crate. cargo-leptos is the build route, with release and wasm-opt and the built output served directly. The throttling protocol is what makes the numbers comparable, and Lighthouse is only a cross-check. Chrome 156 through Playwright is the browser of record. The last two standards are the report itself: gzip-9 bundle bytes, and the ADR's eight-by-two table with an explicit not-recoverable note where the set is incomplete.\n\n## Links\n\nThe artefact carries one typed edge: Data entity catalog \u2014 UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it records that every measured entity is produced under one of these standards.\n\n## Document\n\nPurpose: name the versions, tools and measurement standards the spike pinned, and where each is enforced. Scope: Leptos 0.9.0-rc1, cargo-leptos 0.3.11, Playwright, Chrome and Lighthouse, the throttling protocol and the ADR's own standard. Authored retrospectively on 2026-11-26, it names only versions and settings the plan and the ADR actually record.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "91b6645e0f451d5ec0d08a89d13f9c9d0968b9f659caaea41fd1ed0292223054",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:50.955898Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9fea-779b-a3d2-6343e25302de",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-6a41-73fa-8c1e-2d808c2e4cad",
      "document_id": "01a22784-6a41-73fa-8c1e-2d808c2e4cad",
      "sha256": "91b6645e0f451d5ec0d08a89d13f9c9d0968b9f659caaea41fd1ed0292223054"
    },
    "sha256": "91b6645e0f451d5ec0d08a89d13f9c9d0968b9f659caaea41fd1ed0292223054",
    "size_bytes": 1577
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1577,
  "status": "active",
  "title": "Technology standards \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:50.955898Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from the slice plan's measurement protocol, ADR 0001 and the rework note. Phase d, plateau hld, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nSeven standards. The version triad is a hard constraint: three Leptos crates on one minor, or the build fails with a type error that names neither crate. cargo-leptos is the build route, with release and wasm-opt and the built output served directly. The throttling protocol is what makes the numbers comparable, and Lighthouse is only a cross-check. Chrome 156 through Playwright is the browser of record. The last two standards are the report itself: gzip-9 bundle bytes, and the ADR's eight-by-two table with an explicit not-recoverable note where the set is incomplete.\n\n## Links\n\nThe artefact carries one typed edge: Data entity catalog \u2014 UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it records that every measured entity is produced under one of these standards.\n\n## Document\n\nPurpose: name the versions, tools and measurement standards the spike pinned, and where each is enforced. Scope: Leptos 0.9.0-rc1, cargo-leptos 0.3.11, Playwright, Chrome and Lighthouse, the throttling protocol and the ADR's own standard. Authored retrospectively on 2026-11-26, it names only versions and settings the plan and the ADR actually record.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "91b6645e0f451d5ec0d08a89d13f9c9d0968b9f659caaea41fd1ed0292223054",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:50.955898Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9fea-779b-a3d2-6343e25302de",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-6a41-73fa-8c1e-2d808c2e4cad",
      "document_id": "01a22784-6a41-73fa-8c1e-2d808c2e4cad",
      "sha256": "91b6645e0f451d5ec0d08a89d13f9c9d0968b9f659caaea41fd1ed0292223054"
    },
    "sha256": "91b6645e0f451d5ec0d08a89d13f9c9d0968b9f659caaea41fd1ed0292223054",
    "size_bytes": 1577
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1577,
  "status": "active",
  "title": "Technology standards \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:50.955898Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Statement of Architecture Work \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Assignment\n\nMeasure, from durable and sampled evidence, which fr, RM, Planka and n8n operations the estate\nactually uses, and publish one signed `parity/parity.yaml` that every later slice consumes as\n`parity_ids` and that S14 gates on at 100 % of `used`. Zero-usage surface is dropped rather than\nported (D2/R5). This Statement records the work retrospectively, dated 2026-11-26, under delegation\n`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Scope\n\n**In:** every fr served operation plus handlers absent from the served spec; all RM routes; all\nPlanka OpenAPI paths; distinct `(package, resource, operation)` tuples in active n8n workflows; the\nnamed flows `conveyor.start`, `wip.pull`, `ask_fr`, `err.card`; row counts and Keycloak clients as\nevidence.\n\n**Out:** coding-*, artifacts, worker_management, inference-router, licenses and billing_service\n(D12/D14); n8n flows as features (S13); procedure_management's 54 endpoints (D10); UI screens (S12);\nperformance; data migration (D7).\n\n## Responsibilities\n\n- **Programme architect (author):** the surface lists, the evidence record, the classification and\n  the gate.\n- **Programme owner (reviewer and signatory):** signs the inventory \u2014 every `used` id will be built,\n  every `dropped` id will not.\n- **Later slices (consumers):** cite `parity_ids`; no private feature lists.\n- **S14 (cutover):** gates on 100 % of `used` and on no `dropped` id being built.\n\n## Acceptance criteria\n\nG1 unique ids; G2 id shape; G3 an acceptance string on every `used` row; G4 every surface exactly\nonce; G5 manifests reconcile to the row count; G6 two B-class Loki samples when any B `used`\nremains; G7 a decision or replacement on every `dropped` row; `check-jsonschema` passes against\n`parity/schema.json`. Sign-off records the sha256 of `parity/parity.yaml` in `parity/SUMMARY.md`.\n\n## Contract\n\nThis work is executed under the S00 delivery contract, approved by the Architecture Board and\nreviewed at Phase G; the contract carries this scope, the WBS deliverable and the acceptance above.\nChanges after sign-off are recorded as change-control rows against the scope baseline, not as silent\nedits to the inventory.\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "5646b5d0d5aaa9c3a6d024d945fdcde188feef0e7ff3d344c9994fa4e1b4ee64",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:46.919289Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9028-71c7-9664-dcae95d741eb",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a2277f-914e-7690-a5cc-2c25ca1f2b51",
      "document_id": "01a2277f-914e-7690-a5cc-2c25ca1f2b51",
      "sha256": "5646b5d0d5aaa9c3a6d024d945fdcde188feef0e7ff3d344c9994fa4e1b4ee64"
    },
    "sha256": "5646b5d0d5aaa9c3a6d024d945fdcde188feef0e7ff3d344c9994fa4e1b4ee64",
    "size_bytes": 2244
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:51.834846Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2244,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:51.834846Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Statement of Architecture Work \u2014 S00 usage inventory (retrospective, 2026-11-26)\n\n## Assignment\n\nMeasure, from durable and sampled evidence, which fr, RM, Planka and n8n operations the estate\nactually uses, and publish one signed `parity/parity.yaml` that every later slice consumes as\n`parity_ids` and that S14 gates on at 100 % of `used`. Zero-usage surface is dropped rather than\nported (D2/R5). This Statement records the work retrospectively, dated 2026-11-26, under delegation\n`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Scope\n\n**In:** every fr served operation plus handlers absent from the served spec; all RM routes; all\nPlanka OpenAPI paths; distinct `(package, resource, operation)` tuples in active n8n workflows; the\nnamed flows `conveyor.start`, `wip.pull`, `ask_fr`, `err.card`; row counts and Keycloak clients as\nevidence.\n\n**Out:** coding-*, artifacts, worker_management, inference-router, licenses and billing_service\n(D12/D14); n8n flows as features (S13); procedure_management's 54 endpoints (D10); UI screens (S12);\nperformance; data migration (D7).\n\n## Responsibilities\n\n- **Programme architect (author):** the surface lists, the evidence record, the classification and\n  the gate.\n- **Programme owner (reviewer and signatory):** signs the inventory \u2014 every `used` id will be built,\n  every `dropped` id will not.\n- **Later slices (consumers):** cite `parity_ids`; no private feature lists.\n- **S14 (cutover):** gates on 100 % of `used` and on no `dropped` id being built.\n\n## Acceptance criteria\n\nG1 unique ids; G2 id shape; G3 an acceptance string on every `used` row; G4 every surface exactly\nonce; G5 manifests reconcile to the row count; G6 two B-class Loki samples when any B `used`\nremains; G7 a decision or replacement on every `dropped` row; `check-jsonschema` passes against\n`parity/schema.json`. Sign-off records the sha256 of `parity/parity.yaml` in `parity/SUMMARY.md`.\n\n## Contract\n\nThis work is executed under the S00 delivery contract, approved by the Architecture Board and\nreviewed at Phase G; the contract carries this scope, the WBS deliverable and the acceptance above.\nChanges after sign-off are recorded as change-control rows against the scope baseline, not as silent\nedits to the inventory.\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "5646b5d0d5aaa9c3a6d024d945fdcde188feef0e7ff3d344c9994fa4e1b4ee64",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:46.919289Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9028-71c7-9664-dcae95d741eb",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a2277f-914e-7690-a5cc-2c25ca1f2b51",
      "document_id": "01a2277f-914e-7690-a5cc-2c25ca1f2b51",
      "sha256": "5646b5d0d5aaa9c3a6d024d945fdcde188feef0e7ff3d344c9994fa4e1b4ee64"
    },
    "sha256": "5646b5d0d5aaa9c3a6d024d945fdcde188feef0e7ff3d344c9994fa4e1b4ee64",
    "size_bytes": 2244
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:16:51.834846Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2244,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 S00 usage inventory (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:16:51.834846Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note. Phase a, plateau psa, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews the set and the programme approver decides the gate.\n\n## Entries\n\nFour driver-to-goal rows. D1 and G1 carry SPEC \u00a75.7's prior and the two forcing conditions that can overturn it. D2 and G2 make the decision durable: ADR 0001 is the only artefact that survives the spike, so every measured number must reach it. D3 and G3 apply the second half of the rule honestly, because both stacks exceed 2 s and the threshold alone cannot decide. D4 and G4 are the rework's own driver: metrics 5\u20137 closed with partial sets, and the record says so instead of inventing a median.\n\n## Links\n\nThe artefact carries one typed edge: Stakeholder map \u2014 UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it places each driver with the actor who holds it; the catalogue does not add a goal the plan and the ADR do not state.\n\n## Document\n\nPurpose: trace why the spike exists and what it was meant to establish. Scope: SPEC \u00a75.7's prior and forcing conditions, the decision rule, ADR 0001 and the metrics the record cannot complete. The catalogue was written retrospectively on 2026-11-26 from the plan and the ADR; it records intent and coverage, not a claim that all eight metric sets completed.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "251f59688907bfd66909cfd7b3f6e307f4dcc1493b26833b72fe3c1387340b29",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.116216Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-90e7-72b6-b8cb-eaff1814fc59",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22783-c47d-733c-bee0-01a6d4ab5290",
      "document_id": "01a22783-c47d-733c-bee0-01a6d4ab5290",
      "sha256": "251f59688907bfd66909cfd7b3f6e307f4dcc1493b26833b72fe3c1387340b29"
    },
    "sha256": "251f59688907bfd66909cfd7b3f6e307f4dcc1493b26833b72fe3c1387340b29",
    "size_bytes": 1533
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:52.042110Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1533,
  "status": "active",
  "title": "Driver/goal/objective \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:52.042110Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note. Phase a, plateau psa, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews the set and the programme approver decides the gate.\n\n## Entries\n\nFour driver-to-goal rows. D1 and G1 carry SPEC \u00a75.7's prior and the two forcing conditions that can overturn it. D2 and G2 make the decision durable: ADR 0001 is the only artefact that survives the spike, so every measured number must reach it. D3 and G3 apply the second half of the rule honestly, because both stacks exceed 2 s and the threshold alone cannot decide. D4 and G4 are the rework's own driver: metrics 5\u20137 closed with partial sets, and the record says so instead of inventing a median.\n\n## Links\n\nThe artefact carries one typed edge: Stakeholder map \u2014 UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it places each driver with the actor who holds it; the catalogue does not add a goal the plan and the ADR do not state.\n\n## Document\n\nPurpose: trace why the spike exists and what it was meant to establish. Scope: SPEC \u00a75.7's prior and forcing conditions, the decision rule, ADR 0001 and the metrics the record cannot complete. The catalogue was written retrospectively on 2026-11-26 from the plan and the ADR; it records intent and coverage, not a claim that all eight metric sets completed.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "251f59688907bfd66909cfd7b3f6e307f4dcc1493b26833b72fe3c1387340b29",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.116216Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-90e7-72b6-b8cb-eaff1814fc59",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22783-c47d-733c-bee0-01a6d4ab5290",
      "document_id": "01a22783-c47d-733c-bee0-01a6d4ab5290",
      "sha256": "251f59688907bfd66909cfd7b3f6e307f4dcc1493b26833b72fe3c1387340b29"
    },
    "sha256": "251f59688907bfd66909cfd7b3f6e307f4dcc1493b26833b72fe3c1387340b29",
    "size_bytes": 1533
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:52.042110Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1533,
  "status": "active",
  "title": "Driver/goal/objective \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:52.042110Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective matrix artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note docs/evidence/rework/S01.md. Phase a, plateau psa, kind matrix. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the baseline and the gate.\n\n## Entries\n\nSix stakeholders on the influence, interest and engagement axes. The programme architect is responsible for the spike, the ADR and this pack; the Architecture Board approves the Phase A\u2013D set; the programme approver holds the baseline, contract and closure decisions. S12 consumes the decision, S00 supplies the parity ids the UI build will need, and readers of the published site see the ADR through the published outputs. Each row fixes one influence and one interest so the engagement is decidable.\n\n## Links\n\nThe artefact carries one typed edge: Requirements catalog \u2014 UI stack as dependency. The edge names another artefact of this pack, so the set has no orphan, and it records that the requirements bound the actors named here; the matrix does not add a stakeholder the record does not carry.\n\n## Document\n\nPurpose: name who consumes the UI-stack decision, who decides it and what each party needs from ADR 0001. Scope: S12, the design pack, S00's parity ids and the governance roles around the decision. The map was reconstructed retrospectively on 2026-11-26 from the recorded roles rather than from a live elicitation, so it states the engagement the lifecycle implies and no meeting that did not happen.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "df44bb89d448112e0cf21690dec45a9982602e39369e435025eccb62dff39e65",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.084349Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-90c8-76fd-a284-cb15f360080c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22783-9ea3-7036-9615-4630abfa04be",
      "document_id": "01a22783-9ea3-7036-9615-4630abfa04be",
      "sha256": "df44bb89d448112e0cf21690dec45a9982602e39369e435025eccb62dff39e65"
    },
    "sha256": "df44bb89d448112e0cf21690dec45a9982602e39369e435025eccb62dff39e65",
    "size_bytes": 1618
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:52.669204Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1618,
  "status": "active",
  "title": "Stakeholder map \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:52.669204Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective matrix artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note docs/evidence/rework/S01.md. Phase a, plateau psa, kind matrix. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the baseline and the gate.\n\n## Entries\n\nSix stakeholders on the influence, interest and engagement axes. The programme architect is responsible for the spike, the ADR and this pack; the Architecture Board approves the Phase A\u2013D set; the programme approver holds the baseline, contract and closure decisions. S12 consumes the decision, S00 supplies the parity ids the UI build will need, and readers of the published site see the ADR through the published outputs. Each row fixes one influence and one interest so the engagement is decidable.\n\n## Links\n\nThe artefact carries one typed edge: Requirements catalog \u2014 UI stack as dependency. The edge names another artefact of this pack, so the set has no orphan, and it records that the requirements bound the actors named here; the matrix does not add a stakeholder the record does not carry.\n\n## Document\n\nPurpose: name who consumes the UI-stack decision, who decides it and what each party needs from ADR 0001. Scope: S12, the design pack, S00's parity ids and the governance roles around the decision. The map was reconstructed retrospectively on 2026-11-26 from the recorded roles rather than from a live elicitation, so it states the engagement the lifecycle implies and no meeting that did not happen.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "df44bb89d448112e0cf21690dec45a9982602e39369e435025eccb62dff39e65",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.084349Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-90c8-76fd-a284-cb15f360080c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22783-9ea3-7036-9615-4630abfa04be",
      "document_id": "01a22783-9ea3-7036-9615-4630abfa04be",
      "sha256": "df44bb89d448112e0cf21690dec45a9982602e39369e435025eccb62dff39e65"
    },
    "sha256": "df44bb89d448112e0cf21690dec45a9982602e39369e435025eccb62dff39e65",
    "size_bytes": 1618
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:52.669204Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1618,
  "status": "active",
  "title": "Stakeholder map \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:52.669204Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective diagram artefact for S01, authored 2026-11-26 from ADR 0001, the slice plan and the rework note. Phase b, plateau hld, kind diagram. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nSix capabilities. The board and the chat were each built twice, in CSR and SSR, from the shared tree; the board's first render and drag behaviour is evidenced by metrics 3 and 4, its live SSE move and the chat's streaming by metric 5. Auth passes on both stacks, so it is a capability of either stack and not a reason to choose either. First paint is recorded as an SSR capability that does not survive hydration. Honest evidence and static deployment are recorded at the maturity the record supports, with the CSR decision enabling the second and not building it in the spike.\n\n## Links\n\nThe artefact carries two typed edges: Solution concept \u2014 UI stack and Requirements catalog \u2014 UI stack, both as derivation. Both edges name other artefacts of this pack, so the set has no orphan, and they place each capability against the components that realise it and the requirements that bound it.\n\n## Document\n\nPurpose: name the capabilities the spike demonstrated, their measured maturity and the evidence behind each. Scope: the board, the chat, auth, first paint, honest evidence and the static deployment the CSR decision enables. The map is retrospective and dated 2026-11-26; it records what two builds measured and does not upgrade the spike to a production UI, which is S12's.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "a8fd85d8c6b66296aa5a218fa1a9f18cbfc38652a1f2682a0d0f5b839619855b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.340344Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-91c7-773e-9fbb-0624c0ead3dc",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-2b67-7376-b206-b383fb0f4901",
      "document_id": "01a22784-2b67-7376-b206-b383fb0f4901",
      "sha256": "a8fd85d8c6b66296aa5a218fa1a9f18cbfc38652a1f2682a0d0f5b839619855b"
    },
    "sha256": "a8fd85d8c6b66296aa5a218fa1a9f18cbfc38652a1f2682a0d0f5b839619855b",
    "size_bytes": 1638
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:53.217875Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1638,
  "status": "active",
  "title": "Business capability map \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:53.217875Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective diagram artefact for S01, authored 2026-11-26 from ADR 0001, the slice plan and the rework note. Phase b, plateau hld, kind diagram. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nSix capabilities. The board and the chat were each built twice, in CSR and SSR, from the shared tree; the board's first render and drag behaviour is evidenced by metrics 3 and 4, its live SSE move and the chat's streaming by metric 5. Auth passes on both stacks, so it is a capability of either stack and not a reason to choose either. First paint is recorded as an SSR capability that does not survive hydration. Honest evidence and static deployment are recorded at the maturity the record supports, with the CSR decision enabling the second and not building it in the spike.\n\n## Links\n\nThe artefact carries two typed edges: Solution concept \u2014 UI stack and Requirements catalog \u2014 UI stack, both as derivation. Both edges name other artefacts of this pack, so the set has no orphan, and they place each capability against the components that realise it and the requirements that bound it.\n\n## Document\n\nPurpose: name the capabilities the spike demonstrated, their measured maturity and the evidence behind each. Scope: the board, the chat, auth, first paint, honest evidence and the static deployment the CSR decision enables. The map is retrospective and dated 2026-11-26; it records what two builds measured and does not upgrade the spike to a production UI, which is S12's.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "a8fd85d8c6b66296aa5a218fa1a9f18cbfc38652a1f2682a0d0f5b839619855b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.340344Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-91c7-773e-9fbb-0624c0ead3dc",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-2b67-7376-b206-b383fb0f4901",
      "document_id": "01a22784-2b67-7376-b206-b383fb0f4901",
      "sha256": "a8fd85d8c6b66296aa5a218fa1a9f18cbfc38652a1f2682a0d0f5b839619855b"
    },
    "sha256": "a8fd85d8c6b66296aa5a218fa1a9f18cbfc38652a1f2682a0d0f5b839619855b",
    "size_bytes": 1638
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:53.217875Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1638,
  "status": "active",
  "title": "Business capability map \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:53.217875Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective diagram artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note. Phase a, plateau psa, kind diagram. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nSeven rows: six components and one edge. The fixture is a single DB-free axum server; the shared tree is the same Rust components compiled into both packages, so the measurement compares stacks and not implementations. CSR and SSR are separate packages on separate ports, each served from its own built output. The harness is Playwright with CDP throttling, and Lighthouse is supplementary. ADR 0001 survives the spike, and the edge names the three metrics whose sets are incomplete.\n\n## Links\n\nThe artefact carries one typed edge: Requirements catalog \u2014 UI stack as realization. The edge names another artefact this pack creates, so the set has no orphan, and it records which components realise the measurement requirements; the diagram claims no component beyond the spike's own deliverables.\n\n## Document\n\nPurpose: show how one fixture and one component tree produced two measured stacks, and which artefact survives. Scope: the fixture, the shared tree, the CSR and SSR packages, the harness, ADR 0001 and the unrecoverable metric set. It was drawn retrospectively on 2026-11-26 from the plan and the ADR, not from a design session, and it records the spike as deleted rather than as available to re-run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "27bc1aaf81d939edf98e5bcae3a1e2926b7915bfd6930d0f4590d945472a7e63",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.238428Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9160-7289-a078-22ab6caaf0fb",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-08a4-72c4-a555-00800ea2021e",
      "document_id": "01a22784-08a4-72c4-a555-00800ea2021e",
      "sha256": "27bc1aaf81d939edf98e5bcae3a1e2926b7915bfd6930d0f4590d945472a7e63"
    },
    "sha256": "27bc1aaf81d939edf98e5bcae3a1e2926b7915bfd6930d0f4590d945472a7e63",
    "size_bytes": 1568
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:53.294169Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1568,
  "status": "active",
  "title": "Solution concept \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:53.294169Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective diagram artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note. Phase a, plateau psa, kind diagram. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nSeven rows: six components and one edge. The fixture is a single DB-free axum server; the shared tree is the same Rust components compiled into both packages, so the measurement compares stacks and not implementations. CSR and SSR are separate packages on separate ports, each served from its own built output. The harness is Playwright with CDP throttling, and Lighthouse is supplementary. ADR 0001 survives the spike, and the edge names the three metrics whose sets are incomplete.\n\n## Links\n\nThe artefact carries one typed edge: Requirements catalog \u2014 UI stack as realization. The edge names another artefact this pack creates, so the set has no orphan, and it records which components realise the measurement requirements; the diagram claims no component beyond the spike's own deliverables.\n\n## Document\n\nPurpose: show how one fixture and one component tree produced two measured stacks, and which artefact survives. Scope: the fixture, the shared tree, the CSR and SSR packages, the harness, ADR 0001 and the unrecoverable metric set. It was drawn retrospectively on 2026-11-26 from the plan and the ADR, not from a design session, and it records the spike as deleted rather than as available to re-run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "27bc1aaf81d939edf98e5bcae3a1e2926b7915bfd6930d0f4590d945472a7e63",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.238428Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9160-7289-a078-22ab6caaf0fb",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-08a4-72c4-a555-00800ea2021e",
      "document_id": "01a22784-08a4-72c4-a555-00800ea2021e",
      "sha256": "27bc1aaf81d939edf98e5bcae3a1e2926b7915bfd6930d0f4590d945472a7e63"
    },
    "sha256": "27bc1aaf81d939edf98e5bcae3a1e2926b7915bfd6930d0f4590d945472a7e63",
    "size_bytes": 1568
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:53.294169Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1568,
  "status": "active",
  "title": "Solution concept \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:53.294169Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from plan \u00a77, ADR 0001 and the rework note. Phase a, plateau psa, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nNine requirements. R1 is the decision row: interaction TTI at median n=5, where CSR is 310 ms faster than SSR and the ranges do not overlap. R2 and R3 cover the bundle and the 500-card first render, where SSR's 1,444 ms first paint is real but does not survive hydration. R4 records a threshold both stacks missed, symmetrically. R5 and R6 are the partial sets the record carries as partial. R7 is context rather than a decision input, and R8 records auth as a pass on both stacks with the CSR SSE shim counted as work. R9 keeps the ADR and deletes the spike.\n\n## Links\n\nThe artefact carries one typed edge: Driver/goal/objective \u2014 UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it traces each requirement back to the goal it serves; no requirement is added beyond the plan's protocol and the ADR's measured table.\n\n## Document\n\nPurpose: state the measurement requirements the spike had to meet, each with the recorded value and the protocol behind it. Scope: the eight metrics of plan \u00a77, the decision rule and the durable-artefact requirement. The catalogue was reconstructed retrospectively on 2026-11-26; the acceptance lines quote the ADR and deliberately show the rows whose sets are incomplete rather than smoothing them.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "e3e4b81710f6722d1fa0c9754cd1638a7e122a88faa213f2f5a903a2b3896d35",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.347814Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-91d2-76c4-9088-761af8968413",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22783-e69e-763d-ad62-04e0b5ff5dba",
      "document_id": "01a22783-e69e-763d-ad62-04e0b5ff5dba",
      "sha256": "e3e4b81710f6722d1fa0c9754cd1638a7e122a88faa213f2f5a903a2b3896d35"
    },
    "sha256": "e3e4b81710f6722d1fa0c9754cd1638a7e122a88faa213f2f5a903a2b3896d35",
    "size_bytes": 1640
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:53.329810Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1640,
  "status": "active",
  "title": "Requirements catalog \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:53.329810Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from plan \u00a77, ADR 0001 and the rework note. Phase a, plateau psa, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nNine requirements. R1 is the decision row: interaction TTI at median n=5, where CSR is 310 ms faster than SSR and the ranges do not overlap. R2 and R3 cover the bundle and the 500-card first render, where SSR's 1,444 ms first paint is real but does not survive hydration. R4 records a threshold both stacks missed, symmetrically. R5 and R6 are the partial sets the record carries as partial. R7 is context rather than a decision input, and R8 records auth as a pass on both stacks with the CSR SSE shim counted as work. R9 keeps the ADR and deletes the spike.\n\n## Links\n\nThe artefact carries one typed edge: Driver/goal/objective \u2014 UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it traces each requirement back to the goal it serves; no requirement is added beyond the plan's protocol and the ADR's measured table.\n\n## Document\n\nPurpose: state the measurement requirements the spike had to meet, each with the recorded value and the protocol behind it. Scope: the eight metrics of plan \u00a77, the decision rule and the durable-artefact requirement. The catalogue was reconstructed retrospectively on 2026-11-26; the acceptance lines quote the ADR and deliberately show the rows whose sets are incomplete rather than smoothing them.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "e3e4b81710f6722d1fa0c9754cd1638a7e122a88faa213f2f5a903a2b3896d35",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:47.347814Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-91d2-76c4-9088-761af8968413",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22783-e69e-763d-ad62-04e0b5ff5dba",
      "document_id": "01a22783-e69e-763d-ad62-04e0b5ff5dba",
      "sha256": "e3e4b81710f6722d1fa0c9754cd1638a7e122a88faa213f2f5a903a2b3896d35"
    },
    "sha256": "e3e4b81710f6722d1fa0c9754cd1638a7e122a88faa213f2f5a903a2b3896d35",
    "size_bytes": 1640
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:53.329810Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1640,
  "status": "active",
  "title": "Requirements catalog \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:53.329810Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from ADR 0001's measured table, the slice plan and the rework note. Phase c, plateau hld, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nNine rows. Metrics 1 to 4 and 8 carry their five-run sets, with metric 1 stating the median and range that decide the stack. Metric 2 is a deterministic bundle size; metric 5 is one CSR run and no SSR run; metric 6 is absent on both stacks; metric 7 is five CSR runs against two SSR runs. Each row pairs the two stack values with the key the number is identified by, so a reader can tell a measured pair from a single value at a glance. The ninth row is ADR 0001 itself, the entity that outlives the spike and the only place these numbers are now held.\n\n## Links\n\nThe artefact carries two typed edges: Business capability map \u2014 UI stack and Solution concept \u2014 UI stack, both as derivation. Both edges name other artefacts of this pack, so the set has no orphan, and they tie each measured row to the capability it evidences and the component that produced it.\n\n## Document\n\nPurpose: record the measured table as data, with both stacks' values, the sample size and the key behind each number. Scope: ADR 0001's eight metrics across CSR and SSR, plus the ADR as the surviving entity. The catalogue was reconstructed retrospectively on 2026-11-26; it does not invent a value for a row whose set is incomplete, and it marks the partial and absent rows as the ADR does.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "9fc838b638fecc39915c6d3d5c6c7fa6c629b6bfbc9635f355562f6acd3315e9",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:49.615154Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9aab-7474-8eac-d890093bbe01",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-4c19-7686-bc2b-2a603ee3f50f",
      "document_id": "01a22784-4c19-7686-bc2b-2a603ee3f50f",
      "sha256": "9fc838b638fecc39915c6d3d5c6c7fa6c629b6bfbc9635f355562f6acd3315e9"
    },
    "sha256": "9fc838b638fecc39915c6d3d5c6c7fa6c629b6bfbc9635f355562f6acd3315e9",
    "size_bytes": 1642
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:55.514168Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1642,
  "status": "active",
  "title": "Data entity catalog \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:55.514168Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from ADR 0001's measured table, the slice plan and the rework note. Phase c, plateau hld, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nNine rows. Metrics 1 to 4 and 8 carry their five-run sets, with metric 1 stating the median and range that decide the stack. Metric 2 is a deterministic bundle size; metric 5 is one CSR run and no SSR run; metric 6 is absent on both stacks; metric 7 is five CSR runs against two SSR runs. Each row pairs the two stack values with the key the number is identified by, so a reader can tell a measured pair from a single value at a glance. The ninth row is ADR 0001 itself, the entity that outlives the spike and the only place these numbers are now held.\n\n## Links\n\nThe artefact carries two typed edges: Business capability map \u2014 UI stack and Solution concept \u2014 UI stack, both as derivation. Both edges name other artefacts of this pack, so the set has no orphan, and they tie each measured row to the capability it evidences and the component that produced it.\n\n## Document\n\nPurpose: record the measured table as data, with both stacks' values, the sample size and the key behind each number. Scope: ADR 0001's eight metrics across CSR and SSR, plus the ADR as the surviving entity. The catalogue was reconstructed retrospectively on 2026-11-26; it does not invent a value for a row whose set is incomplete, and it marks the partial and absent rows as the ADR does.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "9fc838b638fecc39915c6d3d5c6c7fa6c629b6bfbc9635f355562f6acd3315e9",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:49.615154Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9aab-7474-8eac-d890093bbe01",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-4c19-7686-bc2b-2a603ee3f50f",
      "document_id": "01a22784-4c19-7686-bc2b-2a603ee3f50f",
      "sha256": "9fc838b638fecc39915c6d3d5c6c7fa6c629b6bfbc9635f355562f6acd3315e9"
    },
    "sha256": "9fc838b638fecc39915c6d3d5c6c7fa6c629b6bfbc9635f355562f6acd3315e9",
    "size_bytes": 1642
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:55.514168Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1642,
  "status": "active",
  "title": "Data entity catalog \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:55.514168Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from the slice plan's measurement protocol, ADR 0001 and the rework note. Phase d, plateau hld, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nSeven standards. The version triad is a hard constraint: three Leptos crates on one minor, or the build fails with a type error that names neither crate. cargo-leptos is the build route, with release and wasm-opt and the built output served directly. The throttling protocol is what makes the numbers comparable, and Lighthouse is only a cross-check. Chrome 156 through Playwright is the browser of record. The last two standards are the report itself: gzip-9 bundle bytes, and the ADR's eight-by-two table with an explicit not-recoverable note where the set is incomplete.\n\n## Links\n\nThe artefact carries one typed edge: Data entity catalog \u2014 UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it records that every measured entity is produced under one of these standards.\n\n## Document\n\nPurpose: name the versions, tools and measurement standards the spike pinned, and where each is enforced. Scope: Leptos 0.9.0-rc1, cargo-leptos 0.3.11, Playwright, Chrome and Lighthouse, the throttling protocol and the ADR's own standard. Authored retrospectively on 2026-11-26, it names only versions and settings the plan and the ADR actually record.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "91b6645e0f451d5ec0d08a89d13f9c9d0968b9f659caaea41fd1ed0292223054",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:50.955898Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9fea-779b-a3d2-6343e25302de",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-6a41-73fa-8c1e-2d808c2e4cad",
      "document_id": "01a22784-6a41-73fa-8c1e-2d808c2e4cad",
      "sha256": "91b6645e0f451d5ec0d08a89d13f9c9d0968b9f659caaea41fd1ed0292223054"
    },
    "sha256": "91b6645e0f451d5ec0d08a89d13f9c9d0968b9f659caaea41fd1ed0292223054",
    "size_bytes": 1577
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:57.855953Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1577,
  "status": "active",
  "title": "Technology standards \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:57.855953Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for S01, authored 2026-11-26 from the slice plan's measurement protocol, ADR 0001 and the rework note. Phase d, plateau hld, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.\n\n## Entries\n\nSeven standards. The version triad is a hard constraint: three Leptos crates on one minor, or the build fails with a type error that names neither crate. cargo-leptos is the build route, with release and wasm-opt and the built output served directly. The throttling protocol is what makes the numbers comparable, and Lighthouse is only a cross-check. Chrome 156 through Playwright is the browser of record. The last two standards are the report itself: gzip-9 bundle bytes, and the ADR's eight-by-two table with an explicit not-recoverable note where the set is incomplete.\n\n## Links\n\nThe artefact carries one typed edge: Data entity catalog \u2014 UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it records that every measured entity is produced under one of these standards.\n\n## Document\n\nPurpose: name the versions, tools and measurement standards the spike pinned, and where each is enforced. Scope: Leptos 0.9.0-rc1, cargo-leptos 0.3.11, Playwright, Chrome and Lighthouse, the throttling protocol and the ADR's own standard. Authored retrospectively on 2026-11-26, it names only versions and settings the plan and the ADR actually record.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "91b6645e0f451d5ec0d08a89d13f9c9d0968b9f659caaea41fd1ed0292223054",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:16:50.955898Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-9fea-779b-a3d2-6343e25302de",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22784-6a41-73fa-8c1e-2d808c2e4cad",
      "document_id": "01a22784-6a41-73fa-8c1e-2d808c2e4cad",
      "sha256": "91b6645e0f451d5ec0d08a89d13f9c9d0968b9f659caaea41fd1ed0292223054"
    },
    "sha256": "91b6645e0f451d5ec0d08a89d13f9c9d0968b9f659caaea41fd1ed0292223054",
    "size_bytes": 1577
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:16:57.855953Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1577,
  "status": "active",
  "title": "Technology standards \u2014 UI stack",
  "unit": null,
  "updated_at": "2026-12-14T17:16:57.855953Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:57.777658Z",
  "decisions": [],
  "description": "Re-author the statement-of-architecture-work output 01a2277f-914e-7690-a5cc-2c25ca1f2b51 as a new version with the same body (sha256 5646b5d0d5aa), then publish 01a2758e-9028-71c7-9664-dcae95d741eb under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-bb5a-73ce-9e22-f7515a18b916",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-9028-71c7-9664-dcae95d741eb",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-9028-71c7-9664-dcae95d741eb",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:57.777658Z",
  "decisions": [],
  "description": "Re-author the statement-of-architecture-work output 01a2277f-914e-7690-a5cc-2c25ca1f2b51 as a new version with the same body (sha256 5646b5d0d5aa), then publish 01a2758e-9028-71c7-9664-dcae95d741eb under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-bb5a-73ce-9e22-f7515a18b916",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-9028-71c7-9664-dcae95d741eb",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-9028-71c7-9664-dcae95d741eb",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:58.112945Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22783-c47d-733c-bee0-01a6d4ab5290 as a new version with the same body (sha256 251f59688907), then publish 01a2758e-90e7-72b6-b8cb-eaff1814fc59 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-bcac-7c97-8a0e-50564a52a331",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-90e7-72b6-b8cb-eaff1814fc59",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-90e7-72b6-b8cb-eaff1814fc59",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:58.112945Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22783-c47d-733c-bee0-01a6d4ab5290 as a new version with the same body (sha256 251f59688907), then publish 01a2758e-90e7-72b6-b8cb-eaff1814fc59 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-bcac-7c97-8a0e-50564a52a331",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-90e7-72b6-b8cb-eaff1814fc59",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-90e7-72b6-b8cb-eaff1814fc59",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:59.257482Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22783-9ea3-7036-9615-4630abfa04be as a new version with the same body (sha256 df44bb89d448), then publish 01a2758e-90c8-76fd-a284-cb15f360080c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-c0e4-7c96-99d9-79e83727ef13",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-90c8-76fd-a284-cb15f360080c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-90c8-76fd-a284-cb15f360080c",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:59.257482Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22783-9ea3-7036-9615-4630abfa04be as a new version with the same body (sha256 df44bb89d448), then publish 01a2758e-90c8-76fd-a284-cb15f360080c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-c0e4-7c96-99d9-79e83727ef13",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-90c8-76fd-a284-cb15f360080c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-90c8-76fd-a284-cb15f360080c",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:59.463751Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22783-e69e-763d-ad62-04e0b5ff5dba as a new version with the same body (sha256 e3e4b81710f6), then publish 01a2758e-91d2-76c4-9088-761af8968413 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-c1c1-7125-bf0e-2ffbff9dd2b2",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-91d2-76c4-9088-761af8968413",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-91d2-76c4-9088-761af8968413",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:59.463751Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22783-e69e-763d-ad62-04e0b5ff5dba as a new version with the same body (sha256 e3e4b81710f6), then publish 01a2758e-91d2-76c4-9088-761af8968413 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-c1c1-7125-bf0e-2ffbff9dd2b2",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-91d2-76c4-9088-761af8968413",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-91d2-76c4-9088-761af8968413",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:59.461678Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22784-2b67-7376-b206-b383fb0f4901 as a new version with the same body (sha256 a8fd85d8c6b6), then publish 01a2758e-91c7-773e-9fbb-0624c0ead3dc under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-c1c1-711a-ab0f-be9949178c84",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-91c7-773e-9fbb-0624c0ead3dc",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-91c7-773e-9fbb-0624c0ead3dc",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:59.461678Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22784-2b67-7376-b206-b383fb0f4901 as a new version with the same body (sha256 a8fd85d8c6b6), then publish 01a2758e-91c7-773e-9fbb-0624c0ead3dc under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-c1c1-711a-ab0f-be9949178c84",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-91c7-773e-9fbb-0624c0ead3dc",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-91c7-773e-9fbb-0624c0ead3dc",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:59.519671Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22784-08a4-72c4-a555-00800ea2021e as a new version with the same body (sha256 27bc1aaf81d9), then publish 01a2758e-9160-7289-a078-22ab6caaf0fb under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-c1f6-7024-918a-8cd2e1372c15",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-9160-7289-a078-22ab6caaf0fb",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-9160-7289-a078-22ab6caaf0fb",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:16:59.519671Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22784-08a4-72c4-a555-00800ea2021e as a new version with the same body (sha256 27bc1aaf81d9), then publish 01a2758e-9160-7289-a078-22ab6caaf0fb under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-c1f6-7024-918a-8cd2e1372c15",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-9160-7289-a078-22ab6caaf0fb",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-9160-7289-a078-22ab6caaf0fb",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:01.426598Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22784-4c19-7686-bc2b-2a603ee3f50f as a new version with the same body (sha256 9fc838b638fe), then publish 01a2758e-9aab-7474-8eac-d890093bbe01 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-c95d-731d-a263-bca1e8d4f005",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-9aab-7474-8eac-d890093bbe01",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-9aab-7474-8eac-d890093bbe01",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:01.426598Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22784-4c19-7686-bc2b-2a603ee3f50f as a new version with the same body (sha256 9fc838b638fe), then publish 01a2758e-9aab-7474-8eac-d890093bbe01 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-c95d-731d-a263-bca1e8d4f005",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-9aab-7474-8eac-d890093bbe01",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-9aab-7474-8eac-d890093bbe01",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:04.139805Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22784-6a41-73fa-8c1e-2d808c2e4cad as a new version with the same body (sha256 91b6645e0f45), then publish 01a2758e-9fea-779b-a3d2-6343e25302de under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-d3fe-74a0-8e2a-cd96d7e26448",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-9fea-779b-a3d2-6343e25302de",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-9fea-779b-a3d2-6343e25302de",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:04.139805Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22784-6a41-73fa-8c1e-2d808c2e4cad as a new version with the same body (sha256 91b6645e0f45), then publish 01a2758e-9fea-779b-a3d2-6343e25302de under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758e-d3fe-74a0-8e2a-cd96d7e26448",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-9fea-779b-a3d2-6343e25302de",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-9fea-779b-a3d2-6343e25302de",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Stakeholder map \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective matrix for S02, authored 2026-11-26 from the slice plan docs/plans/slices/S02-skeleton.md and the recorded acts in docs/evidence/rework/S02/transcript.jsonl. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nThe matrix places six actors on the influence, interest and engagement axes. The programme owner decides the tranche-1 authorisation and accepts the skeleton boundary; the programme architect is responsible for the retrospective record; the Architecture Board approves the artefact set and the delivery contract. The S02 executor builds the workspace and proves the tenant-isolation and kill gates; later slices consume the store, auth and API surfaces unchanged; tenant administrators depend on isolation and fail-closed login being real rather than declared.\n\n## Links\n\nThe matrix carries one typed edge to the requirements catalog as a dependency, because what the stakeholders need from the skeleton is fixed by the ten requirements that follow. No artefact is an orphan: every other document in this pack names at least one sibling, and the solution concept realizes the requirements catalog that this edge points at.\n\n## Document\n\nThe document is the stakeholder page the artefact standard reads. It is retrospective and dated 2026-11-26: it records the actors of a skeleton delivered before the rework, not a new engagement. The engagement values are the ones the plan's \u00a73 scope and \u00a77 gate imply, and the named consumers are the slices the plan says inherit the skeleton without a fork.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4c9929851d26ce10988d98a6643d6e743cbb3c1e9864b2887d808495b6914bc6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:06.647330Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-dd36-778f-bf9e-f5c27d31b533",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-aa83-70a5-a060-a6d228b67ea4",
      "document_id": "01a22785-aa83-70a5-a060-a6d228b67ea4",
      "sha256": "4c9929851d26ce10988d98a6643d6e743cbb3c1e9864b2887d808495b6914bc6"
    },
    "sha256": "4c9929851d26ce10988d98a6643d6e743cbb3c1e9864b2887d808495b6914bc6",
    "size_bytes": 1755
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1755,
  "status": "active",
  "title": "Stakeholder map \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:06.647330Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder map \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective matrix for S02, authored 2026-11-26 from the slice plan docs/plans/slices/S02-skeleton.md and the recorded acts in docs/evidence/rework/S02/transcript.jsonl. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nThe matrix places six actors on the influence, interest and engagement axes. The programme owner decides the tranche-1 authorisation and accepts the skeleton boundary; the programme architect is responsible for the retrospective record; the Architecture Board approves the artefact set and the delivery contract. The S02 executor builds the workspace and proves the tenant-isolation and kill gates; later slices consume the store, auth and API surfaces unchanged; tenant administrators depend on isolation and fail-closed login being real rather than declared.\n\n## Links\n\nThe matrix carries one typed edge to the requirements catalog as a dependency, because what the stakeholders need from the skeleton is fixed by the ten requirements that follow. No artefact is an orphan: every other document in this pack names at least one sibling, and the solution concept realizes the requirements catalog that this edge points at.\n\n## Document\n\nThe document is the stakeholder page the artefact standard reads. It is retrospective and dated 2026-11-26: it records the actors of a skeleton delivered before the rework, not a new engagement. The engagement values are the ones the plan's \u00a73 scope and \u00a77 gate imply, and the named consumers are the slices the plan says inherit the skeleton without a fork.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4c9929851d26ce10988d98a6643d6e743cbb3c1e9864b2887d808495b6914bc6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:06.647330Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-dd36-778f-bf9e-f5c27d31b533",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-aa83-70a5-a060-a6d228b67ea4",
      "document_id": "01a22785-aa83-70a5-a060-a6d228b67ea4",
      "sha256": "4c9929851d26ce10988d98a6643d6e743cbb3c1e9864b2887d808495b6914bc6"
    },
    "sha256": "4c9929851d26ce10988d98a6643d6e743cbb3c1e9864b2887d808495b6914bc6",
    "size_bytes": 1755
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1755,
  "status": "active",
  "title": "Stakeholder map \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:06.647330Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Driver/goal/objective \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26 from the slice plan and the delivered workspace. Phase a, plateau psa, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nSix drivers anchor the skeleton. Two tenants must share one product without a fork, so isolation is forced in the database rather than remembered in the application. Long agent work must survive a worker death, so the job lease is renewed and reclaimed rather than trusted. The UI must replay what happened, so the event stream is ordered and resumable. A licence must fail closed, and the audit must stay append-only, because both are decision evidence. The sixth driver is the programme's: the boundary must be stable enough that S03, S04 and S06 build on it instead of reopening it.\n\n## Links\n\nThe catalog derives from the stakeholder map, because each driver exists to serve a named actor. The requirements catalog derives from this catalog in turn, so the chain stakeholder \u2192 driver \u2192 requirement \u2192 solution is unbroken. The objectives are phrased as testable outcomes, which is why the requirements that follow can each name a gate rather than an intention.\n\n## Document\n\nThe document records the drivers as the plan's \u00a71 objective and \u00a73 scope state them, dated to the retrospective. It does not invent a new driver: the six are the plan's own reasons for the eleven tables, the five crates and the two apps. The objectives are the ones the \u00a77 gate can fail, which is the property that makes this catalog useful rather than decorative.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "2316afce4f854ab452610e437c289afd836a2c6c8d764bfe4327d0e1f4fd68b6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:06.645905Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-dd36-74d7-9b55-8da0060364f3",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-c608-7468-8068-fbf0d55e7728",
      "document_id": "01a22785-c608-7468-8068-fbf0d55e7728",
      "sha256": "2316afce4f854ab452610e437c289afd836a2c6c8d764bfe4327d0e1f4fd68b6"
    },
    "sha256": "2316afce4f854ab452610e437c289afd836a2c6c8d764bfe4327d0e1f4fd68b6",
    "size_bytes": 1728
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1728,
  "status": "active",
  "title": "Driver/goal/objective \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:06.645905Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/goal/objective \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26 from the slice plan and the delivered workspace. Phase a, plateau psa, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nSix drivers anchor the skeleton. Two tenants must share one product without a fork, so isolation is forced in the database rather than remembered in the application. Long agent work must survive a worker death, so the job lease is renewed and reclaimed rather than trusted. The UI must replay what happened, so the event stream is ordered and resumable. A licence must fail closed, and the audit must stay append-only, because both are decision evidence. The sixth driver is the programme's: the boundary must be stable enough that S03, S04 and S06 build on it instead of reopening it.\n\n## Links\n\nThe catalog derives from the stakeholder map, because each driver exists to serve a named actor. The requirements catalog derives from this catalog in turn, so the chain stakeholder \u2192 driver \u2192 requirement \u2192 solution is unbroken. The objectives are phrased as testable outcomes, which is why the requirements that follow can each name a gate rather than an intention.\n\n## Document\n\nThe document records the drivers as the plan's \u00a71 objective and \u00a73 scope state them, dated to the retrospective. It does not invent a new driver: the six are the plan's own reasons for the eleven tables, the five crates and the two apps. The objectives are the ones the \u00a77 gate can fail, which is the property that makes this catalog useful rather than decorative.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "2316afce4f854ab452610e437c289afd836a2c6c8d764bfe4327d0e1f4fd68b6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:06.645905Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-dd36-74d7-9b55-8da0060364f3",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-c608-7468-8068-fbf0d55e7728",
      "document_id": "01a22785-c608-7468-8068-fbf0d55e7728",
      "sha256": "2316afce4f854ab452610e437c289afd836a2c6c8d764bfe4327d0e1f4fd68b6"
    },
    "sha256": "2316afce4f854ab452610e437c289afd836a2c6c8d764bfe4327d0e1f4fd68b6",
    "size_bytes": 1728
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1728,
  "status": "active",
  "title": "Driver/goal/objective \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:06.645905Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Business capability map \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective diagram for S02, authored 2026-11-26. Phase b, plateau hld, kind diagram; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nSeven capabilities make the skeleton a platform rather than a crate pile. Tenancy isolation and identity are the entry capabilities; job execution and realtime events are the runtime capabilities the gates exercise; audit, entitlement and operability are the trust capabilities that make the rest safe to expose. Each capability names the outcome it enables, so a later slice can ask which capability it consumes instead of which function it calls.\n\n## Links\n\nThe map derives from the solution concept and from the requirements catalog: every capability is carried by named components and every requirement falls under a capability. The data entity catalog derives from this map, because the rows exist to serve the capabilities. This is the chain the Architecture Board reviews: stakeholder \u2192 driver \u2192 requirement \u2192 component \u2192 capability \u2192 data.\n\n## Document\n\nThe document records the capability view as the plan's \u00a73 scope and \u00a75 deliverables imply it. The retrospective states one limit: operability is level 2, not level 1, because S02 ships health and metrics but not the dashboards or alerts that S14 and T11 own. That distinction keeps the map from claiming a monitoring capability the skeleton does not deliver.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "e97ba37cf10b13bf28bfc6f58c29d975700a62db3cea47e345c00a6c8ee87ae5",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.287547Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e39c-755b-94e8-2466cd2a0559",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22786-1be6-73fd-967d-4213dfcca0ec",
      "document_id": "01a22786-1be6-73fd-967d-4213dfcca0ec",
      "sha256": "e97ba37cf10b13bf28bfc6f58c29d975700a62db3cea47e345c00a6c8ee87ae5"
    },
    "sha256": "e97ba37cf10b13bf28bfc6f58c29d975700a62db3cea47e345c00a6c8ee87ae5",
    "size_bytes": 1563
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1563,
  "status": "active",
  "title": "Business capability map \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:08.287547Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Business capability map \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective diagram for S02, authored 2026-11-26. Phase b, plateau hld, kind diagram; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nSeven capabilities make the skeleton a platform rather than a crate pile. Tenancy isolation and identity are the entry capabilities; job execution and realtime events are the runtime capabilities the gates exercise; audit, entitlement and operability are the trust capabilities that make the rest safe to expose. Each capability names the outcome it enables, so a later slice can ask which capability it consumes instead of which function it calls.\n\n## Links\n\nThe map derives from the solution concept and from the requirements catalog: every capability is carried by named components and every requirement falls under a capability. The data entity catalog derives from this map, because the rows exist to serve the capabilities. This is the chain the Architecture Board reviews: stakeholder \u2192 driver \u2192 requirement \u2192 component \u2192 capability \u2192 data.\n\n## Document\n\nThe document records the capability view as the plan's \u00a73 scope and \u00a75 deliverables imply it. The retrospective states one limit: operability is level 2, not level 1, because S02 ships health and metrics but not the dashboards or alerts that S14 and T11 own. That distinction keeps the map from claiming a monitoring capability the skeleton does not deliver.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "e97ba37cf10b13bf28bfc6f58c29d975700a62db3cea47e345c00a6c8ee87ae5",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.287547Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e39c-755b-94e8-2466cd2a0559",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22786-1be6-73fd-967d-4213dfcca0ec",
      "document_id": "01a22786-1be6-73fd-967d-4213dfcca0ec",
      "sha256": "e97ba37cf10b13bf28bfc6f58c29d975700a62db3cea47e345c00a6c8ee87ae5"
    },
    "sha256": "e97ba37cf10b13bf28bfc6f58c29d975700a62db3cea47e345c00a6c8ee87ae5",
    "size_bytes": 1563
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1563,
  "status": "active",
  "title": "Business capability map \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:08.287547Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Requirements catalog \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26. Phase a, plateau psa, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a. Each requirement names the gate that can fail it.\n\n## Entries\n\nTen requirements cover the skeleton. The first two make tenancy structural: eleven tables and forced row-level security, including the owner role. The next two make identity and entitlement fail closed: OIDC with a dev path that production refuses, and a licence row whose absence is a typed refusal. The job requirements are the core of issue #2: claim with a fenced lease, kill and reclaim, and the two-worker proof that a long handler runs exactly once. The last three make the surface observable and honest: SSE replay by Last-Event-ID, an append-only audit, and a served contract that matches its committed lock.\n\n## Links\n\nThe catalog derives from the driver/goal/objective catalog: every requirement is traceable to one of the six drivers. The solution concept realizes this catalog, and the data entity catalog names the tables the first requirement fixes. The acceptance manifest acceptance/programme/S02.toml is the executable form of these ten gates, so the requirement set and the verifier cannot drift silently.\n\n## Document\n\nThe document records the requirements as the plan's \u00a75 deliverables and \u00a77 gate state them, dated to the retrospective. It adds no requirement the plan does not already carry, and it removes none: the two-worker proof is issue #2's P2 and is listed explicitly rather than folded into the generic kill gate. That separation matters, because the kill proof and the long-handler proof fail for different reasons.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "76507a77b39f3430e3d9e4212497b508914315600ab6184f42071115c13a3ba9",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.284298Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e39c-7481-8d14-547f12bc63f6",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-e300-7178-8a82-559d1e08367d",
      "document_id": "01a22785-e300-7178-8a82-559d1e08367d",
      "sha256": "76507a77b39f3430e3d9e4212497b508914315600ab6184f42071115c13a3ba9"
    },
    "sha256": "76507a77b39f3430e3d9e4212497b508914315600ab6184f42071115c13a3ba9",
    "size_bytes": 1828
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1828,
  "status": "active",
  "title": "Requirements catalog \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:08.284298Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements catalog \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26. Phase a, plateau psa, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a. Each requirement names the gate that can fail it.\n\n## Entries\n\nTen requirements cover the skeleton. The first two make tenancy structural: eleven tables and forced row-level security, including the owner role. The next two make identity and entitlement fail closed: OIDC with a dev path that production refuses, and a licence row whose absence is a typed refusal. The job requirements are the core of issue #2: claim with a fenced lease, kill and reclaim, and the two-worker proof that a long handler runs exactly once. The last three make the surface observable and honest: SSE replay by Last-Event-ID, an append-only audit, and a served contract that matches its committed lock.\n\n## Links\n\nThe catalog derives from the driver/goal/objective catalog: every requirement is traceable to one of the six drivers. The solution concept realizes this catalog, and the data entity catalog names the tables the first requirement fixes. The acceptance manifest acceptance/programme/S02.toml is the executable form of these ten gates, so the requirement set and the verifier cannot drift silently.\n\n## Document\n\nThe document records the requirements as the plan's \u00a75 deliverables and \u00a77 gate state them, dated to the retrospective. It adds no requirement the plan does not already carry, and it removes none: the two-worker proof is issue #2's P2 and is listed explicitly rather than folded into the generic kill gate. That separation matters, because the kill proof and the long-handler proof fail for different reasons.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "76507a77b39f3430e3d9e4212497b508914315600ab6184f42071115c13a3ba9",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.284298Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e39c-7481-8d14-547f12bc63f6",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-e300-7178-8a82-559d1e08367d",
      "document_id": "01a22785-e300-7178-8a82-559d1e08367d",
      "sha256": "76507a77b39f3430e3d9e4212497b508914315600ab6184f42071115c13a3ba9"
    },
    "sha256": "76507a77b39f3430e3d9e4212497b508914315600ab6184f42071115c13a3ba9",
    "size_bytes": 1828
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1828,
  "status": "active",
  "title": "Requirements catalog \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:08.284298Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Data entity catalog \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26. Phase c, plateau hld, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nEleven tables carry the skeleton. Tenant is the root and carries no row-level security because it is the aggregate the rest hang from; every other table carries tenant_id and a forced policy. Event is both the outbox and the SSE source, so its sequence is the resume key. Job is the leased unit, with status, attempts and lease_expires_at as the columns the proofs read. Audit and action_invocation are the evidence tables; idempotency_key is the replay guard; app_licence is the entitlement row the gate reads.\n\n## Links\n\nThe catalog derives from the capability map and from the solution concept: every table serves a named capability and is read or written by a named component. The technology standards record the engine, the role model and the policy shape these tables require. The tenancy column is the join between this catalog and the RLS requirement, which is why the two are reviewed together.\n\n## Document\n\nThe document records the data entities as the plan's \u00a75 deliverables fix them: exactly eleven platform tables, not a table per feature. The retrospective adds the tenancy rule each row carries, because that rule is what makes the catalog auditable: a table without tenant_id would be a hole in the isolation gate, and naming it here makes the hole visible before it is built.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "da41303d6031e6a262793a220378ca7989c0900789e6a93437dca91588a0c9ed",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.288099Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e39c-728b-8db8-6b5b387e0ee1",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22786-3800-77ae-923f-5c851d22f24f",
      "document_id": "01a22786-3800-77ae-923f-5c851d22f24f",
      "sha256": "da41303d6031e6a262793a220378ca7989c0900789e6a93437dca91588a0c9ed"
    },
    "sha256": "da41303d6031e6a262793a220378ca7989c0900789e6a93437dca91588a0c9ed",
    "size_bytes": 1621
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1621,
  "status": "active",
  "title": "Data entity catalog \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:08.288099Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data entity catalog \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26. Phase c, plateau hld, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nEleven tables carry the skeleton. Tenant is the root and carries no row-level security because it is the aggregate the rest hang from; every other table carries tenant_id and a forced policy. Event is both the outbox and the SSE source, so its sequence is the resume key. Job is the leased unit, with status, attempts and lease_expires_at as the columns the proofs read. Audit and action_invocation are the evidence tables; idempotency_key is the replay guard; app_licence is the entitlement row the gate reads.\n\n## Links\n\nThe catalog derives from the capability map and from the solution concept: every table serves a named capability and is read or written by a named component. The technology standards record the engine, the role model and the policy shape these tables require. The tenancy column is the join between this catalog and the RLS requirement, which is why the two are reviewed together.\n\n## Document\n\nThe document records the data entities as the plan's \u00a75 deliverables fix them: exactly eleven platform tables, not a table per feature. The retrospective adds the tenancy rule each row carries, because that rule is what makes the catalog auditable: a table without tenant_id would be a hole in the isolation gate, and naming it here makes the hole visible before it is built.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "da41303d6031e6a262793a220378ca7989c0900789e6a93437dca91588a0c9ed",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.288099Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e39c-728b-8db8-6b5b387e0ee1",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22786-3800-77ae-923f-5c851d22f24f",
      "document_id": "01a22786-3800-77ae-923f-5c851d22f24f",
      "sha256": "da41303d6031e6a262793a220378ca7989c0900789e6a93437dca91588a0c9ed"
    },
    "sha256": "da41303d6031e6a262793a220378ca7989c0900789e6a93437dca91588a0c9ed",
    "size_bytes": 1621
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1621,
  "status": "active",
  "title": "Data entity catalog \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:08.288099Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Solution concept \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective diagram for S02, authored 2026-11-26. Phase a, plateau psa, kind diagram; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nTwelve components and edges describe the skeleton. One binary exposes four subcommands and serves the API; five crates divide the store, auth, API, domain and error surfaces; two apps reserve the web and server edges. Postgres 18 is the record and the only place tenancy is enforced; Redis Streams is a nudge, not a second record; Keycloak and the licences service are consumed, never configured here. The job runner and the SSE stream are the two stateful components the gates exercise, and the audit writer is the append-only edge every decision depends on.\n\n## Links\n\nThe diagram realizes the requirements catalog: each component names the requirements it carries, and each requirement has at least one component. It derives from the business capability map in the next phase, because the capabilities are what the components exist to provide. The data entity catalog names the rows these components read and write, so the component picture and the data picture cannot tell different stories.\n\n## Document\n\nThe document records the solution as the plan's \u00a75 deliverables describe it. The retrospective makes one boundary explicit: the worker is a process over the same binary and the same database, not a separate service, so a restart is a process restart and the lease is the only coordination primitive. That is the design the kill and two-worker proofs exercise, and it is why the proofs can run as real child processes against a real Postgres.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "30dafc109d8460abc848ca4f7de1c5e6c7475bd00db7a96d1e5955aafbe6456f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.306105Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e3ae-7613-b596-261f65287716",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-feb9-7733-81a9-357482bf5187",
      "document_id": "01a22785-feb9-7733-81a9-357482bf5187",
      "sha256": "30dafc109d8460abc848ca4f7de1c5e6c7475bd00db7a96d1e5955aafbe6456f"
    },
    "sha256": "30dafc109d8460abc848ca4f7de1c5e6c7475bd00db7a96d1e5955aafbe6456f",
    "size_bytes": 1776
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1776,
  "status": "active",
  "title": "Solution concept \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:08.306105Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution concept \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective diagram for S02, authored 2026-11-26. Phase a, plateau psa, kind diagram; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nTwelve components and edges describe the skeleton. One binary exposes four subcommands and serves the API; five crates divide the store, auth, API, domain and error surfaces; two apps reserve the web and server edges. Postgres 18 is the record and the only place tenancy is enforced; Redis Streams is a nudge, not a second record; Keycloak and the licences service are consumed, never configured here. The job runner and the SSE stream are the two stateful components the gates exercise, and the audit writer is the append-only edge every decision depends on.\n\n## Links\n\nThe diagram realizes the requirements catalog: each component names the requirements it carries, and each requirement has at least one component. It derives from the business capability map in the next phase, because the capabilities are what the components exist to provide. The data entity catalog names the rows these components read and write, so the component picture and the data picture cannot tell different stories.\n\n## Document\n\nThe document records the solution as the plan's \u00a75 deliverables describe it. The retrospective makes one boundary explicit: the worker is a process over the same binary and the same database, not a separate service, so a restart is a process restart and the lease is the only coordination primitive. That is the design the kill and two-worker proofs exercise, and it is why the proofs can run as real child processes against a real Postgres.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "30dafc109d8460abc848ca4f7de1c5e6c7475bd00db7a96d1e5955aafbe6456f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.306105Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e3ae-7613-b596-261f65287716",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-feb9-7733-81a9-357482bf5187",
      "document_id": "01a22785-feb9-7733-81a9-357482bf5187",
      "sha256": "30dafc109d8460abc848ca4f7de1c5e6c7475bd00db7a96d1e5955aafbe6456f"
    },
    "sha256": "30dafc109d8460abc848ca4f7de1c5e6c7475bd00db7a96d1e5955aafbe6456f",
    "size_bytes": 1776
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1776,
  "status": "active",
  "title": "Solution concept \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:08.306105Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Technology standards \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26. Phase d, plateau hld, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nEight standards make the skeleton reproducible. Rust 2024 with unsafe forbidden and sqlx over Postgres 18 are the language and engine choices; forced row-level security is the policy standard the data catalog depends on. Redis Streams is deliberately a nudge rather than a record, and the OpenAPI lock is deliberately a gate rather than a document. Axum with RFC 9457, tracing and metrics, and a one-command compose loop complete the developer and operator surfaces.\n\n## Links\n\nThe standards derive from the data entity catalog: the engine, the role model and the policy shape exist because the eleven tables require them. The solution concept realizes these standards in its components. This is the last artefact of the set, so it closes the chain that began at the stakeholder map; every earlier artefact is reachable from here through the links.\n\n## Document\n\nThe document records the standards as the plan's \u00a74 source material and \u00a75 deliverables state them. The retrospective marks one standard as load-bearing for the proofs: the lease is a database row with an expiry, not an in-memory timer, which is why a killed worker's work can be reclaimed by another process. That is a technology choice with a testable consequence, not a preference.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c4c235f64f614ddafc212131e800f9d880e0eab15613abae0770c65f1de4cd96",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:09.522735Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e879-716e-814e-ce14a0238d52",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22786-51e3-774f-ab6e-6ecdb4836cf1",
      "document_id": "01a22786-51e3-774f-ab6e-6ecdb4836cf1",
      "sha256": "c4c235f64f614ddafc212131e800f9d880e0eab15613abae0770c65f1de4cd96"
    },
    "sha256": "c4c235f64f614ddafc212131e800f9d880e0eab15613abae0770c65f1de4cd96",
    "size_bytes": 1577
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1577,
  "status": "active",
  "title": "Technology standards \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:09.522735Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Technology standards \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26. Phase d, plateau hld, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nEight standards make the skeleton reproducible. Rust 2024 with unsafe forbidden and sqlx over Postgres 18 are the language and engine choices; forced row-level security is the policy standard the data catalog depends on. Redis Streams is deliberately a nudge rather than a record, and the OpenAPI lock is deliberately a gate rather than a document. Axum with RFC 9457, tracing and metrics, and a one-command compose loop complete the developer and operator surfaces.\n\n## Links\n\nThe standards derive from the data entity catalog: the engine, the role model and the policy shape exist because the eleven tables require them. The solution concept realizes these standards in its components. This is the last artefact of the set, so it closes the chain that began at the stakeholder map; every earlier artefact is reachable from here through the links.\n\n## Document\n\nThe document records the standards as the plan's \u00a74 source material and \u00a75 deliverables state them. The retrospective marks one standard as load-bearing for the proofs: the lease is a database row with an expiry, not an in-memory timer, which is why a killed worker's work can be reclaimed by another process. That is a technology choice with a testable consequence, not a preference.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c4c235f64f614ddafc212131e800f9d880e0eab15613abae0770c65f1de4cd96",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:09.522735Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e879-716e-814e-ce14a0238d52",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22786-51e3-774f-ab6e-6ecdb4836cf1",
      "document_id": "01a22786-51e3-774f-ab6e-6ecdb4836cf1",
      "sha256": "c4c235f64f614ddafc212131e800f9d880e0eab15613abae0770c65f1de4cd96"
    },
    "sha256": "c4c235f64f614ddafc212131e800f9d880e0eab15613abae0770c65f1de4cd96",
    "size_bytes": 1577
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1577,
  "status": "active",
  "title": "Technology standards \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:09.522735Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective matrix artefact for T0, authored 2026-11-26 from the snapshot and the rework note docs/evidence/rework/T0.md. Phase a, plateau psa, kind matrix. The approved row it re-versions is 01a20235-b523-700a-93e5-cfe7331dd2fe, whose document is 01a20235-c37d-7769-ac95-51bfa7adc2e6, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe matrix carries six entries. The programme architect authors and re-versions the A\u2013D set; the Architecture Board reviews the seven artefacts and holds the A\u2013D gate; conveyor-approver approves the statement, the delivery contract and the scope baseline and is distinct from the requester; the delivery jobs of the first software departments bind positions to immutable releases; later V2 slices T1, T2, T3 and T13 consume the spine and the action contracts unchanged; the agent platform presents cards and approvals as a front end and never runs a conveyor job.\n\n## Links\n\nThe artefact carries one typed edge: Requirements Catalog \u2014 T0 Model and contracts (Phase A) as dependency. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that the requirements bind the actors named here.\n\n## Document\n\nPurpose: place the actors of the organisation spine so each concern has a named owner and a stated engagement. Scope: the stakeholders of the model, the invariants and the action contracts. The map is reconstructed retrospectively from the roles the record carries rather than from a live elicitation; the 2026-11-21 reconstitution and the standing delegation are the provenance.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "585ccaec436fdf5a07a8fc5966b1c690cf22d9507852da1f1ee866f19edc506b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:11.806886Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-f15a-758d-852c-de1fd9c8fa09",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-435d-70a9-82a4-cae8ea1bfc4c",
      "document_id": "01a22787-435d-70a9-82a4-cae8ea1bfc4c",
      "sha256": "585ccaec436fdf5a07a8fc5966b1c690cf22d9507852da1f1ee866f19edc506b"
    },
    "sha256": "585ccaec436fdf5a07a8fc5966b1c690cf22d9507852da1f1ee866f19edc506b",
    "size_bytes": 1707
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1707,
  "status": "active",
  "title": "Stakeholder Map \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:11.806886Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective matrix artefact for T0, authored 2026-11-26 from the snapshot and the rework note docs/evidence/rework/T0.md. Phase a, plateau psa, kind matrix. The approved row it re-versions is 01a20235-b523-700a-93e5-cfe7331dd2fe, whose document is 01a20235-c37d-7769-ac95-51bfa7adc2e6, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe matrix carries six entries. The programme architect authors and re-versions the A\u2013D set; the Architecture Board reviews the seven artefacts and holds the A\u2013D gate; conveyor-approver approves the statement, the delivery contract and the scope baseline and is distinct from the requester; the delivery jobs of the first software departments bind positions to immutable releases; later V2 slices T1, T2, T3 and T13 consume the spine and the action contracts unchanged; the agent platform presents cards and approvals as a front end and never runs a conveyor job.\n\n## Links\n\nThe artefact carries one typed edge: Requirements Catalog \u2014 T0 Model and contracts (Phase A) as dependency. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that the requirements bind the actors named here.\n\n## Document\n\nPurpose: place the actors of the organisation spine so each concern has a named owner and a stated engagement. Scope: the stakeholders of the model, the invariants and the action contracts. The map is reconstructed retrospectively from the roles the record carries rather than from a live elicitation; the 2026-11-21 reconstitution and the standing delegation are the provenance.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "585ccaec436fdf5a07a8fc5966b1c690cf22d9507852da1f1ee866f19edc506b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:11.806886Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-f15a-758d-852c-de1fd9c8fa09",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-435d-70a9-82a4-cae8ea1bfc4c",
      "document_id": "01a22787-435d-70a9-82a4-cae8ea1bfc4c",
      "sha256": "585ccaec436fdf5a07a8fc5966b1c690cf22d9507852da1f1ee866f19edc506b"
    },
    "sha256": "585ccaec436fdf5a07a8fc5966b1c690cf22d9507852da1f1ee866f19edc506b",
    "size_bytes": 1707
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1707,
  "status": "active",
  "title": "Stakeholder Map \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:11.806886Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Stakeholder map \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective matrix for S02, authored 2026-11-26 from the slice plan docs/plans/slices/S02-skeleton.md and the recorded acts in docs/evidence/rework/S02/transcript.jsonl. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nThe matrix places six actors on the influence, interest and engagement axes. The programme owner decides the tranche-1 authorisation and accepts the skeleton boundary; the programme architect is responsible for the retrospective record; the Architecture Board approves the artefact set and the delivery contract. The S02 executor builds the workspace and proves the tenant-isolation and kill gates; later slices consume the store, auth and API surfaces unchanged; tenant administrators depend on isolation and fail-closed login being real rather than declared.\n\n## Links\n\nThe matrix carries one typed edge to the requirements catalog as a dependency, because what the stakeholders need from the skeleton is fixed by the ten requirements that follow. No artefact is an orphan: every other document in this pack names at least one sibling, and the solution concept realizes the requirements catalog that this edge points at.\n\n## Document\n\nThe document is the stakeholder page the artefact standard reads. It is retrospective and dated 2026-11-26: it records the actors of a skeleton delivered before the rework, not a new engagement. The engagement values are the ones the plan's \u00a73 scope and \u00a77 gate imply, and the named consumers are the slices the plan says inherit the skeleton without a fork.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4c9929851d26ce10988d98a6643d6e743cbb3c1e9864b2887d808495b6914bc6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:06.647330Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-dd36-778f-bf9e-f5c27d31b533",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-aa83-70a5-a060-a6d228b67ea4",
      "document_id": "01a22785-aa83-70a5-a060-a6d228b67ea4",
      "sha256": "4c9929851d26ce10988d98a6643d6e743cbb3c1e9864b2887d808495b6914bc6"
    },
    "sha256": "4c9929851d26ce10988d98a6643d6e743cbb3c1e9864b2887d808495b6914bc6",
    "size_bytes": 1755
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:11.808630Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1755,
  "status": "active",
  "title": "Stakeholder map \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:11.808630Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder map \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective matrix for S02, authored 2026-11-26 from the slice plan docs/plans/slices/S02-skeleton.md and the recorded acts in docs/evidence/rework/S02/transcript.jsonl. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nThe matrix places six actors on the influence, interest and engagement axes. The programme owner decides the tranche-1 authorisation and accepts the skeleton boundary; the programme architect is responsible for the retrospective record; the Architecture Board approves the artefact set and the delivery contract. The S02 executor builds the workspace and proves the tenant-isolation and kill gates; later slices consume the store, auth and API surfaces unchanged; tenant administrators depend on isolation and fail-closed login being real rather than declared.\n\n## Links\n\nThe matrix carries one typed edge to the requirements catalog as a dependency, because what the stakeholders need from the skeleton is fixed by the ten requirements that follow. No artefact is an orphan: every other document in this pack names at least one sibling, and the solution concept realizes the requirements catalog that this edge points at.\n\n## Document\n\nThe document is the stakeholder page the artefact standard reads. It is retrospective and dated 2026-11-26: it records the actors of a skeleton delivered before the rework, not a new engagement. The engagement values are the ones the plan's \u00a73 scope and \u00a77 gate imply, and the named consumers are the slices the plan says inherit the skeleton without a fork.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4c9929851d26ce10988d98a6643d6e743cbb3c1e9864b2887d808495b6914bc6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:06.647330Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-dd36-778f-bf9e-f5c27d31b533",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-aa83-70a5-a060-a6d228b67ea4",
      "document_id": "01a22785-aa83-70a5-a060-a6d228b67ea4",
      "sha256": "4c9929851d26ce10988d98a6643d6e743cbb3c1e9864b2887d808495b6914bc6"
    },
    "sha256": "4c9929851d26ce10988d98a6643d6e743cbb3c1e9864b2887d808495b6914bc6",
    "size_bytes": 1755
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:11.808630Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1755,
  "status": "active",
  "title": "Stakeholder map \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:11.808630Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Driver/goal/objective \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26 from the slice plan and the delivered workspace. Phase a, plateau psa, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nSix drivers anchor the skeleton. Two tenants must share one product without a fork, so isolation is forced in the database rather than remembered in the application. Long agent work must survive a worker death, so the job lease is renewed and reclaimed rather than trusted. The UI must replay what happened, so the event stream is ordered and resumable. A licence must fail closed, and the audit must stay append-only, because both are decision evidence. The sixth driver is the programme's: the boundary must be stable enough that S03, S04 and S06 build on it instead of reopening it.\n\n## Links\n\nThe catalog derives from the stakeholder map, because each driver exists to serve a named actor. The requirements catalog derives from this catalog in turn, so the chain stakeholder \u2192 driver \u2192 requirement \u2192 solution is unbroken. The objectives are phrased as testable outcomes, which is why the requirements that follow can each name a gate rather than an intention.\n\n## Document\n\nThe document records the drivers as the plan's \u00a71 objective and \u00a73 scope state them, dated to the retrospective. It does not invent a new driver: the six are the plan's own reasons for the eleven tables, the five crates and the two apps. The objectives are the ones the \u00a77 gate can fail, which is the property that makes this catalog useful rather than decorative.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "2316afce4f854ab452610e437c289afd836a2c6c8d764bfe4327d0e1f4fd68b6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:06.645905Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-dd36-74d7-9b55-8da0060364f3",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-c608-7468-8068-fbf0d55e7728",
      "document_id": "01a22785-c608-7468-8068-fbf0d55e7728",
      "sha256": "2316afce4f854ab452610e437c289afd836a2c6c8d764bfe4327d0e1f4fd68b6"
    },
    "sha256": "2316afce4f854ab452610e437c289afd836a2c6c8d764bfe4327d0e1f4fd68b6",
    "size_bytes": 1728
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:12.488682Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1728,
  "status": "active",
  "title": "Driver/goal/objective \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:12.488682Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/goal/objective \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26 from the slice plan and the delivered workspace. Phase a, plateau psa, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nSix drivers anchor the skeleton. Two tenants must share one product without a fork, so isolation is forced in the database rather than remembered in the application. Long agent work must survive a worker death, so the job lease is renewed and reclaimed rather than trusted. The UI must replay what happened, so the event stream is ordered and resumable. A licence must fail closed, and the audit must stay append-only, because both are decision evidence. The sixth driver is the programme's: the boundary must be stable enough that S03, S04 and S06 build on it instead of reopening it.\n\n## Links\n\nThe catalog derives from the stakeholder map, because each driver exists to serve a named actor. The requirements catalog derives from this catalog in turn, so the chain stakeholder \u2192 driver \u2192 requirement \u2192 solution is unbroken. The objectives are phrased as testable outcomes, which is why the requirements that follow can each name a gate rather than an intention.\n\n## Document\n\nThe document records the drivers as the plan's \u00a71 objective and \u00a73 scope state them, dated to the retrospective. It does not invent a new driver: the six are the plan's own reasons for the eleven tables, the five crates and the two apps. The objectives are the ones the \u00a77 gate can fail, which is the property that makes this catalog useful rather than decorative.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "2316afce4f854ab452610e437c289afd836a2c6c8d764bfe4327d0e1f4fd68b6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:06.645905Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-dd36-74d7-9b55-8da0060364f3",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-c608-7468-8068-fbf0d55e7728",
      "document_id": "01a22785-c608-7468-8068-fbf0d55e7728",
      "sha256": "2316afce4f854ab452610e437c289afd836a2c6c8d764bfe4327d0e1f4fd68b6"
    },
    "sha256": "2316afce4f854ab452610e437c289afd836a2c6c8d764bfe4327d0e1f4fd68b6",
    "size_bytes": 1728
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:12.488682Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1728,
  "status": "active",
  "title": "Driver/goal/objective \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:12.488682Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Requirements catalog \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26. Phase a, plateau psa, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a. Each requirement names the gate that can fail it.\n\n## Entries\n\nTen requirements cover the skeleton. The first two make tenancy structural: eleven tables and forced row-level security, including the owner role. The next two make identity and entitlement fail closed: OIDC with a dev path that production refuses, and a licence row whose absence is a typed refusal. The job requirements are the core of issue #2: claim with a fenced lease, kill and reclaim, and the two-worker proof that a long handler runs exactly once. The last three make the surface observable and honest: SSE replay by Last-Event-ID, an append-only audit, and a served contract that matches its committed lock.\n\n## Links\n\nThe catalog derives from the driver/goal/objective catalog: every requirement is traceable to one of the six drivers. The solution concept realizes this catalog, and the data entity catalog names the tables the first requirement fixes. The acceptance manifest acceptance/programme/S02.toml is the executable form of these ten gates, so the requirement set and the verifier cannot drift silently.\n\n## Document\n\nThe document records the requirements as the plan's \u00a75 deliverables and \u00a77 gate state them, dated to the retrospective. It adds no requirement the plan does not already carry, and it removes none: the two-worker proof is issue #2's P2 and is listed explicitly rather than folded into the generic kill gate. That separation matters, because the kill proof and the long-handler proof fail for different reasons.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "76507a77b39f3430e3d9e4212497b508914315600ab6184f42071115c13a3ba9",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.284298Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e39c-7481-8d14-547f12bc63f6",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-e300-7178-8a82-559d1e08367d",
      "document_id": "01a22785-e300-7178-8a82-559d1e08367d",
      "sha256": "76507a77b39f3430e3d9e4212497b508914315600ab6184f42071115c13a3ba9"
    },
    "sha256": "76507a77b39f3430e3d9e4212497b508914315600ab6184f42071115c13a3ba9",
    "size_bytes": 1828
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:13.581124Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1828,
  "status": "active",
  "title": "Requirements catalog \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:13.581124Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements catalog \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26. Phase a, plateau psa, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a. Each requirement names the gate that can fail it.\n\n## Entries\n\nTen requirements cover the skeleton. The first two make tenancy structural: eleven tables and forced row-level security, including the owner role. The next two make identity and entitlement fail closed: OIDC with a dev path that production refuses, and a licence row whose absence is a typed refusal. The job requirements are the core of issue #2: claim with a fenced lease, kill and reclaim, and the two-worker proof that a long handler runs exactly once. The last three make the surface observable and honest: SSE replay by Last-Event-ID, an append-only audit, and a served contract that matches its committed lock.\n\n## Links\n\nThe catalog derives from the driver/goal/objective catalog: every requirement is traceable to one of the six drivers. The solution concept realizes this catalog, and the data entity catalog names the tables the first requirement fixes. The acceptance manifest acceptance/programme/S02.toml is the executable form of these ten gates, so the requirement set and the verifier cannot drift silently.\n\n## Document\n\nThe document records the requirements as the plan's \u00a75 deliverables and \u00a77 gate state them, dated to the retrospective. It adds no requirement the plan does not already carry, and it removes none: the two-worker proof is issue #2's P2 and is listed explicitly rather than folded into the generic kill gate. That separation matters, because the kill proof and the long-handler proof fail for different reasons.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "76507a77b39f3430e3d9e4212497b508914315600ab6184f42071115c13a3ba9",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.284298Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e39c-7481-8d14-547f12bc63f6",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-e300-7178-8a82-559d1e08367d",
      "document_id": "01a22785-e300-7178-8a82-559d1e08367d",
      "sha256": "76507a77b39f3430e3d9e4212497b508914315600ab6184f42071115c13a3ba9"
    },
    "sha256": "76507a77b39f3430e3d9e4212497b508914315600ab6184f42071115c13a3ba9",
    "size_bytes": 1828
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:13.581124Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1828,
  "status": "active",
  "title": "Requirements catalog \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:13.581124Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Data entity catalog \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26. Phase c, plateau hld, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nEleven tables carry the skeleton. Tenant is the root and carries no row-level security because it is the aggregate the rest hang from; every other table carries tenant_id and a forced policy. Event is both the outbox and the SSE source, so its sequence is the resume key. Job is the leased unit, with status, attempts and lease_expires_at as the columns the proofs read. Audit and action_invocation are the evidence tables; idempotency_key is the replay guard; app_licence is the entitlement row the gate reads.\n\n## Links\n\nThe catalog derives from the capability map and from the solution concept: every table serves a named capability and is read or written by a named component. The technology standards record the engine, the role model and the policy shape these tables require. The tenancy column is the join between this catalog and the RLS requirement, which is why the two are reviewed together.\n\n## Document\n\nThe document records the data entities as the plan's \u00a75 deliverables fix them: exactly eleven platform tables, not a table per feature. The retrospective adds the tenancy rule each row carries, because that rule is what makes the catalog auditable: a table without tenant_id would be a hole in the isolation gate, and naming it here makes the hole visible before it is built.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "da41303d6031e6a262793a220378ca7989c0900789e6a93437dca91588a0c9ed",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.288099Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e39c-728b-8db8-6b5b387e0ee1",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22786-3800-77ae-923f-5c851d22f24f",
      "document_id": "01a22786-3800-77ae-923f-5c851d22f24f",
      "sha256": "da41303d6031e6a262793a220378ca7989c0900789e6a93437dca91588a0c9ed"
    },
    "sha256": "da41303d6031e6a262793a220378ca7989c0900789e6a93437dca91588a0c9ed",
    "size_bytes": 1621
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:13.712351Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1621,
  "status": "active",
  "title": "Data entity catalog \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:13.712351Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data entity catalog \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26. Phase c, plateau hld, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nEleven tables carry the skeleton. Tenant is the root and carries no row-level security because it is the aggregate the rest hang from; every other table carries tenant_id and a forced policy. Event is both the outbox and the SSE source, so its sequence is the resume key. Job is the leased unit, with status, attempts and lease_expires_at as the columns the proofs read. Audit and action_invocation are the evidence tables; idempotency_key is the replay guard; app_licence is the entitlement row the gate reads.\n\n## Links\n\nThe catalog derives from the capability map and from the solution concept: every table serves a named capability and is read or written by a named component. The technology standards record the engine, the role model and the policy shape these tables require. The tenancy column is the join between this catalog and the RLS requirement, which is why the two are reviewed together.\n\n## Document\n\nThe document records the data entities as the plan's \u00a75 deliverables fix them: exactly eleven platform tables, not a table per feature. The retrospective adds the tenancy rule each row carries, because that rule is what makes the catalog auditable: a table without tenant_id would be a hole in the isolation gate, and naming it here makes the hole visible before it is built.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "da41303d6031e6a262793a220378ca7989c0900789e6a93437dca91588a0c9ed",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.288099Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e39c-728b-8db8-6b5b387e0ee1",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22786-3800-77ae-923f-5c851d22f24f",
      "document_id": "01a22786-3800-77ae-923f-5c851d22f24f",
      "sha256": "da41303d6031e6a262793a220378ca7989c0900789e6a93437dca91588a0c9ed"
    },
    "sha256": "da41303d6031e6a262793a220378ca7989c0900789e6a93437dca91588a0c9ed",
    "size_bytes": 1621
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:13.712351Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1621,
  "status": "active",
  "title": "Data entity catalog \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:13.712351Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Solution concept \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective diagram for S02, authored 2026-11-26. Phase a, plateau psa, kind diagram; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nTwelve components and edges describe the skeleton. One binary exposes four subcommands and serves the API; five crates divide the store, auth, API, domain and error surfaces; two apps reserve the web and server edges. Postgres 18 is the record and the only place tenancy is enforced; Redis Streams is a nudge, not a second record; Keycloak and the licences service are consumed, never configured here. The job runner and the SSE stream are the two stateful components the gates exercise, and the audit writer is the append-only edge every decision depends on.\n\n## Links\n\nThe diagram realizes the requirements catalog: each component names the requirements it carries, and each requirement has at least one component. It derives from the business capability map in the next phase, because the capabilities are what the components exist to provide. The data entity catalog names the rows these components read and write, so the component picture and the data picture cannot tell different stories.\n\n## Document\n\nThe document records the solution as the plan's \u00a75 deliverables describe it. The retrospective makes one boundary explicit: the worker is a process over the same binary and the same database, not a separate service, so a restart is a process restart and the lease is the only coordination primitive. That is the design the kill and two-worker proofs exercise, and it is why the proofs can run as real child processes against a real Postgres.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "30dafc109d8460abc848ca4f7de1c5e6c7475bd00db7a96d1e5955aafbe6456f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.306105Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e3ae-7613-b596-261f65287716",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-feb9-7733-81a9-357482bf5187",
      "document_id": "01a22785-feb9-7733-81a9-357482bf5187",
      "sha256": "30dafc109d8460abc848ca4f7de1c5e6c7475bd00db7a96d1e5955aafbe6456f"
    },
    "sha256": "30dafc109d8460abc848ca4f7de1c5e6c7475bd00db7a96d1e5955aafbe6456f",
    "size_bytes": 1776
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:13.722174Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1776,
  "status": "active",
  "title": "Solution concept \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:13.722174Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution concept \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective diagram for S02, authored 2026-11-26. Phase a, plateau psa, kind diagram; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nTwelve components and edges describe the skeleton. One binary exposes four subcommands and serves the API; five crates divide the store, auth, API, domain and error surfaces; two apps reserve the web and server edges. Postgres 18 is the record and the only place tenancy is enforced; Redis Streams is a nudge, not a second record; Keycloak and the licences service are consumed, never configured here. The job runner and the SSE stream are the two stateful components the gates exercise, and the audit writer is the append-only edge every decision depends on.\n\n## Links\n\nThe diagram realizes the requirements catalog: each component names the requirements it carries, and each requirement has at least one component. It derives from the business capability map in the next phase, because the capabilities are what the components exist to provide. The data entity catalog names the rows these components read and write, so the component picture and the data picture cannot tell different stories.\n\n## Document\n\nThe document records the solution as the plan's \u00a75 deliverables describe it. The retrospective makes one boundary explicit: the worker is a process over the same binary and the same database, not a separate service, so a restart is a process restart and the lease is the only coordination primitive. That is the design the kill and two-worker proofs exercise, and it is why the proofs can run as real child processes against a real Postgres.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "30dafc109d8460abc848ca4f7de1c5e6c7475bd00db7a96d1e5955aafbe6456f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.306105Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e3ae-7613-b596-261f65287716",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22785-feb9-7733-81a9-357482bf5187",
      "document_id": "01a22785-feb9-7733-81a9-357482bf5187",
      "sha256": "30dafc109d8460abc848ca4f7de1c5e6c7475bd00db7a96d1e5955aafbe6456f"
    },
    "sha256": "30dafc109d8460abc848ca4f7de1c5e6c7475bd00db7a96d1e5955aafbe6456f",
    "size_bytes": 1776
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:13.722174Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1776,
  "status": "active",
  "title": "Solution concept \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:13.722174Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Business capability map \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective diagram for S02, authored 2026-11-26. Phase b, plateau hld, kind diagram; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nSeven capabilities make the skeleton a platform rather than a crate pile. Tenancy isolation and identity are the entry capabilities; job execution and realtime events are the runtime capabilities the gates exercise; audit, entitlement and operability are the trust capabilities that make the rest safe to expose. Each capability names the outcome it enables, so a later slice can ask which capability it consumes instead of which function it calls.\n\n## Links\n\nThe map derives from the solution concept and from the requirements catalog: every capability is carried by named components and every requirement falls under a capability. The data entity catalog derives from this map, because the rows exist to serve the capabilities. This is the chain the Architecture Board reviews: stakeholder \u2192 driver \u2192 requirement \u2192 component \u2192 capability \u2192 data.\n\n## Document\n\nThe document records the capability view as the plan's \u00a73 scope and \u00a75 deliverables imply it. The retrospective states one limit: operability is level 2, not level 1, because S02 ships health and metrics but not the dashboards or alerts that S14 and T11 own. That distinction keeps the map from claiming a monitoring capability the skeleton does not deliver.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "e97ba37cf10b13bf28bfc6f58c29d975700a62db3cea47e345c00a6c8ee87ae5",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.287547Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e39c-755b-94e8-2466cd2a0559",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22786-1be6-73fd-967d-4213dfcca0ec",
      "document_id": "01a22786-1be6-73fd-967d-4213dfcca0ec",
      "sha256": "e97ba37cf10b13bf28bfc6f58c29d975700a62db3cea47e345c00a6c8ee87ae5"
    },
    "sha256": "e97ba37cf10b13bf28bfc6f58c29d975700a62db3cea47e345c00a6c8ee87ae5",
    "size_bytes": 1563
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:13.578300Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1563,
  "status": "active",
  "title": "Business capability map \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:13.578300Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Business capability map \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective diagram for S02, authored 2026-11-26. Phase b, plateau hld, kind diagram; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nSeven capabilities make the skeleton a platform rather than a crate pile. Tenancy isolation and identity are the entry capabilities; job execution and realtime events are the runtime capabilities the gates exercise; audit, entitlement and operability are the trust capabilities that make the rest safe to expose. Each capability names the outcome it enables, so a later slice can ask which capability it consumes instead of which function it calls.\n\n## Links\n\nThe map derives from the solution concept and from the requirements catalog: every capability is carried by named components and every requirement falls under a capability. The data entity catalog derives from this map, because the rows exist to serve the capabilities. This is the chain the Architecture Board reviews: stakeholder \u2192 driver \u2192 requirement \u2192 component \u2192 capability \u2192 data.\n\n## Document\n\nThe document records the capability view as the plan's \u00a73 scope and \u00a75 deliverables imply it. The retrospective states one limit: operability is level 2, not level 1, because S02 ships health and metrics but not the dashboards or alerts that S14 and T11 own. That distinction keeps the map from claiming a monitoring capability the skeleton does not deliver.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "e97ba37cf10b13bf28bfc6f58c29d975700a62db3cea47e345c00a6c8ee87ae5",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:08.287547Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e39c-755b-94e8-2466cd2a0559",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22786-1be6-73fd-967d-4213dfcca0ec",
      "document_id": "01a22786-1be6-73fd-967d-4213dfcca0ec",
      "sha256": "e97ba37cf10b13bf28bfc6f58c29d975700a62db3cea47e345c00a6c8ee87ae5"
    },
    "sha256": "e97ba37cf10b13bf28bfc6f58c29d975700a62db3cea47e345c00a6c8ee87ae5",
    "size_bytes": 1563
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:13.578300Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1563,
  "status": "active",
  "title": "Business capability map \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:13.578300Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Technology standards \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26. Phase d, plateau hld, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nEight standards make the skeleton reproducible. Rust 2024 with unsafe forbidden and sqlx over Postgres 18 are the language and engine choices; forced row-level security is the policy standard the data catalog depends on. Redis Streams is deliberately a nudge rather than a record, and the OpenAPI lock is deliberately a gate rather than a document. Axum with RFC 9457, tracing and metrics, and a one-command compose loop complete the developer and operator surfaces.\n\n## Links\n\nThe standards derive from the data entity catalog: the engine, the role model and the policy shape exist because the eleven tables require them. The solution concept realizes these standards in its components. This is the last artefact of the set, so it closes the chain that began at the stakeholder map; every earlier artefact is reachable from here through the links.\n\n## Document\n\nThe document records the standards as the plan's \u00a74 source material and \u00a75 deliverables state them. The retrospective marks one standard as load-bearing for the proofs: the lease is a database row with an expiry, not an in-memory timer, which is why a killed worker's work can be reclaimed by another process. That is a technology choice with a testable consequence, not a preference.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c4c235f64f614ddafc212131e800f9d880e0eab15613abae0770c65f1de4cd96",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:09.522735Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e879-716e-814e-ce14a0238d52",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22786-51e3-774f-ab6e-6ecdb4836cf1",
      "document_id": "01a22786-51e3-774f-ab6e-6ecdb4836cf1",
      "sha256": "c4c235f64f614ddafc212131e800f9d880e0eab15613abae0770c65f1de4cd96"
    },
    "sha256": "c4c235f64f614ddafc212131e800f9d880e0eab15613abae0770c65f1de4cd96",
    "size_bytes": 1577
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:14.548160Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1577,
  "status": "active",
  "title": "Technology standards \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:14.548160Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Technology standards \u2014 S02 Skeleton\n\n## Metadata\n\nRetrospective catalog for S02, authored 2026-11-26. Phase d, plateau hld, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.\n\n## Entries\n\nEight standards make the skeleton reproducible. Rust 2024 with unsafe forbidden and sqlx over Postgres 18 are the language and engine choices; forced row-level security is the policy standard the data catalog depends on. Redis Streams is deliberately a nudge rather than a record, and the OpenAPI lock is deliberately a gate rather than a document. Axum with RFC 9457, tracing and metrics, and a one-command compose loop complete the developer and operator surfaces.\n\n## Links\n\nThe standards derive from the data entity catalog: the engine, the role model and the policy shape exist because the eleven tables require them. The solution concept realizes these standards in its components. This is the last artefact of the set, so it closes the chain that began at the stakeholder map; every earlier artefact is reachable from here through the links.\n\n## Document\n\nThe document records the standards as the plan's \u00a74 source material and \u00a75 deliverables state them. The retrospective marks one standard as load-bearing for the proofs: the lease is a database row with an expiry, not an in-memory timer, which is why a killed worker's work can be reclaimed by another process. That is a technology choice with a testable consequence, not a preference.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c4c235f64f614ddafc212131e800f9d880e0eab15613abae0770c65f1de4cd96",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:09.522735Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-e879-716e-814e-ce14a0238d52",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22786-51e3-774f-ab6e-6ecdb4836cf1",
      "document_id": "01a22786-51e3-774f-ab6e-6ecdb4836cf1",
      "sha256": "c4c235f64f614ddafc212131e800f9d880e0eab15613abae0770c65f1de4cd96"
    },
    "sha256": "c4c235f64f614ddafc212131e800f9d880e0eab15613abae0770c65f1de4cd96",
    "size_bytes": 1577
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:17:14.548160Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1577,
  "status": "active",
  "title": "Technology standards \u2014 S02 Skeleton",
  "unit": null,
  "updated_at": "2026-12-14T17:17:14.548160Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:16.790818Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22785-aa83-70a5-a060-a6d228b67ea4 as a new version with the same body (sha256 4c9929851d26), then publish 01a2758e-dd36-778f-bf9e-f5c27d31b533 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-055d-7a62-8945-043618883130",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-dd36-778f-bf9e-f5c27d31b533",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-dd36-778f-bf9e-f5c27d31b533",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:16.790818Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22785-aa83-70a5-a060-a6d228b67ea4 as a new version with the same body (sha256 4c9929851d26), then publish 01a2758e-dd36-778f-bf9e-f5c27d31b533 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-055d-7a62-8945-043618883130",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-dd36-778f-bf9e-f5c27d31b533",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-dd36-778f-bf9e-f5c27d31b533",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective matrix artefact for T0, authored 2026-11-26 from the snapshot and the rework note docs/evidence/rework/T0.md. Phase a, plateau psa, kind matrix. The approved row it re-versions is 01a20235-b523-700a-93e5-cfe7331dd2fe, whose document is 01a20235-c37d-7769-ac95-51bfa7adc2e6, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe matrix carries six entries. The programme architect authors and re-versions the A\u2013D set; the Architecture Board reviews the seven artefacts and holds the A\u2013D gate; conveyor-approver approves the statement, the delivery contract and the scope baseline and is distinct from the requester; the delivery jobs of the first software departments bind positions to immutable releases; later V2 slices T1, T2, T3 and T13 consume the spine and the action contracts unchanged; the agent platform presents cards and approvals as a front end and never runs a conveyor job.\n\n## Links\n\nThe artefact carries one typed edge: Requirements Catalog \u2014 T0 Model and contracts (Phase A) as dependency. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that the requirements bind the actors named here.\n\n## Document\n\nPurpose: place the actors of the organisation spine so each concern has a named owner and a stated engagement. Scope: the stakeholders of the model, the invariants and the action contracts. The map is reconstructed retrospectively from the roles the record carries rather than from a live elicitation; the 2026-11-21 reconstitution and the standing delegation are the provenance.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "585ccaec436fdf5a07a8fc5966b1c690cf22d9507852da1f1ee866f19edc506b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:11.806886Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-f15a-758d-852c-de1fd9c8fa09",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-435d-70a9-82a4-cae8ea1bfc4c",
      "document_id": "01a22787-435d-70a9-82a4-cae8ea1bfc4c",
      "sha256": "585ccaec436fdf5a07a8fc5966b1c690cf22d9507852da1f1ee866f19edc506b"
    },
    "sha256": "585ccaec436fdf5a07a8fc5966b1c690cf22d9507852da1f1ee866f19edc506b",
    "size_bytes": 1707
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:17:16.789077Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1707,
  "status": "active",
  "title": "Stakeholder Map \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:16.789077Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective matrix artefact for T0, authored 2026-11-26 from the snapshot and the rework note docs/evidence/rework/T0.md. Phase a, plateau psa, kind matrix. The approved row it re-versions is 01a20235-b523-700a-93e5-cfe7331dd2fe, whose document is 01a20235-c37d-7769-ac95-51bfa7adc2e6, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe matrix carries six entries. The programme architect authors and re-versions the A\u2013D set; the Architecture Board reviews the seven artefacts and holds the A\u2013D gate; conveyor-approver approves the statement, the delivery contract and the scope baseline and is distinct from the requester; the delivery jobs of the first software departments bind positions to immutable releases; later V2 slices T1, T2, T3 and T13 consume the spine and the action contracts unchanged; the agent platform presents cards and approvals as a front end and never runs a conveyor job.\n\n## Links\n\nThe artefact carries one typed edge: Requirements Catalog \u2014 T0 Model and contracts (Phase A) as dependency. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that the requirements bind the actors named here.\n\n## Document\n\nPurpose: place the actors of the organisation spine so each concern has a named owner and a stated engagement. Scope: the stakeholders of the model, the invariants and the action contracts. The map is reconstructed retrospectively from the roles the record carries rather than from a live elicitation; the 2026-11-21 reconstitution and the standing delegation are the provenance.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "585ccaec436fdf5a07a8fc5966b1c690cf22d9507852da1f1ee866f19edc506b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:11.806886Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758e-f15a-758d-852c-de1fd9c8fa09",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-435d-70a9-82a4-cae8ea1bfc4c",
      "document_id": "01a22787-435d-70a9-82a4-cae8ea1bfc4c",
      "sha256": "585ccaec436fdf5a07a8fc5966b1c690cf22d9507852da1f1ee866f19edc506b"
    },
    "sha256": "585ccaec436fdf5a07a8fc5966b1c690cf22d9507852da1f1ee866f19edc506b",
    "size_bytes": 1707
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:17:16.789077Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1707,
  "status": "active",
  "title": "Stakeholder Map \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:16.789077Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:17.365577Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22785-c608-7468-8068-fbf0d55e7728 as a new version with the same body (sha256 2316afce4f85), then publish 01a2758e-dd36-74d7-9b55-8da0060364f3 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-090f-7fac-8ca3-a196d5d5a207",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-dd36-74d7-9b55-8da0060364f3",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-dd36-74d7-9b55-8da0060364f3",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:17.365577Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22785-c608-7468-8068-fbf0d55e7728 as a new version with the same body (sha256 2316afce4f85), then publish 01a2758e-dd36-74d7-9b55-8da0060364f3 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-090f-7fac-8ca3-a196d5d5a207",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-dd36-74d7-9b55-8da0060364f3",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-dd36-74d7-9b55-8da0060364f3",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:18.930903Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22785-e300-7178-8a82-559d1e08367d as a new version with the same body (sha256 76507a77b39f), then publish 01a2758e-e39c-7481-8d14-547f12bc63f6 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-0dbc-7393-ad59-577be6e242e0",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-e39c-7481-8d14-547f12bc63f6",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-e39c-7481-8d14-547f12bc63f6",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:18.930903Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22785-e300-7178-8a82-559d1e08367d as a new version with the same body (sha256 76507a77b39f), then publish 01a2758e-e39c-7481-8d14-547f12bc63f6 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-0dbc-7393-ad59-577be6e242e0",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-e39c-7481-8d14-547f12bc63f6",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-e39c-7481-8d14-547f12bc63f6",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:19.019706Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22786-1be6-73fd-967d-4213dfcca0ec as a new version with the same body (sha256 e97ba37cf10b), then publish 01a2758e-e39c-755b-94e8-2466cd2a0559 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-0e11-7b96-a686-754d80740865",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-e39c-755b-94e8-2466cd2a0559",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-e39c-755b-94e8-2466cd2a0559",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:19.019706Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22786-1be6-73fd-967d-4213dfcca0ec as a new version with the same body (sha256 e97ba37cf10b), then publish 01a2758e-e39c-755b-94e8-2466cd2a0559 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-0e11-7b96-a686-754d80740865",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-e39c-755b-94e8-2466cd2a0559",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-e39c-755b-94e8-2466cd2a0559",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:18.972395Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22785-feb9-7733-81a9-357482bf5187 as a new version with the same body (sha256 30dafc109d84), then publish 01a2758e-e3ae-7613-b596-261f65287716 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-0de0-7eae-94a3-3bbcbd6b7367",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-e3ae-7613-b596-261f65287716",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-e3ae-7613-b596-261f65287716",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:18.972395Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22785-feb9-7733-81a9-357482bf5187 as a new version with the same body (sha256 30dafc109d84), then publish 01a2758e-e3ae-7613-b596-261f65287716 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-0de0-7eae-94a3-3bbcbd6b7367",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-e3ae-7613-b596-261f65287716",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-e3ae-7613-b596-261f65287716",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:19.020378Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22786-3800-77ae-923f-5c851d22f24f as a new version with the same body (sha256 da41303d6031), then publish 01a2758e-e39c-728b-8db8-6b5b387e0ee1 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-0e12-7850-b147-7baa4a09d57a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-e39c-728b-8db8-6b5b387e0ee1",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-e39c-728b-8db8-6b5b387e0ee1",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:19.020378Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22786-3800-77ae-923f-5c851d22f24f as a new version with the same body (sha256 da41303d6031), then publish 01a2758e-e39c-728b-8db8-6b5b387e0ee1 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-0e12-7850-b147-7baa4a09d57a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-e39c-728b-8db8-6b5b387e0ee1",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-e39c-728b-8db8-6b5b387e0ee1",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:19.325441Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22786-51e3-774f-ab6e-6ecdb4836cf1 as a new version with the same body (sha256 c4c235f64f61), then publish 01a2758e-e879-716e-814e-ce14a0238d52 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-0f50-7ec4-a1b5-fb110810ded6",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-e879-716e-814e-ce14a0238d52",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-e879-716e-814e-ce14a0238d52",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:19.325441Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22786-51e3-774f-ab6e-6ecdb4836cf1 as a new version with the same body (sha256 c4c235f64f61), then publish 01a2758e-e879-716e-814e-ce14a0238d52 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-0f50-7ec4-a1b5-fb110810ded6",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-e879-716e-814e-ce14a0238d52",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-e879-716e-814e-ce14a0238d52",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:21.930884Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22787-435d-70a9-82a4-cae8ea1bfc4c as a new version with the same body (sha256 585ccaec436f), then publish 01a2758e-f15a-758d-852c-de1fd9c8fa09 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-1976-7f4c-8a97-b69dbfc4062b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-f15a-758d-852c-de1fd9c8fa09",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-f15a-758d-852c-de1fd9c8fa09",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:17:21.930884Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22787-435d-70a9-82a4-cae8ea1bfc4c as a new version with the same body (sha256 585ccaec436f), then publish 01a2758e-f15a-758d-852c-de1fd9c8fa09 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758f-1976-7f4c-8a97-b69dbfc4062b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758e-f15a-758d-852c-de1fd9c8fa09",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758e-f15a-758d-852c-de1fd9c8fa09",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for T0, authored 2026-11-26 from the snapshot and the rework note. Phase a, plateau psa, kind catalog. The approved row it re-versions is 01a2020c-f6bc-7f62-917e-9d43f1873309, whose document is 01a2020d-0326-71a1-a2f5-1de597187dc4, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries five driver-to-goal rows. D1 records that no organisation was the conveyor's own, and G1 makes the spine conveyor rows. D2 records that a live job could change under a running card, and G2 pins every run to an immutable release with a 409 refusal. D3 records the unauditable double store, and G3 applies the ownership matrix. D4 records the unextendable executor branch, and G4 puts two live kinds behind one trait. D5 records the unpinned surface, and G5 pins it in served-spec.lock.json.\n\n## Links\n\nThe artefact carries one typed edge: Stakeholder Map \u2014 T0 Model and contracts (Phase A) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge places the drivers with the actors who hold them.\n\n## Document\n\nPurpose: trace why the organisation spine, the invariants and the action contracts exist and what each is meant to achieve. Scope: the drivers and goals of the T0 model and contracts, each bound to the \u00a712 gate clause or a named invariant. It is authored retrospectively on 2026-11-26 from the spec and the rework note and does not add a goal the record does not state.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4363005c8e69ef178c90fa525714f26279eef3e6b6bfb7b90edde3518206350a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:25.740112Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-27c5-75cd-8cd4-c286ce685d51",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-66ce-7764-8df4-7afd3affdf10",
      "document_id": "01a22787-66ce-7764-8df4-7afd3affdf10",
      "sha256": "4363005c8e69ef178c90fa525714f26279eef3e6b6bfb7b90edde3518206350a"
    },
    "sha256": "4363005c8e69ef178c90fa525714f26279eef3e6b6bfb7b90edde3518206350a",
    "size_bytes": 1602
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1602,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:25.740112Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for T0, authored 2026-11-26 from the snapshot and the rework note. Phase a, plateau psa, kind catalog. The approved row it re-versions is 01a2020c-f6bc-7f62-917e-9d43f1873309, whose document is 01a2020d-0326-71a1-a2f5-1de597187dc4, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries five driver-to-goal rows. D1 records that no organisation was the conveyor's own, and G1 makes the spine conveyor rows. D2 records that a live job could change under a running card, and G2 pins every run to an immutable release with a 409 refusal. D3 records the unauditable double store, and G3 applies the ownership matrix. D4 records the unextendable executor branch, and G4 puts two live kinds behind one trait. D5 records the unpinned surface, and G5 pins it in served-spec.lock.json.\n\n## Links\n\nThe artefact carries one typed edge: Stakeholder Map \u2014 T0 Model and contracts (Phase A) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge places the drivers with the actors who hold them.\n\n## Document\n\nPurpose: trace why the organisation spine, the invariants and the action contracts exist and what each is meant to achieve. Scope: the drivers and goals of the T0 model and contracts, each bound to the \u00a712 gate clause or a named invariant. It is authored retrospectively on 2026-11-26 from the spec and the rework note and does not add a goal the record does not state.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4363005c8e69ef178c90fa525714f26279eef3e6b6bfb7b90edde3518206350a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:25.740112Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-27c5-75cd-8cd4-c286ce685d51",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-66ce-7764-8df4-7afd3affdf10",
      "document_id": "01a22787-66ce-7764-8df4-7afd3affdf10",
      "sha256": "4363005c8e69ef178c90fa525714f26279eef3e6b6bfb7b90edde3518206350a"
    },
    "sha256": "4363005c8e69ef178c90fa525714f26279eef3e6b6bfb7b90edde3518206350a",
    "size_bytes": 1602
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1602,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:25.740112Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective diagram artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a74 and \u00a710 and the rework note. Phase a, plateau psa, kind diagram. The approved row it re-versions is 01a2021b-0621-701c-bc44-cc7f3b80e429, whose document is 01a2021b-11b8-70ae-ba49-b720c4f5c327, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe diagram reads top down. An industry holds ordered departments; a department holds positions in job_catalogue; a position compiles into an immutable job_release; a tenant-scoped job_binding pins one release's hash and snapshot and names its executor; a card names the binding and a run records the binding and the resolved release. The Executor seam sits behind the binding with two live kinds and an open slug, and the action registry serves the operation surface that served-spec.lock.json pins. The decision-ladder types are shown beside the spine because T0 declares their shape.\n\n## Links\n\nThe artefact carries one typed edge: Requirements Catalog \u2014 T0 Model and contracts (Phase A) as realization. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that the diagram realises the eight requirements.\n\n## Document\n\nPurpose: show how a position becomes a pinned binding and a run, and where the executor seam and the action registry sit. Scope: the organisation spine, the release and binding chain, the Executor seam and the action-contract registry. It is a retrospective rendering of the structures the code and the spec carry, not a proposed design.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "86df9e84f5c6d7d0c09b464cf6e95953d1b98942f2928932b2e8134a0e087329",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.470083Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3278-743f-8dd7-c2c12eb12b95",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-b2b0-7634-b59b-67ca68d44635",
      "document_id": "01a22787-b2b0-7634-b59b-67ca68d44635",
      "sha256": "86df9e84f5c6d7d0c09b464cf6e95953d1b98942f2928932b2e8134a0e087329"
    },
    "sha256": "86df9e84f5c6d7d0c09b464cf6e95953d1b98942f2928932b2e8134a0e087329",
    "size_bytes": 1668
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1668,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:28.470083Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective diagram artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a74 and \u00a710 and the rework note. Phase a, plateau psa, kind diagram. The approved row it re-versions is 01a2021b-0621-701c-bc44-cc7f3b80e429, whose document is 01a2021b-11b8-70ae-ba49-b720c4f5c327, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe diagram reads top down. An industry holds ordered departments; a department holds positions in job_catalogue; a position compiles into an immutable job_release; a tenant-scoped job_binding pins one release's hash and snapshot and names its executor; a card names the binding and a run records the binding and the resolved release. The Executor seam sits behind the binding with two live kinds and an open slug, and the action registry serves the operation surface that served-spec.lock.json pins. The decision-ladder types are shown beside the spine because T0 declares their shape.\n\n## Links\n\nThe artefact carries one typed edge: Requirements Catalog \u2014 T0 Model and contracts (Phase A) as realization. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that the diagram realises the eight requirements.\n\n## Document\n\nPurpose: show how a position becomes a pinned binding and a run, and where the executor seam and the action registry sit. Scope: the organisation spine, the release and binding chain, the Executor seam and the action-contract registry. It is a retrospective rendering of the structures the code and the spec carry, not a proposed design.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "86df9e84f5c6d7d0c09b464cf6e95953d1b98942f2928932b2e8134a0e087329",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.470083Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3278-743f-8dd7-c2c12eb12b95",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-b2b0-7634-b59b-67ca68d44635",
      "document_id": "01a22787-b2b0-7634-b59b-67ca68d44635",
      "sha256": "86df9e84f5c6d7d0c09b464cf6e95953d1b98942f2928932b2e8134a0e087329"
    },
    "sha256": "86df9e84f5c6d7d0c09b464cf6e95953d1b98942f2928932b2e8134a0e087329",
    "size_bytes": 1668
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1668,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:28.470083Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Stakeholder map \u2014 T1 plan spine\n\n## Metadata\n\nRetrospective matrix for T1, authored 2026-11-26 from `docs/SPEC_V2.md` \u00a712, `migrations/0044_plan_spine.sql` and the rework transcript. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d32-7c81-8365-371217d16ef7; subject the plan spine and the MSP rows around it.\n\n## Entries\n\nSeven actors. The sponsoring group decides the tranche authorisation and the exit criteria that consume the capability. The SRO is accountable for the coherent capability and its benefits. The benefit owner holds each benefit's baseline, target, method and transition. The PM job consumes the WBS, baseline and change control rows. The Architecture Board approves the A\u2013D set and the two contracts. The delivery teams accept the WBS rows and live under the dependency edges. Operators and tenants supply the tenant configuration that defines the in-flight set.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 T1 plan spine as dependency, because the requirements fix what each actor receives from the rows and their refusals. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the plan spine so each concern has a named owner and a stated engagement. Scope: the stakeholders of the capability delivered by issue #72 and of the tranche-1 governance around it. It was reconstructed retrospectively on 2026-11-26 from the recorded roles rather than from a live elicitation, and it does not claim that any actor re-accepted the records after the 2026-11-17 close.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "a2100b04eb7d81b25367965f29175f966b744c661f98f865daad3984621dc771",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.838959Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-340c-7795-972d-88d2f3419b64",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22789-1522-73cf-95be-2e62a8eacca3",
      "document_id": "01a22789-1522-73cf-95be-2e62a8eacca3",
      "sha256": "a2100b04eb7d81b25367965f29175f966b744c661f98f865daad3984621dc771"
    },
    "sha256": "a2100b04eb7d81b25367965f29175f966b744c661f98f865daad3984621dc771",
    "size_bytes": 1689
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1689,
  "status": "active",
  "title": "Stakeholder map \u2014 T1 plan spine",
  "unit": null,
  "updated_at": "2026-12-14T17:17:28.838959Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder map \u2014 T1 plan spine\n\n## Metadata\n\nRetrospective matrix for T1, authored 2026-11-26 from `docs/SPEC_V2.md` \u00a712, `migrations/0044_plan_spine.sql` and the rework transcript. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d32-7c81-8365-371217d16ef7; subject the plan spine and the MSP rows around it.\n\n## Entries\n\nSeven actors. The sponsoring group decides the tranche authorisation and the exit criteria that consume the capability. The SRO is accountable for the coherent capability and its benefits. The benefit owner holds each benefit's baseline, target, method and transition. The PM job consumes the WBS, baseline and change control rows. The Architecture Board approves the A\u2013D set and the two contracts. The delivery teams accept the WBS rows and live under the dependency edges. Operators and tenants supply the tenant configuration that defines the in-flight set.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 T1 plan spine as dependency, because the requirements fix what each actor receives from the rows and their refusals. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the plan spine so each concern has a named owner and a stated engagement. Scope: the stakeholders of the capability delivered by issue #72 and of the tranche-1 governance around it. It was reconstructed retrospectively on 2026-11-26 from the recorded roles rather than from a live elicitation, and it does not claim that any actor re-accepted the records after the 2026-11-17 close.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "a2100b04eb7d81b25367965f29175f966b744c661f98f865daad3984621dc771",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.838959Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-340c-7795-972d-88d2f3419b64",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22789-1522-73cf-95be-2e62a8eacca3",
      "document_id": "01a22789-1522-73cf-95be-2e62a8eacca3",
      "sha256": "a2100b04eb7d81b25367965f29175f966b744c661f98f865daad3984621dc771"
    },
    "sha256": "a2100b04eb7d81b25367965f29175f966b744c661f98f865daad3984621dc771",
    "size_bytes": 1689
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1689,
  "status": "active",
  "title": "Stakeholder map \u2014 T1 plan spine",
  "unit": null,
  "updated_at": "2026-12-14T17:17:28.838959Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective capability artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a74 and the rework note. Phase b, plateau hld, kind diagram. The approved row it re-versions is 01a2023d-3076-76e9-9d03-4e96cd16fbea, whose document is 01a2023d-3f21-7255-934f-2af4d3b0061d, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe map carries seven capabilities, each with a named carrier. Organisation catalogue authors the spine; release compilation makes the release immutable; binding and pinning joins a position to one release and refuses a stale pin; executor selection serves two live kinds and registers a third without editing the run path; the action contract registry serves one declaration four ways and pins the served document; ownership enforcement keeps one record per fact; tenant configuration keeps every policy value in a versioned tenant row. Each capability is what a later slice consumes rather than rebuilds.\n\n## Links\n\nThe artefact carries two typed edges: Solution Concept Diagram \u2014 T0 Model and contracts (Phase A) and Requirements Catalog \u2014 T0 Model and contracts (Phase A), both derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edges place each capability against the structures and requirements it realises.\n\n## Document\n\nPurpose: map the business capabilities the organisation spine provides to the later slices that depend on them. Scope: the capabilities T0 installs \u2014 catalogue, release, binding, executor selection, action contracts, ownership and tenant configuration. The map is drawn from the spec's component descriptions and the carriers named in each row, so a reader can move from a capability to the code or table that answers it.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "954e075ad1955d2a966a70ed3180daa090b86e895189f4e7292717010ca3e107",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.748564Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3398-7240-baf5-cf6d55aba03d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-d7f0-754b-9ca6-c2a0732836d5",
      "document_id": "01a22787-d7f0-754b-9ca6-c2a0732836d5",
      "sha256": "954e075ad1955d2a966a70ed3180daa090b86e895189f4e7292717010ca3e107"
    },
    "sha256": "954e075ad1955d2a966a70ed3180daa090b86e895189f4e7292717010ca3e107",
    "size_bytes": 1855
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1855,
  "status": "active",
  "title": "Business Capability Map \u2014 T0 Model and contracts (Phase B)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:28.748564Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective capability artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a74 and the rework note. Phase b, plateau hld, kind diagram. The approved row it re-versions is 01a2023d-3076-76e9-9d03-4e96cd16fbea, whose document is 01a2023d-3f21-7255-934f-2af4d3b0061d, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe map carries seven capabilities, each with a named carrier. Organisation catalogue authors the spine; release compilation makes the release immutable; binding and pinning joins a position to one release and refuses a stale pin; executor selection serves two live kinds and registers a third without editing the run path; the action contract registry serves one declaration four ways and pins the served document; ownership enforcement keeps one record per fact; tenant configuration keeps every policy value in a versioned tenant row. Each capability is what a later slice consumes rather than rebuilds.\n\n## Links\n\nThe artefact carries two typed edges: Solution Concept Diagram \u2014 T0 Model and contracts (Phase A) and Requirements Catalog \u2014 T0 Model and contracts (Phase A), both derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edges place each capability against the structures and requirements it realises.\n\n## Document\n\nPurpose: map the business capabilities the organisation spine provides to the later slices that depend on them. Scope: the capabilities T0 installs \u2014 catalogue, release, binding, executor selection, action contracts, ownership and tenant configuration. The map is drawn from the spec's component descriptions and the carriers named in each row, so a reader can move from a capability to the code or table that answers it.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "954e075ad1955d2a966a70ed3180daa090b86e895189f4e7292717010ca3e107",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.748564Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3398-7240-baf5-cf6d55aba03d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-d7f0-754b-9ca6-c2a0732836d5",
      "document_id": "01a22787-d7f0-754b-9ca6-c2a0732836d5",
      "sha256": "954e075ad1955d2a966a70ed3180daa090b86e895189f4e7292717010ca3e107"
    },
    "sha256": "954e075ad1955d2a966a70ed3180daa090b86e895189f4e7292717010ca3e107",
    "size_bytes": 1855
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1855,
  "status": "active",
  "title": "Business Capability Map \u2014 T0 Model and contracts (Phase B)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:28.748564Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective data artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a74, \u00a77 and \u00a710.3 and the rework note. Phase c, plateau hld, kind catalog. The approved row it re-versions is 01a20243-b153-728c-b4b8-5cb0f270a3dd, whose document is 01a20243-be53-768a-b737-c8fddc3bae4b, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries eight rows. Industry and department hold the organisation spine; job_catalogue holds the position; job_release holds the immutable compiled release; job_binding joins the position, the release and the executor for one tenant. The decision-ladder types are declared here as the shape T2 will exercise. The Executor contract and served-spec.lock.json are data components rather than tables: the one is the internal seam, the other is the pinned action surface. Each row names its owner system and key fields so no entity is claimed by a second store.\n\n## Links\n\nThe artefact carries two typed edges: Business Capability Map \u2014 T0 Model and contracts (Phase B) and Solution Concept Diagram \u2014 T0 Model and contracts (Phase A), both derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edges tie each row to the capability and the structure it serves.\n\n## Document\n\nPurpose: name the entities and data components of the organisation spine, the ladder types and the executor seam so the repository has one entity list. Scope: the rows and pinned components T0 owns. Each row is read from the spec's data-model table or the named source file, and a concept that belongs to T1, T2 or T13 is not claimed here.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "8f16e35b42d6ed93c5ec6d992aed6c60a7e006ec5c0d5872dadc0c7c6a62438e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.746188Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3396-74e7-88d0-04f3689d5dc7",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22788-01ca-728c-aece-dcc7235edb3b",
      "document_id": "01a22788-01ca-728c-aece-dcc7235edb3b",
      "sha256": "8f16e35b42d6ed93c5ec6d992aed6c60a7e006ec5c0d5872dadc0c7c6a62438e"
    },
    "sha256": "8f16e35b42d6ed93c5ec6d992aed6c60a7e006ec5c0d5872dadc0c7c6a62438e",
    "size_bytes": 1731
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1731,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 T0 Model and contracts (Phase C)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:28.746188Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective data artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a74, \u00a77 and \u00a710.3 and the rework note. Phase c, plateau hld, kind catalog. The approved row it re-versions is 01a20243-b153-728c-b4b8-5cb0f270a3dd, whose document is 01a20243-be53-768a-b737-c8fddc3bae4b, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries eight rows. Industry and department hold the organisation spine; job_catalogue holds the position; job_release holds the immutable compiled release; job_binding joins the position, the release and the executor for one tenant. The decision-ladder types are declared here as the shape T2 will exercise. The Executor contract and served-spec.lock.json are data components rather than tables: the one is the internal seam, the other is the pinned action surface. Each row names its owner system and key fields so no entity is claimed by a second store.\n\n## Links\n\nThe artefact carries two typed edges: Business Capability Map \u2014 T0 Model and contracts (Phase B) and Solution Concept Diagram \u2014 T0 Model and contracts (Phase A), both derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edges tie each row to the capability and the structure it serves.\n\n## Document\n\nPurpose: name the entities and data components of the organisation spine, the ladder types and the executor seam so the repository has one entity list. Scope: the rows and pinned components T0 owns. Each row is read from the spec's data-model table or the named source file, and a concept that belongs to T1, T2 or T13 is not claimed here.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "8f16e35b42d6ed93c5ec6d992aed6c60a7e006ec5c0d5872dadc0c7c6a62438e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.746188Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3396-74e7-88d0-04f3689d5dc7",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22788-01ca-728c-aece-dcc7235edb3b",
      "document_id": "01a22788-01ca-728c-aece-dcc7235edb3b",
      "sha256": "8f16e35b42d6ed93c5ec6d992aed6c60a7e006ec5c0d5872dadc0c7c6a62438e"
    },
    "sha256": "8f16e35b42d6ed93c5ec6d992aed6c60a7e006ec5c0d5872dadc0c7c6a62438e",
    "size_bytes": 1731
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1731,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 T0 Model and contracts (Phase C)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:28.746188Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for T0, authored 2026-11-26 from the snapshot and the rework note. Phase a, plateau psa, kind catalog. The approved row it re-versions is 01a20211-c0b6-7ec0-8104-90a52f26d58d, whose document is 01a20211-d85f-746e-9df3-7f3aceac6820, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries eight requirements, each with its acceptance carrier. R1 owns the organisation spine; R2 makes the release immutable and pinned; R3 refuses a stale binding with 409 job_binding_stale; R4 applies one record per fact; R5 puts two live executor kinds behind one contract and proves a third registers without editing the run path; R6 pins the served action contracts; R7 fails closed on missing configuration; R8 keeps policy values in versioned tenant rows. The eight together restate the \u00a712 T0 gate as requirements.\n\n## Links\n\nThe artefact carries one typed edge: Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge traces each requirement to the goal it serves.\n\n## Document\n\nPurpose: state what the model and its contracts must meet so the seven artefacts and the delivery record can be checked against one list. Scope: organisation, immutability, ownership, executor extension and action-contract requirements. Each row names its acceptance carrier, so an auditor reads the requirement and the code or test that answers it without a second interpretation.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "7876082e078a2f99b17d93200f158a7244cf17cb2aedb0f4df068c12f915dc51",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:29.741917Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-37ae-7675-9e31-63d31777ee84",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-8cd1-7431-9685-4c19e32ecc79",
      "document_id": "01a22787-8cd1-7431-9685-4c19e32ecc79",
      "sha256": "7876082e078a2f99b17d93200f158a7244cf17cb2aedb0f4df068c12f915dc51"
    },
    "sha256": "7876082e078a2f99b17d93200f158a7244cf17cb2aedb0f4df068c12f915dc51",
    "size_bytes": 1650
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1650,
  "status": "active",
  "title": "Requirements Catalog \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:29.741917Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for T0, authored 2026-11-26 from the snapshot and the rework note. Phase a, plateau psa, kind catalog. The approved row it re-versions is 01a20211-c0b6-7ec0-8104-90a52f26d58d, whose document is 01a20211-d85f-746e-9df3-7f3aceac6820, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries eight requirements, each with its acceptance carrier. R1 owns the organisation spine; R2 makes the release immutable and pinned; R3 refuses a stale binding with 409 job_binding_stale; R4 applies one record per fact; R5 puts two live executor kinds behind one contract and proves a third registers without editing the run path; R6 pins the served action contracts; R7 fails closed on missing configuration; R8 keeps policy values in versioned tenant rows. The eight together restate the \u00a712 T0 gate as requirements.\n\n## Links\n\nThe artefact carries one typed edge: Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge traces each requirement to the goal it serves.\n\n## Document\n\nPurpose: state what the model and its contracts must meet so the seven artefacts and the delivery record can be checked against one list. Scope: organisation, immutability, ownership, executor extension and action-contract requirements. Each row names its acceptance carrier, so an auditor reads the requirement and the code or test that answers it without a second interpretation.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "7876082e078a2f99b17d93200f158a7244cf17cb2aedb0f4df068c12f915dc51",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:29.741917Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-37ae-7675-9e31-63d31777ee84",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-8cd1-7431-9685-4c19e32ecc79",
      "document_id": "01a22787-8cd1-7431-9685-4c19e32ecc79",
      "sha256": "7876082e078a2f99b17d93200f158a7244cf17cb2aedb0f4df068c12f915dc51"
    },
    "sha256": "7876082e078a2f99b17d93200f158a7244cf17cb2aedb0f4df068c12f915dc51",
    "size_bytes": 1650
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1650,
  "status": "active",
  "title": "Requirements Catalog \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:29.741917Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\nRetrospective technology artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a73, \u00a74 and \u00a710 and the rework note. Phase d, plateau hld, kind catalog. The approved row it re-versions is 01a20247-822f-74be-b5a6-0e0e160eb317, whose document is 01a20247-8e74-7417-82d4-1905cf26d80a, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries seven standards. S1 declares each action once; S2 pins the served document operation by operation in served-spec.lock.json; S3 makes the release an immutable artefact pinned like a lockfile; S4 keeps executor_kind an open slug with the registry as authority; S5 keeps routes unversioned; S6 fails closed with a named 409 class; S7 keeps policy values in versioned tenant rows. Each row names the mechanism that enforces it, so a standard is a checkable rule rather than an aspiration.\n\n## Links\n\nThe artefact carries one typed edge: Data Entity/Data Component Catalog \u2014 T0 Model and contracts (Phase C) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that each standard applies to the entities and components named there.\n\n## Document\n\nPurpose: state the technology standards the organisation spine and the action contracts follow so a later slice inherits one set of rules. Scope: action declaration, lockfile pin, immutable release, open executor kind, unversioned routes, fail-closed refusals and tenant configuration. Each standard cites its enforcement point, and a standard the code does not enforce is not listed.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "74c41f01e98e31b0b99b44dd8e1e40d8c6b398500519f399fb6be8d5892b69dc",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:30.225702Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3976-74a0-a9ea-a10a00aae44d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22788-281a-77a0-bed1-389ec16b3b71",
      "document_id": "01a22788-281a-77a0-bed1-389ec16b3b71",
      "sha256": "74c41f01e98e31b0b99b44dd8e1e40d8c6b398500519f399fb6be8d5892b69dc"
    },
    "sha256": "74c41f01e98e31b0b99b44dd8e1e40d8c6b398500519f399fb6be8d5892b69dc",
    "size_bytes": 1675
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1675,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 T0 Model and contracts (Phase D)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:30.225702Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective technology artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a73, \u00a74 and \u00a710 and the rework note. Phase d, plateau hld, kind catalog. The approved row it re-versions is 01a20247-822f-74be-b5a6-0e0e160eb317, whose document is 01a20247-8e74-7417-82d4-1905cf26d80a, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries seven standards. S1 declares each action once; S2 pins the served document operation by operation in served-spec.lock.json; S3 makes the release an immutable artefact pinned like a lockfile; S4 keeps executor_kind an open slug with the registry as authority; S5 keeps routes unversioned; S6 fails closed with a named 409 class; S7 keeps policy values in versioned tenant rows. Each row names the mechanism that enforces it, so a standard is a checkable rule rather than an aspiration.\n\n## Links\n\nThe artefact carries one typed edge: Data Entity/Data Component Catalog \u2014 T0 Model and contracts (Phase C) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that each standard applies to the entities and components named there.\n\n## Document\n\nPurpose: state the technology standards the organisation spine and the action contracts follow so a later slice inherits one set of rules. Scope: action declaration, lockfile pin, immutable release, open executor kind, unversioned routes, fail-closed refusals and tenant configuration. Each standard cites its enforcement point, and a standard the code does not enforce is not listed.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "74c41f01e98e31b0b99b44dd8e1e40d8c6b398500519f399fb6be8d5892b69dc",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:30.225702Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3976-74a0-a9ea-a10a00aae44d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22788-281a-77a0-bed1-389ec16b3b71",
      "document_id": "01a22788-281a-77a0-bed1-389ec16b3b71",
      "sha256": "74c41f01e98e31b0b99b44dd8e1e40d8c6b398500519f399fb6be8d5892b69dc"
    },
    "sha256": "74c41f01e98e31b0b99b44dd8e1e40d8c6b398500519f399fb6be8d5892b69dc",
    "size_bytes": 1675
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1675,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 T0 Model and contracts (Phase D)",
  "unit": null,
  "updated_at": "2026-12-14T17:17:30.225702Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for T0, authored 2026-11-26 from the snapshot and the rework note. Phase a, plateau psa, kind catalog. The approved row it re-versions is 01a2020c-f6bc-7f62-917e-9d43f1873309, whose document is 01a2020d-0326-71a1-a2f5-1de597187dc4, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries five driver-to-goal rows. D1 records that no organisation was the conveyor's own, and G1 makes the spine conveyor rows. D2 records that a live job could change under a running card, and G2 pins every run to an immutable release with a 409 refusal. D3 records the unauditable double store, and G3 applies the ownership matrix. D4 records the unextendable executor branch, and G4 puts two live kinds behind one trait. D5 records the unpinned surface, and G5 pins it in served-spec.lock.json.\n\n## Links\n\nThe artefact carries one typed edge: Stakeholder Map \u2014 T0 Model and contracts (Phase A) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge places the drivers with the actors who hold them.\n\n## Document\n\nPurpose: trace why the organisation spine, the invariants and the action contracts exist and what each is meant to achieve. Scope: the drivers and goals of the T0 model and contracts, each bound to the \u00a712 gate clause or a named invariant. It is authored retrospectively on 2026-11-26 from the spec and the rework note and does not add a goal the record does not state.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4363005c8e69ef178c90fa525714f26279eef3e6b6bfb7b90edde3518206350a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:25.740112Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-27c5-75cd-8cd4-c286ce685d51",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-66ce-7764-8df4-7afd3affdf10",
      "document_id": "01a22787-66ce-7764-8df4-7afd3affdf10",
      "sha256": "4363005c8e69ef178c90fa525714f26279eef3e6b6bfb7b90edde3518206350a"
    },
    "sha256": "4363005c8e69ef178c90fa525714f26279eef3e6b6bfb7b90edde3518206350a",
    "size_bytes": 1602
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:20:51.527492Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1602,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:20:51.527492Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for T0, authored 2026-11-26 from the snapshot and the rework note. Phase a, plateau psa, kind catalog. The approved row it re-versions is 01a2020c-f6bc-7f62-917e-9d43f1873309, whose document is 01a2020d-0326-71a1-a2f5-1de597187dc4, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries five driver-to-goal rows. D1 records that no organisation was the conveyor's own, and G1 makes the spine conveyor rows. D2 records that a live job could change under a running card, and G2 pins every run to an immutable release with a 409 refusal. D3 records the unauditable double store, and G3 applies the ownership matrix. D4 records the unextendable executor branch, and G4 puts two live kinds behind one trait. D5 records the unpinned surface, and G5 pins it in served-spec.lock.json.\n\n## Links\n\nThe artefact carries one typed edge: Stakeholder Map \u2014 T0 Model and contracts (Phase A) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge places the drivers with the actors who hold them.\n\n## Document\n\nPurpose: trace why the organisation spine, the invariants and the action contracts exist and what each is meant to achieve. Scope: the drivers and goals of the T0 model and contracts, each bound to the \u00a712 gate clause or a named invariant. It is authored retrospectively on 2026-11-26 from the spec and the rework note and does not add a goal the record does not state.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4363005c8e69ef178c90fa525714f26279eef3e6b6bfb7b90edde3518206350a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:25.740112Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-27c5-75cd-8cd4-c286ce685d51",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-66ce-7764-8df4-7afd3affdf10",
      "document_id": "01a22787-66ce-7764-8df4-7afd3affdf10",
      "sha256": "4363005c8e69ef178c90fa525714f26279eef3e6b6bfb7b90edde3518206350a"
    },
    "sha256": "4363005c8e69ef178c90fa525714f26279eef3e6b6bfb7b90edde3518206350a",
    "size_bytes": 1602
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:20:51.527492Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1602,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:20:51.527492Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:20:55.852747Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22787-66ce-7764-8df4-7afd3affdf10 as a new version with the same body (sha256 4363005c8e69), then publish 01a2758f-27c5-75cd-8cd4-c286ce685d51 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27592-5d14-7a2e-9442-29f3a54d02b7",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-27c5-75cd-8cd4-c286ce685d51",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-27c5-75cd-8cd4-c286ce685d51",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:20:55.852747Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22787-66ce-7764-8df4-7afd3affdf10 as a new version with the same body (sha256 4363005c8e69), then publish 01a2758f-27c5-75cd-8cd4-c286ce685d51 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27592-5d14-7a2e-9442-29f3a54d02b7",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-27c5-75cd-8cd4-c286ce685d51",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-27c5-75cd-8cd4-c286ce685d51",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective diagram artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a74 and \u00a710 and the rework note. Phase a, plateau psa, kind diagram. The approved row it re-versions is 01a2021b-0621-701c-bc44-cc7f3b80e429, whose document is 01a2021b-11b8-70ae-ba49-b720c4f5c327, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe diagram reads top down. An industry holds ordered departments; a department holds positions in job_catalogue; a position compiles into an immutable job_release; a tenant-scoped job_binding pins one release's hash and snapshot and names its executor; a card names the binding and a run records the binding and the resolved release. The Executor seam sits behind the binding with two live kinds and an open slug, and the action registry serves the operation surface that served-spec.lock.json pins. The decision-ladder types are shown beside the spine because T0 declares their shape.\n\n## Links\n\nThe artefact carries one typed edge: Requirements Catalog \u2014 T0 Model and contracts (Phase A) as realization. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that the diagram realises the eight requirements.\n\n## Document\n\nPurpose: show how a position becomes a pinned binding and a run, and where the executor seam and the action registry sit. Scope: the organisation spine, the release and binding chain, the Executor seam and the action-contract registry. It is a retrospective rendering of the structures the code and the spec carry, not a proposed design.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "86df9e84f5c6d7d0c09b464cf6e95953d1b98942f2928932b2e8134a0e087329",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.470083Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3278-743f-8dd7-c2c12eb12b95",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-b2b0-7634-b59b-67ca68d44635",
      "document_id": "01a22787-b2b0-7634-b59b-67ca68d44635",
      "sha256": "86df9e84f5c6d7d0c09b464cf6e95953d1b98942f2928932b2e8134a0e087329"
    },
    "sha256": "86df9e84f5c6d7d0c09b464cf6e95953d1b98942f2928932b2e8134a0e087329",
    "size_bytes": 1668
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:20:59.296168Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1668,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:20:59.296168Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective diagram artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a74 and \u00a710 and the rework note. Phase a, plateau psa, kind diagram. The approved row it re-versions is 01a2021b-0621-701c-bc44-cc7f3b80e429, whose document is 01a2021b-11b8-70ae-ba49-b720c4f5c327, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe diagram reads top down. An industry holds ordered departments; a department holds positions in job_catalogue; a position compiles into an immutable job_release; a tenant-scoped job_binding pins one release's hash and snapshot and names its executor; a card names the binding and a run records the binding and the resolved release. The Executor seam sits behind the binding with two live kinds and an open slug, and the action registry serves the operation surface that served-spec.lock.json pins. The decision-ladder types are shown beside the spine because T0 declares their shape.\n\n## Links\n\nThe artefact carries one typed edge: Requirements Catalog \u2014 T0 Model and contracts (Phase A) as realization. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that the diagram realises the eight requirements.\n\n## Document\n\nPurpose: show how a position becomes a pinned binding and a run, and where the executor seam and the action registry sit. Scope: the organisation spine, the release and binding chain, the Executor seam and the action-contract registry. It is a retrospective rendering of the structures the code and the spec carry, not a proposed design.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "86df9e84f5c6d7d0c09b464cf6e95953d1b98942f2928932b2e8134a0e087329",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.470083Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3278-743f-8dd7-c2c12eb12b95",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-b2b0-7634-b59b-67ca68d44635",
      "document_id": "01a22787-b2b0-7634-b59b-67ca68d44635",
      "sha256": "86df9e84f5c6d7d0c09b464cf6e95953d1b98942f2928932b2e8134a0e087329"
    },
    "sha256": "86df9e84f5c6d7d0c09b464cf6e95953d1b98942f2928932b2e8134a0e087329",
    "size_bytes": 1668
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:20:59.296168Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1668,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:20:59.296168Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:21:04.038214Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22787-b2b0-7634-b59b-67ca68d44635 as a new version with the same body (sha256 86df9e84f5c6), then publish 01a2758f-3278-743f-8dd7-c2c12eb12b95 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27592-7d10-73d1-8deb-667fae469138",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-3278-743f-8dd7-c2c12eb12b95",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-3278-743f-8dd7-c2c12eb12b95",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:21:04.038214Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22787-b2b0-7634-b59b-67ca68d44635 as a new version with the same body (sha256 86df9e84f5c6), then publish 01a2758f-3278-743f-8dd7-c2c12eb12b95 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27592-7d10-73d1-8deb-667fae469138",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-3278-743f-8dd7-c2c12eb12b95",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-3278-743f-8dd7-c2c12eb12b95",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Stakeholder map \u2014 T1 plan spine\n\n## Metadata\n\nRetrospective matrix for T1, authored 2026-11-26 from `docs/SPEC_V2.md` \u00a712, `migrations/0044_plan_spine.sql` and the rework transcript. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d32-7c81-8365-371217d16ef7; subject the plan spine and the MSP rows around it.\n\n## Entries\n\nSeven actors. The sponsoring group decides the tranche authorisation and the exit criteria that consume the capability. The SRO is accountable for the coherent capability and its benefits. The benefit owner holds each benefit's baseline, target, method and transition. The PM job consumes the WBS, baseline and change control rows. The Architecture Board approves the A\u2013D set and the two contracts. The delivery teams accept the WBS rows and live under the dependency edges. Operators and tenants supply the tenant configuration that defines the in-flight set.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 T1 plan spine as dependency, because the requirements fix what each actor receives from the rows and their refusals. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the plan spine so each concern has a named owner and a stated engagement. Scope: the stakeholders of the capability delivered by issue #72 and of the tranche-1 governance around it. It was reconstructed retrospectively on 2026-11-26 from the recorded roles rather than from a live elicitation, and it does not claim that any actor re-accepted the records after the 2026-11-17 close.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "a2100b04eb7d81b25367965f29175f966b744c661f98f865daad3984621dc771",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.838959Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-340c-7795-972d-88d2f3419b64",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22789-1522-73cf-95be-2e62a8eacca3",
      "document_id": "01a22789-1522-73cf-95be-2e62a8eacca3",
      "sha256": "a2100b04eb7d81b25367965f29175f966b744c661f98f865daad3984621dc771"
    },
    "sha256": "a2100b04eb7d81b25367965f29175f966b744c661f98f865daad3984621dc771",
    "size_bytes": 1689
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
  "publish_requested_at": "2026-12-14T17:21:07.785666Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1689,
  "status": "active",
  "title": "Stakeholder map \u2014 T1 plan spine",
  "unit": null,
  "updated_at": "2026-12-14T17:21:07.785666Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder map \u2014 T1 plan spine\n\n## Metadata\n\nRetrospective matrix for T1, authored 2026-11-26 from `docs/SPEC_V2.md` \u00a712, `migrations/0044_plan_spine.sql` and the rework transcript. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d32-7c81-8365-371217d16ef7; subject the plan spine and the MSP rows around it.\n\n## Entries\n\nSeven actors. The sponsoring group decides the tranche authorisation and the exit criteria that consume the capability. The SRO is accountable for the coherent capability and its benefits. The benefit owner holds each benefit's baseline, target, method and transition. The PM job consumes the WBS, baseline and change control rows. The Architecture Board approves the A\u2013D set and the two contracts. The delivery teams accept the WBS rows and live under the dependency edges. Operators and tenants supply the tenant configuration that defines the in-flight set.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 T1 plan spine as dependency, because the requirements fix what each actor receives from the rows and their refusals. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the plan spine so each concern has a named owner and a stated engagement. Scope: the stakeholders of the capability delivered by issue #72 and of the tranche-1 governance around it. It was reconstructed retrospectively on 2026-11-26 from the recorded roles rather than from a live elicitation, and it does not claim that any actor re-accepted the records after the 2026-11-17 close.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "a2100b04eb7d81b25367965f29175f966b744c661f98f865daad3984621dc771",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.838959Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-340c-7795-972d-88d2f3419b64",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22789-1522-73cf-95be-2e62a8eacca3",
      "document_id": "01a22789-1522-73cf-95be-2e62a8eacca3",
      "sha256": "a2100b04eb7d81b25367965f29175f966b744c661f98f865daad3984621dc771"
    },
    "sha256": "a2100b04eb7d81b25367965f29175f966b744c661f98f865daad3984621dc771",
    "size_bytes": 1689
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
  "publish_requested_at": "2026-12-14T17:21:07.785666Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1689,
  "status": "active",
  "title": "Stakeholder map \u2014 T1 plan spine",
  "unit": null,
  "updated_at": "2026-12-14T17:21:07.785666Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:21:11.604045Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22789-1522-73cf-95be-2e62a8eacca3 as a new version with the same body (sha256 a2100b04eb7d), then publish 01a2758f-340c-7795-972d-88d2f3419b64 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27592-9a9c-77f0-bf30-5cfd472d0c8d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-340c-7795-972d-88d2f3419b64",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-340c-7795-972d-88d2f3419b64",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:21:11.604045Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22789-1522-73cf-95be-2e62a8eacca3 as a new version with the same body (sha256 a2100b04eb7d), then publish 01a2758f-340c-7795-972d-88d2f3419b64 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27592-9a9c-77f0-bf30-5cfd472d0c8d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-340c-7795-972d-88d2f3419b64",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-340c-7795-972d-88d2f3419b64",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective capability artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a74 and the rework note. Phase b, plateau hld, kind diagram. The approved row it re-versions is 01a2023d-3076-76e9-9d03-4e96cd16fbea, whose document is 01a2023d-3f21-7255-934f-2af4d3b0061d, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe map carries seven capabilities, each with a named carrier. Organisation catalogue authors the spine; release compilation makes the release immutable; binding and pinning joins a position to one release and refuses a stale pin; executor selection serves two live kinds and registers a third without editing the run path; the action contract registry serves one declaration four ways and pins the served document; ownership enforcement keeps one record per fact; tenant configuration keeps every policy value in a versioned tenant row. Each capability is what a later slice consumes rather than rebuilds.\n\n## Links\n\nThe artefact carries two typed edges: Solution Concept Diagram \u2014 T0 Model and contracts (Phase A) and Requirements Catalog \u2014 T0 Model and contracts (Phase A), both derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edges place each capability against the structures and requirements it realises.\n\n## Document\n\nPurpose: map the business capabilities the organisation spine provides to the later slices that depend on them. Scope: the capabilities T0 installs \u2014 catalogue, release, binding, executor selection, action contracts, ownership and tenant configuration. The map is drawn from the spec's component descriptions and the carriers named in each row, so a reader can move from a capability to the code or table that answers it.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "954e075ad1955d2a966a70ed3180daa090b86e895189f4e7292717010ca3e107",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.748564Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3398-7240-baf5-cf6d55aba03d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-d7f0-754b-9ca6-c2a0732836d5",
      "document_id": "01a22787-d7f0-754b-9ca6-c2a0732836d5",
      "sha256": "954e075ad1955d2a966a70ed3180daa090b86e895189f4e7292717010ca3e107"
    },
    "sha256": "954e075ad1955d2a966a70ed3180daa090b86e895189f4e7292717010ca3e107",
    "size_bytes": 1855
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:21:15.427053Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1855,
  "status": "active",
  "title": "Business Capability Map \u2014 T0 Model and contracts (Phase B)",
  "unit": null,
  "updated_at": "2026-12-14T17:21:15.427053Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective capability artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a74 and the rework note. Phase b, plateau hld, kind diagram. The approved row it re-versions is 01a2023d-3076-76e9-9d03-4e96cd16fbea, whose document is 01a2023d-3f21-7255-934f-2af4d3b0061d, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe map carries seven capabilities, each with a named carrier. Organisation catalogue authors the spine; release compilation makes the release immutable; binding and pinning joins a position to one release and refuses a stale pin; executor selection serves two live kinds and registers a third without editing the run path; the action contract registry serves one declaration four ways and pins the served document; ownership enforcement keeps one record per fact; tenant configuration keeps every policy value in a versioned tenant row. Each capability is what a later slice consumes rather than rebuilds.\n\n## Links\n\nThe artefact carries two typed edges: Solution Concept Diagram \u2014 T0 Model and contracts (Phase A) and Requirements Catalog \u2014 T0 Model and contracts (Phase A), both derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edges place each capability against the structures and requirements it realises.\n\n## Document\n\nPurpose: map the business capabilities the organisation spine provides to the later slices that depend on them. Scope: the capabilities T0 installs \u2014 catalogue, release, binding, executor selection, action contracts, ownership and tenant configuration. The map is drawn from the spec's component descriptions and the carriers named in each row, so a reader can move from a capability to the code or table that answers it.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "954e075ad1955d2a966a70ed3180daa090b86e895189f4e7292717010ca3e107",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.748564Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3398-7240-baf5-cf6d55aba03d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-d7f0-754b-9ca6-c2a0732836d5",
      "document_id": "01a22787-d7f0-754b-9ca6-c2a0732836d5",
      "sha256": "954e075ad1955d2a966a70ed3180daa090b86e895189f4e7292717010ca3e107"
    },
    "sha256": "954e075ad1955d2a966a70ed3180daa090b86e895189f4e7292717010ca3e107",
    "size_bytes": 1855
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:21:15.427053Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1855,
  "status": "active",
  "title": "Business Capability Map \u2014 T0 Model and contracts (Phase B)",
  "unit": null,
  "updated_at": "2026-12-14T17:21:15.427053Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:21:19.174597Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22787-d7f0-754b-9ca6-c2a0732836d5 as a new version with the same body (sha256 954e075ad195), then publish 01a2758f-3398-7240-baf5-cf6d55aba03d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27592-b982-7f48-833b-0a52ca1b5bcf",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-3398-7240-baf5-cf6d55aba03d",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-3398-7240-baf5-cf6d55aba03d",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:21:19.174597Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22787-d7f0-754b-9ca6-c2a0732836d5 as a new version with the same body (sha256 954e075ad195), then publish 01a2758f-3398-7240-baf5-cf6d55aba03d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27592-b982-7f48-833b-0a52ca1b5bcf",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-3398-7240-baf5-cf6d55aba03d",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-3398-7240-baf5-cf6d55aba03d",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective data artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a74, \u00a77 and \u00a710.3 and the rework note. Phase c, plateau hld, kind catalog. The approved row it re-versions is 01a20243-b153-728c-b4b8-5cb0f270a3dd, whose document is 01a20243-be53-768a-b737-c8fddc3bae4b, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries eight rows. Industry and department hold the organisation spine; job_catalogue holds the position; job_release holds the immutable compiled release; job_binding joins the position, the release and the executor for one tenant. The decision-ladder types are declared here as the shape T2 will exercise. The Executor contract and served-spec.lock.json are data components rather than tables: the one is the internal seam, the other is the pinned action surface. Each row names its owner system and key fields so no entity is claimed by a second store.\n\n## Links\n\nThe artefact carries two typed edges: Business Capability Map \u2014 T0 Model and contracts (Phase B) and Solution Concept Diagram \u2014 T0 Model and contracts (Phase A), both derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edges tie each row to the capability and the structure it serves.\n\n## Document\n\nPurpose: name the entities and data components of the organisation spine, the ladder types and the executor seam so the repository has one entity list. Scope: the rows and pinned components T0 owns. Each row is read from the spec's data-model table or the named source file, and a concept that belongs to T1, T2 or T13 is not claimed here.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "8f16e35b42d6ed93c5ec6d992aed6c60a7e006ec5c0d5872dadc0c7c6a62438e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.746188Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3396-74e7-88d0-04f3689d5dc7",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22788-01ca-728c-aece-dcc7235edb3b",
      "document_id": "01a22788-01ca-728c-aece-dcc7235edb3b",
      "sha256": "8f16e35b42d6ed93c5ec6d992aed6c60a7e006ec5c0d5872dadc0c7c6a62438e"
    },
    "sha256": "8f16e35b42d6ed93c5ec6d992aed6c60a7e006ec5c0d5872dadc0c7c6a62438e",
    "size_bytes": 1731
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:21:23.739694Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1731,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 T0 Model and contracts (Phase C)",
  "unit": null,
  "updated_at": "2026-12-14T17:21:23.739694Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective data artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a74, \u00a77 and \u00a710.3 and the rework note. Phase c, plateau hld, kind catalog. The approved row it re-versions is 01a20243-b153-728c-b4b8-5cb0f270a3dd, whose document is 01a20243-be53-768a-b737-c8fddc3bae4b, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries eight rows. Industry and department hold the organisation spine; job_catalogue holds the position; job_release holds the immutable compiled release; job_binding joins the position, the release and the executor for one tenant. The decision-ladder types are declared here as the shape T2 will exercise. The Executor contract and served-spec.lock.json are data components rather than tables: the one is the internal seam, the other is the pinned action surface. Each row names its owner system and key fields so no entity is claimed by a second store.\n\n## Links\n\nThe artefact carries two typed edges: Business Capability Map \u2014 T0 Model and contracts (Phase B) and Solution Concept Diagram \u2014 T0 Model and contracts (Phase A), both derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edges tie each row to the capability and the structure it serves.\n\n## Document\n\nPurpose: name the entities and data components of the organisation spine, the ladder types and the executor seam so the repository has one entity list. Scope: the rows and pinned components T0 owns. Each row is read from the spec's data-model table or the named source file, and a concept that belongs to T1, T2 or T13 is not claimed here.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "8f16e35b42d6ed93c5ec6d992aed6c60a7e006ec5c0d5872dadc0c7c6a62438e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:28.746188Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3396-74e7-88d0-04f3689d5dc7",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22788-01ca-728c-aece-dcc7235edb3b",
      "document_id": "01a22788-01ca-728c-aece-dcc7235edb3b",
      "sha256": "8f16e35b42d6ed93c5ec6d992aed6c60a7e006ec5c0d5872dadc0c7c6a62438e"
    },
    "sha256": "8f16e35b42d6ed93c5ec6d992aed6c60a7e006ec5c0d5872dadc0c7c6a62438e",
    "size_bytes": 1731
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:21:23.739694Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1731,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 T0 Model and contracts (Phase C)",
  "unit": null,
  "updated_at": "2026-12-14T17:21:23.739694Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:21:27.271400Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22788-01ca-728c-aece-dcc7235edb3b as a new version with the same body (sha256 8f16e35b42d6), then publish 01a2758f-3396-74e7-88d0-04f3689d5dc7 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27592-d7cd-7d2d-b837-ec6ee08e3451",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-3396-74e7-88d0-04f3689d5dc7",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-3396-74e7-88d0-04f3689d5dc7",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:21:27.271400Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22788-01ca-728c-aece-dcc7235edb3b as a new version with the same body (sha256 8f16e35b42d6), then publish 01a2758f-3396-74e7-88d0-04f3689d5dc7 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27592-d7cd-7d2d-b837-ec6ee08e3451",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-3396-74e7-88d0-04f3689d5dc7",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-3396-74e7-88d0-04f3689d5dc7",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for T0, authored 2026-11-26 from the snapshot and the rework note. Phase a, plateau psa, kind catalog. The approved row it re-versions is 01a20211-c0b6-7ec0-8104-90a52f26d58d, whose document is 01a20211-d85f-746e-9df3-7f3aceac6820, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries eight requirements, each with its acceptance carrier. R1 owns the organisation spine; R2 makes the release immutable and pinned; R3 refuses a stale binding with 409 job_binding_stale; R4 applies one record per fact; R5 puts two live executor kinds behind one contract and proves a third registers without editing the run path; R6 pins the served action contracts; R7 fails closed on missing configuration; R8 keeps policy values in versioned tenant rows. The eight together restate the \u00a712 T0 gate as requirements.\n\n## Links\n\nThe artefact carries one typed edge: Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge traces each requirement to the goal it serves.\n\n## Document\n\nPurpose: state what the model and its contracts must meet so the seven artefacts and the delivery record can be checked against one list. Scope: organisation, immutability, ownership, executor extension and action-contract requirements. Each row names its acceptance carrier, so an auditor reads the requirement and the code or test that answers it without a second interpretation.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "7876082e078a2f99b17d93200f158a7244cf17cb2aedb0f4df068c12f915dc51",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:29.741917Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-37ae-7675-9e31-63d31777ee84",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-8cd1-7431-9685-4c19e32ecc79",
      "document_id": "01a22787-8cd1-7431-9685-4c19e32ecc79",
      "sha256": "7876082e078a2f99b17d93200f158a7244cf17cb2aedb0f4df068c12f915dc51"
    },
    "sha256": "7876082e078a2f99b17d93200f158a7244cf17cb2aedb0f4df068c12f915dc51",
    "size_bytes": 1650
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:21:31.139460Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1650,
  "status": "active",
  "title": "Requirements Catalog \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:21:31.139460Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective catalog artefact for T0, authored 2026-11-26 from the snapshot and the rework note. Phase a, plateau psa, kind catalog. The approved row it re-versions is 01a20211-c0b6-7ec0-8104-90a52f26d58d, whose document is 01a20211-d85f-746e-9df3-7f3aceac6820, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries eight requirements, each with its acceptance carrier. R1 owns the organisation spine; R2 makes the release immutable and pinned; R3 refuses a stale binding with 409 job_binding_stale; R4 applies one record per fact; R5 puts two live executor kinds behind one contract and proves a third registers without editing the run path; R6 pins the served action contracts; R7 fails closed on missing configuration; R8 keeps policy values in versioned tenant rows. The eight together restate the \u00a712 T0 gate as requirements.\n\n## Links\n\nThe artefact carries one typed edge: Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge traces each requirement to the goal it serves.\n\n## Document\n\nPurpose: state what the model and its contracts must meet so the seven artefacts and the delivery record can be checked against one list. Scope: organisation, immutability, ownership, executor extension and action-contract requirements. Each row names its acceptance carrier, so an auditor reads the requirement and the code or test that answers it without a second interpretation.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "7876082e078a2f99b17d93200f158a7244cf17cb2aedb0f4df068c12f915dc51",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:29.741917Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-37ae-7675-9e31-63d31777ee84",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22787-8cd1-7431-9685-4c19e32ecc79",
      "document_id": "01a22787-8cd1-7431-9685-4c19e32ecc79",
      "sha256": "7876082e078a2f99b17d93200f158a7244cf17cb2aedb0f4df068c12f915dc51"
    },
    "sha256": "7876082e078a2f99b17d93200f158a7244cf17cb2aedb0f4df068c12f915dc51",
    "size_bytes": 1650
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:21:31.139460Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1650,
  "status": "active",
  "title": "Requirements Catalog \u2014 T0 Model and contracts (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:21:31.139460Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:21:35.594188Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22787-8cd1-7431-9685-4c19e32ecc79 as a new version with the same body (sha256 7876082e078a), then publish 01a2758f-37ae-7675-9e31-63d31777ee84 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27592-f85d-77a5-b7dc-59d74e41a812",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-37ae-7675-9e31-63d31777ee84",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-37ae-7675-9e31-63d31777ee84",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:21:35.594188Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22787-8cd1-7431-9685-4c19e32ecc79 as a new version with the same body (sha256 7876082e078a), then publish 01a2758f-37ae-7675-9e31-63d31777ee84 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27592-f85d-77a5-b7dc-59d74e41a812",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-37ae-7675-9e31-63d31777ee84",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-37ae-7675-9e31-63d31777ee84",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\nRetrospective technology artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a73, \u00a74 and \u00a710 and the rework note. Phase d, plateau hld, kind catalog. The approved row it re-versions is 01a20247-822f-74be-b5a6-0e0e160eb317, whose document is 01a20247-8e74-7417-82d4-1905cf26d80a, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries seven standards. S1 declares each action once; S2 pins the served document operation by operation in served-spec.lock.json; S3 makes the release an immutable artefact pinned like a lockfile; S4 keeps executor_kind an open slug with the registry as authority; S5 keeps routes unversioned; S6 fails closed with a named 409 class; S7 keeps policy values in versioned tenant rows. Each row names the mechanism that enforces it, so a standard is a checkable rule rather than an aspiration.\n\n## Links\n\nThe artefact carries one typed edge: Data Entity/Data Component Catalog \u2014 T0 Model and contracts (Phase C) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that each standard applies to the entities and components named there.\n\n## Document\n\nPurpose: state the technology standards the organisation spine and the action contracts follow so a later slice inherits one set of rules. Scope: action declaration, lockfile pin, immutable release, open executor kind, unversioned routes, fail-closed refusals and tenant configuration. Each standard cites its enforcement point, and a standard the code does not enforce is not listed.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "74c41f01e98e31b0b99b44dd8e1e40d8c6b398500519f399fb6be8d5892b69dc",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:30.225702Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3976-74a0-a9ea-a10a00aae44d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22788-281a-77a0-bed1-389ec16b3b71",
      "document_id": "01a22788-281a-77a0-bed1-389ec16b3b71",
      "sha256": "74c41f01e98e31b0b99b44dd8e1e40d8c6b398500519f399fb6be8d5892b69dc"
    },
    "sha256": "74c41f01e98e31b0b99b44dd8e1e40d8c6b398500519f399fb6be8d5892b69dc",
    "size_bytes": 1675
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:21:39.421300Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1675,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 T0 Model and contracts (Phase D)",
  "unit": null,
  "updated_at": "2026-12-14T17:21:39.421300Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\nRetrospective technology artefact for T0, authored 2026-11-26 from SPEC_V2 \u00a73, \u00a74 and \u00a710 and the rework note. Phase d, plateau hld, kind catalog. The approved row it re-versions is 01a20247-822f-74be-b5a6-0e0e160eb317, whose document is 01a20247-8e74-7417-82d4-1905cf26d80a, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.\n\n## Entries\n\nThe catalog carries seven standards. S1 declares each action once; S2 pins the served document operation by operation in served-spec.lock.json; S3 makes the release an immutable artefact pinned like a lockfile; S4 keeps executor_kind an open slug with the registry as authority; S5 keeps routes unversioned; S6 fails closed with a named 409 class; S7 keeps policy values in versioned tenant rows. Each row names the mechanism that enforces it, so a standard is a checkable rule rather than an aspiration.\n\n## Links\n\nThe artefact carries one typed edge: Data Entity/Data Component Catalog \u2014 T0 Model and contracts (Phase C) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that each standard applies to the entities and components named there.\n\n## Document\n\nPurpose: state the technology standards the organisation spine and the action contracts follow so a later slice inherits one set of rules. Scope: action declaration, lockfile pin, immutable release, open executor kind, unversioned routes, fail-closed refusals and tenant configuration. Each standard cites its enforcement point, and a standard the code does not enforce is not listed.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "74c41f01e98e31b0b99b44dd8e1e40d8c6b398500519f399fb6be8d5892b69dc",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:17:30.225702Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758f-3976-74a0-a9ea-a10a00aae44d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22788-281a-77a0-bed1-389ec16b3b71",
      "document_id": "01a22788-281a-77a0-bed1-389ec16b3b71",
      "sha256": "74c41f01e98e31b0b99b44dd8e1e40d8c6b398500519f399fb6be8d5892b69dc"
    },
    "sha256": "74c41f01e98e31b0b99b44dd8e1e40d8c6b398500519f399fb6be8d5892b69dc",
    "size_bytes": 1675
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:21:39.421300Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1675,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 T0 Model and contracts (Phase D)",
  "unit": null,
  "updated_at": "2026-12-14T17:21:39.421300Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:21:42.707079Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22788-281a-77a0-bed1-389ec16b3b71 as a new version with the same body (sha256 74c41f01e98e), then publish 01a2758f-3976-74a0-a9ea-a10a00aae44d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27593-1455-7e1b-9ce5-7b822ddec366",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-3976-74a0-a9ea-a10a00aae44d",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-3976-74a0-a9ea-a10a00aae44d",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:21:42.707079Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22788-281a-77a0-bed1-389ec16b3b71 as a new version with the same body (sha256 74c41f01e98e), then publish 01a2758f-3976-74a0-a9ea-a10a00aae44d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27593-1455-7e1b-9ce5-7b822ddec366",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758f-3976-74a0-a9ea-a10a00aae44d",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758f-3976-74a0-a9ea-a10a00aae44d",
  "version": 1
}
```
