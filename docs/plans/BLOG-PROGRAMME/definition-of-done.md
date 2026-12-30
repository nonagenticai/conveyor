---
document: BLOG-PROGRAMME/definition-of-done
version: 1
status: draft
project: BLOG-PROGRAMME
category: definition-of-done
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
artifact_kind: definition-of-done
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Definition of done

One row per scenario. Done means that every command exits 0 and prints `ok: <scenario-id>` at the PR
head. The results below were measured on 2026-12-30 at `7a5d97c6b1`; a later head needs a new
measurement.

For svc-32.1 to .4 a pass means that the named Rust tests are defined and not ignored. The tests
themselves passed in CI run 52526366282 at `bded11bbf2`.

| Scenario | Command | Result | SHA | Verify |
|---|---|---|---|---|
| `@verify=BLOG-PROGRAMME.1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.1` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.1` |
| `@verify=BLOG-PROGRAMME.2` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.2` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.2` |
| `@verify=BLOG-PROGRAMME.3` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.3` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.3` |
| `@verify=svc-32.1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.1` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.1` |
| `@verify=svc-32.2` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.2` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.2` |
| `@verify=svc-32.3` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.3` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.3` |
| `@verify=svc-32.4` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.4` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.4` |

## Delivery-level checks

| Check | Command | Result on 2026-12-30 | SHA |
|---|---|---|---|
| Manifest coverage | `bash scripts/ci/tests/blog_content_manifest_coverage.sh BCMC.1` | pass | `7a5d97c6b1` |
| Scenario commands at HEAD | `bash scripts/ci/tests/blog_content_manifest_coverage.sh BCMC.2` | pass | `7a5d97c6b1` |
| Scope coverage fixture | `bash scripts/ci/tests/blog_content_manifest_coverage.sh BCMC.3` | pass | `7a5d97c6b1` |
| Closure package | `bash scripts/ci/tests/blog_content_projects_closure_package.sh BCPC.1` | pass | `7a5d97c6b1` |
| Scenario-run receipt | `bash scripts/ci/tests/blog_content_projects_closure_package.sh BCPC.2` | **fail**, exit 1 | `7a5d97c6b1` |

BCPC.2 failed on 2026-12-30 at `7a5d97c6b1`, because the manifest and the proof harness had changed after
the receipts were recorded, so the digests in the receipts did not match. This row is done when BCPC.2
exits 0 at the PR head. BCPC.2 stops at the first mismatch, which was the BLOG-PROGRAMME manifest.
