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
| Proof harness | `scripts/ci/tests/blog_content_projects_acceptance_proof.sh` | the 13 scenario proofs (Rust test definitions, `content_wp2/3/4/5.sh` filters, `check-content-plan.py --continuity`) |
| Scenario-run receipt | `docs/evidence/rework/CONTENT/scenario-runs.json` | scenario-runs/v1 at design-pack snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8`; every scenario passed |
| Manifest-coverage fixture | `scripts/ci/tests/blog_content_manifest_coverage.sh` | BCMC.1–3 |
| Closure-package fixture | `scripts/ci/tests/blog_content_projects_closure_package.sh` | BCPC.1–2 |
| Acceptance receipt | `docs/evidence/rework/CONTENT.json` | the last verify-project run for the project |
| Absorbed slice #3896 | `seed/programme-definition.json` | tranche-15 exit text names CONTENT |
| Absorbed slice #3897 | `acceptance/programme/CONTENT.toml` CONTENT.10 | bound to `content_wp4.sh contentwp4.10` |

## Proof routes

- Offline proof: `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh` runs the 13
  scenarios without compiling, without network and without a database.
- Rust proofs: `crates/actions/tests/content_spec.rs`, `content_evidence.rs`,
  `content_benchmarks.rs`; their named tests are defined and not `#[ignore]`d and execute in CI's
  checks-shard (local Rust compilation is withheld, owner direction 2026-11-20).
- Live verify: `python3 scripts/verify-project.py --project CONTENT` reports 29 checks and
  12 failures on the design-pack snapshot, with 0 paperwork findings; the failures
  are the live record gaps (baseline, contract, review, WSJF, demo credit, artefact standard,
  rework, scope coverage) and the three unrecorded CI evidence pins CONTENT.1–3.

## Honest limits

CONTENT.1–3 keep the CI-evidence-pin check path and stay honestly red: a pin requires a real CI
run at the design-pack snapshot SHA with run_id, test/source digests and output digest, and no
such run exists for these targets. The receipt snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` is the design-pack
data pin the receipt was generated against; the live record has no approved scope baseline, so
`scope_coverage` stays red until the baseline is approved, the receipt is refreshed and scenarios
test the open gaps that the manifest lists.
