# Inception Analysis — T18 The real V2 UI (retrospective, 2026-11-28)

## Current state

The live row at the 2026-11-28 snapshot: `active` at version 1, track `v2`, ADM phase `G`, plateau `capability`, tranche 4. Portfolio and delivery, programme and benefits, organisation and release, authoring and procedures, execution, improvement, operations, tools and architecture. The v4 audit derives 11 open packages: std-delivery-acceptance-criteria-t18, std-delivery-definition-of-done-t18, std-delivery-definition-of-ready-t18, std-delivery-user-stories-t18, std-pmp-change-control-t18, std-pmp-closure-review-t18, std-pmp-project-baseline-t18, std-pmp-project-registers-t18, std-togaf-architecture-artifact-t18, std-togaf-compliance-review-t18, std-togaf-phase-g-t18-g.

## Reuse sources

Reuse `apps/web/src/app.rs` (router, sidebar and top bar), `api.rs` (If-Match, Idempotency-Key and approval-id request shapes), `auth.rs` (OIDC PKCE with an in-memory token), `state.rs` (tenant, me and manifest signals), `sse.rs`, `components.rs` and `palette.rs`; the existing screen modules and V1 specs; the e2e harness (`fixture.ts`, `dev-server.mjs`, `playwright.config.ts`) and `web.yml`; the compiled action registry of SPEC_V2 §10.4; `docs/design/v2.js` and `STUDIO-SPEC.md` as the reviewed design reference; and the programme, work and measure read models exposed by the owning slices.

## Build vs reuse

In scope: the application shell and navigation, the route registry, the V2 destinations of SPEC_V2 §10.5 plus the execution room, the L1–L4 delivery view, one Playwright spec per destination, and the V2 coverage instrument measured from real routes. Out of scope: new tables, actions, events or ports; SSR, a mobile app or a second router; retiring or redesigning the design pack, which stays the public programme site at `/design/` and the reviewed reference (D64); the V1 routes, which are linked and not re-implemented; and any live tenant write or production fixture inside a pull request. The Phase-G review records the level `consistent` for the contract this pack requests; its finding names the historical record set as the gap the rework closes rather than claiming a gate pass.

## Risks

- T18-R1: The stale V2 coverage record cannot be regenerated before the tranche-4 review — docs/evidence/v2-coverage.json is stale: it reports seven destination rows as exists and four as extend (Architecture, Improve, Operations, Tools) while build-v2-coverage.py --check exits 1. The Phase-G review and the evidence Gap both record the stale record, so no acceptance claim may rest on it until it is regenerated from apps/web/src/app.rs and the present specs.
- T18-R2: Tools and the architecture destination remain honest gates with no destination spec — apps/web/src/app.rs registers /tools and /design/adm, but they render ToolsGate and AdmGate; there is no tools.spec.ts and admin.spec.ts covers /settings/admin rather than the ADM rail. R2 says a gate route is not a destination, so the SPEC_V2 section 12 gate cannot pass while those four coverage rows read extend.
