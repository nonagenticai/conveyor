# W1 — Web presence — Architecture design

Project: W1 — Web presence · Track: v2 · Tranche: 14 · Plan: `docs/SPEC_V2.md` §12 (W1)
Unit: inception (no delivery unit claimed) · Dependencies: M1, M2, T17, T19, external shared harness
Baseline: measured at the `issue-2450` worktree on 2026-12-13; every current-state citation is re-checked at this baseline.

- **Status:** draft
- **Version:** 1
- **Author / date:** solution-architect / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** W1 — Web presence · SPEC_V2 §0.4, §12 (W1), D82, D84
- **Rationale:** Define the to-be architecture for web presence: the page spec, authoring, the review gate, publication into the shared harness, tenant/domain mapping and the site inventory; and fix what W1 does not own.
- **Published document / contract:** pending (draft)
- **ADM phase / plateau:** Preliminary and HLD (proposed)
- **Entries:** context and boundary; aggregate/table/action rows; decisions; acceptance scenarios; PSA set
- **Derivation / realization / reuse / dependency:** derived from SPEC_V2 §0, §12 W1 and D82/D84; reuse sources cited below; project dependencies M1, M2, T17, T19 and the external harness
- **Links:** `docs/plans/web-presence.md`; `00-project-brief.md`; `01-inception-analysis.md`

## Context and boundary

W1 turns a tenant's website brief into a reviewed, versioned page spec and publishes that content into
the shared website harness that serves the product applications — the conveyor, merqi.nl,
raisemytickets.com and the w2v estate. It sits downstream of M1 and M2 (the marketing/sales definition
increment), reuses T17's authoring lifecycle and review gate, and may convene its review through T19's
decision forums.

It does **not** own the shared website harness (scaffolding, routing, hosting, TLS, DNS, rendering),
any product application runtime, the conversation runtime (D81), CRM or sales procedures, or video and
render production (D84). The one contract with the harness is a **publish seam**: the conveyor emits a
reviewed, versioned page spec the harness can serve, and the harness decides how it renders and hosts.
A content change that would force a harness change is a harness request, never a modification of the
harness or the cluster from this project.

## Aggregates, tables and actions

No new table is claimed at inception. The page spec and the site inventory are conveyor documents; a
typed store is a measured build decision, not a speculative table. Every existing action name below
resolves in `docs/design/data/actions.json`; a proposed action is marked `(proposed)`.

| Aggregate | Store | Invariant | Actions and events |
|---|---|---|---|
| Page spec | conveyor document (`documents.*`; `crates/store/src/document.rs`), no new table claimed | one version per approved change; sections, copy, media refs, locale and tenant/domain binding; never mutates a published version | reuse `documents.create`, `documents.update`, `documents.publish`, `documents.revision_*`; `web_page_spec.drafted` (proposed) |
| Authoring from a brief | no store; composes existing actions | every generated element cites the brief or a supplied source | reuse `produce.brief`, `produce.asset`, `analyse.site`, `analyse.content`, `webdesign.redesign`, `media.render_html`, `media.generate_image` |
| Review gate | reuse the approval primitive (`approvals.*`); optionally T19 meetings | one review record per version; the author cannot approve its own version | reuse `approvals.request`, `approvals.decide`; `web_page_spec.reviewed` (proposed) |
| Publication seam | no table; one action to the harness | a reviewed version publishes; an unreviewed or self-approved version is refused; no harness change | `site.publish_page` (proposed); `web_page_spec.published` (proposed) |
| Tenant/domain mapping | tenant configuration; no new decision store | a domain maps to exactly one product application | reused configuration reads; `site.inventory_list` (proposed) reads the mapping |
| Site inventory | a read over the configuration and the tenant's sites; no new table claimed | names every product application and its domain; reports an unmapped application | `site.inventory_list` (proposed) |

Proposed actions (`site.publish_page`, `site.inventory_list`) are declared and registered only when a
delivery unit builds them; none is present in `docs/design/data/actions.json` at this baseline. The
refusal set (proposed, 409): `page_spec_not_reviewed`, `page_spec_self_approved`,
`domain_not_mapped`, `harness_unavailable`.

## Decisions

**D1 — the page spec is a versioned document first.** Alternative: a new typed table now. Consequence:
no speculative aggregate; the existing document store carries versioning and RLS, and a typed store is
added only when a measured need (query or referential integrity) appears. A table name is not asserted
at inception.

**D2 — authoring reuses the produce/analyse/media families.** Alternative: a second brief-to-page
pipeline. Consequence: one brief-to-asset path; the page spec composes the existing actions rather than
duplicating them.

**D3 — one publish seam, owned by W1, consumed by the harness.** Alternative: W1 renders and hosts its
own pages. Consequence: the harness keeps scaffolding and hosting; the conveyor stays content-only; a
harness change is never a W1 change.

