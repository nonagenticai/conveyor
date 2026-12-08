## Goal
Each blog article is a programme-bound project carrying exactly one work-package card with a §5.8 delivery spec, so an article is governed and delivered as a unit like any other.

## Plan / audit source
- Plan: `docs/plans/blog/B01-programme-and-delivery-model.md` at lane `issue/1711-blog-programme` — §Current state, §Target design, §Acceptance criteria.
- Index row: `docs/plans/blog/00-INDEX.md` (§1, §15 of `BLOG-SPEC.md`).
- Rollup: #1709 · inception: #1711.

## Programme
| Field | Value |
|---|---|
| Tranche | `pending #1709` |
| Brief | `docs/plans/blog/00-INDEX.md` |
| ADM phase/plateau | `C` / `HLD` |
| Benefits | `enabling — B10 records the measures` |

## Claim
| Field | Value |
|---|---|
| Branch | — |
| HEAD | — |
| Session | — |
| Updated | — |
| Adopted-from | — |

## References
| Kind | Reference | Resolves at |
|---|---|---|
| Plan | `docs/plans/blog/B01-programme-and-delivery-model.md` | to create (lane `issue/1711-blog-programme`) |
| Plan index | `docs/plans/blog/00-INDEX.md` | to create |
| Spec | `docs/SPEC_V2.md` §5.1, §5.8 | main@d8bb574 |
| Schema | `migrations/0123_portfolio_hierarchy.sql` | main@d8bb574 |
| Schema | `migrations/0051_tranche_review.sql` | main@d8bb574 |
| Schema | `migrations/0002_domain.sql` | main@d8bb574 |
| Seed | `seed/catalogue.json` | main@d8bb574 |
| Seed | `seed/processes/manifest.yaml` | main@d8bb574 |
| Seed | `seed/processes/README.md` | main@d8bb574 |
| Seed | `seed/processes/types/blog_article.yaml` | to create |
| Code | `crates/store/src/seed.rs::catalogue` | main@d8bb574 |
| Code | `crates/store/src/process_seed.rs` | main@d8bb574 |
| Code | `crates/store/src/metrics.rs` | main@d8bb574 |
| Code | `crates/actions/src/process/call.rs` | main@d8bb574 |
| Test | `scripts/ci/check-blog-plans.py --plan B01` | to create |
| Issue | #1713 (this) · #1711 (inception) · #1709 (rollup) | open |

## Baseline
- Code: `main@d8bb574bb927b90678a7858af2de4b84db610d0c` · measured 2026-12-06.
- Docs: plan `to create` at main@d8bb574; introduced at lane `issue/1711-blog-programme`.

## Current state (measured)
| Part | State | Evidence |
|---|---|---|
| P1 — blog programme/placement, catalogue entries, article card and binder | ABSENT | Plan §Current state: no `blog_programme` or `blog_article` project type, no `blog_article` card type, no blog process, no `BLOG-PROGRAMME` project row and no `scripts/ci/check-blog-plans.py` at baseline; the carried schema (`0123`, `0051`) and `seed.rs`/`process_seed.rs` install path exist. |

## User story
As a programme manager, I want each blog article to be one programme-bound project with exactly one work-package card, so that an article is delivered and governed exactly like every other unit of work.

## Parts and acceptance criteria
`docs/plans/blog/B01-programme-and-delivery-model.md` §Target design, §Acceptance criteria · rollup #1709

### P1 — programme placement, catalogue and delivery spec

Requirement: place each article as a `blog_article` project in the `conveyor buildout` programme with one work-package card, add the `blog_programme`/`blog_article` catalogue and four list-stage processes, and bind BACKLOG prerequisites as `blocks`/`needs` dependency edges; the plan's seven Gherkin scenarios are the acceptance.

```gherkin
Feature: Blog programme and delivery model

  @verify=B01.1
  Scenario: An article project is placed in the live portfolio and programme
    Given the live tenant has a portfolio and the programme "conveyor buildout" with a tranche
    When an article delivery unit is created
    Then its project row carries portfolio_id and programme_id
    And any tranche decision is recorded in programme_tranche_review with a decision and non-empty evidence
```

