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

Read on 2026-12-30, the live record holds two contracts for CONTENT: the draft, unapproved
`statement_of_architecture_work` `01a2b65b-43b6-71bf-8f16-218c7c3abf33`, and the delivery contract
`01a2c217-0120-7c92-8c8e-53ac0431f225`, live and approved on 2026-12-29. The repository text of the
statement is `docs/plans/CONTENT/statement-of-architecture-work.md`, draft version 1.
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

The decisions are D1–D21 in `docs/plans/content-production.md`: D1, D2 and D17 on the content
contract, D8, D12 and D13 on benchmarks and evidence, D15, D16 and D18 on ownership and channels, and
D19 on video. The owner decided on 2026-12-30 that M5V makes videos; the D19 design, in which CONTENT
does not render, stays in place (`docs/plans/architecture/owner-decisions-2026-12-30-m5v-video.md`).
