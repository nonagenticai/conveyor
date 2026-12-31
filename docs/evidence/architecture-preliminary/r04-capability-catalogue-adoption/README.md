---
document: evidence/architecture-preliminary/r04-capability-catalogue-adoption/README
version: 1
status: satisfied-by-committed-source
held: not held — measured evidence only; no live row or approval is fabricated
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3298
rationale: "measured evidence for conveyor#3298 (R-04) — the full capability catalogue (24 defined / 24 active in the post-#4163 capability model: C-11 opened with M3 on 2026-12-27, C-23 Research, C-24 HR staffing; the signed 2026-12-19 decision record and TRACEABILITY keep R-04/R-11: 22 defined, 21 active, C-11 DEFERRED until M3), the 7 L1 default domains and the one-definition/two-usages rule adopted 2026-12-19, compared against committed sources at HEAD; live tenant rows and any live adoption row are live-pending."
---

# R-04 full capability catalogue adoption — measured evidence (conveyor#3298)

**Status: satisfied by committed sources at HEAD (measured 2026-12-28).** Every acceptance
bullet of conveyor#3298 is measured against the committed decision record, catalogue definition,
traceability matrix, capability model, A2 trace matrix, code, test and migration at HEAD.
**No live database was queried; no live capability row, `architecture_artifact` adoption row,
owner/approver row or approval is written or claimed; no code was changed.** Machine-readable
evidence: [`evidence.json`](evidence.json).

## Acceptance measurement

| # | Acceptance bullet | Status | Evidence |
|---|---|---|---|
| A1 | The full catalogue is recorded: the 2026-12-19 decision record and TRACEABILITY keep R-04/R-11 (22 defined C-01…C-22, 21 active ids `C-01…C-10`, `C-12…C-22`, C-11 DEFERRED until M3), and the post-#4163 capability model, A2 trace matrix and code catalogue carry 24 defined / 24 active C-01…C-24 (C-11 opened with M3 on 2026-12-27, C-23 Research, C-24 HR staffing). | `satisfied-by-committed-source` | `02-capability-catalogue-decision.md` §3 line 40 and §3a line 58; `TRACEABILITY.md` (b) lines 29, 43; `capability-model.md` lines 16-18, 72-74, 90, 102-103; `a2-trace-matrix.json` (24 capabilities, all active); `owner-decisions-2026-12-27.md` lines 58, 59, 64; `DECISION-REGISTER.md` R-04 line 18, R-11 line 25; `capability_catalogue.rs` lines 99, 402, 462; `tools.rs` lines 32-33 |
| A2 | The 7 L1 default domains and the one-definition/two-usages rule are adopted with adoption date 2026-12-19 (R-04). | `satisfied-by-committed-source` | `DECISION-REGISTER.md` line 9, R-04 line 18, §1a line 44, sign-off line 108 (`| R-04 | Owner | 2026-12-19 | 2026-12-19 |`); `02-capability-catalogue-decision.md` §3 line 40 and §3d line 115; `migrations/0288_capability_domain_vocabulary.sql` lines 36-42; `capability_domain.rs` line 22 (`DOMAIN_CODES` 7); `capability_catalogue.rs` lines 314-315 (`catalogue_id='business'`, `catalogue_version='2026-12-19'`); `capability-model.md` line 105 |
| A3 | C-11 opened with M3 on 2026-12-27 (DEC-M3-DEFERRAL) and is active in the capability model, the A2 trace matrix and the committed code catalogue (24 active ids C-01…C-24). | `satisfied-by-committed-source` | `capability-model.md` lines 73, 90 (C-11 Sales, no DEFERRED); `a2-trace-matrix.json` C-11 state=active; no `seed/capability-catalogue.json`; `seed/capability.json` carries 20 agent-capability codes, none a C-ID (`capability_catalogue.rs` test lines 562-571); no non-comment `C-##` token in any `migrations/*.sql` (0288 seeds seven domains only); `capability_catalogue.rs` creates exactly 24 and asserts `capabilities.get C-11` is 200 with code C-11 (lines 402, 462); `tools.rs` `ACTIVE_CAPABILITY_KEYS` carries 24 keys including `c-11` (line 33); `documents.rs` line 686 (24 expected, C-01..C-24); planning read `capability_portfolio.rs` lines 429-430 selects `status='active' AND meta->>'catalogue_id'='business'` only |
| A4 | The catalogue definition agrees with `02-capability-catalogue-decision.md` §3a/§3d, `TRACEABILITY.md` (b), the capability-model §2 projection and the A2 trace matrix. | `satisfied-by-committed-source` | Programmatic comparison (harness R04.1): the 22 decision ids/labels/domains agree across decision §3a, `TRACEABILITY.md` (b) and `capability-model.md` §2; all 24 post-#4163 model ids/labels/domains agree with `a2-trace-matrix.json` (C-11 Sales/market_content active, C-23 Research/measurement_data, C-24 HR staffing/organisation_governance); all 24 active `CATALOGUE` entries in `capability_catalogue.rs` match the capability-model §2 labels and L1→L2 domain map, and their stages, direct goals and AP ids match `TRACEABILITY.md` (b) (C-01…C-22; ranges `ST-05–ST-08`, `ST-09–ST-13` and the `OUT-…→GO-…` notation resolved; C-11 VS-03 ST-13–ST-14, GO-08, AP-03) with C-23/C-24 goals matching the A2 trace matrix objectives (GO-03, GO-09 and GO-09). 0 mismatches |

