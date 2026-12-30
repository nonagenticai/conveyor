---
document: CONTENT/definition-of-done
version: 1
status: draft
project: CONTENT
category: definition-of-done
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
artifact_kind: definition-of-done
phase: a
plateau: psa
---

# CONTENT — Content production — Definition of done

One row per scenario. Done means that every command exits 0 and prints `ok: <scenario-id>` at the PR
head. The results below were measured on 2026-12-30 at `7a5d97c6b1`; a later head needs a new
measurement.

| Scenario | Command | Result | SHA | Verify |
|---|---|---|---|---|
| `@verify=CONTENT.1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.1` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.1` |
| `@verify=CONTENT.2` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.2` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.2` |
| `@verify=CONTENT.3` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.3` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.3` |
| `@verify=CONTENT.4` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.4` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.4` |
| `@verify=CONTENT.5` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.5` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.5` |
| `@verify=CONTENT.6` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.6` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.6` |
| `@verify=CONTENT.7` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.7` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.7` |
| `@verify=CONTENT.8` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.8` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.8` |
| `@verify=CONTENT.9` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.9` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.9` |
| `@verify=CONTENT.10` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.10` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.10` |
| `@verify=CONTENT.11` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.11` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.11` |
| `@verify=CONTENT.12` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.12` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.12` |
| `@verify=CONTENT.13` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.13` | pass | `7a5d97c6b1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.13` |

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
exits 0 at the PR head. BCPC.2 stops at the first mismatch, which was the BLOG-PROGRAMME manifest; the
CONTENT receipt was outdated for the same two files.
