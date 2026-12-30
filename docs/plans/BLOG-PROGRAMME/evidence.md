---
document: BLOG-PROGRAMME/evidence
version: 1
status: draft
project: BLOG-PROGRAMME
category: evidence
owner: quality-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: evidence
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Evidence

## Committed evidence

| Artefact | Path | What it records |
|---|---|---|
| Acceptance manifest | `acceptance/programme/BLOG-PROGRAMME.toml` | evidence_class behavioural; 13 checks; 7 scenarios; no scope row, the open gaps are listed |
| Proof harness | `scripts/ci/tests/blog_content_projects_acceptance_proof.sh` | the 7 scenario proofs (unit tests, Rust test definitions, harness filters) |
| Scenario-run receipt | `docs/evidence/rework/BLOG-PROGRAMME/scenario-runs.json` | scenario-runs/v1 at design-pack snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8`; every scenario passed |
| Manifest-coverage fixture | `scripts/ci/tests/blog_content_manifest_coverage.sh` | BCMC.1–3 |
| Closure-package fixture | `scripts/ci/tests/blog_content_projects_closure_package.sh` | BCPC.1–2 |
| Capability gate receipt | `docs/evidence/rework/BLOG-PROGRAMME.json` | `BLOG-PROGRAMME-capability-gate` pass, verdict green |
| Test pins | `docs/evidence/rework/BLOG-PROGRAMME/test-pins.json` | sha256 pins of `blog_seam.rs`, `blog_seam_variable.rs`, `blog_verify_retrieval.rs` (refreshed for `blog_seam_variable.rs` after #4275) |
| Output provenance | `docs/evidence/rework/BLOG-PROGRAMME/output-provenance.json` | 53 outputs; gate_recorded 53, commit_recorded 0, owner_recorded 53 |
| P2 gap | `docs/evidence/rework/BLOG-PROGRAMME/p2-provenance-gap.json` | state OPEN, owned by #2918 |
| Status gaps | `docs/evidence/rework/BLOG-PROGRAMME/status-gaps.md` | the hold-open record |

## Proof routes

- Offline proof: `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh` runs the 7
  scenarios without compiling, without network and without a database.
- Rust proofs: `crates/actions/tests/blog_start.rs`, `blog_render.rs`, `blog_publish.rs`,
  `blog_verify_retrieval.rs`; their tests are defined and not `#[ignore]`d, and execute in CI's
  checks-shard (local Rust compilation is withheld, owner direction 2026-11-20).
- Live verify: `python3 scripts/verify-project.py --project BLOG-PROGRAMME` reports 13 checks and
  6 failures on the design-pack snapshot; the failures are the live record gaps
  (baseline, contract, review, WSJF, demo credit, scope coverage), not paperwork.

## Honest limits

The receipt snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` is the design-pack data pin the receipt was generated
against; the live record has no approved scope baseline, so `scope_coverage` stays red until the
baseline is approved, the receipt is refreshed at the merge SHA and scenarios test the open gaps that
the manifest lists. The P2 provenance gap stays
OPEN.
