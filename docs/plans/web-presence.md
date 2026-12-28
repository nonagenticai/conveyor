---
document: web-presence
version: 1
status: draft
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
category: project-plan
---

# W1 — Web presence

- **Status:** draft
- **Version:** 1
- **Author / date:** solution-architect / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** W1 — Web presence · SPEC_V2 §0.4, §12 (W1 row), D82
- **Rationale:** Fix the boundary at which the conveyor authors and publishes website content for the product applications, and refuse to own the shared website harness or the product runtimes.
- **Published document / contract:** pending (draft; no contract is claimed)
- **ADM phase / plateau:** Preliminary and HLD (proposed; the project's tailored profile is set at design)
- **Entries:** objective, starting state, scope, boundary, deliverables, data model, actions, programme, dependencies, acceptance, not-claimed
- **Derivation / realization / reuse / dependency:** derived from the scope envelope §0 and D82/D84; realized by the W1 delivery units (none claimed at inception); reuse sources below; dependencies M1, M2, T17, T19 and the external shared harness
- **Links:** `docs/SPEC_V2.md` §0, §12 (W1), §15.1 D82/D84; `docs/plans/inception/W1/00-project-brief.md`; `docs/plans/inception/W1/01-inception-analysis.md`; `docs/plans/inception/W1/02-architecture-design.md`; `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`

## Objective

The conveyor turns a tenant's website brief into a reviewed page spec and publishes that content into
the shared website harness that serves the product applications — the conveyor itself, merqi.nl,
raisemytickets.com and the w2v estate — without owning the harness, its hosting, or any product
application runtime. A content change is versioned and gated; a republish needs no harness change;
the site inventory names every product application and its domain.

## Starting state (measured 2026-12-13)

What the estate already carries, and what is absent. Current-state claims cite a path only where the
path exists; every other statement is plan.

| Part | State | Evidence |
|---|---|---|
| Website-review and redesign blueprints | EXISTS | `crates/produce/blueprints/website_review.json`, `web_design.json`, `web_design_v2.json`, `cro_audit.json`, `seo_audit.json` |
| Site and content analysis | EXISTS | `docs/design/data/actions.json:analyse.site`, `analyse.content`, `analyse.app` |
| Media and stills render | EXISTS | `docs/design/data/actions.json:media.render_html` and the `media.*` family (`media.generate_image`, `media.generate_svg`, …) |
| Produce family (brief → asset → deliver) | EXISTS | `docs/design/data/actions.json:produce.brief`, `produce.asset`, `produce.deliver`, `produce.redesign` |
| Document family (author, version, publish a conveyor document) | EXISTS | `docs/design/data/actions.json:documents.create`, `documents.update`, `documents.publish`, `documents.revision_*`; `crates/store/src/document.rs` |
| Web design/refine actions | EXISTS | `docs/design/data/actions.json:webdesign.redesign`, `webdesign.refine` |
| A2UI site-studio authoring capability | IN THE ESTATE, outside this repository | measured in this repo: no `a2ui`/site-studio producer under `crates/` or `apps/` (only `docs/design/game.html` and a blog build fixture mention the name); the authoring capability is the shared harness's, not the conveyor's |
| A page spec as a typed, reviewable content object | EXISTS | page-spec types in `crates/actions/src/site/page_spec.rs`, planned and published through `site.plan` and `site.publish_page`; no separate `site.page_spec` action name exists |
| A publish seam into the shared website harness | EXISTS | `site.plan`, `site.publish`, `site.publish_page` and `site.verify` are registered in `docs/design/data/actions.json` (`crates/actions/src/site/`); `documents.publish` remains the document-only publish |
| A site inventory of product applications and domains | EXISTS | `site.inventory_list` is registered in `docs/design/data/actions.json` (`crates/actions/src/site/page_spec.rs`) |
| A W1 programme row in the frozen seed | EXISTS | registered 2026-12-13 by #2450: `seed/programme.json` W1 (tranche 14); the row is the register and this plan is its definition |

## Scope

**Reference input:** the fleet's blog-authoring pipeline (commission → dossier → draft →
review → publish → retrieval proof) is the model for the publish seam, in
[`reuse/fleet-reference-inputs.md`](reuse/fleet-reference-inputs.md) §2.

