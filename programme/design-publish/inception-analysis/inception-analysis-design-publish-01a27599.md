---
document_id: "01a27599-be46-7270-8fbb-4171fddc688b"
version: 1
title: "Inception Analysis — DESIGN-PUBLISH"
project: "DESIGN-PUBLISH"
unit: "DESIGN-PUBLISH"
category: "inception-analysis"
published_at: "2026-12-14T17:44:10.773831+00:00"
---

# Inception Analysis — DESIGN-PUBLISH

## Current state

The studio pack is a static offline design study: `docs/design/studio.html` with `studio.js`/`studio.css` (the S12 editors and workbenches), `enterprise.js`/`enterprise.css` (programme surfaces and sources & retrieval), `learning.js` (knowledge design, scoped memory, measurement), `v2.js` (the SPEC_V2 destinations, procedure workspace, explain-context and V2 sidebar) and `architecture.js` (the System architecture page and UI map). It opens directly in a browser with no build, server or account, using local IBM Plex fonts and code-native SVG so the study has no external network dependency. The destination map separates V1-implemented surfaces (R), V2 proposed previews (P) and retained legacy studies (L); a proposed destination carries a ribbon and makes no backend call. `data/` is the live-data boundary: `data/snapshot.js` is a placeholder (`window.CONVEYOR_SNAPSHOT = null`, DESIGN mode) until `conveyor snapshot --out docs/design/data` writes the `design-snapshot/v1` payload and its raw JSON files. The pack is also served read-only at `conveyor.nonagentic.ai/design` from the app image, with an operator console on the same origin that signs in by auth-code + PKCE S256 (realm `conveyor`, public client `conveyor-web`) and calls the app's own actions.

## Reuse sources

The existing pack itself: the S12 editors, the programme surfaces, the learning and workbench surfaces, the V2 destination pages and their CSS, and the architecture page's Mermaid sources with their light/dark SVG pairs. The app's existing read and write contracts: `GET /api/actions` as the manifest gate, `cards.create|move|comment|claim|release`, `projects.update`, `process_runs.start`, `runs.list|get|cancel`, `approvals.decide` and `documents.compose|update`. The snapshot generator `conveyor snapshot --out docs/design/data`, which emits `manifest.json`, `programme.json`, `organisation.json`, `config.json`, `work.json`, `artefacts.json`, `measure.json`, `secrets.json`, `evidence.json` and `feedback.json`, plus the committed issue registry `data/issues.json` from `scripts/fetch-issues.sh`. The headless-Chrome check harness (`check-studio.cjs`, `check-learning.cjs`, `check-v2.cjs`, `check-workbench.cjs`, `check-architecture.cjs`, `check-data.cjs`, `check-console.cjs`) and its Playwright-core/local-Chrome setup. The app image's web stage, which already copies `docs/` and the data directory beside the runtime files.

## Build vs reuse

Reuse the pack's pages, components, CSS and diagram sources; reuse the app's action registry and existing actions rather than adding a backend for the pack; reuse the snapshot generator and the check harness. Build only the delivery of the pack as a live surface: the snapshot payload and its integrity gate, the LIVE ribbon (payload hash, timestamp, git sha), the operator console's auth and write path, the `publish.design` action that builds the pack and opens a pull request against `docs/design/`, and the `check-console.cjs` gate. The public snapshot stays read-only — no accounts, no page-load calls to GitHub or the backend, structural rows only — while the console never simulates a request and never merges its own pull request. No destination with a live source may render a fixture, and no second frontend is built.

## Risks

- **Fixture/live drift**: a destination with no live source must keep its DESIGN ribbon. First check: `check-data.cjs` in DESIGN mode (no-op, exit 0) and with a payload (manifest schema, every file's SHA-256 and byte length, the `window.CONVEYOR_SNAPSHOT` assignment).
- **Snapshot leaks**: the payload is structural rows and secret metadata only. First check: `check-data.cjs` asserts the absence of emails and credential-shaped strings.
- **Console simulation or manifest bypass**: a control whose action is absent from the caller's manifest must not render. First check: `check-console.cjs` asserts zero API requests signed out, the exact signed-in intake/move/comment/claim/release requests, and rendered 401/412 rather than retried.
- **Publish round-trip**: `publish.design` builds the pack and opens a pull request against `docs/design/`. First check: run the console's publish path and the pack build/check scripts on the emitted tree.
- **Offline claim breaks**: an external font, script or asset makes the study depend on the network. First check: `check-studio.cjs` asserts zero external network dependencies and no failed assets.

Sources: docs/design/STUDIO-SPEC.md (introduction, review paths, destination map, existing implementation versus proposed UI, files and boundaries, two surfaces, verification)
