---
document_id: "01a2757d-e2b4-7248-8931-31db7b9caea4"
version: 1
title: "Closure review — DESIGN-PUBLISH (retrospective, 2026-11-21)"
project: "DESIGN-PUBLISH"
unit: ""
category: "closure-review"
published_at: "2026-12-14T17:04:15.237378+00:00"
---

# Closure review — DESIGN-PUBLISH (retrospective, 2026-11-21)

Project: DESIGN-PUBLISH — Publish the SPEC_V2 studio design pack, live · Track: programme · Tranche: 0 · Plan: docs/design/STUDIO-SPEC.md
Recorded retrospectively on 2026-11-21 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The runtime timestamp of the first close is not carried in the snapshot — not recoverable; the project row's `updated_at` is 2026-11-21T01:04:58Z.

## Outcome vs acceptance

The acceptance set is the project brief's four criteria plus the project's manifest gate. Evidence is measured against the tree at main@7314a2d0 and the live pack on 2026-11-21.

| Criterion | Evidence | Verdict |
|---|---|---|
| The public site renders the programme from Postgres | `data/snapshot.js` is written from the tenant's rows; the public sidebar names the programme only when the snapshot carries it (#470, 7d4e0d27); `/design/data/programme.json` returned 48 projects and this project's closed row at 17:36Z | pass |
| A published output appears at its stable URL | 165 committed output pages, every one named by `docs/design/docs/outputs.js` (check-outputs.cjs, #516); `/design/docs/output-01a1e686-6efd-7683-9d5a-27e5b05081de.html` returned 200 live | pass |
| Signed out there is no API request and no write control | `node docs/design/scripts/check-console.cjs` proves a signed-out pack makes zero API requests, a signed-in one sends the actions it renders, and the 401/412 paths are rendered; it is a step of the design-pack job | pass |
| The pack's claims are checked like code | the design-pack job runs `build-coverage.py --check`, `build-docs.py --check`, the conformance audit and the output-standard check, with the six surface checks | pass |
| The manifest gate: the closure review exists and every declared closure output is published; the project re-closes through the one gate | this document, published by `documents.compose` and `documents.publish`; the project declares `closure-review`; the closure decided by `conveyor-approver` | pass — this record |

One measured deviation, carried to Open items rather than counted as a pass: the live public window at 2026-11-21T17:36Z names 102 outputs (index generated 17:23:48Z) and not this project's `project-brief`, so `https://conveyor.nonagentic.ai/design/docs/output-01a1e007-1347-7298-8987-ea4c3b739d02.html` returns 404 while the committed pack carries the page and names it. The criterion above is satisfied by the evidence output's stable URL; the brief's absence is a state of the publication window.

## Evidence

- **Units.** #32 (publish the pack at conveyor.nonagentic.ai/design), #33 (live build surface), #36 (the public build surface — sanitation, docs-as-HTML, feedback links), #37 (wipe history, flip the repo public, republish), #89 (the V2 registration true in the index and the seed), #97 (the A5 live engine proof), #103 (measure the plan, derive the tranches, publish the truth), #149 (the work store — expected outputs and the checklist): all closed.
- **Commits.** 96a3d47b 2026-11-12 (the pack's first commit); 5cf3d758 2026-11-13 (the authenticated operator surface); 085b11d0 2026-11-15 (the live public window from Postgres); 318fa4d1 2026-11-16 (one output standard and the next-output queue); eebf7c14 2026-11-16 (#149, expected outputs and the project checklist); 0ae39771 2026-11-19 (#97, the A5 live engine proof); 9da8e8c1 2026-11-20 (publish the programme snapshot); 06ba0fe3 2026-11-20 (restore the 165 output pages and refuse the index/pages drift, #515/#516).
- **Snapshot** (a33e6562, generated 2026-11-20T11:50:50Z): `manifest.json` binds 12 data files by sha256; `programme.json` carries 48 projects and a 235-issue registry; `msp.json` 6 benefit profiles, 6 links and 14 tranches; `architecture.json` 3 artefacts, 1 contract and 10 standard types, 78 records; `documents.json` 112 documents (Plans 57, Evidence 39, Decisions 8, Spec 4, Design 3, Root 1); `outputs.js` 165 entries against 165 committed pages.
- **Coverage.** `coverage.json` measures the project `built`, 0 open units, evidence `docs/design/README.md` and `docs/design/studio.html`; its recorded gap is "published by PR today; P4 makes it live from the tenant rows".
- **Live, 2026-11-21T17:36Z.** `/design/` 200; `/design/data/manifest.json` 200 with git_sha a33e6562; `/design/data/programme.json` 200, generated 17:23:48Z; `/design/docs/output-01a1e686-6efd-7683-9d5a-27e5b05081de.html` 200; `/design/docs/output-01a1e007-1347-7298-8987-ea4c3b739d02.html` 404.
- **Register.** The MSP/TOGAF/SAFe conformance snapshot 5dfd3fa0 (2026-11-21T11:06:22Z) records this project at 1 P0 (`closed_without_closure_review`) and 1 P1 (`unpublished_declared_output`: closure-review), against 149 gaps programme-wide (27 P0, 119 P1, 3 P2).
- **Gates.** The design-pack job in `.github/workflows/ci-public.yml` (20-minute timeout, pinned Playwright 1.62.1) runs the pack's data checks, `build-docs.py --check` and the six surface checks; `acceptance/programme/DESIGN-PUBLISH.toml` is the close's own manifest, and `scripts/verify-project.py` writes its result to `docs/evidence/rework/DESIGN-PUBLISH.json`.

## Open items

Each gap is carried here with an owner and a next step; none is treated as satisfied.

- **The live window is narrower than the committed pack** — 102 live outputs against 165 committed pages at 2026-11-21T17:36Z, and this project's `project-brief` (01a1e007-1347-7298-8987-ea4c3b739d02) 404s live. Owner: the tenant admin publisher with the design-pack unit. Next step: establish whether the brief was unpublished or the window was regenerated from a narrower row set, then republish or record the unpublish as a decision.
- **The committed data lags the tree** — the committed snapshot is generated at a33e6562 while origin/main is 7314a2d0 (2026-11-21); the issue-registry workflow regenerates it on a generated-data PR. Owner: design-pack unit. Next step: confirm the next generated PR carries the current registry.
- **The study pages still read the snapshot, not the tenant rows** — the project's own recorded gap, "published by PR today; P4 makes it live from the tenant rows". Owner: P4. Next step: P4's unit replaces the fixture path.
- **B1's baseline is unmeasured** — "not measured - no instrument exists (recorded as a kata on the kata project)", and the tranche-0 review names the BCM unstaffed. Owner: B1's owner job with the tranche-1 review. Next step: staff the BCM and take the first decision-row count from the action ledger.
- **The assignment's `index/v2` path does not exist** — no commit on any ref ever added a file under `docs/design/index/`; the tree carries `studio.html` (the entry) and `v2.js` / `v2.css` (the V2 study), which are the corresponding surfaces. Owner: the rework's content author. Next step: none in the pack; recorded as not recoverable.
- **The first close's timestamp is not in the snapshot** — the project row carries `updated_at` 2026-11-21T01:04:58Z and no closed-at field; the closure date is not recoverable from the pack.

## Decision

Close. The delivery is compliant: the four acceptance criteria and the manifest gate hold on the evidence above, and the two findings that kept the earlier close open — P0 `closed_without_closure_review` and P1 `unpublished_declared_output` — are cleared by this published record. The closure decision is taken by `conveyor-approver`, distinct from the requester `conveyor-e2e`, under delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The open items above are owned and dated; they are not conditions of the close.
