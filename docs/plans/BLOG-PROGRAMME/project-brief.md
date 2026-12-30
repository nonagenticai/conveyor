---
document: BLOG-PROGRAMME/project-brief
version: 1
status: draft
project: BLOG-PROGRAMME
category: project-brief
owner: business-analyst
reviewer: SRO
review_date: 2027-01-15
artifact_kind: project-brief
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Project brief

## Outcome

The estate's websites run one conveyor-native blog production seam: a commissioned backlog row
becomes one governed article project and one work package, research becomes a validated typed
dossier, authoring diverges and converges, a fresh reviewer certifies, publication produces the
website's article HTML and social card through a pull request, and post-publication retrieval is
proven. One article is one project; every step is a registered action, a named workflow or a typed
evidence row; no step is a private script or an external CMS.

## Business problem

The live project row (`development_projects` `01a24d28-ff17-713e-9270-5e00b83ee86a`, key `BLOG-PROGRAMME`, status `active`,
version 7 on 2026-12-30, tranche 0, ADM phase g) records the problem
statement: blog articles are produced by a chain of Claude Code agents with no run state, no
evidence ledger and no measured process. Its desired outcome: each article runs as a governed
conveyor project — researched, authored, reviewed, published as one PR and verified on the merge
SHA.

## Boundary

Capability-level delivery of **C-10 Marketing**; the project owns the application service
**AS-32 Blog** (`docs/plans/architecture/services/AS-32-blog.md`), its 38 `blog.*` actions, the
five typed evidence tables (`migrations/0167_blog_evidence.sql`: `blog_claim`, `blog_artefact`,
`blog_open_question`, `blog_article_evidence`, `blog_review`) and the three workflows
`blog.research`, `blog.divergent_authoring` and `blog.review`
(`seed/processes/workflows/catalogue.yaml`).

**Out:** the websites' site build, theme, hosting and deployment (the publish target is the
estate website repository, by role); ownership of the backlog, source, taxonomy, research-question
and role registers; any CMS; any runtime dependency on the owner's private development fleet;
marketing campaigns (M4) and media generation (M5A).

## Scope

**In (live WBS, 18 nodes all open on 2026-12-30).** Eleven nodes came first: nine phase nodes (`01a24d28-ff82-7395-84dc-77a7c3ecb91b`
preliminary, `01a24d28-ffb5-7f41-b558-931cb3615267` a, `01a24d28-ffe9-7284-9e8f-a36dd2a11782` b,
`01a24d29-001f-798b-a559-237b13ff5a88` c, `01a24d29-0059-73a5-88a8-4018f5fdedb5` d,
`01a24d29-008d-7050-a138-95a7bc744e7b` e, `01a24d29-00c1-7c8b-a7bb-e585e587ff13` f,
`01a24d29-00f5-789f-b662-9457d40948c2` g, `01a24d29-0128-77fc-b07f-8c2b170a1e64` h) and two
milestones (`01a27f48-3792-70b7-8c98-6ec35955ff0b` Wave B — Content & web publishing,
`01a27f48-7cf9-7cf5-8532-f964b35ee831` Wave D — Pull demand generation). The other seven
are the live copies of the A3 nodes below: two phases, four work packages and the deliverable.

**A3 re-baseline scope (ids of the plan nodes; tranche 0, requirements CON-01, RQ-08, RQ-13):** phases
8556dd3c-7b5c-5bf1-9112-320eb2d5b799 (Architecture and contract) and 24afc130-b5d9-5473-adec-eb147cfe3cb1 (Delivery and closure); work packages `14dd8deb-0164-57fe-9386-81ba4cd792a3` (anchor #3879), `e2bf70f1-0b45-55ea-8d0b-d5a8a4d5dd3f` (#3880),
`f1c8094c-a9c8-5220-86ba-12cfd4d057eb` (#3881) and `15a7ec2d-ac73-5925-bc0b-34ef82b96281` (#3882); deliverable `a84b6841-10c7-5f67-81c2-cefe3840fe26`
carrying the 18 declared outputs.

## Stakeholders

The blog programme owner (editorial accountability), the Architecture Board and programme
architect (ADM phase g / plateau hld), the programme manager and PMO lead (WBS, baseline,
registers, change control), the business analyst (brief, stories, acceptance criteria), the
delivery sessions for the four work packages, and the SRO (closure).

## What this draft does not assert

No work-package acceptance, no closure gate and no published article. On 2026-12-30 the live record has
approved baselines, a live delivery contract (`01a2c215-667b-75b1-a38b-5fe53f47ab32`) and one Phase-G
review, all of 2026-12-29; the `statement_of_intent` contract
(`01a2b65a-f579-7d31-a18e-c11e47c4026d`, version 1, phase g) is an unapproved draft. This brief is draft
version 1; its review by the SRO is to record.
