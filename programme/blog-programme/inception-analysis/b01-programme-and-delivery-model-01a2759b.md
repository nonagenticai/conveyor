---
document_id: "01a2759b-2980-734e-bb56-ee5abcfa86b6"
version: 1
title: "B01 — Programme and delivery model"
project: "BLOG-PROGRAMME"
unit: "B01"
category: "inception-analysis"
published_at: "2026-12-14T17:46:39.428816+00:00"
---

# B01 — Programme and delivery model

## Context

This plan owns `BLOG-SPEC.md` §1 (what the blog is for) and §15 (workflow). It places the blog
inside conveyor's existing programme structure and fixes the unit of delivery: one article is one
`project`, one work package is one card, and that card carries the §5.8 delivery-item contract
(story, Gherkin `@verify`, INVEST readiness, acceptance Definition of Done). It does not write an
article; it makes an article indistinguishable, as a unit of work, from any other delivery in the
estate.

## Current state

The hierarchy this plan builds on already exists:

- **Portfolio → programme → project** is first-class since `migrations/0123_portfolio_hierarchy.sql`:
  a `portfolio` row, `programme.portfolio_id` and `project.portfolio_id`; a solo project is one with
  a `portfolio_id` and no `programme_id`. The migration also adds the `portfolio` position scope.
- The programme is the existing `conveyor buildout` (`01a1d039-0d24-7d16-ae52-4841e96ccfac`), with
  tranche `pending`, as recorded in `00-INDEX.md`.
- **Tranche review is a durable record**: `migrations/0051_tranche_review.sql` creates
  `programme_tranche_review` — append-only, `decision ∈ continue|pause|stop`, non-empty `evidence`
  jsonb, `reviewed_by` and `reviewed_at`. It references an existing `programme_tranche` row.
- **There is no parent-project link.** The `project` table carries `programme_id`
  (`migrations/0002_domain.sql`, index `project_programme_idx`) and `portfolio_id`
  (`migrations/0123_portfolio_hierarchy.sql`); a search of `migrations/*.sql` for
  `parent_project` finds nothing. Membership is programme/portfolio, never project-to-project.
- **`program` is a stub.** `seed/catalogue.json` has a `project_type` entry `"code": "program"`
  with `"phases": []`, `"card_types": []`, `"matrix": {}`. It names a concept; it carries no phase
  template.
- **Project types are catalogue data.** `crates/store/src/seed.rs::catalogue()` inserts
  `catalogue_entry` rows from `CATALOGUE_EXPORT`, which is `include_str!("../../../seed/catalogue.json")`
  (compile-time embedded). A project type's `meta.phases` is its WBS phase template.
- **The process catalogue is separate content**: `seed/processes/` holds 280 per-card-type
  processes (70 card types × four list stages) plus named processes; `seed/processes/manifest.yaml`
  is the generated index and says "do not hand-edit". `crates/store/src/process_seed.rs` parses,
  validates and applies it. `seed/processes/README.md` is explicit that there is **no universal
  tenant seed**; the install is `conveyor migrate --process-catalogue --tenant <slug>`, and it
  never rides `migrate --seed`.
- **A process step can call a child process or workflow**: `crates/actions/src/process/call.rs`
  (`execute`, `start_child`, `poll_child`, `park`, `fail_step`) resolves the key and owns the
  child's lifecycle through the run.
- **Roll-ups are derived, not stored.** `crates/store/src/metrics.rs` computes rework at read time
  (D37) and exposes `tranche_rows_tx`, `usage_by_level_tx`, `benefit_rows_tx` and the metering
  queries; there is no precomputed programme-total table.
- **The unit contract exists**: `docs/SPEC_V2.md` §5.8 defines one story, Gherkin scenarios with
  `@verify`, INVEST DoR and a DoD derived one row per scenario. `docs/SPEC_V2.md` §5.1 defines
  project-level dependencies as edges: `project_dependency(from_project, to_project, kind ∈
  blocks|needs|supersedes|informs, status)`, inside or across programmes, cycles refused.