```gherkin
  @verify=B01.2
  Scenario: The spec project and article projects are siblings, not a parent and children
    Given the schema has no parent-project link and "program" has zero phases
    When "BLOG-PROGRAMME" and the article projects are created
    Then "BLOG-PROGRAMME" is a project of type blog_programme and each article is a separate blog_article project in the same programme
    And no article names "BLOG-PROGRAMME" as a parent
    And the relation is a project_dependency edge
```

```gherkin
  @verify=B01.3
  Scenario: The two blog project types install with the six-phase template
    Given the catalogue seed carries the blog project types
    When "conveyor migrate --process-catalogue --tenant <slug>" installs the catalogue
    Then a blog_programme and a blog_article project_type row exist
    And each declares the phases commission, research, draft, review, publish and verify
    And the blog_article project type names the blog_article card type that backs its work package
```

```gherkin
  @verify=B01.4
  Scenario: The article card type has its four list-stage processes
    Given the blog_article card type is declared
    When the process catalogue is installed
    Then the card type has four published list-stage processes: READY, DOING, QA and DONE
    And the generated manifest lists each of them
    And a later re-install does not overwrite a tenant's already-published edit
```

```gherkin
  @verify=B01.5
  Scenario: One article is exactly one work package with a section 5.8 spec
    Given an article project exists
    When the article is commissioned
    Then the project carries exactly one work-package card
    And that card's spec holds one user story, Gherkin scenarios each tagged with a unique verify id, an INVEST DoR and a scenario-per-row DoD
```

```gherkin
  @verify=B01.6
  Scenario: BACKLOG prerequisites become dependency edges, and a cycle is refused
    Given BACKLOG rows that name prerequisite articles
    When the article projects are bound into the programme
    Then each prerequisite becomes a project_dependency edge of kind blocks or needs between two article projects
    And a set of edges that forms a cycle is refused at creation
```

```gherkin
  @verify=B01.7
  Scenario: The registers have one source of truth and one write path
    Given the registers live in the homepage repository
    When conveyor reads BACKLOG, sources, taxonomy, role map or research questions
    Then it reads them at a pinned ref and writes nothing
    And only the B07 publish PR writes a register
    And a mismatch is recorded as a project_register_item of kind issue on "BLOG-PROGRAMME", not silently edited
```

Verify: `python3 -I scripts/ci/check-blog-plans.py --plan B01`

Verify B01.1: `python3 -I scripts/ci/check-blog-plans.py --plan B01 && grep -q 'portfolio_id' migrations/0123_portfolio_hierarchy.sql && grep -q 'programme_tranche_review' migrations/0051_tranche_review.sql`

Verify B01.2: `python3 -I scripts/ci/check-blog-plans.py --plan B01 && python3 -I -c "import json;d=json.load(open('seed/catalogue.json'));p={e['code']:e for e in d['entries'] if e.get('kind')=='project_type'}['program'];assert p['meta']['phases']==[]"`

Verify B01.3: `python3 -I scripts/ci/check-blog-plans.py --plan B01 && python3 -I -c "import json;d=json.load(open('seed/catalogue.json'));t={e['code']:e for e in d['entries'] if e.get('kind')=='project_type'};assert t['blog_article']['meta']['phases']==['commission','research','draft','review','publish','verify'];assert 'blog_programme' in t"`

Verify B01.4: `python3 -I scripts/ci/check-blog-plans.py --plan B01 && grep -q 'blog_article.DOING' seed/processes/manifest.yaml && grep -q 'blog_article.DONE' seed/processes/manifest.yaml`

Verify B01.5: `python3 -I scripts/ci/check-blog-plans.py --plan B01`

Verify B01.6: `python3 -I scripts/ci/check-blog-plans.py --plan B01 && grep -q 'project_dependency' docs/SPEC_V2.md`

Verify B01.7: `python3 -I scripts/ci/check-blog-plans.py --plan B01`

## Dependencies
| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #1711 | Inception that owns the blog plan set; no ordering (plan §Dependencies) | open |
| blocks | #1714 | B02 commissioning and claim consumes this programme placement and card shape (plan §Dependencies) | open |

