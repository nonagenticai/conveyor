---
document_id: "01a27589-e8fc-705d-aef4-ece9be73f090"
version: 1
title: "User stories — SPEC V2 — the organisational operating model"
project: "SPEC-V2"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:33:26.526433+00:00"
---

# User stories — SPEC V2 — the organisational operating model

## Personas

- **The sponsoring group / owner** — adopts the V2 model and its decision register; the arbiter for the D-decisions (D56–D60 at landing).
- **The programme manager / PMO lead** — sequences the T-slices, runs the tranches, and owns the plan spine (T1).
- **The solution architect / programme architect** — uses the ownership matrix (§10.1), the seams (§10.2) and the ADM capability (T9) to keep one record per fact.
- **The delivery project lead** — takes one T-slice from §12 as its contract, proves it locally with compose, real Postgres and integration tests before CI, and reports against its gate.
- **The tenant operator** — drives every V2 destination in `apps/web`, reading live rows and writing only through the action registry (§10.4).
- **The public reader** — reads the design pack at `/design/`, the programme's public site and reviewed reference.
- **The meta-job roles — PM, kanban coach, kata, operations** — run on the same catalogue, card, run and approval primitives (P6).

## Stories

- As the sponsoring group, I want the V2 organisational model as one reviewed document, so that jobs, cards, approvals and runs are defined before any slice builds them.
- As the programme manager, I want the T-slice set with a gate per slice and typed dependencies, so that T0–T3 plus T13 are sequenced for the first three months and T12 is the loop's acceptance.
- As the architect, I want the four units and the ownership matrix, so that no concept is stored twice and a contract test can enforce each seam.
- As a delivery lead, I want each slice's gate written as observable behaviour — a refused self-approval, a stale binding's `409 job_binding_stale`, a benefit profile refused without baseline, target, method and owner — so that "done" is measurable, not opinion.
- As the tenant operator, I want every write to be an `ActionSpec` (one declaration → HTTP + MCP + OpenAPI + generated client), so that the app and the agent front end share one registry.
- As the sponsoring group, I want a meeting defined as a decision forum over the four units — never a fifth record — so that decisions stay in one store.
- As the public reader, I want the hard invariants P1–P11 published with an enforcement per principle, so that the programme's claims are inspectable.
- As the sponsoring group, I want decisions D56–D60 and open questions Q17–Q20 recorded with owners, so that the review's outcome is durable.

## Scenarios

- Given the document was authored at blob `c5567f8` on `lane/spec-v2`, when the PR's file list is read, then it changes exactly one file, `docs/SPEC_V2.md`, adding 1,538 lines and deleting none.
- Given merged main, when the section list is counted, then the document has 18 top-level sections — §1–§15 plus Appendices A–C.
- Given §15.1, when read, then D56–D60 are present with their rulings; given §15.2, when read, then open questions 17–20 are present and owned.
- Given §12, when a slice is read, then it names its gate and its place in the dependency chain (T0 → T1 → T2 → T3; T13 after T2; T12 after all).
- Given a slice that is called done, when the record is read, then it was proved locally before CI, and CI ran when the slice integrated and when the repo merged.
- Given the design pack at `/design/`, when a page is read, then it is evidence of intent only: the implementation is the app's route, and no production screen renders a fixture (D64).

## Verify

- `git show origin/main:docs/SPEC_V2.md | grep -c '^## '` → 18 top-level sections.
- `git show origin/main:docs/SPEC_V2.md | grep -cE 'D5[6-9]|D60'` ≥ 5.
- `git show origin/main:docs/SPEC_V2.md | sed -n '/^## 15\./,/^## Appendix A/p' | grep -cE '\b(17|18|19|20)\b'` ≥ 4.
- The reviewed blob `c5567f8` measured 1,538 lines and 18 sections (issue #24, measured 2026-11-11).
- The landing PR's file list recorded on #24: one file, `+1538 -0`, docs-only.
- The review record on v1 PR #36 (archived): a deep adversarial audit returned NO with four findings, all fixed; a fresh validator returned PASS; 39 tables, 451 rows, zero pipe-count mismatches.

## Links

- Plan: `docs/SPEC_V2.md` — §2 (thesis), §3 (invariants P1–P11), §10.1–§10.5 (ownership, seams, actions, UI), §12 (slices), §15 (decisions and open questions).
- Issue: #24; branch `issue/24-spec-v2-landing` (HEAD `c3b363b4`); the seed row `SPEC-V2`, tranche 0.
- Design pack: `docs/design/` — the public programme site at `/design/` and the reviewed reference.

## Notes

Reconstructed from the project record on 2026-11-28 for standard v4. The reviewed landing was docs-only; later units revise the live plan (D67, D68), and those revisions are their record, not #24's acceptance.
