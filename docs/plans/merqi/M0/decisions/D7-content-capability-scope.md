---
document: merqi/M0-decisions/D7-content-capability-scope
version: 1
status: draft
project: M0
category: decision
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# D7 — Content creation and analysis: v1 capability scope

> Superseded in part by D10 (2026-12-06): video/render is in v1; the website review/redesign tools are in the first delivery. Superseded in part by D11 (2026-12-07) for the video editing studio. The remainder of this record stands; it is superseded in part by D10 and D11 only as to those points.

## Context

D2 fixed the w2v scope as tools plus database-resident procedures, and treated the production
layer as `produce.still`, `produce.render` and `produce.qc` against the sixteen blueprints. The
measured state is narrower and more specific: `produce.script` and `produce.speech` exist;
`produce.still`, `produce.render` and `produce.qc` are absent; the sixteen blueprints name several
unresolved phases (`produce.brief`, `produce.asset`, `produce.storyboard`, `produce.speech`,
`produce.redesign`, `produce.deliver`); `analyse.content` is registered; and the website family
(`website_review`, `web_design`, `web_design_v2`, `cro_audit`, `seo_audit`) encodes a review and
redesign capability.

On 2026-12-04 the owner answered a content-and-analysis interview. The answers fix what "all the
content analysis and content creation abilities" means for this increment. They are recorded here
because the M5 brief's video-inclusive acceptance and the single-project shape no longer match.

## Decision

**Decided by the owner, 2026-12-04.**

1. **Content creation in v1** covers text and documents, still images, audio/voice, and website
   analysis/review and redesign. **Video/render was out of v1 when D7 was decided**: the owner did
   not select it, `produce.render` was absent, and the video blueprints' render phases were an
   honest not-yet-live gate, never an acceptance claim. Superseded in part by D10 (2026-12-06, see
   the banner): video/render is in v1, and `produce.render` is deferred to M5V (#1749) under
   CR-M5T-004.
2. **Content analysis in v1** covers all three domains: production QC, campaign performance, and
   audience/market research.
3. **Outputs are conveyor documents only.** Conveyor stores the artefact; a human publishes it
   externally. No channel integration or external publishing is in v1.
4. **Website work delivers a review report plus a redesign specification/mockup as documents.**
   It does not modify, deploy or redesign a live website.

## Consequences

- M5 cannot remain one project with one video-inclusive acceptance; D8 splits it. M5A carries text,
  stills and audio; M5B carries QC, performance and research; M5C carries website review and
  redesign.
- The old M5.1/M5.2 scenarios are not carried forward. `produce.still` moves to M5A,
  `produce.qc` to M5B, and `produce.render` becomes an explicit gate with a revisit trigger (D8).
- M7's retirement is limited to services whose v1 parity is measured; video-service retirement is
  deferred until render exists, and is never claimed.
- M2 designs the three capabilities and their document outputs; no new client surface is implied.
- A future decision may bring video/render into scope; it needs its own owner decision and does not
  inherit this one.

## Evidence

- Owner answers, 2026-12-04 interview (this session): content types = text/documents, still images,
  audio/voice, and "websites analysis / review & redesign"; analysis = QC, campaign performance,
  audience/market research; output = documents only; website = report + redesign spec.
- Measured: `crates/produce/src/manifest.rs` and `crates/produce/blueprints/` (sixteen blueprints);
  `produce.script` and `produce.speech` registered; `analyse.content` registered;
  `produce.still`, `produce.render` and `produce.qc` absent.
- The former `M0/briefs/M5-w2v-toolset.md` (removed; its single-project acceptance is superseded
  in part).

## Alternatives

- **Video/render in v1** — rejected by the owner's answer; it would keep `produce.render` and the
  seven production blueprints' render phases in the acceptance and delay the whole capability.
- **Documents-only with no website work** — rejected: the owner selected website review and
  redesign and fixed its document-only deliverable.
- **Analysis subset (QC only)** — rejected: all three analysis domains are in scope.

## Links

- `D2-w2v-scope.md` (the tool and procedure decision this scopes)
- `D8-three-content-projects.md` (the delivery split)
- `D9-autonomous-content-and-budget.md` (the operating control)
- `../briefs/M5A-content-creation.md`, `../briefs/M5B-content-analysis.md`,
  `../briefs/M5C-website-review-redesign.md`
