---
document_id: "01a27589-4dab-7670-a7f0-213b5078ee2a"
version: 1
title: "Definition of done — Publish the SPEC_V2 studio design pack, live"
project: "DESIGN-PUBLISH"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:32:37.343+00:00"
---

# Definition of done — Publish the SPEC_V2 studio design pack, live

## Acceptance criteria

| Criterion | Verify |
|---|---|
| `/design` is served from the conveyor app image and redirects to `/design/` | `curl -sI https://conveyor.nonagentic.ai/design`; `curl -s https://conveyor.nonagentic.ai/design/` |
| The pack is tracked and the headless-Chrome passes are green | the five `check-*.cjs` passes; `git diff --check` |
| Signed-out makes zero API requests; signed-in sends the real action requests and renders 401 and 412 | `node docs/design/scripts/check-console.cjs` |
| The data gate holds: schema, per-file hash and length, secret metadata only, no emails or credential shapes, snapshot load order; placeholder exits 0 | `node docs/design/scripts/check-data.cjs` |
| The conveyor's rows are the source: programme `conveyor-buildout`, one project per plan, issue links, deterministic full-public-except-secrets snapshot, LIVE ribbon hash and sha | the #33 and #37 evidence; `check-v2.cjs` signed-in boards |
| Feedback resolves as GitHub Discussions and Issues | the #36 evidence |
| Every project declares `expected_outputs`; the checklist marks the first missing row as next; the rule is by project kind | `python3 scripts/build-programme-seed.py --check`; `check-v2.cjs` |
| The V2 registration is true in the index and the seed, and the tranches are derived and published | the #89 and #103 evidence; `python3 scripts/build-coverage.py --check` |
| The live engine proof (A5) ran against the deployed revision | the #97 evidence |
| A mandatory artefact needing an unmade decision is published as the absent line, never invented | `python3 scripts/check-output-standard.py`; the generated pages under `docs/standards/` |

## Evidence at completion

All eight issues are closed in the registry. The project row reads `status: closed`, `measured_status: built`, `tranche: 0`, `adm_phase: Preliminary`, `plateau: definition`, with `depends_on: []`. The check counts recorded in the plan's Verification section are 233, 139, 180, 119 and 146 (measured 2026-11-16) plus the data and console gates, all green. The live route serves the pack and the placeholder snapshot exits 0. The Execution room's empty queue and the absent binary artefacts are stated limits carried in the plan, not silent omissions.

## Repo gate

The project's gates are the six Chrome passes, the console gate, the data gate, `python3 scripts/build-programme-seed.py --check`, `python3 scripts/build-coverage.py --check`, `python3 scripts/check-output-standard.py`, `python3 scripts/audit-programme-conformance.py --self-test`, `git diff --check`, and the image build. The compile and lint verdict for the handler change is the repository's GitHub-hosted preflight and the unit's PR CI; the historical local `rbuild` route is retired and is not a gate.

## Merge and closure

Each unit closed by its own PR and its branch was deleted. The project closed at tranche 0, and the tranche-0 review — continue, pause or stop — is the sponsoring group's separate act, not a merge in this project. The closure output the project owes is the `closure-review`; the project's own record is the closed row.

## Links

- Plan: `docs/design/STUDIO-SPEC.md`; units #32, #33, #36, #37, #89, #97, #103, #149.
- Record: the DESIGN-PUBLISH project row; benefit B4; outcome O6.