- **The registers are files in the homepage repository**: `BACKLOG.md`, `sources.toml`,
  `taxonomy.json`, `role-map.md`, the research questions and `BLOG-SPEC.md`, read by
  `scripts/blog_check.py`, `scripts/research.py`, `scripts/visuals.py` and `scripts/blog_index.py`
  today (BLOG-SPEC §4, §7, §9, §15). B01 replaces none of those scripts; the per-article scripts
  are owned and replaced by B03, B06, B07 and B09 respectively.

Absent at the baseline: a `blog_programme` or `blog_article` project type, a `blog_article` card
type, any blog process, a `BLOG-PROGRAMME` project row, and `scripts/ci/check-blog-plans.py` (the
plan-set gate assumed by the `Verify:` lines below — this plan set introduces it; until it lands,
the greps and Python assertions on the same lines are the runnable part).

## Target design

**The placement chain.** Tenant portfolio → programme `conveyor buildout` → one tranche (promoted
from `pending` at the first planning review) → one project per article. Every article project is a
programme-bound sibling: `portfolio_id` and `programme_id` are set, and there is no project that
names another project as its parent. BACKLOG prerequisites become `project_dependency` edges
(`blocks` / `needs`) between article projects inside the same programme; a cycle is refused at
creation, exactly as §5.1 specifies.

**The spec project.** `BLOG-PROGRAMME` is a real `project` row of type `blog_programme`, in the
same programme. It owns the architecture register: the plan set under `docs/plans/blog/`, the
spec-conformance decisions, and the reconciliation record against the homepage registers. It does
not own the articles. `BLOG-PROGRAMME` and each article project are siblings; the relation is a
`project_dependency` edge (articles `informs` / `needs` the register), never a foreign key. This is
the direct consequence of the schema having no parent link and is deliberate, not a workaround.

**One card per article.** Each `blog_article` project carries exactly one work-package card. That
card's `work_package_spec` is the article's unit of delivery: the story
(`As a <role>, I want <capability>, so that <value>`), the article's Gherkin acceptance with a
unique `@verify` id per scenario, the INVEST DoR and the acceptance DoD. The article's own front
matter, dossier and citations are instance data below the card, owned by B04 and B09.

**New catalogue entries.** Two `project_type` rows are added to `seed/catalogue.json`:

| code | phases (`meta.phases`) | card types |
|---|---|---|
| `blog_programme` | `commission → research → draft → review → publish → verify` | its own governance cards |
| `blog_article` | `commission → research → draft → review → publish → verify` | `blog_article` |

A `blog_article` **card type** backs the work package, and `seed/processes/types/blog_article.yaml`
gives it the standard four list-stage processes (`READY`, `DOING`, `QA`, `DONE`), exactly the shape
`seed/processes/manifest.yaml` records for every card type. `manifest.yaml` is regenerated, never
hand-edited. Installation is `conveyor migrate --process-catalogue --tenant <slug>`:
`crates/store/src/seed.rs::catalogue()` installs the project types and the built-in prompt catalogue
first, then `crates/store/src/process_seed.rs` applies the processes. A tenant's later published
edits survive a re-install (the loader skips an already-published key).

**Registers and the dual-truth rule.** The homepage repository is authoritative for the registers
(BACKLOG, `sources.toml`, `taxonomy.json`, `role-map.md`, the research questions, `BLOG-SPEC.md`).
Conveyor is authoritative for execution state (projects, cards, runs, dossiers). conveyor reads the
registers at a **pinned ref** through B03's reader and writes nothing; the only writer of a
register is B07's publish PR. When the two views disagree — a claimed BACKLOG row that has no
project, a published article with no register row, a taxonomy id in conveyor absent from
`taxonomy.json` — the drift is recorded as a `project_register_item(kind='issue')` on
`BLOG-PROGRAMME` and reconciled by a person or B10's governance run. It is never resolved by
silently editing the register from conveyor.

**WIP, cadence and tranche.** The WIP limit is one article in `draft` per editor, expressed as a
programme config key and enforced at the draft stage, not as a scheduler. Cadence follows the
series contract in BLOG-SPEC §2: `development` about weekly, `progress` about monthly. The tranche
is reviewed at its threshold with a `continue`, `pause` or `stop` decision and non-empty evidence
in `programme_tranche_review`; the review is append-only, so a later review does not overwrite the
earlier one.

## Critical assessment

