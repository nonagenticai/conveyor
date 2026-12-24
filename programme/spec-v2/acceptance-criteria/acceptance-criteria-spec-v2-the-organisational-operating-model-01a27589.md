---
document_id: "01a27589-e8ed-756c-8cb8-76e6ec724d5b"
version: 1
title: "Acceptance criteria — SPEC V2 — the organisational operating model"
project: "SPEC-V2"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:33:26.038858+00:00"
---

# Acceptance criteria — SPEC V2 — the organisational operating model

## Scenarios

- The V2 model lands as exactly one file, `docs/SPEC_V2.md`, with no code, schema, config, CI or migration change.
- The document carries 18 top-level sections: §1–§15 and Appendices A–C.
- §15.1 carries D56–D60 with their rulings; §15.2 carries open questions 17–20 with an owner each.
- Markdown integrity holds: 39 tables, 451 rows, zero pipe-count mismatches.
- The review record holds: a deep adversarial audit returned NO with four findings, all fixed; a fresh validator returned PASS.
- §12 defines the T-slice set — T0–T19 plus the T19F follow-on — with a gate per slice and typed dependencies; T0–T3 plus T13 are the first three months, and T12 is the one-organisation-loop acceptance.
- The thesis names exactly four units — job, card, approval, run — and states invariants P1–P11 with an enforcement per principle.
- Every action family in §10.4 is an `ActionSpec`: one declaration → HTTP + MCP + OpenAPI + generated client.
- The design pack remains the public programme site and reviewed reference; the real UI is the app, and no production screen renders a fixture (D64).
- #24 is closed by one PR whose body carries a `Closes` line naming it, and the branch `issue/24-spec-v2-landing` is deleted.

## Verify commands

- `git show origin/main:docs/SPEC_V2.md | grep -c '^## '` → 18.
- `git show origin/main:docs/SPEC_V2.md | grep -cE 'D5[6-9]|D60'` ≥ 5.
- `git show origin/main:docs/SPEC_V2.md | sed -n '/^## 15\./,/^## Appendix A/p' | grep -cE '\b(17|18|19|20)\b'` ≥ 4.
- The reviewed blob `c5567f8` measured 1,538 lines (issue #24, measured 2026-11-11).
- The landing PR's file list recorded on #24: one file, `+1538 -0`.
- The landing PR's CI run, and the review verdict recorded on v1 PR #36 (archived).

## Results

met at landing; #24 is CLOSED. The reviewed blob `c5567f8` landed on main through the fresh docs PR from `issue/24-spec-v2-landing` (HEAD `c3b363b4`, the 2026-11-26 session recorded on the issue). The PR changed one file, `+1538 -0`; the deep audit's four findings were fixed before the fresh validator returned PASS. The seed row reads `status: closed`, `measured_status: built`, tranche 0, `plan_status: active` — the document remains the live plan after the project closes. The document has since been revised by later units: it is 2,041 lines in the current tree, still 18 top-level sections, and carries D67 and D68. Those revisions are outside #24's acceptance.

## Status

met — the document landed docs-only, the decisions and open questions are recorded, and #24 is closed. A later edit to §15 belongs to the unit that makes it and must re-pin `SPEC_V2_SHA256` or checks-shard reds.

## Links

- Plan §12 and §15; #24; the seed row `SPEC-V2`.