**In:**

- The **page spec**: the typed content object a page is authored as — sections, copy, media references,
  links, locale, and its tenant/domain binding — stored and versioned as a conveyor document.
- **Authoring from a brief**: a tenant brief plus supplied assets become a drafted page spec using the
  existing `produce`/`analyse`/`media`/`documents` families.
- The **review gate**: a drafted or changed page spec is approved before publication; self-approval is
  refused.
- **Publication into the shared harness**: a reviewed page spec publishes through one seam the harness
  consumes; republishing needs no harness change.
- **Tenant and domain mapping**, and **the site inventory** of every product application and its domain.

**Out:**

- Implementation of the shared website harness — scaffolding, routing, hosting, TLS, DNS, rendering.
  That is a separate repository the conveyor does not own (D82).
- Product application runtimes, including the conversation runtime (D81) and the ticketing and media
  runtimes.
- CRM, lead capture and sales procedures (M2 and the agent platform's product).
- Video and render production (D84); the web-presence multimedia set is text/documents, stills, audio
  and website content only.

## The boundary

One line: **the conveyor authors, reviews and versions website content and publishes it into the
shared website harness; the harness owns scaffolding, hosting and serving, and the conveyor owns
neither the harness nor the product runtime.**

A publish is a content hand-off, not a harness change: the conveyor emits a reviewed, versioned page
spec the harness can serve; the harness decides how it renders and hosts. If a content change would
require a harness change, the boundary has been crossed and the answer is a harness request, never a
cluster or harness modification from this project.

## Deliverables

### W1-D1 — The page spec and the site inventory

A page spec is a typed content object (sections, copy, media refs, locale, tenant/domain binding)
stored and versioned as a conveyor document; the inventory lists every product application and its
domain. No new table is claimed at inception.

```gherkin
Feature: a page spec and a site inventory exist as content objects

  @verify=W1.1
  Scenario: a page spec records its tenant, domain and sections
    Given a tenant with a mapped domain
    When a page spec is created for a page
    Then the spec names its tenant, domain, locale and ordered sections
    And it is stored and versioned as a conveyor document

  @verify=W1.2
  Scenario: the inventory names every product application and its domain
    Given the product applications the estate serves
    When the inventory is read
    Then every product application and its domain is named
    And an application with no domain is reported as unmapped
```

### W1-D2 — Authoring from a brief

A tenant brief plus supplied assets produce a drafted page spec using the existing produce, analyse
and media families; the draft cites its brief and sources.

```gherkin
Feature: a brief becomes a drafted page spec

  @verify=W1.3
  Scenario: a brief and its assets draft a page spec
    Given a tenant brief and supplied copy and images
    When authoring runs
    Then a drafted page spec names its sections, copy and media references
    And every generated element cites the brief or a source asset
    And nothing is published before review
```

### W1-D3 — The review gate and versioning

A drafted or changed page spec is approved before publication; a change is a new version; an actor
cannot approve its own draft.

```gherkin
Feature: a content change is reviewed and versioned

  @verify=W1.4
  Scenario: an unreviewed page spec cannot publish
    Given a drafted page spec
    When publication is requested before approval
    Then the publish is refused and no content reaches the harness

  @verify=W1.5
  Scenario: the author cannot approve its own page spec
    Given the principal that drafted a page spec
    When it decides the review
    Then the decision is refused

  @verify=W1.6
  Scenario: a change is a new version
    Given a published page spec
    When its content changes and is re-approved
    Then a new version supersedes the old and the published history is retained
```

### W1-D4 — Publication into the shared harness

A reviewed page spec publishes through one seam the harness consumes; tenant/domain mapping is
applied; republishing needs no harness change.

```gherkin
Feature: reviewed content publishes into the harness

  @verify=W1.7
  Scenario: a reviewed page spec publishes
    Given a reviewed page spec for a mapped domain
    When it is published
    Then the harness receives the versioned content
    And the harness serves it for that domain

  @verify=W1.8
  Scenario: republishing needs no harness change
    Given an already-served page
    When a new approved version is published
    Then the harness serves the new version
    And no harness code, routing or hosting change is required
```

## Data model

No new table is claimed at inception. The page spec and the site inventory are conveyor documents
(versioned, tenant-scoped) until a measured need for a typed store is shown; any such table is a
build-time decision recorded in `docs/plans/inception/W1/02-architecture-design.md`, with its own
migration and RLS. No table name is asserted here.

## Actions

Reuse the existing families, whose names resolve in `docs/design/data/actions.json`:

- **Authoring and analysis:** `produce.brief`, `produce.asset`, `produce.deliver`, `produce.redesign`;
  `analyse.site`, `analyse.content`, `analyse.app`; `webdesign.redesign`, `webdesign.refine`.
- **Media:** `media.render_html`, `media.generate_image`, `media.generate_svg`, and the `media.*` family.
- **Documents:** `documents.create`, `documents.update`, `documents.publish`, `documents.revision_list`,
  `documents.revision_restore`; `documents.get`, `documents.list`.

**Built and registered actions:** `site.plan`, `site.publish`, `site.publish_page` (publishes a
reviewed legacy `site.page_spec/1` page spec into the shared harness through the one seam; a
`site.page_spec/2` content spec is refused naming `content.page_render`/`content.page_open_pr`),
`site.verify` and
`site.inventory_list` (reads the site inventory), with review through the existing `approvals.*`
primitive (`docs/design/data/actions.json`; `crates/actions/src/site/`). Live deployment and the
browser/walk verdict remain live-pending.

## Programme

| Project | Tranche | Benefit type | ADM phase / plateau | Evidence |
|---|---|---|---|---|
| W1 — Web presence | 14 | enabling | Preliminary and HLD (proposed) | SPEC_V2 §12 W1 row and `seed/programme.json` W1 (tranche 14, registered 2026-12-13 by #2450) |

W1 starts after T17 and the M1/M2 definition increment (§12). It enables the marketing, sales and
website-content benefits the product applications draw on; it does not itself realize a marketing or
sales benefit.

## Dependencies

| Relation | Dependency | Why |
|---|---|---|
| blocked-by | M1 | the marketing definition increment: the brief and content families W1 authors from |
| blocked-by | M2 | the sales/CRM contract W1 must not absorb; website content sits beside it |
| blocked-by | T17 | the tenant asset authoring lifecycle and its review gate, reused rather than rebuilt |
| related | T19 | decision forums, if the review gate is convened as a meeting |
| external | the shared website harness repository | a separate repository the conveyor does not own; W1's live publication acceptance waits on it (§12) |

## Acceptance

The project gate (SPEC_V2 §12 W1, verbatim): "a tenant brief becomes a reviewed page spec and a
publish that the shared harness serves; a content change is versioned and gated; a site inventory
names every product application and its domain; republishing does not require a harness change."

The scenarios above (W1.1–W1.8) are the acceptance set; each carries a `@verify` id. No scenario
passes at inception — the project is a plan, and its live publication scenario waits on the external
harness.

## Not claimed

- No harness, hosting, routing, TLS or DNS implementation; the harness is a separate repository.
- No product application runtime; the conveyor absorbs none (D81).
- No CRM or lead-capture implementation.
- No video or render production (D84).
- No additional new table, action or built surface is claimed beyond the registered `site.*` actions;
  every current-state claim cites a path or action that exists today.
- No tranche authorisation: this plan does not authorise tranche 14 or any delivery unit.
