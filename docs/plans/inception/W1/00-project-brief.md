# W1 — Web presence — Project brief

- **Status:** draft
- **Version:** 1
- **Author / date:** solution-architect / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** W1 — Web presence · SPEC_V2 §0.4, §12 (W1), D82, D84
- **Rationale:** State the inception basis for W1: the conveyor authors, reviews and publishes website content for the product applications into a shared harness it does not own, and this brief fixes the boundary before any unit is opened.
- **Published document / contract:** pending (draft; the inception pair in this folder is unpublished)
- **ADM phase / plateau:** Preliminary and HLD (proposed)
- **Entries:** outcome, boundary, reuse sources, inception units, dependencies, acceptance, capabilities, plan
- **Derivation / realization / reuse / dependency:** derived from SPEC_V2 §0 and §12 W1, and D82/D84; realized by the W1 delivery units (none claimed at inception); reuse sources below; depends on M1, M2, T17, T19 and the external shared harness
- **Links:** `docs/SPEC_V2.md` §0, §12 (W1), §15.1 (D82, D84); `docs/plans/web-presence.md`; `01-inception-analysis.md`; `02-architecture-design.md`

## Outcome

A tenant's website brief becomes a reviewed, versioned page spec that publishes into the shared
website harness serving the product applications — the conveyor, merqi.nl, raisemytickets.com and the
w2v estate — with the harness and the product runtimes owned elsewhere. A content change is gated, a
republish needs no harness change, and a site inventory names every product application and its
domain.

## Boundary

**In:** the page spec as a typed, versioned content object; authoring from a brief using the existing
content actions; the review gate; publication into the shared harness through one seam; tenant and
domain mapping; the site inventory.

**Out:** the shared website harness and its hosting, routing, TLS and DNS; any product application
runtime (including the conversation runtime); CRM and sales procedures; video and render production
(D84). The conveyor authors and publishes content; it owns neither the harness nor the runtime (D82).

One line: **the conveyor publishes reviewed, versioned website content into the shared harness; the
harness owns scaffolding, hosting and serving.** A content change that would force a harness change is
a harness request, never a harness or cluster modification from this project.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `crates/produce/blueprints/` (`website_review`, `web_design`, `web_design_v2`, `cro_audit`, `seo_audit`) | which website phases and evidence already exist as blueprints? |
| `docs/design/data/actions.json` (`analyse.site`, `analyse.content`, `produce.*`, `media.*`, `documents.*`, `webdesign.*`) | which authoring, analysis and document actions already exist, and which must not be duplicated? |
| `crates/actions/src/documents/`, `crates/store/src/document.rs` | how is a document authored, versioned and published today, and can the page spec use it? |
| `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md` | the nearby boundary, amended by D82: review/redesign stay document-only; content publication is W1's |
| `docs/SPEC_V2.md` §12 (W1), D82, D84 | the gate, the harness boundary and the deferred video/render scope |
| the shared website harness repository (external) | what the harness consumes, so the publish seam is one contract and not a harness change |

## Inception units

1. `inception-analysis` — `01-inception-analysis.md` (draft).
2. `architecture-design` — `02-architecture-design.md` (draft).

Both are drafts; this brief and the pair are unpublished and authorise no delivery unit. The
project plan is `docs/plans/web-presence.md`.

## Dependencies

| Relation | Dependency | Why |
|---|---|---|
| blocked-by | M1 | the marketing definition increment: the brief and content families W1 authors from |
| blocked-by | M2 | the sales/CRM contract W1 must not absorb |
| blocked-by | T17 | the tenant asset authoring lifecycle and review gate, reused |
| related | T19 | decision forums, if the review gate is convened as a meeting |
| external | the shared website harness repository | a separate repository the conveyor does not own; live publication acceptance waits on it |

## Acceptance

Project gate (SPEC_V2 §12 W1, verbatim): "a tenant brief becomes a reviewed page spec and a publish
that the shared harness serves; a content change is versioned and gated; a site inventory names every
product application and its domain; republishing does not require a harness change."

Verify: the eight scenarios (`W1.1`–`W1.8`) in `docs/plans/web-presence.md`; at inception, the drafted
analysis and design pair, no scenario yet satisfied and no live publication possible before the
external harness exists.

## Capabilities

Solution architecture, Rust delivery, web analysis, document authoring. The page spec reuses the
produce, analyse, media and documents actions; publication is one seam into the external shared
harness.

## Plan

`docs/plans/web-presence.md`; SPEC_V2 §12 W1 and §0.4. The project registers when its first delivery
unit is opened, after the tranche-14 review. This brief claims no table, action or built surface.


**Reference input:** the fleet's blog-authoring publish → dist → retrieval chain, per
[`../../reuse/fleet-reference-inputs.md`](../../reuse/fleet-reference-inputs.md) §2.
