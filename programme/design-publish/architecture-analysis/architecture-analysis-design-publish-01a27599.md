---
document_id: "01a27599-f74b-73e5-a10d-c24ba59d3883"
version: 1
title: "Architecture Analysis — DESIGN-PUBLISH"
project: "DESIGN-PUBLISH"
unit: "DESIGN-PUBLISH"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:11.217735+00:00"
---

# Architecture Analysis — DESIGN-PUBLISH

## Current state

The pack is a build-free HTML study: `studio.html` loads only local assets and fonts and makes no external request, and it is published at `conveyor.nonagentic.ai/design/` from the conveyor app image while remaining openable from `file://`. It separates V1 surfaces implemented in the Rust app, V2 destinations that carry a `V2 · PROPOSED` ribbon and make no backend call, and legacy study surfaces that stay reachable with a banner. A destination enters the live V2 shell only when its screen reads real rows, and `data/snapshot.js` is a null placeholder in DESIGN mode until `conveyor snapshot --out docs/design/data` writes a `design-snapshot/v1` payload whose LIVE ribbon carries the payload hash, timestamp and git sha. The checks measured 2026-11-16 are 233 studio, 139 learning, 180 v2, 119 workbench and 146 architecture assertions.

## Options considered

The pack records its deployment alternatives as two surface contracts: a static, account-free public snapshot versus a signed-in operator console on the same origin, where the console signs in by auth-code + PKCE S256 and keeps the access token in memory (ADR 0001). Live data is read from a generated snapshot file rather than from GitHub or the app backend at page load, so the public boundary is structural rows only and any destination without a live source keeps the DESIGN ribbon. Standards artefacts are derived from the record — `seed/output-standard.json` names each artefact's standard, level, subject, mandatory flag and section sources, and `scripts/generate-standards.py` publishes `data/standards.json` plus one page per artefact — rather than hand-authored, and an absent set is published as absent. The architecture page keeps its thirteen Mermaid sources pre-rendered and committed instead of loading a runtime at view time.

## Risks

The central control is against mock drift: a destination is added to the live V2 shell only when its screen reads real rows, so a preview cannot be presented as a live surface, and the prototype must never imply that a preview is a working write path. `check-data.cjs` guards the snapshot against manifest-schema, per-file SHA-256 and byte-length drift, the secret-metadata-only rule, emails and credential-shaped strings, and the ordering that loads the snapshot before `v2.js`; `check-architecture.cjs` asserts each embedded Mermaid source is byte-equal to its `.mmd` file. `check-console.cjs` asserts the signed-out pack makes zero API requests and that 401/412 paths render rather than retry. The closing limit is explicit: the passes verify the offline interaction study, not backend integration, security enforcement, scheduling calculations, semantic model legality or standards conformance.

## Dependency map

Direction is app → snapshot → pack: the app image serves `/design/`, `conveyor snapshot` writes the payload, and the pack never calls GitHub or the API at page load. The live shell depends on the app's action manifest, because the nav shows a destination only when the caller's manifest carries its first read, and the console's controls depend on `GET /api/actions` plus the session. The publish path depends on `publish.design`, which builds the pack and opens a pull request against `docs/design/` in the pack repository and never merges it (target repointed in #364). The standards pages and the four-level delivery visualisation consume the same published rows — `data/standards.json`, `data/rework.json` and `snapshot.js` — so their order is record → snapshot → pack, not the reverse.

Sources: docs/design/STUDIO-SPEC.md