- **`program` is a stub and must not be overloaded.** It has zero phases and zero card types. The
  blog needs a real phase template, so it gets `blog_programme`/`blog_article` rather than reusing
  `program`. This leaves `program` as an unresolved concept in the catalogue; B01 records that
  rather than pretending it is the parent type.
- **No parent-project link means "ownership" is a register, not a tree.** Making `BLOG-PROGRAMME`
  own the articles would require a schema change that does not exist and that §5.1 deliberately
  avoided. The plan therefore states the ownership as a sibling relation plus edges. Rejected:
  adding a `parent_project_id` column — it would create a second hierarchy beside
  portfolio/programme and conflict with the dependency-edge model.
- **There is no programme runtime.** A `programme` row is planning metadata; runs execute on
  projects, cards and processes. So WIP and cadence cannot be "the programme scheduler"; they are
  config plus stage gating plus review records. A plan that claims a programme daemon would be
  false.
- **There are no stored roll-ups.** `metrics.rs` derives every total at read time. A programme
  dashboard must query, and the cost is paid on each read; caching it into a table would be a new
  write path and a new source of truth. B01 accepts the derived read and leaves the dashboard to
  B10.
- **The catalogue install is two-part and order-sensitive.** Project types come from
  `seed/catalogue.json` via `seed.rs::catalogue()`; processes come from `seed/processes/` via
  `process_seed.rs`. Installing processes without the catalogue (or without the prompt catalogue)
  gives a project that cannot start a run — the README records the 2026-11-15 live measurement of
  123 agents and 0 prompt rows, every start refused. The blog installs both, in order.
- **`manifest.yaml` is generated.** The plan must add type files and regenerate the manifest; a
  hand-edited manifest is a defect (`seed/processes/README.md`: "do not hand-edit").
- **Dual truth is a real cost, accepted.** Two sources can drift. The only control is the
  reconciliation record and the publish-PR write path; there is no automatic merge.

## Tools and engine changes

B01 owns data and process content, not a new engine action:

1. **`seed/catalogue.json`** — add the `blog_programme` and `blog_article` project types (phases
   above) and the `blog_article` card type. Installed by `seed.rs::catalogue()`.
2. **`seed/processes/types/blog_article.yaml`** (and any `blog_programme` type file) — the four
   list-stage processes; regenerate `seed/processes/manifest.yaml`. Applied by
   `process_seed.rs` under `conveyor migrate --process-catalogue --tenant <slug>`.
3. **`blog.programme_bind`** (proposed builtin, to be built) — idempotently ensures one article
   project in `conveyor buildout`, one work-package card, and the `project_dependency` edges from
   the BACKLOG prerequisites for a given article slug. Inputs: programme key/id, article slug,
   prerequisite slugs, card spec ref. Output: `project_id`, `card_id`, edge ids. Idempotency key:
   `(programme, article_slug)`. If B08 already supplies an equivalent binder, B01 consumes it
   instead of adding a second.
4. **Derived programme read** — no table; the programme view reads
   `crates/store/src/metrics.rs::tranche_rows_tx` and the metering queries. B10 owns the dashboard.

The pinned-ref register reader is B03's; the publish-PR writer is B07's; shared platform enablers
are B08's. This plan cites them and does not restate them.

## Reuse sources

- `migrations/0123_portfolio_hierarchy.sql` — the `portfolio` row, `programme.portfolio_id` and
  `project.portfolio_id`, plus the portfolio position scope; the placement chain is consumed
  unchanged.
- `migrations/0051_tranche_review.sql` — the `programme_tranche_review` table (`decision`,
  `evidence`, `reviewed_by`, `reviewed_at`); B01 adds no tranche record of its own.
- `crates/store/src/seed.rs::catalogue()` — inserts `catalogue_entry` rows from `CATALOGUE_EXPORT`
  (`include_str!("../../../seed/catalogue.json")`); the install path for the new project types.
- `crates/store/src/process_seed.rs` — parses, validates and applies `seed/processes/`; the install
  path for the `blog_article` list-stage processes.
- `crates/actions/src/process/call.rs::execute` / `start_child` / `poll_child` — the existing child
  process/workflow lifecycle a `blog_article` process step can call.
