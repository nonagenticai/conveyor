---
document_id: "01a27599-3369-72aa-88d5-6ee8b61c0e91"
version: 1
title: "Business Capability Map — T15 Tool authoring and BYO (Phase B)"
project: "T15"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:43:31.608018+00:00"
---

# Business Capability Map — T15 (Phase B)

## Metadata

Type diagram, version 1, owner the T15 project (#86), reviewer the Architecture Board at the 2026-11-28 retrospective, phase B, plateau HLD, related project T15 in tranche 12. The six capabilities are the front door, publication governance, binding and ceiling, credential sealing, call and audit, and promotion.

## Entries

The map separates what T15 owns from what it reuses: the front door, the BYO adapters and the promotion request are T15's; the broker, the call path and the credential store are T13's and are reused rather than forked. The level-2 rows name the carrying surfaces so the map is read against the action catalogue rather than a drawing.

## Links

The map derives from the Requirements Catalog's R-T15-4 and R-T15-5 and depends on the Data Entity/Data Component Catalog's tool, toolkit and binding rows. Its publication-governance row is the capability the Stakeholder Map's tenant-admin concern participates in.

## Document

The source is `docs/plans/inception/T15/02-architecture-design.md` § Context and boundary and § Decisions; the delivered action surfaces are the registry at PR #666. The capability is acceptance-tested through SPEC_V2 §12.
