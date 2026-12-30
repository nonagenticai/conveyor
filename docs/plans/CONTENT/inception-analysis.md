---
document: CONTENT/inception-analysis
version: 1
status: draft
project: CONTENT
category: inception-analysis
owner: solution-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: inception-analysis
phase: a
plateau: psa
---

# CONTENT — Content production — Inception analysis

Baseline: `main@1512f64e3dd077421d29ab55d09da4e0a2f5b647`, measured 2026-12-28; the acceptance and
live-record rows were measured again on 2026-12-30. Live record snapshot on
2026-12-30: `docs/design/data/manifest.json` git_sha `0233ef455da561b144e34d4ec137709d4d5d0cf8`, generated 2026-12-27.

## Current state (measured)

| Part | State | Evidence |
|---|---|---|
| Design pack | DONE | `docs/plans/inception/CONTENT/` (brief, analysis, architecture design); `docs/plans/content-production.md` (20 requirements R1–R20, 13 scenarios); `docs/plans/content-production/issue-map.md` (WP1–WP5); `scripts/ci/check-content-plan.py` exits 0 |
| Architecture register | DONE | `docs/architecture/content/manifest.json` (`model-artefacts/v1`): 8 models, 11 artefacts, 4 BPMN processes; `scripts/model-artefacts.py --check --project CONTENT` exits 0 |
| CONTENT project row | RECORDED | live `development_projects` `01a289d0-b16c-77b5-adc0-faad7e8b5ead`, status `active`, version 3, created 2026-12-18; `seed/programme.json` carries the row |
| Programme definition | DONE | `seed/programme-definition.json` names CONTENT in the tranche-0 projects |
| Implementation and tests | DONE | `crates/actions/tests/content_spec.rs`, `content_evidence.rs`, `content_benchmarks.rs`, `content_figures.rs`, `content_checks.rs`, `content_qa.rs`, `content_build_verify.rs`, `content_delivery.rs`, `content_website_adapter.rs`, `content_newsletter.rs`, `content_video_inputs.rs`, `content_e2e.rs`, `content_multimedia_assets.rs`, `media_content_render.rs`; offline harnesses `content_wp2.sh`, `content_wp3.sh`, `content_wp4.sh`, `content_wp5.sh` |
| Acceptance manifest | DONE (this delivery) | `acceptance/programme/CONTENT.toml`: 29 checks, 13 scenarios, no scope row (open gaps listed); evidence_class behavioural |
| Scenario-run receipt | OUTDATED on 2026-12-30 | measured 2026-12-30 at `7a5d97c6b1`: `docs/evidence/rework/CONTENT/scenario-runs.json`: 13 of 13 passed, recorded before the last change of the manifest and the proof harness; BCPC.2 exit 1 |
| CI evidence pin | DONE | `docs/evidence/rework/CONTENT/ci-evidence.json`: 26 Rust tests passed in merge_group run 52672690626 at `ccadabac0b` |
| Closure package | DONE (this delivery) | `docs/plans/CONTENT/` (16 documents covering the 18 declared outputs) |
| Live contract, artefacts, baseline, review | RECORDED 2026-12-29 | scope, schedule and cost baselines approved; delivery contract live; 4 mandatory artefacts approved; one Phase-G review, level `compliant`; the `statement_of_architecture_work` contract is still a draft |
| Work packages | OPEN on 2026-12-30 | 3 work packages and the deliverable open in the A3 plan and on the live record |

## Reuse sources

| Source | What it answers |
|---|---|
| `docs/plans/inception/CONTENT/00-project-brief.md`, `01-inception-analysis.md`, `02-architecture-design.md` | the inception record, boundary and design |
| `docs/plans/content-production.md` and `docs/plans/content-production/issue-map.md` | the 20 requirements, 13 acceptance scenarios, milestones M1–M3 and WP1–WP5 |
| `docs/plans/content-production/issues/` | the five draft work-package bodies |
| `docs/architecture/content/` | the model-backed register: 8 models, 11 artefacts, 4 processes |
| `crates/actions/tests/content_*.rs` and `scripts/ci/tests/content_wp2.sh` … `content_wp5.sh` | the implementation tests and their offline harnesses |

## Risks

- The Phase-G review of 2026-12-29 is `compliant` while the three work packages are open, no scenario
  tests RQ-08 and CONTENT.10 tests only a part of CON-01. The project must not close on that review
  alone.
- The CI evidence pin binds only the files that it lists; a change to one of them turns the scenarios
  red until a new run is recorded, and a change to another dependency is not detected.
- All 13 scenarios pass in tests when no content package is delivered to its channel.
