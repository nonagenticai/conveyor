---
document: BLOG-PROGRAMME/architecture-design
version: 1
status: draft
project: BLOG-PROGRAMME
category: architecture-design
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: architecture-design
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Architecture design

## Architecture contract

The architecture contract is a draft, unapproved `statement_of_intent`
`01a2b65a-f579-7d31-a18e-c11e47c4026d`, version 1, phase g, title "Architecture
contract — BLOG-PROGRAMME Blog programme", created 2026-12-27. The separate delivery contract
`01a2c215-667b-75b1-a38b-5fe53f47ab32` is live, approved on 2026-12-29 (read 2026-12-30).
The A3 plan's compliance gate names the mandatory artefact `compliance_review` at phase g.

## Target design

1. **Commission → claim:** `blog.commission_check`, `blog.start`, `blog.claim_map`,
   `blog.claims_query`, `blog.rq` turn a commissioned register row into one project, card, brief
   document and run; a second claim of the same subject is refused, not duplicated.
2. **Research → dossier:** `blog.research_plan`, `blog.research_compose`, `blog.dossier_slice`,
   `blog.dossier_merge`, `blog.dossier_export`, `blog.dossier_validate` produce a validated typed
   dossier; a typed unavailable is an open question, never a substitute source.
3. **Authoring → contract → checks:** `blog.beat_slices`, `blog.framings_plan`,
   `blog.cores_compose`, `blog.contract_build`, `blog.contract_check`, `blog.check_shape`,
   `blog.check`, `blog.index_check`, `blog.split_refuse` outline, contract and check the article.
4. **Render:** `blog.render` and `blog.og_render` emit the website article HTML (one section per
   beat in fixed order) and its Open Graph card; an unregistered citation is refused with
   `citation_unregistered`.
5. **Review:** `blog.review_plan`, `blog.review_target`, `blog.review_converge`, `blog.review_fix`,
   `blog.review_certify`, `blog.review_recheck`, `blog.check_merge_plan` converge one fresh
   verifier per unresolved sentence; the reviewer never edits the article.
6. **Publish → retrieval:** `blog.publish`, `blog.pr_status`, `blog.verify_start`,
   `blog.verify_retrieval` open exactly one branch, one commit and one pull request (never a
   merge; DCO sign-off by the transport identity), adopt a second publication of the same
   snapshot, and verify retrieval only at the merge SHA (`409 pr_not_merged` for an unmerged PR).

## Data and evidence

The five typed evidence tables (`blog_claim`, `blog_artefact`, `blog_open_question`,
`blog_article_evidence`, `blog_review`) are the gate's authoritative rows. The model-backed
register is `docs/architecture/blog-programme/manifest.json` (8 models, 11 artefacts, 5
processes).

## Decisions and boundaries

- Reuse the existing `blog.*` family and three workflows unchanged; the content contract is
  `B09-content-contract.md`.
- Publish through the website repository's one-PR path; the conveyor never owns the site build,
  theme, hosting or deployment.
- The programme's four T0 work packages are the architecture contract and scope baseline (#3879),
  video/render deferred (CON-01, #3880), every model call ledgered and budgeted (RQ-08, #3881),
  and campaign as a regular MSP programme with SAFe projects (RQ-13, #3882).
