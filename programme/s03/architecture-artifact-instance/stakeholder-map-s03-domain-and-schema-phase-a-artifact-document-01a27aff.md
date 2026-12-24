---
document_id: "01a27aff-7e41-76a2-8eac-73a89c109e2d"
version: 1
title: "Stakeholder Map — S03 Domain and schema (Phase A) - artifact document (2026-11-22)"
project: "S03"
unit: "S03"
category: "architecture-artifact-instance"
published_at: "2026-12-15T18:41:56.921006+00:00"
---

## Metadata

- Artefact: Stakeholder Map — S03 Domain and schema (Phase A)
- Phase: a
- Kind: matrix
- Purpose: Who is affected by the baseline domain and its refusals, what each needs, and how the rework engages them.
- Scope: the fourteen aggregates, the 0002_domain.sql migration, the claim/approval/archive invariants and the tranche-2 governance around them.

## Entries

- **Sponsoring group / tranche-2 authorisation, its exit criteria and the re-close decision** - {"engagement": "decide", "influence": "high", "interest": "high"}
- **SRO / accountable for the domain capability and the tranche's outcome** - {"engagement": "accountable", "influence": "high", "interest": "high"}
- **Programme architect (conveyor-e2e) / owns the fourteen aggregates, 0002_domain.sql and the schema review** - {"engagement": "responsible", "influence": "high", "interest": "high"}
- **Architecture Board / approves the Phase A–D set and the delivery contract** - {"engagement": "approve", "influence": "high", "interest": "high"}
- **Independent schema reviewer / reads 0002_domain.sql against data-arch §2.3/§2.4 line by line** - {"engagement": "consult", "influence": "medium", "interest": "high"}
- **Delivery teams S04–S06 / register actions, routes and the control plane over these tables; they inherit the refusals** - {"engagement": "consult", "influence": "high", "interest": "high"}
- **Later slices S07–S13 / add tables and never re-invent one; S03 is the schema they inherit** - {"engagement": "inform", "influence": "medium", "interest": "high"}
- **Operators and tenants / tenant isolation of every domain table; FORCE RLS is their guarantee** - {"engagement": "inform", "influence": "low", "interest": "high"}

## Links

The Stakeholder Map is the S03 influence/interest/engagement matrix. It derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` and the project's governance arrangement, and it links the sponsoring group, SRO, programme architect, Architecture Board, independent schema reviewer, delivery teams S04–S06, later slices S07–S13 and operators and tenants to the domain capability. It sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, depends on the S03 contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and relates to the approved Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` and Business Capability Map `01a23aa8-4281-7052-aab8-3a85797199cc`.

## Document

This document is the artefact document of the approved Stakeholder Map row `01a20234-e932-7304-b0da-0628466300fe` (artifact_kind matrix, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20234-fa24-7704-af4d-93d6058c8a3a`. It records the matrix rows that place each stakeholder by engagement, influence and interest for the 0002_domain.sql migration and the claim, approval and archive invariants, and it is the matrix entry in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`.
