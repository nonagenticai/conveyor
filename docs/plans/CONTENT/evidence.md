---
document: CONTENT/evidence
version: 1
status: draft
project: CONTENT
category: evidence
owner: quality-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: evidence
phase: a
plateau: psa
---

# CONTENT — Content production — Evidence

## Committed evidence

| Artefact | Path | What it records |
|---|---|---|
| Acceptance manifest | `acceptance/programme/CONTENT.toml` | evidence_class behavioural; 29 checks; 13 scenarios; no scope row, the open gaps are listed |
| Proof harness | `scripts/ci/tests/blog_content_projects_acceptance_proof.sh` | the 13 scenario proofs (CI evidence pin, Rust test definitions, `content_wp2/3/4/5.sh` filters, `check-content-plan.py --continuity`) |
| Scenario-run receipt | `docs/evidence/rework/CONTENT/scenario-runs.json` | scenario-runs/v1. On 2026-12-30 at `7a5d97c6b1`: recorded at design-pack snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8`, 13 of 13 passed, older than the manifest and the harness of that commit |
| CI evidence pin | `docs/evidence/rework/CONTENT/ci-evidence.json` | the 26 Rust tests of CONTENT.1–11 and .13 passed in merge_group run 52672690626 at `ccadabac0b` |
| Manifest-coverage fixture | `scripts/ci/tests/blog_content_manifest_coverage.sh` | BCMC.1–3 (BCMC.4 is for the REMED manifest) |
| Closure-package fixture | `scripts/ci/tests/blog_content_projects_closure_package.sh` | BCPC.1–2 |
| Acceptance receipt | `docs/evidence/rework/CONTENT.json` | on 2026-12-30 at `7a5d97c6b1` it held the verify-project run of 2026-12-28: red, 13 failures |
| Continuity | `seed/programme-definition.json` | the tranche-0 projects name CONTENT |
| Slice #3897 | `acceptance/programme/CONTENT.toml` CONTENT.10 | bound to `content_wp4.sh contentwp4.10` and to the CI evidence pin |

## Proof routes

- Offline proof: `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh` runs the 13
  scenarios without compiling, without network and without a database.
- Rust proofs: 26 named tests in 14 files under `crates/actions/tests/`: `content_spec.rs`,
  `content_evidence.rs`, `content_benchmarks.rs`, `content_figures.rs`, `content_checks.rs`,
  `content_qa.rs`, `content_build_verify.rs`, `content_delivery.rs`, `content_website_adapter.rs`,
  `content_newsletter.rs`, `content_video_inputs.rs`, `content_multimedia_assets.rs`,
  `content_e2e.rs` and `media_content_render.rs`. They passed in the pinned CI run (local Rust
  compilation is withheld, owner direction 2026-11-20).
- Live verify: `python3 scripts/verify-project.py --project CONTENT` failed 7 of the 29 checks
  on 2026-12-30 at `7a5d97c6b1`, on the snapshot `0233ef455d` of 2026-12-27: baseline, contract, review,
  WSJF, demo credit, scope coverage and benefit measurement. It also counts the derived `gate` line, so
  it printed 30 checks and 8 failures. The live record has the first four since 2026-12-29; that
  snapshot does not show them.

## Honest limits

All of this is as measured on 2026-12-30 at `7a5d97c6b1`. The receipt was generated against the design-pack
data of snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8`. `CONTENT-scope-coverage` was red for
three reasons: that snapshot has no approved scope baseline (the live record has one since
2026-12-29), the receipt was older than the manifest and the harness, and no scenario tested the open
gaps that the manifest lists. A newer snapshot and receipt can remove only the first two.

The CI evidence pin binds only the test and source files that it lists. It does not show whether
another file that the tests depend on has changed. For CONTENT.11 the pin covers the shared asset
plan only; that the blog programme is reused unchanged is checked against source text.
