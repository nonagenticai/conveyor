---
document_id: "01a2758a-f7ec-77b0-9fd0-971fa4777c55"
version: 1
title: "Technology Standards Catalog — S07 Requirements and search (Phase D)"
project: "S07"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:34:48.807861+00:00"
---

# Technology Standards Catalog — S07 Requirements and search (Phase D)

## Metadata

Type catalog; phase D; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d2c-7322-b2f9-4dd041153894; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Eleven standards: Postgres 18 with forced row-level security, text-plus-CHECK enumerations, a generated tsvector with a literal english config, trigram beside full text, the LEAKPROOF provisioning both GINs depend on, JCS-canonical hashing, the unversioned action-only write path, transactional outbox events, post-commit quality jobs, committed ranking weights and the verification route that names its index.

## Links

Derives from the slice plan §5.1–§5.8, §7 and §8, and the repository contract sections the plan cites; realizes the Phase D standards view; reuses the S03 tenancy and S04 registry standards instead of forking them.

## Document

The artefact sits under the slice plan and the delivery contract; the standards are exercised by migrations/0007_requirements.sql, the six gate test targets and search_eval, the instrument is acceptance/programme/S07.toml, and the published evidence page is 01a1e687-4d95-70a0-8cf9-a624a30dcb36.
