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

One row per scenario; every command exits 0 and prints `ok: <scenario-id>` at the PR head.

| Scenario | Command | Result | SHA | Verify |
|---|---|---|---|---|
| `@verify=CONTENT.1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.1` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.1` |
| `@verify=CONTENT.2` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.2` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.2` |
| `@verify=CONTENT.3` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.3` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.3` |
| `@verify=CONTENT.4` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.4` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.4` |
| `@verify=CONTENT.5` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.5` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.5` |
| `@verify=CONTENT.6` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.6` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.6` |
| `@verify=CONTENT.7` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.7` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.7` |
| `@verify=CONTENT.8` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.8` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.8` |
| `@verify=CONTENT.9` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.9` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.9` |
| `@verify=CONTENT.10` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.10` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.10` |
| `@verify=CONTENT.11` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.11` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.11` |
| `@verify=CONTENT.12` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.12` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.12` |
| `@verify=CONTENT.13` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.13` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh CONTENT.13` |

## Delivery-level checks

| Check | Command | Result |
|---|---|---|
| Manifest coverage | `bash scripts/ci/tests/blog_content_manifest_coverage.sh BCMC.1` | pass |
| Scenario commands at HEAD | `bash scripts/ci/tests/blog_content_manifest_coverage.sh BCMC.2` | pass |
| Scope coverage fixture | `bash scripts/ci/tests/blog_content_manifest_coverage.sh BCMC.3` | pass |
| Closure package | `bash scripts/ci/tests/blog_content_projects_closure_package.sh BCPC.1` | pass |
| Scenario-run receipt | `bash scripts/ci/tests/blog_content_projects_closure_package.sh BCPC.2` | pass |
