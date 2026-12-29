---
document: CONTENT/architecture-design
version: 1
status: draft
project: CONTENT
category: architecture-design
owner: solution-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: architecture-design
phase: a
plateau: psa
---

# CONTENT — Content production — Architecture design

## Contract state

The live record holds 0 architecture contracts for CONTENT; this design is the draft version 1 of the
statement of architecture work (`docs/plans/CONTENT/statement-of-architecture-work.md`), unapproved.
The A3 plan's compliance gate names `compliance_review` at phase g, status `pending-baseline (A4)`.

## Target design

1. **Shared content core:** `site.page_spec/2` extending W1's `/1` with typed closed blocks,
   channel/target refs and no raw HTML; `content.content_brief/1`; `content.evidence_ledger/1`
   with pinned sources (repo/ref/commit/path/sha256) and `supersedes` corrections;
   `content.architecture_audit/1`.
2. **Benchmarks and leaderboards:** normalise paired counts through the existing domain McNemar
   and paired-delta code; comparability false for self-graded, gold-scope or branch reruns;
   leaderboard snapshot with revision, CSV hash, hidden-row policy, visible median and
   `official_rank: false`.
3. **Figures and checks:** `content.figure_plan/1` records source→render sha256, renderer
   version, data refs, alt, caption and dimensions; deterministic checks gate public-safe copy,
   evidence/caveats, SEO/a11y + i18n policy, figure provenance and public repo/licence links.
4. **QA and build:** browser QA (`media.qa_page`) produces `content.qa_report/1` bound to the
   page plan sha and source commit; the sandboxed build/verify runner runs only repository-admin
   profiles with no write token and no egress default.
5. **Delivery lane:** claim a branch, commit content and build outputs with bounded non-forcing
   retry, open one non-draft PR, never merge, read status once, approval-gated merge/cleanup.
6. **Channels:** website adapter emits manifest/body/assets beside W1's unchanged
   `site.publish_page` seam; blog reused unchanged; newsletter composes `email.send` behind a
   distinct approval and server-side suppression; video-input pack hands off with no render;
   stills/audio/decks share the figure/asset plan.
7. **Orchestration and UI:** versioned prompt/checklist pack, seeded content card type and
   `content.publication` workflow, workbench UI reading through actions only, M1 deterministic
   vertical slice.

## Decisions

AD1/AD2/AD10/AD12 (contract, evidence, benchmarks), AD8, the channel boundaries and the deferred
video ruling (D11/D19) are recorded in `docs/plans/content-production.md` § Decisions.