- `crates/store/src/metrics.rs::tranche_rows_tx` / `usage_by_level_tx` / `benefit_rows_tx` — the
  derived roll-ups the programme read uses instead of a stored total.
- `docs/SPEC_V2.md` §5.8 / §5.1 — the unit contract (story, Gherkin, INVEST, DoD) and the
  `project_dependency` edge model B01 applies to BACKLOG prerequisites.
- `seed/processes/manifest.yaml` — the generated card-type index that must list the new
  `blog_article` list-stage processes.

## Build vs reuse

| Need | Decision | Why |
|---|---|---|
| Portfolio/programme/project placement | Reuse `migrations/0123_portfolio_hierarchy.sql` | the columns and position scope exist; B01 adds no migration |
| Tranche decision record | Reuse `programme_tranche_review` (`migrations/0051_tranche_review.sql`) | append-only table already carries decision, evidence, reviewer and time |
| Blog project types and `blog_article` card type | New `seed/catalogue.json` entries `blog_programme` / `blog_article` | `program` has zero phases and zero card types; overloading it would hide the difference |
| Process content for the card type | New `seed/processes/types/blog_article.yaml`; manifest regenerated | `manifest.yaml` is generated and marked "do not hand-edit" |
| Programme roll-ups and dashboard | Reuse the derived reads in `metrics.rs` | there is no stored programme-total table; caching one would add a second source of truth |
| Article binding to project, card and edges | New builtin `blog.programme_bind` | nothing idempotently binds an article slug, one work-package card and BACKLOG-derived edges; consume B08's binder if it exists |
| Parent-project ownership | Deliberately not built | the schema has no parent link and §5.1 uses dependency edges; a `parent_project_id` column would create a second hierarchy |

## Risks

- **Overloading the `program` stub.** Reusing `program` would give the blog a zero-phase project
  type, so a project could not start a run. Mitigation: separate `blog_programme`/`blog_article`
  types, with the name left as B01's open question for the owner.
- **No parent-project link.** "BLOG-PROGRAMME owns the articles" is not expressible as a tree; an
  implementer could be tempted to add a column. Mitigation: ownership is stated as a sibling
  relation plus `project_dependency` edges, and the schema change is recorded as rejected.
- **No programme runtime.** WIP and cadence cannot be enforced by a scheduler that does not exist;
  a plan claiming one would be false. Mitigation: a programme config key enforced at the draft
  stage, plus tranche review records.
- **Order-sensitive two-part install.** Processes installed without the catalogue or prompt
  catalogue leave a project that cannot start a run (README's 2026-11-15 measurement: 123 agents,
  0 prompt rows). Mitigation: install the catalogue and prompt catalogue first, then the processes,
  in that order.
- **Hand-edited manifest.** Editing `seed/processes/manifest.yaml` is a defect and lets card-type
  lookup drift from the type files. Mitigation: regenerate it from the type files.
- **Dual truth drifts.** A claimed BACKLOG row with no project, a published article with no row, or
  a taxonomy id missing from `taxonomy.json`. Mitigation: record the drift as
  `project_register_item(kind='issue')` on `BLOG-PROGRAMME`, reconciled by a person or B10; only
  B07's publish PR writes a register.

## Acceptance criteria

```gherkin
Feature: Blog programme and delivery model

  @verify=B01.1
  Scenario: An article project is placed in the live portfolio and programme
    Given the live tenant has a portfolio and the programme "conveyor buildout" with a tranche
    When an article delivery unit is created
    Then its project row carries portfolio_id and programme_id
    And any tranche decision is recorded in programme_tranche_review with a decision and non-empty evidence
```
Verify: `python3 -I scripts/ci/check-blog-plans.py --plan B01 && grep -q 'portfolio_id' migrations/0123_portfolio_hierarchy.sql && grep -q 'programme_tranche_review' migrations/0051_tranche_review.sql`

```gherkin
  @verify=B01.2
  Scenario: The spec project and article projects are siblings, not a parent and children
    Given the schema has no parent-project link and "program" has zero phases
    When "BLOG-PROGRAMME" and the article projects are created
    Then "BLOG-PROGRAMME" is a project of type blog_programme and each article is a separate blog_article project in the same programme
    And no article names "BLOG-PROGRAMME" as a parent
    And the relation is a project_dependency edge
```
Verify: `python3 -I scripts/ci/check-blog-plans.py --plan B01 && python3 -I -c "import json;d=json.load(open('seed/catalogue.json'));p={e['code']:e for e in d['entries'] if e.get('kind')=='project_type'}['program'];assert p['meta']['phases']==[]"`

