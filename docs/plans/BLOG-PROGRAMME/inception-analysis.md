---
document: BLOG-PROGRAMME/inception-analysis
version: 1
status: draft
project: BLOG-PROGRAMME
category: inception-analysis
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
artifact_kind: inception-analysis
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Inception analysis

Baseline: `main@1512f64e3dd077421d29ab55d09da4e0a2f5b647`, measured 2026-12-28; the acceptance and
live-record rows were measured again on 2026-12-30. Live record snapshot on
2026-12-30: `docs/design/data/manifest.json` git_sha `0233ef455da561b144e34d4ec137709d4d5d0cf8`, generated 2026-12-27.

## Current state (measured)

| Part | State | Evidence |
|---|---|---|
| Plan set B01–B10 and R01–R11 | DONE | `docs/plans/blog/00-INDEX.md`, ten B-plans and eleven R-plans; `scripts/ci/check-blog-plans.py` exits 0 |
| Architecture register | DONE | `docs/architecture/blog-programme/manifest.json` (`model-artefacts/v1`): 8 models, 11 artefact files, 5 process artefacts; `scripts/model-artefacts.py --check --project BLOG-PROGRAMME` exits 0 |
| `blog.*` action family | DONE | 38 actions in `crates/actions/src/blog/` and `docs/design/data/actions.json`; `docs/plans/architecture/services/AS-32-blog.md` |
| Typed evidence tables | DONE | `migrations/0167_blog_evidence.sql`: `blog_claim`, `blog_artefact`, `blog_open_question`, `blog_article_evidence`, `blog_review` |
| Named workflows | DONE | `seed/processes/workflows/catalogue.yaml`: `blog.research`, `blog.divergent_authoring`, `blog.review` |
| Production seam tests | DONE (pinned) | `crates/actions/tests/blog_seam.rs`, `blog_seam_variable.rs`, `blog_verify_retrieval.rs`; six named tests sha256-pinned in `docs/evidence/rework/BLOG-PROGRAMME/test-pins.json` |
| Acceptance manifest | DONE (this delivery) | `acceptance/programme/BLOG-PROGRAMME.toml`: 15 checks, 7 scenarios, no scope row (open gaps listed) |
| Scenario-run receipt | OUTDATED on 2026-12-30 | measured 2026-12-30 at `7a5d97c6b1`: `docs/evidence/rework/BLOG-PROGRAMME/scenario-runs.json`: 7 of 7 passed, recorded before the last change of the manifest and the proof harness; BCPC.2 exit 1 |
| Closure package | DONE (this delivery) | `docs/plans/BLOG-PROGRAMME/` (16 documents covering the 18 declared outputs) |
| Output commit provenance (P2) | OPEN | `docs/evidence/rework/BLOG-PROGRAMME/p2-provenance-gap.json`: 53 outputs, gate_recorded 53, commit_recorded 0, owner_recorded 53, placeholder 0, thin 0; it names #2918 as owner, and that GitHub issue is closed |
| Live baseline, contract, review | RECORDED 2026-12-29 | scope, schedule and cost baselines approved; delivery contract live; one Phase-G review, level `compliant`; the `statement_of_intent` contract is still a draft |
| Work packages | OPEN on 2026-12-30 | 4 work packages and the deliverable open in the A3 plan and on the live record |

## Reuse sources

| Source | What it answers |
|---|---|
| `docs/plans/blog/B01-programme-and-delivery-model.md` … `B10-programme-governance.md` | the ten area plans: commissioning, research, dossier, divergent authoring, review, publish/retrieval, enablers, content contract, governance |
| `docs/plans/blog/R01-render.md` … `R11-integration.md` | the render, figure, ingestion, defect, integration and fan-out/convergence plans |
| `docs/plans/inception/BLOG-PROGRAMME/00-project-brief.md`, `01-inception-analysis.md`, `02-architecture-design.md` | the inception record and acceptance shape |
| `docs/plans/architecture/services/AS-32-blog.md` | the service boundary, action family and `svc-32.1`–`svc-32.4` acceptance |
| `docs/architecture/blog-programme/` | the model-backed architecture register |
| `docs/evidence/rework/BLOG-PROGRAMME/` | the gate receipt, output provenance, P2 gap record, status gaps and test pins |

## Risks

- The P2 output commit provenance gap (53 outputs, 0 commit recorded) is OPEN although
  GitHub issue #2918 is closed; the manifest and closure package record it as OPEN.
- The Phase-G review of 2026-12-29 is `compliant` while the four work packages are open and no
  scenario tests CON-01, RQ-08 or RQ-13. The project must not close on that review alone.
- Local Rust compilation is withheld (owner direction 2026-11-20); the six pinned seam tests
  execute in CI's checks-shard and the pin makes a gutted or ignored test a red check.
