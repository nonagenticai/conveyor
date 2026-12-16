---
document: content-production/verification
version: 1
status: draft
owner: quality-manager
reviewer: SRO
review_date: 2027-01-15
category: analysis
---

# CONTENT — Content production — Design verification record

Baseline: `main@5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, measured 2026-12-16. This record holds
the independent verification of the design pack for issue #2914 before its PR opens. The final
PR head is recorded in the PR body and the issue's Definition of done.

## Independent verifier

A fresh read-only verifier that authored none of the pack audited the tree twice (first audit
found five blocking inconsistencies; after correction the verifier re-ran every command and
mutation-tested the checker). Final verdict: **PASS**.

- No blocking or unaddressed findings.
- Traceability reconciled: the Requirements table is authoritative and the artefact traceability
  table matches it for all 15 rows; issue-map R rows and scenario rows agree in both directions
  for all 20 requirements and 37 draft scenario ids.
- Checker mutations refused: placeholder brief, removed adopted issue, deleted R row, placeholder
  absorbed units, shortened body, deleted scenario row, and swapped R↔scenario links all exit 1.
- Frozen vocabulary names match the model elements; the remaining accepted note is that the
  project-level `CONTENT.1`–`CONTENT.13` scenarios appear in both the brief and the plan, as in
  the BLOG-PROGRAMME precedent.
- Private-reference, home-path and credential scans over all new files: no hits.

## Command results at the verified tree

| Check | Result |
|---|---|
| `python3 scripts/ci/check-content-plan.py` (no flag, and each of `--definition`, `--continuity`, `--issue-map`, `--issues`, `--traceability`) | exit 0 |
| `python3 -I scripts/model-artefacts.py --check --project CONTENT` | exit 0 |
| `python3 scripts/ci/bpmn-validate.py --source <4 content processes>` | exit 0, 0 findings in 4 sources |
| `python3 scripts/ci/bpmn-validate.py --baseline docs/architecture/bpmn-validation-baseline.json` | exit 0, baseline held (no new findings) |
| `python3 -I scripts/ci/check-modelling-skills.py --all` | exit 0 |
| `python3 -I scripts/ci/board.py --contract-body <each of 5 draft bodies>` | exit 0 each |

## Correctly pending (not claimed as done)

- Registration of the proposed `CONTENT` project row is deferred to the first build unit (WP1):
  `seed/programme.json` still carries 71 projects with no `CONTENT` entry; the registration
  checklist is recorded in `docs/plans/content-production.md` § Ownership and adoption.
- The architecture register manifest omits `project_id`; live model/artefact/procedure rows,
  contracts, approvals and operator-path gates wait for the project row and a distinct approver.
- The five draft work-package bodies are not yet GitHub issues; they are created after this
  design PR merges, with the baseline re-pinned to the merge sha.
