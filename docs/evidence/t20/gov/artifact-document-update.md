# T20 — Architecture artifact (the typed TOGAF set) — refresh after artefact approval

Action `documents.update` for document 01a25037-b0b2-73e5-a452-c0f871c6a97f, If-Match 1: the body was composed before the artefacts were approved, so its Entries table still shows the draft statuses. The body is recomposed from the live approved artefacts only; `documents.publish` republishes it. A second update in this file (v2 → v3) corrects a contract-selection defect: the v2 body cited the delivery contract as the Statement of Architecture Work because the chain picked any live contract by recency; the script now filters by kind, and the v3 body cites the true SoAW 01a25037-4b8c.


```
== write: documents.update ==
{
  "body": "# Architecture artefact \u2014 T20 org charts and the chain of command\n\nThe typed TOGAF artefact set for T20: seven artefacts, their links, the published\ndocument and the Statement of Architecture Work they sit under.\n\n## Metadata\n\n| Field | Value |\n|---|---|\n| Project | T20 \u2014 Org charts, the chain of command and RACI |\n| Artefact type | architecture-artifact (TOGAF, \u00a78.1) |\n| Version | 1 |\n| Owner | programme-architect |\n| Reviewer | Conveyor Architecture Board |\n| Review date | 2026-12-07 |\n| Phase / plateau | A\u2013F / PSA + HLD |\n| Authority | standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3 (published decision output under P0) |\n\n## Entries\n\n| Artefact | Type | Phase / plateau | Entries | Status |\n|---|---|---|---|---|\n| T20 \u2014 Technology standards (01a25034-f203-76fa-bdaf-31380cda2858) | technology_standards | d/hld | 6 | approved |\n| T20 \u2014 Data entity catalog (01a25034-e2d0-7740-9f2e-85a75831a7a5) | data_entity_catalog | c/hld | 9 | approved |\n| T20 \u2014 Business capability map (01a25034-d3c5-7b7d-bd0e-b6331fd116b7) | business_capability_map | b/hld | 7 | approved |\n| T20 \u2014 Solution concept (01a25031-ca55-7cf3-b474-c57522374436) | solution_concept | a/psa | 13 | approved |\n| T20 \u2014 Requirements catalog (01a25031-a276-7687-b3a0-c0ca52f1de96) | requirements_catalog | a/psa | 17 | approved |\n| T20 \u2014 Drivers, goals and objectives (01a25031-4050-7675-8617-fde9cf974863) | driver_goal_objective | a/psa | 12 | approved |\n| T20 \u2014 Stakeholder map (01a25031-00d1-7a2b-8ad4-4703fd7156c5) | stakeholder_map | a/psa | 9 | approved |\n\nEvery entry is a row in `architecture_artifact_entry`; the seven types are the standard's phase A\u2013D mandatory set for a project at phase G.\n\n## Links\n\n| From | Kind | To |\n|---|---|---|\n| T20 \u2014 Drivers, goals and objectives | derivation | T20 \u2014 Requirements catalog |\n| T20 \u2014 Requirements catalog | derivation | T20 \u2014 Solution concept |\n| T20 \u2014 Solution concept | realization | T20 \u2014 Data entity catalog |\n| T20 \u2014 Solution concept | realization | T20 \u2014 Business capability map |\n| T20 \u2014 Stakeholder map | dependency | T20 \u2014 Business capability map |\n| T20 \u2014 Business capability map | realization | T20 \u2014 Technology standards |\n| T20 \u2014 Data entity catalog | realization | T20 \u2014 Technology standards |\n\nThe edges follow the design's Artefact links section: the objectives derive the\nrequirements, the requirements derive the solution concept, the concept realizes the\ndata entities and the capability map, the stakeholder map depends on the capability map,\nand both the capability map and the data entities are realized on the technology standards.\n\n## Document\n\nThis output is the published `architecture-artifact` document for T20. The artefact set sits under the Statement of Architecture Work `Delivery contract \u2014 T20 org charts and the chain of command (2026-12-07)` (01a25037-799b-7738-b75e-5edf39723a09), approved by the Architecture Board under the standing delegation; the board decision is `01a25037-8777-773d-b932-125570701595`.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "74bb4f26e828610d4f1bb06e2151f5632a6b234c3f712701ad8e22085144b49c",
  "content_type": "text/markdown",
  "created_at": "2026-12-07T11:15:56.618401Z",
  "created_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "created_by_name": "FR Test",
  "external_ref": null,
  "id": "01a25037-b0b2-73e5-a452-c0f871c6a97f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "sha256": "74bb4f26e828610d4f1bb06e2151f5632a6b234c3f712701ad8e22085144b49c",
    "size_bytes": 3036,
    "unit": "T20"
  },
  "parent_document_id": null,
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "publish_requested_at": null,
  "publishable": true,
  "published_at": "2026-12-07T11:15:59.983946Z",
  "published_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "published_by_name": "FR Test",
  "size_bytes": 3036,
  "status": "active",
  "title": "T20 \u2014 Architecture artifact (the typed TOGAF set)",
  "unit": "T20",
  "updated_at": "2026-12-07T11:23:26.067186Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 2
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact \u2014 T20 org charts and the chain of command\n\nThe typed TOGAF artefact set for T20: seven artefacts, their links, the published\ndocument and the Statement of Architecture Work they sit under.\n\n## Metadata\n\n| Field | Value |\n|---|---|\n| Project | T20 \u2014 Org charts, the chain of command and RACI |\n| Artefact type | architecture-artifact (TOGAF, \u00a78.1) |\n| Version | 1 |\n| Owner | programme-architect |\n| Reviewer | Conveyor Architecture Board |\n| Review date | 2026-12-07 |\n| Phase / plateau | A\u2013F / PSA + HLD |\n| Authority | standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3 (published decision output under P0) |\n\n## Entries\n\n| Artefact | Type | Phase / plateau | Entries | Status |\n|---|---|---|---|---|\n| T20 \u2014 Technology standards (01a25034-f203-76fa-bdaf-31380cda2858) | technology_standards | d/hld | 6 | approved |\n| T20 \u2014 Data entity catalog (01a25034-e2d0-7740-9f2e-85a75831a7a5) | data_entity_catalog | c/hld | 9 | approved |\n| T20 \u2014 Business capability map (01a25034-d3c5-7b7d-bd0e-b6331fd116b7) | business_capability_map | b/hld | 7 | approved |\n| T20 \u2014 Solution concept (01a25031-ca55-7cf3-b474-c57522374436) | solution_concept | a/psa | 13 | approved |\n| T20 \u2014 Requirements catalog (01a25031-a276-7687-b3a0-c0ca52f1de96) | requirements_catalog | a/psa | 17 | approved |\n| T20 \u2014 Drivers, goals and objectives (01a25031-4050-7675-8617-fde9cf974863) | driver_goal_objective | a/psa | 12 | approved |\n| T20 \u2014 Stakeholder map (01a25031-00d1-7a2b-8ad4-4703fd7156c5) | stakeholder_map | a/psa | 9 | approved |\n\nEvery entry is a row in `architecture_artifact_entry`; the seven types are the standard's phase A\u2013D mandatory set for a project at phase G.\n\n## Links\n\n| From | Kind | To |\n|---|---|---|\n| T20 \u2014 Drivers, goals and objectives | derivation | T20 \u2014 Requirements catalog |\n| T20 \u2014 Requirements catalog | derivation | T20 \u2014 Solution concept |\n| T20 \u2014 Solution concept | realization | T20 \u2014 Data entity catalog |\n| T20 \u2014 Solution concept | realization | T20 \u2014 Business capability map |\n| T20 \u2014 Stakeholder map | dependency | T20 \u2014 Business capability map |\n| T20 \u2014 Business capability map | realization | T20 \u2014 Technology standards |\n| T20 \u2014 Data entity catalog | realization | T20 \u2014 Technology standards |\n\nThe edges follow the design's Artefact links section: the objectives derive the\nrequirements, the requirements derive the solution concept, the concept realizes the\ndata entities and the capability map, the stakeholder map depends on the capability map,\nand both the capability map and the data entities are realized on the technology standards.\n\n## Document\n\nThis output is the published `architecture-artifact` document for T20. The artefact set sits under the Statement of Architecture Work `Delivery contract \u2014 T20 org charts and the chain of command (2026-12-07)` (01a25037-799b-7738-b75e-5edf39723a09), approved by the Architecture Board under the standing delegation; the board decision is `01a25037-8777-773d-b932-125570701595`.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "74bb4f26e828610d4f1bb06e2151f5632a6b234c3f712701ad8e22085144b49c",
  "content_type": "text/markdown",
  "created_at": "2026-12-07T11:15:56.618401Z",
  "created_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "created_by_name": "FR Test",
  "external_ref": null,
  "id": "01a25037-b0b2-73e5-a452-c0f871c6a97f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "sha256": "74bb4f26e828610d4f1bb06e2151f5632a6b234c3f712701ad8e22085144b49c",
    "size_bytes": 3036,
    "unit": "T20"
  },
  "parent_document_id": null,
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "publish_requested_at": null,
  "publishable": true,
  "published_at": "2026-12-07T11:15:59.983946Z",
  "published_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "published_by_name": "FR Test",
  "size_bytes": 3036,
  "status": "active",
  "title": "T20 \u2014 Architecture artifact (the typed TOGAF set)",
  "unit": "T20",
  "updated_at": "2026-12-07T11:23:26.067186Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 2
}
```

