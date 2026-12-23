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
rationale: measured evidence for conveyor#3298 (R-04) — the full capability catalogue C-01…C-22 (22 defined, 21 active, C-11 DEFERRED until M3 per R-11), the 7 L1 default domains and the one-definition/two-usages rule adopted 2026-12-19, compared against committed sources at HEAD; live tenant rows and any live adoption row are live-pending.
---

# R-04 full capability catalogue adoption — measured evidence (conveyor#3298)

**Status: satisfied by committed sources at HEAD (measured 2026-12-22).** Every acceptance
bullet of conveyor#3298 is measured against the committed decision record, catalogue definition,
traceability matrix, capability model, code, test and migration at HEAD. **No live database was
queried; no live capability row, `architecture_artifact` adoption row, owner/approver row or
approval is written or claimed; no code was changed.** Machine-readable evidence:
[`evidence.json`](evidence.json).

## Acceptance measurement

| # | Acceptance bullet | Status | Evidence |
|---|---|---|---|
| A1 | The full catalogue C-01…C-22 is recorded with the 21 active ids (`C-01…C-10`, `C-12…C-22`) and `C-11` explicitly DEFERRED until M3 per R-11. | `satisfied-by-committed-source` | `02-capability-catalogue-decision.md` §3 line 40 and §3a line 58; `TRACEABILITY.md` (b) lines 29, 43; `capability-model.md` lines 16, 72, 80-101; `DECISION-REGISTER.md` R-04 line 18, R-11 line 25; `capability_catalogue.rs` lines 99, 375-378; `tools.rs` lines 32-35 |
| A2 | The 7 L1 default domains and the one-definition/two-usages rule are adopted with adoption date 2026-12-19 (R-04). | `satisfied-by-committed-source` | `DECISION-REGISTER.md` line 9, R-04 line 18, §1a line 44, sign-off line 108 (`| R-04 | Owner | 2026-12-19 | 2026-12-19 |`); `02-capability-catalogue-decision.md` §3 line 40 and §3d line 115; `migrations/0268_capability_domain_vocabulary.sql` lines 36-42; `capability_domain.rs` line 22 (`DOMAIN_CODES` 7); `capability_catalogue.rs` lines 314-315 (`catalogue_id='business'`, `catalogue_version='2026-12-19'`) |
| A3 | No `C-11` active row or planning read exists until M3 opens. | `satisfied-by-committed-source` | No `seed/capability-catalogue.json`; `seed/capability.json` carries 20 agent-capability codes, none a C-ID (`capability_catalogue.rs` test lines 533-558); no non-comment `C-##` token in any `migrations/*.sql` (0240 seeds seven domains only); `capability_catalogue.rs` creates exactly 21 and asserts `capabilities.get C-11` is 404 (lines 375-378, 428-439); `tools.rs` `ACTIVE_CAPABILITY_KEYS` excludes `c-11` (line 33); `documents.rs` line 686 (21 expected, C-11 excluded); planning read `capability_portfolio.rs` lines 429-430 selects `status='active' AND meta->>'catalogue_id'='business'` only |
| A4 | The catalogue definition agrees with `02-capability-catalogue-decision.md` §3a/§3d and `TRACEABILITY.md` (b). | `satisfied-by-committed-source` | Programmatic comparison (harness R04.1): 22 ids/labels/domains agree across decision §3a, `TRACEABILITY.md` (b) and `capability-model.md` §2; all 21 active `CATALOGUE` entries in `capability_catalogue.rs` match the decision labels and §3d L1→L2 domain map, and their stages, direct goals and AP ids match `TRACEABILITY.md` (b) (ranges `ST-05–ST-08`, `ST-09–ST-13` and the `OUT-…→GO-…` notation resolved). 0 mismatches |

## Catalogue agreement (measured)

- **22 defined** (`C-01…C-22`), **21 active** (`C-01…C-10`, `C-12…C-22`), **1 deferred**
  (`C-11` Sales, DEFERRED until M3 opens per R-11).
