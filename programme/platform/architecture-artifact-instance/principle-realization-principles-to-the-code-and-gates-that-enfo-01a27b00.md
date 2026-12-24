---
document_id: "01a27b00-2b3e-71a5-88fd-6b036906720b"
version: 1
title: "Principle realization — principles to the code and gates that enforce them - artifact document (2026-11-22)"
project: "PLATFORM"
unit: "programme"
category: "architecture-artifact-instance"
published_at: "2026-12-15T18:42:49.509352+00:00"
---

## Metadata

- Artefact: Principle realization — principles to the code and gates that enforce them
- Phase: preliminary
- Kind: diagram
- Purpose: Show, per principle, the code or gate that enforces it; a principle with no realization is a slogan.
- Scope: The ten principles of PF-1 against the merged code at main@f14b7d36.

## Entries

- **P1 / implementation** - {"evidence": "crates/actions/src/lib.rs \u2014 the one compiled registry; crates/actions/tests/registry.rs asserts its exact set", "relation": "realization"}
- **P2 / implementation** - {"evidence": "crates/actions/src/invoke.rs \u2014 dispatch, precondition, RFC 9457 errors", "relation": "realization"}
- **P3 / implementation** - {"evidence": "crates/store/src/scope.rs and the tenant_isolation policies in every migration", "relation": "realization"}
- **P4 / implementation** - {"evidence": "crates/actions/src/documents/revisions.rs (documents.publish) and crates/render/src/markdown.rs", "relation": "realization"}
- **P5 / implementation** - {"evidence": "migrations/0042_document_workflow.sql and crates/store/src/document.rs", "relation": "realization"}
- **P6 / implementation** - {"evidence": "scripts/build-coverage.py, scripts/build-programme-seed.py, scripts/check-output-standard.py", "relation": "realization"}
- **P7 / implementation** - {"evidence": "crates/actions/tests/authoring_standard.rs and the programme gates in crates/actions/src/programme.rs", "relation": "realization"}
- **P8 / implementation** - {"evidence": "migrations/0044_plan_spine.sql and crates/actions/tests/plan_spine.rs", "relation": "realization"}
- **P9 / implementation** - {"evidence": "crates/actions/src/documents/secrets.rs and scripts/ci/no-private-refs.sh", "relation": "realization"}
- **P10 / implementation** - {"evidence": "docs/decisions/0005-absorption-sequence-and-repo-scope.md and the absorbed modules under crates/", "relation": "realization"}

## Links

The realization maps each of the ten PF-1 principles P1–P10 to the code or gate in this repository that enforces it, as the entries above name. It realizes the approved PF-1 `principles_catalog` artefact `01a26a20-e88e-71d6-87b4-8aaacace8015` (version 3, phase preliminary, plateau psa, project PLATFORM, project id `01a1d039-0d39-79ce-84b6-1173b94bc67f`) and its live document `01a2757c-9199-7578-9358-31365340f499`. It depends on the code and test evidence named in each entry (`crates/actions/src/lib.rs`, `crates/actions/src/invoke.rs`, `crates/store/src/scope.rs`, `crates/actions/src/documents/revisions.rs`, `migrations/0042_document_workflow.sql`, `scripts/build-coverage.py`, `crates/actions/tests/authoring_standard.rs`, `migrations/0044_plan_spine.sql`, `crates/actions/src/documents/secrets.rs`, `docs/decisions/0005-absorption-sequence-and-repo-scope.md`) at main@f14b7d36.

## Document

This document is the Preliminary-phase principle-realization diagram for the PLATFORM principles, an artifact-document mirror dated 2026-11-22 in the legacy output title. It states where each PF-1 principle shows in the merged code and gates, with one realization row per principle P1–P10. The governing PF-1 artefact in the live record is `01a26a20-e88e-71d6-87b4-8aaacace8015` (approved, re-issued project-scoped on 2026-12-12 under owner direction, conveyor#2340) and its published document is `01a2757c-9199-7578-9358-31365340f499`; a principle with no code or gate path in the entries above is not claimed as realized by this diagram.
