---
document: CONTENT/architecture-analysis
version: 1
status: draft
project: CONTENT
category: architecture-analysis
owner: solution-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: architecture-analysis
phase: a
plateau: psa
---

# CONTENT — Content production — Architecture analysis

## Capability and boundary

The project delivers **C-12 Content production** and owns no application-service, component, interface
or data subject; it composes existing actions, documents and channel surfaces. The A3 plan records
the architecture contract at ADM phase `a`, plateau `psa` with mandatory
artefacts `driver_goal_objective`, `requirements_catalog`, `solution_concept` and
`stakeholder_map`, and a compliance gate at phase g (status `pending-baseline (A4)`).

## Requirements (plan R1–R20)

| Group | Requirements |
|---|---|
| Content contract and evidence | R1 content spec `/2` with legacy `/1`; R2 `content.content_brief/1`; R3 `content.evidence_ledger/1`; R4 `supersedes` corrections; R5 benchmark normalisation; R6 leaderboard snapshot with `official_rank: false` |
| Figures, checks, QA, build | R7 `content.figure_plan/1` provenance; R8 deterministic checks; R9 browser QA `content.qa_report/1`; R10 sandboxed build/verify |
| Delivery and channels | R11 git delivery lane (one PR, never merge); R14 website adapter beside W1's seam; R15 blog programme reused unchanged; R16 newsletter approval-gated send; R17 video-input pack; R18 stills/audio/decks share the figure/asset plan |
| Roles, UI, proof, registration | R12 fresh-agent roles and prompt/checklist pack; R13 seeded card type, workflow and workbench UI; R19 CONTENT row registered; R20 M1 deterministic vertical slice |

## Architecture elements

- **Documents and actions:** the content spec, brief, evidence ledger, figure plan, QA report
  and benchmark records live in the document store and the `content.*` action family.
- **Model-backed register:** `docs/architecture/content/manifest.json` (8 models, 11 artefacts,
  4 BPMN processes `content-page-production`, `content-review-correction`,
  `content-newsletter-issue`, `content-video-input-pack`).
- **Channels:** website adapter (repo-native, manifest/body/assets), blog (unchanged), newsletter
  (`email.send`, `email_suppression`, M4 consent), video-input pack (hand-off to M5V, no render),
  other multimedia (shared asset plan; deck theme/export stays with #2742).

## Constraints

- Channel specifics remain on W1, BLOG-PROGRAMME, M5A, M5T, M5V, M4 and M8; no umbrella merqi
  row exists; open issues are adopted or referenced, not duplicated.
- No raw HTML authoring, no auto-send, no auto-merge, no official leaderboard rank, no video
  rendering (M5V owns it under merqi D11).
