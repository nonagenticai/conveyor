---
document: CONTENT/project-brief
version: 1
status: draft
project: CONTENT
category: project-brief
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
artifact_kind: project-brief
phase: a
plateau: psa
---

# CONTENT — Content production — Project brief

## Outcome

A tenant's content brief becomes a reviewed, evidence-backed, channel-neutral content package
that passes deterministic checks and browser QA and is delivered through one governed path to the
channel adapter it targets — website and landing pages through a repo-native adapter beside W1's
kept harness seam, blog articles through the unchanged BLOG-PROGRAMME seam, newsletter issues
through an approval-gated send composed from `email.send`, video inputs as a hand-off pack to the
video studio, and stills/audio/decks through the shared figure/asset plan.

## Business problem

The live project row (`development_projects` `01a289d0-b16c-77b5-adc0-faad7e8b5ead`, key `CONTENT`, status `active`,
version 3 on 2026-12-30, tranche 0, ADM phase a) records the gate: a tenant brief becomes a reviewed, evidence-backed, channel-neutral content package that passes deterministic checks and browser QA and is delivered through one governed path to its channel adapter.
W1, BLOG-PROGRAMME, M4 and the merqi content rows each touch the content path only in part; one
governed core serves every channel without forking or duplicating any existing row.

## Boundary

Capability-level delivery of **C-12 Content production**; the project owns no application-service,
component, interface or data subject. In scope: the shared channel-neutral core — the content
spec extending W1's `site.page_spec/1` to `/2` with legacy `/1` accepted, the content brief, the
evidence ledger with pinned sources and `supersedes` corrections, benchmark and leaderboard
normalisation, the figure/asset plan, deterministic checks, browser QA report and gate, the
sandboxed build/verify runner, the git delivery lane, fresh-agent roles, the seeded workflow and
card type, the workbench UI and the end-to-end proof, plus the website, blog, newsletter,
video-input and other-multimedia channel adapters.

**Out:** the `websites` repository renderer, any homepage build-contract change, the shared
harness, hosting or cluster edit; a rewrite of the blog programme; a generic template engine, CMS
or raw HTML authoring; auto-merge, auto-send or auto-publish; official leaderboard rank;
translation generation; video rendering (M5V owns it under merqi D11); local compiling Cargo.

## Scope (A3 re-baseline, tranche 0)

Requirements CON-01, RQ-08; phases 412be2b6-15fc-5a9e-b0ab-660a15abe9ea and f1239628-b1cc-5057-afe0-ce8d373d3abd; work packages `95abe964-c573-5ab7-82dc-0ce7861ac834`
(anchor #3896, output `CONTENT:architecture-design`), `ca41a0f6-a36f-5175-b795-5b0462f8a493` (#3897, output
`CONTENT:project-brief`), `0fffd312-8f43-57a7-803b-d28da9d4a8e7` (#3898, output `CONTENT:inception-analysis`);
deliverable `724327ce-b3e2-56ed-83fc-be2c8f937d8f` carrying the 18 declared outputs.

## Stakeholders

The tenant content owner, the solution architect and Architecture Board (ADM phase a / plateau
psa), the programme manager and PMO lead, the business analyst, the delivery sessions for the
three T0 work packages, the channel owners (W1, BLOG-PROGRAMME, M4, M5A, M5T, M5V, M8) and the
SRO (closure).

## What this draft does not assert

No work-package acceptance, no closure gate and no delivered content package. On 2026-12-30 the live
record has approved baselines, four approved mandatory artefacts, a live delivery contract
(`01a2c217-0120-7c92-8c8e-53ac0431f225`) and one Phase-G review, all of 2026-12-29; the
`statement_of_architecture_work` contract (`01a2b65b-43b6-71bf-8f16-218c7c3abf33`) is an unapproved
draft. This brief is draft version 1; its review by the SRO is to record.
