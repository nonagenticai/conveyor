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

One row per scenario; every command exits 0 and prints `ok: <scenario-id>` at the PR head.

| Scenario | Command | Result | SHA | Verify |
|---|---|---|---|---|
| `@verify=BLOG-PROGRAMME.1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.1` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.1` |
| `@verify=BLOG-PROGRAMME.2` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.2` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.2` |
| `@verify=BLOG-PROGRAMME.3` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.3` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh BLOG-PROGRAMME.3` |
| `@verify=svc-32.1` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.1` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.1` |
| `@verify=svc-32.2` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.2` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.2` |
| `@verify=svc-32.3` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.3` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.3` |
| `@verify=svc-32.4` | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.4` | pass | PR head | `bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh svc-32.4` |

## Delivery-level checks

| Check | Command | Result |
|---|---|---|
| Manifest coverage | `bash scripts/ci/tests/blog_content_manifest_coverage.sh BCMC.1` | pass |
| Scenario commands at HEAD | `bash scripts/ci/tests/blog_content_manifest_coverage.sh BCMC.2` | pass |
| Scope coverage fixture | `bash scripts/ci/tests/blog_content_manifest_coverage.sh BCMC.3` | pass |
| Closure package | `bash scripts/ci/tests/blog_content_projects_closure_package.sh BCPC.1` | pass |
| Scenario-run receipt | `bash scripts/ci/tests/blog_content_projects_closure_package.sh BCPC.2` | pass |