## Definition of ready
- [x] **Independent** — no `blocked-by`; writes `seed/catalogue.json`, `seed/processes/types/blog_article.yaml`, the regenerated `seed/processes/manifest.yaml` and `scripts/ci/check-blog-plans.py`; the schema it consumes already exists at main@d8bb574.
- [x] **Negotiable** — the outcome is fixed by the plan's seven scenarios; delivery still decides catalogue entry ordering and the binder's `(programme, article_slug)` idempotency key.
- [x] **Valuable** — enabling: it makes one article one governed project/card, the precondition for B02–B10; no direct benefit, and B10 records the measures.
- [x] **Estimable** — measured at main@d8bb574 on 2026-12-06; two seed files plus a generated manifest and one new gate script, with no migration.
- [x] **Small** — one issue, one branch `issue/1713-*`, one PR, one P1 part with seven scenarios.
- [x] **Testable** — seven `@verify=B01.N` scenarios, each with a runnable command anchored on `scripts/ci/check-blog-plans.py --plan B01`.

## Definition of done
| Acceptance scenario | Evidence at completion | Verify: |
|---|---|---|
| `@verify=B01.1` | — | `python3 -I scripts/ci/check-blog-plans.py --plan B01 && grep -q 'portfolio_id' migrations/0123_portfolio_hierarchy.sql && grep -q 'programme_tranche_review' migrations/0051_tranche_review.sql` |
| `@verify=B01.2` | — | `python3 -I scripts/ci/check-blog-plans.py --plan B01 && python3 -I -c "import json;d=json.load(open('seed/catalogue.json'));p={e['code']:e for e in d['entries'] if e.get('kind')=='project_type'}['program'];assert p['meta']['phases']==[]"` |
| `@verify=B01.3` | — | `python3 -I scripts/ci/check-blog-plans.py --plan B01 && python3 -I -c "import json;d=json.load(open('seed/catalogue.json'));t={e['code']:e for e in d['entries'] if e.get('kind')=='project_type'};assert t['blog_article']['meta']['phases']==['commission','research','draft','review','publish','verify'];assert 'blog_programme' in t"` |
| `@verify=B01.4` | — | `python3 -I scripts/ci/check-blog-plans.py --plan B01 && grep -q 'blog_article.DOING' seed/processes/manifest.yaml && grep -q 'blog_article.DONE' seed/processes/manifest.yaml` |
| `@verify=B01.5` | — | `python3 -I scripts/ci/check-blog-plans.py --plan B01` |
| `@verify=B01.6` | — | `python3 -I scripts/ci/check-blog-plans.py --plan B01 && grep -q 'project_dependency' docs/SPEC_V2.md` |
| `@verify=B01.7` | — | `python3 -I scripts/ci/check-blog-plans.py --plan B01` |

## Out of scope
- The argument shape, series definitions and citation/evidence discipline — B03, B05, B06.
- The front-matter contract, taxonomy vocabulary, labels and site furniture — B09.
- Review checklist execution and anti-pattern enforcement — B06; publish build, sitemap, feed and retrieval — B07.
- Shared platform enablers — B08; programme metrics dashboard and governance policy — B10.
- The audit scope corrections (old-system freeze/dump/shutdown, 348-flow retirement, old-ledger import, 218-item parity) do not apply; this unit writes catalogue and process data only.

## Deployment prerequisite
No — seed and catalogue data plus a new CI gate script; no service deployment. Installation is the tenant's `conveyor migrate --process-catalogue --tenant <slug>`, not a cluster rollout.

## Open questions
| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Is `blog_programme` the right type for `BLOG-PROGRAMME`, or should the spec project reuse `program` once that stub has phases? | owner | Add the distinct type; do not overload the zero-phase stub |
| 2 | Is the one-draft-per-editor WIP limit a `wip_limit` catalogue row or a programme config key? | owner | Programme config key, enforced at the draft stage |
| 3 | When does tranche `pending` become the first baseline — date, row count or planning review? | programme manager | Owner decision at the first planning review |
| 4 | Who resolves a register/project drift on `BLOG-PROGRAMME`: a human seat, B10 governance run or the publish PR author? | owner | B10 governance run, with the publish PR author as fallback |

## Evidence at completion
| Scenario | Command | Result | Sha |
|---|---|---|---|

