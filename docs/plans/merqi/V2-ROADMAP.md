---
document: merqi/V2-ROADMAP
version: 1
status: active
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
category: programme-plan
---

# merqi v2 — studio roadmap (merqi v2 + w2v + blog + web + agent/CRM)

## Vision

merqi v2 is **usable for strategy and marketing** — for **conveyor itself first (tenant A)**, then
for **commonpractice (tenant C)** and the other client tenants — with pull-based marketing as
described on merqi.nl: study the target, build a relevant hyper-personal asset, place it where the
target already spends time; consent at capture, no bought lists, no bulk spam; diagnostics grade
the loop. **Sales is deferred** (ruling 26): V1 stops at **lead capture + qualification + a
handover record** to a manual sales process.

The whole roadmap lives on the **existing project rows** — M4, W1, BLOG-PROGRAMME, M5A, M5B, M5C,
M5T, M5V, M6, M7 and C1 — each extended with its plan link, linked GitHub issues and WBS
milestone. There is **no umbrella `MERQI-V2` row** (rulings 25 and 33). The strategy capability is
its own project row, **M8** (ruling 31), and its first delivery is the **strategy + brand set**
(ruling 35). The studio roadmap, the M8 row/plan and the M8 implementation are **one combined
lane** — one issue (#2779), one branch, one PR (ruling 34). The roadmap is **public** in the
published studio pack: rows, plan document and output, open issue numbers and paths only, visible
signed out at `conveyor.nonagentic.ai/design/` (ruling 36).

**The book is a separate product** with its own platform and its own GTM (ruling 29): the `book.*`
actions and migrations that shipped on PR #2460 stay as shipped, but the book is out of this
merqi v2 strategy/marketing roadmap and out of the studio roadmap. commonpractice remains the
second strategy subject (ruling 31) through the same capability actions.

The programme pack index is [00-INDEX.md](00-INDEX.md); the row set is
[projects-dossier.md](M0/projects-dossier.md); the strategy gap this roadmap closes is G8 in
[owner-vision-coverage.md](M0/owner-vision-coverage.md). The M8 brief and design is
[M8 strategy capability](M8/strategy-capability.md).

## Rulings 25–36

| # | ruling | consequence |
|---|---|---|
| 25 | The roadmap is rendered by **extending the existing project rows** — M4, W1, BLOG-PROGRAMME, M5A–M5C, M5T, M5V, M6, M7, C1 — with **no new umbrella `MERQI-V2` project row** | each row carries its part (plan link, linked GitHub issues, WBS nodes, status); the full roadmap is this plan document plus a published output linked from those rows and visible in `docs/design/studio.html` |
| 26 | **Sales boundary for V1: stop at lead capture + scoring/qualification + a handover record** to a manual sales process | conversational SDR, pricing/proposals/contracts and the M3 pipeline are deferred; `sales_crm` stays in the nine-domain seed but has no V1 unit |
| 27 | **First proving ground is conveyor's own GTM — tenant A (`nonagentic`)** | positioning, ICP, claims, blog + site content, lead capture/qualification and measurement for conveyor itself; client tenants (B, C) reuse the same procedures afterwards |
| 28 | The next unit after #2460 is the studio roadmap; the first new capability is the strategy domain (the G8 gap) | register the existing rows live, rebuild the roadmap plan/output and WBS, link the real issues; build strategy artefacts as governed conveyor documents/actions |
| 29 | **The book is a fully separate product** with its own platform and separate GTM | taken out of the merqi v2 strategy/marketing roadmap and U9; `book.*` on PR #2460 stays as shipped; commonpractice stays the second strategy subject |
| 30 | **Strategy comes first** | the strategy capability precedes the marketing/content-creation work already in flight (w2v flows, blog pipeline, website content) |
| 31 | The strategy capability is **its own project row M8** (track `merqi`, tranche 15) | M8 seed row, M8 plan document, first issue and WBS; first subject conveyor itself (tenant A), then commonpractice |
| 32 | The strategy capability's **first delivery includes brand identity** | positioning, ICP, personas, evidence-backed claims, messaging plus brand identity (name, voice, visuals, narrative and the Perceived Value Index candidate identity, person-approved) as governed conveyor documents, each claim citing its source |
| 33 | **Studio roadmap shape: extend the existing rows only** | ruling 25 stands — no umbrella `MERQI-V2` row; the roadmap is one plan document, a published output and each existing row extended with its plan link, linked issues and WBS milestone |
| 34 | **One lane: studio roadmap + M8 row/plan + M8 implementation** | one issue, one branch, one PR after #2460 merges; supersedes ruling 30's ordering |
| 35 | **M8 first delivery = the strategy + brand set** | positioning, ICP, personas, evidence-backed claims, messaging and brand identity (name, voice, visuals, narrative, PVI candidate) as governed documents/actions; each claim cites an approved source; a person approves claims and identity; first subject conveyor (tenant A), then commonpractice; the first pull campaign is the following wave (D) |
| 36 | **Roadmap is public** | the roadmap rows, plan document and published output are emitted in the public studio snapshot (open issue numbers and paths only, no secrets), visible signed out at `conveyor.nonagentic.ai/design/` |

## The merqi.nl motion → conveyor home map

Measured 2026-12-15: the published live pack (`docs/design/data/programme.json`, built from the
live tenant snapshot) lists **58 projects**, while `seed/programme.json` carries **70 projects**.
This lane (#2779) adds the **M8** project row, so with C2 (#2787) the seed becomes **72 projects**; after
`programmes.refresh` the live tenant lists the 14 seed-only rows plus M8 (15 rows) with their
boards. The 14 seed-only rows are `A1, ASSET, C1, M1, M3, M4, M5A, M5B, M5C, M5T, M5V, M6, M7, W1` — the
#2450-registered merqi rows are not installed in the live tenant yet, so the studio Projects page
cannot show them until `programmes.refresh` runs and the pack data is refreshed (ruling 25 / issue
#2779 P4). The motion below is the merqi.nl ten-stage pull motion; **Lead qualification +
handover** is carried as its own row (ruling 26).

| merqi.nl motion stage | conveyor home (measured actions) | state 2026-12-15 | owning row |
|---|---|---|---|
| **Strategy** — positioning, ICP, personas, claims, messaging; evidence-backed, claims approved | `strategy.set_create`, `strategy.set_get`, `strategy.claim_add`, `strategy.claim_use`, `strategy.brand_identity_set` (migration 0200, PR #2849) | **shipped — #2779 CLOSED, PR #2849 MERGED; acceptance receipt pending** | **M8** |
| **Brand** — name, voice, visuals, narrative (Perceived Value Index candidate identity) | `analyse.brand` (#2435 CLOSED), `analyse.assess`, `webdesign.*` | **shipped — strategy + brand set on #2849 (ruling 32); acceptance receipt pending** | **M8** + M5B |
| **Prospecting** — ICP → ranked evidenced accounts; discovery only | `webscraper.*`, `research.*`, `analyse.*`; M4 campaign programmes (#2454 CLOSED) | partial — #2454 CLOSED | M4 + M5B |
| **Reconnaissance** — dossier from public signals; robots.txt; no scraping/bought lists | `research.*` (`web_capture`, `media_search`/transcript, `papers_search`, `repo_read`/snapshot, `book_query`), `webscraper.*`, `analyse.site`/`analyse.content` | partial | M5B |
| **Creative & content plan** — text, stills, audio; editorial/placement plan; policy-checked | `produce.*` (brief, script, storyboard, still, qc, render, run, blueprints, deliver, deck), `decks.*`, `media.*` (20), `storyboards.*`, `narration.*`, `music.*`, `captions.*`, `blog.*` (33) | delivered: M5T #1725 CLOSED, M5V #1749 CLOSED; flow units #2477–#2484 CLOSED; blog phase 4 #2574 CLOSED (acceptance receipts pending) | M5A, BLOG-PROGRAMME, M5T/M5V |
| **Placement** — adapt to surface, time to cadence, place where they pay attention | `site.plan`/`site.publish`/`site.verify` (main's #2383/#2577 family, adopted by #2377 at `2104926af8`), `blog.publish` pipeline, `youtube.*` (credential-gated), `channels.*` | converging; the `site.*` collision was resolved on the lane | W1, BLOG-PROGRAMME |
| **Demand generation** — owned content, newsletter, lead magnets, nurture, landing pages; consent, caps, unsubscribe | `site.plan`/`site.publish` (landing), `lead.capture`, `email.send` + `email_suppression`, `conversations.*` (#2572 merged), `content.newsletter_preview`/`content.newsletter_send`, `sequence.*` (migration 0254) | capture, email, landing, newsletter and demand-sequence actions registered or built locally (WP-M4 sequences; merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending); landing pages via W1 | W1, M4, BLOG-PROGRAMME |
| **Lead qualification + handover** (ruling 26) | `lead.capture` card + `lead.qualify`/`lead.qualification_get` and `lead.handover`/`lead.handover_get`/`lead.handover_list` (`crates/actions/src/lead_handover.rs`, migration 0212) | built locally — tests `crates/actions/tests/lead_qualification_handover.rs`; live-pending | M4 |
| **Conversational SDR** | agent site channel/webchat (agent #128/#131/#132 merged — website actions, conversation export, CSP-safe widget), `conversations.*` (#2572 merged), `sdr.*` (5 actions, migration 0248) | local build-out — `sdr.*` built locally (tests/harness; live-pending); **deferred (ruling 26)** for live delivery | M4 (deferred, ruling 26) |
| **Sales** — discovery→close, proposals, pricing, contracts | M3 lead cards (#2453 CLOSED); #2719 sales surfaces CLOSED; local M3 sales pipeline (`opportunity.*`/`pipeline.*`/`company.*`/`contact.*`/`deal.*`, migration 0247), proposals/pricing/contracts (migration 0253) and pricing acceptance (migration 0260) | local build-out — sales pipeline and proposals/pricing/contracts tested locally (live-pending); **deferred (ruling 26); closure deferred to tranche 15** | M3 (seed row, deferred) |
| **Diagnostics & optimization** — grade own surfaces, name the highest-ROI fix | `analyse.site`/`analyse.content`/`analyse.app`/`analyse.assess`/`analyse.report`/`analyse.brand`, `media.analyze_video`/`media.analyze_audio`, `media.ocr`; M5C review; C1 #2458 | partial | M5B, M5C, C1 |

**Row ownership (rulings 25, 31):** the strategy capability is its own new row **M8**; no umbrella
`MERQI-V2` row exists. Autonomy substrate/console → **M6** (the autonomy-governance gap, G6);
lead capture / email / campaigns / qualification → **M4**; `site.*` → **W1**; blog →
**BLOG-PROGRAMME**; content production tools → **M5T/M5V**; content creation/analysis/website
review → **M5A/M5B/M5C**; measurement → **C1**; w2v retirement → **M7**. M3 stays a seed row marked
deferred (ruling 26).

## The waves (WBS milestones)

Each wave is a `wbs.create` milestone node on its owning project; the plan and row links are
rerendered in the studio's Plan & WBS tab from `wbs_nodes`.

- **Wave A — Foundation (landing):** #2377 with U2/U3 on **PR #2460** — the nine capability
  domains, stored autonomy ceiling and derived mode, halt, the autonomy console, three-tenant
  provisioning, `site.plan`/`site.publish`/`site.verify`, `lead.capture` and `email.send`. Owning
  rows: **M6** (autonomy substrate and console), **W1** (`site.*`), **M4** (`lead.capture` /
  `email.send` / campaigns). The `book.*` code ships with #2460 but is a **separate product**
  (ruling 29), not a merqi v2 wave.
- **Wave M8 — Strategy capability + studio roadmap (DELIVERED — #2779 CLOSED, PR #2849
  MERGED):** the combined lane (ruling 34): this roadmap document and the published roadmap output, the extended
  existing rows plus the new **M8** row, and the **strategy + brand set** (positioning, ICP,
  personas, evidence-backed claims, messaging and brand identity) as governed documents/actions
  with person approval; first subject conveyor (tenant A), then commonpractice. Owning rows:
  **M8** (with **M5B** for `analyse.brand` input, **#2435**). See
  [M8 strategy capability](M8/strategy-capability.md).
- **Wave B — Content & web publishing (for conveyor's own GTM):** land W1 (#2652 / PR #2707);
  land the blog pipeline (#2574); land the w2v flows (#2477–#2484, #2492, #2441, #2648); produce
  conveyor's own pages (`nonagentic.ai`, `conveyor.nonagentic.ai`), the first article and the
  deck/still assets. Owning rows: **W1**, **BLOG-PROGRAMME**, **M5A**, **M5B**, **M5C**, **M5T**,
  **M5V**.
- **Wave D — Pull demand generation (the following pull marketing wave, not this lane):**
  discovery + reconnaissance + content plan + placement + landing/lead capture +
  newsletter/email with consent/suppression + qualification + handover record + diagnostics
  measurement. Owning rows: **M8** (the strategy + brand set it runs from), **M4**, **W1**,
  **BLOG-PROGRAMME**, **M5A**, **M5T**, **M5V**, **C1**, **M5B**.
- **Wave E — local definitions and local source build-out (ruling 26 lifted 2026-12-22 for
  local work only; live-pending):** conversational SDR (`sdr.*`, migration 0248), the sales
  pipeline (**M3**, `migrations/0247_sales_pipeline.sql`, `opportunity.*`/`pipeline.*`/
  `company.*`/`contact.*`/`deal.*`), proposals/pricing/contracts
  (`migrations/0253_proposals_pricing_contracts.sql`, `pricing.*`/`proposal.*`/`contract.*`),
  client-tenant (B/C) campaign packages, the remaining seven locales (`i18n.*`, migration 0257),
  `merqi-site` retirement (U7 parity checklist and guard only), w2v retirement (**M7**), the GTM
  engine (U8, `gtm.*`, migration 0249), and the book product's own separate plan and GTM
  (ruling 29). These are definitions and source merged in PR #3449 (`b9b96f9849`) and deployed 2026-12-25; every live clause stays
  live-pending. Owning rows: **M3**, **M4**, **M7**, **W1**, **M8**.

## The split definition of "usable for strategy and marketing"

Per ruling 35 the outcome splits into two parts — M8 delivers the **strategy + brand set**, and
the following pull wave (Wave D) proves the loop end to end.

### M8 (this lane) — the strategy + brand set

Positioning, ICP, personas, evidence-backed claims, messaging and **brand identity** (name, voice,
visuals, narrative, Perceived Value Index candidate identity) as governed conveyor documents and
actions. Every claim cites an approved source; a person approves every claim and the identity; an
unapproved claim cannot be used or published. First subject conveyor (tenant A), then
commonpractice through the same actions. The design is in
[M8 strategy capability](M8/strategy-capability.md).

### Wave D (the following pull marketing wave, not this lane) — acceptance, one row each

| # | Wave D acceptance row |
|---|---|
| D1 | One conveyor-owned page planned and published through `site.plan`/`site.publish`, with `site.verify` green on the live marker. |
| D2 | One article through the blog pipeline (research → authoring → review → publish PR → merge-SHA verification). Local definition: [wave-d/d2-article.md](wave-d/d2-article.md) (`WVD2.1`–`WVD2.2`; live-pending; blockers #3250/#3273/#3274/#3275 CLOSED). |
| D3 | One asset produced through `produce.*`/`decks.*` (deck or still or audio) and policy-checked. |
| D4 | One lead captured (`lead.capture`), scored/qualified, with a **handover record** to a manual sales process (ruling 26) and consent/suppression enforced. |
| D5 | One diagnostics measurement (`analyse.*`) tied to the campaign, closing publish → proof. |
| D6 | Every step an `action_invocation` row visible in the console audit. |

## Standing queue (measured 2026-12-17; open-issue re-check 2026-12-25)

The live join of issues to rows is the studio Boards tab; this table is the dated record the plan
was baselined on. Never claim an item without re-measuring its state first. Measured 2026-12-17
against GitHub: #2779 and PR #2849 are merged/closed; the queue below is the open work only. The
open-issue column was re-checked on 2026-12-25 with `gh issue view`: #2453 (M3), #3345/#3346 (M4),
#3337 (M8), #2743 (M5B), #2120 (M5C), #2442 (M5A), #2441 (M5T) are OPEN; #3346 spans M4/M5A/M5B/
M5C/M5T/M5V.

| Owning row | Open issues / PRs | measured state 2026-12-17 | link |
|---|---|---|---|
| W1 | none — #2652 CLOSED; PR #2707 MERGED | delivered (acceptance receipt pending) | [web presence plan](../web-presence.md) |
| BLOG-PROGRAMME | none — #2574 CLOSED; #2573 CLOSED; #2716 CLOSED | phase 4 article pipeline delivered | [blog programme index](../blog/00-INDEX.md) |
| M4 | #3345, #3346 OPEN — #2454 CLOSED; #2719 CLOSED | campaign/lead, sales and contract-metadata surfaces delivered; two open units (re-checked 2026-12-25) | [M4 marketing capability brief](M0/briefs/M4-marketing-capability.md) |
| M3 | #2453 OPEN (re-checked 2026-12-25) | **deferred (ruling 26)**; closure deferred to tranche 15 | [M3 sales brief](M0/briefs/M3-sales-capability.md) |
| M5A | #3346, #2442 OPEN — #2433, #2435, #2436, #2438, #2439, #2711, #2738–#2748, #2117, #2118 CLOSED | units delivered; acceptance receipt pending; two open units (re-checked 2026-12-25) | [M5A content creation brief](M0/briefs/M5A-content-creation.md) |
| M5B | #3346, #2743 OPEN — #2435, #2436, #2119, #2121 CLOSED | units delivered; acceptance receipt pending; two open units (re-checked 2026-12-25) | [M5B content analysis brief](M0/briefs/M5B-content-analysis.md) |
| M5C | #3346, #2120 OPEN — #2409 CLOSED | units delivered; acceptance receipt pending; two open units (re-checked 2026-12-25) | [M5C website review brief](M0/briefs/M5C-website-review-redesign.md) |
| M5T | #2441 `connections: TENANT-PROVISIONING chunk`, #3346 OPEN | tool estate delivered (#1725 CLOSED; #2476–#2484, #2492, #2648 CLOSED); #2441 and #3346 open (re-checked 2026-12-25) | [M5T content tool estate brief](M0/briefs/M5T-content-tool-estate.md) |
| M5V | #3346 OPEN — #1749 CLOSED; #2418 CLOSED | video editing studio delivered; acceptance receipt pending; one open unit (re-checked 2026-12-25) | [M5V video editing studio brief](M0/briefs/M5V-video-editing-studio.md) |
| M6 | none — #2455 CLOSED | autonomy substrate and console delivered; seed row paused | [M6 growth and Twenty brief](M0/briefs/M6-growth-and-twenty.md) |
| M7 | none — #2456 CLOSED | seed row draft; w2v retirement after the content projects | [M7 cutover and decommission brief](M0/briefs/M7-cutover-decommission.md) |
| C1 | none — #2458 CLOSED | measurement and improvement unit delivered | [C1 measurement plan](../maturity/C1-measurement-and-improvement.md) |
| M8 | #3337 OPEN — #2779 CLOSED (PR #2849 MERGED); #2435 CLOSED | **shipped** — strategy + brand capability (`strategy.*`, migration 0200); acceptance receipt pending; one open unit (re-checked 2026-12-25) | [M8 strategy capability](M8/strategy-capability.md) |
