---
document_id: "01a27589-ee40-709e-8c57-9d3461993eed"
version: 1
title: "Definition of ready — SPEC V2 — the organisational operating model"
project: "SPEC-V2"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:33:27.245045+00:00"
---

# Definition of ready — SPEC V2 — the organisational operating model

## Independent

The unit is file-disjoint: one file, `docs/SPEC_V2.md`, docs-only. It changes no crate, schema, config, CI workflow or migration, and it implements no V2 slice or V2 decision — those are separate issues. The seed row carries `depends_on: []`.

## Negotiable

The outcome is fixed — the V2 organisational model adopted, with its decisions and open questions recorded. How the document was reviewed (one adversarial audit, four findings fixed, a fresh validator) and the order that produced it were settled at delivery.

## Valuable

The programme had a delivery queue but no V2 model: jobs, the decision ladder, the tool platform and the T-slice sequence were undefined. The document is the contract the slices cite — it names the four units (job, card, approval, run), the invariants P1–P11 with an enforcement each, the action families, and the gate for every T-slice.

## Estimable

Baseline named with blob shas: `SPEC.md` blob `78a3322`, `00-INDEX.md` blob `7bcc0a1`, `SPEC_V2.md` blob `c5567f8` — 1,538 lines, 18 sections — measured 2026-11-11. The issue's P1–P3 scenarios and their `Verify:` commands are the measured target.

## Small

One document, 1,538 lines, in one file: one issue (#24), one branch `issue/24-spec-v2-landing`, one PR. The work the document defines is deliberately out of scope and is carried by the T-slices, each with its own issue, branch and PR.

## Testable

Each part carries a Given/When/Then with a `Verify:` command: the file list (`+1538 -0`), the section count (18), the §15.1 decision grep (D56–D60), the §15.2 question grep (17–20), and the `Closes` line. Markdown integrity is counted (39 tables, 451 rows, zero pipe-count mismatches), and the review is a recorded verdict, not an opinion.

## Dependencies

- blocked-by: none — the seed row has `depends_on: []`.
- related: #18 — both touch the docs body; #18 reconciles the V1 contradictions, this lands V2. #8 — the deployment gate; V2 does not change the V1 delivery queue.
- blocks: nothing at the seed level; the T-slice set in §12 takes the document as its plan of record, and each slice is a separate issue.

## Links

- The issue's dependency table; `docs/SPEC_V2.md` §12; the seed row `SPEC-V2`.

## Notes

Reconstructed from the project record on 2026-11-28 for standard v4.
