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
| Acceptance manifest | `acceptance/programme/BLOG-PROGRAMME.toml` | evidence_class behavioural; 15 checks; 7 scenarios; no scope row, the open gaps are listed |
| Proof harness | `scripts/ci/tests/blog_content_projects_acceptance_proof.sh` | the 7 scenario proofs: 3 unit tests of the audit file, and 4 checks that the named Rust tests are defined and not ignored |
| Scenario-run receipt | `docs/evidence/rework/BLOG-PROGRAMME/scenario-runs.json` | scenario-runs/v1. On 2026-12-30 at `7a5d97c6b1`: recorded at design-pack snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8`, 7 of 7 passed, older than the manifest and the harness of that commit |
| CI evidence pin | `docs/evidence/rework/BLOG-PROGRAMME/ci-evidence.json` | the 7 Rust tests of svc-32.1 to .4 passed in run 52526366282 at `bded11bbf2` |
| Manifest-coverage fixture | `scripts/ci/tests/blog_content_manifest_coverage.sh` | BCMC.1–3 (BCMC.4 is for the REMED manifest) |
| Closure-package fixture | `scripts/ci/tests/blog_content_projects_closure_package.sh` | BCPC.1–2 |
| Capability gate receipt | `docs/evidence/rework/BLOG-PROGRAMME.json` | on 2026-12-30 at `7a5d97c6b1` it held the run of 2026-12-28, when the manifest had 1 check: `BLOG-PROGRAMME-capability-gate` pass, verdict green. That run says nothing about the other 14 checks |
| Test pins | `docs/evidence/rework/BLOG-PROGRAMME/test-pins.json` | sha256 pins of `blog_seam.rs`, `blog_seam_variable.rs`, `blog_verify_retrieval.rs` (refreshed for `blog_seam_variable.rs` after #4275) |
| Output provenance | `docs/evidence/rework/BLOG-PROGRAMME/output-provenance.json` | 53 outputs; gate_recorded 53, commit_recorded 0, owner_recorded 53 |
| P2 gap | `docs/evidence/rework/BLOG-PROGRAMME/p2-provenance-gap.json` | state OPEN; it names #2918 as owner, and that GitHub issue is closed |
| Status gaps | `docs/evidence/rework/BLOG-PROGRAMME/status-gaps.md` | the hold-open record |

## Proof routes

- Offline proof: `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh` runs the 7
  scenarios without compiling, without network and without a database.
- Rust proofs: `crates/actions/tests/blog_start.rs`, `blog_render.rs`, `blog_publish.rs`,
  `blog_verify_retrieval.rs`; the 7 named tests are defined and not `#[ignore]`d, and passed in the
  pinned CI run (local Rust compilation is withheld, owner direction 2026-11-20).
- Live verify: `python3 scripts/verify-project.py --project BLOG-PROGRAMME` reported 15 checks and
  7 failures on 2026-12-30 at `7a5d97c6b1`, on the snapshot `0233ef455d` of 2026-12-27: baseline, contract,
  review, WSJF, demo credit, scope coverage and benefit measurement. The live record has the first four
  since 2026-12-29; that snapshot does not show them.

## Honest limits

All of this is as measured on 2026-12-30 at `7a5d97c6b1`. The receipt was generated against the design-pack
data of snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8`. `BLOG-PROGRAMME-scope-coverage` was red for
three reasons: that snapshot has no approved scope baseline (the live record has one since
2026-12-29), the receipt was older than the manifest and the harness, and no scenario tested the open
gaps that the manifest lists. A newer snapshot and receipt can remove only the first two. The P2
provenance gap was OPEN.
