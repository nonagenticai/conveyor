# ARCH governance reopen — live acts and read-backs, 2026-12-29

Live record acts for the five reopened architecture-governance issues (#3153, #3155, #3137,
#3154, #3111), executed from the operator path (`conveyor admin action invoke` through the
deployed pod, live build `5271e6eaa0`) on 2026-12-29, with the read-back of each act.

- `3153/` — Design Board opened (`architecture.board_open` → `01a2c1cb-3132-…`) and made active
  by `architecture.board_decide` under the P0 delegation (`01a2c1cb-4350-…`); one waiver cycle
  on the delivery contract `01a26100-44bd-…` (`reviews_record` → `reviews_waive` → `waivers_renew`
  → `waivers_close`, waiver `01a2c1cb-9f0e-…` closed v3, calendar `01a2c1cb-9f46-…` completed
  v4); PR-ARCH-11..14 `procedures.get` read-backs (published 2026-12-26).
- `3155/` — PR-ARCH-09/10 `procedures.get` read-backs (already published 2026-12-26 — the reopen
  finding was stale); runway backlog acts: feature `RUNWAY-ART16` `01a2c1cc-239d-…`, ART.16
  artefact `01a2c1cc-38c8-…`, NFR `NFR-ART16-UNIQUE-GROUP` `01a2c1cc-4eb6-…`, trace link
  `01a2c1cc-5619-…`.
- `3137/` — stub board `t19f-live-gate-board` retired (`governance.bodies_update`, v3); board
  decisions on the PF-1 catalogue (`01a2c1cc-9aa6-…`) and the GEMBA-WALK catalogue
  (`01a2c1cc-b137-…`); after-snapshot check (`board_problems: []`,
  `principles_catalogs_missing_board_decision: []`).
- `3154/` — duplicate maturity assessment removed under approval `01a2c1cc-f73b-…`
  (`architecture.assessments_remove`); dated maturity plan recorded (`architecture.maturity_plan`,
  4 milestone nodes `01a2c1cd-5fb1-…` … `01a2c1cd-6001-…`).
- `3111/` — **the issue stays open (Refs #3111, not closed): its BA1.2 acceptance requires the RACI rows written live and they are not written.** Done: strategy model `01a2ab48-538a-…` synced to the committed graph and published
  (revision seq 4 `01a2c1d2-ff92-…`, content_hash `d3e0d6e8…`, 365,882 bytes, 173 elements /
  336 relationships / 5 views), board decision `01a2c1d3-5330-…`, validation
  `01a2c1d3-44d5-…` ok; RACI blocker recorded (`raci-blocker.txt`): no live C-01..C-24 capability
  rows, 13 BR roles without a live position, 10 dual-control holder conflicts.
- `SUMMARY.json` — the per-issue facts and residuals; `after-snapshot-check.txt`,
  `final-readback-sql.txt` — the shared read-backs.
- `identities.json`, `identities.txt` — the requester/decider read-back (see below).

## Identities — who requested and who decided

Read back from `approval`, `approval_decision`, `architecture_contract`,
`architecture_compliance_review`, `architecture_waiver`, `architecture_review_calendar`,
`model_validation_run` and `document` on 2026-12-29 (`identities.txt`; machine-readable in
`identities.json`). Principals: `01a1cf1e-…` FR Test (human), `01a1e8a7-…` conveyor-approver
(human), `01a1efd4-…` georgiedekker (human, author/publisher of the delegation documents).

- **Every `architecture_board` decision of this reopen was requested and decided by the SAME
  identity by rule under delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` — not an independent
  approval.** Design Board convene (`01a2c1cb-4350-…`): requested_by and approver_id both
  `01a1e8a7-…`; PF-1 (`01a2c1cc-9aa6-…`), GEMBA-WALK (`01a2c1cc-b137-…`) and the model decision
  (`01a2c1d3-5330-…`): requested_by and approver_id both `01a1cf1e-…`. The independence rests
  only on the delegation document `01a2757d-…` (authored/published by `01a1efd4-…`), whose
  `documents.publish` gate `01a2757d-f10c-…` was requested by `01a1cf1e-…` and approved (human)
  by `01a1e8a7-…` — different identities.
- **Waiver cycle** — contract `01a26100-…` requested by `01a1cf1e-…`, approved by `01a1e8a7-…`
  (live 2026-12-10, different identities). Review `01a2c1cb-8cbe-…`: `reviewed_by` `01a1e8a7-…`
  (reviewer distinct from the contract requester), recorded by the same identity `01a1e8a7-…`
  (same identity requested and recorded — not independent). Waiver `01a2c1cb-9f0e-…`:
  `owner_user_id` `01a1cf1e-…`, renewed and closed by `01a1cf1e-…` (`closed_by`); calendar
  `01a2c1cb-9f46-…` carries owner `01a1cf1e-…` and reviewer `01a1e8a7-…` (owner distinct from
  reviewer, but the owner requested, renewed and closed it — not dual control).
- **3154 assessment removal** (`01a2c1cc-f73b-…`): requested by `01a1cf1e-…`, decided by
  `01a1e8a7-…` — different identities.
- **Model validation** `01a2c1d3-44d5-…`: requested by actor `01a1cf1e-…` (`models.validate`),
  executed by the ruleset engine `conveyor-archimate-3.2-v1` v2 (`model_validation_run` has no
  actor column) — no separate human validator; not an independent human approval.

The live snapshot JS files (~37 MB each) are not committed.
