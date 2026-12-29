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
- `3111/` — strategy model `01a2ab48-538a-…` synced to the committed graph and published
  (revision seq 4 `01a2c1d2-ff92-…`, content_hash `d3e0d6e8…`, 365,882 bytes, 173 elements /
  336 relationships / 5 views), board decision `01a2c1d3-5330-…`, validation
  `01a2c1d3-44d5-…` ok; RACI blocker recorded (`raci-blocker.txt`): no live C-01..C-24 capability
  rows, 13 BR roles without a live position, 10 dual-control holder conflicts.
- `SUMMARY.json` — the per-issue facts and residuals; `after-snapshot-check.txt`,
  `final-readback-sql.txt` — the shared read-backs.

The live snapshot JS files (~37 MB each) are not committed.
