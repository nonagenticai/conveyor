# Rework owner decisions — the nine owner-decided packages (#2487)

**Unit:** conveyor#2487 · measured 2026-12-15 against the deployed record (`fa3f6da2fb`).

## Owner decisions

The programme owner decided on 2026-12-15 (three answers to the session's questions):

1. Tranche 14 end-of-tranche review: **continue** — closes tranche 14 and authorises tranche 15.
2. CODING-DRILL and WEBSITE-PROSPECTS: **placed in tranche 14** (`meta.tranche = 14`).
3. Decision records: **one approved ADR per project** for BLOG-PROGRAMME, CODING-DRILL, M0, M2,
   T20 and WEBSITE-PROSPECTS (ADR 0034–0039).

## Writes

| Act | Action | Row / id | Result |
|---|---|---|---|
| ADR register seed | `decisions.create` + `decisions.transition` (seed-adr-register.py `--apply`) | `adr-0034`..`adr-0039` | created 6, transitions 12 (approved); second apply created=0 updated=0 unchanged=101 transitions=0 |
| Project binding | `decisions.update` (If-Match) | the six rows → `project_id` of their project | versions 4, `project_id` set on each |
| Placement | `projects.programme_meta` (`meta.tranche=14`, `_version`) | CODING-DRILL `01a266e5-…`, WEBSITE-PROSPECTS `01a260ea-…` | versions 4, `meta.tranche = 14` |
| Review document | `documents.compose` → `approvals.request` (documents.publish) → `approvals.decide` (`conveyor-approver`) → `documents.publish` | `01a27955-12d1-739e-a0cb-12ec4b80819b` | published 2026-12-15T10:52:58Z; approval `01a27955-4b28-72e2-8fe6-514acbdb7a8a` |
| Tranche 14 review | `approvals.request` (`tranches.review`, target `tranche/01a249bc-72b2-7dbc-9d64-14e3fb7f962e/review`) → `approvals.decide` (`conveyor-approver`) → `tranches.review` | review `01a27956-49c7-70ef-96a9-f24b3e79e6a3` (decision `continue`) | tranche 14 `closed`; tranche 15 `authorised` linked to the review; approval `01a27955-d4c0-762c-9dc7-7b54c934df71`; delegation ref `01a2757d-b30b-7256-990c-b6bed029befa` |
| PI plan | `documents.compose` → publish gate → `documents.publish` | `01a27957-5356-7671-a755-269a53f65193` | published 2026-12-15T10:55:18Z |
| PI objectives | `documents.compose` → publish gate → `documents.publish` | `01a27957-5a37-766a-9872-ba947130ed92` | published 2026-12-15T10:55:20Z |
| Retro cadence | `cadences.create` (kind `retro`, period `tranche-14`) | `01a27957-cb44-76c6-a2a9-7e82169f856b` | created |
| Retro lesson | `programme_lessons.propose` | `01a27957-e68d-71d2-81c5-6527a8c45edc` | proposed, finding key `tranche-14-close` |

## Measurement

- Before: a fresh live snapshot (2026-12-15, after the D80–D86 register seed) wrote **9** open
  rework packages: three `project_in_unauthorised_tranche` and six `project_decision_record`.
- After (`audit-programme-conformance.py --rework-out` on the 2026-12-15T10:55:20 snapshot):
  `wrote 0 rework packages (0 open, 0 suppressed, 0 duplicates folded)` — `resolved: 233`.
- The fresh snapshot carries 111 `kind='adr'` rows (105 + six new ADRs) and 2,251 published
  outputs; the fresh live-DB bundle was staged at `refs/heads/design-pack-data` =
  `41b2e21c4778e14baa41597ca79168c87f937329`.

## Residual

None. One condition stands: M0's definition set is published and adopted at the tranche-14
review, and no M1–M7 unit is claimed before it.