**D4 — the review gate reuses the approval primitive (and T17's lifecycle).** Alternative: a bespoke
page-spec approval. Consequence: one record per version, `self_approval` refused, and the T19 meeting
route is available without a second decision store.

**D5 — tenant/domain mapping is configuration, not a decision store.** Alternative: a new mapping
table. Consequence: a domain maps to one product application through configuration; publication
refuses an unmapped domain.

**D6 — the inventory is a read.** Alternative: an authored inventory document that drifts. Consequence:
the inventory derives from configuration and the tenant's sites, so it reports reality and flags an
unmapped application.

**D7 — first wave is documents-only until the external harness exists.** Alternative: block the project
on the harness. Consequence: W1.1–W1.6 are provable as documents and review; W1.7–W1.8 (live publish
and republish) wait on the external harness, as §12 records.

## Acceptance

Gate (SPEC_V2 §12 W1, verbatim): "a tenant brief becomes a reviewed page spec and a publish that the
shared harness serves; a content change is versioned and gated; a site inventory names every product
application and its domain; republishing does not require a harness change."

**Scenario W1.1 — a page spec records its tenant, domain and sections.** Given a tenant with a mapped
domain; when a page spec is created; then it names its tenant, domain, locale and ordered sections and
is stored and versioned as a conveyor document. Verify: a `documents.*` versioning test (to create in
the W1 delivery unit).

**Scenario W1.2 — the inventory names every product application and its domain.** Given the product
applications; when `site.inventory_list` (proposed) runs; then every application and its domain is
named and an application with no domain is reported unmapped. Verify: the inventory read test (to
create).

**Scenario W1.3 — a brief and its assets draft a page spec.** Given a tenant brief and supplied assets;
when authoring runs; then a drafted spec names its sections, copy and media references, cites its
sources and publishes nothing before review. Verify: the authoring test (to create).

**Scenario W1.4 — an unreviewed page spec cannot publish.** Given a drafted spec; when publication is
requested before approval; then it is refused and no content reaches the harness. Verify: the refusal
test (to create); refusal `page_spec_not_reviewed`.

**Scenario W1.5 — the author cannot approve its own page spec.** Given the principal that drafted a
version; when it decides the review; then the decision is refused. Verify: the self-approval refusal
test (to create); reuses the approval primitive's `self_approval` rule.

**Scenario W1.6 — a change is a new version.** Given a published spec; when its content changes and is
re-approved; then a new version supersedes the old and the published history is retained. Verify: the
versioning test (to create).

**Scenario W1.7 — a reviewed page spec publishes.** Given a reviewed spec for a mapped domain; when
`site.publish_page` (proposed) runs; then the harness receives the versioned content and serves it for that
domain. Verify: the live publish test (to create; waits on the external harness).

**Scenario W1.8 — republishing needs no harness change.** Given an already-served page; when a new
approved version is published; then the harness serves the new version and no harness code, routing or
hosting change is required. Verify: the republish test (to create; waits on the external harness).

## Architecture artefacts

PSA set at inception (P# from SPEC_V2 §3; template per §8.1). Common metadata: owner — W1; reviewer —
the SRO, review date 2027-01-15; version 1; related project W1; published document — pending; links —
derivation from SPEC_V2 §0, §12 W1, D82/D84.

**Principles applied.** AP-11 one record per fact; AP-01 rule → laya → generation → human; AP-02 no transition
without an action; AP-03 no self-approval; AP-07 fail closed; AP-09 no speculative aggregates; AP-10 tenant
policy over code.

**Requirements catalogue — purpose: bind each element to its contract; scope: W1.**

| uid | Requirement | Source |
|---|---|---|
| R1 | A tenant brief becomes a reviewed page spec published into the shared harness | §12 W1 gate |
| R2 | A content change is versioned and gated; the author cannot approve its own version | §12 W1 gate; AP-03 |
| R3 | The site inventory names every product application and its domain | §12 W1 gate |
| R4 | Republishing does not require a harness change | §12 W1 gate; D82 |
| R5 | The conveyor owns neither the harness nor any product runtime | §0.4, D81, D82 |
| R6 | Video and render production stay out | D84 |
| R7 | One record per fact; no speculative table | AP-11, AP-09 |
| R8 | Publication fails closed: unreviewed, self-approved or unmapped is refused | AP-07 |

**Stakeholder map (matrix; axes: stakeholder × concern) — purpose: who holds which duty.**

| Stakeholder | Publish authority | Review obligation | Tenancy | Audit evidence |
|---|---|---|---|---|
| tenant administrator | grants publish rights | approves page specs | own tenant | approval rows |
| content author (job) | none | drafts, cannot approve | own tenant | run trace, document revisions |
| reviewer / approver | the only publisher | decides each version | own tenant | approval row |
| shared harness owner | none in W1 | owns scaffolding and hosting | n/a | the publish seam contract |
| platform operator | none | none | cross-tenant by role, audited | `audit_event` |

**Driver/goal/objective catalogue — purpose: why W1 exists; scope: first wave.**

| uid | Type | Statement |
|---|---|---|
| DR1 | driver | Website content for the product applications is authored and published outside a governed conveyor path |
| G1 | goal | A tenant publishes website content from a brief through a reviewed, versioned path |
| O1 | objective | A brief becomes a reviewed page spec published into the shared harness |
| O2 | objective | A content change is versioned and gated; republishing needs no harness change |
| O3 | objective | A site inventory names every product application and its domain |

**Solution concept (diagram; viewpoint: delivery lead; question "how does a brief become served
content without the conveyor owning the site?").** The brief composes the existing produce/analyse/
media actions into a page spec stored as a versioned document; the approval primitive gates each
version; an approved version publishes through the single `site.publish_page` seam into the shared harness,
which serves it; a configuration-derived inventory maps tenants and domains. Links: derivation →
R1–R8; realisation → D1–D7.