```gherkin
  @verify=B01.3
  Scenario: The two blog project types install with the six-phase template
    Given the catalogue seed carries the blog project types
    When "conveyor migrate --process-catalogue --tenant <slug>" installs the catalogue
    Then a blog_programme and a blog_article project_type row exist
    And each declares the phases commission, research, draft, review, publish and verify
    And the blog_article project type names the blog_article card type that backs its work package
```
Verify: `python3 -I scripts/ci/check-blog-plans.py --plan B01 && python3 -I -c "import json;d=json.load(open('seed/catalogue.json'));t={e['code']:e for e in d['entries'] if e.get('kind')=='project_type'};assert t['blog_article']['meta']['phases']==['commission','research','draft','review','publish','verify'];assert 'blog_programme' in t"`

```gherkin
  @verify=B01.4
  Scenario: The article card type has its four list-stage processes
    Given the blog_article card type is declared
    When the process catalogue is installed
    Then the card type has four published list-stage processes: READY, DOING, QA and DONE
    And the generated manifest lists each of them
    And a later re-install does not overwrite a tenant's already-published edit
```
Verify: `python3 -I scripts/ci/check-blog-plans.py --plan B01 && grep -q 'blog_article.DOING' seed/processes/manifest.yaml && grep -q 'blog_article.DONE' seed/processes/manifest.yaml`

```gherkin
  @verify=B01.5
  Scenario: One article is exactly one work package with a section 5.8 spec
    Given an article project exists
    When the article is commissioned
    Then the project carries exactly one work-package card
    And that card's spec holds one user story, Gherkin scenarios each tagged with a unique verify id, an INVEST DoR and a scenario-per-row DoD
```
Verify: `python3 -I scripts/ci/check-blog-plans.py --plan B01`

```gherkin
  @verify=B01.6
  Scenario: BACKLOG prerequisites become dependency edges, and a cycle is refused
    Given BACKLOG rows that name prerequisite articles
    When the article projects are bound into the programme
    Then each prerequisite becomes a project_dependency edge of kind blocks or needs between two article projects
    And a set of edges that forms a cycle is refused at creation
```
Verify: `python3 -I scripts/ci/check-blog-plans.py --plan B01 && grep -q 'project_dependency' docs/SPEC_V2.md`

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

## Dependencies

- **Unit:** #1711 (inception); rollup #1709.
- **This plan blocks:** B02 (commissioning and claim), B03 (research and evidence — reads this
  plan's registers at a pinned ref), B04 (dossier data model — the work package under the card),
  B07 (publish and retrieval — the one register write path), B10 (programme governance and
  metrics — the derived programme read).
- **Edge to the schema:** B01 consumes `migrations/0123_portfolio_hierarchy.sql` and
  `migrations/0051_tranche_review.sql`; it adds no migration of its own.

## Out of scope

- The argument shape, series definitions and citation/evidence discipline — B03, B05, B06.
- The front-matter contract, taxonomy vocabulary, labels and site furniture — B09.
- The review checklist execution and anti-pattern enforcement — B06.
- The publish build, sitemap, feed and retrieval verification — B07.
- Shared platform enablers (scheduler, approval UI, storage) — B08.
- The programme metrics dashboard and governance policy — B10.

## Open questions

- **Type naming.** Is `blog_programme` the right type for `BLOG-PROGRAMME`, or should the spec
  project reuse `program` once that stub is given phases? B01 adds a distinct type because
  overloading a zero-phase stub would hide the difference; the owner should confirm the name.
- **WIP representation.** Should the one-draft-per-editor limit be a `wip_limit` catalogue row or a
  programme config key? Both exist; only one may be authoritative for the draft stage.
- **Tranche promotion.** When does `pending` become the first baseline — a date, a row count, or an
  owner decision at the first planning review?
- **Reconciliation owner.** Who resolves a register/project drift recorded on `BLOG-PROGRAMME`: a
  named human seat, B10's governance run, or the publish PR's author?
