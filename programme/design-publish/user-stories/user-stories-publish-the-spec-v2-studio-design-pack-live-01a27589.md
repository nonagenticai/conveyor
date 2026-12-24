---
document_id: "01a27589-4590-7514-ad35-836adf0b0133"
version: 1
title: "User stories — Publish the SPEC_V2 studio design pack, live"
project: "DESIGN-PUBLISH"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:32:35.469214+00:00"
---

# User stories — Publish the SPEC_V2 studio design pack, live

## Personas

- **The public reader** — opens `https://conveyor.nonagentic.ai/design/` with no account and reads the studio pack and its generated standards artefacts.
- **The outside contributor** — challenges a published output through GitHub Discussions or an Issue, so feedback is recorded in the repository the pack is published from.
- **The tenant operator** — signs into the design origin and drives the real card loop from the console: intake, move, comment, claim, release.
- **The delivery lead** — reads a project's workspace: board, plan, linked issues, text outputs and Publish.
- **The standards author** — composes a project's expected outputs and reads the generated MSP/TOGAF/SAFe/PMP artefacts under `docs/standards/`.
- **The design author** — maintains the pack (`studio.html`, `v2.js`/`v2.css`, the enterprise, learning and architecture modules) and its checks.

## Stories

- As the public reader, I want `/design` served from the conveyor app image with `/design` redirecting to `/design/`, so the SPEC_V2 model is inspectable without an account and without any API call.
- As the design author, I want the pack tracked in the repository and gated by the headless-Chrome passes, so the published site cannot drift from the committed source.
- As the tenant operator, I want to sign in on the design origin with auth-code plus PKCE S256 against realm `conveyor` and public client `conveyor-web`, so the Plan Boards tab and the Projects workspace send the real action requests and never simulate them.
- As the delivery lead, I want the conveyor's own rows to be the source of truth — programme `conveyor-buildout`, one project per current plan, the GitHub issue registry linked per project — so the site renders live data under a LIVE ribbon naming the payload hash, timestamp and git sha.
- As the standards author, I want every programme project to declare its expected outputs and each generated artefact to render its named rows or a fixed absent line, so an absent or partial mandatory artefact names the rework package that must close.
- As the outside contributor, I want to raise feedback as a GitHub Discussion or Issue, so a challenge to a published output becomes a recorded contribution.

## Scenarios

- Given a request for `/design` without the trailing slash, when the static handler resolves it to a directory with its own `index.html`, then the slashless form redirects and the slash form serves the pack's index, while every other extensionless SPA path is unchanged.
- Given the public snapshot — signed out, or a checkout whose `snapshot.js` is the placeholder — when the page loads, then it makes zero API requests and the data gate reports DESIGN mode and exits 0; only the theme preference survives a reload.
- Given the operator console signed in, when the Plan Boards tab renders the tenant's projects, boards and cards and a control is used, then the intake, move, comment, claim and release requests are sent and the 401 and 412 paths are rendered rather than retried.
- Given the image's web stage copies the generated documents and the data directory beside the runtime files, when the console opens its Documents destination, then the document pages and data links resolve.
- Given a snapshot payload, when `check-data.cjs` runs, then the manifest schema, every file's SHA-256 and byte length, the secret-metadata-only rule, the absence of emails and credential-shaped strings, and the load order of the snapshot before `v2.js` are verified.
- Given a mandatory artefact whose decision nobody made, when the generator publishes, then the artefact is the fixed absent line naming the record that would satisfy it, never an invented body.
- Given the eight closed units, when the tranche-0 review runs, then the project meets its acceptance with published evidence.

## Verify

- `node docs/design/scripts/check-studio.cjs` — 233 checks (measured 2026-11-16).
- `node docs/design/scripts/check-learning.cjs` — 139 checks.
- `node docs/design/scripts/check-v2.cjs` — 180 checks.
- `node docs/design/scripts/check-workbench.cjs` — 119 checks.
- `node docs/design/scripts/check-architecture.cjs` — 146 checks.
- `node docs/design/scripts/check-data.cjs` — the generated-data gate; DESIGN mode exits 0.
- `node docs/design/scripts/check-console.cjs` — the signed-out and signed-in console gate.
- `git diff --check`.

## Links

- Plan: `docs/design/STUDIO-SPEC.md` — Files and boundaries, Two surfaces, Verification.
- Units: #32, #33, #36, #37, #89, #97, #103, #149.
- Record: the DESIGN-PUBLISH project row; benefit B4 and outcome O6.

## Notes

Reconstructed from the programme record on 2026-11-28 for standard v4. The project row is closed with `measured_status: built`; this document is the Delivery narrative the standard asks for, not a new claim.
