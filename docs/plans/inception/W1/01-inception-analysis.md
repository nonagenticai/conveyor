# W1 — Web presence — Inception analysis

Project: W1 — Web presence · Track: v2 · Tranche: 14 · Plan: `docs/SPEC_V2.md` §12 (W1)
Unit: inception (no delivery unit claimed) · Dependencies: M1, M2, T17, T19, external shared harness
Baseline: measured at the `issue-2450` worktree on 2026-12-13; every current-state citation is re-checked at this baseline.

- **Status:** draft
- **Version:** 1
- **Author / date:** solution-architect / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** W1 — Web presence · SPEC_V2 §0.4, §12 (W1), D82, D84
- **Rationale:** Establish what exists and what is reused for web presence: current state, build-vs-reuse decisions and the risks the architecture must answer.
- **Published document / contract:** pending (draft)
- **ADM phase / plateau:** Preliminary and HLD (proposed)
- **Entries:** current-state rows, reuse sources, build-vs-reuse decisions, risks
- **Derivation / realization / reuse / dependency:** derived from SPEC_V2 §0, §12 W1 and D82/D84; reuse sources cited below; project dependencies M1, M2, T17, T19 and the external harness
- **Links:** `docs/plans/web-presence.md`; `00-project-brief.md`; `02-architecture-design.md`

## Current state

Every row cites a path that exists at this baseline, or states the absence as measured.

**Built — website blueprints.** The produce blueprints for the website family exist:
`crates/produce/blueprints/website_review.json`, `crates/produce/blueprints/web_design.json`,
`crates/produce/blueprints/web_design_v2.json`, `crates/produce/blueprints/cro_audit.json`,
`crates/produce/blueprints/seo_audit.json`. They are the analysis/redesign surface M5C owns; they
produce documents, not a live website (D7 as amended by D82).

**Built — content analysis actions.** `docs/design/data/actions.json` registers `analyse.site`,
`analyse.content` and `analyse.app`; `webscraper.scrape_url` and `webscraper.scrape_bulk` give site
and page evidence.

**Built — produce family.** `docs/design/data/actions.json` registers `produce.brief`,
`produce.asset`, `produce.deliver`, `produce.redesign`, `produce.run` and the rest of the `produce.*`
family — a brief-to-asset-to-delivery path the page-spec authoring reuses.

**Built — media and stills.** `docs/design/data/actions.json` registers `media.render_html`,
`media.generate_image`, `media.generate_svg` and the `media.*` family — enough to render a mockup or a
page still without a deployment.

**Built — document authoring and versioning.** `docs/design/data/actions.json` registers
`documents.create`, `documents.update`, `documents.publish`, `documents.revision_get`,
`documents.revision_list` and `documents.revision_restore`; the document store is
`crates/store/src/document.rs`. A page spec can be authored and versioned as a document today.

**Built — web design actions.** `docs/design/data/actions.json` registers `webdesign.redesign` and
`webdesign.refine`.

**Absent — a page spec as a typed content object.** No page-spec action is registered in
`docs/design/data/actions.json`, and no page-spec table is claimed by this analysis.

**Absent — a publish seam into the shared website harness.** No `site.*`, `harness.*` or `web.*`
publish action is registered. `documents.publish` publishes a conveyor document; it does not hand
content to the harness. The seam is W1's to design and build.

**Absent — a site inventory.** No action lists the product applications and their domains.

**Estate, outside this repository — A2UI site-studio authoring.** The estate carries an A2UI
site-studio authoring capability in the shared harness. Measured in this repository, `a2ui` appears
only in `docs/design/game.html` and `docs/blog/fixtures/homepage/build.py`; there is no site-studio
producer under `crates/` or `apps/` here. W1 consumes the harness's authoring output, it does not
reimplement it.

## Reuse sources

| Source | Kind | Analysis question |
|---|---|---|
| `crates/produce/blueprints/` | repo | which website phases exist, and do they produce documents only? |
| `docs/design/data/actions.json` (`analyse.*`, `produce.*`, `media.*`, `documents.*`, `webdesign.*`) | repo | which authoring, analysis and document actions already exist, and which must not be duplicated? |
| `crates/actions/src/documents/`, `crates/store/src/document.rs` | repo | can the page spec be a versioned document, or does it need a typed store? |
| `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md` | repo | where does review/redesign stop and content publication begin (D82)? |
| `docs/SPEC_V2.md` §0, §12 W1, D82, D84 | repo | the gate, the harness boundary and the deferred video/render scope |
| the shared website harness repository | estate (external) | what the harness consumes, and what its site-studio already authors |

## Build vs reuse

| Candidate | Decision | Boundary / constraint |
|---|---|---|
| Page spec | reuse `documents.create`/`documents.update`; build a proposed typed wrapper only if a measured need appears | stored as a versioned conveyor document first; no table name asserted at inception |
| Authoring from a brief | reuse `produce.brief`, `produce.asset`, `analyse.site`, `analyse.content` | no second brief/authoring path |
| Media for a mockup/still | reuse `media.render_html`, `media.generate_image` | no render pipeline built here |
| Review gate | reuse the approval primitive (and T17's review lifecycle) | self-approval refused; one review record per version |
| Publication into the harness | build one seam: proposed `site.publish` | the harness consumes the content; W1 never changes the harness |
| Site inventory | build a read: proposed `site.inventory_list` | lists product applications and domains from configured mapping |
| Tenant/domain mapping | reuse tenant configuration; no new decision store | a domain maps to one product application |
| Harness implementation | reuse — external | never rebuilt, never modified by this project |

## Risks

| Risk | What breaks | Check |
|---|---|---|
| Harness coupling | W1 reimplements rendering/hosting and duplicates the harness | every change names the harness seam; a content change requiring a harness change is refused as out of scope |
| Page spec drift | a document spec and a future typed store diverge | one owning representation per version; a typed store is a measured build decision, not a speculative table |
| Unreviewed publication | a draft or an author's own draft reaches the harness | review gate refuses unapproved and self-approved publication (scenarios W1.4, W1.5) |
| Domain mis-mapping | content publishes to the wrong product application domain | the inventory reports an unmapped domain; publication requires a mapped tenant/domain |
| Runtime absorption | W1 starts owning a product runtime or the conversation runtime | the boundary names the harness and runtimes as external (D81, D82) |
| Scope creep into video/render | video or render production enters on "all multimedia" | D84 fixes the set to text/documents, stills, audio and website content |
| Dangling dependency | T17 or M1/M2 absent, so authoring or review has no substrate | dependencies recorded; a missing dependency refuses `not ready`, never degrades |
| Harness unreachable at acceptance | live publication cannot be proven | the live acceptance is marked waiting on the external harness (§12); documents-only scenarios prove the rest |
| Private-detail leak | a private repository or internal hostname reaches a published document | publication scan before publishing; this analysis names no private repository slug or internal host |
