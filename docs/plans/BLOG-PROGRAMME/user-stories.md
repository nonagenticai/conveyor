---
document: BLOG-PROGRAMME/user-stories
version: 1
status: draft
project: BLOG-PROGRAMME
category: user-stories
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
artifact_kind: user-stories
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — User stories

## Project story

As a **blog editor (the BLOG-PROGRAMME accountable seat)**, I want **a commissioned blog row to
run through research, review, render and one-PR publication with retrieval verification**, so that
**an article is a receipted, citation-checked artefact published through one governed pull
request**.

## Work-package stories

### WP0 — architecture contract and scope baseline (#3879)

As a **programme architect**, I want the blog programme's architecture contract and scope baseline
recorded against its capability and requirements, so that the four T0 work packages have one
bounded, approved baseline.

### WP1 — video/render deferred (CON-01, #3880)

As a **programme owner**, I want the blog programme's project brief to record that video and
render production is deferred to its owning row, so that the blog seam stays bounded to the
article production path and no video renderer is duplicated.

### WP2 — every model call ledgered and budgeted (RQ-08, #3881)

As a **programme manager**, I want every model call made by the blog production seam recorded in a
ledger and bounded by a budget, so that model spend on the blog is measurable and capped.

### WP3 — campaign is a regular MSP programme with SAFe projects (RQ-13, #3882)

As a **programme manager**, I want the blog campaign governed as a regular MSP programme with SAFe
projects, so that its work is planned, measured and reported on the same programme record as every
other project.

## Acceptance

The seven scenarios in `docs/plans/BLOG-PROGRAMME/acceptance-criteria.md` cover the stories only in part.
svc-32.1 to svc-32.4 test parts of the project story: brief, render, one-PR publication and the refusal
of retrieval verification for an unmerged pull request. BLOG-PROGRAMME.1 to .3 audit committed records.
No scenario tests WP1 (CON-01), WP2 (RQ-08) or WP3 (RQ-13); the manifest lists them as open gaps.