## Catalogue agreement (measured)

- **24 defined** (`C-01…C-24`), **24 active** (`C-01…C-24`) once C-U1 (#3147) lands, **0 deferred**
  — `C-11` Sales opened with M3 on 2026-12-27 (DEC-M3-DEFERRAL), `C-23` Research (OD-34) and
  `C-24` HR staffing (OD-36) added 2026-12-27 (`capability-model.md` §2 lines 72-103;
  `a2-trace-matrix.json`; `owner-decisions-2026-12-27.md` §2).
- **The 2026-12-19 decision record and TRACEABILITY (b)** keep the R-04/R-11 record of that date:
  22 defined (`C-01…C-22`), 21 active (`C-01…C-10`, `C-12…C-22`), 1 deferred (`C-11` until M3)
  — superseded structurally by DEC-M3-DEFERRAL on 2026-12-27.
- **The committed code catalogue** (`capability_catalogue.rs` `CATALOGUE`, `tools.rs`
  `ACTIVE_CAPABILITY_KEYS`, `documents.rs`) carries the 24 active entries C-01…C-24 (C-11
  included) since the 2026-12-27 owner decisions (#4163); the programme model mirror carries the
  same 24 active capability elements (c-01..c-24).
- **7 L1 default domains** (tenant-editable platform defaults):
  `strategy_architecture`, `programme_benefits`, `organisation_governance`,
  `delivery_operations`, `market_content`, `measurement_data`, `platform_tools`
  (`02-capability-catalogue-decision.md` §3 line 40; `migrations/0288…sql` lines 36-42;
  `capability_domain.rs` lines 22-30; `capability-model.md` line 105).
- **One definition (`capability`), two usages** — business catalogue marked
  `meta.catalogue_id='business'` and run capability; no second table
  (`02-capability-catalogue-decision.md` §3d line 115).
- **Adoption date 2026-12-19** — R-04, R-11 signed by the owner on 2026-12-19
  (`DECISION-REGISTER.md` §1 line 9, §3 line 108).

## Local gap vs live-pending

- **Local gap: none.** No measured contradiction with the decision was found; code was not
  modified.
- **Live-pending (not claimed here):**
  - Live tenant `capability` rows were not queried. The R-14 owner deviation (2026-12-19)
    dropped the per-tenant seed import ("No seed import — the database is the truth",
    `DECISION-REGISTER.md` §1a line 54); catalogue rows are created per tenant through
    `capabilities.create` + `capabilities.publish`.
  - **No live `architecture_artifact` adoption row exists in committed source and none is
    claimed by R-04.** `DECISION-REGISTER.md` §3 (line 101) records the owner sign-off and
    states no Board approval row is claimed here; any live adoption row is a separate live act
    and is not fabricated by this pack.
  - Live application of migration 0288 was not measured locally.

## Observations (recorded, not edited)

- The signed 2026-12-19 decision record (`02-capability-catalogue-decision.md`,
  `DECISION-REGISTER.md` R-04/R-11) and `TRACEABILITY.md` (b) keep the 22/21/C-11-DEFERRED wording
  as the record of that date; the 2026-12-27 owner decisions supersede it structurally
  (DEC-M3-DEFERRAL opens M3 and makes C-11 active, OD-34 adds C-23 Research, OD-36 adds C-24 HR
  staffing).
- `crates/store/src/capability_domain.rs:21` names the schema-seeding migration as `0237`; at
  HEAD the seven-domain migration is `migrations/0288_capability_domain_vocabulary.sql`
  (renumbered from 0232 at the 2026-12-21 merge). Non-blocking comment staleness.
- `capability-model.md` §2 states the 24-active catalogue lands with C-U1 (#3147); the committed
  capability catalogue (`capability_catalogue.rs` CATALOGUE, `ACTIVE_CAPABILITY_KEYS`) now carries
  the 24 active entries C-01…C-24, so the model and the code agree.
- Pre-sign-off wording in the decision source: `02-capability-catalogue-decision.md` §6 line 227
  still sketches the DU3 seed import from `seed/capability-catalogue.json` via migration `0227`.
  That is the recommendation, superseded by the owner outcome R-14 (`DECISION-REGISTER.md` §1a
  line 54: no seed import — the database is the truth) and by the committed DB-truth test
  (`capability_catalogue.rs` lines 533-589). No seed file exists at HEAD; the acceptance bullets
  and catalogue definition agree with the owner decision.

## Acceptance criteria

```gherkin
Feature: Adopt the full capability catalogue (R-04, conveyor#3298)

  @verify=R04.1
  Scenario: The post-#4163 capability model carries 24 defined / 24 active capabilities and the 2026-12-19 decision record keeps R-04/R-11
    Given the committed decision register, capability catalogue decision, TRACEABILITY and capability-model sources
    And the A2 trace matrix, the committed capability catalogue test, active-key list, domain constant and migration 0288
    When the catalogue definition is compared with 02-capability-catalogue-decision.md 3a/3d, TRACEABILITY.md (b) and a2-trace-matrix.json
    Then capability-model.md and the code catalogue carry 24 defined / 24 active capabilities C-01…C-24 (C-11 opened with M3 on 2026-12-27, C-23 Research, C-24 HR staffing)
    And the 2026-12-19 decision record and TRACEABILITY keep 22 defined, 21 active, C-11 DEFERRED until M3 per R-11
    And the 7 L1 default domains and the one-definition/two-usages rule are present with adoption date 2026-12-19
    And the 24 active code entries match the capability-model labels/domains and TRACEABILITY stages, goals and principles

  @verify=R04.2
  Scenario: The evidence pack is present and tampered catalogues fail the checker
    Given the r04-capability-catalogue-adoption evidence pack (README.md and evidence.json)
    When the R04.2 checker reads the pack and runs its fail-closed negative fixtures
    Then every acceptance bullet is recorded with its status and committed-source citations
    And a tampered copy where C-11 is DEFERRED in the model, C-23 is missing, C-11 is active in the decision/TRACEABILITY, C-11 is missing from the code catalogue or the active keys, the adoption date is changed, or the evidence citations are removed fails the checker
```

## Verify

- `bash scripts/ci/tests/r04_catalogue_adoption.sh R04.1` — exit 0 (capability model, A2 trace
  matrix and code catalogue: 24 defined / 24 active, C-11 active, C-23/C-24; the 2026-12-19
  decision record and TRACEABILITY: 22 defined / 21 active / C-11 DEFERRED; 7 L1 domains;
  adoption date 2026-12-19; agreement).
- `bash scripts/ci/tests/r04_catalogue_adoption.sh R04.2` — exit 0 (evidence pack present and
  valid; fail-closed negative fixtures, including a tampered model where C-11 is DEFERRED).

## Files

| File | Content |
|---|---|
| `README.md` | This measured evidence pack. |
| `evidence.json` | Machine-readable acceptance bullets, status, citations, counts and live-pending items. |
| `scripts/ci/tests/r04_catalogue_adoption.sh` | Offline harness scenarios `R04.1` and `R04.2`. |