- **7 L1 default domains** (tenant-editable platform defaults):
  `strategy_architecture`, `programme_benefits`, `organisation_governance`,
  `delivery_operations`, `market_content`, `measurement_data`, `platform_tools`
  (`02-capability-catalogue-decision.md` §3 line 40; `migrations/0268…sql` lines 36-42;
  `capability_domain.rs` lines 22-30).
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
  - Live application of migration 0268 was not measured locally.

## Observations (recorded, not edited)

- `crates/store/src/capability_domain.rs:21` names the schema-seeding migration as `0237`; at
  HEAD the seven-domain migration is `migrations/0268_capability_domain_vocabulary.sql`
  (renumbered from 0232 at the 2026-12-21 merge). Non-blocking comment staleness.
- `docs/plans/architecture/capability-model.md:72` keeps the pre-C-U1 wording "once C-U1 (#3147)
  lands"; the committed C-U1 catalogue code and tests already carry the 21 active entries. The
  labels, domains and deferred status agree exactly.
- `migrations/0232_tenant_service_endpoint_v2.sql` and
  `migrations/0237_inference_call_prompt_ref_shape.sql` at HEAD are unrelated to the capability
  catalogue; the domain migration was renumbered from 0232 to 0268, and the retired
  `business_capability` drop is `0273_drop_business_capability.sql`.
- Pre-sign-off wording in the decision source: `02-capability-catalogue-decision.md` §6 line 227
  still sketches the DU3 seed import from `seed/capability-catalogue.json` via migration `0227`.
  That is the recommendation, superseded by the owner outcome R-14 (`DECISION-REGISTER.md` §1a
  line 54: no seed import — the database is the truth) and by the committed DB-truth test
  (`capability_catalogue.rs` lines 533-589). No seed file exists at HEAD; the acceptance bullets
  and catalogue definition agree with the owner decision.

## Acceptance criteria

```gherkin
Feature: Adopt the full capability catalogue C-01…C-22 (R-04, conveyor#3298)

  @verify=R04.1
  Scenario: The committed catalogue carries 22 defined, 21 active, C-11 DEFERRED until M3, the 7 L1 default domains and the 2026-12-19 adoption date
    Given the committed decision register, capability catalogue decision, TRACEABILITY and capability-model sources
    And the committed capability catalogue test, active-key list, domain constant and migration 0268
    When the catalogue definition is compared with 02-capability-catalogue-decision.md 3a/3d and TRACEABILITY.md (b)
    Then 22 capabilities C-01…C-22 are defined, the 21 active ids C-01…C-10 and C-12…C-22 are carried, and C-11 is DEFERRED until M3 per R-11
    And the 7 L1 default domains and the one-definition/two-usages rule are present with adoption date 2026-12-19
    And no C-11 active row, seed, migration insert or planning read exists

  @verify=R04.2
  Scenario: The evidence pack is present and a tampered catalogue where C-11 is active fails the checker
    Given the r04-capability-catalogue-adoption evidence pack (README.md and evidence.json)
    When the R04.2 checker reads the pack and runs its fail-closed negative fixtures
    Then every acceptance bullet is recorded with its status and committed-source citations
    And a tampered copy where C-11 is active, the adoption date is changed, or the evidence citations are removed fails the checker
```

## Verify

- `bash scripts/ci/tests/r04_catalogue_adoption.sh R04.1` — exit 0 (catalogue in code/docs:
  22 defined / 21 active / C-11 DEFERRED, 7 L1 domains, adoption date 2026-12-19, no C-11 active
  row or planning read, agreement with decision §3a/§3d and TRACEABILITY (b)).
- `bash scripts/ci/tests/r04_catalogue_adoption.sh R04.2` — exit 0 (evidence pack present and
  valid; fail-closed negative fixtures, including a tampered copy where C-11 is active).

## Files

| File | Content |
|---|---|
| `README.md` | This measured evidence pack. |
| `evidence.json` | Machine-readable acceptance bullets, status, citations, counts and live-pending items. |
| `scripts/ci/tests/r04_catalogue_adoption.sh` | Offline harness scenarios `R04.1` and `R04.2`. |
