---
document_id: "01a27589-4590-700a-a60f-6b4aa2073079"
version: 1
title: "Acceptance criteria — Publish the SPEC_V2 studio design pack, live"
project: "DESIGN-PUBLISH"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:32:36.060829+00:00"
---

# Acceptance criteria — Publish the SPEC_V2 studio design pack, live

## Scenarios

- The pack is served live: `https://conveyor.nonagentic.ai/design/` returns the studio pack from the conveyor app image, `/design` redirects to `/design/`, and `nonagentic.ai/design` 308-redirects to this site.
- The pack is tracked in the repository, including the System architecture page and its committed Mermaid SVG pairs, and the headless-Chrome passes are green.
- The signed-out pack makes zero API requests; the signed-in console sends the intake, move, comment, claim and release requests, and renders 401 and 412 rather than retrying.
- The image's web stage copies the generated documents and the data directory, so the console's Documents destination and data links resolve.
- The data gate verifies the manifest schema, every file's SHA-256 and byte length, the secret-metadata-only rule, the absence of emails and credential-shaped strings, and that `studio.html` loads the snapshot before `v2.js`; with the placeholder it reports DESIGN mode and exits 0.
- The conveyor's own rows are the source of truth: one programme `conveyor-buildout`, one project per current plan, the registered GitHub issues linked per project, and a deterministic full-public-except-secrets snapshot.
- Feedback is GitHub Discussions and Issues, reachable from the published pages.
- Every programme project declares `meta.expected_outputs`; the console renders expected against present per project and marks the first missing row as next. The rule is by project kind: `S##` gets `[project-brief]`; `T##` gets `[project-brief, analysis, architecture]`; `PLATFORM`, `SPEC-V2` and `DESIGN-PUBLISH` get `[project-brief]`; P0 gets its eight categories.
- The V2 registration is true in the design index and the programme seed, and the tranches are derived from the plan and published.
- The live engine proof (A5) runs against the deployed revision.
- A mandatory artefact whose decision nobody made is published as the fixed absent line, never invented.
- A generated-data gate failure on any of the above is a red check, not a warning.

## Verify commands

- `node docs/design/scripts/check-studio.cjs`
- `node docs/design/scripts/check-learning.cjs`
- `node docs/design/scripts/check-v2.cjs`
- `node docs/design/scripts/check-workbench.cjs`
- `node docs/design/scripts/check-architecture.cjs`
- `node docs/design/scripts/check-data.cjs`
- `node docs/design/scripts/check-console.cjs`
- `python3 scripts/build-programme-seed.py --check`
- `python3 scripts/build-coverage.py --check`
- `python3 scripts/check-output-standard.py`
- `python3 scripts/audit-programme-conformance.py --self-test`
- `curl -sI https://conveyor.nonagentic.ai/design` and `curl -s https://conveyor.nonagentic.ai/design/`
- `git diff --check`

## Results

Met at the project baseline and re-checked for this record. All eight units (#32, #33, #36, #37, #89, #97, #103, #149) are closed in the issue registry. #32 landed the pack in the repository, taught the static handler to serve a directory sub-site and published it in the image; #33, #36 and #37 made the conveyor's own rows the source of truth and published the build surface with sanitation, docs-as-HTML and feedback links; #89 made the V2 registration true in the index and the programme seed; #103 derived the tranches and published the truth; #149 added the expected-outputs rule and the project checklist; #97 proved the engine live against the deployed revision. The six Chrome passes, the console gate and the data gate are green at the counts recorded in the plan's Verification section (233, 139, 180, 119 and 146 checks plus the two gates, measured 2026-11-16). The live tenant still had no run and no approval row at closure, so the Execution room renders an honest empty queue until one starts; binary artefacts and object storage remain a separate unit. Both are stated limits, not misses.

## Status

met — the eight units closed, the pack is served live and the data and console gates hold. The tranche-0 review decision (continue, pause or stop) belongs to the sponsoring group's record, not to this project.

## Links

- Plan: `docs/design/STUDIO-SPEC.md` — Verification, Two surfaces, Files and boundaries.
- Units: #32, #33, #36, #37, #89, #97, #103, #149.
- Record: the DESIGN-PUBLISH project row; benefit B4; outcome O6.
