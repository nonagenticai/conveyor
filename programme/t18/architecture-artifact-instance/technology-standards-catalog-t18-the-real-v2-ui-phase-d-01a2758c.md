---
document_id: "01a2758c-df62-7006-93ae-d4fc2c686460"
version: 1
title: "Technology Standards Catalog — T18 The real V2 UI (Phase D)"
project: "T18"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:14.731932+00:00"
---

# Technology Standards Catalog — T18 The real V2 UI (Phase D)

## Metadata

Type catalog; phase D; plateau hld; owner the T18 lane under the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a20c80-b734-748a-b299-879ea19be681; tranche 4 id 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The standards are reconstructed from ADR 0001, ADR 0009, ADR 0013, SPEC_V2 §10.5.4 and the plan's verification section; each names an owner and a verifier that exists in the repository.

## Entries

Ten standards. The client stack stays Leptos CSR/WASM in the one binary; writes are action-only with the concurrency and approval headers; reads are literal GETs; auth is OIDC PKCE with an in-memory token; each destination has one four-state Playwright spec and web.yml is the browser gate; the coverage script is the measurement rule; the design pack is outside production; fixtures are banned; and the bundle budget is the render guard. The standards are the same ones the V1 application already follows, so T18 adds no technology choice.

## Links

Derives from ADR 0001, ADR 0009, ADR 0013, SPEC_V2 §10.5.4 and §12 T18, and docs/plans/T18-real-v2-ui.md §§5, 8 and 10. Verifiers are apps/web/src/api.rs, apps/web/src/auth.rs, apps/web/e2e, .github/workflows/web.yml, scripts/build-v2-coverage.py and acceptance/programme/T18.toml. Links the owning slices and issues #562–#566, #629 and #630; the design pack is a reference, not a standard for production code.

## Document

The document this catalog sits under is the T18 retrospective pack of 2026-11-24, published by scripts/rework-project.py. It records the Phase D standards that make the Phase B capabilities testable: the four-state spec, the action-only write, the literal-GET read and the coverage rule are the enforcement points the Phase-G review cites. It does not claim that every standard is currently green: the coverage check is red on stale output, and Tools and Architecture are gates. Project id 01a20c80-b734-748a-b299-879ea19be681.