```
== write: documents.update ==
{
  "body": "# Architecture artefact \u2014 T20 org charts and the chain of command\n\nThe typed TOGAF artefact set for T20: seven artefacts, their links, the published\ndocument and the Statement of Architecture Work they sit under.\n\n## Metadata\n\n| Field | Value |\n|---|---|\n| Project | T20 \u2014 Org charts, the chain of command and RACI |\n| Artefact type | architecture-artifact (TOGAF, \u00a78.1) |\n| Version | 1 |\n| Owner | programme-architect |\n| Reviewer | Conveyor Architecture Board |\n| Review date | 2026-12-07 |\n| Phase / plateau | A\u2013F / PSA + HLD |\n| Authority | standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3 (published decision output under P0) |\n\n## Entries\n\n| Artefact | Type | Phase / plateau | Entries | Status |\n|---|---|---|---|---|\n| T20 \u2014 Technology standards (01a25034-f203-76fa-bdaf-31380cda2858) | technology_standards | d/hld | 6 | approved |\n| T20 \u2014 Data entity catalog (01a25034-e2d0-7740-9f2e-85a75831a7a5) | data_entity_catalog | c/hld | 9 | approved |\n| T20 \u2014 Business capability map (01a25034-d3c5-7b7d-bd0e-b6331fd116b7) | business_capability_map | b/hld | 7 | approved |\n| T20 \u2014 Solution concept (01a25031-ca55-7cf3-b474-c57522374436) | solution_concept | a/psa | 13 | approved |\n| T20 \u2014 Requirements catalog (01a25031-a276-7687-b3a0-c0ca52f1de96) | requirements_catalog | a/psa | 17 | approved |\n| T20 \u2014 Drivers, goals and objectives (01a25031-4050-7675-8617-fde9cf974863) | driver_goal_objective | a/psa | 12 | approved |\n| T20 \u2014 Stakeholder map (01a25031-00d1-7a2b-8ad4-4703fd7156c5) | stakeholder_map | a/psa | 9 | approved |\n\nEvery entry is a row in `architecture_artifact_entry`; the seven types are the standard's phase A\u2013D mandatory set for a project at phase G.\n\n## Links\n\n| From | Kind | To |\n|---|---|---|\n| T20 \u2014 Drivers, goals and objectives | derivation | T20 \u2014 Requirements catalog |\n| T20 \u2014 Requirements catalog | derivation | T20 \u2014 Solution concept |\n| T20 \u2014 Solution concept | realization | T20 \u2014 Data entity catalog |\n| T20 \u2014 Solution concept | realization | T20 \u2014 Business capability map |\n| T20 \u2014 Stakeholder map | dependency | T20 \u2014 Business capability map |\n| T20 \u2014 Business capability map | realization | T20 \u2014 Technology standards |\n| T20 \u2014 Data entity catalog | realization | T20 \u2014 Technology standards |\n\nThe edges follow the design's Artefact links section: the objectives derive the\nrequirements, the requirements derive the solution concept, the concept realizes the\ndata entities and the capability map, the stakeholder map depends on the capability map,\nand both the capability map and the data entities are realized on the technology standards.\n\n## Document\n\nThis output is the published `architecture-artifact` document for T20. The artefact set sits under the Statement of Architecture Work `Statement of Architecture Work \u2014 T20 org charts and the chain of command (2026-12-07)` (01a25037-4b8c-7bbf-894f-a9a2f92bd3e3), approved by the Architecture Board under the standing delegation; the board decision is `01a25037-58f9-7000-9aab-3c25967bc344`.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "763e2a72a74220a782a600f443a7653b0ce341800d85ad09aec9a5da4e136aa8",
  "content_type": "text/markdown",
  "created_at": "2026-12-07T11:15:56.618401Z",
  "created_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "created_by_name": "FR Test",
  "external_ref": null,
  "id": "01a25037-b0b2-73e5-a452-c0f871c6a97f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "sha256": "763e2a72a74220a782a600f443a7653b0ce341800d85ad09aec9a5da4e136aa8",
    "size_bytes": 3049,
    "unit": "T20"
  },
  "parent_document_id": null,
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "publish_requested_at": null,
  "publishable": true,
  "published_at": "2026-12-07T11:23:29.635234Z",
  "published_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "published_by_name": "FR Test",
  "size_bytes": 3049,
  "status": "active",
  "title": "T20 \u2014 Architecture artifact (the typed TOGAF set)",
  "unit": "T20",
  "updated_at": "2026-12-07T11:29:18.958717Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 3
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact \u2014 T20 org charts and the chain of command\n\nThe typed TOGAF artefact set for T20: seven artefacts, their links, the published\ndocument and the Statement of Architecture Work they sit under.\n\n## Metadata\n\n| Field | Value |\n|---|---|\n| Project | T20 \u2014 Org charts, the chain of command and RACI |\n| Artefact type | architecture-artifact (TOGAF, \u00a78.1) |\n| Version | 1 |\n| Owner | programme-architect |\n| Reviewer | Conveyor Architecture Board |\n| Review date | 2026-12-07 |\n| Phase / plateau | A\u2013F / PSA + HLD |\n| Authority | standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3 (published decision output under P0) |\n\n## Entries\n\n| Artefact | Type | Phase / plateau | Entries | Status |\n|---|---|---|---|---|\n| T20 \u2014 Technology standards (01a25034-f203-76fa-bdaf-31380cda2858) | technology_standards | d/hld | 6 | approved |\n| T20 \u2014 Data entity catalog (01a25034-e2d0-7740-9f2e-85a75831a7a5) | data_entity_catalog | c/hld | 9 | approved |\n| T20 \u2014 Business capability map (01a25034-d3c5-7b7d-bd0e-b6331fd116b7) | business_capability_map | b/hld | 7 | approved |\n| T20 \u2014 Solution concept (01a25031-ca55-7cf3-b474-c57522374436) | solution_concept | a/psa | 13 | approved |\n| T20 \u2014 Requirements catalog (01a25031-a276-7687-b3a0-c0ca52f1de96) | requirements_catalog | a/psa | 17 | approved |\n| T20 \u2014 Drivers, goals and objectives (01a25031-4050-7675-8617-fde9cf974863) | driver_goal_objective | a/psa | 12 | approved |\n| T20 \u2014 Stakeholder map (01a25031-00d1-7a2b-8ad4-4703fd7156c5) | stakeholder_map | a/psa | 9 | approved |\n\nEvery entry is a row in `architecture_artifact_entry`; the seven types are the standard's phase A\u2013D mandatory set for a project at phase G.\n\n## Links\n\n| From | Kind | To |\n|---|---|---|\n| T20 \u2014 Drivers, goals and objectives | derivation | T20 \u2014 Requirements catalog |\n| T20 \u2014 Requirements catalog | derivation | T20 \u2014 Solution concept |\n| T20 \u2014 Solution concept | realization | T20 \u2014 Data entity catalog |\n| T20 \u2014 Solution concept | realization | T20 \u2014 Business capability map |\n| T20 \u2014 Stakeholder map | dependency | T20 \u2014 Business capability map |\n| T20 \u2014 Business capability map | realization | T20 \u2014 Technology standards |\n| T20 \u2014 Data entity catalog | realization | T20 \u2014 Technology standards |\n\nThe edges follow the design's Artefact links section: the objectives derive the\nrequirements, the requirements derive the solution concept, the concept realizes the\ndata entities and the capability map, the stakeholder map depends on the capability map,\nand both the capability map and the data entities are realized on the technology standards.\n\n## Document\n\nThis output is the published `architecture-artifact` document for T20. The artefact set sits under the Statement of Architecture Work `Statement of Architecture Work \u2014 T20 org charts and the chain of command (2026-12-07)` (01a25037-4b8c-7bbf-894f-a9a2f92bd3e3), approved by the Architecture Board under the standing delegation; the board decision is `01a25037-58f9-7000-9aab-3c25967bc344`.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "763e2a72a74220a782a600f443a7653b0ce341800d85ad09aec9a5da4e136aa8",
  "content_type": "text/markdown",
  "created_at": "2026-12-07T11:15:56.618401Z",
  "created_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "created_by_name": "FR Test",
  "external_ref": null,
  "id": "01a25037-b0b2-73e5-a452-c0f871c6a97f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "sha256": "763e2a72a74220a782a600f443a7653b0ce341800d85ad09aec9a5da4e136aa8",
    "size_bytes": 3049,
    "unit": "T20"
  },
  "parent_document_id": null,
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "publish_requested_at": null,
  "publishable": true,
  "published_at": "2026-12-07T11:23:29.635234Z",
  "published_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "published_by_name": "FR Test",
  "size_bytes": 3049,
  "status": "active",
  "title": "T20 \u2014 Architecture artifact (the typed TOGAF set)",
  "unit": "T20",
  "updated_at": "2026-12-07T11:29:18.958717Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 3
}
```
