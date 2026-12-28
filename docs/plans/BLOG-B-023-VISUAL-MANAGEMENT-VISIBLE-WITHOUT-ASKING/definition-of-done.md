---
document: BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING/definition-of-done
version: 1
status: draft
project: BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING
category: definition-of-done
artifact_kind: definition-of-done
phase: g
plateau: hld
---

# Blog article: visual-management-visible-without-asking — Definition of done

## Scenario

| Scenario | Evidence required | Verify |
|---|---|---|
| `BLOG-B-023.1` | exit 0 and `ok: BLOG-B-023.1`, recorded in the run receipt | `bash scripts/ci/tests/blog_b023_acceptance_proof.sh BLOG-B-023.1` |

## Supporting checks

| Check | Verify | State when this document was written |
|---|---|---|
| Manifest matches the plan | `bash scripts/ci/tests/blog_b023_manifest_coverage.sh` | runs without a receipt |
| 9 outputs present and honest | `bash scripts/ci/tests/blog_b023_closure_package.sh B023CLO.1` | runs without a receipt |
| Run receipt matches the committed files | `bash scripts/ci/tests/blog_b023_closure_package.sh B023CLO.2` | needs `docs/evidence/rework/BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING/scenario-runs.json` |

The run receipt, the project receipt and the claims row are generated once at the final head,
because they record the commit and file digests. Until then `B023CLO.2` must fail. The generated
receipt is the record of the scenario result; this document does not state one.

## Project completion

These conditions are separate from the document delivery, and all are open:

- [ ] the article passes `blog.review`;
- [ ] the website pull request is merged and the public page returns 200;
- [ ] the scope baseline, architecture contract and compliance review are recorded and approved;
- [ ] the work packages and the deliverable are accepted on the live record.
